//! §57.4 volume stages, `VolumeBasis`, `MassMedium` and `HeatingValueBasis`,
//! and BD-044 `VcfRuleCard` / `ShrinkageCard` / `IdealVol60` non-conserved accounting (BD-043.2, BD-044).

use crate::exact::{BasisVolumeAmount, Rational};
use crate::money::{RoundingEvent, RoundingPoint, RoundingRule, round_volume};
use crate::unit::{
    BasisTag, FormId, MeasureUnitId, NoBasis, QtyError, QtyLaw, Quantity, ShrinkageCardId,
    canonical_f64,
};
use crate::units::{DensityDim, MassDim};
use forl_types::{DecodeErrorKind, Decoder, Digest32, Encoder, Refusal};

/// Observed liquid temperature in millikelvin (`t_mk > 0`); unit enters digest (DR-X2-11).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObservedTemp {
    t_mk: i64,
}

impl ObservedTemp {
    pub fn from_millikelvin(t_mk: i64) -> Result<Self, QtyError> {
        if t_mk <= 0 {
            return Err(QtyError::InvalidDomain {
                field: "ObservedTemp.t_mk",
                detail: "temperature in millikelvin must be strictly positive",
            });
        }
        Ok(Self { t_mk })
    }

    /// To the nearest millikelvin. The digest holds the kelvin, so 20 °C and 20 °F never look alike (DR-X2-11).
    pub fn from_celsius(temp_c: f64) -> Result<Self, QtyError> {
        let scaled = ((canonical_f64(temp_c, "temp_c")? + 273.15) * 1000.0).round();
        if scaled <= 0.0 || scaled >= (i64::MAX as f64) {
            return Err(QtyError::InvalidDomain {
                field: "ObservedTemp.temp_c",
                detail: "temperature out of representable positive millikelvin range",
            });
        }
        Self::from_millikelvin(scaled as i64)
    }

    pub fn from_fahrenheit(temp_f: f64) -> Result<Self, QtyError> {
        let temp_f = canonical_f64(temp_f, "temp_f")?;
        let kelvin = (temp_f - 32.0) * (5.0 / 9.0) + 273.15;
        let scaled = (kelvin * 1000.0).round();
        if !scaled.is_finite() || scaled <= 0.0 || scaled >= (i64::MAX as f64) {
            return Err(QtyError::InvalidDomain {
                field: "ObservedTemp.temp_f",
                detail: "temperature out of representable positive millikelvin range",
            });
        }
        Self::from_millikelvin(scaled as i64)
    }

    #[must_use]
    pub const fn millikelvin(self) -> i64 {
        self.t_mk
    }

    #[must_use]
    pub fn fahrenheit(self) -> f64 {
        let k = (self.t_mk as f64) / 1000.0;
        (k - 273.15) * 1.8 + 32.0
    }
}

/// Standard reference temperature (§57.4). No constructor defaults silently.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StdTemp {
    Std60F,
    Std15C,
}

impl StdTemp {
    #[must_use]
    pub const fn fahrenheit(self) -> f64 {
        match self {
            Self::Std60F => 60.0,
            Self::Std15C => 59.0,
        }
    }
}

/// Derived water-inclusion view of a [`VolumeStage`]. Never stored separately.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaterBasis {
    IncludesFreeWater,
    ExcludesFreeWater,
    ExcludesFreeWaterAndSw,
}

/// Derived temperature view of a [`VolumeStage`]. Never stored separately.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TempBasis {
    Observed(ObservedTemp),
    Standard(StdTemp),
}

/// The ONLY four legal volume states (§57.4, EDR C07).
///
/// Contradictory combinations (e.g., standard-temperature TOV or observed-temperature GSV)
/// are unrepresentable by construction:
///
/// ```compile_fail,E0559
/// fn net_at_the_tank(t_obs: forl_qty::ObservedTemp) -> forl_qty::VolumeStage {
///     forl_qty::VolumeStage::Nsv { t_obs }
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum VolumeStage {
    /// Total Observed Volume at observed temperature (includes free water and S&W).
    Tov { t_obs: ObservedTemp },
    /// Gross Observed Volume at observed temperature (free water deducted).
    Gov { t_obs: ObservedTemp },
    /// Gross Standard Volume at standard temperature (VCF applied to GOV).
    Gsv { std: StdTemp },
    /// Net Standard Volume at standard temperature (S&W deducted from GSV).
    Nsv { std: StdTemp },
}

impl VolumeStage {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Tov { .. } => "TOV",
            Self::Gov { .. } => "GOV",
            Self::Gsv { .. } => "GSV",
            Self::Nsv { .. } => "NSV",
        }
    }

    #[must_use]
    pub const fn water(self) -> WaterBasis {
        match self {
            Self::Tov { .. } => WaterBasis::IncludesFreeWater,
            Self::Gov { .. } | Self::Gsv { .. } => WaterBasis::ExcludesFreeWater,
            Self::Nsv { .. } => WaterBasis::ExcludesFreeWaterAndSw,
        }
    }

    #[must_use]
    pub const fn temp(self) -> TempBasis {
        match self {
            Self::Tov { t_obs } | Self::Gov { t_obs } => TempBasis::Observed(t_obs),
            Self::Gsv { std } | Self::Nsv { std } => TempBasis::Standard(std),
        }
    }
}

