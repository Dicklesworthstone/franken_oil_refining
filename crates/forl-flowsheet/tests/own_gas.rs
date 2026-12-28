//! FORL's refinery from crude washes its own gas, burns it in eleven heaters and raises steam with the rest (`crates/forl-archetype/src/site/own_gas.rs`, RC-33.70).
//!
//! The rule was stamped by two outside authorities at 08:20:53 UTC on 2026-12-25, before the unit was built. No plant that prints its whole gas balance
//! judges it. What is judged is that the books close, that a second calculation finds the same, that the washed gas keeps the law for refineries, and that
//! the refinery has enough gas for its heaters. `scripts/plant/own_gas_reference.py` is the second calculation, and it reads all hours of a day.
//! `scripts/plant/check_state.py` closes the books of every hour. Here the usual hour and the day's first one are looked at.
//!
//! Lines that begin with `number` (place, name, unit, FORL, second calculation, allowed difference), `verdict` or `told` go into the log of
//! `scripts/e2e/rc_33_own_gas.sh`.

#[allow(dead_code)]
#[path = "../examples/crude_state.rs"]
mod crude_state;

use crude_state::site::own_gas::{
    self, BOILERS, Choices, FIRES, GASES, OwnGas, SULFUR, circuit, run_with, sulfide_ppm,
};
use crude_state::site::refinery::{Basis, CO2, ExampleError, H2S, SO2, kmol, plant::plant};
use crude_state::site::{self, Whole, gravity, tonnes};
use crude_state::{COLUMNS, state};
use forl_flowsheet::heaters::{AIR_K, FUEL, Fired, HeaterError, Stack, WALLS, fire};
use forl_flowsheet::network::gas::GasData;
use forl_flowsheet::network::published::ModelError;
use forl_flowsheet::network::water::{Saturation, Steam, steam_j_kg};
use forl_flowsheet::network::{
    FlowEnthalpyPort, MaterialAmount, NetworkKernelError, ProcessStream, StreamInventory,
    UnitKernel,
};
use forl_flowsheet::own_gas::{
    BOILER_STACK, COKER_STACK, COOLED_FLUE_K, CRACKER_STACK, FEED_WATER_K, HYDROTREATER_STACK,
    LET_OUT, STEAM_K, STEAM_PA, WARMER_K, portions, steam_gives, steam_takes,
};
use std::collections::BTreeMap;
use std::sync::{LazyLock, OnceLock};

const SECOND: &str = include_str!("../../../tests/fixtures/plant/own_gas_reference.tsv");
/// As the rule has it: of a number, and K.
const CLOSE: f64 = 1e-4;
const CLOSE_K: f64 = 0.01;
/// Hydrogen sulfide that 40 CFR 60.102a lets a refinery's fuel gas have, millionths: as a mean of three hours, and of a year.
const LAW: [f64; 2] = [162.0, 60.0];
const BTU: f64 = 1_055.055_852_62;
const BARREL_M3: f64 = 0.158_987_294_928;
const POUND: f64 = 0.453_592_37;
/// Water at 60 °F, kg/m³.
const WATER: f64 = 999.016;

static GAS: LazyLock<GasData> = LazyLock::new(|| GasData::gri30().unwrap());

/// All tests look at one run of the usual hour.
fn settled() -> (&'static Basis, &'static Whole<'static>, &'static OwnGas) {
    static BASIS: OnceLock<Basis> = OnceLock::new();
    static WHOLE: OnceLock<Whole<'static>> = OnceLock::new();
    static OWN: OnceLock<OwnGas> = OnceLock::new();
    let basis = BASIS.get_or_init(site::basis);
    let whole = WHOLE.get_or_init(|| site::run(basis).expect("the refinery settles"));
    let own = OWN.get_or_init(|| with(basis, whole, &Choices::default()).expect("it burns"));
    (basis, whole, own)
}

type Refused = forl_flowsheet::RunError<ExampleError>;

