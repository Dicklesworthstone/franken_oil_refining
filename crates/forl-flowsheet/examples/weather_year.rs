//! A year of weather for the refinery of `crude_refinery.rs`: what its cooling tower, its condenser and its turbine do in every hour of 2019 (RC-33.82).
//!
//!     cargo run --locked --release -p forl-flowsheet --example weather_year
//!
//! - **The refinery** stands in its usual hour throughout. Only the air changes: the routine reports of Detroit's airport, in UTC. A report made at 18:53
//!   stands for the hour that began at 18:00.
//! - **The tower** gives water of 16 °C as long as its fans can. When they cannot, they all run at full speed, and the water gets as warm as the air makes it.
//!   Every kilogram takes the same heat, whatever its temperature.
//! - **The turbine's** last part feels it through the condenser (`condensing/mod.rs`), and two pumps feel it a little.
//! - **Every hour** falls into one of five kinds ([`Told`], and [`Answer::fans_w`], which can be unsaid).
//! - **Frost.** The records of moist air begin at 0.01 °C. An hour whose air or dew point is colder is asked with both lifted to 0.01 °C. Such air cools less
//!   than the real one. If the tower holds 16 °C even in it, it does so in the real hour. How fast its fans would turn is not said.
//!
//! The loop of propane works harder when the water is warmer than 16 °C: its condenser, and the temperature from which it cools the stabilizer's head, get as
//! much warmer. Colder water brings it nothing here.
//!
//! Products that get warmer with the water, air that leaks into the condenser and dirt that grows are missing.
//!
//! It prints what the usual hour brings, in lines that begin with `#`, and a row for every hour: SI units, and an empty cell where nothing is said. A number behind the command is the number of the tower's cells, in place
//! of its own. Three columns answer other questions: what the last part would give with water as cold as the air's wet bulb allows, though never under 16 °C,
//! and how cold the water would be and what would be left if all fans always ran at full speed.
//!
//! numbers: published (tests/fixtures/plant)

#[allow(dead_code)]
#[path = "crude_refinery.rs"]
pub mod site;

use forl_flowsheet::cooling_tower::{TowerError, TowerOutlet};
use forl_flowsheet::light_column::ColumnError;
use forl_flowsheet::network::gas::GasError;
use forl_flowsheet::network::tube::LiquidWater;
use forl_flowsheet::pumps::Lift;
use site::cold::{self, Cold, Head};
use site::condensing::{self, Condensed};
use site::cooling::{self, CELLS, HARDEST_W, TAKEN, Uncooled, Weather, fans};
use site::deaerator::{Deaerated, Water};
use site::own_gas::OwnGas;
use site::pumps::{self, Lifted, condensate_j_kg, condensed_w, tower_k, water_kg_s};
use site::refinery::{Basis, reformer_drums};
use site::{ZERO_K, gas_machines, own_gas};

const YEAR: &str = include_str!("../../../tests/fixtures/plant/refinery_year_weather.tsv");
/// Where the records of water and moist air begin.
/// numbers: published (IAPWS SR1-86)
const FROST_K: f64 = 273.16;
/// numbers: solver
const SAME_K: f64 = 1e-7;
const TURNS: usize = 40;

/// What the usual hour brings to condenser and tower in any weather.
pub struct Usual {
    /// The boilers' water. How much steam is left for the last part of the turbine hangs on it and on the condenser's water (RC-33.89).
    pub water: Water,
    /// In the order of [`TAKEN`], W, with water of 16 °C. The last one here has no part from the pump of the cooling water.
    pub heats_w: [f64; 19],
    /// The first two parts of the turbine, less the machines for gas and all pumps that know nothing of the condenser, W.
    pub others_w: f64,
    /// What comes to the stabilizer's condenser, and the second drum's heat, W, and temperature, K.
    pub head: Head,
    pub drum: [f64; 2],
}

