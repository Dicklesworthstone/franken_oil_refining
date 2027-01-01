//! The year of weather behind the refinery's own condenser (`examples/weather_year.rs`, RC-33.82).
//!
//! The whole year runs in `scripts/e2e/rc_33_condensing.sh`, where `scripts/plant/weather_year_reference.py` counts and judges it. Here stand every 97th hour,
//! which meets all hours of the day, and the ends. Lines that begin with `number` or `told` go into the log.

#[allow(dead_code)]
#[path = "../examples/weather_year.rs"]
mod weather_year;

use forl_flowsheet::cooling_tower::TowerError;
use forl_flowsheet::network::gas::GasError;
use std::sync::OnceLock;
use weather_year::site::cooling::{self, CELLS, Uncooled, Weather, fans};
use weather_year::site::{self, ZERO_K, pumps::tower_k};
use weather_year::{Crew, Threads, Told, Usual, year};

fn usual() -> &'static Usual {
    static USUAL: OnceLock<Usual> = OnceLock::new();
    USUAL.get_or_init(|| Usual::new(&site::basis()))
}

fn air(celsius: f64, dew: f64) -> Weather {
    Weather {
        kelvin: celsius + ZERO_K,
        dew_k: dew + ZERO_K,
        pascal: 99_000.0,
    }
}

#[test]
fn the_table_has_every_hour_of_the_year() {
    let hours = year();
    let count = |kind: fn(&Result<Weather, Told>) -> bool| {
        hours.iter().filter(|hour| kind(&hour.1)).count()
    };
    let counts = [
        count(Result::is_ok),
        count(|hour| matches!(hour, Err(Told::Incomplete))),
        count(|hour| matches!(hour, Err(Told::NoReport))),
    ];
    println!("\nnumber hours complete, incomplete and without a report {counts:?}");
    assert_eq!(counts, [8_644, 106, 10]);
    assert_eq!(hours.len(), 8_760);
    assert!(hours.windows(2).all(|pair| pair[0].0 < pair[1].0));
    // The day of the state file is one of its days.
    let first = hours.iter().position(|hour| hour.0 == "2019-02-04T00");
    for (i, hour) in hours[first.unwrap()..][..24].iter().enumerate() {
        let (there, here) = (cooling::weather(i), hour.1.as_ref().unwrap());
        assert_eq!(
            [there.kelvin, there.dew_k, there.pascal],
            [here.kelvin, here.dew_k, here.pascal]
        );
    }
}

/// No joule is lost, no water is colder than the air allows, and warmer water never lowers the pressure or raises the power.
#[test]
fn hours_of_all_seasons_keep_their_books() {
    let hours: Vec<_> = year().into_iter().step_by(97).collect();
    let told = Threads.each(&hours, |(hour, weather)| match weather {
        Ok(weather) => (*hour, usual().hour(*weather, CELLS).expect("an answer")),
        Err(told) => (*hour, told.clone()),
    });
    let mut answers: Vec<_> = told
        .iter()
        .filter_map(|(hour, told)| told.answer().map(|answer| (*hour, *answer)))
        .collect();
    assert!(answers.len() > 80, "{}", answers.len());
    let [cold_k, _] = tower_k();
    let mut widest = [0.0_f64; 2];
    let mut frosty = 0;
    for (hour, answer) in &answers {
        let gap = usual().gap(&answer.shell).unwrap().abs();
        assert!(gap < 1e-9, "{hour}: {gap:e}");
        widest[0] = widest[0].max(gap);
        if let Some(tower) = answer.tower {
            assert!(tower.gap.abs() < 1e-9, "{hour}: {:e}", tower.gap);
            assert!(answer.shell.cold_k >= tower.wet_bulb_k, "{hour}");
            widest[1] = widest[1].max(tower.gap.abs());
        }
        let full_w = fans().power_w(1.0).unwrap();
        match answer.fans_w {
            Some(fans_w) if answer.shell.cold_k > cold_k => assert_eq!(fans_w, full_w, "{hour}"),
            Some(fans_w) => assert!(fans_w > 0.0 && fans_w <= full_w, "{hour}"),
            None => {
                assert_eq!(answer.shell.cold_k, cold_k, "{hour}");
                frosty += 1;
            }
        }
    }
    let warm = answers.iter().filter(|one| one.1.shell.cold_k > cold_k);
    println!(
        "\nnumber {} hours of the year: {} with water above 16 °C, {frosty} with the fans' power unsaid; books of condenser {:.1e} and tower {:.1e}",
        answers.len(),
        warm.count(),
        widest[0],
        widest[1]
    );
    assert!(frosty > 10);
    answers.sort_by(|a, b| a.1.shell.cold_k.total_cmp(&b.1.shell.cold_k));
    for pair in answers.windows(2) {
        let [colder, warmer] = [&pair[0].1.shell.fall, &pair[1].1.shell.fall];
        assert!(colder.behind.pascal <= warmer.behind.pascal, "{pair:?}");
        assert!(colder.watt >= warmer.watt, "{pair:?}");
    }
}

/// Fans that never slow down make colder water. That gives the turbine more than it gives away, or less: told, not judged.
#[test]
fn a_mild_day_with_all_fans_at_full_speed() {
    let mild = air(10.0, 5.0);
    let slow = usual().hour(mild, CELLS).unwrap();
    let slow = slow.answer().expect("an answer");
    let fast = usual().never_slower(mild, CELLS).unwrap();
    let fast = fast.expect("an answer");
    assert!(fast.shell.cold_k < slow.shell.cold_k && fast.fans_w > slow.fans_w);
    assert!(fast.shell.fall.watt > slow.shell.fall.watt);
    println!(
        "\ntold at 10 °C with a dew point of 5: slow fans leave {:.3} MW, fast ones {:.3} MW with water of {:.1} °C",
        usual().left_w(slow).unwrap() / 1e6,
        usual().left_w(&fast).unwrap() / 1e6,
        fast.shell.cold_k - ZERO_K
    );
    assert_eq!(usual().never_slower(air(-5.0, -9.0), CELLS).unwrap(), None);
}

#[test]
fn what_cannot_be_said_is_refused() {
    // So dry that its dew point freezes, and so hot that even then the tower does not hold 16 °C.
    let Told::Refused(why) = usual().hour(air(45.0, -3.0), CELLS).unwrap() else {
        panic!("answered");
    };
    assert!(why.contains("frost"), "{why}");
    // Twice the cells would get less water each than the pilot's fill was tried with.
    let error = usual().hour(air(20.0, 15.0), 2.0 * CELLS).unwrap_err();
    let Uncooled::Tower(TowerError::Gas(GasError::OutsideDomain { variable, .. })) = error else {
        panic!("{error:?}");
    };
    assert_eq!(variable, "water_kg_s");
    // With the most cells that it answers for, the hour is told. What fans at full speed would do is not: colder water leaves the tower less of it.
    // How many that are follows from the refinery's heat, so they are looked for.
    let mild = air(10.0, 5.0);
    let (mut most, mut too_many) = (CELLS, 2.0 * CELLS);
    while too_many - most > 1.0 {
        let cells = f64::midpoint(most, too_many).floor();
        if usual().hour(mild, cells).is_ok() {
            most = cells;
        } else {
            too_many = cells;
        }
    }
    println!("\nnumber the most cells that the tower answers for {most}, of {CELLS}");
    assert!(most > CELLS);
    let told = usual().hour(mild, most).unwrap();
    assert!(told.answer().expect("an answer").fans_w.is_some());
    assert_eq!(usual().never_slower(mild, most).unwrap(), None);
}