fn with(basis: &Basis, whole: &Whole<'_>, choices: &Choices) -> Result<OwnGas, Refused> {
    run_with(basis, whole, &site::parted(basis, whole), choices)
}

fn megawatts(joules: f64) -> f64 {
    joules / 3.6e9
}

/// What one of [`FIRES`] did, by the name that a day's file gives it.
fn burned<'a>(own: &'a OwnGas, place: &str) -> &'a Fired {
    &own.fired[FIRES.iter().position(|one| one.1 == place).unwrap()]
}

/// Every fire but the boilers' and the one under the sulfur plant's tail gas.
fn heaters(
    own: &OwnGas,
) -> impl Iterator<Item = (&Fired, &'static (&'static str, &'static str, Stack))> {
    let all = own.fired.iter().zip(&FIRES).enumerate();
    all.filter(|(i, _)| ![BOILERS, SULFUR].contains(i))
        .map(|(_, one)| one)
}

#[test]
fn the_books_of_wash_header_fires_and_boilers_close() {
    let (basis, whole, own) = settled();
    let reference = basis.caloric.reference();
    let gases = GASES.map(|((unit, index), name, _)| match unit {
        "GASPLANT" => (name, whole.outlet(unit, index)),
        _ => (name, whole.rest.outlet(unit, index)),
    });
    let comes: Vec<_> = gases.into_iter().chain(own.comes()).collect();
    let leaves = own.leaves();
    let sums = |streams: &[(&str, &ProcessStream)]| {
        let (mut atoms, mut joules) = ([0_i128; 119], 0_i128);
        for (_, stream) in streams {
            let found = stream.inventory.elements(&basis.layout).unwrap();
            for (sum, found) in atoms.iter_mut().zip(found.atoms_nmol) {
                *sum += found;
            }
            joules += i128::from(stream.flow_enthalpy_on(reference).unwrap());
        }
        (atoms, joules)
    };
    let (came, left) = (sums(&comes), sums(&leaves));
    for (element, z) in [("C", 6), ("H", 1), ("S", 16), ("N", 7), ("O", 8)] {
        assert!(came.0[z] > 0, "{element}");
        println!("told atoms {element} {} nmol in, as many out", came.0[z]);
    }
    assert_eq!(came.0, left.0);
    assert_eq!(left.1 - came.1, own.heat_j());

    // Every fire by itself, with what its gas brings.
    for (i, (unit, place, _)) in FIRES.into_iter().enumerate() {
        let one = burned(own, place);
        let given = -own.burnt.units[&site::refinery::id(unit)].heat_into_unit_j as f64;
        let warmth = given - own.given_j(i) - one.walls_j;
        assert!(
            warmth > 0.0 && warmth < 2e-3 * one.gross_j,
            "{unit} {warmth}"
        );
        let sum = one.given_j + one.stack_j + one.walls_j;
        assert!((sum / one.gross_j - 1.0).abs() < 1e-14, "{unit}");
    }
    println!("verdict books hold every element to the count, heat to 0 J");
}

type Rows = BTreeMap<(String, String), f64>;

/// `role` is `came` for what the second calculation read in the day's file, `found` for what it worked out.
fn table(role: &str) -> Rows {
    let rows = SECOND.lines().skip(1).map(|line| line.split('\t'));
    let rows = rows.map(|cells| cells.collect::<Vec<_>>());
    let rows = rows.filter(|cells| cells[0] == role);
    rows.map(|cells| {
        let value = cells[3].parse().unwrap();
        ((cells[1].to_owned(), cells[2].to_owned()), value)
    })
    .collect()
}