/// One hour that has an answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Answer {
    pub shell: Condensed,
    /// All cooling water, kg/s.
    pub water_kg_s: f64,
    /// Of the condensate and of the cooling water, W.
    pub pumps_w: f64,
    /// Of the machine that lifts the propane, W.
    pub cold_w: f64,
    /// None: they would have to move less air than the pilot's fill knows, or it is frost.
    pub fans_w: Option<f64>,
    pub tower: Option<Air>,
}

/// What a state of the tower tells about the air. There is none in the coldest air, where no search begins.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Air {
    /// In frost that of the lifted air, which the real one's does not reach.
    pub wet_bulb_k: f64,
    /// How far the tower's heat books are open, as a share.
    pub gap: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Told {
    Answered(Answer),
    Refused(String),
    /// Reports, but none with air, dew point and pressure.
    Incomplete,
    NoReport,
}

impl Told {
    pub fn answer(&self) -> Option<&Answer> {
        match self {
            Self::Answered(answer) => Some(answer),
            _ => None,
        }
    }
}

/// The tower with all its fans at full speed: the condenser that belongs to its water, and what leaves a cell.
pub struct Fast {
    pub shell: Condensed,
    pub air: Air,
}

/// What hangs on the condenser's water in one hour.
pub struct Behind {
    pub deaerated: Deaerated,
    pub shell: Condensed,
    pub cold: Cold,
    pub heat_w: f64,
    /// The pump of the cooling water.
    pub pump: Lift,
}

impl Usual {
    pub fn new(basis: &Basis) -> Self {
        let whole = site::run(basis).expect("the refinery settles");
        let dry = site::parted(basis, &whole);
        let own: OwnGas = own_gas::run(basis, &whole, &dry).expect("it burns");
        let others_w = cooling::others_w(&whole, &own).expect("water takes it");
        let lifted = pumps::run(basis, &whole, &own, others_w.iter().sum()).expect("they lift");
        let (own_pumps, others): (Vec<Lifted>, Vec<Lifted>) = lifted
            .into_iter()
            .partition(|one| ["condensate", "cooling-water"].contains(&one.name));
        assert_eq!(own_pumps.len(), 2);
        let heats_w = cooling::heats_w(others_w, pumps::in_the_tower_w(&others));
        let pumps_w: f64 = others.iter().map(Lifted::wire_w).sum();
        let machines_w: f64 = own.pushed.iter().map(gas_machines::Pushed::watt).sum();
        let [first, second, _] = &own.steam.mains.parts;
        Self {
            water: own.steam.deaerated.water,
            heats_w,
            others_w: first.watt + second.watt - machines_w - pumps_w,
            head: own.steam.cold.head.clone(),
            drum: [own.steam.cold.drum_w, reformer_drums()[2].kelvin],
        }
    }

    /// What everybody gives to the water in any weather but the pump that lifts it, W.
    pub fn others_heat_w(&self) -> f64 {
        let each = TAKEN.iter().zip(self.heats_w);
        each.filter(|(name, _)| !["TURBINE", "STABILIZER", "COLD"].contains(name))
            .map(|(_, heat_w)| heat_w)
            .sum()
    }

    /// The loop of propane with water that comes at `cold_k`.
    pub fn cold(&self, cold_k: f64) -> Result<Cold, GasError> {
        let warmer_k = (cold_k - tower_k()[0]).max(0.0);
        let cold = cold::run(self.head.clone(), self.drum, warmer_k);
        cold.map_err(|error| match error {
            ColumnError::Gas(error) => error,
            other => GasError::Refused(format!("{other:?}")),
        })
    }

    /// The deaerator and the condenser with water that comes at `cold_k`, the loop of propane, the pump of the cooling water, and all heat that the tower
    /// gets then, W.
    pub fn behind(&self, cold_k: f64) -> Result<Behind, GasError> {
        let (deaerated, shell) = self.water.run(cold_k)?;
        let cold = self.cold(cold_k)?;
        let others_w =
            self.others_heat_w() + condensed_w(&shell.fall)? + cold.head_w[0] + cold.given_w();
        let pump = pumps::cooling_water(others_w, cold_k)?;
        Ok(Behind {
            deaerated,
            shell,
            cold,
            heat_w: others_w + pumps::shaft_w(&pump)?,
            pump: pump.1,
        })
    }

