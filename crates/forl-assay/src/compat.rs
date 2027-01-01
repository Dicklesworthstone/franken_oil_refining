//! Whole-oil Wiehe screening on declared point data (§15.6, §20.3, BD-107).
//! The fill mixes uniformly and all simultaneous arrivals enter in fixed
//! proportions. Every positive identified grade counts, however small. The
//! screen accepts no default density or guessed insolubility threshold.
use forl_types::{Digest32, Encoder, Refusal, RegistryError};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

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
pub enum CompatVerdict {
    Compatible,
    Marginal,
    Incompatible,
    /// Some of the oil comes from crudes that are no longer told apart, and the answer depends on which they are. Whoever ranks by it refuses with 204.
    Unresolved,
}

/// Where the numbers behind an answer come from.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CardOrigin {
    Sourced,
    /// At least one card is made up. The answer says nothing about a real pair of crudes (§15.6).
    Toy,
}

impl std::fmt::Display for CardOrigin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Sourced => "SOURCED",
            Self::Toy => "TOY",
        })
    }
}

/// An oil in a tank or on its way there: the mass of each grade in it, in fg, and how much more there is of which nobody knows any longer the grade.
/// That rest can be of one or of several of the grades in `may_be` (§14.7).
#[derive(Clone, Copy, Debug)]
pub struct Stock<'a> {
    pub known: &'a [(Digest32, i128)],
    pub rest_fg: i128,
    pub may_be: &'a BTreeSet<Digest32>,
}

/// What the screen says of a fill in which not every grade is known.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RestAssessment {
    /// What holds whatever the rest is, or [`CompatVerdict::Unresolved`].
    pub verdict: CompatVerdict,
    /// The fill if the rest is the worst that it can be. A trace of every grade in question counts as present there.
    pub worst: FillAssessment,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Fraction {
    pub numerator: u128,
    pub denominator: u128,
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b > 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn fraction(numerator: u128, denominator: u128) -> Fraction {
    debug_assert!(denominator > 0);
    let divisor = gcd(numerator, denominator);
    Fraction {
        numerator: numerator / divisor,
        denominator: denominator / divisor,
    }
}

impl std::fmt::Display for Fraction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.denominator == 1 {
            write!(f, "{}", self.numerator)
        } else {
            write!(f, "{}/{}", self.numerator, self.denominator)
        }
    }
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
    volume_units: u128,
    sbn_v: u128,
    max_in: u32,
}

impl Account {
    fn add(&mut self, other: Self) -> Result<(), CompatError> {
        self.volume_units = self
            .volume_units
            .checked_add(other.volume_units)
            .ok_or(CompatError::Overflow)?;
        self.sbn_v = self
            .sbn_v
            .checked_add(other.sbn_v)
            .ok_or(CompatError::Overflow)?;
        self.max_in = self.max_in.max(other.max_in);
        Ok(())
    }