#[test]
fn a_second_calculation_finds_the_days_first_hour() {
    let text = state(&[0]).unwrap();
    let below = text.split_once(COLUMNS).unwrap().1.trim();
    let mut there = Rows::new();
    for line in below.lines() {
        let cells: Vec<_> = line.split('\t').collect();
        if let Ok(value) = cells[3].parse() {
            there.insert((cells[1].to_owned(), cells[2].to_owned()), value);
        }
    }
    let came = table("came");
    assert!(came.len() > 200, "{}", came.len());
    for (name, value) in &came {
        let same = (there[name] - value).abs() <= 1e-9 * value.abs();
        let again = "run own_gas_reference.py --write on a new day";
        assert!(same, "{name:?} is {} and was {value}: {again}", there[name]);
    }

    let found = table("found");
    assert!(found.len() > 700, "{}", found.len());
    let mut worst = [(0.0, String::new()), (0.0, String::new())];
    for ((place, quantity), second) in &found {
        let forl = there[&(place.clone(), quantity.clone())];
        let apart = (forl - second).abs();
        let kelvin = quantity.contains("temperature") || quantity == "closest_approach";
        // The file has moles to the micromole. What is there in traces only is as good as that.
        let trace = quantity.starts_with("amount.") && apart <= 2e-6;
        let (kind, gap, allowed) = match (kelvin, trace) {
            (true, _) => (0, apart, CLOSE_K),
            (_, true) => (1, 0.0, CLOSE),
            _ => (1, apart / forl.abs().max(f64::MIN_POSITIVE), CLOSE),
        };
        if gap >= worst[kind].0 {
            worst[kind] = (gap, format!("{place} {quantity}"));
        }
        let limit = if kelvin { CLOSE_K } else { CLOSE * forl.abs() };
        println!("number {place} {quantity} - {forl:.9e} {second:.9e} {limit:.3e}");
        assert!(
            gap <= allowed,
            "{place} {quantity}: {forl} and {second}, {gap:.1e} apart"
        );
    }
    println!(
        "verdict second {} numbers, at most {:.1e} K ({CLOSE_K}) at {}, {:.1e} of a number ({CLOSE:.0e}) at {}",
        found.len(),
        worst[0].0,
        worst[0].1,
        worst[1].0,
        worst[1].1
    );
}

#[test]
fn the_washed_gas_keeps_the_law_and_is_enough() {
    let (basis, whole, own) = settled();
    let ppm = sulfide_ppm(own);
    assert!(ppm > 0.0 && ppm < LAW[1], "{ppm}");
    let dry = whole.outlet("GASPLANT", 0);
    let before = 1e6 * kmol(dry, H2S)
        / dry
            .inventory
            .rows()
            .keys()
            .map(|ix| kmol(dry, *ix))
            .sum::<f64>();
    println!(
        "verdict law {ppm:.3} ppm where {} and {} are allowed, {before:.0} before the wash",
        LAW[0], LAW[1]
    );

    let all: f64 = own.fired.iter().map(|one| one.gross_j).sum();
    assert!((all / own.gas.gross_j - 1.0).abs() < 1e-14);
    let boilers = burned(own, "BOILERS/tubes");
    assert!(own.fired.iter().all(|one| one.given_j > 0.0));
    let gas = tonnes(basis, own.mixed());
    println!(
        "verdict enough twelve fires take {:.2} t/h of {gas:.2}, the boilers {:.2}",
        gas * (1.0 - boilers.gross_j / all),
        gas * boilers.gross_j / all
    );
    // The oil's vapor goes around the wash with its sulfur, and the law does not count that.
    let flue: f64 = FIRES
        .iter()
        .map(|fire| kmol(own.outlet(fire.0, 0), SO2))
        .sum();
    println!(
        "told sulfur dioxide {:.3} kmol/h, of which hydrogen sulfide gave {:.4}",
        flue,
        kmol(own.mixed(), H2S)
    );
}

/// The second circuit is the first one again, [`own_gas::TRAINS`] times, at another pressure. The number was chosen for this.
#[test]
fn both_circuits_load_their_solvent_alike() {
    let (basis, whole, own) = settled();
    let kernel = whole.units.regenerator.inner();
    let first = &whole.rest.inlets("REGENERATOR")[0];
    let loads = [first, own.outlet("GASABSORBER", 1)].map(|rich| {
        let rich = std::slice::from_ref(rich);
        let run = kernel.evaluate_with_report(&basis.layout, rich, &[]);
        run.unwrap().rich.loading.h2s
    });
    println!("told loads {:.5} and {:.5} mol/mol", loads[0], loads[1]);
    assert!((loads[1] / loads[0] - 1.0).abs() < 2e-3, "{loads:?}");
}

