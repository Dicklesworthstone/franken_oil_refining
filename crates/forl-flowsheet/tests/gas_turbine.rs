//! A gas turbine with two fitted numbers, held against two later years that were foretold before they were read. The forecast fails (RC-33.39).
//!
//! The hours come from a machine in the north-west of Turkey (UCI dataset 551, Kaya, Tüfekci and Uzun, 2019). Every tenth hour counts. The two numbers
//! were fitted to 2011, 2012 and 2013. The forecast for 2014 and 2015 stood on the bead at 21:32:04 UTC on
//! 2026-12-23, and the answers were read at 21:33:16.
//!
//! The yield is missed by 1.4 and 1.9%, where 3% were allowed. The exhaust is missed by 5.001 K in 2014, where 5 K were allowed, and by 4.66 K in 2015.
//! A copy of the most alike hour comes nearer there. From the first hours of 2014 on the plant's exhaust is some 4.5 K hotter than before at the same
//! settings, and nobody who had only seen the years before foretold it.
//!
//! The posted forecast was calculated by `scripts/plant/gas_turbine_reference.py` with NASA's gas records. FORL has FrankenSim's, which are older. With
//! the same two numbers it says up to 0.13 K and 0.07 MWh more, so that its own miss for 2014 is 4.905 K. The posted forecast is the one that is judged.
//! With FrankenSim's records the script gives FORL's numbers within 0.001, which `scripts/e2e/rc_33_gas_turbine.sh` checks. Lines that begin with `number` or `verdict` go into the log of
//! `scripts/e2e/rc_33_gas_turbine.sh`.

#[path = "../../forl-unitops/tests/plant/mod.rs"]
mod plant;

use forl_flowsheet::gas_turbine::{
    GasTurbine, Machine, TURKEY, TurbineError, TurbineInlet, TurbineOutlet,
};
use forl_flowsheet::network::expansion::HotGas;
use forl_flowsheet::network::gas::{GasData, GasError};
use forl_flowsheet::network::moist_air::MoistAir;
use plant::plant;
use std::collections::BTreeMap;
use std::sync::LazyLock;

const ZERO_C: f64 = 273.15;
/// The largest root mean square misses for levels 2 and 3, in each year by itself: a share of the year's mean yield, and K.
const ALLOWED: [f64; 2] = [0.03, 5.0];
/// The posted forecast has two columns for each of these.
const RIVALS: [&str; 4] = ["mean", "line", "copy", "plane"];
const VARIANTS: [&str; 3] = ["three_numbers", "other_reading", "polytropic"];

struct Hour {
    year: u32,
    row: &'static str,
    inlet: TurbineInlet,
    /// °C behind the turbine and megawatt hours.
    measured: [f64; 2],
}

/// Water vapour at this weather. Below its freezing point the air counts as dry, and hours with up to 100.2%
/// humidity count as saturated.
fn water(gas: &GasData, air_k: f64, weather_pa: f64, relative: f64) -> f64 {
    if air_k < 273.16 {
        return 0.0;
    }
    let air = MoistAir::new(gas, weather_pa).unwrap();
    air.humidity(air_k, relative.min(1.0)).unwrap()
}

static HOURS: LazyLock<Vec<Hour>> = LazyLock::new(|| {
    let gas = GasData::gri30().unwrap();
    let text = include_str!("../../../tests/fixtures/plant/gas_turbine_hours.tsv");
    let hour = |line: &'static str| {
        let mut cells = line.split('\t');
        let (year, row) = (cells.next().unwrap(), cells.next().unwrap());
        let numbers: Vec<f64> = cells.map(|cell| cell.parse().unwrap()).collect();
        let [
            air_c,
            weather,
            humid,
            filter,
            behind,
            fired_c,
            discharge,
            exhaust_c,
            yielded,
        ] = numbers[..].try_into().unwrap();
        let air_k = air_c + ZERO_C;
        Hour {
            year: year.parse().unwrap(),
            row,
            // Millibar, and bar for the discharge.
            inlet: TurbineInlet {
                air_k,
                water: water(&gas, air_k, weather * 100.0, humid / 100.0),
                air_pa: (weather - filter) * 100.0,
                discharge_pa: discharge * 1e5,
                fired_k: fired_c + ZERO_C,
                exhaust_pa: (weather + behind) * 100.0,
            },
            measured: [exhaust_c, yielded],
        }
    };
    text.lines().skip(1).map(hour).collect()
});

