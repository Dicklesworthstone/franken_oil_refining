//! Catalytic reforming reactors in series: adiabatic beds between fired heaters, solved lump by lump.
//!
//! Two published rate laws run in the same beds with the same heats ([`NaphthaGas`]).
//!
//! - [`RateLaw::Krane`] is Krane's network of first-order steps between lumps of one to ten carbon atoms (5th World Petroleum
//!   Congress, 1959), as Processes 2019, 7, 192 prints it in Table 2, with the activation energies and pressure exponents of
//!   its Table 3. That paper does not print the state they start from. Ancheyta and Aguilar (Oil & Gas Journal, 31 January
//!   1994) give it: about 766 K and 300 psig. Two terms are not Krane's: the rates grow with temperature and pressure by those
//!   later fits, and [`KraneFactors`] scales three groups of steps to a catalyst.
//! - [`RateLaw::Smith`] is Smith's four reactions of 1959, applied to each carbon number. It is the rung the plan names (§17.8).
//!   It cracks nearly every paraffin in a unit at 11 bar.
//!
//! Left out: isomers, five-membered rings, coke, ageing and heat losses. The steps of Krane run one way, so nothing stops them
//! at equilibrium.

use super::severity::ReformerError;
use forl_qty::det;
use forl_thermo_bridge::gas::GasError;
use forl_thermo_bridge::naphtha::{LUMPS, Lump, NaphthaGas};

/// Flows in kmol/h, in the order of [`LUMPS`].
pub type Flows = [f64; LUMPS.len()];

/// Where a lump stands in [`LUMPS`].
pub const fn index(lump: Lump) -> usize {
    match lump {
        Lump::Hydrogen => 0,
        Lump::Paraffin(n) => n as usize,
        Lump::Naphthene(n) => n as usize + 5,
        Lump::Aromatic(n) => n as usize + 10,
    }
}

/// Kilograms per kilomole. numbers: exact (atomic masses)
pub fn molar_mass(lump: Lump) -> f64 {
    let [carbon, hydrogen] = lump.atoms();
    12.011 * f64::from(carbon) + 1.008 * f64::from(hydrogen)
}

/// Where the laws may be used. The two plants of `tests/plant_reformer.rs` ran at 774 to 789 K and 1,037 to 2,857 kPa, and
/// Ancheyta and Aguilar's pilot runs at 500 psig (3,549 kPa). numbers: invented (a little wider than these)
pub const INLET_RANGE_K: [f64; 2] = [750.0, 800.0];
pub const PRESSURE_RANGE_KPA: [f64; 2] = [1000.0, 3600.0]; // numbers: invented (as above)
/// Cracking makes heat. A bed that passes this temperature is running away from the range of the data.
pub const HOTTEST_K: f64 = 815.0; // numbers: invented (between the hottest bed of the data and a runaway)

/// Where the printed rates hold.
pub const BASE_K: f64 = 766.0; // numbers: published (Ancheyta and Aguilar 1994)
/// 300 psig.
pub const BASE_KPA: f64 = 2169.75; // numbers: exact
const GAS_CONSTANT_CAL: f64 = 1.987_204_259; // numbers: exact
const KPA_PER_ATM: f64 = 101.325; // numbers: exact
const STEPS_PER_BED: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepClass {
    Cyclization,
    ParaffinCracking,
    Dehydrogenation,
    RingOpening,
    NaphtheneCracking,
    Dealkylation,
    AromaticOpening,
    Hydrogenation,
}

impl StepClass {
    /// Kilocalories per mole. numbers: published (Processes 2019, 7, 192, Table 3)
    pub const fn activation(self) -> f64 {
        match self {
            Self::Dehydrogenation | Self::Hydrogenation => 30.0,
            Self::Dealkylation => 40.0,
            Self::Cyclization | Self::RingOpening | Self::AromaticOpening => 45.0,
            Self::ParaffinCracking | Self::NaphtheneCracking => 55.0,
        }
    }

    // numbers: published (Processes 2019, 7, 192, Table 3)
    pub const fn pressure_exponent(self) -> f64 {
        match self {
            Self::Cyclization => -0.7,
            Self::ParaffinCracking => 0.433,
            Self::NaphtheneCracking | Self::Dealkylation => 0.5,
            _ => 0.0,
        }
    }
}

