//! The chemistry of the sulfur unit's furnace: what burns, how hot it gets, and what comes out.
//!
//! `fs-thermochem` finds the composition of least Gibbs energy that keeps every atom and the enthalpy of what was fed,
//! from NASA's tables for 25 gases (`web/data/gases.txt`). Nothing here states a flame temperature. The air is
//! whatever leaves two parts of hydrogen sulfide to one of sulfur dioxide, which is how a Claus unit is run, because
//! the converters behind it use them up in that proportion.

use std::collections::BTreeMap;

use fs_evidence::ValidityDomain;
use fs_matdb::{ConstitutiveModelCard, InitialStatePolicy, LawId, LawParameter, Provenance};
use fs_qty::{Amount, Energy, MolarMass, Pressure, Temperature};
use fs_thermochem::equilibrium::composition::{
    EquilibriumEnthalpySolveV1, EquilibriumSolveV1, IdealGasEquilibriumV1,
};
use fs_thermochem::{
    ChargeVector, ElementId, ElementalMatrix, ElementalReferenceIdV1, MolarEnergyQuantityV1,
    MolarThermalQuantityV1, NASA9_LAW_ID_V1, NASA9_LAW_VERSION_V1, NASA9_STATE_SCHEMA_VERSION_V1,
    Nasa9RegionV1, Nasa9StandardStateModelV1, ReferenceEquationOfStateV1, SpeciesId,
    StandardStateConventionV1, StandardStatePhaseV1, required_nasa9_parameter_dims,
};

use crate::given;
use crate::weather::{Weather, ZERO_C};

const TABLES: &str = include_str!("../../data/gases.txt");

/// Any refusal of the solver or fault in the tables, in words.
type Outcome<T> = Result<T, String>;
fn words(e: impl std::fmt::Debug) -> String {
    format!("{e:?}")
}

/// A flow of gas: moles a second of each species.
pub type Flow = BTreeMap<&'static str, f64>;
fn species(name: &str) -> Outcome<SpeciesId> {
    SpeciesId::new(name).map_err(words)
}