#[test]
fn chimneys_and_steam_are_those_that_the_tables_print() {
    let kelvin = |fahrenheit: f64| (fahrenheit + 459.67) / 1.8;
    let mean = |cases: &[&str], runs: &[&str]| -> Stack {
        let of = |quantity: &str| {
            let each = cases.iter().flat_map(|case| {
                let each = runs.iter();
                each.map(move |run| plant(&format!("stack/{case}"), &format!("{quantity}_{run}")))
            });
            each.sum::<f64>() / (cases.len() * runs.len()) as f64
        };
        Stack {
            oxygen: of("oxygen") / 100.0,
            kelvin: kelvin(of("stack_temperature")),
        }
    };
    let runs = ["1", "2", "3", "4"];
    let boilers = ["boiler-2016", "boiler-2017", "boiler-2020", "boiler-2021"];
    for (name, ours, theirs) in [
        ("coker", COKER_STACK, mean(&["coker-2020"], &runs)),
        (
            "hydrotreater",
            HYDROTREATER_STACK,
            mean(&["gas-oil-2020"], &runs),
        ),
        (
            "cracker",
            CRACKER_STACK,
            mean(&["cracker-charge-2017"], &["mean"]),
        ),
        ("boiler", BOILER_STACK, mean(&boilers, &["mean"])),
    ] {
        assert!(
            (ours.oxygen - theirs.oxygen).abs() < 1e-12,
            "{name} {theirs:?}"
        );
        assert!(
            (ours.kelvin - theirs.kelvin).abs() < 1e-9,
            "{name} {theirs:?}"
        );
    }
    let trecate = |quantity: &str| plant("cracker/trecate", quantity);
    let frost = |quantity: &str| plant("cogeneration/trecate-frost", quantity);
    for (ours, theirs) in [
        (STEAM_PA, trecate("steam_pressure") * 1e5 + 101_325.0),
        (STEAM_K, trecate("steam_temperature") + 273.15),
        (COOLED_FLUE_K, trecate("boiler_outlet_temperature") + 273.15),
        (FEED_WATER_K, frost("feed_water_temperature") + 273.15),
        (LET_OUT, frost("blowdown") / frost("feed_water")),
    ] {
        assert!((ours / theirs - 1.0).abs() < 1e-12, "{ours} {theirs}");
    }
    let inlet = ["low", "high"]
        .map(|end| plant("coker/us-11168260", &format!("fractionator_bottom_{end}")));
    let middle = f64::midpoint(inlet[0], inlet[1]) + 273.15;
    assert!((own_gas::COKER_INLET_K - middle).abs() < 1e-9);
}

fn code(refused: &Refused) -> Option<u16> {
    refused.refusal_code_with(ExampleError::refusal_code)
}

/// A stream with one gas many times over.
fn swollen(stream: &ProcessStream, basis: &Basis, times: i64) -> ProcessStream {
    let rows = stream
        .inventory
        .rows()
        .iter()
        .map(|(ix, amount)| match *amount {
            MaterialAmount::Species { umol, .. } if *ix == H2S => {
                let (umol, carry_nmol) = (umol * times, 0);
                (*ix, MaterialAmount::Species { umol, carry_nmol })
            }
            amount => (*ix, amount),
        });
    let inventory = StreamInventory::new(&basis.layout, rows.collect::<Vec<_>>(), []).unwrap();
    ProcessStream {
        inventory,
        enthalpy: stream.enthalpy,
    }
}

