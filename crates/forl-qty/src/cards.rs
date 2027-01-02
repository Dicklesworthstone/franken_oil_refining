//! The cards that make a standard volume of an observed one, and one blend of a light and a heavy volume (plan §14.9,
//! §20.5, §57.4; FE-01; INV-QTY-02 and INV-QTY-04; BD-044).
//!
//! The way is TOV, less free water, is GOV ([`to_gov`]); by a [`VcfRuleCard`] it is GSV ([`to_gsv`]); less sediment and
//! water it is NSV ([`StandardVolume::net`], [`to_nsv`]). Volumes are whole micro-barrels from end to end, and each step
//! that rounds leaves a [`RoundingEvent`].
//!
//! FORL ships no licensed table. Public equations give a volume that is labelled [`CustodyStatus::NonCustody`]. Custody
//! grade needs the operator's own table, whose bytes have to be the ones that its [`TableReceipt`] was issued for. Whether
//! those bytes are the standard's table is the word of whoever issued the receipt. This crate reads and keeps no file.

use crate::exact::{Amount, BasisVolumeAmount, MicroBblUnit, Rational, overflow};
use crate::money::{RoundingEvent, RoundingPoint, RoundingRule, round_volume};
use crate::unit::{
    ClaimRef, NoBasis, QtyError, QtyLaw, Quantity, ShrinkageCardId, StreamClass, UserTableHookId,
    VcfRuleId, canonical_f64,
};
use crate::units::{ApiGravityDim, DensityDim};
use crate::volume::{
    Ideality, ObservedTemp, ReportingConvention, StdTemp, VolumeBasis, VolumeStage,
};
use forl_types::{Digest32, LicenceObligationId, Refusal, RightsLabel};
use fs_math::det;
use std::collections::BTreeMap;
use std::fmt;
use std::num::NonZeroU128;

const fn wrong<T>(field: &'static str, detail: &'static str) -> Result<T, QtyError> {
    Err(QtyError::InvalidDomain { field, detail })
}

/// An input that a card reads, and the values that the card was made for, both ends included.
#[derive(Clone, Debug, PartialEq)]
pub struct ValidRange {
    input: String,
    unit: String,
    from: f64,
    to: f64,
}

impl ValidRange {
    pub fn new(input: &str, unit: &str, from: f64, to: f64) -> Result<Self, QtyError> {
        let from = canonical_f64(from, "ValidRange.from")?;
        let to = canonical_f64(to, "ValidRange.to")?;
        if input.trim().is_empty() || unit.trim().is_empty() || from > to {
            return wrong(
                "ValidRange",
                "a range names its input and its unit, and begins before it ends",
            );
        }
        Ok(Self {
            input: input.into(),
            unit: unit.into(),
            from,
            to,
        })
    }

    #[must_use]
    pub fn input(&self) -> &str {
        &self.input
    }

    #[must_use]
    pub const fn ends(&self) -> (f64, f64) {
        (self.from, self.to)
    }
}

/// Where a card holds (§57.4). A value outside is refused (106). Nothing is extrapolated, and nothing is moved inside.
#[derive(Clone, Debug, PartialEq)]
pub struct ValidityBox {
    ranges: Vec<ValidRange>,
}

impl ValidityBox {
    pub fn new(ranges: Vec<ValidRange>) -> Result<Self, QtyError> {
        let twice = |(at, range): (usize, &ValidRange)| {
            ranges[..at].iter().any(|other| other.input == range.input)
        };
        if ranges.is_empty() || ranges.iter().enumerate().any(twice) {
            return wrong("ValidityBox", "each input has one range");
        }
        Ok(Self { ranges })
    }

    #[must_use]
    pub fn range(&self, input: &str) -> Option<&ValidRange> {
        self.ranges.iter().find(|range| range.input == input)
    }

    /// Refuses a value outside its range, and an input of which the box says nothing.
    pub fn check(&self, card: &str, input: &str, value: f64) -> Result<(), QtyError> {
        let outside = |of: String| {
            Err(QtyError::OutsideValidityBox {
                card: card.into(),
                detail: format!("{input} is {value}, and {of}"),
            })
        };
        match self.range(input) {
            Some(r) if (r.from..=r.to).contains(&value) => Ok(()),
            Some(r) => outside(format!(
                "the card holds from {} to {} {}",
                r.from, r.to, r.unit
            )),
            None => outside("the card says nothing of it".into()),
        }
    }

    /// A card limits exactly what it reads.
    fn require(&self, inputs: &[(&str, &str)]) -> Result<(), QtyError> {
        let named = |(input, unit): &(&str, &str)| {
            self.range(input).is_some_and(|range| range.unit == *unit)
        };
        if self.ranges.len() != inputs.len() || !inputs.iter().all(named) {
            return wrong(
                "ValidityBox",
                "a card has a range for each input that it reads, in the card's own unit",
            );
        }
        Ok(())
    }
}

/// The standard, paper or register that a card was taken from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StandardRef {
    document: String,
    edition: String,
    place: String,
}