/// The hours of 2014 and 2015.
fn later() -> &'static [Hour] {
    let first = HOURS.iter().position(|hour| hour.year > 2013).unwrap();
    &HOURS[first..]
}

type Said = BTreeMap<&'static str, [Option<f64>; 2]>;

/// The posted forecast in the order of the later hours: exhaust and yield of the law, its rivals and variants. The harder question is left open at 5 °C or
/// more.
static POSTED: LazyLock<Vec<Said>> = LazyLock::new(|| {
    let text = include_str!("../../../tests/fixtures/plant/gas_turbine_forecast.tsv");
    let mut lines = text
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>());
    let head = lines.next().unwrap();
    let whose = |pair: &[&'static str]| pair[0].strip_suffix("_exhaust_c").unwrap();
    let names: Vec<_> = head[2..].chunks(2).map(whose).collect();
    let rows: Vec<Said> = lines
        .zip(later())
        .map(|(cells, hour)| {
            assert_eq!((cells[0], cells[1]), (&*hour.year.to_string(), hour.row));
            let numbers = cells[2..]
                .chunks(2)
                .map(|pair| [0, 1].map(|i| pair[i].parse().ok()));
            names.iter().copied().zip(numbers).collect()
        })
        .collect();
    assert_eq!(rows.len(), later().len());
    rows
});

fn turbine(machine: Machine) -> GasTurbine {
    let gas = HotGas::new(&GasData::gri30().unwrap()).unwrap();
    GasTurbine { gas, machine }
}

/// Exhaust in °C and the yield of an hour in megawatt hours.
fn told(outlet: &TurbineOutlet) -> [f64; 2] {
    [outlet.exhaust_k - ZERO_C, outlet.power_w / 1e6]
}

static LAW: LazyLock<Vec<TurbineOutlet>> = LazyLock::new(|| {
    let machine = turbine(TURKEY);
    let run = |hour: &Hour| machine.run(&hour.inlet).unwrap();
    HOURS.iter().map(run).collect()
});

fn rms(misses: impl Iterator<Item = f64>) -> f64 {
    let (sum, count) = misses.fold((0.0, 0.0), |(sum, n), miss| (sum + miss * miss, n + 1.0));
    (sum / count).sqrt()
}

fn near(found: f64, wanted: f64, share: f64) -> bool {
    (found - wanted).abs() <= share * wanted.abs()
}

#[test]
fn forl_gives_the_posted_forecast() {
    let first = HOURS.len() - later().len();
    let counts = [2011, 2012, 2013, 2014, 2015]
        .map(|year| HOURS.iter().filter(|hour| hour.year == year).count());
    assert_eq!(counts, [742, 763, 716, 716, 739]);
    let mut apart = [0.0_f64; 2];
    for (n, (hour, posted)) in later().iter().zip(&*POSTED).enumerate() {
        let (law, second) = (told(&LAW[first + n]), posted["law"].map(Option::unwrap));
        for i in [0, 1] {
            apart[i] = apart[i].max((law[i] - second[i]).abs());
        }
        // The log takes every 25th of these hours.
        if n % 25 == 0 {
            for (i, quantity) in ["exhaust_c", "yield_mwh"].iter().enumerate() {
                println!(
                    "number {}:{} {quantity} {} {:.4} {}",
                    hour.year, hour.row, hour.measured[i], law[i], second[i]
                );
            }
        }
    }
    println!("verdict apart {:.4} {:.4}", apart[0], apart[1]);
    // This is what other gas records do to the answer, and nothing else.
    for (apart, stated) in apart.iter().zip([0.127_4, 0.068_4]) {
        assert!((apart - stated).abs() < 0.000_6, "{apart} {stated}");
    }
}

