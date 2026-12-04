//! Whole-oil Wiehe screening on declared point data (§15.6, §20.3, BD-107).
//! The fill mixes uniformly and all simultaneous arrivals enter in fixed
//! proportions. Every positive identified grade counts, however small. The
//! screen accepts no default density or guessed insolubility threshold.
use forl_types::{Digest32, Encoder};
use std::cmp::Ordering;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WieheMethod {
    HeptaneDilution,
    D7157,
    D7060,
    SyntheticFixture,
}

/// Declared whole-oil data for one grade revision. Density provides mass in
/// femtograms per ideal µL at 60°F. Both Wiehe numbers are in milli-units.
/// Evidence identifies the source of these point values and the density.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WieheCard {
    pub revision: Digest32,
    pub evidence: Digest32,
    pub method: WieheMethod,
    pub density_fg_per_ul: u64,
    pub sbn_milli: u32,
    pub in_milli: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum CompatVerdict { Compatible, Marginal, Incompatible }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Fraction {
    pub numerator: u128,
    pub denominator: u128,
}

fn fraction(numerator: u128, denominator: u128) -> Fraction {
    debug_assert!(denominator > 0);
    let (mut a, mut b) = (numerator, denominator);
    while b > 0 {
        (a, b) = (b, a % b);
    }
    Fraction { numerator: numerator / a, denominator: denominator / a }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CompatMargin {
    Ratio(Fraction),
    NoPositiveInsolubilityThreshold,
    /// The oil has both zero blending number and zero threshold. Strict
    /// compatibility fails and their ratio is undefined.
    ZeroOverZero,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct Account {
    ul: u64,
    sbn_v: u128,
    max_in: u32,
}

impl Account {
    fn add(&mut self, other: Self) -> Result<(), CompatError> {
        self.ul = self.ul.checked_add(other.ul).ok_or(CompatError::Overflow)?;
        // Both sides are weighted sums of u32 values and their combined
        // nonnegative volume fits u64, so the result is strictly below 2^96.
        self.sbn_v += other.sbn_v;
        self.max_in = self.max_in.max(other.max_in);
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BlendPoint {
    pub ideal_volume_ul: u64,
    pub sbn_milli_times_ul: u128,
    pub max_in_milli: u32,
    pub margin: CompatMargin,
    pub verdict: CompatVerdict,
}

impl Account {
    fn point(self, safety_milli: u32) -> BlendPoint {
        let threshold = u128::from(self.ul) * u128::from(self.max_in);
        let margin = if threshold > 0 {
            CompatMargin::Ratio(fraction(self.sbn_v, threshold))
        } else if self.sbn_v > 0 {
            CompatMargin::NoPositiveInsolubilityThreshold
        } else {
            CompatMargin::ZeroOverZero
        };
        let verdict = if self.sbn_v <= threshold {
            CompatVerdict::Incompatible
        } else if self.sbn_v * 1000 <= threshold * u128::from(safety_milli) {
            CompatVerdict::Marginal
        } else {
            CompatVerdict::Compatible
        };
        BlendPoint { ideal_volume_ul: self.ul, sbn_milli_times_ul: self.sbn_v,
            max_in_milli: self.max_in, margin, verdict }
    }
}

/// Portion of the incoming volume during which the mixed liquid is
/// incompatible. A zero-width span at 1 records equality at the final point.
/// A start at 0 describes the right-hand limit after ingress begins; the
/// opening heel has its own independent verdict.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IncompatibleSpan {
    pub start: Fraction,
    pub end: Fraction,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FillAssessment {
    opening: Option<BlendPoint>,
    closing: BlendPoint,
    incoming_ul: u64,
    incompatible_span: Option<IncompatibleSpan>,
    worst: CompatVerdict,
    digest: Digest32,
}

impl FillAssessment {
    pub fn opening(&self) -> Option<BlendPoint> { self.opening }
    pub fn closing(&self) -> BlendPoint { self.closing }
    pub fn incoming_ul(&self) -> u64 { self.incoming_ul }
    pub fn incompatible_span(&self) -> Option<IncompatibleSpan> { self.incompatible_span }
    pub fn worst(&self) -> CompatVerdict { self.worst }
    pub fn digest(&self) -> Digest32 { self.digest }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CompatError {
    DuplicateCard(Digest32),
    UnknownCard(Digest32),
    InvalidDensity(Digest32),
    InvalidSafetyMargin,
    NegativeMass(Digest32),
    /// Supplied card cannot represent this actual grade mass at the model's
    /// ideal-volume grain. Do not silently round away a small incoming parcel.
    FractionalMicrolitre(Digest32),
    EmptyFill,
    Overflow,
    PathRefused(Box<FillAssessment>),
}

impl std::fmt::Display for CompatError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{self:?}") }
}
impl std::error::Error for CompatError {}

#[derive(Clone, Debug)]
pub struct WieheScreen {
    cards: BTreeMap<Digest32, WieheCard>,
    /// Explicit factor in thousandths. 1000 enforces Wiehe alone, 1400
    /// additionally distinguishes mixtures within the declared 1.4 margin.
    safety_milli: u32,
    digest: Digest32,
}

impl WieheScreen {
    pub fn new(cards: impl IntoIterator<Item = WieheCard>, safety_milli: u32) -> Result<Self, CompatError> {
        if safety_milli < 1000 { return Err(CompatError::InvalidSafetyMargin); }
        let mut admitted = BTreeMap::new();
        for card in cards {
            if card.density_fg_per_ul == 0 { return Err(CompatError::InvalidDensity(card.revision)); }
            if admitted.insert(card.revision, card).is_some() {
                return Err(CompatError::DuplicateCard(card.revision));
            }
        }
        let mut bytes = Encoder::new();
        bytes.field(&safety_milli.to_le_bytes());
        for card in admitted.values() {
            bytes.field(card.revision.as_bytes());
            bytes.field(card.evidence.as_bytes());
            bytes.field(&[match card.method { WieheMethod::HeptaneDilution => 0,
                WieheMethod::D7157 => 1, WieheMethod::D7060 => 2, WieheMethod::SyntheticFixture => 3 }]);
            bytes.field(&card.density_fg_per_ul.to_le_bytes());
            bytes.field(&card.sbn_milli.to_le_bytes());
            bytes.field(&card.in_milli.to_le_bytes());
        }
        let digest = Digest32::of("forl.assay.wiehe-screen.provisional.v1", &bytes.into_bytes());
        Ok(Self { cards: admitted, safety_milli, digest })
    }

    pub fn digest(&self) -> Digest32 { self.digest }

    fn account(&self, rows: &[(Digest32, i128)], bytes: &mut Encoder) -> Result<Account, CompatError> {
        let mut grades = BTreeMap::<Digest32, i128>::new();
        for &(grade, mass) in rows {
            if mass < 0 { return Err(CompatError::NegativeMass(grade)); }
            if mass > 0 {
                let total = grades.entry(grade).or_default();
                *total = total.checked_add(mass).ok_or(CompatError::Overflow)?;
            }
        }
        bytes.field(&(grades.len() as u64).to_le_bytes());
        let mut account = Account::default();
        for (grade, mass) in grades {
            let card = self.cards.get(&grade).ok_or(CompatError::UnknownCard(grade))?;
            let density = i128::from(card.density_fg_per_ul);
            if mass % density != 0 { return Err(CompatError::FractionalMicrolitre(grade)); }
            let ul = u64::try_from(mass / density).map_err(|_| CompatError::Overflow)?;
            account.add(Account { ul, sbn_v: u128::from(ul) * u128::from(card.sbn_milli),
                max_in: card.in_milli })?;
            bytes.field(grade.as_bytes());
            bytes.field(&mass.to_le_bytes());
        }
        Ok(account)
    }

    /// Evaluate a fill without publishing movement. The input rows are the
    /// measured/derived masses of actual origins, qualified by grade revision.
    /// Call once per distinct chronological fill. A same-time fixed-composition
    /// cofeed forms one incoming group regardless of record order.
    pub fn assess_fill(&self, heel: &[(Digest32, i128)], incoming: &[(Digest32, i128)])
        -> Result<FillAssessment, CompatError>
    {
        let mut bytes = Encoder::new();
        bytes.field(self.digest.as_bytes());
        let opening = self.account(heel, &mut bytes)?;
        let added = self.account(incoming, &mut bytes)?;
        if added.ul == 0 { return Err(CompatError::EmptyFill); }
        let mut final_stock = opening;
        final_stock.add(added)?;
        let start_point = (opening.ul > 0).then(|| opening.point(self.safety_milli));
        let closing = final_stock.point(self.safety_milli);
        // For positive fill fraction x, IN is the max across both rosters.
        // D(x) = SBN·V(x) - INmax·V(x) is affine. D(0+) uses the incoming
        // threshold even when the heel alone was safe. Sums fit signed i128
        // because every SBN·V and IN·V product is narrower than 96 bits.
        let deficit = |a: Account| a.sbn_v as i128 - i128::from(a.ul) * i128::from(final_stock.max_in);
        let d0 = deficit(opening);
        let d1 = deficit(final_stock);
        let incompatible_span = match (d0.cmp(&0), d1.cmp(&0)) {
            (Ordering::Less | Ordering::Equal, Ordering::Less | Ordering::Equal) =>
                Some(IncompatibleSpan { start: fraction(0, 1), end: fraction(1, 1) }),
            (Ordering::Less, Ordering::Greater) =>
                Some(IncompatibleSpan { start: fraction(0, 1), end: fraction(d0.unsigned_abs(), (d1 - d0) as u128) }),
            (Ordering::Greater, Ordering::Less | Ordering::Equal) =>
                Some(IncompatibleSpan { start: fraction(d0 as u128, (d0 - d1) as u128), end: fraction(1, 1) }),
            _ => None,
        };
        let mut worst = closing.verdict;
        if let Some(point) = start_point { worst = worst.max(point.verdict); }
        if incompatible_span.is_some() {
            worst = CompatVerdict::Incompatible;
        } else {
            // Equality in the right limit with every positive x strictly above
            // the margin is not an observed threshold crossing.
            let start_threshold = u128::from(opening.ul) * u128::from(final_stock.max_in);
            if opening.sbn_v * 1000 < start_threshold * u128::from(self.safety_milli) {
                worst = worst.max(CompatVerdict::Marginal);
            }
        }
        Ok(FillAssessment { opening: start_point, closing, incoming_ul: added.ul,
            incompatible_span, worst, digest: Digest32::of("forl.assay.wiehe-fill.provisional.v1", &bytes.into_bytes()) })
    }

    /// Strict admission requires the complete fill to clear the supplied safety
    /// margin. A refusal retains its physical path witness for inspection.
    pub fn admit_fill(&self, heel: &[(Digest32, i128)], incoming: &[(Digest32, i128)])
        -> Result<(FillAssessment, Digest32), CompatError>
    {
        let result = self.assess_fill(heel, incoming)?;
        if result.worst != CompatVerdict::Compatible {
            return Err(CompatError::PathRefused(Box::new(result)));
        }
        let digest = result.digest();
        Ok((result, digest))
    }
}