#[test]
fn what_cannot_be_is_refused() {
    let (basis, whole, own) = settled();
    // Fires that ask for more than the gas holds.
    let share = |scale: f64| {
        let asks = heaters(own).map(|(one, fire)| (scale * one.given_j, fire.2));
        let asks: Vec<_> = asks.collect();
        portions(&GAS, &own.gas, &asks, BOILER_STACK)
    };
    assert!(share(1.6).is_ok());
    let refused = share(1.7).unwrap_err();
    assert!(
        matches!(&refused, HeaterError::Stream(ModelError::OutsideRange { variable, .. }) if variable.contains("own gas")),
        "{refused}"
    );
    assert_eq!(refused.refusal_code(), Some(106));

    // An hour's heat without end or below nothing.
    for given in [f64::NAN, -1.0] {
        let refused = portions(&GAS, &own.gas, &[(given, COKER_STACK)], BOILER_STACK);
        assert_eq!(refused.unwrap_err().refusal_code(), Some(110));
    }

    // A gas with more hydrogen sulfide than the solvent takes up.
    let pascal = whole.front.gas_plant.inner().duty().wash.pascal;
    let (absorber, _) = circuit(basis, pascal).unwrap();
    let inlets = |times| {
        let gas = swollen(own.outlet("OILVAPOR", 0), basis, times);
        [gas, own.outlet("GASREGENERATOR", 0).clone()]
    };
    assert!(absorber.evaluate(&basis.layout, &inlets(1), &[]).is_ok());
    let refused = absorber
        .evaluate(&basis.layout, &inlets(8), &[])
        .unwrap_err();
    println!("told too much hydrogen sulfide: {refused:?}");
    assert!(refused.refusal_code().is_some());

    // An exchanger whose feed would leave hotter than its outlet comes, one that would cool the feed, and one that would cool it below the records of
    // the gases' heat. `heaters_per_barrel.rs` has streams that cross.
    let cools = own.exchanged.outlet_in_k - own.exchanged.feed_in_k + 1.0;
    for (approach_k, because) in [(-1.0, 110), (cools, 110), (400.0, 106)] {
        let choices = Choices {
            approach_k,
            ..Choices::default()
        };
        let refused = with(basis, whole, &choices).err().unwrap();
        assert_eq!(code(&refused), Some(because), "{refused:?}");
    }

    // The boilers' steam condenses at 523 K. No reboiler can be warmed above that, and none by steam that is no warmer than itself.
    let steam = Steam::at(STEAM_K, STEAM_PA).unwrap();
    for (reboiler, warmer) in [(509.0, WARMER_K), (400.0, 0.0)] {
        let refused = steam_gives(&steam, reboiler, warmer).unwrap_err();
        assert_eq!(refused.refusal_code(), Some(106));
    }
    assert!(steam_gives(&steam, 507.0, WARMER_K).unwrap() > 0.0 && steam_takes().unwrap() > 0.0);
    let choices = Choices {
        warmer_k: 140.0,
        ..Choices::default()
    };
    let refused = with(basis, whole, &choices).err().unwrap();
    assert_eq!(code(&refused), Some(106), "{refused:?}");

    // A fire without enough air, and one whose gas brings metal.
    let fire = own_fire(basis);
    let (gas, air) = (own.outlet("BURNERS", 0), &own.comes()[0].1);
    let half = |stream: &ProcessStream| halved(basis, stream);
    let refused = fire
        .evaluate(&basis.layout, &[gas.clone(), half(air)], &[])
        .unwrap_err();
    assert_eq!(refused.refusal_code(), Some(106), "{refused:?}");
    let residue = whole.inlets("COKER")[0].clone();
    let refused = fire
        .evaluate(&basis.layout, &[residue, (*air).clone()], &[])
        .unwrap_err();
    println!("told residue in a fire: {refused:?}");
    assert!(refused.refusal_code().is_some());
    let refused = fire
        .evaluate(&basis.layout, std::slice::from_ref(gas), &[])
        .unwrap_err();
    assert!(
        matches!(
            refused,
            ModelError::Network(NetworkKernelError::InputCount { .. })
        ),
        "{refused:?}"
    );
}

