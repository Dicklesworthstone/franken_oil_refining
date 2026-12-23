//! Projected crude-preheat fouling models (§16.4, §21.5, BD-112.1).
pub mod preheat;

use forl_qty::det;
use forl_types::{C1Float, DecodeError, Decoder, Digest32, Encoder, SimDurationNs};

const SCHEMA: &str = "forl.fouling-card.provisional.v1";
const GAS_CONSTANT_J_PER_MOL_K: f64 = 8.314_462_618_153_24; // numbers: exact

/// Exponents are card data. The form chooses the temperature and removal law. The film is taken at 0.55 of the way from the
/// bulk to the wall (Chambon et al., "Fouling in the crude oil distillation preheat train", Heat Exchanger Fouling and Cleaning
/// 2015, p. 75, Eq. 3). Polley's law is printed in three ways; this one is that of Processes 2023, 11, 1036 (Table 2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FoulingForm {
    EbertPanchal1997 {
        beta: f64,
    },
    Panchal1999 {
        re_exp: f64,
        pr_exp: f64,
    },
    Polley2002 {
        re_exp: f64,
        pr_exp: f64,
        removal_re_exp: f64,
    },
}

impl FoulingForm {
    fn powers(self) -> (f64, f64) {
        match self {
            Self::EbertPanchal1997 { beta } => (beta, 0.0),
            Self::Panchal1999 { re_exp, pr_exp } | Self::Polley2002 { re_exp, pr_exp, .. } => {
                (re_exp, pr_exp)
            }
        }
    }

    fn encode(self) -> Vec<u8> {
        let mut out = Encoder::new();
        match self {
            Self::EbertPanchal1997 { beta } => {
                out.field(b"EbertPanchal1997");
                C1Float::new(beta).encode(&mut out);
            }
            Self::Panchal1999 { re_exp, pr_exp } => {
                out.field(b"Panchal1999");
                for value in [re_exp, pr_exp] {
                    C1Float::new(value).encode(&mut out);
                }
            }
            Self::Polley2002 {
                re_exp,
                pr_exp,
                removal_re_exp,
            } => {
                out.field(b"Polley2002");
                for value in [re_exp, pr_exp, removal_re_exp] {
                    C1Float::new(value).encode(&mut out);
                }
            }
        }
        out.into_bytes()
    }