/// Volume ideality (§57.4, BD-044).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Ideality {
    /// Component-sum ideal volume at 60 °F: explicitly non-conserved (INV-QTY-02).
    IdealVol60,
    /// Directly metered or tank-gauged physical volume.
    Measured,
    /// Blend volume adjusted by an explicit shrinkage card.
    ShrinkageCorrected { card: ShrinkageCardId },
}

/// Complete basis tag for a liquid volume (§57.4).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VolumeBasis {
    pub stage: VolumeStage,
    pub ideal: Ideality,
}

impl VolumeBasis {
    #[must_use]
    pub const fn new(stage: VolumeStage, ideal: Ideality) -> Self {
        Self { stage, ideal }
    }

    /// Enforce INV-QTY-02: `IdealVol60` is never admitted to a conserved volume reconciliation.
    pub fn require_conserved_account(&self) -> Result<(), QtyError> {
        if matches!(self.ideal, Ideality::IdealVol60) {
            return Err(QtyError::IdealVolumeNotConserved);
        }
        Ok(())
    }
}

impl BasisTag for VolumeBasis {
    fn encode_basis(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        enc.field(self.stage.name().as_bytes());
        match self.stage.temp() {
            TempBasis::Observed(t) => {
                enc.field(b"obs_mk");
                enc.field(&t.millikelvin().to_le_bytes());
            }
            TempBasis::Standard(StdTemp::Std60F) => enc.field(b"std60f"),
            TempBasis::Standard(StdTemp::Std15C) => enc.field(b"std15c"),
        }
        match &self.ideal {
            Ideality::IdealVol60 => enc.field(b"ideal_vol_60"),
            Ideality::Measured => enc.field(b"measured"),
            Ideality::ShrinkageCorrected { card } => {
                enc.field(b"shrinkage_corrected");
                enc.field(card.as_str().as_bytes());
            }
        }
        enc.into_bytes()
    }

    fn decode_basis(bytes: &[u8]) -> Result<Self, QtyError> {
        let mut d = Decoder::new("forl.qty.volume_basis", bytes);
        let stage = d.text()?;
        let stage_unknown = d.error(DecodeErrorKind::InvalidValue);
        let temp = match d.text()? {
            "obs_mk" => {
                let t_obs = ObservedTemp::from_millikelvin(i64::from_le_bytes(d.fixed()?));
                TempBasis::Observed(t_obs.map_err(|_| d.error(DecodeErrorKind::InvalidValue))?)
            }
            "std60f" => TempBasis::Standard(StdTemp::Std60F),
            "std15c" => TempBasis::Standard(StdTemp::Std15C),
            _ => return Err(d.error(DecodeErrorKind::InvalidValue).into()),
        };
        let ideal = match d.text()? {
            "ideal_vol_60" => Ideality::IdealVol60,
            "measured" => Ideality::Measured,
            "shrinkage_corrected" => Ideality::ShrinkageCorrected {
                card: ShrinkageCardId::parse(d.text()?)
                    .map_err(|_| d.error(DecodeErrorKind::InvalidValue))?,
            },
            _ => return Err(d.error(DecodeErrorKind::InvalidValue).into()),
        };
        d.finish()?;
        let stage = match (stage, temp) {
            ("TOV", TempBasis::Observed(t_obs)) => VolumeStage::Tov { t_obs },
            ("GOV", TempBasis::Observed(t_obs)) => VolumeStage::Gov { t_obs },
            ("GSV", TempBasis::Standard(std)) => VolumeStage::Gsv { std },
            ("NSV", TempBasis::Standard(std)) => VolumeStage::Nsv { std },
            // Whole and readable, but no volume can be in that state (EDR C07).
            ("TOV" | "GOV" | "GSV" | "NSV", temp) => {
                return Err(QtyError::BasisMismatch {
                    law: QtyLaw::InvQty01,
                    detail: format!("a {stage} contradicts the temperature {temp:?}"),
                });
            }
            _ => return Err(stage_unknown.into()),
        };
        Ok(Self { stage, ideal })
    }
}

/// Reporting convention governing custody/regulatory rounding (§57.4). A function that gives an `f64` only checks by it
/// whether a ticket may be written. [`VcfRuleCard::custody_ticket`] works the ticket out and rounds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReportingConvention {
    CustodyTicket { rounding: RoundingRule },
    Regulatory { form: FormId },
    Internal,
}