/// Root mean square misses of exhaust (K) and yield (MWh) in one year.
fn score(year: u32, said: impl Fn(usize) -> [f64; 2]) -> [f64; 2] {
    [0, 1].map(|i| {
        let own = later()
            .iter()
            .enumerate()
            .filter(|(_, hour)| hour.year == year);
        rms(own.map(|(n, hour)| said(n)[i] - hour.measured[i]))
    })
}

#[test]
fn the_verdict_is_what_the_documents_say() {
    let first = HOURS.len() - later().len();
    let mean = [2014, 2015].map(|year| {
        let own = later().iter().filter(|hour| hour.year == year);
        let yields: Vec<f64> = own.map(|hour| hour.measured[1]).collect();
        yields.iter().sum::<f64>() / yields.len() as f64
    });
    println!("verdict mean_yield {:.3} {:.3}", mean[0], mean[1]);
    let both = |name: &str| {
        [2014, 2015].map(|year| match name {
            "forl" => score(year, |n| told(&LAW[first + n])),
            _ => score(year, |n| POSTED[n][name].map(Option::unwrap)),
        })
    };
    // Exhaust and yield of 2014, then of 2015. The posted numbers are judged. FORL's own come from other gas records.
    let stated = [
        ("law", [5.001, 1.891, 4.661, 2.480]),
        (RIVALS[0], [5.096, 13.536, 5.617, 16.095]),
        (RIVALS[1], [4.679, 2.408, 5.651, 2.060]),
        (RIVALS[2], [3.864, 2.606, 4.184, 3.598]),
        (RIVALS[3], [5.386, 1.152, 6.180, 2.049]),
        (VARIANTS[0], [5.005, 1.515, 4.666, 1.793]),
        (VARIANTS[1], [5.449, 2.699, 5.364, 3.493]),
        (VARIANTS[2], [4.924, 1.839, 4.563, 2.415]),
        ("forl", [4.905, 1.869, 4.565, 2.458]),
    ];
    for (name, stated) in stated {
        let [[exhaust, yielded], [exhaust_2, yielded_2]] = both(name);
        let found = [exhaust, yielded, exhaust_2, yielded_2];
        println!(
            "verdict {name} {:.3} {:.3} {:.3} {:.3}",
            found[0], found[1], found[2], found[3]
        );
        for (found, stated) in found.iter().zip(stated) {
            assert!((found - stated).abs() < 0.000_6, "{name}: {found} {stated}");
        }
    }

    // The rule of the bead, in each of the two years.
    let judged = |name: &str| {
        let law = both(name);
        let met = law.iter().zip(mean).all(|([exhaust, yielded], mean)| {
            *yielded <= ALLOWED[0] * mean && *exhaust <= ALLOWED[1]
        });
        let beaten = |rival: &&str| {
            let ahead =
                |(law, rival): (&[f64; 2], &[f64; 2])| law[0] < rival[0] && law[1] < rival[1];
            law.iter().zip(&both(rival)).all(ahead)
        };
        let nearer: Vec<_> = RIVALS.into_iter().filter(|rival| !beaten(rival)).collect();
        println!("verdict {name}_met {}", u8::from(met));
        println!("verdict {name}_not_beaten {}", nearer.len());
        (met, nearer)
    };
    // Level 1: the exhaust of 2014 is a thousandth of a kelvin beyond what was allowed.
    let nearer = vec!["line", "copy", "plane"];
    assert_eq!(judged("law"), (false, nearer.clone()));
    // FORL's own numbers would have met the two limits, but level 2 allowed only the plane to come nearer.
    assert_eq!(judged("forl"), (true, nearer));
    // What went wrong is one-sided: the plant runs hotter than the law says.
    for (year, stated) in [(2014, -4.579), (2015, -4.268)] {
        let pairs = later().iter().zip(&*POSTED);
        let off: Vec<f64> = pairs
            .filter(|(hour, _)| hour.year == year)
            .map(|(hour, said)| said["law"][0].unwrap() - hour.measured[0])
            .collect();
        let mean = off.iter().sum::<f64>() / off.len() as f64;
        println!("verdict exhaust_off_{year} {mean:.3}");
        assert!((mean - stated).abs() < 0.000_6, "{mean}");
    }
}