fn own_fire(basis: &Basis) -> forl_flowsheet::own_gas::FireKernel<'_> {
    let (weights, caloric) = (&basis.weights, &basis.caloric);
    let card = basis.card("own-gas-test-fire:l1");
    let kelvin = COKER_STACK.kelvin;
    forl_flowsheet::own_gas::FireKernel::new(
        &basis.layout,
        card,
        own_gas::smoke(),
        weights,
        caloric,
        kelvin,
    )
    .unwrap()
}

fn halved(basis: &Basis, stream: &ProcessStream) -> ProcessStream {
    let rows = stream
        .inventory
        .rows()
        .iter()
        .map(|(ix, amount)| match *amount {
            MaterialAmount::Species { umol, .. } => {
                let (umol, carry_nmol) = (umol / 2, 0);
                (*ix, MaterialAmount::Species { umol, carry_nmol })
            }
            amount => (*ix, amount),
        });
    let inventory = StreamInventory::new(&basis.layout, rows.collect::<Vec<_>>(), []).unwrap();
    ProcessStream {
        inventory,
        enthalpy: stream.enthalpy,
    }
}

/// What the numbers that nobody measured are worth. Only told.
#[test]
fn what_the_choices_move() {
    let (basis, whole, own) = settled();
    let usual = Choices::default();
    let told = |name: &str, own: &OwnGas| {
        let given = |place: &str| megawatts(burned(own, place).given_j);
        println!(
            "told choice {name}: hydrotreater's heater {:.2} MW, coker's {:.2}, boilers {:.2}, steam left {:.1} t/h",
            given("HYDROTREATER/heater"),
            given("COKER/heater"),
            given("BOILERS/tubes"),
            own.steam.left() / 1e3
        );
    };
    told("as built", own);
    let celsius = |c: f64| c + 273.15;
    let others = [
        (
            "exchanger within 48 K",
            Choices {
                approach_k: 48.0,
                ..usual
            },
        ),
        (
            "no oil goes around the coker",
            Choices {
                recycle: 0.0,
                ..usual
            },
        ),
        (
            "10 in 100 go around it",
            Choices {
                recycle: 0.10,
                ..usual
            },
        ),
        (
            "its oil comes with 300 °C",
            Choices {
                coker_inlet_k: celsius(300.0),
                ..usual
            },
        ),
        (
            "its oil comes with 315 °C",
            Choices {
                coker_inlet_k: celsius(315.0),
                ..usual
            },
        ),
        (
            "steam 10 K above a reboiler",
            Choices {
                warmer_k: 10.0,
                ..usual
            },
        ),
        (
            "steam 15.5 K above a reboiler",
            Choices {
                warmer_k: 15.5,
                ..usual
            },
        ),
    ];
    std::thread::scope(|scope| {
        let runs = others.map(|(name, choices)| {
            (
                name,
                scope.spawn(move || with(basis, whole, &choices).unwrap()),
            )
        });
        for (name, run) in runs {
            let other = run.join().unwrap();
            told(name, &other);
            // Every choice moves something, and none of them the wash or the older fires. The crude heater warms the low main's steam, and how warm that
            // comes hangs on the boilers (RC-33.89).
            let moved = |of: fn(&OwnGas) -> f64| of(&other) != of(own);
            assert!(moved(|own| own.steam.left()), "{name}");
            assert_eq!(sulfide_ppm(&other), sulfide_ppm(own), "{name}");
            for place in ["VACUUM/heater", "REFORMER/heater.1", "CRACKER/heater"] {
                assert_eq!(burned(&other, place), burned(own, place), "{name} {place}");
            }
        }
    });
    // Until RC-60 the steam could condense 19 K above a reboiler. The sulfur plant's first heater asks for 234 °C, and the high main boils at 250.
    let further = Choices {
        warmer_k: 19.0,
        ..usual
    };
    let refused = with(basis, whole, &further).err();
    let refused = format!("{:?}", refused.expect("no main is warm enough"));
    println!("told steam 19 K above a reboiler: {refused}");
    assert!(refused.contains("temperature at which steam condenses in a reboiler"));
}