/// Mass buoyancy medium (§57.4, INV-QTY-08): the basis of a mass that was weighed. Vacuum and InAir masses never mix
/// implicitly, nor do two that were weighed in different air.
#[derive(Clone, Copy, Debug)]
pub enum MassMedium {
    Vacuum,
    InAir {
        rho_air_kg_m3: f64,
        rho_weights_kg_m3: f64,
    },
}

impl MassMedium {
    /// The densities of the air and of the weights, bit for bit, or none in vacuum. Adding zero makes -0.0 the plain zero.
    fn densities(&self) -> Option<[u64; 2]> {
        match self {
            Self::Vacuum => None,
            Self::InAir {
                rho_air_kg_m3,
                rho_weights_kg_m3,
            } => Some([rho_air_kg_m3, rho_weights_kg_m3].map(|rho| (rho + 0.0).to_bits())),
        }
    }
}

impl PartialEq for MassMedium {
    fn eq(&self, other: &Self) -> bool {
        self.densities() == other.densities()
    }
}

impl Eq for MassMedium {}

impl BasisTag for MassMedium {
    const LAW: QtyLaw = QtyLaw::InvQty08;

    fn check(&self) -> Result<(), QtyError> {
        let Self::InAir {
            rho_air_kg_m3,
            rho_weights_kg_m3,
        } = *self
        else {
            return Ok(());
        };
        let rho_air = canonical_f64(rho_air_kg_m3, "rho_air_kg_m3")?;
        let rho_weights = canonical_f64(rho_weights_kg_m3, "rho_weights_kg_m3")?;
        if rho_air < 0.0 || rho_weights <= rho_air {
            return Err(QtyError::InvalidDomain {
                field: "MassMedium",
                detail: "densities must satisfy 0 <= rho_air < rho_weights",
            });
        }
        Ok(())
    }

    fn encode_basis(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        match self.densities() {
            None => enc.field(b"vacuum"),
            Some(densities) => {
                enc.field(b"in_air");
                for density in densities {
                    enc.field(&density.to_le_bytes());
                }
            }
        }
        enc.into_bytes()
    }

    fn decode_basis(bytes: &[u8]) -> Result<Self, QtyError> {
        let mut d = Decoder::new("forl.qty.mass_medium", bytes);
        let medium = match d.text()? {
            "vacuum" => Self::Vacuum,
            "in_air" => {
                let [rho_air_kg_m3, rho_weights_kg_m3] =
                    [d.fixed()?, d.fixed()?].map(|b| f64::from_bits(u64::from_le_bytes(b)));
                Self::InAir {
                    rho_air_kg_m3,
                    rho_weights_kg_m3,
                }
            }
            _ => return Err(d.error(DecodeErrorKind::InvalidValue).into()),
        };
        let bad = d.error(DecodeErrorKind::InvalidValue);
        d.finish()?;
        // The bytes have to be those that it encodes to, so a minus zero is no air.
        if medium.check().is_err() || medium.encode_basis() != bytes {
            return Err(bad.into());
        }
        Ok(medium)
    }
}

impl Quantity<MassDim, MassMedium> {
    /// The mass in vacuum of a liquid that was weighed in air (INV-QTY-08). A mass in vacuum is refused (105): its buoyancy
    /// is out already.
    pub fn in_vacuum(&self, liquid: &Quantity<DensityDim, NoBasis>) -> Result<Self, QtyError> {
        let density = liquid.unit().row().to_base(liquid.value());
        let mass = mass_in_air_to_vacuum(self.value(), *self.basis(), density)?;
        let unit: MeasureUnitId = self.unit().clone();
        Self::new(mass, unit, MassMedium::Vacuum)
    }
}

/// Convert apparent mass in air to mass in vacuum (INV-QTY-08, W-QTY-3).
///
/// `m_vac = m_air * (1 - rho_air / rho_weights) / (1 - rho_air / rho_liq)`.
/// With `rho_air = 1.2`, `rho_weights = 8000`, `rho_liq = 850` kg/m³, ratio ≈ `1.00126`.
pub fn mass_in_air_to_vacuum(
    mass_air: f64,
    medium: MassMedium,
    rho_liq_kg_m3: f64,
) -> Result<f64, QtyError> {
    let mass_air = canonical_f64(mass_air, "mass_air")?;
    let rho_liq = canonical_f64(rho_liq_kg_m3, "rho_liq_kg_m3")?;
    if rho_liq <= 0.0 {
        return Err(QtyError::InvalidDomain {
            field: "rho_liq_kg_m3",
            detail: "liquid density must be positive",
        });
    }
    medium.check()?;
    match medium {
        MassMedium::Vacuum => Err(QtyError::BasisMismatch {
            law: QtyLaw::InvQty08,
            detail: "input mass is already in vacuum; refusing duplicate buoyancy conversion"
                .into(),
        }),
        MassMedium::InAir {
            rho_air_kg_m3,
            rho_weights_kg_m3,
        } => {
            let rho_air = canonical_f64(rho_air_kg_m3, "rho_air_kg_m3")?;
            let rho_w = canonical_f64(rho_weights_kg_m3, "rho_weights_kg_m3")?;
            if rho_liq <= rho_air {
                return Err(QtyError::InvalidDomain {
                    field: "MassMedium",
                    detail: "the liquid must be heavier than the air",
                });
            }
            let ratio = (1.0 - rho_air / rho_w) / (1.0 - rho_air / rho_liq);
            canonical_f64(mass_air * ratio, "mass_vac")
        }
    }
}