impl StandardRef {
    pub fn new(document: &str, edition: &str, place: &str) -> Result<Self, QtyError> {
        if [document, edition, place]
            .iter()
            .any(|part| part.trim().is_empty())
        {
            return wrong(
                "StandardRef",
                "a source has a document, an edition and a place in it",
            );
        }
        Ok(Self {
            document: document.into(),
            edition: edition.into(),
            place: place.into(),
        })
    }
}

impl fmt::Display for StandardRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({}), {}", self.document, self.edition, self.place)
    }
}

const TEMPERATURE: &str = "temperature";
const DENSITY: &str = "density_60";
const PRESSURE: &str = "gauge_pressure";
/// What every [`VcfRuleCard`] reads, each with the unit of its range.
pub const VCF_INPUTS: [(&str, &str); 3] =
    [(TEMPERATURE, "degF"), (DENSITY, "kg/m3"), (PRESSURE, "psi")];

const LIGHT: &str = "light_percent";
const GAP: &str = "api_gap";
/// What every [`ShrinkageCard`] reads, each with the unit of its range.
pub const SHRINK_INPUTS: [(&str, &str); 2] = [(LIGHT, "pct"), (GAP, "api60")];

/// The public equation for the thermal expansion of crude oil and its products (plan §20.5).
///
/// With `ρ` the density at 60 °F in kg/m³ and `d` the degrees above 60 °F, `α = k0/ρ² + k1/ρ + k2` per °F,
/// `CTL = exp(-α d (1 + 0.8 α (d + shift_f)))` and `CPL = 1 / (1 - per_psi p)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VcfForm {
    pub k0: f64,
    pub k1: f64,
    pub k2: f64,
    /// `δ60`, the step between the old and the new temperature scale at 60 °F. Zero leaves it out: the plan has no number for
    /// it, and its worked example goes without.
    pub shift_f: f64,
    /// Compressibility of the liquid, for each psi above the pressure of the air. A form with zero is for no pressure at all.
    pub per_psi: f64,
}

impl VcfForm {
    /// Crude oil: K₀ = 341.0957, K₁ = K₂ = 0 (plan §20.5).
    #[must_use]
    pub const fn crude(per_psi: f64) -> Self {
        Self {
            k0: 341.0957,
            k1: 0.0,
            k2: 0.0,
            shift_f: 0.0,
            per_psi,
        }
    }

    /// Fuel oils from −10 to 37.1 °API: K₀ = 103.8720, K₁ = 0.2701, K₂ = 0 (research report R6, §8.4).
    #[must_use]
    pub const fn fuel_oil(per_psi: f64) -> Self {
        Self {
            k0: 103.8720,
            k1: 0.2701,
            k2: 0.0,
            shift_f: 0.0,
            per_psi,
        }
    }

    fn alpha(self, density: f64) -> f64 {
        self.k0 / (density * density) + self.k1 / density + self.k2
    }

    /// Over the whole box the liquid grows with heat, and does not shrink to nothing under pressure. A form that leaves
    /// pressure out holds only where there is none.
    fn holds_in(self, domain: &ValidityBox) -> Result<(), QtyError> {
        for (part, field) in [
            (self.k0, "VcfForm.k0"),
            (self.k1, "VcfForm.k1"),
            (self.k2, "VcfForm.k2"),
            (self.shift_f, "VcfForm.shift_f"),
            (self.per_psi, "VcfForm.per_psi"),
        ] {
            canonical_f64(part, field)?;
        }
        let ends = |input| domain.range(input).map_or((0.0, 0.0), ValidRange::ends);
        let ((thin, thick), (low, high)) = (ends(DENSITY), ends(PRESSURE));
        let coldest = ends(TEMPERATURE).0 - 60.0;
        // Between the ends `α` is a parabola in 1/ρ, whose turning point may lie inside.
        let turn = -2.0 * self.k0 / self.k1;
        let turn = (thin..=thick).contains(&turn).then_some(turn);
        // The slope of the exponent is a line in `d`, and least where it is coldest.
        let grows = |density: f64| {
            let alpha = self.alpha(density);
            alpha > 0.0 && 1.0 + 0.8 * alpha * (2.0 * coldest + self.shift_f) > 0.0
        };
        if thin <= 0.0 || ![thin, thick].into_iter().chain(turn).all(grows) {
            return wrong(
                "VcfForm",
                "a liquid has a density, and grows with heat everywhere in the card's box",
            );
        }
        if low < 0.0 || self.per_psi < 0.0 || self.per_psi * high >= 1.0 {
            return wrong(
                "VcfForm.per_psi",
                "pressure squeezes a liquid, and never to nothing in the card's range",
            );
        }
        if self.per_psi == 0.0 && high > 0.0 {
            return wrong(
                "VcfForm.per_psi",
                "an equation that leaves pressure out has no range of it",
            );
        }
        Ok(())
    }

