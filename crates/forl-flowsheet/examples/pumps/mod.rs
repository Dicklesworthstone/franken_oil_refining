//! The pumps that lift the liquids of `crude_refinery.rs`, and the power that their motors need (`forl_flowsheet::pumps`, RC-33.75, RC-33.77).
//!
//! FORL's units have always got their liquids at the pressure that they need, and nobody said who gives it. Twenty-two pumps do. No stream changes.
//!
//! - **Before a pump** stands the pressure of the unit that it draws from. What a tower gives at its side counts as if it came from the top.
//! - **Behind it** stands the pressure of the unit that it feeds, and what a fired heater and each exchanger on the way take. Both losses are those of the
//!   crude unit in Dewania, Iraq (Waheeb), and so is the whole rise for the crude. For every other unit they are copies.
//! - **The exchangers** are those that FORL has: the preheat train's for what leaves both towers, and the feed's of hydrotreaters and reformer.
//! - **Water** has the density and the heat of FrankenSim's IF97 where it boils, and so has the amine's solution. Where it boils is said by SR1-86. An oil has that of 60 °F, although most come hot and lighter: a hot oil
//!   has more volume to lift, so its pump needs more than FORL says.
//!
//! - **Eight pumps at the two towers** lift the reflux, what is pumped around, the naphtha from the crude tower's head, and the kerosene. How much each
//!   raises the pressure is a copy: what the same service gets in the new unit designed for Taranto (`unit-pump/` in the figures).
//!
//! Pumps inside the other units, the coker's recycle and all fans are not here.
//!
//! numbers: published (tests/fixtures/plant)

use super::gas_machines::Pushed;
use super::own_gas::{HOUR_S, OwnGas};
use super::refinery::{Basis, id, joints, plant::plant, reformer_drums, regenerator_operation};
use super::{Whole, ZERO_K, gravity, naphtha_treater, tonnes};
use forl_flowsheet::cracker::heat::GRAVITY as CRACKED;
use forl_flowsheet::crude_tower::CrudeRun;
use forl_flowsheet::network::ProcessStream;
use forl_flowsheet::network::gas::GasError;
use forl_flowsheet::network::petroleum::WATER_KG_M3;
use forl_flowsheet::network::tube::LiquidWater;
use forl_flowsheet::network::water::Saturation;
use forl_flowsheet::own_gas::{FEED_WATER_K, STEAM_PA};
use forl_flowsheet::pumps::{Driven, GRAVITY, PumpError};
pub use forl_flowsheet::pumps::{INDEX_40, Lift};
use forl_flowsheet::steam_turbine::Fall;
use forl_unitops::crude::cuts::hot_density;

/// numbers: exact
const ATMOSPHERE: f64 = 101_325.0;
/// Two standards say where water boils, and they differ a little. So much above that pressure it is liquid by both.
/// numbers: solver
const ABOVE: f64 = 1.001;

/// Boiling water at this temperature or this pressure.
struct Boiling {
    pascal: f64,
    liquid: LiquidWater,
}

impl Boiling {
    fn from(line: Saturation) -> Result<Self, GasError> {
        Ok(Self {
            pascal: line.pressure_pa,
            liquid: LiquidWater::at(line.temperature_k, ABOVE * line.pressure_pa)?,
        })
    }

    fn at(kelvin: f64) -> Result<Self, GasError> {
        Self::from(Saturation::at_temperature(kelvin)?)
    }

    fn under(pascal: f64) -> Result<Self, GasError> {
        Self::from(Saturation::at_pressure(pascal)?)
    }
}

/// Why there is no answer for an hour: water's properties, or the pump that cannot be.
#[derive(Debug)]
pub enum Unlifted {
    Water(GasError),
    Pump(&'static str, PumpError),
}

pub struct Lifted {
    pub name: &'static str,
    pub lift: Lift,
    /// What its liquid passes on the way: fired heaters and exchangers.
    pub passes: [usize; 2],
    /// None: nothing flows and the pump stands still.
    pub driven: Option<Driven>,
}

impl Lifted {
    pub fn wire_w(&self) -> f64 {
        self.driven.map_or(0.0, |driven| driven.wire_w)
    }