/// Heating-value basis (§57.4, P1 ruling S1 G02-41): HHV and LHV never mix.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HeatingValueBasis {
    Hhv,
    Lhv,
}

impl BasisTag for HeatingValueBasis {
    fn encode_basis(&self) -> Vec<u8> {
        match self {
            Self::Hhv => b"hhv".to_vec(),
            Self::Lhv => b"lhv".to_vec(),
        }
    }

    fn decode_basis(bytes: &[u8]) -> Result<Self, QtyError> {
        match bytes {
            b"hhv" => Ok(Self::Hhv),
            b"lhv" => Ok(Self::Lhv),
            _ => Err(Decoder::new("forl.qty.heating_value_basis", bytes)
                .error(DecodeErrorKind::InvalidValue)
                .into()),
        }
    }
}

/// Provenance grade of a [`VcfRuleCard`] (FE-01, BD-044).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VcfCardGrade {
    /// Open thermal-expansion equation (internal/planning/model use; NOT custody-ticket grade).
    OpenEquation,
    /// User-supplied licensed custody table (e.g., site-owned API MPMS Ch. 11.1 table).
    LicensedCustodyTable,
}

/// Volume Correction Factor (VCF) rule card (FE-01, BD-044).
///
/// Strictly advances volumes along `TOV -> GOV -> GSV -> NSV`; refuses backwards or
/// duplicate transitions (e.g. `GSV -> GSV`) and refuses custody-ticket settlement on
/// an [`VcfCardGrade::OpenEquation`] card (INV-QTY-04).
#[derive(Clone, Debug, PartialEq)]
pub struct VcfRuleCard {
    pub card_id: String,
    pub grade: VcfCardGrade,
    pub std_temp: StdTemp,
    /// Thermal expansion coefficient alpha_60 (1 / °F).
    pub alpha_per_f: f64,
    /// Compressibility factor F (1 / psi).
    pub compressibility_per_psi: f64,
}

impl VcfRuleCard {
    pub fn new(
        card_id: impl Into<String>,
        grade: VcfCardGrade,
        std_temp: StdTemp,
        alpha_per_f: f64,
        compressibility_per_psi: f64,
    ) -> Result<Self, QtyError> {
        let card_id = card_id.into();
        if card_id.trim().is_empty() {
            return Err(QtyError::InvalidDomain {
                field: "VcfRuleCard.card_id",
                detail: "card_id must be non-empty",
            });
        }
        let alpha_per_f = canonical_f64(alpha_per_f, "alpha_per_f")?;
        let compressibility_per_psi =
            canonical_f64(compressibility_per_psi, "compressibility_per_psi")?;
        if alpha_per_f <= 0.0 || compressibility_per_psi < 0.0 {
            return Err(QtyError::InvalidDomain {
                field: "VcfRuleCard",
                detail: "alpha_per_f must be positive and compressibility non-negative",
            });
        }
        Ok(Self {
            card_id,
            grade,
            std_temp,
            alpha_per_f,
            compressibility_per_psi,
        })
    }

    /// Open thermal correction factor `CTL = exp(-alpha * dT * (1 + 0.8 * alpha * dT))`.
    pub fn ctl(&self, t_obs: ObservedTemp) -> Result<f64, QtyError> {
        let dt = t_obs.fahrenheit() - self.std_temp.fahrenheit();
        let exponent = -self.alpha_per_f * dt * (1.0 + 0.8 * self.alpha_per_f * dt);
        canonical_f64(fs_math::det::exp(exponent), "ctl")
    }

    /// Pressure correction factor `CPL = 1 / (1 - F * dP_psi)`.
    pub fn cpl(&self, gauge_pressure_psi: f64) -> Result<f64, QtyError> {
        let dp = canonical_f64(gauge_pressure_psi, "gauge_pressure_psi")?;
        if dp < 0.0 {
            return Err(QtyError::InvalidDomain {
                field: "gauge_pressure_psi",
                detail: "gauge pressure delta must be non-negative",
            });
        }
        let denom = 1.0 - self.compressibility_per_psi * dp;
        if denom <= 0.0 {
            return Err(QtyError::InvalidDomain {
                field: "gauge_pressure_psi",
                detail: "compressibility denominator must remain positive",
            });
        }
        canonical_f64(1.0 / denom, "cpl")
    }

