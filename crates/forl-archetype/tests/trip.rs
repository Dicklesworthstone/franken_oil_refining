//! The boilers lose their fire: who goes on, and how soon the others have to give up their steam.
//!
//! No record judges this: the sizes of the boilers are borrowed, and the order in which steam is given up is FORL's own. So the runs are held against what must
//! be so whatever these are. The law of the falling pressure itself was judged in RC-33.86, and `scripts/plant/drum_reference.py --shed` calculates the runs
//! again without FORL.

use forl_archetype::trip::{Main, ORDER, Shed, User, Wait, falls, seconds_until, sheds};
use forl_flowsheet::network::water::Saturation;
use forl_flowsheet::own_gas::{FEED_WATER_K, STEAM_PA};
use std::sync::LazyLock;

const STEP_S: f64 = 1.0;

static MAIN: LazyLock<Main> = LazyLock::new(Main::of_the_usual_hour);

fn told(what: &str, run: &Shed) {
    println!("told {what}: {run:?}");
}

#[test]
fn every_kilogram_of_steam_has_a_taker() {
    let taken: f64 = MAIN.users.iter().map(|user| user.kg_s).sum();
    println!("told {} kg/s made, {:?}", MAIN.all_kg_s(), MAIN.users);
    assert!((taken / MAIN.all_kg_s() - 1.0).abs() < 1e-9, "{taken}");
    // Each group of the order finds somebody, and what makes steam keeps its own.
    for (place, group) in ORDER.iter().enumerate() {
        let of = MAIN.users.iter().filter(|user| user.place() == Some(place));
        assert!(of.count() > 0, "nobody is in {}", group.0);
    }
    let stays: Vec<_> = MAIN.stay(ORDER.len()).map(|user| user.name).collect();
    for name in ["CRACKER", "SMR", "REGENERATOR", "DEAERATOR"] {
        assert!(stays.contains(&name), "{name} is not in {stays:?}");
    }
}

/// The printed inlet of the reforming tubes is nearer to the main's pressure than the steam that the hottest column needs.
#[test]
fn if_nobody_acts_the_hydrogen_plant_stops_before_any_column() {
    let nobody = &sheds(&MAIN, 1.0, 0.0, STEP_S).unwrap()[0];
    told("nobody", nobody);
    let (first, _) = nobody.stops.expect("somebody stops");
    assert_eq!(first, "SMR");
    let of = |name: &str| *MAIN.users.iter().find(|user| user.name == name).unwrap();
    assert_eq!(of("SMR").stops_pa, 30.5e5);
    let column = Saturation::at_temperature(MAIN.reboiler_k).unwrap();
    let hottest = MAIN.users.iter().filter(|user| user.name != "SMR");
    let hottest = hottest.map(|user| user.stops_pa).fold(0.0, f64::max);
    assert!((hottest / column.pressure_pa - 1.0).abs() < 1e-12);
}

/// Whoever acts in the last second that is told saves all others, and one second later is too late. That holds for boilers of any size.
#[test]
fn the_second_that_is_told_is_the_last_one() {
    let mut judged = 0;
    for size in [0.5, 1.0, 2.0] {
        for run in sheds(&MAIN, size, 0.0, STEP_S).unwrap() {
            told(&format!("size {size}"), &run);
            match run.wait {
                Wait::Until(second) => {
                    assert_eq!(run.stops, None, "at once is in time");
                    let at = |after_s| sheds(&MAIN, size, after_s, STEP_S).unwrap();
                    assert_eq!(at(second.floor())[run.groups].stops, None);
                    assert_ne!(at(second.ceil())[run.groups].stops, None);
                    judged += 1;
                }
                Wait::TooLittle => assert_ne!(run.stops, None),
                Wait::NotNeeded => panic!("the boilers made most of the steam"),
            }
        }
    }
    assert!(judged >= 3, "only {judged} runs could be saved");
}