    pub fn shaft_w(&self) -> f64 {
        self.driven.map_or(0.0, |driven| driven.shaft_w)
    }
}

/// The heat that cooling water takes away, W: of the steam behind the turbine, and of the coolers behind the machines for gas.
pub fn cooled_w(own: &OwnGas, pushed: &[Pushed]) -> Result<[f64; 2], GasError> {
    // The blower for air has no cooler.
    let coolers = pushed.iter().filter(|one| one.name != "air-blower");
    Ok([
        condensed_w(&own.steam.mains.parts[2])?,
        coolers.map(Pushed::cooled_w).sum(),
    ])
}

/// What the steam behind the turbine's last part gives to the water of its condenser, W.
pub fn condensed_w(last: &Fall) -> Result<f64, GasError> {
    let water_j_kg = condensate_j_kg(last.behind.pascal)?;
    Ok((last.through_kg_s + last.around_kg_s) * (last.behind.j_kg - water_j_kg))
}

/// What a kilogram keeps that has condensed under this pressure, J.
pub fn condensate_j_kg(pascal: f64) -> Result<f64, GasError> {
    Ok(Boiling::under(pascal)?.liquid.j_kg)
}

/// The cooling water that takes this heat, kg/s.
pub fn water_kg_s(watt: f64) -> Result<f64, GasError> {
    let [colder, hotter] = tower_k().map(|kelvin| Boiling::at(kelvin).map(|at| at.liquid.j_kg));
    Ok(watt / (hotter? - colder?))
}

/// How cold the water comes and how hot it leaves, K, at the cooling tower whose temperatures FORL copies.
pub fn tower_k() -> [f64; 2] {
    ["cold_water", "hot_water"].map(|end| plant("pumps/netl-b1a", end) + ZERO_K)
}

type Asked = (&'static str, Lift, [usize; 2]);

/// The two pumps whose work hangs on the condenser behind the turbine: for its condensate, and for all cooling water, which comes at `cold_k`.
pub fn behind_the_condenser(
    last: &Fall,
    cooled_w: f64,
    cold_k: f64,
) -> Result<[Asked; 2], GasError> {
    let tank = Boiling::at(FEED_WATER_K)?;
    let condensate = Boiling::under(last.behind.pascal)?;
    let cold = Boiling::at(cold_k)?.liquid.kg_m3;
    let head = plant("pumps/netl-b1a", "circulating_head");
    let one = |name, kg_s, kg_m3, pascal| {
        let lift = Lift {
            kg_s,
            kg_m3,
            pascal,
        };
        (name, lift, [0, 0])
    };
    Ok([
        one(
            "condensate",
            last.through_kg_s + last.around_kg_s,
            condensate.liquid.kg_m3,
            [condensate.pascal, tank.pascal],
        ),
        one(
            "cooling-water",
            water_kg_s(cooled_w)?,
            cold,
            [ATMOSPHERE, ATMOSPHERE + head * cold * GRAVITY],
        ),
    ])
}

fn asked(
    basis: &Basis,
    whole: &Whole<'_>,
    own: &OwnGas,
    cooled_w: f64,
) -> Result<Vec<Asked>, GasError> {
    let kg_s = |stream: &ProcessStream| 1e3 * tonnes(basis, stream) / HOUR_S;
    let heavy = |stream: &ProcessStream| gravity(basis, &stream.inventory) * WATER_KG_M3;
    let naphtha =
        |stream: &ProcessStream| 1e3 * tonnes(basis, stream) / naphtha_treater::volume_m3(stream);
    let dewania = |quantity: &str| 1e5 * plant("crude-unit/dewania", quantity);
    let [heater, exchanger] = [
        dewania("heater_loss"),
        dewania("first_exchanger_loss") + dewania("second_exchanger_loss"),
    ];
    let behind = |pascal: f64, [fires, others]: [usize; 2]| {
        pascal + fires as f64 * heater + others as f64 * exchanger
    };
    let towers = [&whole.front.tower, &whole.front.vacuum].map(|one| one.inner().operation());
    let [crude, vacuum] = towers.map(|operation| &operation.tower);
    let dehexanizer = super::dehexanizer().trays.bottom_pa;
    let coker = ATMOSPHERE + 1e5 * whole.front.coker.inner().operation().drum_barg;
    let cracker = ATMOSPHERE + 1e5 * plant("cracker/trecate", "flue_gas_pressure");
    let gasoline = 1e6 * plant("compressor/sun-2023", "suction_pressure");
    let gas_plant = whole.front.gas_plant.inner().duty();
    let bed = 1e6 * plant("hydrotreater/bandar-abbas", "pressure");
    let kaduna = naphtha_treater::KG_CM2 * naphtha_treater::kaduna("pressure");
    let reformer = 1e3 * plant("reformer/pashikanti", "pressure_1");
    let drums = reformer_drums();
    let regenerator = regenerator_operation().stripper.reboiler_pa;
    let treated = &own.naphtha.run.output.outlets[0];

    let sum = |of: &[(&str, f64)]| of.iter().map(|one| one.1).sum::<f64>() / HOUR_S;
    let tank = Boiling::at(FEED_WATER_K)?;
    let amine = Boiling::at(joints::LEAN_K)?.liquid.kg_m3;

    let one = |name, kg_s, kg_m3, before: f64, to: f64, passes| {
        let pascal = [before, behind(to, passes)];
        let lift = Lift {
            kg_s,
            kg_m3,
            pascal,
        };
        (name, lift, passes)
    };
    let oil = |name, stream: &ProcessStream, kg_m3, before, to, passes| {
        one(name, kg_s(stream), kg_m3, before, to, passes)
    };
    let of = |unit, index| whole.outlet(unit, index);
    let feed = whole.comes()[0].1;
    let (gasoil, diesel) = (of("GASOILS", 0), of("DIESELS", 0));
    let whole_oil = plant("crude/leona", "specific_gravity") * WATER_KG_M3;
    let liquid = whole.rest.outlet("REFSEP", 0);
    let lean = [
        whole.rest.outlet("REGENERATOR", 0),
        &own.washed.units[&id("GASREGENERATOR")].outlets[0],
    ];
    let mut pumps = vec![
        // Its rise is the printed one of the whole way to the tower.
        one(
            "crude",
            kg_s(feed),
            whole_oil,
            ATMOSPHERE,
            ATMOSPHERE + dewania("charge_pump"),
            [0, 0],
        ),
        oil(
            "crude-residue",
            of("TOWER", 6),
            heavy(of("TOWER", 6)),
            crude.bottom_pa,
            vacuum.bottom_pa,
            [1, 0],
        ),
        oil(
            "vacuum-residue",
            of("VACUUM", 4),
            heavy(of("VACUUM", 4)),
            vacuum.bottom_pa,
            coker,
            [1, 1],
        ),
        oil(
            "gas-oils",
            gasoil,
            heavy(gasoil),
            vacuum.top_pa,
            cracker,
            [1, 1],
        ),
        oil("diesels", diesel, heavy(diesel), crude.top_pa, bed, [1, 2]),
        oil(
            "naphtha",
            of("DEHEXANIZER", 0),
            naphtha(of("DEHEXANIZER", 0)),
            dehexanizer,
            kaduna,
            [1, 1],
        ),
        oil(
            "treated-naphtha",
            treated,
            naphtha(treated),
            naphtha_treater::STRIPPER_PA,
            reformer,
            [1, 2],
        ),
        oil(
            "reformer-liquid",
            liquid,
            naphtha(liquid),
            drums[0].pascal,
            drums[2].pascal,
            [0, 0],
        ),
        oil("amine", lean[0], amine, regenerator, bed, [0, 0]),
        oil(
            "fuel-gas-amine",
            lean[1],
            amine,
            regenerator,
            gas_plant.wash.pascal,
            [0, 0],
        ),
        oil(
            "cracked-gasoline",
            of("CRACKER", 1),
            CRACKED[0] * WATER_KG_M3,
            gasoline,
            gas_plant.absorber.pascal,
            [0, 0],
        ),
        one(
            "feed-water",
            sum(&own.steam.made),
            tank.liquid.kg_m3,
            tank.pascal,
            STEAM_PA,
            [0, 0],
        ),
    ];
    let last = &own.steam.mains.parts[2];
    pumps.extend(behind_the_condenser(last, cooled_w, tower_k()[0])?);
    Ok(pumps)
}

/// The liquid on a stage of a tower: kg/m³ as hot as it is there, and its pressure.
fn on(run: &CrudeRun, stage: usize) -> [f64; 2] {
    let stage = &run.tower.stages[stage];
    let cold = stage.liquid.iter().zip(&run.slices.gravity);
    let volume: f64 = cold.map(|(kg, gravity)| kg / (gravity * WATER_KG_M3)).sum();
    let dense = stage.liquid.iter().sum::<f64>() / volume;
    [hot_density(stage.kelvin, dense), stage.pascal]
}

/// The pumps at the two towers (RC-33.77): for the reflux, for what is pumped around, and for two products that nothing lifted. Taranto's design has no
/// pump for a reflux of its crude tower. FORL's gets the rise of the pump that lifts the naphtha from the same tower's head.
fn at_towers(basis: &Basis, whole: &Whole<'_>) -> Vec<Asked> {
    let kg_s = |stream: &ProcessStream| 1e3 * tonnes(basis, stream) / HOUR_S;
    let rise = |service: &str| {
        let of = |quantity: &str| 1e5 * plant(&format!("unit-pump/{service}"), quantity);
        of("pressure_behind") - of("pressure_before")
    };
    let one = |name, service, kg_s, [kg_m3, before]: [f64; 2]| {
        let pascal = [before, before + rise(service)];
        let lift = Lift {
            kg_s,
            kg_m3,
            pascal,
        };
        (name, lift, [0, 0])
    };
    let (crude, vacuum) = (&whole.tower, &whole.vacuum);
    let towers = [&whole.front.tower, &whole.front.vacuum].map(|one| one.inner().operation());
    let around = |name, service, run: &CrudeRun, tower: usize, pump: usize| {
        let tray = towers[tower].tower.pumparounds[pump].tray;
        let kg_s = run.tower.pumped_kg_h[pump] / HOUR_S;
        one(name, service, kg_s, on(run, tray))
    };
    let back = |run: &CrudeRun| run.tower.reflux_kg_h / HOUR_S;
    let head = "unstabilized-naphtha";
    let (naphtha, kerosene) = (whole.outlet("OVERHEAD", 0), whole.outlet("TOWER", 2));
    let light = 1e3 * tonnes(basis, naphtha) / naphtha_treater::volume_m3(naphtha);
    let cold = gravity(basis, &kerosene.inventory) * WATER_KG_M3;
    let side = on(crude, towers[0].tower.sides[0].tray)[1];
    vec![
        one("tower-reflux", head, back(crude), on(crude, 0)),
        around("tower-top-pumparound", "top-pumparound", crude, 0, 0),
        around("tower-middle-pumparound", "middle-pumparound", crude, 0, 1),
        around("tower-bottom-pumparound", "bottom-pumparound", crude, 0, 2),
        one(head, head, kg_s(naphtha), [light, on(crude, 0)[1]]),
        one("kerosene", "kerosene", kg_s(kerosene), [cold, side]),
        one(
            "vacuum-reflux",
            "light-vacuum-gas-oil",
            back(vacuum),
            on(vacuum, 0),
        ),
        around("vacuum-pumparound", "heavy-vacuum-gas-oil", vacuum, 1, 0),
    ]
}

/// All pumps in one hour, each with the best that the regulation's formula has for it. `cooled_w` is all heat that the cooling water takes.
pub fn run(
    basis: &Basis,
    whole: &Whole<'_>,
    own: &OwnGas,
    cooled_w: f64,
) -> Result<Vec<Lifted>, Unlifted> {
    let mut asked = asked(basis, whole, own, cooled_w).map_err(Unlifted::Water)?;
    asked.extend(at_towers(basis, whole));
    let each = asked.into_iter().map(|(name, lift, passes)| {
        Ok(Lifted {
            name,
            lift,
            passes,
            driven: lift
                .lifted(INDEX_40)
                .map_err(|error| Unlifted::Pump(name, error))?,
        })
    });
    each.collect()
}