    /// Advance `TOV -> GOV` by deducting free water at the same observed temperature.
    pub fn tov_to_gov(
        tov_bbl: f64,
        basis: &VolumeBasis,
        free_water_bbl: f64,
    ) -> Result<(f64, VolumeBasis), QtyError> {
        let VolumeStage::Tov { t_obs } = basis.stage else {
            return Err(QtyError::StageTransitionIllegal {
                from: basis.stage.name(),
                to: "GOV",
            });
        };
        let tov = canonical_f64(tov_bbl, "tov_bbl")?;
        let fw = canonical_f64(free_water_bbl, "free_water_bbl")?;
        if fw < 0.0 || fw > tov {
            return Err(QtyError::InvalidDomain {
                field: "free_water_bbl",
                detail: "free water must lie in [0, TOV]",
            });
        }
        Ok((
            canonical_f64(tov - fw, "gov_bbl")?,
            VolumeBasis::new(VolumeStage::Gov { t_obs }, basis.ideal.clone()),
        ))
    }

    /// Advance `GOV -> GSV` using this card's own `ctl(t_obs)` and `cpl(gauge_pressure_psi)`.
    pub fn gov_to_gsv(
        &self,
        gov_bbl: f64,
        basis: &VolumeBasis,
        gauge_pressure_psi: f64,
        convention: &ReportingConvention,
    ) -> Result<(f64, VolumeBasis), QtyError> {
        let VolumeStage::Gov { t_obs } = basis.stage else {
            return Err(QtyError::StageTransitionIllegal {
                from: basis.stage.name(),
                to: "GSV",
            });
        };
        let ctl = self.ctl(t_obs)?;
        let cpl = self.cpl(gauge_pressure_psi)?;
        self.gov_to_gsv_with_factors(gov_bbl, basis, ctl, cpl, convention)
    }

    /// Advance `GOV -> GSV` using explicit `(ctl, cpl)` factors (or card-computed factors).
    /// Refuses duplicate VCF (`GSV -> GSV`, `NSV -> GSV`) and refuses custody tickets on open equations.
    pub fn gov_to_gsv_with_factors(
        &self,
        gov_bbl: f64,
        basis: &VolumeBasis,
        ctl: f64,
        cpl: f64,
        convention: &ReportingConvention,
    ) -> Result<(f64, VolumeBasis), QtyError> {
        let VolumeStage::Gov { .. } = basis.stage else {
            return Err(QtyError::StageTransitionIllegal {
                from: basis.stage.name(),
                to: "GSV",
            });
        };
        if matches!(convention, ReportingConvention::CustodyTicket { .. }) {
            self.require_custody(basis)?;
        }
        let gov = canonical_f64(gov_bbl, "gov_bbl")?;
        let ctl = canonical_f64(ctl, "ctl")?;
        let cpl = canonical_f64(cpl, "cpl")?;
        if gov < 0.0 || ctl <= 0.0 || cpl <= 0.0 {
            return Err(QtyError::InvalidDomain {
                field: "gov_to_gsv",
                detail: "GOV must be >= 0 and CTL/CPL must be > 0",
            });
        }
        let gsv = canonical_f64(gov * ctl * cpl, "gsv_bbl")?;
        Ok((
            gsv,
            VolumeBasis::new(VolumeStage::Gsv { std: self.std_temp }, basis.ideal.clone()),
        ))
    }

    /// Whether this card may settle a sale (INV-QTY-04), and of a volume that a tank holds (INV-QTY-02).
    fn require_custody(&self, basis: &VolumeBasis) -> Result<(), QtyError> {
        basis.require_conserved_account()?;
        if self.grade != VcfCardGrade::LicensedCustodyTable {
            return Err(QtyError::CustodyCardRequired {
                detail: format!(
                    "card {:?} is OpenEquation; custody ticket requires LicensedCustodyTable",
                    self.card_id
                ),
            });
        }
        Ok(())
    }

    /// The standard volumes of a custody ticket, in whole micro-barrels (W-QTY-2). `ctpl` is the licensed table's factor
    /// for temperature and pressure, and `sw` the fraction of sediment and water. The net volume is taken from the gross
    /// one that the ticket shows. `rule` rounds both, and has to be a rule for a ticket.
    pub fn custody_ticket(
        &self,
        gov: &BasisVolumeAmount,
        ctpl: Rational,
        sw: Rational,
        rule: RoundingRule,
    ) -> Result<CustodyTicket, QtyError> {
        let VolumeStage::Gov { .. } = gov.basis.stage else {
            return Err(QtyError::StageTransitionIllegal {
                from: gov.basis.stage.name(),
                to: "GSV",
            });
        };
        self.require_custody(&gov.basis)?;
        let wrong = |field, detail| Err(QtyError::InvalidDomain { field, detail });
        if rule.at != RoundingPoint::CustodyTicket {
            return wrong(
                "RoundingRule.at",
                "a ticket is rounded at the custody ticket",
            );
        }
        if gov.amount.value() < 0 || ctpl.num() <= 0 {
            return wrong("gov_to_gsv", "GOV must be >= 0 and CTPL must be > 0");
        }
        if sw.num() < 0 || sw.num().unsigned_abs() >= sw.den().get() {
            return wrong("sw", "S&W fraction must lie in [0, 1)");
        }
        let std = self.std_temp;
        let volume = |of: i128, factor: Rational, stage| {
            let basis = VolumeBasis::new(stage, gov.basis.ideal.clone());
            round_volume(rule, Rational::from_int(of).checked_mul(factor)?, &basis)
        };
        let (shown, gsv) = volume(gov.amount.value(), ctpl, VolumeStage::Gsv { std })?;
        let dry = Rational::from_int(1).checked_sub(sw)?;
        let (_, nsv) = volume(shown.amount.value(), dry, VolumeStage::Nsv { std })?;
        Ok(CustodyTicket { gsv, nsv })
    }

