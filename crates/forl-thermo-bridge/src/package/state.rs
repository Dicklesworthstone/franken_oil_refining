//! Which phases a mixture has at a temperature, and at which temperature it holds a heat.

use super::receipt::{FlashReceipt, SCOPE};
use super::{
    Family, KijLaw, PrPackage, Source, TRACE_HYDROGEN, ThermoError, Uncertified, Validity, within,
};
use crate::records::GAS_CONSTANT;
use forl_qty::det;
use forl_qty::fs_boundary::{Pressure, Temperature};
use forl_stream::ComponentIx;
use fs_thermochem::eos::peng_robinson::flash::{PengRobinsonFlashErrorV1, PengRobinsonFlashV1};
use fs_thermochem::eos::peng_robinson::phase_screen::PengRobinsonPhaseScreenOptionsV1;
use fs_thermochem::eos::peng_robinson::saturation::{
    PengRobinsonSaturationErrorV1, PengRobinsonSaturationOptionsV1, PengRobinsonSaturationV1,
};
use fs_thermochem::eos::peng_robinson::{
    PengRobinsonErrorV1, PengRobinsonMixtureV1, PengRobinsonPhaseRootV1, PengRobinsonPhaseV1,
};
use std::cell::Cell;

/// How near a heat has to come, J/kg. A tenth of what the plan allows.
const TOLERANCE_J_KG: f64 = 0.01;
/// How near the vapor pressure of a pure substance has to come, as a part of it.
const TOLERANCE_LN_PA: f64 = 1e-10;
/// Two temperatures that are nearer than this are one, K.
const NARROW_K: f64 = 1e-9;
const STEPS: usize = 200;
/// A phase whose pressure changes by less than this part of itself when its volume changes by the whole is about to fall apart: it is near its critical
/// point, where the searches for phases lose their digits. A gas at low pressure has 1, and a liquid far more. The number is ours.
const STIFF: f64 = 0.05;
/// A pure substance is asked for its vapor pressure up to this part of its critical temperature, and from this pressure on, Pa.
const BOILS_BELOW: f64 = 0.999;
const LOWEST_PA: f64 = 1.0;
/// The equation's covolume, in units of R Tc / Pc, and how many of them a mole fills at the critical point. Below it is a liquid.
const COVOLUME: f64 = 0.077_80;
const CRITICAL_COVOLUMES: f64 = 3.951_373;

/// What is known of the mixture besides its shares.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FlashCondition {
    Pt {
        kelvin: f64,
        pascal: f64,
    },
    /// Its heat on the package's reference.
    Ph {
        j_mol: f64,
        pascal: f64,
    },
    PhMass {
        j_kg: f64,
        pascal: f64,
    },
}

/// Which phases the answer may have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phases {
    VaporAndLiquid,
    /// With free water or anything else beside them. The equation has none, so this is always refused.
    AndAThird,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    Study,
    /// Every number behind the answer needs a statement of its uncertainty.
    Decision,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlashSpec<'a> {
    /// Of each component of the package, on any scale.
    pub moles: &'a [f64],
    pub condition: FlashCondition,
    pub phases: Phases,
    pub purpose: Purpose,
    /// How often the equation may be evaluated.
    pub evaluations: usize,
}

/// The phases that a mixture has. With one phase the name follows its volume and says nothing else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    Liquid,
    Vapor,
    Both,
}

/// One phase, or two that lie beside each other.
pub(crate) enum Settled {
    One(PengRobinsonPhaseRootV1),
    Two(Box<PengRobinsonFlashV1>),
}

