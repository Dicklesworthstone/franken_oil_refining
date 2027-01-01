//! §57.4 volume stages, `VolumeBasis`, `MassMedium` and `HeatingValueBasis` (BD-043.2). The cards that lead from one volume
//! to the next are in `cards` (BD-044).

use crate::money::RoundingRule;
use crate::unit::{
    BasisTag, FormId, MeasureUnitId, NoBasis, QtyError, QtyLaw, Quantity, ShrinkageCardId,
    canonical_f64,
};
use crate::units::{DensityDim, MassDim};
use forl_types::{DecodeErrorKind, Decoder, Encoder};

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

/// Reporting convention governing custody/regulatory rounding (§57.4). [`to_gsv`](crate::to_gsv) writes a ticket only by the
/// rounding rule of its card.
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

    /// What this mass weighs in `air`, where the liquid floats a little: [`Self::in_vacuum`] the other way round. A mass that was weighed in air
    /// already is refused (105), and so is a vacuum that is given for air.
    pub fn in_air(
        &self,
        air: MassMedium,
        liquid: &Quantity<DensityDim, NoBasis>,
    ) -> Result<Self, QtyError> {
        self.basis()
            .require_same(&MassMedium::Vacuum, "a mass to be weighed in air")?;
        let density = liquid.unit().row().to_base(liquid.value());
        let vacuum_for_air = mass_in_air_to_vacuum(1.0, air, density)?;
        Self::new(self.value() / vacuum_for_air, self.unit().clone(), air)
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