    /// How much of a volume at so many °F is there at `std`: 1 at `std` itself. For 15 °C that is the way over 60 °F, for
    /// which the equation was made.
    fn ctl(self, degrees: f64, density: f64, std: StdTemp) -> f64 {
        let alpha = self.alpha(density);
        let at_sixty = |degrees: f64| {
            let d = degrees - 60.0;
            det::exp(-alpha * d * (1.0 + 0.8 * alpha * (d + self.shift_f)))
        };
        at_sixty(degrees) / at_sixty(std.fahrenheit())
    }
}

/// By what a [`VcfRuleCard`] corrects a volume (§57.4).
#[derive(Clone, Debug, PartialEq)]
pub enum VcfMethod {
    PublicEquation {
        form: VcfForm,
    },
    /// The operator's own licensed table. The card names it, and never holds it.
    LicensedTableHook {
        hook: UserTableHookId,
    },
    /// The same equation with constants that were fitted to measurements, and the claim that says how well.
    Calibrated {
        form: VcfForm,
        fit: ClaimRef,
    },
}

/// The rule by which an observed volume becomes a standard one (FE-01, §57.4). It says where it holds, how it rounds, where
/// it comes from and who may use it.
#[derive(Clone, Debug, PartialEq)]
pub struct VcfRuleCard {
    id: VcfRuleId,
    method: VcfMethod,
    std: StdTemp,
    domain: ValidityBox,
    rounding: RoundingRule,
    source: StandardRef,
    rights: RightsLabel,
}

impl VcfRuleCard {
    /// Refuses a box that does not have exactly the [`VCF_INPUTS`], an equation that fails somewhere in it, and a card of a
    /// licensed table that does not round at the custody ticket.
    pub fn new(
        id: VcfRuleId,
        method: VcfMethod,
        std: StdTemp,
        domain: ValidityBox,
        rounding: RoundingRule,
        source: StandardRef,
        rights: RightsLabel,
    ) -> Result<Self, QtyError> {
        domain.require(&VCF_INPUTS)?;
        match &method {
            VcfMethod::PublicEquation { form } | VcfMethod::Calibrated { form, .. } => {
                form.holds_in(&domain)?;
            }
            VcfMethod::LicensedTableHook { .. } => {
                if rounding.at != RoundingPoint::CustodyTicket {
                    return wrong(
                        "VcfRuleCard.rounding",
                        "a licensed table rounds at the custody ticket",
                    );
                }
            }
        }
        Ok(Self {
            id,
            method,
            std,
            domain,
            rounding,
            source,
            rights,
        })
    }

    #[must_use]
    pub const fn id(&self) -> &VcfRuleId {
        &self.id
    }

    #[must_use]
    pub const fn method(&self) -> &VcfMethod {
        &self.method
    }

    #[must_use]
    pub const fn std(&self) -> StdTemp {
        self.std
    }

    #[must_use]
    pub const fn rounding(&self) -> RoundingRule {
        self.rounding
    }

    #[must_use]
    pub const fn source(&self) -> &StandardRef {
        &self.source
    }

    #[must_use]
    pub const fn rights(&self) -> &RightsLabel {
        &self.rights
    }

    /// Refuses what lies outside the card's box (106).
    fn admits(&self, seen: &Seen) -> Result<(), QtyError> {
        for ((input, _), value) in VCF_INPUTS.into_iter().zip(seen.values()) {
            self.domain.check(self.id.as_str(), input, value)?;
        }
        Ok(())
    }

    /// CTL × CPL by the card's equation, exactly as the `f64` holds it. A card of a licensed table has none.
    fn equation(&self, seen: &Seen) -> Result<Rational, QtyError> {
        let (VcfMethod::PublicEquation { form } | VcfMethod::Calibrated { form, .. }) =
            &self.method
        else {
            return wrong(
                "to_gsv.open",
                "the card that stands in when no table does has an equation",
            );
        };
        self.admits(seen)?;
        let [degrees, density, gauge_psi] = seen.values();
        let ctl = form.ctl(degrees, density, self.std);
        let cpl = 1.0 / (1.0 - form.per_psi * gauge_psi);
        exact(canonical_f64(ctl * cpl, "ctpl")?)
    }
}

/// The fraction that a positive `f64` is.
fn exact(value: f64) -> Result<Rational, QtyError> {
    let (mut num, mut den) = (value, 1_u128);
    while num.fract() != 0.0 {
        num *= 2.0;
        den = den.checked_mul(2).ok_or(overflow("a factor's fraction"))?;
    }
    if num.abs() >= 2_f64.powi(100) {
        return Err(overflow("a factor's fraction"));
    }
    let den = NonZeroU128::new(den).expect("a power of two");
    Ok(Rational::new(num as i128, den))
}

/// Whether a table is the operator's own or one that was made up for a test. A made-up one never counts for a real ticket.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableScope {
    Production,
    Fixture,
}