/// The phases of a mixture at rest. FrankenSim looks from two sides for a phase that the mixture would rather be, and splits it if there is one.
///
/// Near the edge of two phases that search crawls, and gives up at its limit. A split that is found all the same has less Gibbs energy than the mixture
/// as one phase, and that proves as much as the search would have. Without one nothing is known.
pub(crate) fn settled(
    mixture: &PengRobinsonMixtureV1,
    kelvin: f64,
    pascal: f64,
    mut stop: impl FnMut() -> bool,
) -> Result<Settled, PengRobinsonFlashErrorV1> {
    let (kelvin, pascal) = (Temperature::new(kelvin), Pressure::new(pascal));
    let mut options = PengRobinsonPhaseScreenOptionsV1::default();
    options.stability.maximum_iterations = 1_024;
    options.flash.maximum_iterations = 256;
    options.flash.log_k_tolerance = 1e-12;
    let stalled = match mixture.phase_screen_pt_cancellable(kelvin, pascal, options, &mut stop) {
        Ok(screen) => {
            return Ok(match screen.two_phase() {
                Some(both) => Settled::Two(Box::new(both.clone())),
                None => Settled::One(screen.stability().feed().clone()),
            });
        }
        Err(error @ PengRobinsonFlashErrorV1::StabilityIterationStalled { .. }) => error,
        Err(error) => return Err(error),
    };
    match mixture.two_phase_flash_pt_cancellable(kelvin, pascal, options.flash, stop) {
        Ok(both) if both.gibbs_change_over_rt() < 0.0 => Ok(Settled::Two(Box::new(both))),
        Err(PengRobinsonFlashErrorV1::Cancelled) => Err(PengRobinsonFlashErrorV1::Cancelled),
        _ => Err(stalled),
    }
}

/// A state, with shares for the components that are there.
struct Found {
    kelvin: f64,
    standing: Standing,
    vapor: f64,
    below: Vec<f64>,
    above: Vec<f64>,
    j_mol: f64,
}

/// One question to a package, narrowed to the components that are there.
struct Question<'a> {
    package: &'a PrPackage,
    present: Vec<usize>,
    shares: Vec<f64>,
    kg_mol: f64,
    validity: Validity,
    pascal: f64,
    assumed: Vec<[ComponentIx; 2]>,
    uncertified: Vec<Uncertified>,
    used: Cell<usize>,
    allowed: usize,
}

impl PrPackage {
    pub fn flash(&self, spec: &FlashSpec<'_>) -> Result<FlashReceipt, ThermoError> {
        let question = Question::new(self, spec)?;
        let law = question
            .uncertified
            .iter()
            .find(|why| matches!(why, Uncertified::TemperatureLaw(_)));
        let target = match spec.condition {
            FlashCondition::Pt { .. } => None,
            FlashCondition::Ph { j_mol, .. } => Some(j_mol),
            FlashCondition::PhMass { j_kg, .. } => Some(j_kg * question.kg_mol),
        };
        let found = match (spec.condition, target) {
            (FlashCondition::Pt { kelvin, .. }, _) => {
                within("temperature_k", kelvin, question.validity.kelvin)?;
                question.at(kelvin)?
            }
            (_, Some(target)) if target.is_finite() => {
                if let Some(law) = law {
                    return Err(ThermoError::Uncertified(vec![*law]));
                }
                question.holding(target)?
            }
            _ => return Err(ThermoError::Malformed("the heat is no number")),
        };
        let wide = |narrow: &[f64]| {
            let mut all = vec![0.0; self.components.len()];
            for (&i, &x) in question.present.iter().zip(narrow) {
                all[i] = x;
            }
            all
        };
        let vapor = found.vapor;
        let both = || found.below.iter().zip(&found.above);
        let recovered: Vec<f64> = match found.standing {
            Standing::Liquid => vec![0.0; found.below.len()],
            Standing::Vapor => vec![1.0; found.below.len()],
            Standing::Both => both()
                .map(|(x, y)| vapor * y / (vapor * y + (1.0 - vapor) * x))
                .collect(),
        };
        let open = both().zip(&question.shares);
        let closure = open
            .map(|((x, y), z)| (z - (1.0 - vapor) * x - vapor * y).abs())
            .fold(0.0, f64::max);
        Ok(FlashReceipt {
            package: self.digest,
            question: spec.digest(),
            kelvin: found.kelvin,
            pascal: question.pascal,
            standing: found.standing,
            vapor,
            liquid_shares: wide(&found.below),
            vapor_shares: wide(&found.above),
            recovered: wide(&recovered),
            slots: self.components.iter().map(|row| row.slot).collect(),
            j_mol: law.is_none().then_some(found.j_mol),
            residual_j_mol: target.map_or(0.0, |target| found.j_mol - target),
            closure,
            evaluations: question.used.get(),
            assumed: question.assumed,
            uncertified: question.uncertified,
            scope: SCOPE,
        })
    }
}