    /// The turbine's heat hangs on the water and the water on the heat, so both are found in turns.
    pub fn at_full_speed(&self, weather: Weather, cells: f64) -> Result<Fast, Uncooled> {
        let mut cold_k = tower_k()[0];
        for _ in 0..TURNS {
            let Behind { shell, heat_w, .. } = self.behind(cold_k)?;
            let (warm_k, leaves) = cooling::at_full_speed(heat_w, weather, cells)?;
            if (leaves.cold_k - cold_k).abs() < SAME_K {
                let water_kg_s = water_kg_s(heat_w)?;
                let gap = cooling::gap(weather, water_kg_s / cells, warm_k, &leaves)?;
                let wet_bulb_k = leaves.wet_bulb_k;
                let air = Air { wet_bulb_k, gap };
                return Ok(Fast { shell, air });
            }
            cold_k = leaves.cold_k;
        }
        Err(GasError::NoConvergence { iterations: TURNS }.into())
    }

    /// The condenser's two pumps, and all of it as one answer.
    pub fn told(
        &self,
        shell: Condensed,
        fans_w: Option<f64>,
        tower: Option<Air>,
    ) -> Result<Answer, Uncooled> {
        let behind = self.behind(shell.cold_k)?;
        let condensate = pumps::condensate(&shell.fall, behind.deaerated.kelvin)?;
        let wire = |lift: Lift| {
            let driven = lift.lifted(pumps::INDEX_40).expect("a pump lifts it");
            driven.map_or(0.0, |driven| driven.wire_w)
        };
        Ok(Answer {
            shell,
            water_kg_s: water_kg_s(behind.heat_w)?,
            pumps_w: wire(condensate.1) + wire(behind.pump),
            cold_w: behind.cold.watt,
            fans_w,
            tower,
        })
    }

    /// How far the books of the last part and its condenser are open, as a share: what the steam brings goes to the shaft, to the water, and stays in the
    /// condensate.
    pub fn gap(&self, shell: &Condensed) -> Result<f64, GasError> {
        let j_kg = |kelvin| LiquidWater::at(kelvin, condensing::water_pa()).map(|at| at.j_kg);
        let water_w = shell.water_kg_s * (j_kg(shell.leaves.warm_k)? - j_kg(shell.cold_k)?);
        let kg_s = shell.fall.through_kg_s + shell.fall.around_kg_s;
        let keeps_w = kg_s * condensate_j_kg(shell.fall.behind.pascal)?;
        Ok((shell.fall.watt + water_w + keeps_w) / (kg_s * self.water.low.j_kg) - 1.0)
    }

    /// What is left of the turbine's work after machines, pumps and fans, W.
    pub fn left_w(&self, answer: &Answer) -> Option<f64> {
        let before_fans = self.others_w + answer.shell.fall.watt - answer.pumps_w - answer.cold_w;
        answer.fans_w.map(|fans_w| before_fans - fans_w)
    }