    fn decode(bytes: &[u8]) -> Result<Self, FoulingError> {
        let mut input = Decoder::new(SCHEMA, bytes);
        let name = input.text().map_err(FoulingError::Decode)?;
        let form = match name {
            "EbertPanchal1997" => Self::EbertPanchal1997 {
                beta: scalar(&mut input)?,
            },
            "Panchal1999" => Self::Panchal1999 {
                re_exp: scalar(&mut input)?,
                pr_exp: scalar(&mut input)?,
            },
            "Polley2002" => Self::Polley2002 {
                re_exp: scalar(&mut input)?,
                pr_exp: scalar(&mut input)?,
                removal_re_exp: scalar(&mut input)?,
            },
            _ => return Err(FoulingError::UndeclaredForm),
        };
        input.finish().map_err(FoulingError::Decode)?;
        Ok(form)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum FoulingError {
    InvalidCard,
    UndeclaredForm,
    InvalidConditions,
    /// The temperature in the exponential lies outside the card's range.
    OutsideRange,
    InvalidResistance,
    DifferentCard,
    NegativeInterval,
    NumericalRange,
    Decode(DecodeError),
}

impl FoulingError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidCard | Self::UndeclaredForm | Self::Decode(_) => Some(902),
            Self::InvalidConditions | Self::OutsideRange | Self::NumericalRange => Some(106),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct FoulingConditions {
    pub reynolds: f64,
    pub prandtl: f64,
    pub bulk_temperature_k: f64,
    pub wall_temperature_k: f64,
    pub wall_shear_pa: f64,
    /// h(m_c) from the caller's admitted compatibility rule; multiplies alpha.
    pub compatibility_multiplier: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FoulingRates {
    pub evaluation_temperature_k: f64,
    pub deposition_m2_k_per_w_s: f64,
    pub removal_m2_k_per_w_s: f64,
    pub net_m2_k_per_w_s: f64,
}

#[derive(Clone, Debug)]
pub struct FoulingCard {
    id: Digest32,
    form: FoulingForm,
    alpha: f64,
    activation_energy_j_per_mol: f64,
    gamma: f64,
    clean_reference: f64,
    post_cleaning: f64,
    range_k: Option<[f64; 2]>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FoulingState {
    card: Digest32,
    resistance: f64,
}

impl FoulingState {
    pub fn resistance_m2_k_per_w(&self) -> f64 {
        self.resistance
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FoulingStep {
    pub rates: FoulingRates,
    pub before_m2_k_per_w: f64,
    pub after_m2_k_per_w: f64,
    pub projected_to_floor: bool,
}

fn scalar(input: &mut Decoder<'_>) -> Result<f64, FoulingError> {
    C1Float::decode(input)
        .map(|v| v.value())
        .map_err(FoulingError::Decode)
}

impl FoulingCard {
    /// Alpha and gamma have the units required by the selected form to give
    /// resistance rates in m² K/(W s). All resistance inputs use m² K/W.
    pub fn new(
        form: FoulingForm,
        alpha: f64,
        activation_energy_j_per_mol: f64,
        gamma: f64,
        clean_reference: f64,
        post_cleaning: f64,
    ) -> Result<Self, FoulingError> {
        let (re, pr) = form.powers();
        let removal = match form {
            FoulingForm::Polley2002 { removal_re_exp, .. } => removal_re_exp,
            _ => 0.0,
        };
        if [re, pr, removal].iter().any(|x| !x.is_finite())
            || [
                alpha,
                activation_energy_j_per_mol,
                gamma,
                clean_reference,
                post_cleaning,
            ]
            .iter()
            .any(|&x| !x.is_finite() || x < 0.0)
            || post_cleaning < clean_reference
        {
            return Err(FoulingError::InvalidCard);
        }
        let mut card = Self {
            id: Digest32::from_bytes([0; 32]),
            form,
            alpha,
            activation_energy_j_per_mol,
            gamma,
            clean_reference: clean_reference.max(0.0),
            post_cleaning: post_cleaning.max(0.0),
            range_k: None,
        };
        card.id = Digest32::of(SCHEMA, &card.encode());
        Ok(card)
    }

    /// Bind the temperatures (K) for which the constants were found: of the film, or of the wall in Polley's form.
    /// [`Self::rates`] refuses outside them. A card without a range answers everywhere.
    pub fn within(mut self, range_k: [f64; 2]) -> Result<Self, FoulingError> {
        if !(range_k[0] > 0.0 && range_k[0] <= range_k[1] && range_k[1].is_finite()) {
            return Err(FoulingError::InvalidCard);
        }
        self.range_k = Some(range_k);
        self.id = Digest32::of(SCHEMA, &self.encode());
        Ok(self)
    }

    /// Ebert and Panchal's constants for one crude in furnace tubes, with film temperatures of 360 to 420 °C: Chambon et al.
    /// (2015), p. 75. Wilson, Ishiyama and Polley (2017, Fig. 2) print the same set per kWh.
    /// numbers: published (Chambon et al. 2015, p. 75)
    pub fn ebert_panchal_1995() -> Result<Self, FoulingError> {
        let form = FoulingForm::EbertPanchal1997 { beta: -0.88 };
        Self::new(form, 8.39, 68_000.0, 4.03e-11, 0.0, 0.0)?.within([633.15, 693.15])
    }

    /// Panchal and Ebert's constants for three crudes in five rigs: Chambon et al. (2015), p. 75, and data set 6 of Wilson,
    /// Ishiyama and Polley (2017, Table 1). The rigs ran at 477 to 636 K in the bulk and 505 to 740 K at the surface
    /// (Processes 2023, 11, 1036, Table 2), so at 492 to 693 K in the film.
    /// numbers: published (Chambon et al. 2015, p. 75)
    pub fn panchal_1999() -> Result<Self, FoulingError> {
        let form = FoulingForm::Panchal1999 {
            re_exp: -0.66,
            pr_exp: -0.33,
        };
        Self::new(form, 1.4e-2, 48_000.0, 4.03e-11, 0.0, 0.0)?.within([492.4, 693.2])
    }

    pub fn form(&self) -> FoulingForm {
        self.form
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut out = Encoder::new();
        out.field(&self.form.encode());
        for value in [
            self.alpha,
            self.activation_energy_j_per_mol,
            self.gamma,
            self.clean_reference,
            self.post_cleaning,
        ] {
            C1Float::new(value).encode(&mut out);
        }
        for bound in self.range_k.into_iter().flatten() {
            C1Float::new(bound).encode(&mut out);
        }
        out.into_bytes()
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, FoulingError> {
        let mut input = Decoder::new(SCHEMA, bytes);
        let form = FoulingForm::decode(input.field().map_err(FoulingError::Decode)?)?;
        let mut result = Self::new(
            form,
            scalar(&mut input)?,
            scalar(&mut input)?,
            scalar(&mut input)?,
            scalar(&mut input)?,
            scalar(&mut input)?,
        )?;
        if !input.is_empty() {
            result = result.within([scalar(&mut input)?, scalar(&mut input)?])?;
        }
        input.finish().map_err(FoulingError::Decode)?;
        Ok(result)
    }

    pub fn digest(&self) -> Digest32 {
        self.id
    }

    pub fn state(&self, resistance_m2_k_per_w: f64) -> Result<FoulingState, FoulingError> {
        if !resistance_m2_k_per_w.is_finite() || resistance_m2_k_per_w < self.clean_reference {
            return Err(FoulingError::InvalidResistance);
        }
        Ok(FoulingState {
            card: self.digest(),
            resistance: resistance_m2_k_per_w.max(0.0),
        })
    }

    pub fn rates(&self, c: &FoulingConditions) -> Result<FoulingRates, FoulingError> {
        if [
            c.reynolds,
            c.prandtl,
            c.bulk_temperature_k,
            c.wall_temperature_k,
        ]
        .iter()
        .any(|&x| !x.is_finite() || x <= 0.0)
            || [c.wall_shear_pa, c.compatibility_multiplier]
                .iter()
                .any(|&x| !x.is_finite() || x < 0.0)
        {
            return Err(FoulingError::InvalidConditions);
        }
        let temperature = match self.form {
            FoulingForm::Polley2002 { .. } => c.wall_temperature_k,
            // numbers: published (Chambon et al. 2015, p. 75, eq. 3)
            _ => 0.55_f64.mul_add(
                c.wall_temperature_k - c.bulk_temperature_k,
                c.bulk_temperature_k,
            ),
        };
        if self
            .range_k
            .is_some_and(|[low, high]| !(low..=high).contains(&temperature))
        {
            return Err(FoulingError::OutsideRange);
        }
        let (re_exp, pr_exp) = self.form.powers();
        let log_re = det::ln(c.reynolds);
        // Logarithmic products avoid a spurious overflow in alpha*Re^beta
        // before the activation factor reduces it to a finite deposition rate.
        let deposition = if self.alpha == 0.0 || c.compatibility_multiplier == 0.0 {
            0.0
        } else {
            let powers = re_exp * log_re + pr_exp * det::ln(c.prandtl);
            if !powers.is_finite() {
                return Err(FoulingError::NumericalRange);
            }
            let ratio = self.activation_energy_j_per_mol / temperature;
            let activation = if ratio.is_finite() {
                ratio / GAS_CONSTANT_J_PER_MOL_K
            } else {
                (self.activation_energy_j_per_mol / GAS_CONSTANT_J_PER_MOL_K) / temperature
            };
            det::exp(
                det::ln(self.alpha) + det::ln(c.compatibility_multiplier) + powers - activation,
            )
        };
        let removal = match self.form {
            FoulingForm::Polley2002 { removal_re_exp, .. } if self.gamma != 0.0 => {
                let power = removal_re_exp * log_re;
                if !power.is_finite() {
                    return Err(FoulingError::NumericalRange);
                }
                det::exp(det::ln(self.gamma) + power)
            }
            FoulingForm::Polley2002 { .. } => 0.0,
            _ => self.gamma * c.wall_shear_pa,
        };
        if !deposition.is_finite() || !removal.is_finite() {
            return Err(FoulingError::NumericalRange);
        }
        Ok(FoulingRates {
            evaluation_temperature_k: temperature,
            deposition_m2_k_per_w_s: deposition,
            removal_m2_k_per_w_s: removal,
            net_m2_k_per_w_s: deposition - removal,
        })
    }

    /// Exact projected transition for the supplied interval's held conditions.
    /// A negative net rate above the floor removes deposit until the floor is reached.
    pub fn advance(
        &self,
        state: &mut FoulingState,
        conditions: &FoulingConditions,
        interval: SimDurationNs,
    ) -> Result<FoulingStep, FoulingError> {
        self.check_state(state)?;
        if interval.0 < 0 {
            return Err(FoulingError::NegativeInterval);
        }
        let rates = self.rates(conditions)?;
        let seconds = interval.0 as f64 / 1_000_000_000.0;
        let trial = rates.net_m2_k_per_w_s.mul_add(seconds, state.resistance);
        let after = trial.max(self.clean_reference);
        if !after.is_finite() {
            return Err(FoulingError::NumericalRange);
        }
        let receipt = FoulingStep {
            rates,
            before_m2_k_per_w: state.resistance,
            after_m2_k_per_w: after,
            projected_to_floor: trial < self.clean_reference,
        };
        state.resistance = after;
        Ok(receipt)
    }

    fn check_state(&self, state: &FoulingState) -> Result<(), FoulingError> {
        if state.card != self.digest() {
            return Err(FoulingError::DifferentCard);
        }
        Ok(())
    }

    /// Authorized maintenance sets this card's admitted post-cleaning residual.
    pub fn clean(&self, state: &mut FoulingState) -> Result<(), FoulingError> {
        self.check_state(state)?;
        state.resistance = self.post_cleaning;
        Ok(())
    }

    /// Reset the deposit resistance for a replacement bundle. Other mechanism
    /// states belong to their owners and reset in the enclosing work-order action.
    pub fn replace(&self, state: &mut FoulingState) -> Result<(), FoulingError> {
        self.check_state(state)?;
        state.resistance = self.clean_reference;
        Ok(())
    }
}