impl<'a> Question<'a> {
    fn new(package: &'a PrPackage, spec: &FlashSpec<'_>) -> Result<Self, ThermoError> {
        let rows = &package.components;
        let whole: f64 = spec.moles.iter().sum();
        let sound = spec.moles.iter().all(|x| x.is_finite() && *x >= 0.0);
        if spec.moles.len() != rows.len() || !sound || !(whole > 0.0 && whole.is_finite()) {
            return Err(ThermoError::Malformed("the amounts of the components"));
        }
        if spec.phases == Phases::AndAThird {
            return Err(ThermoError::PhaseOutsideModel {
                what: "phases",
                value: 3.0,
                supported: [1.0, 2.0],
            });
        }
        let (FlashCondition::Pt { pascal, .. }
        | FlashCondition::Ph { pascal, .. }
        | FlashCondition::PhMass { pascal, .. }) = spec.condition;
        let present: Vec<usize> = (0..rows.len()).filter(|&i| spec.moles[i] > 0.0).collect();
        let shares: Vec<f64> = present.iter().map(|&i| spec.moles[i] / whole).collect();
        let mut uncertified = vec![];
        let mut unknown = vec![];
        let silent = |source: &Source| source.uncertainty.is_none();
        let mut validity = rows[present[0]].holds();
        let mut hydrogen = 0.0;
        for (&i, share) in present.iter().zip(&shares) {
            let row = &rows[i];
            validity = validity.and(&row.holds());
            if row.acentric > super::LIGHT {
                uncertified.push(Uncertified::HeavyCut(row.slot));
            }
            if row.family == Family::Water {
                uncertified.push(Uncertified::Water(row.slot));
            }
            if row.family == Family::Hydrogen {
                hydrogen += share;
            }
            if silent(&row.source) {
                unknown.push(row.slot);
            }
        }
        if hydrogen > TRACE_HYDROGEN {
            uncertified.push(Uncertified::HydrogenRich);
        }
        let mut assumed = vec![];
        for (n, &i) in present.iter().enumerate() {
            for &j in &present[n + 1..] {
                let slots = [rows[i].slot, rows[j].slot];
                let Some(row) = package.pairs.get(&[i, j]) else {
                    if [i, j].map(|k| rows[k].family) != [Family::Hydrocarbon; 2] {
                        return Err(ThermoError::PairUnsourced(slots));
                    }
                    assumed.push(slots);
                    continue;
                };
                validity = validity.and(&row.validity);
                if silent(&row.source) {
                    unknown.extend(slots);
                }
                if matches!(row.law, KijLaw::LinearInT { .. }) {
                    uncertified.push(Uncertified::TemperatureLaw(slots));
                }
            }
        }
        if spec.purpose == Purpose::Decision && !unknown.is_empty() {
            unknown.sort_unstable();
            unknown.dedup();
            return Err(ThermoError::UncertaintyUnknown(unknown));
        }
        within("pressure_pa", pascal, validity.pascal)?;
        let kg = present.iter().zip(&shares);
        Ok(Self {
            package,
            kg_mol: kg.map(|(&i, x)| x * rows[i].kg_mol).sum(),
            present,
            shares,
            validity,
            pascal,
            assumed,
            uncertified,
            used: Cell::new(0),
            allowed: spec.evaluations,
        })
    }

    /// FrankenSim asks before every evaluation whether it should stop.
    fn spent(&self) -> bool {
        let used = self.used.get();
        self.used.set(used + 1);
        used >= self.allowed
    }

