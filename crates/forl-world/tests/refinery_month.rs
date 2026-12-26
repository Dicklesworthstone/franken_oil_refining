//! The month at the refinery from crude: an agent sets the crude tower and sells from the tanks, and every atom and joule of the whole refinery is
//! accounted for. Four settings are settled here and shared by all tests.
#[allow(dead_code)]
#[path = "../examples/refinery_month.rs"]
mod month;

use forl_flowsheet::network::{MolecularModel, SimTimeNs, UnitKernel, WorkUnits};
use forl_gym_contract::{WorkBudget, WorldRunner};
use month::hours::{HOUR_NS, HourError, Refinery, Setting, Works, hours_between};
use month::managers::{Game, Manager, Morning, Played, missing_j, play, play_as};
use month::outside::{help, play_outside};
use month::plant::{
    self, Action, CRUDE, DAY_NS, FG_PER_TON, Outside, ROOM_HOURS, SHIP_HOURS, STOCKS, makes_fg,
};
use std::sync::LazyLock;

const LESS_DIESEL: Setting = Setting {
    kerosene: 1000,
    diesel: 950,
    gas_oil: 1000,
};
/// The hydrotreater gets too little oil for its gas.
const TOO_LITTLE: Setting = Setting {
    kerosene: 1000,
    diesel: 800,
    gas_oil: 1000,
};
/// And here more oil than its catalyst was ever tried with.
const TOO_MUCH: Setting = Setting {
    kerosene: 1000,
    diesel: 1060,
    gas_oil: 1000,
};

static WORKS: LazyLock<Works> = LazyLock::new(|| {
    let works = Works::new().unwrap();
    works.prepare(&[Setting::USUAL, LESS_DIESEL, TOO_LITTLE, TOO_MUCH]);
    works
});

fn at(hours: i64) -> SimTimeNs {
    SimTimeNs(hours * HOUR_NS)
}

fn quiet(days: usize) -> Outside {
    let prices = STOCKS.each_ref().map(|stock| stock.dollars * 100);
    Outside {
        prices: vec![prices; days + 1],
        late: Vec::new(),
    }
}

#[test]
fn hours_are_counted_the_same_however_an_interval_is_cut() {
    let half = HOUR_NS / 2;
    for cut in [1, half, HOUR_NS, HOUR_NS + 1, 5 * half, 3 * HOUR_NS - 1] {
        let cut = SimTimeNs(cut);
        let parts = hours_between(at(0), cut) + hours_between(cut, at(3));
        assert_eq!(parts, 3);
    }
    assert_eq!(hours_between(SimTimeNs(half), SimTimeNs(HOUR_NS - 1)), 0);
}

#[test]
fn the_whole_refinery_is_one_unit_for_as_many_hours_as_its_crude_makes() {
    let works = &*WORKS;
    let hour = works.usual();
    let refinery = Refinery::new(works, hour.clone());
    let feeds = |hours| -> Vec<_> {
        let each = hour.comes.iter();
        each.map(|(_, stream)| works.times(stream, hours).unwrap())
            .collect()
    };
    let run = |feeds: &[_], hours| {
        refinery.evaluate_interval(at(0), at(hours), works.layout(), feeds, &[])
    };
    let ten = run(&feeds(10), 10).unwrap();
    assert_eq!(ten.heat_into_unit_j, 10 * hour.heat_j);
    for (made, (name, each)) in ten.outlets.iter().zip(&hour.leaves) {
        assert_eq!(*made, works.times(each, 10).unwrap(), "{name}");
    }
    assert!(matches!(
        refinery.molecular_model(&ten),
        MolecularModel::AttributedReactions { .. }
    ));
    assert!(ten.reaction_extents.iter().any(|(_, extent)| extent.0 != 0));

    // Ten hours of crude take ten hours.
    let too_fast = HourError::TooFast { hours: 10, most: 9 };
    assert_eq!(run(&feeds(10), 9).unwrap_err(), too_fast);
    let mut wrong = feeds(10);
    wrong[1] = works.times(&hour.comes[1].1, 9).unwrap();
    let name = hour.comes[1].0;
    assert_eq!(run(&wrong, 10).unwrap_err(), HourError::Inlet(name));
    let nothing = run(&feeds(0), 10).unwrap();
    assert!(
        nothing
            .outlets
            .iter()
            .all(|stream| stream.inventory.rows().is_empty())
    );
}