    /// One hour of any weather.
    pub fn hour(&self, weather: Weather, cells: f64) -> Result<Told, Uncooled> {
        let [wanted_k, warm_k] = tower_k();
        let frost = weather.kelvin < FROST_K || weather.dew_k < FROST_K;
        let air = Weather {
            kelvin: weather.kelvin.max(FROST_K),
            dew_k: weather.dew_k.max(FROST_K),
            pascal: weather.pascal,
        };
        let Behind { shell, heat_w, .. } = self.behind(wanted_k)?;
        let water = water_kg_s(heat_w)? / cells;
        let fast = match cooling::at_full_speed(heat_w, air, cells) {
            Ok(fast) => Some(fast),
            // Colder than the coldest water that it looks for.
            Err(Uncooled::Tower(TowerError::NoSuchWater { cold_k })) if cold_k <= wanted_k => None,
            Err(error) => return Err(error),
        };
        if fast.is_some_and(|(_, leaves)| leaves.cold_k > wanted_k) {
            if frost {
                let why = "frost, and the tower does not hold 16 °C in air of 0.01 °C";
                return Ok(Told::Refused(why.into()));
            }
            let fast = self.at_full_speed(air, cells)?;
            let full_w = fans().power_w(1.0)?;
            let answer = self.told(fast.shell, Some(full_w), Some(fast.air))?;
            return Ok(Told::Answered(answer));
        }
        let state = |(warm_k, leaves): (f64, TowerOutlet)| {
            let gap = cooling::gap(air, water, warm_k, &leaves)?;
            let wet_bulb_k = leaves.wet_bulb_k;
            Ok::<_, GasError>(Air { wet_bulb_k, gap })
        };
        if !frost {
            let mut heats_w = [0.0; 19];
            heats_w[0] = heat_w;
            match cooling::in_air(heats_w, air, cells) {
                Ok(cooled) => {
                    let state = state((warm_k, cooled.cell))?;
                    let answer = self.told(shell, Some(cooled.fans_w), Some(state))?;
                    return Ok(Told::Answered(answer));
                }
                // Full speed is more than enough, so this is the other end: even the least air cools too much.
                Err(Uncooled::Tower(TowerError::NoSuchAir { .. })) => {}
                Err(error) => return Err(error),
            }
        }
        let state = fast.map(state).transpose()?;
        Ok(Told::Answered(self.told(shell, None, state)?))
    }

    /// The same hour with all fans at full speed, though the water gets colder than 16 °C. None in frost, and where the water gets so cold that the tower's
    /// search does not reach it.
    pub fn never_slower(&self, weather: Weather, cells: f64) -> Result<Option<Answer>, Uncooled> {
        if weather.kelvin < FROST_K || weather.dew_k < FROST_K {
            return Ok(None);
        }
        match self.at_full_speed(weather, cells) {
            Ok(fast) => {
                let full_w = fans().power_w(1.0)?;
                self.told(fast.shell, Some(full_w), Some(fast.air))
                    .map(Some)
            }
            Err(Uncooled::Tower(TowerError::NoSuchWater { .. })) => Ok(None),
            Err(error) => Err(error),
        }
    }
}