    fn exhausted(&self) -> ThermoError {
        ThermoError::WorkExhausted {
            evaluations: self.allowed,
        }
    }

    fn mixture(&self, kelvin: f64) -> Result<PengRobinsonMixtureV1, ThermoError> {
        let many = self.present.len();
        let mut pairs = vec![0.0; many * many];
        for (n, &i) in self.present.iter().enumerate() {
            for (m, &j) in self.present.iter().enumerate().skip(n + 1) {
                if let Some(row) = self.package.pairs.get(&[i, j]) {
                    pairs[n * many + m] = row.at(kelvin);
                    pairs[m * many + n] = row.at(kelvin);
                }
            }
        }
        let rows = || self.present.iter().map(|&i| &self.package.components[i]);
        let mixture = PengRobinsonMixtureV1::new_with_volume_shifts(
            self.present
                .iter()
                .map(|&i| self.package.kernel[i])
                .collect(),
            self.shares.clone(),
            pairs,
            rows().map(|row| row.shift_m3_mol).collect(),
        );
        mixture.map_err(kernel)
    }

    /// The ideal gases on the package's reference, J/mol.
    fn ideal(&self, kelvin: f64) -> Result<f64, ThermoError> {
        let mut joules = 0.0;
        for (&i, share) in self.present.iter().zip(&self.shares) {
            let row = &self.package.components[i];
            let each = row.gas.enthalpy(kelvin);
            joules += share * each.map_err(|error| ThermoError::Kernel(format!("{error:?}")))?;
        }
        Ok(joules)
    }

    fn one(
        &self,
        kelvin: f64,
        root: &PengRobinsonPhaseRootV1,
        standing: Standing,
    ) -> Result<Found, ThermoError> {
        self.calm(root)?;
        Ok(Found {
            kelvin,
            standing,
            vapor: f64::from(u8::from(standing == Standing::Vapor)),
            below: self.shares.clone(),
            above: self.shares.clone(),
            j_mol: self.ideal(kelvin)? + root.residual_enthalpy_j_mol(),
        })
    }

    fn calm(&self, root: &PengRobinsonPhaseRootV1) -> Result<(), ThermoError> {
        let falls = -root.pressure_derivatives().1;
        if falls * root.untranslated_molar_volume_m3_per_mol() / self.pascal < STIFF {
            return Err(ThermoError::Ambiguous("near a critical point".to_owned()));
        }
        Ok(())
    }

    fn named(&self, root: &PengRobinsonPhaseRootV1) -> Standing {
        let covolume: f64 = (self.present.iter().zip(&self.shares))
            .map(|(&i, share)| (share, &self.package.components[i]))
            .map(|(share, row)| share * COVOLUME * GAS_CONSTANT * row.critical_k / row.critical_pa)
            .sum();
        if root.untranslated_molar_volume_m3_per_mol() < CRITICAL_COVOLUMES * covolume {
            Standing::Liquid
        } else {
            Standing::Vapor
        }
    }

    /// The state at a temperature.
    fn at(&self, kelvin: f64) -> Result<Found, ThermoError> {
        let mixture = self.mixture(kelvin)?;
        let found = settled(&mixture, kelvin, self.pascal, || self.spent());
        let both = match found.map_err(|error| self.failed(error))? {
            Settled::One(root) => return self.one(kelvin, &root, self.named(&root)),
            Settled::Two(both) => both,
        };
        self.calm(both.liquid())?;
        self.calm(both.vapor())?;
        let vapor = both.vapor_fraction_mol();
        let departure = (1.0 - vapor) * both.liquid().residual_enthalpy_j_mol()
            + vapor * both.vapor().residual_enthalpy_j_mol();
        Ok(Found {
            kelvin,
            standing: Standing::Both,
            vapor,
            below: both.liquid_mole_fractions().to_vec(),
            above: both.vapor_mole_fractions().to_vec(),
            j_mol: self.ideal(kelvin)? + departure,
        })
    }