#[test]
fn less_diesel_makes_more_heavy_oil_and_too_little_or_too_much_is_refused() {
    let works = &*WORKS;
    let (usual, less) = (works.usual(), works.at(LESS_DIESEL).unwrap());
    let tons = |hour: &month::hours::Hour, name: &str| {
        let stock = STOCKS.iter().position(|stock| stock.name == name);
        makes_fg(works, hour, stock.unwrap()) as f64 / FG_PER_TON as f64
    };
    assert!(tons(&less, "diesel") < tons(&usual, "diesel") - 2.0);
    assert!(tons(&less, "heavy-oil") > tons(&usual, "heavy-oil") + 1.0);
    let crude = |hour: &month::hours::Hour| hour.crude().clone();
    assert_eq!(crude(&less), crude(&usual));
    let told = works.at(TOO_LITTLE).unwrap_err();
    assert_eq!(
        &*told,
        "HYDROTREATER cannot run like this: its gas over oil (Nm3/m3) rises above 184, and its model holds from 156 to 184"
    );
    let told = works.at(TOO_MUCH).unwrap_err();
    assert_eq!(
        &*told,
        "HYDROTREATER cannot run like this: its oil over catalyst (1/h) rises above 2.34, and its model holds from 2.1 to 2.34"
    );
}

/// Sells everything each morning, and changes the diesel every other day.
fn busy(seen: &Morning) -> Vec<Action> {
    let setting = [Setting::USUAL, LESS_DIESEL][seen.day % 2];
    let sell = (1..STOCKS.len()).map(|stock| Action::Sell {
        stock: stock as u8,
        tons: 1_000,
    });
    [Action::Run(setting)].into_iter().chain(sell).collect()
}

#[test]
fn a_month_closes_to_the_last_atom_and_joule_and_plays_the_same_twice() {
    let works = &*WORKS;
    let outside = Outside::new(7, 12);
    let mut game = Game::new(works, outside.clone()).unwrap();
    while game.morning(&mut busy).unwrap() {}
    let played = game.played().unwrap();
    assert_eq!((played.missing, played.missing_j), (0, 0));
    assert_eq!(played.refused, Vec::<String>::new());
    assert_eq!(played.changes, 11);
    assert!(played.hours > 0 && played.hours <= 12 * 24);
    // The world's own books, which know nothing of the plant's list.
    let closes = game.runner.world().unwrap().driver().closes();
    assert_eq!(closes.len(), 12);
    for close in &closes {
        let mass = close.mass();
        let left = mass.exports_fg + mass.sinks_fg + mass.closing_fg;
        assert_eq!(mass.opening_fg + mass.imports_fg, left);
        assert!(mass.exports_fg > 0);
        assert_eq!(close.process_energy().residual_j, 0);
    }
    assert_eq!(play(works, &outside, &mut busy).unwrap(), played);
    let other = play(works, &Outside::new(8, 12), &mut busy).unwrap();
    assert_ne!(other.sales, played.sales);
}

#[test]
fn a_month_that_is_restored_halfway_ends_the_same() {
    let mut game = Game::new(&WORKS, Outside::new(5, 8)).unwrap();
    for _ in 0..4 {
        assert!(game.morning(&mut busy).unwrap());
    }
    let halfway = game.runner.snapshot();
    let mut ends = [0, 1].map(|_| {
        game.runner.restore(&halfway);
        while game.morning(&mut busy).unwrap() {}
        game.played().unwrap()
    });
    assert_eq!((ends[0].missing, ends[0].changes), (0, 7));
    let [first, second] = &mut ends;
    assert_eq!(first, second);
    assert_eq!(
        *first,
        play(&WORKS, &Outside::new(5, 8), &mut busy).unwrap()
    );
}