    /// Advance `GSV -> NSV` by deducting sediment & water fraction (`sw_fraction` in `[0, 1)`).
    pub fn gsv_to_nsv(
        gsv_bbl: f64,
        basis: &VolumeBasis,
        sw_fraction: f64,
    ) -> Result<(f64, VolumeBasis), QtyError> {
        let VolumeStage::Gsv { std } = basis.stage else {
            return Err(QtyError::StageTransitionIllegal {
                from: basis.stage.name(),
                to: "NSV",
            });
        };
        let gsv = canonical_f64(gsv_bbl, "gsv_bbl")?;
        let sw = canonical_f64(sw_fraction, "sw_fraction")?;
        if !(0.0..1.0).contains(&sw) || gsv < 0.0 {
            return Err(QtyError::InvalidDomain {
                field: "sw_fraction",
                detail: "S&W fraction must lie in [0, 1) and GSV >= 0",
            });
        }
        let nsv = canonical_f64(gsv * (1.0 - sw), "nsv_bbl")?;
        Ok((
            nsv,
            VolumeBasis::new(VolumeStage::Nsv { std }, basis.ideal.clone()),
        ))
    }
}

/// The gross and the net standard volume of one custody ticket, each with what its rounding left out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustodyTicket {
    pub gsv: RoundingEvent<BasisVolumeAmount>,
    pub nsv: RoundingEvent<BasisVolumeAmount>,
}

/// Shrinkage rule card for light/heavy hydrocarbon blending (BD-044, API MPMS Ch. 12.3 form).
#[derive(Clone, Debug, PartialEq)]
pub struct ShrinkageCard {
    /// The id that an `Additivity::StdVolume` tag names.
    pub card_id: ShrinkageCardId,
    /// Open correlation coefficients `S_pct = coeff * c * (100 - c)^0.819 * (delta_api)^2.28`
    /// where `c` is light-component volume percent (`0..=100`).
    pub coeff: f64,
}

impl ShrinkageCard {
    /// Standard open API MPMS Ch. 12.3 correlation coefficient (`4.86e-8` for percent shrinkage).
    pub const fn open_default(card_id: ShrinkageCardId) -> Self {
        Self {
            card_id,
            coeff: 4.86e-8,
        }
    }

    /// Compute shrinkage fraction (dimensionless, in `[0, 0.2)`) for mixing light and heavy streams.
    pub fn shrinkage_fraction(
        &self,
        light_vol_bbl: f64,
        light_api: f64,
        heavy_vol_bbl: f64,
        heavy_api: f64,
    ) -> Result<f64, QtyError> {
        let coeff = canonical_f64(self.coeff, "ShrinkageCard.coeff")?;
        if coeff < 0.0 {
            return Err(QtyError::InvalidDomain {
                field: "ShrinkageCard.coeff",
                detail: "shrinkage coefficient must be non-negative",
            });
        }
        let vl = canonical_f64(light_vol_bbl, "light_vol_bbl")?;
        let vh = canonical_f64(heavy_vol_bbl, "heavy_vol_bbl")?;
        let al = canonical_f64(light_api, "light_api")?;
        let ah = canonical_f64(heavy_api, "heavy_api")?;
        if vl < 0.0 || vh < 0.0 {
            return Err(QtyError::InvalidDomain {
                field: "volumes",
                detail: "blend volumes must be non-negative with positive total",
            });
        }
        let total = canonical_f64(vl + vh, "total_vol_bbl")?;
        if total <= 0.0 {
            return Err(QtyError::InvalidDomain {
                field: "volumes",
                detail: "blend volumes must be non-negative with positive total",
            });
        }
        if al <= -131.5 || ah <= -131.5 {
            return Err(QtyError::InvalidDomain {
                field: "api_gravity",
                detail: "API gravity must exceed -131.5",
            });
        }
        let c = 100.0 * vl / total;
        let d_api = (al - ah).abs();
        if c == 0.0 || c == 100.0 || d_api == 0.0 || coeff == 0.0 {
            return Ok(0.0);
        }
        // Compute x^p cleanly via fs_math::det::exp(p * ln(x)).
        let pow_det = |base: f64, exp: f64| fs_math::det::exp(exp * fs_math::det::ln(base));
        let s_pct = coeff * c * pow_det(100.0 - c, 0.819) * pow_det(d_api, 2.28);
        let frac = canonical_f64(s_pct / 100.0, "shrinkage_fraction")?;
        if !(0.0..1.0).contains(&frac) {
            return Err(QtyError::InvalidDomain {
                field: "shrinkage_fraction",
                detail: "computed shrinkage fraction lies outside [0, 1)",
            });
        }
        Ok(frac)
    }