    /// The state with this heat. It rises with the temperature, except that a pure substance boils at a single one.
    fn holding(&self, target: f64) -> Result<Found, ThermoError> {
        let [low, high] = self.validity.kelvin;
        let ends = |low: &Found, high: &Found| [low, high].map(|f| (f.kelvin, f.j_mol - target));
        if self.present.len() > 1 {
            let ends = ends(&self.at(low)?, &self.at(high)?);
            return self.search(ends, target, |kelvin| self.at(kelvin));
        }
        let Some(boiling) = self.boils()? else {
            let ends = ends(&self.at(low)?, &self.at(high)?);
            return self.search(ends, target, |kelvin| self.at(kelvin));
        };
        let kelvin = boiling.temperature().value();
        let wet = self.one(kelvin, boiling.liquid(), Standing::Liquid)?;
        let dry = self.one(kelvin, boiling.vapor(), Standing::Vapor)?;
        // On either side of the boiling point the phase is known, also where the two are too near to be told apart by their energies.
        if target < wet.j_mol {
            let liquid = |kelvin| self.alone(kelvin, PengRobinsonPhaseV1::Liquid);
            return self.search(ends(&liquid(low)?, &wet), target, liquid);
        }
        if target > dry.j_mol {
            let vapor = |kelvin| self.alone(kelvin, PengRobinsonPhaseV1::Vapor);
            return self.search(ends(&dry, &vapor(high)?), target, vapor);
        }
        let vapor = (target - wet.j_mol) / (dry.j_mol - wet.j_mol);
        let standing = if vapor == 0.0 {
            Standing::Liquid
        } else if vapor == 1.0 {
            Standing::Vapor
        } else {
            Standing::Both
        };
        Ok(Found {
            standing,
            vapor,
            j_mol: (1.0 - vapor) * wet.j_mol + vapor * dry.j_mol,
            ..wet
        })
    }

    /// A pure substance on a side of its boiling point.
    fn alone(&self, kelvin: f64, phase: PengRobinsonPhaseV1) -> Result<Found, ThermoError> {
        if self.spent() {
            return Err(self.exhausted());
        }
        let mixture = self.mixture(kelvin)?;
        let state = mixture.evaluate_pt(Temperature::new(kelvin), Pressure::new(self.pascal));
        let standing = match phase {
            PengRobinsonPhaseV1::Liquid => Standing::Liquid,
            _ => Standing::Vapor,
        };
        self.one(kelvin, state.map_err(kernel)?.select(phase), standing)
    }

    /// Where a pure substance boils at the pressure, if it does so where the package holds.
    fn boils(&self) -> Result<Option<PengRobinsonSaturationV1>, ThermoError> {
        let row = &self.package.components[self.present[0]];
        let low = self.validity.kelvin[0];
        let high = self.validity.kelvin[1].min(BOILS_BELOW * row.critical_k);
        if self.pascal >= row.critical_pa || low >= high {
            return Ok(None);
        }
        let mixture = self.mixture(low)?;
        let options = PengRobinsonSaturationOptionsV1 {
            maximum_evaluations: 512,
            log_fugacity_tolerance: 1e-12,
            relative_pressure_tolerance: 1e-12,
        };
        // The logarithm of its vapor pressure over the pressure. Below the lowest pressure only that much is known.
        let floor = LOWEST_PA.min(0.5 * self.pascal);
        let bracket = [floor, row.critical_pa].map(Pressure::new);
        let at = |kelvin: f64| {
            let found = mixture.pure_saturation_at_temperature_cancellable(
                Temperature::new(kelvin),
                bracket,
                options,
                || self.spent(),
            );
            match found {
                Ok(found) => {
                    let miss = det::ln(found.pressure().value() / self.pascal);
                    Ok((miss, Some(found)))
                }
                Err(PengRobinsonSaturationErrorV1::NotBracketed) => {
                    Ok((det::ln(floor / self.pascal), None))
                }
                Err(error) => Err(self.unsaturated(error)),
            }
        };
        let ends = [(low, at(low)?.0), (high, at(high)?.0)];
        if ends[0].1 > 0.0 || ends[1].1 < 0.0 {
            return Ok(None);
        }
        let found = settle(ends, TOLERANCE_LN_PA, at)?;
        found
            .map(Some)
            .ok_or(ThermoError::NotConverged { iterations: STEPS })
    }