/// The harder question: what do law and rivals say of frost and near it, when they have only seen hours of 15 °C or more?
#[test]
fn what_the_cold_shows() {
    let cold: Vec<usize> = (0..later().len())
        .filter(|n| later()[*n].inlet.air_k < 5.0 + ZERO_C)
        .collect();
    assert_eq!(cold.len(), 70);
    // The posted columns are open everywhere else.
    let filled = |n: &usize| POSTED[*n]["cold_law"][1].is_some();
    assert!((0..later().len()).filter(filled).eq(cold.iter().copied()));
    let stated = [
        ("cold_law", [4.250, 3.500]),
        ("cold_mean", [11.482, 24.139]),
        ("cold_line", [7.658, 3.844]),
        ("cold_copy", [3.938, 6.921]),
        ("cold_plane", [5.340, 1.713]),
    ];
    for (name, stated) in stated {
        let miss = |i: usize| {
            let off = |n: &usize| POSTED[*n][name][i].unwrap() - later()[*n].measured[i];
            rms(cold.iter().map(off))
        };
        let found = [miss(0), miss(1)];
        println!("verdict {name} {:.3} {:.3}", found[0], found[1]);
        for (found, stated) in found.iter().zip(stated) {
            assert!((found - stated).abs() < 0.000_6, "{name}: {found} {stated}");
        }
    }
}

#[test]
fn the_two_numbers_are_those_of_the_fit() {
    let years = &HOURS[..HOURS.len() - later().len()];
    // Every seventh hour of the fit is enough to see on which side a wrong number lies.
    let some: Vec<&Hour> = years.iter().step_by(7).collect();
    let missed = |machine: Machine, i: usize, hours: &[&Hour]| {
        let machine = turbine(machine);
        let off = |hour: &&Hour| told(&machine.run(&hour.inlet).unwrap())[i] - hour.measured[i];
        rms(hours.iter().map(off))
    };
    let fit = [0, 1].map(|i| {
        rms(years
            .iter()
            .zip(&*LAW)
            .map(|(hour, law)| told(law)[i] - hour.measured[i]))
    });
    println!("verdict fit {:.3} {:.3}", fit[0], fit[1]);
    // 1.921 and 1.718 with NASA's records, with which the two numbers were fitted.
    assert!((fit[0] - 1.917).abs() < 0.000_6 && (fit[1] - 1.713).abs() < 0.000_6);
    let here = [0, 1].map(|i| missed(TURKEY, i, &some));
    for change in [-0.01, 0.01] {
        let blades = Machine {
            turbine: TURKEY.turbine + change,
            ..TURKEY
        };
        assert!(missed(blades, 0, &some) > here[0]);
        let nozzle = Machine {
            nozzle: TURKEY.nozzle * (1.0 + 2.0 * change),
            ..TURKEY
        };
        assert!(missed(nozzle, 1, &some) > here[1]);
    }
    let published = plant("gas_turbine/kotowicz", "compressor_adiabatic_efficiency");
    assert_eq!(TURKEY.compressor, published);
    // A compressor without losses would fit better still, which no machine has. That is why its number is a published one.
    let free = Machine {
        compressor: 1.0,
        turbine: 0.892_63,
        nozzle: 1.120_453e-2,
        ..TURKEY
    };
    assert!(missed(free, 1, &some) < here[1]);
}