/// Without the condenser this main settles a little below what the hydrogen plant needs, and with large boilers the run ends before it gets there. Then
/// there is less time than until the limit would be reached with everybody.
#[test]
fn a_main_that_settles_below_the_limit_leaves_less_time() {
    let main = made_up(30.0, 30.0, 20.0);
    let (limit, step_s) = (3e6, 4.0);
    let small = &sheds(&main, 0.5, 0.0, step_s).unwrap()[1];
    assert!((0.98..1.0).contains(&(small.last_pa / limit)), "{small:?}");
    assert_eq!(small.wait, Wait::TooLittle);

    let acts = |step: f64| sheds(&main, 8.0, step * step_s, step_s).unwrap()[1].clone();
    let at_once = acts(0.0);
    told("large boilers", &at_once);
    let Wait::Until(second) = at_once.wait else {
        panic!("half an hour is too short for them to settle");
    };
    assert_eq!(acts((second / step_s).floor()).stops, None);
    assert_ne!(acts((second / step_s).ceil()).stops, None);
    let nobody = falls(&main, 8.0, step_s).unwrap();
    let reached = seconds_until(&nobody, limit, step_s).unwrap();
    assert!(
        second > step_s && second < reached - step_s,
        "{second} {reached}"
    );
}

#[test]
fn a_run_ends_where_the_others_make_what_is_still_taken() {
    let feed = Saturation::at_temperature(FEED_WATER_K).unwrap();
    let evaporates =
        |pascal: f64| Saturation::at_pressure(pascal).unwrap().vapor_j_kg - feed.liquid_j_kg;
    let heat_w = MAIN.others_kg_s * evaporates(STEAM_PA);
    let runs = sheds(&MAIN, 0.5, 0.0, STEP_S).unwrap();
    for run in &runs {
        let takes_w = run.stay_kg_s * run.last_pa / STEAM_PA * evaporates(run.last_pa);
        println!("told {} groups: {takes_w} of {heat_w} W", run.groups);
        assert!((takes_w / heat_w - 1.0).abs() < 0.05, "{run:?}");
    }
    // Everybody who gives up steam leaves more for the rest.
    let better = |two: &[Shed]| two[1].last_pa > two[0].last_pa;
    assert!(runs.windows(2).all(better), "{runs:?}");
}

fn made_up(others_kg_s: f64, boilers_kg_s: f64, condenser_kg_s: f64) -> Main {
    let one = |name, kg_s, stops_pa| User {
        name,
        kg_s,
        stops_pa,
    };
    let rest = others_kg_s + boilers_kg_s - condenser_kg_s;
    Main {
        others_kg_s,
        boilers_kg_s,
        reboiler_k: 0.0,
        users: vec![one("CONDENSER", condenser_kg_s, 0.0), one("SMR", rest, 3e6)],
    }
}

#[test]
fn a_main_that_is_full_again_gets_no_fuller() {
    let runs = sheds(&made_up(30.0, 20.0, 40.0), 1.0, 10.0, STEP_S).unwrap();
    told("full again", &runs[1]);
    assert!(runs[1].lowest_pa < STEAM_PA);
    assert!((runs[1].last_pa / STEAM_PA - 1.0).abs() < 1e-9);
}

#[test]
fn what_is_not_enough_is_called_so_and_what_needs_nothing_too() {
    let little = sheds(&made_up(1.0, 50.0, 10.0), 1.0, 0.0, STEP_S).unwrap();
    assert!(
        little.iter().all(|run| run.wait == Wait::TooLittle),
        "{little:?}"
    );
    assert!(little.iter().all(|run| run.stops.is_some()), "{little:?}");
    // The main falls to about nine tenths, and that is enough for everybody.
    let spare = sheds(&made_up(46.0, 5.0, 10.0), 1.0, 0.0, STEP_S).unwrap();
    assert_eq!(spare[0].wait, Wait::NotNeeded, "{spare:?}");
    assert_eq!(spare[0].stops, None);
}

#[test]
fn a_time_between_two_steps_is_read_off_a_straight_line() {
    let pascal = [10.0, 8.0, 5.0, 5.0];
    assert_eq!(seconds_until(&pascal, 9.0, 2.0), Some(1.0));
    assert_eq!(seconds_until(&pascal, 6.5, 2.0), Some(3.0));
    assert_eq!(seconds_until(&pascal, 4.0, 2.0), None);
}