    /// Blend two standard-volume streams, returning `(shrinkage_corrected_bbl, shrinkage_loss_bbl, VolumeBasis)`.
    pub fn blend(
        &self,
        std: StdTemp,
        light_vol_bbl: f64,
        light_api: f64,
        heavy_vol_bbl: f64,
        heavy_api: f64,
    ) -> Result<(f64, f64, VolumeBasis), QtyError> {
        let frac = self.shrinkage_fraction(light_vol_bbl, light_api, heavy_vol_bbl, heavy_api)?;
        let ideal_sum = canonical_f64(light_vol_bbl + heavy_vol_bbl, "ideal_sum")?;
        let loss = canonical_f64(ideal_sum * frac, "shrinkage_loss")?;
        let actual = canonical_f64(ideal_sum - loss, "shrinkage_corrected_vol")?;
        let basis = VolumeBasis::new(
            VolumeStage::Gsv { std },
            Ideality::ShrinkageCorrected {
                card: self.card_id.clone(),
            },
        );
        Ok((actual, loss, basis))
    }
}

/// Non-conserved extensive ideal 60 °F volume account (§14.9, FE-01, BD-044).
///
/// Ideal volumes are additive under mixing (`mix`), because they are ideal, but may NEVER
/// enter a closed conservation balance (`assert_conserved_closure` always refuses INV-QTY-02).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IdealVol60Account {
    bbl: f64,
}

impl IdealVol60Account {
    pub fn new(bbl: f64) -> Result<Self, QtyError> {
        let bbl = canonical_f64(bbl, "IdealVol60Account.bbl")?;
        if bbl < 0.0 {
            return Err(QtyError::InvalidDomain {
                field: "IdealVol60Account.bbl",
                detail: "ideal volume must be non-negative",
            });
        }
        Ok(Self { bbl })
    }

    #[must_use]
    pub const fn bbl(self) -> f64 {
        self.bbl
    }

    #[must_use]
    pub fn basis(&self) -> VolumeBasis {
        VolumeBasis::new(
            VolumeStage::Gsv {
                std: StdTemp::Std60F,
            },
            Ideality::IdealVol60,
        )
    }

    /// Additive ideal mixing (explicitly NOT a conserved standard-volume blend).
    pub fn mix(self, other: Self) -> Result<Self, QtyError> {
        Self::new(self.bbl + other.bbl)
    }

    /// Refuses INV-QTY-02 unconditionally: `IdealVol60` is never reconciled as conserved.
    pub fn assert_conserved_closure(&self) -> Result<(), QtyError> {
        Err(QtyError::IdealVolumeNotConserved)
    }
}

/// Origin of a licensed API MPMS table hook (OPEN-OWN-04, BD-044).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LicensedTableSource {
    /// Bytes supplied by the operator/site under their own licence.
    UserSupplied,
    /// A bundled/default table — NEVER admitted for custody grade (OPEN-OWN-04).
    BundledDefault,
}

/// Pure S0 representation of a resolved API MPMS 11.1 table hook (no IO in S0; BD-044).
///
/// The S1/V host verifies the bytes' CAS digest before passing the evaluated `(ctl, cpl)`
/// factors and content digest across the S0 boundary.
#[derive(Clone, Debug, PartialEq)]
pub struct LicensedTableHook {
    pub hook_id: String,
    pub source: LicensedTableSource,
    pub table_digest: Digest32,
    pub ctl_factor: f64,
    pub cpl_factor: f64,
}

impl LicensedTableHook {
    pub fn user_supplied(
        hook_id: impl Into<String>,
        table_digest: Digest32,
        ctl_factor: f64,
        cpl_factor: f64,
    ) -> Result<Self, QtyError> {
        let hook = Self {
            hook_id: hook_id.into(),
            source: LicensedTableSource::UserSupplied,
            table_digest,
            ctl_factor,
            cpl_factor,
        };
        hook.validate_factors()?;
        Ok(hook)
    }

    pub fn validate_factors(&self) -> Result<(), QtyError> {
        if self.hook_id.trim().is_empty() {
            return Err(QtyError::InvalidDomain {
                field: "LicensedTableHook.hook_id",
                detail: "hook_id must be non-empty",
            });
        }
        if self.table_digest.as_bytes() == &[0u8; 32] {
            return Err(QtyError::InvalidDomain {
                field: "LicensedTableHook.table_digest",
                detail: "table_digest must be a non-zero content digest",
            });
        }
        let ctl = canonical_f64(self.ctl_factor, "LicensedTableHook.ctl_factor")?;
        let cpl = canonical_f64(self.cpl_factor, "LicensedTableHook.cpl_factor")?;
        if ctl <= 0.0 || cpl <= 0.0 {
            return Err(QtyError::InvalidDomain {
                field: "LicensedTableHook",
                detail: "licensed CTL and CPL factors must be strictly positive",
            });
        }
        Ok(())
    }
}