/// One step of Krane's network. Hydrogen makes up what the atoms on the two sides lack.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KraneStep {
    pub class: StepClass,
    pub from: Lump,
    pub to: Lump,
    /// The smaller piece, when the molecule breaks.
    pub fragment: Option<Lump>,
    /// Kilograms of oil per hour and kilogram of catalyst, at 766 K and 300 psig.
    pub rate: f64,
}

impl KraneStep {
    /// Molecules of hydrogen made.
    pub fn hydrogen(&self) -> f64 {
        let atoms = |lump: Lump| f64::from(lump.atoms()[1]);
        (atoms(self.from) - atoms(self.to) - self.fragment.map_or(0.0, atoms)) / 2.0
    }
}

/// The steps whose printed rate is not zero. numbers: published (Processes 2019, 7, 192, Table 2, after Krane 1959)
pub fn krane_steps() -> Vec<KraneStep> {
    use Lump::{Aromatic as A, Naphthene as N, Paraffin as P};
    use StepClass::*;
    type Class = fn(u8) -> Lump;
    let whole: [(StepClass, Class, Class, u8, &[f64]); 5] = [
        (Cyclization, P, N, 7, &[0.58, 1.33, 1.81, 2.54]),
        (Dehydrogenation, N, A, 6, &[4.02, 9.03, 21.5, 24.5, 24.5]),
        (RingOpening, N, P, 6, &[1.48, 0.20, 0.47, 0.54, 0.54]),
        (AromaticOpening, A, P, 7, &[0.16, 0.16, 0.16]),
        (Hydrogenation, A, N, 6, &[0.45]),
    ];
    // The first rate splits off methane, the second ethane, and so on.
    let broken: [(StepClass, Class, u8, &[f64]); 12] = [
        (ParaffinCracking, P, 5, &[0.12, 0.15]),
        (ParaffinCracking, P, 6, &[0.14, 0.18, 0.27]),
        (ParaffinCracking, P, 7, &[0.14, 0.18, 0.32]),
        (ParaffinCracking, P, 8, &[0.19, 0.25, 0.43, 0.35]),
        (ParaffinCracking, P, 9, &[0.30, 0.39, 0.68, 0.55]),
        (ParaffinCracking, P, 10, &[0.49, 0.63, 1.09, 0.89, 1.24]),
        (NaphtheneCracking, N, 8, &[0.09]),
        (NaphtheneCracking, N, 9, &[1.27, 1.27]),
        (NaphtheneCracking, N, 10, &[1.84, 1.34, 0.80]),
        (Dealkylation, A, 8, &[0.01]),
        (Dealkylation, A, 9, &[0.05, 0.05]),
        (Dealkylation, A, 10, &[0.06, 0.06]),
    ];
    let whole = whole
        .into_iter()
        .flat_map(|(class, from, to, first, rates)| {
            (first..).zip(rates).map(move |(n, &rate)| KraneStep {
                class,
                from: from(n),
                to: to(n),
                fragment: None,
                rate,
            })
        });
    let broken = broken.into_iter().flat_map(|(class, kind, n, rates)| {
        (1..).zip(rates).map(move |(lost, &rate)| KraneStep {
            class,
            from: kind(n),
            to: kind(n - lost),
            fragment: Some(P(lost)),
            rate,
        })
    });
    whole.chain(broken).collect()
}

/// What a catalyst does faster or slower than Krane's. One each is the law as printed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KraneFactors {
    /// Naphthenes to aromatics, and benzene back.
    pub dehydrogenation: f64,
    /// Paraffins to naphthenes.
    pub cyclization: f64,
    /// Paraffins and naphthenes to smaller ones.
    pub cracking: f64,
}

impl KraneFactors {
    pub const PRINTED: Self = Self {
        dehydrogenation: 1.0,
        cyclization: 1.0,
        cracking: 1.0,
    };

    fn of(&self, class: StepClass) -> f64 {
        match class {
            StepClass::Dehydrogenation | StepClass::Hydrogenation => self.dehydrogenation,
            StepClass::Cyclization => self.cyclization,
            StepClass::ParaffinCracking | StepClass::NaphtheneCracking => self.cracking,
            _ => 1.0,
        }
    }
}

/// Smith's constants. Rates are kmol/(h kg of catalyst), with partial pressures in atmospheres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SmithRates {
    /// Naphthene to aromatic and 3 H2.
    pub dehydrogenation: f64,
    /// Its equilibrium constant, atm³.
    pub aromatic_equilibrium: f64,
    /// Naphthene and H2 to paraffin.
    pub ring_opening: f64,
    /// Its equilibrium constant, 1/atm.
    pub paraffin_equilibrium: f64,
    /// Paraffins, and naphthenes at the same rate, to equal moles of C1 to C5.
    pub cracking: f64,
}