    fn threshold(self, grade_in: u32) -> Result<u128, CompatError> {
        self.volume_units
            .checked_mul(u128::from(grade_in))
            .ok_or(CompatError::Overflow)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BlendPoint {
    pub ideal_volume_ul: Fraction,
    pub sbn_milli_times_ul: Fraction,
    pub max_in_milli: u32,
    pub margin: CompatMargin,
    pub verdict: CompatVerdict,
}

// Compare SBN·V against IN·V × factor/1000, even when that product would
// overflow. Compare whole ratios, then split the fractional threshold around
// multiples of 1000. The tail multiplies two remainders below 1000; the
// recombined floor is less than the original threshold.
fn compare_safety(weighted: u128, threshold: u128, safety_milli: u32) -> Ordering {
    if threshold == 0 {
        return weighted.cmp(&0);
    }
    let factor = u128::from(safety_milli);
    let whole = (weighted / threshold).cmp(&(factor / 1000));
    if whole != Ordering::Equal {
        return whole;
    }
    let part = factor % 1000;
    let tail = (threshold % 1000) * part;
    let floor = (threshold / 1000) * part + tail / 1000;
    match (weighted % threshold).cmp(&floor) {
        Ordering::Equal if !tail.is_multiple_of(1000) => Ordering::Less,
        other => other,
    }
}

impl Account {
    fn point(self, units_per_ul: u128, safety_milli: u32) -> Result<BlendPoint, CompatError> {
        let threshold = self.threshold(self.max_in)?;
        let margin = if threshold > 0 {
            CompatMargin::Ratio(fraction(self.sbn_v, threshold))
        } else if self.sbn_v > 0 {
            CompatMargin::NoPositiveInsolubilityThreshold
        } else {
            CompatMargin::ZeroOverZero
        };
        let verdict = if self.sbn_v <= threshold {
            CompatVerdict::Incompatible
        } else if compare_safety(self.sbn_v, threshold, safety_milli) != Ordering::Greater {
            CompatVerdict::Marginal
        } else {
            CompatVerdict::Compatible
        };
        Ok(BlendPoint {
            ideal_volume_ul: fraction(self.volume_units, units_per_ul),
            sbn_milli_times_ul: fraction(self.sbn_v, units_per_ul),
            max_in_milli: self.max_in,
            margin,
            verdict,
        })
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
    incoming_ul: Fraction,
    incompatible_span: Option<IncompatibleSpan>,
    /// Of the opening heel, of the mixture right after the start, and of the full tank. In between nothing is worse than at one of the ends.
    parts: [CompatVerdict; 3],
    origin: CardOrigin,
    digest: Digest32,
}

impl FillAssessment {
    pub fn card_origin(&self) -> CardOrigin {
        self.origin
    }
    pub fn opening(&self) -> Option<BlendPoint> {
        self.opening
    }
    pub fn closing(&self) -> BlendPoint {
        self.closing
    }
    pub fn incoming_ul(&self) -> Fraction {
        self.incoming_ul
    }
    pub fn incompatible_span(&self) -> Option<IncompatibleSpan> {
        self.incompatible_span
    }
    pub fn worst(&self) -> CompatVerdict {
        self.parts.into_iter().max().expect("three parts")
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CompatError {
    DuplicateCard(Digest32),
    UnknownCard(Digest32),
    InvalidDensity(Digest32),
    InvalidSafetyMargin,
    NegativeMass(Digest32),
    EmptyFill,
    /// A part of the stock is of no known grade, and nobody says of which it can be.
    NoCandidates,
    Overflow,
    PathRefused(Box<FillAssessment>),
    /// Whether the fill is safe depends on what the rest is. This is the worst that it can be.
    Unresolved(Box<FillAssessment>),
}

impl CompatError {
    /// 203 for a grade without a card, because nobody knows its numbers. The others have no code.
    ///
    /// # Errors
    ///
    /// The catalogue does not know the code.
    pub fn to_refusal(&self) -> Result<Option<Refusal>, RegistryError> {
        match self {
            Self::UnknownCard(_) => {
                Refusal::new(203, None, "forl-assay", format!("{self:?}")).map(Some)
            }
            _ => Ok(None),
        }
    }
}

impl std::fmt::Display for CompatError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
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
    pub fn new(
        cards: impl IntoIterator<Item = WieheCard>,
        safety_milli: u32,
    ) -> Result<Self, CompatError> {
        if safety_milli < 1000 {
            return Err(CompatError::InvalidSafetyMargin);
        }
        let mut admitted = BTreeMap::new();
        for card in cards {
            if card.density_fg_per_ul == 0 {
                return Err(CompatError::InvalidDensity(card.revision));
            }
            if admitted.insert(card.revision, card).is_some() {
                return Err(CompatError::DuplicateCard(card.revision));
            }
        }
        let mut bytes = Encoder::new();
        bytes.field(&safety_milli.to_le_bytes());
        for card in admitted.values() {
            bytes.field(card.revision.as_bytes());
            bytes.field(card.evidence.as_bytes());
            bytes.field(&[match card.method {
                WieheMethod::HeptaneDilution => 0,
                WieheMethod::D7157 => 1,
                WieheMethod::D7060 => 2,
                WieheMethod::SyntheticFixture => 3,
            }]);
            bytes.field(&card.density_fg_per_ul.to_le_bytes());
            bytes.field(&card.sbn_milli.to_le_bytes());
            bytes.field(&card.in_milli.to_le_bytes());
        }
        let digest = Digest32::of(
            "forl.assay.wiehe-screen.provisional.v2",
            &bytes.into_bytes(),
        );
        Ok(Self {
            cards: admitted,
            safety_milli,
            digest,
        })
    }

    pub fn digest(&self) -> Digest32 {
        self.digest
    }

    // Reduce each grade's measured mass / declared density before choosing
    // the common volume grain. Distinct grades and the two states can have
    // different densities and sub-microlitre amounts.
    fn portions(
        &self,
        rows: &[(Digest32, i128)],
        bytes: &mut Encoder,
    ) -> Result<Vec<(Fraction, WieheCard)>, CompatError> {
        let mut grades = BTreeMap::<Digest32, i128>::new();
        for &(grade, mass) in rows {
            if mass < 0 {
                return Err(CompatError::NegativeMass(grade));
            }
            if mass > 0 {
                let total = grades.entry(grade).or_default();
                *total = total.checked_add(mass).ok_or(CompatError::Overflow)?;
            }
        }
        bytes.field(&(grades.len() as u64).to_le_bytes());
        let mut portions = Vec::with_capacity(grades.len());
        for (grade, mass) in grades {
            let card = self
                .cards
                .get(&grade)
                .ok_or(CompatError::UnknownCard(grade))?;
            let volume_ul = fraction(mass as u128, u128::from(card.density_fg_per_ul));
            portions.push((volume_ul, *card));
            bytes.field(grade.as_bytes());
            bytes.field(&mass.to_le_bytes());
        }
        Ok(portions)
    }

    fn account(
        portions: &[(Fraction, WieheCard)],
        units_per_ul: u128,
    ) -> Result<Account, CompatError> {
        let mut account = Account::default();
        for (volume, card) in portions {
            let volume_units = volume
                .numerator
                .checked_mul(units_per_ul / volume.denominator)
                .ok_or(CompatError::Overflow)?;
            let sbn_v = volume_units
                .checked_mul(u128::from(card.sbn_milli))
                .ok_or(CompatError::Overflow)?;
            account.add(Account {
                volume_units,
                sbn_v,
                max_in: card.in_milli,
            })?;
        }
        Ok(account)
    }

    /// Evaluate a fill without publishing movement. The input rows are the
    /// measured/derived masses of actual origins, qualified by grade revision.
    /// Call once per distinct chronological fill. A same-time fixed-composition
    /// cofeed forms one incoming group regardless of record order.
    pub fn assess_fill(
        &self,
        heel: &[(Digest32, i128)],
        incoming: &[(Digest32, i128)],
    ) -> Result<FillAssessment, CompatError> {
        self.fill(heel, incoming, [0; 2])
    }

    /// The same if some of the oil is of no known grade.
    ///
    /// For a given highest threshold everything here is linear in what the rest consists of, so the best and the worst rest are of one grade each. The
    /// worst has a trace of the grade with the highest threshold as well.
    ///
    /// # Errors
    ///
    /// As for [`Self::assess_fill`]. Every grade that the rest may be of needs its card.
    pub fn assess_with_rest(
        &self,
        heel: Stock<'_>,
        incoming: Stock<'_>,
    ) -> Result<RestAssessment, CompatError> {
        let candidates = |stock: Stock<'_>| -> Result<(Vec<Vec<_>>, u32), CompatError> {
            if stock.rest_fg == 0 {
                return Ok((vec![stock.known.to_vec()], 0));
            }
            let mut highest = 0;
            let mut stocks = Vec::with_capacity(stock.may_be.len());
            for &grade in stock.may_be {
                let card = self.cards.get(&grade);
                highest = highest.max(card.ok_or(CompatError::UnknownCard(grade))?.in_milli);
                let mut rows = stock.known.to_vec();
                rows.push((grade, stock.rest_fg));
                stocks.push(rows);
            }
            Ok((stocks, highest))
        };
        let (heels, heel_in) = candidates(heel)?;
        let (inflows, inflow_in) = candidates(incoming)?;
        let mut best = [CompatVerdict::Unresolved; 3];
        let mut worst: Option<FillAssessment> = None;
        for heel in &heels {
            for inflow in &inflows {
                let kind = self.fill(heel, inflow, [0; 2])?;
                for (best, part) in best.iter_mut().zip(kind.parts) {
                    *best = part.min(*best);
                }
                let unkind = self.fill(heel, inflow, [heel_in, inflow_in])?;
                if worst.as_ref().is_none_or(|w| w.worst() < unkind.worst()) {
                    worst = Some(unkind);
                }
            }
        }
        let worst = worst.ok_or(CompatError::NoCandidates)?;
        let verdict = if best.into_iter().max() == Some(worst.worst()) {
            worst.worst()
        } else {
            CompatVerdict::Unresolved
        };
        Ok(RestAssessment { verdict, worst })
    }

    /// `traces` are the highest thresholds of grades of which the heel and the cargo may hold a trace.
    fn fill(
        &self,
        heel: &[(Digest32, i128)],
        incoming: &[(Digest32, i128)],
        traces: [u32; 2],
    ) -> Result<FillAssessment, CompatError> {
        let mut bytes = Encoder::new();
        bytes.field(self.digest.as_bytes());
        let heel = self.portions(heel, &mut bytes)?;
        let inflow = self.portions(incoming, &mut bytes)?;
        if inflow.is_empty() {
            return Err(CompatError::EmptyFill);
        }
        let mut units_per_ul = 1u128;
        for (volume, _) in heel.iter().chain(&inflow) {
            let divisor = gcd(units_per_ul, volume.denominator);
            units_per_ul = (units_per_ul / divisor)
                .checked_mul(volume.denominator)
                .ok_or(CompatError::Overflow)?;
        }
        let mut opening = Self::account(&heel, units_per_ul)?;
        let mut added = Self::account(&inflow, units_per_ul)?;
        opening.max_in = opening.max_in.max(traces[0]);
        added.max_in = added.max_in.max(traces[1]);
        if traces != [0; 2] {
            bytes.field(&traces[0].to_le_bytes());
            bytes.field(&traces[1].to_le_bytes());
        }
        let synthetic = |(_, card): &(_, WieheCard)| card.method == WieheMethod::SyntheticFixture;
        let origin = if heel.iter().chain(&inflow).any(synthetic) {
            CardOrigin::Toy
        } else {
            CardOrigin::Sourced
        };
        let mut final_stock = opening;
        final_stock.add(added)?;
        let start_point = if opening.volume_units > 0 {
            Some(opening.point(units_per_ul, self.safety_milli)?)
        } else {
            None
        };
        let closing = final_stock.point(units_per_ul, self.safety_milli)?;
        // For all positive fill fractions x, IN is the maximum across both
        // rosters. D(x) = SBN·V(x) - INmax·V(x) = D(0+) + x·D(added).
        // At a crossing x = |D(0+)|/|D(added)|. Keep signs separate so a
        // large representable unsigned account never overflows a signed cast.
        let threshold0 = opening.threshold(final_stock.max_in)?;
        let threshold1 = final_stock.threshold(final_stock.max_in)?;
        let start = opening.sbn_v.cmp(&threshold0);
        let end = final_stock.sbn_v.cmp(&threshold1);
        let crossing = || -> Result<Fraction, CompatError> {
            let slope = added.sbn_v.abs_diff(added.threshold(final_stock.max_in)?);
            Ok(fraction(opening.sbn_v.abs_diff(threshold0), slope))
        };
        let incompatible_span = match (start, end) {
            (Ordering::Less | Ordering::Equal, Ordering::Less | Ordering::Equal) => {
                Some(IncompatibleSpan {
                    start: fraction(0, 1),
                    end: fraction(1, 1),
                })
            }
            (Ordering::Less, Ordering::Greater) => Some(IncompatibleSpan {
                start: fraction(0, 1),
                end: crossing()?,
            }),
            (Ordering::Greater, Ordering::Less | Ordering::Equal) => Some(IncompatibleSpan {
                start: crossing()?,
                end: fraction(1, 1),
            }),
            _ => None,
        };
        // Equality in the right limit with every positive x strictly above
        // the margin is not an observed threshold crossing.
        let first_drops = if start == Ordering::Less {
            CompatVerdict::Incompatible
        } else if compare_safety(opening.sbn_v, threshold0, self.safety_milli) == Ordering::Less {
            CompatVerdict::Marginal
        } else {
            CompatVerdict::Compatible
        };
        let of_heel = start_point.map_or(CompatVerdict::Compatible, |point| point.verdict);
        Ok(FillAssessment {
            opening: start_point,
            closing,
            incoming_ul: fraction(added.volume_units, units_per_ul),
            incompatible_span,
            parts: [of_heel, first_drops, closing.verdict],
            origin,
            digest: Digest32::of("forl.assay.wiehe-fill.provisional.v2", &bytes.into_bytes()),
        })
    }

    /// Strict admission requires the complete fill to clear the supplied safety
    /// margin. A refusal retains its physical path witness for inspection.
    pub fn admit_fill(
        &self,
        heel: &[(Digest32, i128)],
        incoming: &[(Digest32, i128)],
    ) -> Result<(FillAssessment, Digest32), CompatError> {
        let result = self.assess_fill(heel, incoming)?;
        if result.worst() != CompatVerdict::Compatible {
            return Err(CompatError::PathRefused(Box::new(result)));
        }
        let digest = result.digest();
        Ok((result, digest))
    }

    /// The same if some of the oil is of no known grade. A fill gets in only if it is safe whatever that is, and the assessment is of the worst case.
    pub fn admit_with_rest(
        &self,
        heel: Stock<'_>,
        incoming: Stock<'_>,
    ) -> Result<(FillAssessment, Digest32), CompatError> {
        let RestAssessment { verdict, worst } = self.assess_with_rest(heel, incoming)?;
        match verdict {
            CompatVerdict::Compatible => {
                let digest = worst.digest();
                Ok((worst, digest))
            }
            CompatVerdict::Unresolved => Err(CompatError::Unresolved(Box::new(worst))),
            _ => Err(CompatError::PathRefused(Box::new(worst))),
        }
    }
}