#[test]
fn nothing_is_lost_or_made() {
    let machine = turbine(TURKEY);
    for (hour, law) in HOURS.iter().zip(&*LAW).step_by(5) {
        let inlet = &hour.inlet;
        let dry_kg_s = law.air_kg_s / (1.0 + inlet.water);
        assert!(near(
            law.air_kg_s + law.methane_kg_s,
            law.exhaust_kg_s,
            1e-12
        ));
        // Joules a second, heats of formation included, methane at 25 °C.
        let air = HotGas::air(inlet.water).map(|mol| mol * dry_kg_s);
        let methane = law.methane_kg_s / 0.016_042_46;
        let heat = |mol, kelvin| machine.gas.enthalpy(mol, kelvin).unwrap();
        let came = heat(&air, inlet.air_k) - 74_600.0 * methane;
        let left = heat(&law.exhaust, law.exhaust_k) + law.power_w;
        assert!((came - left).abs() < 1e-3 * law.power_w, "{came} {left}");
        // Carbon, hydrogen, oxygen; nitrogen and argon pass through.
        let [nitrogen, oxygen, argon, carbon, steam] =
            std::array::from_fn(|i| law.exhaust[i] - air[i]);
        assert!(near(carbon, methane, 1e-9) && near(steam, 2.0 * methane, 1e-9));
        assert!(near(-oxygen, 2.0 * methane, 1e-9));
        assert!(nitrogen.abs() < 1e-9 && argon.abs() < 1e-9);
        // The second law: no machine between these two temperatures gives more than Carnot's.
        let fuel = methane * 802_300.0;
        let efficiency = law.power_w / fuel;
        assert!(efficiency > 0.25 && efficiency < 1.0 - inlet.air_k / inlet.fired_k);
        assert!(law.compressed_k > inlet.air_k && law.compressed_k < inlet.fired_k);
        assert!(law.exhaust_k > law.compressed_k * 0.9 && law.exhaust_k < inlet.fired_k);
        assert!(law.exhaust[1] > 0.0);
    }
    let middle = |of: &dyn Fn(&TurbineOutlet) -> f64| {
        let mut all: Vec<f64> = LAW.iter().map(of).collect();
        all.sort_by(f64::total_cmp);
        all[all.len() / 2]
    };
    let efficiency = middle(&|law| law.power_w / (law.methane_kg_s / 0.016_042_46 * 802_300.0));
    println!(
        "verdict middle {:.1} {:.2} {:.4}",
        middle(&|law| law.exhaust_kg_s),
        middle(&|law| law.methane_kg_s),
        efficiency
    );
}