/// Says for which card and under which licence an operator installed which bytes as a table (OPEN-OWN-04). The host issues
/// it when the table is installed, and keeps the bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableReceipt {
    pub hook: UserTableHookId,
    pub card: VcfRuleId,
    pub licence: LicenceObligationId,
    pub scope: TableScope,
    /// BLAKE3 of the table's bytes.
    pub table: Digest32,
}

/// The operator's table as it is handed over for one volume. Nothing of it is kept.
#[derive(Clone, Copy)]
pub struct Licensed<'a> {
    pub card: &'a VcfRuleCard,
    pub receipt: &'a TableReceipt,
    pub bytes: &'a [u8],
}

/// Why a volume is not of custody grade.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NonCustodyReason {
    LicensedTableMissing,
    /// The card goes by an equation, whatever table comes with it.
    CardNamesNoTable,
    /// The receipt is for another card, or for another table than the card names.
    ReceiptOfAnotherCard,
    /// A made-up table offered for a real ticket, or the other way round.
    ReceiptOfAnotherScope,
    /// The bytes are not the ones that the receipt was issued for.
    OtherBytes,
    /// The bytes are no `forl.vcf_table.v1`.
    NoTable,
    /// The table has no line for these inputs, and nothing is worked out between two lines.
    NoSuchLine,
}

impl fmt::Display for NonCustodyReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::LicensedTableMissing => "no licensed table was handed over",
            Self::CardNamesNoTable => "the card names no licensed table",
            Self::ReceiptOfAnotherCard => {
                "the table's receipt is for another card or another table"
            }
            Self::ReceiptOfAnotherScope => "the table's receipt is for another scope",
            Self::OtherBytes => "the bytes are not those of the receipt",
            Self::NoTable => "the bytes are no table of correction factors",
            Self::NoSuchLine => "the table has no line for these inputs",
        })
    }
}

/// Whether a volume may stand on a custody ticket. Every [`StandardVolume`] says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CustodyStatus {
    CustodyGrade {
        hook: UserTableHookId,
        table: Digest32,
        scope: TableScope,
    },
    NonCustody {
        reason: NonCustodyReason,
    },
}

/// The first line of a table, and its second one.
const TABLE_HEAD: [&str; 2] = [
    "forl.vcf_table.v1",
    "temperature_degF\tdensity_60_kg_m3\tgauge_psi\tctpl",
];

/// A number that is written out, `0.98500`, as the exact fraction that it says.
fn written(text: &str) -> Option<Rational> {
    let (whole, part) = text.split_once('.').unwrap_or((text, ""));
    let digits = [whole, part].concat();
    let plain = !whole.is_empty() && digits.len() <= 30 && !text.ends_with('.');
    if !plain || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let den = 10_u128.pow(u32::try_from(part.len()).ok()?);
    Some(Rational::new(digits.parse().ok()?, NonZeroU128::new(den)?))
}

/// The factor for `seen` in a table: a line for each observed temperature, density at 60 °F and gauge pressure, with the
/// factor for both together. No input in it is written finer than a card reads it ([`READ_TO`]).
fn looked_up(bytes: &[u8], seen: &Seen) -> Result<Rational, NonCustodyReason> {
    let lines = || {
        let text = std::str::from_utf8(bytes).ok()?.strip_suffix('\n')?;
        let mut lines = text.split('\n');
        if [lines.next()?, lines.next()?] != TABLE_HEAD {
            return None;
        }
        let mut table = BTreeMap::new();
        for line in lines {
            let cells: Vec<_> = line.split('\t').collect();
            let [t, density, gauge_psi, ctpl] = cells[..] else {
                return None;
            };
            let steps = |text: &str, to: u32| {
                let steps = written(text)?.checked_mul(Rational::from_int(to.into()));
                let whole = steps.ok().filter(|steps| steps.den().get() == 1)?;
                i64::try_from(whole.num()).ok()
            };
            let degrees = match t.strip_prefix('-') {
                Some(below) => -steps(below, READ_TO[0])?,
                None => steps(t, READ_TO[0])?,
            };
            let key = [
                degrees,
                steps(density, READ_TO[1])?,
                steps(gauge_psi, READ_TO[2])?,
            ];
            let ctpl = written(ctpl).filter(|factor| factor.num() > 0)?;
            if table.insert(key, ctpl).is_some() {
                return None;
            }
        }
        Some(table)
    };
    let table = lines().ok_or(NonCustodyReason::NoTable)?;
    table
        .get(&seen.0)
        .copied()
        .ok_or(NonCustodyReason::NoSuchLine)
}

impl Licensed<'_> {
    /// The table's factor, or why it does not count. Refuses inputs outside the card's box (106).
    fn factor(
        &self,
        seen: &Seen,
        scope: TableScope,
    ) -> Result<Result<Rational, NonCustodyReason>, QtyError> {
        let VcfMethod::LicensedTableHook { hook } = &self.card.method else {
            return Ok(Err(NonCustodyReason::CardNamesNoTable));
        };
        let receipt = self.receipt;
        if receipt.card != self.card.id || receipt.hook != *hook {
            return Ok(Err(NonCustodyReason::ReceiptOfAnotherCard));
        }
        if receipt.scope != scope {
            return Ok(Err(NonCustodyReason::ReceiptOfAnotherScope));
        }
        if Digest32::of_content(self.bytes) != receipt.table {
            return Ok(Err(NonCustodyReason::OtherBytes));
        }
        self.card.admits(seen)?;
        Ok(looked_up(self.bytes, seen))
    }
}