pub struct Gases {
    bank: IdealGasEquilibriumV1,
    /// Molar mass [kg/mol].
    mass: BTreeMap<&'static str, f64>,
}
impl Gases {
    pub fn new() -> Outcome<Self> {
        let standard = StandardStateConventionV1::new(
            StandardStatePhaseV1::Gas,
            ReferenceEquationOfStateV1::IdealGas,
            Pressure::new(1.0e5),
            ElementalReferenceIdV1::new("nasa-glenn-298.15K").map_err(words)?,
        )
        .map_err(words)?;
        let mut found: Vec<(&'static str, &'static str, f64, Vec<Nasa9RegionV1>)> = Vec::new();
        for line in TABLES.lines() {
            let mut parts = line.split_whitespace();
            match parts.next() {
                Some("gas") => {
                    let mut next = || parts.next().ok_or("a gas without its data");
                    let (name, atoms, mass) = (next()?, next()?, next()?);
                    found.push((
                        name,
                        atoms,
                        mass.parse::<f64>().map_err(words)? * 1.0e-3,
                        Vec::new(),
                    ));
                }
                Some("range") => {
                    let v = parts
                        .map(str::parse)
                        .collect::<Result<Vec<f64>, _>>()
                        .map_err(words)?;
                    if v.len() != 11 {
                        return Err(format!("a range of {} numbers", v.len()));
                    }
                    let mut parameters = BTreeMap::new();
                    let values = v[2..].iter().copied().chain([1.0e5]);
                    for ((name, dims), value) in
                        required_nasa9_parameter_dims().into_iter().zip(values)
                    {
                        parameters.insert(name.to_string(), LawParameter { value, dims });
                    }
                    let card = ConstitutiveModelCard {
                        law: LawId(NASA9_LAW_ID_V1.into()),
                        law_version: NASA9_LAW_VERSION_V1,
                        parameters,
                        state_schema_version: NASA9_STATE_SCHEMA_VERSION_V1,
                        initial_state: InitialStatePolicy::ZeroInternalState,
                        validity: ValidityDomain::unconstrained().with("T", v[0], v[1]),
                        sources: Vec::new(),
                        provenance: Provenance {
                            source: "NASA/TP-2002-211556, NASA Glenn thermodynamic tables".into(),
                            license: "US government work".into(),
                            artifact: None,
                        },
                    };
                    let gas = found.last_mut().ok_or("a range before its gas")?;
                    gas.3.push(Nasa9RegionV1::from_card(card).map_err(words)?);
                }
                _ => {}
            }
        }
        let elements = ["C", "H", "N", "O", "S"];
        let count = |atoms: &str, element: &str| -> i128 {
            atoms
                .split(',')
                .filter_map(|a| a.strip_prefix(element))
                .find_map(|n| n.parse().ok())
                .unwrap_or(0)
        };
        let names = found
            .iter()
            .map(|g| species(g.0))
            .collect::<Outcome<Vec<_>>>()?;
        let rows = elements
            .iter()
            .map(|e| found.iter().map(|g| count(g.1, e)).collect())
            .collect();
        let matrix = ElementalMatrix::new(
            elements
                .iter()
                .map(|e| ElementId::new(*e).map_err(words))
                .collect::<Outcome<Vec<_>>>()?,
            names.clone(),
            rows,
        )
        .map_err(words)?;
        let charges = ChargeVector::new(names, vec![0; found.len()]).map_err(words)?;
        let mass = found.iter().map(|g| (g.0, g.2)).collect();
        let models = found
            .into_iter()
            .map(|(name, _, mass, ranges)| {
                // NASA's ranges meet at 1000 K to a thousandth of a joule a mole; more than a tenth would be refused.
                let (energy, entropy) = (
                    MolarEnergyQuantityV1::new(0.1),
                    MolarThermalQuantityV1::new(1.0e-3),
                );
                Nasa9StandardStateModelV1::new(
                    species(name)?,
                    MolarMass::new(mass),
                    standard.clone(),
                    ranges,
                )
                .and_then(|gas| {
                    gas.with_caloric_continuity(Temperature::new(400.0), energy, entropy)
                })
                .map_err(words)
            })
            .collect::<Outcome<Vec<_>>>()?;
        Ok(Self {
            bank: IdealGasEquilibriumV1::new(matrix, charges, models).map_err(words)?,
            mass,
        })
    }
    fn feed(flow: &Flow) -> Outcome<Vec<(SpeciesId, Amount)>> {
        flow.iter()
            .map(|(name, n)| Ok((species(name)?, Amount::new(*n))))
            .collect()
    }
    /// Kilograms a second.
    pub fn kilograms(&self, flow: &Flow) -> f64 {
        flow.iter().map(|(name, n)| n * self.mass[name]).sum()
    }
    /// A flow of so many kilograms an hour, from its composition by moles.
    pub fn flow(&self, kg_h: f64, parts: &[(&'static str, f64)]) -> Flow {
        let mole: f64 = parts.iter().map(|(name, x)| x * self.mass[name]).sum();
        parts
            .iter()
            .map(|(name, x)| (*name, x * kg_h / 3600.0 / mole))
            .collect()
    }
    /// Enthalpy a flow carries, heat of formation included [W].
    pub fn enthalpy(&self, flow: &Flow, kelvin: f64) -> Outcome<f64> {
        Ok(self
            .bank
            .feed_enthalpy(Temperature::new(kelvin), &Self::feed(flow)?, || false)
            .map_err(words)?
            .value())
    }
    /// What a flow becomes when it settles at a pressure and keeps its enthalpy: temperature [K] and composition.
    pub fn settle(&self, flow: &Flow, enthalpy: f64, pressure: f64) -> Outcome<(f64, Flow)> {
        let feed = Self::feed(flow)?;
        let within = |low: f64, tries: usize| {
            let controls = EquilibriumEnthalpySolveV1 {
                equilibrium: EquilibriumSolveV1 {
                    maximum_iterations: tries,
                    ..EquilibriumSolveV1::default()
                },
                minimum_temperature_k: low,
                maximum_temperature_k: 3000.0,
                enthalpy_tolerance_j: 1.0e-7 * enthalpy.abs().max(1.0),
                maximum_temperature_iterations: 128,
            };
            self.bank
                .equilibrate_hp_enthalpy(
                    Pressure::new(pressure),
                    &feed,
                    Energy::new(enthalpy),
                    controls,
                    || false,
                )
                .map_err(words)
        };
        // With hardly any sulfide left the solver does not settle at the cold end of the range, so it may start warmer.
        let end = within(400.0, 128)
            .or_else(|_| within(700.0, 512))
            .or_else(|_| within(1000.0, 512))
            .or_else(|_| within(1500.0, 512))?;
        let made = self
            .mass
            .keys()
            .map(|name| {
                let id = species(name)?;
                let n = end
                    .species()
                    .iter()
                    .find(|s| s.species == id)
                    .map_or(0.0, |s| s.amount.value());
                Ok((*name, n))
            })
            .collect::<Outcome<Flow>>()?;
        Ok((end.temperature().value(), made))
    }
}

/// The furnace at one load.
#[derive(Clone, Debug)]
pub struct Furnace {
    /// Outlet temperature [K] and what leaves [mol/s].
    pub kelvin: f64,
    pub out: Flow,
    /// Combustion air, moist [mol/s] and [kg/s].
    pub air: f64,
    pub air_kg: f64,
    /// Both acid gases together [kg/s].
    pub acid_kg: f64,
    /// Sulfur fed as hydrogen sulfide, and the share of it that leaves as the element.
    pub sulfur: f64,
    pub conversion: f64,
}
/// Atoms of sulfur a flow holds as the element, S to S8 [mol/s].
pub fn elemental(flow: &Flow) -> f64 {
    flow.iter()
        .filter_map(|(name, n)| {
            if *name == "S" {
                Some(*n)
            } else {
                name.strip_prefix('S')
                    .and_then(|m| m.parse::<f64>().ok())
                    .map(|m| m * n)
            }
        })
        .sum()
}
/// Gauge pressure in the furnace [Pa]: the acid gas arrives at it.
pub const GAUGE: f64 = given::AMINE_GAS_P.value * given::KGF_CM2.value;

/// The two published acid gases, scaled by `load`, and the enthalpy that they bring [W].
fn acid(gases: &Gases, load: f64) -> Outcome<(Flow, f64)> {
    use given::*;
    let amine = gases.flow(
        AMINE_GAS.value * load,
        &[
            ("H2S", AMINE_H2S.value),
            ("H2O", AMINE_H2O.value),
            ("H2", AMINE_H2.value),
            ("CH4", AMINE_CH4.value),
        ],
    );
    let sour = gases.flow(
        SOUR_GAS.value * load,
        &[
            ("H2S", SOUR_H2S.value),
            ("NH3", SOUR_NH3.value),
            ("H2O", SOUR_H2O.value),
        ],
    );
    let brought = gases.enthalpy(&amine, AMINE_GAS_C.value + ZERO_C)?
        + gases.enthalpy(&sour, SOUR_GAS_C.value + ZERO_C)?;
    let mut all = amine;
    for (name, n) in sour {
        *all.entry(name).or_insert(0.0) += n;
    }
    Ok((all, brought))
}
/// Moist air with so many moles of dry air [mol/s]. The noble gases, one part in a hundred, count as nitrogen.
fn moist(dry: f64, weather: &Weather) -> Flow {
    let e = weather.air().vapor_pressure_pa;
    Flow::from([
        ("O2", dry * given::DRY_O2.value),
        ("N2", dry * (1.0 - given::DRY_O2.value)),
        ("H2O", dry * e / (weather.pascal - e)),
    ])
}
fn mixed(a: &Flow, b: &Flow) -> Flow {
    let mut all = a.clone();
    for (name, n) in b {
        *all.entry(name).or_insert(0.0) += n;
    }
    all
}

/// How hot the gas is where acid gas has come to make up a share of it by weight: at `n` shares, evenly from 0 to 1 [K].
/// This is the temperature that the flame in `flame.rs` has wherever its two gases have mixed to that share.
pub fn sheet(gases: &Gases, weather: &Weather, n: usize) -> Outcome<Vec<f64>> {
    let (acid, brought) = acid(gases, 1.0)?;
    let air = moist(1.0, weather);
    let (heavy, light) = (gases.kilograms(&acid), gases.kilograms(&air));
    let warm = gases.enthalpy(&air, given::AIR_C.value + ZERO_C)?;
    let mut sheet = vec![None; n];
    sheet[0] = Some(given::AIR_C.value + ZERO_C);
    sheet[n - 1] = Some(given::AMINE_GAS_C.value + ZERO_C);
    for (i, to) in sheet.iter_mut().enumerate().take(n - 1).skip(1) {
        let share = i as f64 / (n as f64 - 1.0);
        let part = |flow: &Flow, by: f64| {
            flow.iter()
                .map(|(name, v)| (*name, v * by))
                .collect::<Flow>()
        };
        let (a, b) = (share / heavy, (1.0 - share) / light);
        let all = mixed(&part(&acid, a), &part(&air, b));
        *to = gases
            .settle(&all, brought * a + warm * b, PRESSURE)
            .ok()
            .map(|(kelvin, _)| kelvin);
    }
    // Close to either end there is too little of one gas for the solver to settle on. Those lie between their neighbours.
    let known: Vec<(usize, f64)> = sheet
        .iter()
        .enumerate()
        .filter_map(|(i, t)| t.map(|t| (i, t)))
        .collect();
    let mut out = vec![known[0].1];
    for pair in known.windows(2) {
        let ((from, a), (to, b)) = (pair[0], pair[1]);
        out.extend((from + 1..=to).map(|i| a + (b - a) * (i - from) as f64 / (to - from) as f64));
    }
    Ok(out)
}
/// Pressure in the furnace [Pa].
pub const PRESSURE: f64 = given::ATM.value + GAUGE;

/// Burns the published feeds, scaled by `load`, in this weather's air.
pub fn furnace(gases: &Gases, load: f64, weather: &Weather) -> Outcome<Furnace> {
    let (acid, brought) = acid(gases, load)?;
    let sulfur = acid["H2S"];
    let burn = |dry: f64| -> Outcome<(f64, Flow, Flow)> {
        let air = moist(dry, weather);
        let heat = brought + gases.enthalpy(&air, given::AIR_C.value + ZERO_C)?;
        let (kelvin, out) = gases.settle(&mixed(&acid, &air), heat, PRESSURE)?;
        Ok((kelvin, out, air))
    };
    // More air turns more of the sulfide to dioxide, so the right amount is found by halving.
    let (mut low, mut high) = (0.6 * sulfur, 6.0 * sulfur);
    let mut last = burn(high)?;
    for _ in 0..40 {
        let middle = 0.5 * (low + high);
        last = burn(middle)?;
        if last.1["H2S"] > 2.0 * last.1["SO2"] {
            low = middle
        } else {
            high = middle
        }
        if high - low < 1.0e-6 * high {
            break;
        }
    }
    let (kelvin, out, air) = last;
    Ok(Furnace {
        kelvin,
        conversion: elemental(&out) / sulfur,
        air: air.values().sum(),
        air_kg: gases.kilograms(&air),
        acid_kg: gases.kilograms(&acid),
        out,
        sulfur,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_furnace_comes_out_as_hot_as_the_plants() {
        let gases = Gases::new().expect("NASA's tables");
        let f = furnace(&gases, 1.0, &Weather::dawn()).expect("a flame");
        println!(
            "outlet {:.1} C, plant {}",
            f.kelvin - ZERO_C,
            given::FURNACE_OUT_C.value
        );
        println!(
            "conversion {:.4}, authors {}",
            f.conversion,
            given::FURNACE_CONVERSION.value
        );
        println!(
            "air {:.2} mol/s, {:.0} kg/h; sulfur fed {:.2} mol/s",
            f.air,
            f.air_kg * 3600.0,
            f.sulfur
        );
        let total: f64 = f.out.values().sum();
        for (name, n) in &f.out {
            println!("  {name:4} {:9.5} %", 100.0 * n / total);
        }
        // Equilibrium comes out 60 °C colder than the thermometer at the plant reads: under 4 percent of the absolute temperature.
        assert!((f.kelvin / (given::FURNACE_OUT_C.value + ZERO_C) - 1.0).abs() < 0.04);
        assert!((f.conversion - given::FURNACE_CONVERSION.value).abs() < 0.06);
        assert!((f.out["H2S"] / f.out["SO2"] - 2.0).abs() < 1.0e-3);
    }

    /// The sheet peaks where the oxygen is just used up, and passes through the furnace's own outlet on the way down.
    #[test]
    fn the_flame_is_hottest_where_the_oxygen_runs_out() {
        let gases = Gases::new().expect("NASA's tables");
        let f = furnace(&gases, 1.0, &Weather::dawn()).expect("a flame");
        let sheet = sheet(&gases, &Weather::dawn(), 65).expect("a sheet");
        let (at, peak) = sheet
            .iter()
            .enumerate()
            .fold((0, 0.0), |m, (i, t)| if *t > m.1 { (i, *t) } else { m });
        let share = f.acid_kg / (f.acid_kg + f.air_kg);
        let place = share * 64.0;
        let here = sheet[place as usize]
            + (sheet[place as usize + 1] - sheet[place as usize]) * place.fract();
        println!(
            "peak {:.0} C at a share of {:.3}; the furnace's own share is {share:.3} and there it is {:.0} C, outlet {:.0} C",
            peak - ZERO_C,
            at as f64 / 64.0,
            here - ZERO_C,
            f.kelvin - ZERO_C
        );
        // Nothing in it jumps: from one share to the next it never falls back and rises again.
        let top = at;
        assert!(
            sheet[..=top].windows(2).all(|w| w[1] >= w[0])
                && sheet[top..].windows(2).all(|w| w[1] <= w[0]),
            "{sheet:?}"
        );
        println!(
            "sheet {:?}",
            sheet
                .iter()
                .step_by(4)
                .map(|t| (t - ZERO_C).round())
                .collect::<Vec<_>>()
        );
        assert!((1700.0..2400.0).contains(&peak));
        assert!(
            (here - f.kelvin).abs() < 15.0,
            "{here} against {}",
            f.kelvin
        );
    }

    #[test]
    fn every_atom_of_sulfur_that_goes_in_comes_out() {
        let gases = Gases::new().expect("NASA's tables");
        let f = furnace(&gases, 0.7, &Weather::dawn()).expect("a flame");
        let held = |name: &str| match name {
            "H2S" | "SO2" | "SH" | "SO" | "COS" => 1.0,
            "CS2" => 2.0,
            _ => 0.0,
        };
        let out: f64 =
            elemental(&f.out) + f.out.iter().map(|(name, n)| held(name) * n).sum::<f64>();
        assert!(
            (out / f.sulfur - 1.0).abs() < 1.0e-8,
            "{out} of {}",
            f.sulfur
        );
    }
}