#[test]
fn a_turbine_answers_as_physics_asks() {
    let base = HOURS[1000].inlet;
    let here = turbine(TURKEY).run(&base).unwrap();
    let with = |change: &dyn Fn(&mut Machine, &mut TurbineInlet)| {
        let (mut machine, mut inlet) = (TURKEY, base);
        (machine.ratio, machine.fired_k) = ([1.01, 40.0], [1_000.0, 1_900.0]);
        change(&mut machine, &mut inlet);
        turbine(machine).run(&inlet).unwrap()
    };
    let hotter = with(&|_, inlet| inlet.fired_k += 5.0);
    assert!(hotter.power_w > here.power_w && hotter.exhaust_k > here.exhaust_k);
    assert!(hotter.exhaust_kg_s < here.exhaust_kg_s);
    // Warm air takes more work to compress.
    let summer = with(&|_, inlet| inlet.air_k += 10.0);
    assert!(summer.power_w < here.power_w && summer.compressed_k > here.compressed_k);
    let clogged = with(&|_, inlet| inlet.exhaust_pa += 2_000.0);
    assert!(clogged.power_w < here.power_w && clogged.exhaust_k > here.exhaust_k);
    let worn = with(&|machine, _| machine.compressor -= 0.03);
    assert!(worn.power_w < here.power_w && worn.compressed_k > here.compressed_k);
    let blunt = with(&|machine, _| machine.turbine -= 0.03);
    assert!(blunt.power_w < here.power_w && blunt.exhaust_k > here.exhaust_k);
    // Twice the machine at the same temperatures and pressures gives twice of everything.
    let twice = with(&|machine, _| machine.nozzle *= 2.0);
    assert!(near(twice.power_w, 2.0 * here.power_w, 1e-12));
    assert!(near(twice.methane_kg_s, 2.0 * here.methane_kg_s, 1e-12));
    // Without losses the gas keeps its entropy.
    let gas = turbine(TURKEY).gas;
    let ideal = with(&|machine, _| (machine.compressor, machine.turbine) = (1.0, 1.0));
    let air = HotGas::air(base.water);
    let gained =
        gas.entropy(&air, ideal.compressed_k).unwrap() - gas.entropy(&air, base.air_k).unwrap();
    let ratio = base.discharge_pa / base.air_pa;
    let squeezed = 8.314_462_618 * air.iter().sum::<f64>() * ratio.ln();
    assert!(near(gained, squeezed, 1e-9), "{gained} {squeezed}");
}

#[test]
fn what_the_machine_cannot_do_is_refused() {
    let base = HOURS[1000].inlet;
    let with = |change: &dyn Fn(&mut Machine, &mut TurbineInlet)| {
        let (mut machine, mut inlet) = (TURKEY, base);
        change(&mut machine, &mut inlet);
        turbine(machine).run(&inlet).unwrap_err()
    };
    for impossible in [
        with(&|machine, _| machine.compressor = 0.0),
        with(&|machine, _| machine.compressor = 1.01),
        with(&|machine, _| machine.turbine = 1.01),
        with(&|machine, _| machine.nozzle = f64::NAN),
        with(&|_, inlet| inlet.water = -0.001),
        with(&|_, inlet| inlet.air_pa = 0.0),
        with(&|_, inlet| inlet.air_k = f64::INFINITY),
        with(&|_, inlet| inlet.discharge_pa = inlet.air_pa),
        with(&|_, inlet| inlet.exhaust_pa = inlet.discharge_pa),
    ] {
        assert_eq!(impossible, TurbineError::InvalidOperation);
        assert_eq!(impossible.refusal_code(), Some(110));
    }
    let outside = |error: TurbineError| {
        assert_eq!(error.refusal_code(), Some(106));
        match error {
            TurbineError::Gas(GasError::OutsideDomain { variable, .. }) => variable,
            other => panic!("{other:?}"),
        }
    };
    // Settings for which the two numbers were never held against a measurement.
    let [cool, hot] = TURKEY.fired_k;
    for fired_k in [cool - 0.1, hot + 0.1] {
        assert_eq!(
            outside(with(&|_, inlet| inlet.fired_k = fired_k)),
            "fired_k"
        );
    }
    let [low, high] = TURKEY.ratio;
    for ratio in [low * 0.99, high * 1.01] {
        let set = |_: &mut Machine, inlet: &mut TurbineInlet| {
            inlet.discharge_pa = ratio * inlet.air_pa;
        };
        assert_eq!(outside(with(&set)), "pressure_ratio");
    }
    // A compressor so bad that its air is hotter than the gas before the turbine should be, and one that takes all the turbine gives.
    assert_eq!(
        outside(with(&|machine, _| machine.compressor = 0.2)),
        "methane_mol"
    );
    let weak = with(&|machine, _| (machine.compressor, machine.turbine) = (0.5, 0.5));
    assert_eq!(weak, TurbineError::NoPower);
    assert_eq!(weak.refusal_code(), Some(106));
}