    /// The state between two temperatures at which its heat meets the target. Both ends come with how much their heat exceeds it.
    fn search(
        &self,
        ends: [(f64, f64); 2],
        target: f64,
        at: impl Fn(f64) -> Result<Found, ThermoError>,
    ) -> Result<Found, ThermoError> {
        let near = TOLERANCE_J_KG * self.kg_mol;
        if ends[0].1 > near || ends[1].1 < -near {
            return Err(ThermoError::NotBracketed {
                target,
                supported: ends.map(|(_, miss)| target + miss),
            });
        }
        if let Some((kelvin, _)) = ends.iter().find(|(_, miss)| miss.abs() <= near) {
            return at(*kelvin);
        }
        let found = settle(ends, near, |kelvin| {
            let found = at(kelvin)?;
            Ok((found.j_mol - target, Some(found)))
        })?;
        found.ok_or_else(|| ThermoError::Ambiguous(format!("the heat jumps over {target} J/mol")))
    }

    fn failed(&self, error: PengRobinsonFlashErrorV1) -> ThermoError {
        use PengRobinsonFlashErrorV1 as E;
        match error {
            E::Cancelled => self.exhausted(),
            E::FugacityIterationStalled { iterations, .. }
            | E::StabilityIterationStalled { iterations, .. } => {
                ThermoError::NotConverged { iterations }
            }
            E::NoTwoPhaseBracket { .. }
            | E::RachfordRiceUnresolved
            | E::NoSeparatedPhases
            | E::GibbsEnergyIncreased { .. }
            | E::Unrepresentable(_) => ThermoError::Ambiguous(error.to_string()),
            E::Eos(error) => kernel(error),
            E::InvalidOptions => ThermoError::Kernel(error.to_string()),
        }
    }

    fn unsaturated(&self, error: PengRobinsonSaturationErrorV1) -> ThermoError {
        use PengRobinsonSaturationErrorV1 as E;
        match error {
            E::Cancelled => self.exhausted(),
            E::CriticalRegionUnresolved => ThermoError::Ambiguous(error.to_string()),
            E::NoConvergence { evaluations, .. } => ThermoError::NotConverged {
                iterations: evaluations,
            },
            E::Eos(error) => kernel(error),
            other => ThermoError::Kernel(other.to_string()),
        }
    }
}

/// Where a rising function is nearly zero, between two temperatures that come with its values. `None` if it jumps over zero.
fn settle<T>(
    [mut low, mut high]: [(f64, f64); 2],
    near: f64,
    at: impl Fn(f64) -> Result<(f64, Option<T>), ThermoError>,
) -> Result<Option<T>, ThermoError> {
    let mut last = 0.0;
    for _ in 0..STEPS {
        if high.0 - low.0 <= NARROW_K {
            break;
        }
        let chord = low.0 - low.1 * (high.0 - low.0) / (high.1 - low.1);
        let kelvin = if chord > low.0 && chord < high.0 {
            chord
        } else {
            f64::midpoint(low.0, high.0)
        };
        let (miss, state) = at(kelvin)?;
        if miss.abs() <= near && state.is_some() {
            return Ok(state);
        }
        // The rule of Illinois: an end that stays twice counts half.
        if miss < 0.0 {
            if last == low.0 {
                high.1 /= 2.0;
            }
            low = (kelvin, miss);
        } else {
            if last == high.0 {
                low.1 /= 2.0;
            }
            high = (kelvin, miss);
        }
        last = kelvin;
    }
    Ok(None)
}

fn kernel(error: PengRobinsonErrorV1) -> ThermoError {
    ThermoError::Kernel(error.to_string())
}