/// A gross observed volume and what was observed with it.
#[derive(Clone, Debug, PartialEq)]
pub struct Observed {
    pub gov: BasisVolumeAmount,
    pub density_60: Quantity<DensityDim, NoBasis>,
    /// Above the pressure of the air.
    pub gauge_psi: f64,
    /// CTSh: how much larger the tank's shell is than at the temperature that it was strapped at. 1 for a meter. Steel grows by
    /// less than a hundredth over every temperature of a tank, and more is refused.
    pub shell: Rational,
}

/// How finely a card reads each of the [`VCF_INPUTS`]: hundredths of a °F, thousandths of a kg/m³ and of a psi.
pub const READ_TO: [u32; 3] = [100, 1_000, 1_000];

/// What a card reads of an [`Observed`] volume, in the steps of [`READ_TO`]. Its box, its equation and its table all go by
/// this one reading. So 80 °F are 80 though an [`ObservedTemp`] keeps whole millikelvin, and a density in g/cm³ finds its line.
struct Seen([i64; 3]);

impl Seen {
    fn new(t: ObservedTemp, density: f64, gauge_psi: f64) -> Self {
        // From millikelvin to hundredths of a °F without a rounding on the way.
        let hundredths = i128::from(t.millikelvin()) * 18 - 4_596_700;
        let degrees = (hundredths + 50).div_euclid(100);
        let steps = |value: f64, to: u32| (value * f64::from(to)).round() as i64;
        Self([
            i64::try_from(degrees).unwrap_or(i64::MAX),
            steps(density, READ_TO[1]),
            steps(gauge_psi, READ_TO[2]),
        ])
    }

    /// In °F, kg/m³ and psi.
    fn values(&self) -> [f64; 3] {
        std::array::from_fn(|n| self.0[n] as f64 / f64::from(READ_TO[n]))
    }
}

/// A standard volume with the card that it came by, and what it is good for. Only [`to_gsv`] makes one, so that nobody can
/// give one another label.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StandardVolume {
    card: VcfRuleId,
    factor: Rational,
    shell: Rational,
    event: RoundingEvent<BasisVolumeAmount>,
    custody: CustodyStatus,
    rights: RightsLabel,
    refusal: Option<Refusal>,
}

impl StandardVolume {
    #[must_use]
    pub const fn card(&self) -> &VcfRuleId {
        &self.card
    }

    /// CTPL, for temperature and pressure together.
    #[must_use]
    pub const fn factor(&self) -> Rational {
        self.factor
    }

    /// CTSh, as it was observed.
    #[must_use]
    pub const fn shell(&self) -> Rational {
        self.shell
    }

    #[must_use]
    pub const fn volume(&self) -> &BasisVolumeAmount {
        self.event.rounded()
    }

    #[must_use]
    pub const fn event(&self) -> &RoundingEvent<BasisVolumeAmount> {
        &self.event
    }

    #[must_use]
    pub const fn custody(&self) -> &CustodyStatus {
        &self.custody
    }

    /// The card's rights, and the licence of the table that was used. They go where the volume goes. Whoever would carry a
    /// table's bytes out of their scope is refused by the crate that holds them (508).
    #[must_use]
    pub const fn rights(&self) -> &RightsLabel {
        &self.rights
    }

    /// 209 if a custody ticket was asked for and this volume is none.
    #[must_use]
    pub const fn refusal(&self) -> Option<&Refusal> {
        self.refusal.as_ref()
    }

    /// The net volume, rounded by the same rule, with the same label.
    pub fn net(&self, sw: Rational) -> Result<Self, QtyError> {
        let (_, event) = to_nsv(self.volume(), sw, self.event.rule())?;
        Ok(Self {
            event,
            ..self.clone()
        })
    }

    /// The gross and the net volume of a custody ticket (W-QTY-2). The net one follows from the gross one that the ticket
    /// shows. Refused by 209 unless the volume has custody grade.
    pub fn ticket(self, sw: Rational) -> Result<CustodyTicket, QtyError> {
        if let CustodyStatus::NonCustody { reason } = self.custody {
            return Err(no_ticket(&self.card, reason));
        }
        let nsv = self.net(sw)?.event;
        Ok(CustodyTicket { gross: self, nsv })
    }
}

/// The gross and the net standard volume of one custody ticket, each with what its rounding left out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustodyTicket {
    gross: StandardVolume,
    nsv: RoundingEvent<BasisVolumeAmount>,
}

impl CustodyTicket {
    /// The gross volume with its card, both factors, its table and its rights. They hold for the net one too.
    #[must_use]
    pub const fn gross(&self) -> &StandardVolume {
        &self.gross
    }