/// An hour as the table names it, with the air of its first complete report.
pub type Hour = (&'static str, Result<Weather, Told>);

pub fn year() -> Vec<Hour> {
    let hours = YEAR.lines().skip(1).map(|row| {
        let cells: Vec<_> = row.split('\t').collect();
        // Tenths of a degree and of a hectopascal.
        let [air, dew, pressure] = [2, 3, 4].map(|i| match cells[i] {
            "" | "9999" | "99999" => None,
            text => Some(text.parse::<f64>().unwrap() / 10.0),
        });
        let weather = match (air, dew, pressure) {
            (Some(air), Some(dew), Some(pressure)) => Ok(Weather {
                kelvin: air + ZERO_K,
                dew_k: dew + ZERO_K,
                pascal: 100.0 * pressure,
            }),
            _ if cells[1].is_empty() => Err(Told::NoReport),
            _ => Err(Told::Incomplete),
        };
        (cells[0], weather)
    });
    hours.collect()
}

/// `of` for every one, in their order, on eight threads.
pub fn each<S: Sync, T: Send>(all: &[S], of: impl Fn(&S) -> T + Sync) -> Vec<T> {
    let of = &of;
    std::thread::scope(|scope| {
        let parts = all.chunks(all.len().div_ceil(8).max(1));
        let parts: Vec<_> = parts
            .map(|part| scope.spawn(move || part.iter().map(of).collect::<Vec<_>>()))
            .collect();
        let parts = parts.into_iter().flat_map(|part| part.join().unwrap());
        parts.collect()
    })
}

fn main() {
    let cells = std::env::args().nth(1);
    let cells = cells.map_or(CELLS, |cells| cells.parse().expect("a number of cells"));
    let usual = Usual::new(&site::basis());
    let hours = year();
    for (name, value) in [
        ("steam_pressure", usual.water.low.pascal),
        ("steam_enthalpy", usual.water.low.j_kg),
        ("steam_made", usual.water.made_kg_s),
        ("steam_used", usual.water.used_kg_s),
        ("water_let_out", usual.water.let_out_kg_s),
        ("reboilers_condensate", usual.water.back_kg_s),
        ("reboilers_condensate_heat", usual.water.back_w),
        ("other_heats", usual.others_heat_w()),
        ("other_power", usual.others_w),
        ("cells", cells),
        ("hardest_heat", HARDEST_W),
        ("drum_heat", usual.drum[0]),
        ("drum_temperature", usual.drum[1]),
        ("head_heat", usual.head.heat_w),
        ("head_pressure", usual.head.pascal),
        ("head_behind", usual.head.behind.kelvin),
    ] {
        println!("# {name}\t{value:?}");
    }
    // The vapor at the stabilizer's head, mol/s.
    for (name, share) in usual.head.names.iter().zip(&usual.head.shares) {
        println!("# head {name}\t{:?}", share * usual.head.mol_s);
    }
    println!(
        "hour\tkind\tcold_water\tsteam_temperature\tsteam_pressure\tlast_part\tinto_water\tcooling_water\ttwo_pumps\tfans\tleft\twet_bulb\tcondenser_gap\ttower_gap\tlast_part_at_wet_bulb\tcold_water_at_full_speed\tleft_at_full_speed\tpropane_condenses\thead_into_water\tpropane_into_water\tpropane_machine\tpropane_gap\tlast_part_steam"
    );
    let rows = each(&hours, |(hour, weather)| {
        let told = match weather {
            Err(told) => told.clone(),
            Ok(weather) => usual
                .hour(*weather, cells)
                .unwrap_or_else(|error| Told::Refused(format!("{error:?}"))),
        };
        let kind = match &told {
            Told::Answered(answer) if answer.fans_w.is_some() => "answered",
            Told::Answered(_) => "fans unsaid",
            Told::Refused(reason) => reason,
            Told::Incomplete => "incomplete report",
            Told::NoReport => "no report",
        };
        let (Some(answer), Ok(weather)) = (told.answer(), weather) else {
            return format!("{hour}\t{kind}{}", "\t".repeat(21));
        };
        let shell = &answer.shell;
        let cold = usual.cold(shell.cold_k).expect("a loop of propane");
        let bulb_k = answer.tower.map(|air| air.wet_bulb_k);
        let allowed_k = bulb_k.map_or(tower_k()[0], |kelvin| kelvin.max(tower_k()[0]));
        let allowed = usual.behind(allowed_k).expect("a condenser").shell;
        // With warm water the fans run at full speed anyway.
        let fast = if shell.cold_k > tower_k()[0] {
            Some(*answer)
        } else {
            usual.never_slower(*weather, cells).expect("full speed")
        };
        let numbers = [
            Some(shell.cold_k),
            Some(shell.leaves.steam_k),
            Some(shell.fall.behind.pascal),
            Some(shell.fall.watt),
            Some(shell.leaves.heat_w),
            Some(answer.water_kg_s),
            Some(answer.pumps_w),
            answer.fans_w,
            usual.left_w(answer),
            bulb_k,
            Some(usual.gap(shell).expect("the books")),
            answer.tower.map(|air| air.gap),
            Some(allowed.fall.watt),
            fast.map(|fast| fast.shell.cold_k),
            fast.and_then(|fast| usual.left_w(&fast)),
            Some(cold.water_k),
            Some(cold.head_w[0]),
            Some(cold.given_w()),
            Some(cold.watt),
            Some(cold.gap()),
            Some(shell.fall.through_kg_s + shell.fall.around_kg_s),
        ];
        let numbers =
            numbers.map(|value| value.map_or(String::new(), |value| format!("{value:?}")));
        format!("{hour}\t{kind}\t{}", numbers.join("\t"))
    });
    for row in rows {
        println!("{row}");
    }
}