/// Five days in which nobody moves, with a ship on the fourth. Each step gets too little work first, then a little more until it fits.
#[test]
fn a_stop_for_want_of_work_leaves_the_books_right() {
    let outside = Outside::new(1, 5);
    let mut runner = plant::runner(&WORKS, outside);
    runner
        .open(&plant::season(), forl_gym_contract::BranchId(0))
        .unwrap();
    let mut stops = 0;
    for _ in 0..=5 {
        for units in 0.. {
            let units = WorkUnits(units);
            let step = runner.advance_to_next_wake(&WorkBudget { units });
            let world = runner.world().unwrap();
            let host = world.driver();
            assert_eq!(
                plant::missing(host.plant(), host.control(), world.state()),
                0
            );
            assert_eq!(missing_j(world.state()), 0);
            match step {
                Ok(_) => break,
                Err(refusal) => assert_eq!(refusal.code().value(), 903),
            }
            stops += 1;
        }
        let ports = runner.ports().unwrap();
        assert_eq!(ports.len(), 1);
        runner.answer(ports).unwrap();
    }
    assert!(stops >= 6, "{stops} stops");
    let landed = &runner.world().unwrap().driver().plant().landed;
    assert_eq!(landed.values().count(), 1);
}

#[test]
fn full_tanks_and_empty_ones_stop_the_refinery() {
    let works = &*WORKS;
    // Nobody sells. Each tank began with two days' make and holds five days'.
    let Played { hours, sales, .. } = play_as(works, &quiet(6), Manager::Idle).unwrap();
    assert_eq!((hours, sales), (ROOM_HOURS - 48, 0));
    // No ship comes, and everything is sold.
    let played = play_as(works, &quiet(8), Manager::Usual).unwrap();
    assert_eq!(played.hours, SHIP_HOURS);
    assert_eq!(played.missing, 0);
    // At the prices of a middling month nobody earns by keeping a stock.
    let made: i128 = (1..STOCKS.len())
        .map(|stock| {
            let hour = makes_fg(works, &works.usual(), stock) as i128;
            hour * i128::from(STOCKS[stock].dollars * 100) * i128::from(SHIP_HOURS)
        })
        .sum();
    let crude = works.mass_fg(&works.usual().crude().inventory) as i128;
    let used = crude * i128::from(STOCKS[CRUDE].dollars * 100) * i128::from(SHIP_HOURS);
    let difference = played.earned() - (made - used) / FG_PER_TON;
    assert!(difference.abs() <= 3, "{difference} cents");
}

#[test]
fn a_manager_is_told_why_the_refinery_or_the_jetty_refuses() {
    let works = &*WORKS;
    let mut asks = |seen: &Morning| match seen.day {
        0 => vec![Action::Run(TOO_LITTLE)],
        1 => vec![Action::Sell {
            stock: 4,
            tons: 100_000,
        }],
        2 => vec![Action::Run(Setting::new(1000, 100, 1000))],
        _ => Vec::new(),
    };
    let played = play(works, &quiet(4), &mut asks).unwrap();
    let [physics, jetty, bounds] = &played.refused[..] else {
        panic!("{:?}", played.refused)
    };
    assert!(physics.contains("gas over oil"), "{physics}");
    assert!(
        jetty.contains("the jetty loads at most") && jetty.contains("diesel"),
        "{jetty}"
    );
    assert!(bounds.contains("from 800 to 1200"), "{bounds}");
    // A refused setting changes nothing.
    assert_eq!(played.changes, 0);
}