/// Each fire beside a refinery's year (Taranto 2005) and beside tests of the same service (Detroit). Only told: other crudes, units and heat recovery.
#[test]
fn beside_real_heaters() {
    let (basis, whole, own) = settled();
    let gas = tonnes(basis, own.mixed());
    let all: f64 = own.fired.iter().map(|one| one.gross_j).sum();
    let fuel = |places: &[&str]| -> f64 {
        let each = places.iter().map(|place| burned(own, place).gross_j / all);
        1e3 * gas * each.sum::<f64>()
    };
    let taranto = |quantity: &str| plant("refinery/taranto-2005", quantity);
    let theirs = |unit: &str| {
        let both = ["oil", "gas"].map(|kind| taranto(&format!("{unit}_fuel_{kind}")));
        1e3 * both.iter().sum::<f64>()
    };
    let crude = tonnes(basis, &whole.inlets("TOWER")[0]);
    // What comes to the reformer already holds the gas that it gets back.
    let naphtha = tonnes(basis, &whole.rest.inlets("NAPHTHA")[0]);
    let diesel = tonnes(basis, &whole.rest.inlets("HYDROTREATER")[0]);
    let cracked = tonnes(basis, &whole.inlets("CRACKER")[0]);
    let reformer = [
        "REFORMER/heater.1",
        "REFORMER/heater.2",
        "REFORMER/heater.3",
        "REFORMER/heater.4",
    ];
    for (name, ours, there) in [
        (
            "crude and vacuum heaters",
            fuel(&["TOWER/heater", "VACUUM/heater"]) / crude,
            theirs("crude_units") / taranto("tower_charge"),
        ),
        (
            "reformer",
            fuel(&reformer) / naphtha,
            theirs("reformer") / taranto("reformer_feed"),
        ),
        (
            "hydrotreater",
            fuel(&["HYDROTREATER/heater"]) / diesel,
            theirs("hds_2") / taranto("hds_2_feed"),
        ),
        (
            "cracker",
            fuel(&["CRACKER/heater"]) / cracked,
            theirs("cracker") / taranto("cracker_feed"),
        ),
        (
            "all that burns gas here",
            1e3 * gas / crude,
            (1e3 * taranto("all_fuel_oil") + 1e3 * taranto("all_fuel_gas"))
                / taranto("tower_charge"),
        ),
    ] {
        println!(
            "told beside Taranto {name}: {ours:.2} kg of fuel for a tonne of charge, there {there:.2}"
        );
    }

    for (name, place, stream, case, mean) in [
        (
            "coker",
            "COKER/heater",
            &whole.inlets("COKER")[0],
            "stack/coker-2020",
            "",
        ),
        (
            "hydrotreater",
            "HYDROTREATER/heater",
            &whole.rest.inlets("HYDROTREATER")[0],
            "stack/gas-oil-2020",
            "",
        ),
        (
            "cracker",
            "CRACKER/heater",
            &whole.inlets("CRACKER")[0],
            "stack/cracker-charge-2017",
            "_mean",
        ),
    ] {
        let of = |quantity: &str| plant(case, &format!("{quantity}{mean}"));
        let barrels =
            1e3 * tonnes(basis, stream) / gravity(basis, &stream.inventory) / WATER / BARREL_M3;
        let ours = burned(own, place).gross_j / BTU / 1e3 / barrels;
        let there = 1e3 * of("heat_input") / (of("charge_rate") / 24.0);
        println!(
            "told beside Detroit {name}: {ours:.1} thousand Btu for a barrel, there {there:.1}"
        );
    }

    // The same heats on the gas that Detroit burns, which is what FORL burned before.
    let [mut carbon, mut gross] = [[0.0; 2]; 2];
    for (one, (unit, _, stack)) in heaters(own) {
        let there = fire(&GAS, &FUEL, *stack, WALLS, AIR_K, one.given_j).unwrap();
        carbon[0] += kmol(own.outlet(unit, 0), CO2) * 44.009 / 1e3;
        carbon[1] += there.flue.carbon_dioxide * 44.009 / 1e6;
        gross[0] += megawatts(one.gross_j);
        gross[1] += megawatts(there.gross_j);
    }
    println!(
        "told Detroit's gas: eleven heaters take {:.2} MW and make {:.2} t/h of carbon dioxide here, on Detroit's gas {:.2} and {:.2}",
        gross[0], carbon[0], gross[1], carbon[1]
    );
    let flue = |ix| {
        FIRES
            .iter()
            .map(|one| kmol(own.outlet(one.0, 0), ix))
            .sum::<f64>()
    };
    println!(
        "told for a tonne of crude: {:.1} kg of carbon dioxide and {:.2} g of sulfur dioxide",
        flue(CO2) * 44.009 / crude,
        flue(SO2) * 64.058 * 1e3 / crude
    );
    let steam = &own.steam;
    let made: f64 = steam.made.iter().map(|one| one.1).sum();
    println!(
        "told steam: {:.1} t/h made, {:.1} left. The cracker makes {:.1} from {cracked:.1} t/h of feed, the one in Trecate is built for {:.0}",
        made / 1e3,
        steam.left() / 1e3,
        steam.made[0].1 / 1e3,
        plant("cracker/trecate", "steam")
    );
}