impl SmithRates {
    /// Smith's temperatures are in degrees Rankine. numbers: published (Smith 1959, in Varela 1971, pp. 17-18)
    pub fn at_rankine(t: f64) -> Self {
        Self {
            dehydrogenation: det::exp(23.21 - 34_750.0 / t),
            aromatic_equilibrium: det::exp(46.15 - 46_045.0 / t),
            ring_opening: det::exp(35.98 - 59_600.0 / t),
            paraffin_equilibrium: det::exp(8_000.0 / t - 7.12),
            cracking: det::exp(42.97 - 62_300.0 / t),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RateLaw {
    Krane(KraneFactors),
    Smith,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bed {
    pub catalyst_kg: f64,
    /// What the fired heater in front of the bed delivers.
    pub inlet_k: f64,
    pub pressure_kpa: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BedOutlet {
    pub kelvin: f64,
    pub flows: Flows,
}

impl From<GasError> for ReformerError {
    fn from(error: GasError) -> Self {
        Self::OutsideEnvelopeOrIow {
            detail: error.to_string(),
        }
    }
}

fn dot(a: &Flows, b: &Flows) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn moved(from: &Flows, by: f64, along: &Flows) -> Flows {
    std::array::from_fn(|i| from[i] + by * along[i])
}

/// The rate law in one bed, ready to be asked for kmol/h made per kilogram of catalyst.
enum Kinetics {
    Krane {
        steps: Vec<(KraneStep, f64)>,
        oil_kg_h: f64,
    },
    Smith {
        atm: f64,
    },
}

impl Kinetics {
    fn new(law: &RateLaw, pressure_kpa: f64, oil_kg_h: f64) -> Self {
        match law {
            RateLaw::Smith => Self::Smith {
                atm: pressure_kpa / KPA_PER_ATM,
            },
            RateLaw::Krane(factors) => Self::Krane {
                steps: krane_steps()
                    .into_iter()
                    .map(|step| {
                        let grows = step.class.pressure_exponent();
                        let share = det::exp(grows * det::ln(pressure_kpa / BASE_KPA));
                        (step, step.rate * factors.of(step.class) * share)
                    })
                    .collect(),
                oil_kg_h,
            },
        }
    }

    fn made(&self, kelvin: f64, flows: &Flows) -> Flows {
        let mut made = [0.0; LUMPS.len()];
        match self {
            Self::Krane { steps, oil_kg_h } => {
                let colder = (1.0 / kelvin - 1.0 / BASE_K) * 1000.0 / GAS_CONSTANT_CAL;
                for (step, rate) in steps {
                    let from = index(step.from);
                    let extent =
                        rate * det::exp(-step.class.activation() * colder) * flows[from].max(0.0)
                            / oil_kg_h;
                    made[from] -= extent;
                    made[index(step.to)] += extent;
                    if let Some(fragment) = step.fragment {
                        made[index(fragment)] += extent;
                    }
                    made[0] += step.hydrogen() * extent;
                }
            }
            // numbers: exact (degrees Rankine, atoms)
            Self::Smith { atm } => {
                let k = SmithRates::at_rankine(1.8 * kelvin);
                let share = flows.map(|f| f.max(0.0));
                let total: f64 = share.iter().sum();
                let share = share.map(|f| f / total);
                let hydrogen = atm * share[0];
                for n in 6..=10 {
                    let [p, r, a] =
                        [Lump::Paraffin(n), Lump::Naphthene(n), Lump::Aromatic(n)].map(index);
                    let [paraffin, naphthene, aromatic] = [p, r, a].map(|i| atm * share[i]);
                    let to_aromatic = k.dehydrogenation
                        * (naphthene
                            - aromatic * (hydrogen * hydrogen * hydrogen) / k.aromatic_equilibrium);
                    let to_paraffin =
                        k.ring_opening * (naphthene * hydrogen - paraffin / k.paraffin_equilibrium);
                    let [cracked_p, cracked_n] = [p, r].map(|i| k.cracking * share[i]);
                    let n = f64::from(n);
                    made[p] += to_paraffin - cracked_p;
                    made[r] -= to_aromatic + to_paraffin + cracked_n;
                    made[a] += to_aromatic;
                    // The atoms of P + (n-3)/3 H2 = n/15 (C1 + … + C5), and of N + n/3 H2 the same.
                    made[0] += 3.0 * to_aromatic
                        - to_paraffin
                        - (n - 3.0) / 3.0 * cracked_p
                        - n / 3.0 * cracked_n;
                    for light in &mut made[1..=5] {
                        *light += n / 15.0 * (cracked_p + cracked_n);
                    }
                }
            }
        }
        made
    }
}

/// Finds the temperature at which these flows carry `heat`, starting from `kelvin`.
fn temperature(
    gas: &NaphthaGas,
    flows: &Flows,
    heat: f64,
    mut kelvin: f64,
) -> Result<f64, ReformerError> {
    for _ in 0..20 {
        let here = dot(flows, &gas.enthalpies(kelvin)?);
        let capacity = dot(flows, &gas.enthalpies(kelvin - 1.0)?) - here;
        let change = (here - heat) / capacity;
        kelvin += change;
        if change.abs() < 1e-9 {
            return Ok(kelvin);
        }
    }
    Err(ReformerError::OutsideEnvelopeOrIow {
        detail: format!("no temperature closes the heat balance near {kelvin:.0} K"),
    })
}

fn within(what: &str, value: f64, [low, high]: [f64; 2]) -> Result<(), ReformerError> {
    if (low..=high).contains(&value) {
        return Ok(());
    }
    Err(ReformerError::OutsideEnvelopeOrIow {
        detail: format!("{what} {value} outside [{low}, {high}]"),
    })
}

/// Sends `feed` through the beds one after the other. The heat balance gives the temperature at every step, so no energy is
/// lost to the method.
pub fn run_train(
    gas: &NaphthaGas,
    law: &RateLaw,
    feed: &Flows,
    beds: &[Bed],
) -> Result<Vec<BedOutlet>, ReformerError> {
    let oil_kg_h: f64 = LUMPS
        .iter()
        .zip(feed)
        .filter(|(lump, _)| lump.atoms()[0] >= 6)
        .map(|(lump, flow)| molar_mass(*lump) * flow)
        .sum();
    let good = |x: &f64| x.is_finite() && *x >= 0.0;
    if !feed.iter().all(good) || feed[0] <= 0.0 || oil_kg_h <= 0.0 {
        return Err(ReformerError::InvalidCard {
            detail: "a reformer needs hydrogen, oil of C6 to C10, and no negative flow",
        });
    }
    if let RateLaw::Krane(f) = law
        && ![f.dehydrogenation, f.cyclization, f.cracking]
            .iter()
            .all(good)
    {
        return Err(ReformerError::InvalidCard {
            detail: "a factor on a rate must be finite and not negative",
        });
    }
    let mut flows = *feed;
    let mut outlets = Vec::with_capacity(beds.len());
    for bed in beds {
        within("bed inlet temperature (K)", bed.inlet_k, INLET_RANGE_K)?;
        within("bed pressure (kPa)", bed.pressure_kpa, PRESSURE_RANGE_KPA)?;
        if !(bed.catalyst_kg.is_finite() && bed.catalyst_kg > 0.0) {
            return Err(ReformerError::InvalidCard {
                detail: "a bed needs catalyst",
            });
        }
        let kinetics = Kinetics::new(law, bed.pressure_kpa, oil_kg_h);
        let heat = dot(&flows, &gas.enthalpies(bed.inlet_k)?);
        let step = bed.catalyst_kg / STEPS_PER_BED as f64;
        let mut kelvin = bed.inlet_k;
        let mut slope = |at: &Flows| {
            kelvin = temperature(gas, at, heat, kelvin)?;
            within("bed temperature (K)", kelvin, [300.0, HOTTEST_K])?; // numbers: exact (the gas data begin here)
            Ok::<_, ReformerError>(kinetics.made(kelvin, at))
        };
        for _ in 0..STEPS_PER_BED {
            let a = slope(&flows)?;
            let b = slope(&moved(&flows, step / 2.0, &a))?;
            let c = slope(&moved(&flows, step / 2.0, &b))?;
            let d = slope(&moved(&flows, step, &c))?;
            let mean = std::array::from_fn(|i| (a[i] + 2.0 * (b[i] + c[i]) + d[i]) / 6.0); // numbers: solver
            flows = moved(&flows, step, &mean);
        }
        outlets.push(BedOutlet {
            kelvin: temperature(gas, &flows, heat, kelvin)?,
            flows,
        });
    }
    Ok(outlets)
}