    #[must_use]
    pub const fn gsv(&self) -> &RoundingEvent<BasisVolumeAmount> {
        self.gross.event()
    }

    #[must_use]
    pub const fn nsv(&self) -> &RoundingEvent<BasisVolumeAmount> {
        &self.nsv
    }
}

fn no_ticket(card: &VcfRuleId, reason: NonCustodyReason) -> QtyError {
    QtyError::CustodyCardRequired {
        detail: format!("a custody ticket was asked of card {card}, and {reason}"),
    }
}

const fn stage(from: &VolumeBasis, to: &'static str) -> QtyError {
    QtyError::StageTransitionIllegal {
        from: from.stage.name(),
        to,
    }
}

/// TOV less the free water below it, at the same temperature.
pub fn to_gov(
    tov: &BasisVolumeAmount,
    free_water: Amount<MicroBblUnit>,
) -> Result<BasisVolumeAmount, QtyError> {
    let VolumeStage::Tov { t_obs } = tov.basis.stage else {
        return Err(stage(&tov.basis, "GOV"));
    };
    if free_water.value() < 0 || free_water > tov.amount {
        return wrong(
            "free_water",
            "there is no less than no free water, and no more than there is volume",
        );
    }
    let basis = VolumeBasis::new(VolumeStage::Gov { t_obs }, tov.basis.ideal.clone());
    Ok(BasisVolumeAmount {
        amount: tov.amount.checked_sub(free_water)?,
        basis,
    })
}

/// GOV corrected to the card's standard temperature: by the operator's table where it counts, and else by the equation of
/// `open`. A volume without a table is given all the same, labelled [`CustodyStatus::NonCustody`], and if a custody ticket
/// was asked for, the 209 comes with it. No table is ever put in place of one that is missing.
///
/// `scope` says whether this is a real ticket or a test. A volume that was corrected before is refused (105), as are two cards
/// at two standard temperatures, and an ideal volume gets no ticket and no table (101).
pub fn to_gsv(
    seen: &Observed,
    convention: &ReportingConvention,
    scope: TableScope,
    open: &VcfRuleCard,
    licensed: Option<&Licensed<'_>>,
) -> Result<StandardVolume, QtyError> {
    let gov = &seen.gov;
    let VolumeStage::Gov { t_obs } = gov.basis.stage else {
        return Err(stage(&gov.basis, "GSV"));
    };
    if gov.amount.value() < 0 {
        return wrong("Observed.gov", "a volume is not negative");
    }
    let growth = seen.shell.checked_sub(Rational::from_int(1))?;
    let growth = growth.checked_mul(Rational::from_int(100))?;
    if growth.num().unsigned_abs() > growth.den().get() {
        return wrong(
            "Observed.shell",
            "the steel of a tank grows or shrinks by a hundredth at most",
        );
    }
    let ticket = match convention {
        ReportingConvention::CustodyTicket { rounding } => Some(*rounding),
        ReportingConvention::Regulatory { .. } | ReportingConvention::Internal => None,
    };
    if ticket.is_some() || licensed.is_some() {
        gov.basis.require_conserved_account()?;
    }
    if licensed.is_some_and(|table| table.card.std != open.std) {
        return Err(QtyError::BasisMismatch {
            law: QtyLaw::InvQty01,
            detail: "the two cards correct to two standard temperatures".into(),
        });
    }
    let density = seen.density_60.unit().row();
    let density = density.to_base(seen.density_60.value());
    let gauge_psi = canonical_f64(seen.gauge_psi, "gauge_psi")?;
    let inputs = Seen::new(t_obs, density, gauge_psi);
    let by_table = licensed.map_or(Ok(Err(NonCustodyReason::LicensedTableMissing)), |table| {
        table.factor(&inputs, scope)
    })?;
    let mut rights = RightsLabel::default();
    let (card, factor, custody, refusal) = match (by_table, licensed) {
        (Ok(factor), Some(Licensed { card, receipt, .. })) => {
            if ticket.is_some_and(|rule| rule != card.rounding) {
                return wrong(
                    "ReportingConvention.rounding",
                    "a ticket is rounded by the rule of its card",
                );
            }
            rights.licences.insert(receipt.licence.clone());
            let custody = CustodyStatus::CustodyGrade {
                hook: receipt.hook.clone(),
                table: receipt.table,
                scope,
            };
            (*card, factor, custody, None)
        }
        (by_table, _) => {
            let reason = by_table
                .err()
                .unwrap_or(NonCustodyReason::LicensedTableMissing);
            // The refusal names the card of which the ticket was asked.
            let asked = licensed.map_or(&open.id, |table| &table.card.id);
            let refused = no_ticket(asked, reason);
            let refusal = ticket
                .is_some()
                .then(|| Refusal::try_from(&refused).expect("forl-qty raises 209"));
            let custody = CustodyStatus::NonCustody { reason };
            (open, open.equation(&inputs)?, custody, refusal)
        }
    };
    let std = card.std;
    let basis = VolumeBasis::new(VolumeStage::Gsv { std }, gov.basis.ideal.clone());
    let exact = Rational::from_int(gov.amount.value())
        .checked_mul(factor)?
        .checked_mul(seen.shell)?;
    let (_, event) = round_volume(card.rounding, exact, &basis)?;
    Ok(StandardVolume {
        card: card.id.clone(),
        factor,
        shell: seen.shell,
        event,
        custody,
        rights: RightsLabel::union([&card.rights, &rights]),
        refusal,
    })
}