/// The boiler in Detroit that burns refinery gas. Its tests print steam and fired heat, and the permit its pressure. No paper prints how hot the steam is,
/// so what the law leaves for a pound of steam says how hot it would have to be. Only told.
#[test]
fn beside_detroits_boiler() {
    let (_, _, own) = settled();
    let pascal = plant("boiler/detroit", "steam_pressure") * 6_894.757_293_168 + 101_325.0;
    let feed = Saturation::at_temperature(FEED_WATER_K)
        .unwrap()
        .liquid_j_kg;
    let per_pound = |j_kg: f64| j_kg * POUND / BTU;
    let boilers = burned(own, "BOILERS/tubes");
    println!(
        "told FORL's boilers give {:.1} of 100 J that they burn, and a pound of steam takes {:.0} Btu of {:.0} fired",
        100.0 * boilers.given_j / boilers.gross_j,
        per_pound(steam_takes().unwrap()),
        per_pound(steam_takes().unwrap()) * boilers.gross_j / boilers.given_j
    );
    for year in ["2020", "2021"] {
        let case = format!("stack/boiler-{year}");
        let of = |quantity: &str| plant(&case, &format!("{quantity}_mean"));
        let stack = Stack {
            oxygen: of("oxygen") / 100.0,
            kelvin: (of("stack_temperature") + 459.67) / 1.8,
        };
        let left = 1.0 / fire(&GAS, &FUEL, stack, WALLS, AIR_K, 1.0).unwrap().gross_j;
        let fired = 1e3 * of("heat_input") / of("steam");
        let holds = feed + left * fired * BTU / POUND;
        let at = |kelvin: f64| steam_j_kg(kelvin, pascal).unwrap();
        let [mut low, mut high] = [
            Saturation::at_pressure(pascal).unwrap().temperature_k + 0.01,
            1_073.0,
        ];
        let hot = if holds < at(low) {
            "it would not all have boiled".to_owned()
        } else if holds > at(high) {
            format!("no steam below {:.0} °C holds that", high - 273.15)
        } else {
            while high - low > 1e-6 {
                let middle = f64::midpoint(low, high);
                if at(middle) < holds {
                    low = middle
                } else {
                    high = middle
                }
            }
            format!("steam of {:.0} °C holds that", low - 273.15)
        };
        println!(
            "told Detroit's boiler {year}: {fired:.0} Btu fired for a pound of steam, of which the law leaves {:.0}: {hot}",
            left * fired
        );
    }
}