/// Custody provenance label carried on every BD-044 `VcfDelivery`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CustodyStatus {
    CustodyGrade {
        hook_id: String,
        table_digest: Digest32,
    },
    NonCustody {
        reason: &'static str,
    },
}

/// Result of a BD-044 `GOV -> GSV` VCF evaluation under OPEN-OWN-04.
///
/// When custody grade is requested without a user-supplied licensed table hook, the open-equation
/// GSV is still delivered labelled [`CustodyStatus::NonCustody`] alongside the registered
/// `209 custody_grade_without_licensed_table` refusal (§60.9).
#[derive(Clone, Debug, PartialEq)]
pub struct VcfDelivery {
    pub gsv_bbl: f64,
    pub basis: VolumeBasis,
    pub custody: CustodyStatus,
    pub refusal: Option<Refusal>,
}

impl VcfRuleCard {
    /// Advance `GOV -> GSV` with optional user-supplied licensed API MPMS 11.1 table hook (BD-044).
    ///
    /// - A `BundledDefault` hook is ALWAYS refused (no default table is ever substituted).
    /// - A `UserSupplied` hook delivers [`CustodyStatus::CustodyGrade`] with `refusal: None`.
    /// - Missing hook (`None`) computes the open equation, labels the result
    ///   [`CustodyStatus::NonCustody`], and attaches registered refusal `209`
    ///   (`custody_grade_without_licensed_table`, exit 3) whenever `convention` is
    ///   [`ReportingConvention::CustodyTicket`].
    pub fn gov_to_gsv_with_hook(
        &self,
        gov_bbl: f64,
        basis: &VolumeBasis,
        gauge_pressure_psi: f64,
        convention: &ReportingConvention,
        hook: Option<&LicensedTableHook>,
    ) -> Result<VcfDelivery, QtyError> {
        let VolumeStage::Gov { t_obs } = basis.stage else {
            return Err(QtyError::StageTransitionIllegal {
                from: basis.stage.name(),
                to: "GSV",
            });
        };
        let gov = canonical_f64(gov_bbl, "gov_bbl")?;
        if gov < 0.0 {
            return Err(QtyError::InvalidDomain {
                field: "gov_bbl",
                detail: "GOV must be non-negative",
            });
        }
        let p_gauge = canonical_f64(gauge_pressure_psi, "gauge_pressure_psi")?;
        if p_gauge < 0.0 {
            return Err(QtyError::InvalidDomain {
                field: "gauge_pressure_psi",
                detail: "gauge pressure must be non-negative",
            });
        }
        if matches!(convention, ReportingConvention::CustodyTicket { .. }) {
            basis.require_conserved_account()?;
        }
        let gsv_basis =
            VolumeBasis::new(VolumeStage::Gsv { std: self.std_temp }, basis.ideal.clone());

        if let Some(h) = hook {
            basis.require_conserved_account()?;
            h.validate_factors()?;
            if h.source == LicensedTableSource::BundledDefault {
                return Err(QtyError::CustodyCardRequired {
                    detail: format!(
                        "hook {:?} is BundledDefault; a default table is never substituted for custody grade (OPEN-OWN-04)",
                        h.hook_id
                    ),
                });
            }
            let gsv = canonical_f64(gov * h.ctl_factor * h.cpl_factor, "gsv_bbl")?;
            return Ok(VcfDelivery {
                gsv_bbl: gsv,
                basis: gsv_basis,
                custody: CustodyStatus::CustodyGrade {
                    hook_id: h.hook_id.clone(),
                    table_digest: h.table_digest,
                },
                refusal: None,
            });
        }

        let ctl = self.ctl(t_obs)?;
        let cpl = self.cpl(p_gauge)?;
        let gsv = canonical_f64(gov * ctl * cpl, "gsv_bbl")?;
        let refusal = if matches!(convention, ReportingConvention::CustodyTicket { .. }) {
            let r = Refusal::new(
                209,
                None,
                "forl-qty",
                format!(
                    "card {:?}: custody grade requested without a user-supplied API MPMS 11.1 hook; result delivered as NonCustody",
                    self.card_id
                ),
            )
            .map_err(|e| QtyError::CustodyCardRequired {
                detail: e.to_string(),
            })?;
            Some(r)
        } else {
            None
        };
        Ok(VcfDelivery {
            gsv_bbl: gsv,
            basis: gsv_basis,
            custody: CustodyStatus::NonCustody {
                reason: "no user-supplied API MPMS 11.1 licensed table hook (OPEN-OWN-04)",
            },
            refusal,
        })
    }
}