/// GSV less the fraction `sw` of sediment and water: also for a volume that came as GSV and that no card may correct again.
pub fn to_nsv(
    gsv: &BasisVolumeAmount,
    sw: Rational,
    rule: RoundingRule,
) -> Result<(BasisVolumeAmount, RoundingEvent<BasisVolumeAmount>), QtyError> {
    let VolumeStage::Gsv { std } = gsv.basis.stage else {
        return Err(stage(&gsv.basis, "NSV"));
    };
    if gsv.amount.value() < 0 || sw.num() < 0 || sw.num().unsigned_abs() >= sw.den().get() {
        return wrong(
            "to_nsv",
            "a volume is not negative, and S&W is a fraction below 1",
        );
    }
    let dry = Rational::from_int(1).checked_sub(sw)?;
    let basis = VolumeBasis::new(VolumeStage::Nsv { std }, gsv.basis.ideal.clone());
    let exact = Rational::from_int(gsv.amount.value()).checked_mul(dry)?;
    round_volume(rule, exact, &basis)
}

/// How a [`ShrinkageCard`] works out what is lost (§57.4).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ShrinkMethod {
    /// `S = coefficient C (100 - C)^heavy_power G^gap_power` in volume percent, with `C` the percent of light volume and
    /// `G` how many °API it is lighter.
    PowerLaw {
        coefficient: f64,
        heavy_power: f64,
        gap_power: f64,
    },
}

impl ShrinkMethod {
    /// The published correlation for light hydrocarbons in crude oil (plan §14.9; ORC-07).
    pub const PUBLISHED: Self = Self::PowerLaw {
        coefficient: 4.86e-8,
        heavy_power: 0.819,
        gap_power: 2.28,
    };

    fn percent(self, light: f64, gap: f64) -> f64 {
        let Self::PowerLaw {
            coefficient,
            heavy_power,
            gap_power,
        } = self;
        if light == 0.0 || light == 100.0 || gap == 0.0 {
            return 0.0;
        }
        coefficient * light * det::pow(100.0 - light, heavy_power) * det::pow(gap, gap_power)
    }
}

/// The rule by which a light and a heavy volume are less when they are one (FE-01, §57.4).
#[derive(Clone, Debug, PartialEq)]
pub struct ShrinkageCard {
    id: ShrinkageCardId,
    light: StreamClass,
    heavy: StreamClass,
    method: ShrinkMethod,
    domain: ValidityBox,
    source: StandardRef,
}

/// One side of a blend: a standard volume, what kind of stream it is, and its gravity.
#[derive(Clone, Debug, PartialEq)]
pub struct BlendPart {
    pub class: StreamClass,
    pub volume: BasisVolumeAmount,
    pub gravity: Quantity<ApiGravityDim, NoBasis>,
}

/// What a blend comes to, and what it lost. The two are the ideal volume, exactly.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Blended {
    event: RoundingEvent<BasisVolumeAmount>,
    shrinkage: Amount<MicroBblUnit>,
}

impl Blended {
    /// Its basis names the card.
    #[must_use]
    pub const fn volume(&self) -> &BasisVolumeAmount {
        self.event.rounded()
    }

    #[must_use]
    pub const fn event(&self) -> &RoundingEvent<BasisVolumeAmount> {
        &self.event
    }

    /// How much less the volume is than the two were. It is shown and never put back.
    #[must_use]
    pub const fn shrinkage(&self) -> Amount<MicroBblUnit> {
        self.shrinkage
    }
}

impl ShrinkageCard {
    /// Refuses a box that does not have exactly the [`SHRINK_INPUTS`], or that begins below nothing or ends above all.
    pub fn new(
        id: ShrinkageCardId,
        [light, heavy]: [StreamClass; 2],
        method: ShrinkMethod,
        domain: ValidityBox,
        source: StandardRef,
    ) -> Result<Self, QtyError> {
        domain.require(&SHRINK_INPUTS)?;
        let ShrinkMethod::PowerLaw {
            coefficient,
            heavy_power,
            gap_power,
        } = method;
        for (part, field) in [
            (coefficient, "ShrinkMethod.coefficient"),
            (heavy_power, "ShrinkMethod.heavy_power"),
            (gap_power, "ShrinkMethod.gap_power"),
        ] {
            if canonical_f64(part, field)? <= 0.0 {
                return wrong(
                    field,
                    "a blend shrinks by a positive law, or needs no such card",
                );
            }
        }
        let ends = |input| domain.range(input).map_or((0.0, 0.0), ValidRange::ends);
        if ends(LIGHT).0 < 0.0 || ends(LIGHT).1 > 100.0 || ends(GAP).0 < 0.0 {
            return wrong(
                "ShrinkageCard.domain",
                "the light part is 0 to 100 percent, and no heavier than the heavy one",
            );
        }
        Ok(Self {
            id,
            light,
            heavy,
            method,
            domain,
            source,
        })
    }