/// What a program at the other end of the pipes reads and writes.
#[test]
fn a_player_from_outside_asks_first_and_hears_the_refusal() {
    let works = &*WORKS;
    let words = "try 1000/800/1000
try 1000/950/1000
run 1000/1000/1000
run 1000/950/1000
sell diesel 400
sell diesel 600
sell diesel 99999
sell diesel 5.5
sell wine 3
done
done
";
    let mut heard = Vec::new();
    let played = play_outside(works, &quiet(3), words.as_bytes(), &mut heard).unwrap();
    let heard = String::from_utf8(heard).unwrap();
    let lines: Vec<_> = heard.lines().collect();
    assert!(
        lines[0].starts_with("{\"usual_hour_tons\":{\"crude\":63"),
        "{heard}"
    );
    assert!(
        lines[1].starts_with("{\"day\":0,\"tank_tons\":{\"crude\":76"),
        "{heard}"
    );
    assert!(lines[2].contains("gas over oil"), "{heard}");
    assert!(lines[3].contains("\"tons_an_hour\":{\"lpg\":"), "{heard}");
    // Of two settings the last one counts, and two sales of a product add up. What goes beyond the jetty does not.
    assert_eq!(lines[5], lines[3]);
    assert_eq!(lines[6], "{\"sells\":{\"diesel\":400}}");
    assert_eq!(lines[7], "{\"sells\":{\"diesel\":1000}}");
    assert!(lines[8].contains("the jetty loads at most"), "{heard}");
    assert!(lines[9].contains("whole tons"), "{heard}");
    assert!(lines[10].contains("no product is called wine"), "{heard}");
    assert!(
        lines[11].starts_with("{\"day\":1,")
            && lines[11].ends_with("\"hours_run\":24,\"refused\":[]}"),
        "{heard}"
    );
    // On the third morning it said nothing more.
    assert_eq!(lines.len(), 13);
    // Nobody sells the coker's naphtha, and less diesel makes more of it. Its tank began with two days' make of the usual hour and holds five.
    let naphtha = STOCKS
        .iter()
        .position(|stock| stock.name == "coker-naphtha")
        .unwrap();
    let room = makes_fg(works, &works.usual(), naphtha) * u128::from(ROOM_HOURS - 48);
    let hours = room / makes_fg(works, &works.at(LESS_DIESEL).unwrap(), naphtha);
    assert_eq!(hours, 70);
    assert_eq!((played.hours, played.changes, played.missing), (70, 0, 0));
    // A load is measured in milligrams, so the sum may lack a cent.
    let sales = 1000 * i128::from(STOCKS[4].dollars * 100);
    assert!((played.sales - sales).abs() <= 1, "{}", played.sales);
}

/// Every line that the help shows is understood.
#[test]
fn the_help_shows_commands_that_work() {
    let shown = help();
    let words: String = shown
        .lines()
        .filter_map(|line| line.strip_prefix("  "))
        .map(|line| line.split("   ").next().unwrap().trim_end().to_owned() + "\n")
        .collect();
    assert_eq!(words.lines().count(), 4, "{words}");
    let mut heard = Vec::new();
    play_outside(&WORKS, &quiet(1), words.as_bytes(), &mut heard).unwrap();
    let heard = String::from_utf8(heard).unwrap();
    // The opening, the morning and three answers.
    assert_eq!(heard.lines().count(), 5, "{heard}");
    assert!(!heard.contains("error"), "{heard}");
}

#[test]
fn the_same_seed_brings_the_same_ships_and_prices() {
    let [a, b] = [Outside::new(3, 30), Outside::new(3, 30)];
    assert_eq!((&a.prices, &a.late), (&b.prices, &b.late));
    assert_eq!((a.prices.len(), a.late.len()), (31, 6));
    for prices in &a.prices {
        for (cents, stock) in prices.iter().zip(&STOCKS) {
            let middling = stock.dollars * 100;
            assert!(*cents > middling / 2 && *cents < middling * 3 / 2);
        }
    }
    assert_eq!(DAY_NS, 24 * HOUR_NS);
    assert_eq!(plant::tank(0).as_str(), "refinery-month/TK-1");
}