    #[must_use]
    pub const fn id(&self) -> &ShrinkageCardId {
        &self.id
    }

    #[must_use]
    pub const fn source(&self) -> &StandardRef {
        &self.source
    }

    /// The standard volume of a light and a heavy one in one tank, rounded by `rule`. Two ideal volumes become a real one by
    /// this and by nothing else. Refuses two volumes at different standard conditions (105), a stream that the card is not
    /// for, and a blend outside the card's box (106).
    pub fn blend(
        &self,
        light: &BlendPart,
        heavy: &BlendPart,
        rule: RoundingRule,
    ) -> Result<Blended, QtyError> {
        if light.class != self.light || heavy.class != self.heavy {
            return Err(QtyError::OutsideValidityBox {
                card: self.id.as_str().into(),
                detail: format!(
                    "it is for {} into {}, not for {} into {}",
                    self.light, self.heavy, light.class, heavy.class
                ),
            });
        }
        let stage = light.volume.basis.stage;
        if stage != heavy.volume.basis.stage {
            return Err(QtyError::BasisMismatch {
                law: QtyLaw::InvQty01,
                detail: format!(
                    "a {} and a {} at different conditions are no blend",
                    stage.name(),
                    heavy.volume.basis.stage.name()
                ),
            });
        }
        if matches!(stage, VolumeStage::Tov { .. } | VolumeStage::Gov { .. }) {
            return Err(QtyError::BasisMismatch {
                law: QtyLaw::InvQty01,
                detail: format!("a {} is no standard volume", stage.name()),
            });
        }
        let (a, b) = (light.volume.amount, heavy.volume.amount);
        let ideal = a.checked_add(b)?;
        if a.value() < 0 || b.value() < 0 || ideal.value() == 0 {
            return wrong(
                "ShrinkageCard.blend",
                "no part is negative, and there is something to blend",
            );
        }
        let percent = 100.0 * a.value() as f64 / ideal.value() as f64;
        let gap = light.gravity.value() - heavy.gravity.value();
        self.domain.check(self.id.as_str(), LIGHT, percent)?;
        self.domain.check(self.id.as_str(), GAP, gap)?;
        let lost = canonical_f64(self.method.percent(percent, gap) / 100.0, "shrinkage")?;
        if lost >= 1.0 {
            return wrong("ShrinkageCard.blend", "a blend does not shrink to nothing");
        }
        let lost = exact(ideal.value() as f64 * lost)?;
        let kept = Rational::from_int(ideal.value()).checked_sub(lost)?;
        let card = self.id.clone();
        let basis = VolumeBasis::new(stage, Ideality::ShrinkageCorrected { card });
        let (volume, event) = round_volume(rule, kept, &basis)?;
        Ok(Blended {
            shrinkage: ideal.checked_sub(volume.amount)?,
            event,
        })
    }
}

/// The sum of the volumes that the components would have by themselves at 60 °F (FE-01, §14.9). It adds up because it is
/// ideal, and it is not what a tank holds: it is no [`ConservedUnit`](crate::ConservedUnit), so it does not enter a balance,
///
/// ```compile_fail,E0277
/// let ideal = forl_qty::Amount::<forl_qty::MicroBblUnit>::new(1);
/// forl_qty::imbalance(&[ideal], &[ideal]);
/// ```
///
/// where a mass does:
///
/// ```
/// let mass = forl_qty::Amount::<forl_qty::MilliKgVac>::new(1);
/// assert_eq!(forl_qty::imbalance(&[mass], &[mass]).unwrap().value(), 0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct IdealVol60Account {
    amount: Amount<MicroBblUnit>,
}

impl IdealVol60Account {
    pub fn new(amount: Amount<MicroBblUnit>) -> Result<Self, QtyError> {
        if amount.value() < 0 {
            return wrong("IdealVol60Account", "an ideal volume is not negative");
        }
        Ok(Self { amount })
    }

    /// What two streams would have side by side.
    pub fn checked_add(self, other: Self) -> Result<Self, QtyError> {
        Self::new(self.amount.checked_add(other.amount)?)
    }

    /// With the basis that says so. Whatever settles or balances volumes refuses it (101), and a [`ShrinkageCard`] makes a
    /// standard volume of two.
    #[must_use]
    pub const fn volume(self) -> BasisVolumeAmount {
        let std = StdTemp::Std60F;
        BasisVolumeAmount {
            amount: self.amount,
            basis: VolumeBasis::new(VolumeStage::Gsv { std }, Ideality::IdealVol60),
        }
    }
}
