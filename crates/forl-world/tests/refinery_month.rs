//! The month at the refinery from crude: an agent sets the crude tower and sells from the tanks, and every atom and joule of the whole refinery is
//! accounted for. The settings that are settled here are shared by all tests.
#[allow(dead_code)]
#[path = "../examples/refinery_month.rs"]
mod month;

use forl_balance::IntegerApportioner;
use forl_baselines::terms::Site;
use forl_emissions::{ComponentKind, MaterialAmount, Pollutant};
use forl_flowsheet::network::{
    ComponentIx, FlowEnthalpyPort, MolecularModel, ProcessStream, RecipientWeight, SimTimeNs,
    StreamInventory, TotalEnthalpy, UnitKernel, WorkUnits,
};
use forl_flowsheet::slate::bid::{Choice, Terms, price_bounds, rank};
use forl_gym_contract::{WorkBudget, WorldRunner};
use forl_ledger::{Account, Balance};
use forl_plan::{Arithmetic, Q};
use forl_qty::CustodyStatus;
use forl_rulebook::rfs::Use;
use forl_tankage::{LedgerMovementEvent, NodeRef};
use forl_types::Digest32;
use month::ahead::{Ceiling, Heat, Planner, Watch, finest, suited};
use month::air;
use month::cargo::{self, MISSES};
use month::casts;
use month::certify;
use month::closes::{self, apart, cents, expected};
use month::crude::{PARTS, Parcel, Planned, Unpriced, Way, Weeks, card};
use month::entrant::{self, Beside, Set, enter, student};
use month::foils;
use month::history;
use month::hours::{
    HOUR_NS, Hour, HourError, OPENS_AT, Refinery, SULFUR_PPM, Setting, Works, hours_between,
};
use month::hunt::{self, Hunt, shrunk, wrong};
use month::ledger;
use month::luck::Luck;
use month::managers::{Game, Manager, Morning, Played, missing_j, play, play_as};
use month::marks::{Counts, goes_on, left, runs_out};
use month::orders::{Gauge, Orders, Rest, Rule, Slept, Word};
use month::outside::{self, help, play_outside, sleep_outside};
use month::plant::{
    self, Action, CRUDE, CRUDE_ROOM_HOURS, DAY_NS, Dice, FG_PER_TON, Landed, Outside, ROOM_HOURS,
    SHIP_HOURS, SHIPS, STOCKS, Size, jetty_fg, makes_fg, room_fg,
};
use month::proof;
use month::rins::{self, Made};
use month::site::{self, own_gas};
use month::tanks;
use month::tickets;
use month::truth::{CATALYSTS, Hidden};
use month::wakes;
use month::wide;
use std::collections::BTreeSet;
use std::sync::LazyLock;
use std::time::Duration;

const LESS_DIESEL: Setting = Setting::new(1000, 950, 1000);
/// The hydrotreater gets too little oil for its gas.
const TOO_LITTLE: Setting = Setting::new(1000, 800, 1000);
/// And here more oil than its catalyst was ever tried with.
const TOO_MUCH: Setting = Setting::new(1000, 1060, 1000);

/// What the planner may run here.
const MENU: [Setting; 2] = [Setting::USUAL, LESS_DIESEL];

static WORKS: LazyLock<Works> = LazyLock::new(|| {
    let works = Works::new().unwrap();
    let colder = Setting::USUAL.heated(OPENS_AT);
    works.prepare(&[Setting::USUAL, LESS_DIESEL, TOO_LITTLE, TOO_MUCH, colder]);
    works
});

/// The same refinery with the weakest of the nine catalysts.
static WEAK: LazyLock<Works> = LazyLock::new(|| {
    let works = WORKS.with_catalyst(0.75);
    let inlets = [OPENS_AT, 0, 9, 10].map(|inlet| Setting::USUAL.heated(inlet));
    works.prepare(&inlets);
    works
});

fn at(hours: i64) -> SimTimeNs {
    SimTimeNs(hours * HOUR_NS)
}

fn quiet(days: usize) -> Outside {
    let prices = STOCKS.each_ref().map(|stock| stock.dollars * 100);
    Outside {
        prices: vec![prices; days + 1],
        foreseen: vec![prices; days + 1],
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

/// The month multiplies an hour by doubling it. That is the hour added up as often, whatever its streams hold.
#[test]
fn many_hours_are_one_hour_added_up_as_often() {
    let hour = WORKS.usual();
    for (name, stream) in hour.comes.iter().chain(&hour.leaves) {
        for hours in [0, 1, 2, 3, 7, 24, 60, 119] {
            let copies = vec![stream.inventory.clone(); hours];
            let added = StreamInventory::mix(WORKS.layout(), &copies).unwrap();
            let times = WORKS.times(stream, hours as u32).unwrap();
            assert_eq!(times.inventory, added, "{hours} hours of {name}");
        }
    }
}

/// `crude_refinery` settles its hour as its own program does, and the month's usual hour has each of its streams, to the last quantum and joule.
#[test]
fn the_usual_hour_is_the_example_s_own() {
    let (works, hour) = (&*WORKS, WORKS.usual());
    let whole = site::run(&works.basis).unwrap();
    let parted = site::parted(&works.basis, &whole);
    let own = own_gas::run(&works.basis, &whole, &parted).unwrap();
    let mut leaves = whole.leaves();
    // What the refinery burns itself.
    leaves.retain(|product| own_gas::GASES.iter().all(|gas| gas.1 != product.0));
    leaves.extend(own.leaves());
    let mut comes = whole.comes();
    comes.extend(own.comes());
    for (example, month) in [(comes, &hour.comes), (leaves, &hour.leaves)] {
        assert!(example.len() > 1);
        let month = month.iter().map(|(name, stream)| (*name, stream));
        assert!(example.into_iter().eq(month));
    }
    assert_eq!(i128::from(hour.heat_j), whole.heat_j() + own.heat_j());
}

/// A text of kept hours with the digest at its end made again.
fn signed(text: &str) -> String {
    let end = text.rfind("digest\t").unwrap();
    let digest = Digest32::of("forl.refinery-month.hours.v1", &text.as_bytes()[..end]);
    format!("{}digest\t{digest}\n", &text[..end])
}

/// Whoever has the settled hours in a text plays the same month, and a digit that is not theirs is found.
#[test]
fn a_month_from_kept_hours_is_the_same_month() {
    let text = WORKS.keep().unwrap();
    let kept = Works::kept(&text).unwrap();
    assert_eq!(kept.keep().unwrap(), text);
    let outside = Outside::new(2, 8);
    let [here, there] = [&*WORKS, &kept].map(|works| {
        let mut heard = Vec::new();
        let words = "try 1000/800/1000\nrun 1000/950/1000\nsell diesel 900\ndone\n".as_bytes();
        let played = play_outside(works, works, &outside, words, &mut heard).unwrap();
        (played.world, played.earned(), heard)
    });
    assert_eq!(here, there);

    // It settles nothing, and it says so.
    let why = kept.at(Setting::new(1000, 990, 1000)).unwrap_err();
    assert!(why.contains("beforehand. There are "), "{why}");
    assert!(why.contains("1000/950/1000"), "{why}");
    assert!(!why.contains("1000/800/1000"), "no use to know of: {why}");
    let usual = text
        .lines()
        .find(|line| line.starts_with("1000/1000/1000\t"));
    let usual = usual.unwrap();
    let last = usual.rsplit(',').next().unwrap();
    let changed = format!(
        "{}{}",
        usual.strip_suffix(last).unwrap(),
        1 + last.parse::<i64>().unwrap()
    );
    let refused = |text: &str| Works::kept(text).err().unwrap();
    // Whoever changes something and signs the text again still has the hour's own digest against him.
    assert_eq!(signed(&text), text);
    let why = refused(&signed(&text.replace(usual, &changed)));
    assert!(why.contains("the hour is not the one"), "{why}");
    let twice = text.replace(usual, &format!("{usual}\n{usual}"));
    let why = refused(&signed(&twice));
    assert!(why.contains("1000/1000/1000 stands there twice"), "{why}");
    let why = refused(&signed(&text.replace(&format!("{usual}\n"), "")));
    assert!(why.contains("the usual hour is missing"), "{why}");
}

/// One character for another anywhere in the text, or an end that is cut off: the text is refused, also where no hour's own digest looks, as in the reason of
/// a refusal and in the side of a stream.
#[test]
fn a_changed_character_of_kept_hours_is_found() {
    assert!(WORKS.at(TOO_LITTLE).is_err());
    let text = WORKS.keep().unwrap();
    let refusal = text.find("\trefused\t").unwrap() + 12;
    let side = text.find("\tcomes|").unwrap() + 1;
    let spread = (0..text.len()).step_by(text.len() / 200);
    for at in spread.chain([refusal, side, text.len() - 2]) {
        let mut bytes = text.clone().into_bytes();
        bytes[at] = if bytes[at] == b'7' { b'8' } else { b'7' };
        let changed = String::from_utf8(bytes).unwrap();
        assert!(Works::kept(&changed).is_err(), "byte {at}");
        assert!(Works::kept(&text[..at]).is_err(), "cut at {at}");
    }
    let moved = text.replacen("\tcomes|", "\tleaves|", 1);
    assert!(Works::kept(&moved).is_err());
}

/// The battery's name says which settings a program can run, so it is another one at a refinery that knows only kept hours.
#[test]
fn a_battery_from_kept_hours_has_its_own_name() {
    // This settles the whole menu, and the text has it afterwards.
    let settled = entered(7, &["true"]);
    let text = WORKS.keep().unwrap();
    let kept = Works::kept(&text).unwrap();
    let set = Set {
        sealed: false,
        months: 2,
        days: 2,
        secret: 7,
        patience: Duration::from_secs(120),
    };
    let mut lines = Vec::new();
    let mut say = |line: &str| {
        lines.push(line.to_owned());
        Ok(())
    };
    enter(&kept, set, &["true".into()], &mut say).unwrap();
    assert_ne!(behind(&lines[0], "design"), behind(&settled[0], "design"));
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
        "HYDROTREATER cannot run like this: its oil over catalyst (1/h) falls below 2.1, and its model holds from 2.1 to 2.34"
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
    let Played { hours, sales, .. } = play_as(works, works, &quiet(6), Manager::Idle).unwrap();
    assert_eq!((hours, sales), (ROOM_HOURS - 48, 0));
    // No ship comes, and everything is sold.
    let played = play_as(works, works, &quiet(8), Manager::Usual).unwrap();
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
    assert!(physics.contains("oil over catalyst"), "{physics}");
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
    let played = play_outside(works, works, &quiet(3), words.as_bytes(), &mut heard).unwrap();
    let heard = String::from_utf8(heard).unwrap();
    let lines: Vec<_> = heard.lines().collect();
    assert!(
        lines[0].starts_with("{\"days\":3,\"usual_hour_tons\":{\"crude\":63"),
        "{heard}"
    );
    assert!(
        lines[1].starts_with("{\"day\":0,\"tank_tons\":{\"crude\":76"),
        "{heard}"
    );
    assert!(lines[2].contains("oil over catalyst"), "{heard}");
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
            && lines[11].ends_with(
                "\"hours_run\":24,\"set\":\"1000/950/1000\",\"diesel_sulfur_ppm\":1787,\"refused\":[]}"
            ),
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
    play_outside(&WORKS, &WORKS, &quiet(1), words.as_bytes(), &mut heard).unwrap();
    let heard = String::from_utf8(heard).unwrap();
    // The opening, the morning and three answers.
    assert_eq!(heard.lines().count(), 5, "{heard}");
    assert!(!heard.contains("error"), "{heard}");
}

/// A program in a set hears of no result, no commitment and, in an open set, of no hidden catalyst.
#[test]
fn a_program_in_a_set_is_told_the_rules_of_its_own_month() {
    let (rules, ends) = (outside::rules(), "At the end one line says what you earned");
    assert!(help().starts_with(&rules) && help().contains(ends));
    for sealed in [false, true] {
        let told = entrant::rules(sealed);
        assert!(told.starts_with(&rules) && told.contains("told when the whole set is over"));
        assert!(!told.contains(ends) && !told.contains("commitment"));
        assert_eq!(told.contains("try answers from the book"), sealed);
    }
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

/// A month whose ships and prices the planner does not know ahead, with every manager's play under one ceiling.
#[test]
fn every_play_is_a_point_under_the_ceiling() {
    let works = &*WORKS;
    let outside = Outside::new(7, 12);
    let ceiling = Ceiling::new(works, &MENU, &outside).unwrap();
    let mut planner = Planner::new(works, &MENU, 12);
    let planned = play(works, &outside, &mut |seen| planner.acts(seen)).unwrap();
    assert_eq!((planner.unplanned, planned.missing), (0, 0));
    assert_eq!(planned.refused, Vec::<String>::new());
    let usual = play_as(works, works, &outside, Manager::Usual).unwrap();
    let idle = play_as(works, works, &outside, Manager::Idle).unwrap();
    let changing = play(works, &outside, &mut busy).unwrap();
    assert!(idle.earned() < usual.earned());
    assert!(usual.earned() < planned.earned());
    let mut planner = Planner::new(works, &MENU, 12).knowing(&outside);
    let knowing = play(works, &outside, &mut |seen| planner.acts(seen)).unwrap();
    assert!(planned.earned() < knowing.earned());
    let mut ceilings = Vec::new();
    for played in [&idle, &changing, &usual, &planned, &knowing] {
        // The checker has put the whole month into the problem's rows, and none is broken.
        let bounded = ceiling.over(played).unwrap();
        // Rounded up yields and stocks are worth a few thousand dollars in the manager's favour.
        let above = bounded.counted - played.earned();
        assert!((0..500_000).contains(&above), "{above} cents");
        assert!(bounded.counted <= bounded.most);
        ceilings.push(bounded.most);
    }
    ceilings.dedup();
    assert_eq!(ceilings.len(), 1);
    // The planner knows no price ahead, so it stays below. Whoever knows them all comes within a twentieth: the ceiling is no idle one.
    let share = |played: &Played| played.earned() as f64 / ceilings[0] as f64;
    println!("shares {} {}", share(&planned), share(&knowing));
    assert!(share(&planned) > 0.5);
    assert!(share(&knowing) > 0.95 && share(&knowing) < 1.0);
}

/// A play that did not happen: one ton more than the tank had, an hour too many in a day, a ship that was not paid for.
#[test]
fn a_play_that_cannot_be_is_no_point_of_the_problem() {
    let works = &*WORKS;
    let outside = Outside::new(7, 12);
    let ceiling = Ceiling::new(works, &MENU, &outside).unwrap();
    let played = play_as(works, works, &outside, Manager::Usual).unwrap();
    assert!(ceiling.over(&played).is_ok());
    let mut more = played.clone();
    more.sold[0].mass_fg += FG_PER_TON as u128;
    let mut longer = played.clone();
    longer.ran[0].hours += 1;
    longer.ran[0].of += 1;
    let mut dearer = played.clone();
    dearer.landed[0].1 -= 1;
    for (what, wrong) in [("sold", more), ("ran", longer), ("landed", dearer)] {
        let why = ceiling.over(&wrong).err().expect(what);
        let broken = ["RowViolation", "OutsideBox"].map(|rule| why.starts_with(rule));
        assert!(broken.contains(&true), "{what}: {why}");
    }
    // Books that claim a dollar more than the month brought.
    let mut richer = played.clone();
    richer.sales += 500_000;
    let why = ceiling.over(&richer).err().expect("too rich");
    assert!(why.starts_with("counted"), "{why}");
}

#[test]
fn the_planner_learns_how_prices_drift_back() {
    // Each day a price keeps 15 parts in 16 of its distance from the usual one, and a new step is added.
    let left = WORKS.terms().left;
    assert!((900..960).contains(&left), "{left}");
}

/// The ceiling says "nobody", so nobody may find a month that its problem has no place for. Players who throw dice sell too much, too little, twice
/// or nothing, ask for what the refinery cannot run, let tanks fill up and keep crude waiting on its ship.
#[test]
fn players_with_dice_find_no_play_without_a_place_under_the_ceiling() {
    let works = &*WORKS;
    let (mut waited, mut stood, mut refused) = (0, 0, 0);
    for month in 1..=4 {
        let outside = Outside::new(month, 20);
        let ceiling = Ceiling::new(works, &MENU, &outside).unwrap();
        for player in 0..6 {
            let mut dice = Dice(1000 * month + player);
            // Out of 8 mornings, on how many it cares to sell a product.
            let eager: [i64; STOCKS.len()] = std::array::from_fn(|_| dice.below(9));
            let played = play(works, &outside, &mut |_| {
                let mut moves = Vec::new();
                if dice.below(3) == 0 {
                    let setting = [Setting::USUAL, LESS_DIESEL, TOO_LITTLE][dice.below(3) as usize];
                    moves.push(Action::Run(setting));
                }
                for (stock, eager) in eager.into_iter().enumerate().skip(1) {
                    for _ in 0..2 {
                        if dice.below(8) < eager {
                            let most = plant::jetty_fg(works, stock) / FG_PER_TON as u128;
                            let tons = dice.below(most as u64 * 5 / 4) as u32;
                            moves.push(Action::Sell {
                                stock: stock as u8,
                                tons,
                            });
                        }
                    }
                }
                moves
            })
            .unwrap();
            assert_eq!((played.missing, played.missing_j), (0, 0));
            let bounded = ceiling.over(&played);
            let bounded =
                bounded.unwrap_or_else(|why| panic!("month {month}, player {player}: {why}"));
            let above = bounded.counted - played.earned();
            assert!((0..500_000).contains(&above), "{above} cents");
            assert!(bounded.counted <= bounded.most);
            waited += played
                .landed
                .iter()
                .filter(|ship| ship.1 < SHIP_HOURS)
                .count();
            stood += played.ran.iter().filter(|ran| ran.hours < ran.of).count();
            refused += played.refused.len();
        }
    }
    // Otherwise the dice never came to the corners.
    assert!(
        waited > 0 && stood > 0 && refused > 0,
        "{waited} {stood} {refused}"
    );
}

/// Bandar Abbas's nine printed runs, worked out by a program that shares nothing with FORL but the printed numbers (`evidence/RC-37/bandar.py`).
#[test]
fn the_nine_catalysts_are_those_of_the_printed_runs() {
    let apart = [1.0, 1.39, 1.35, 0.75, 0.79, 1.46, 1.19, 1.34, 1.33];
    for (here, there) in CATALYSTS.iter().zip(apart) {
        assert!((here - there).abs() < 0.0051, "{here} and {there}");
    }
}

#[test]
fn a_secret_brings_back_its_catalyst_and_its_commitment() {
    let one = |secret| {
        let hidden = Hidden::new(secret);
        (hidden.activity().to_bits(), hidden.commitment())
    };
    let all: Vec<_> = (0..200).map(one).collect();
    assert_eq!(one(7), all[7]);
    let count = |mut seen: Vec<u64>| {
        seen.sort_unstable();
        seen.dedup();
        seen.len()
    };
    assert_eq!(
        count(all.iter().map(|(catalyst, _)| *catalyst).collect()),
        9
    );
    // Two worlds with the same catalyst do not show it.
    let first = |digest: &forl_flowsheet::network::Digest32| {
        u64::from_le_bytes(digest.as_bytes()[..8].try_into().unwrap())
    };
    assert_eq!(
        count(all.iter().map(|(_, seal)| first(seal)).collect()),
        200
    );
}

#[test]
fn heat_wears_the_catalyst_and_cold_spares_it() {
    let each: Vec<_> = (-12..=12).map(plant::wear_cents).collect();
    assert!(each.windows(2).all(|pair| pair[0] < pair[1]));
    assert_eq!(plant::wear_cents(0), 0);
    // A charge of 1.3 million dollars lasts 27 months at the usual heat, which is 65 dollars an hour, and nobody saves more than that.
    assert!((-6500..-5900).contains(&each[0]), "{}", each[0]);
    // Fourteen degrees Fahrenheit hotter it ages 5.6 / 1.1 times as fast.
    assert!((26_000..29_000).contains(&plant::wear_cents(8)));
}

/// The planner that takes the book's catalyst for the real one makes diesel that nobody buys as diesel, all month. The one that reads the lab does so
/// for a day.
#[test]
fn a_planner_that_reads_the_lab_finds_the_inlet_of_a_weak_catalyst() {
    let (book, works) = (&*WORKS, &*WEAK);
    let menu = [Setting::USUAL];
    let outside = Outside::new(7, 8);
    let suits = suited(book, works, &menu);
    let ceiling = Ceiling::new(works, &suits, &outside).unwrap();
    let mut full = Vec::new();
    let mut plays = |heat: Option<Heat>| {
        let planner = Planner::new(book, &menu, 8);
        let mut planner = match heat {
            Some(heat) => planner.minding(heat),
            None => planner.told(works),
        };
        let mut game = Game::new(works, outside.clone()).unwrap();
        let mut seen = Vec::new();
        while game
            .morning(&mut |morning| {
                seen.push((morning.set.inlet, morning.sulfur));
                planner.acts(morning)
            })
            .unwrap()
        {}
        assert_eq!(planner.unplanned, 0);
        let played = game.played().unwrap();
        assert_eq!((played.missing, played.missing_j), (0, 0));
        let bounded = ceiling.over(&played).unwrap();
        // The wear is rounded to a thousandth of a cent for a kilogram of crude.
        let above = bounded.counted - played.earned();
        assert!((0..700_000).contains(&above), "{above} cents");
        assert!(bounded.counted <= bounded.most);
        // Whatever ran into the diesel's tank was good enough for it, if it holds any.
        let state = game.runner.world().unwrap().state();
        let diesel = state.farm().tank(&plant::tank(4)).unwrap();
        let tank = forl_flowsheet::network::ProcessStream {
            inventory: diesel.inventory().clone(),
            enthalpy: works.usual().crude().enthalpy,
        };
        let empty = works.mass_fg(diesel.inventory()) == 0;
        assert!(empty || site::sulfur_ppmw(&works.basis, &tank) <= SULFUR_PPM);
        full.push(!empty);
        (played, seen)
    };
    let (believes, seen) = plays(Some(Heat::Book));
    assert_eq!(seen[0], (OPENS_AT, None));
    let ppm = seen[1].1.unwrap();
    assert!((2400..2600).contains(&ppm), "{ppm}");
    assert!(seen[1..].iter().all(|morning| *morning == (0, Some(ppm))));
    let (learns, seen) = plays(Some(Heat::Fits));
    assert_eq!(seen[1], (0, Some(ppm)));
    for (inlet, sulfur) in &seen[2..] {
        assert!((9..=10).contains(inlet), "{inlet}");
        assert!((1800..1950).contains(&sulfur.unwrap()));
    }
    // Without a model: one step up, and the lab likes it.
    let (feels, seen) = plays(Some(Heat::Steps));
    assert_eq!(seen[1], (0, Some(ppm)));
    assert!(seen[2..].iter().all(|(inlet, _)| *inlet == 9), "{seen:?}");
    let (told, seen) = plays(None);
    assert!((9..=10).contains(&seen[1].0));
    // Diesel at 710 dollars a ton and heavy oil at 430: every day costs some 700,000 dollars.
    assert!(learns.earned() > believes.earned() + 300_000_000);
    assert!(feels.earned() > believes.earned() + 300_000_000);
    assert!(told.earned() > learns.earned());
    assert!(told.wear > 0 && believes.wear == 0);
    // The one that believes the book has sold its last diesel.
    assert_eq!(full, [false, true, true, true]);
}

/// It strikes the setting off its menu, and in the end it stays with what runs.
#[test]
fn a_planner_does_not_ask_twice_for_what_was_refused() {
    let works = &*WORKS;
    let mut game = Game::new(works, quiet(12)).unwrap();
    let mut first = None;
    game.morning(&mut |morning| {
        first = Some(morning.clone());
        Vec::new()
    })
    .unwrap();
    let mut morning = first.unwrap();
    for runs in MENU {
        morning.set = runs.heated(OPENS_AT);
        morning.refused.clear();
        asks_until_it_stays(&morning);
    }
}

#[test]
fn a_planner_without_a_model_goes_colder_only_from_what_is_no_good() {
    let works = &*WORKS;
    let mut game = Game::new(works, quiet(12)).unwrap();
    let mut first = None;
    game.morning(&mut |morning| {
        first = Some(morning.clone());
        Vec::new()
    })
    .unwrap();
    let mut morning = first.unwrap();
    morning.set = Setting::USUAL.heated(OPENS_AT);
    // It asked for the usual inlet on the first morning and was refused.
    let goes = |ppm: i128, refused: bool| {
        let mut planner = Planner::new(works, &MENU, 12).minding(Heat::Steps);
        planner.acts(&morning);
        assert_eq!(planner.inlet(), 0);
        let mut second = morning.clone();
        second.sulfur = Some(ppm);
        second
            .refused
            .extend(refused.then(|| String::from("the real refinery refuses")));
        planner.acts(&second);
        planner.inlet()
    };
    assert_eq!(goes(1800, true), OPENS_AT);
    assert_eq!(goes(1600, true), OPENS_AT - 3);
    assert_eq!(goes(2100, true), OPENS_AT - 3);
    assert_eq!(goes(2100, false), OPENS_AT + 9);
    assert_eq!(goes(1800, false), OPENS_AT);
    assert_eq!(goes(1600, false), OPENS_AT - 3);
}

/// Every morning of this kind it asks for something new, always with a plan.
fn asks_until_it_stays(morning: &Morning) {
    let mut morning = morning.clone();
    let mut planner = Planner::new(&WORKS, &MENU, 12);
    let mut refused = Vec::new();
    loop {
        let asked = planner.acts(&morning).iter().find_map(|act| match act {
            Action::Run(setting) => Some(*setting),
            Action::Sell { .. } => None,
        });
        let asked = asked.unwrap();
        assert_eq!(planner.unplanned, 0);
        if asked == morning.set {
            break;
        }
        assert!(MENU.contains(&asked) && !refused.contains(&asked));
        refused.push(asked);
        morning.refused = vec!["the real refinery refuses".into()];
    }
    assert!(!refused.is_empty());
}

/// A player from outside a sealed month asks the book and hears nothing of the real refinery before the first diesel has been made.
#[test]
fn a_player_of_a_sealed_month_hears_the_book_until_the_lab_speaks() {
    let (book, weak) = (&*WORKS, &*WEAK);
    let strong = book.with_catalyst(1.46);
    let words = "try 1000/1000/1000\nrun 1000/1000/1000\nrun 1000/1000/1000+13\ntry 1000/1000/1000+x\nsell diesel 100\ndone\n";
    let [weak, strong] = [weak, &strong].map(|works| {
        let mut heard = Vec::new();
        let played = play_outside(book, works, &quiet(2), words.as_bytes(), &mut heard).unwrap();
        (played, String::from_utf8(heard).unwrap())
    });
    let lines = |heard: &str| heard.lines().map(str::to_owned).collect::<Vec<_>>();
    let [first, second] = [&weak.1, &strong.1].map(|heard| lines(heard));
    assert_eq!(first[..7], second[..7]);
    assert!(
        first[1].contains("\"set\":\"1000/1000/1000-7\",\"diesel_sulfur_ppm\":null"),
        "{}",
        first[1]
    );
    assert!(
        first[2].contains("\"diesel_sulfur_ppm\":1860"),
        "{}",
        first[2]
    );
    assert_eq!(first[3], "{\"runs\":\"1000/1000/1000\"}");
    assert!(first[4].contains("11 K hotter"), "{}", first[4]);
    assert!(first[5].contains("whole kelvins"), "{}", first[5]);
    // Both did as they were told, and the lab tells them apart.
    let sulfur = [&first[7], &second[7]].map(|line| {
        assert!(line.contains("\"set\":\"1000/1000/1000\""), "{line}");
        assert!(line.ends_with("\"refused\":[]}"), "{line}");
        behind(line, "diesel_sulfur_ppm").parse::<u32>().unwrap()
    });
    assert!(sulfur[0] > 2_000 && sulfur[1] < 1_500, "{sulfur:?}");
    // The weak one's diesel fills the heavy oil's tank, and the refinery stands.
    assert_eq!((strong.0.hours, weak.0.hours), (48, 41));
}

/// What a set of two months of two days says, line by line.
fn entered(secret: u64, program: &[&str]) -> Vec<String> {
    entered_within(Duration::from_secs(120), secret, program)
}

/// The same, if the program has only so long for a month.
fn entered_within(patience: Duration, secret: u64, program: &[&str]) -> Vec<String> {
    let set = Set {
        sealed: false,
        months: 2,
        days: 2,
        secret,
        patience,
    };
    let command: Vec<_> = program.iter().map(|word| word.to_string()).collect();
    let mut lines = Vec::new();
    enter(&WORKS, set, &command, &mut |line| {
        lines.push(line.to_owned());
        Ok(())
    })
    .unwrap();
    lines
}

/// The words behind a name in a line of the result, up to the next comma or the end.
fn behind<'a>(line: &'a str, name: &str) -> &'a str {
    let from = line.find(&format!("\"{name}\":")).expect(name) + name.len() + 3;
    line[from..].split([',', '}']).next().unwrap()
}

/// Which months say that the program was gone, and why.
fn gone(lines: &[String]) -> Vec<&str> {
    let gone = lines
        .iter()
        .filter_map(|line| line.split("\"gone\":\"").nth(1));
    gone.map(|why| why.trim_end_matches("\"}")).collect()
}

/// A program that stands still, one that talks and never listens, and one whose line has no end: each is stopped when its time is over, and its months
/// count like those of one that dies at once.
#[test]
fn nobody_holds_the_game_up() {
    let programs: [&[&str]; 3] = [&["sleep", "300"], &["yes"], &["cat", "/dev/zero"]];
    let dead = entered(7, &["true"]);
    std::thread::scope(|scope| {
        for program in programs {
            let dead = &dead;
            scope.spawn(move || {
                let lines = entered_within(Duration::from_millis(700), 7, program);
                let late = "no more lines on day 0: its time was over";
                assert_eq!(gone(&lines), [late; 2], "{program:?}");
                // Only the name of the battery differs, because it holds the time, and with it the months.
                assert_eq!(lines.len(), dead.len());
                assert_ne!(behind(&lines[0], "design"), behind(&dead[0], "design"));
            });
        }
    });
}

/// It is told if the program leaves on the last morning, or closes only its mouth. Whoever has answered every morning beforehand has played its month.
#[test]
fn every_early_end_is_told() {
    let script = |words: &str| entered(7, &["sh", "-c", words]);
    let last = script("read -r a; read -r b; echo done; exit 3");
    assert_eq!(gone(&last), ["no more lines on day 1: exit status: 3"; 2]);
    let mute = script("exec >&-; while read -r line; do :; done");
    assert_eq!(gone(&mute), ["no more lines on day 0: exit status: 0"; 2]);
    assert!(gone(&script("echo done; echo done")).is_empty());
}

/// Bytes that are no text and lines without measure get an answer, and the next line is read as if nothing had been.
#[test]
fn a_line_that_is_no_line_is_answered() {
    let mut words = b"\xff\xfe\n".to_vec();
    words.extend([b'x'; 100_000]);
    words.extend(b"\nsell diesel 400\ndone\n");
    let mut heard = Vec::new();
    play_outside(&WORKS, &WORKS, &quiet(1), &words[..], &mut heard).unwrap();
    let heard = String::from_utf8(heard).unwrap();
    let answers: Vec<_> = heard.lines().skip(2).collect();
    let bad = "{\"error\":\"a line is text of at most 200 bytes\"}";
    assert_eq!(answers, [bad, bad, "{\"sells\":{\"diesel\":400}}"]);
}

/// A program that dies on the first morning, and one that lives and never moves, both leave what the idle manager leaves. Nobody gets rid of a bad month
/// by leaving it.
#[test]
fn a_program_that_dies_has_played_its_months() {
    let dead = entered(7, &["true"]);
    let lives = "while read -r line; do case \"$line\" in *'\"day\"'*) echo done;; esac; done";
    let still = entered(7, &["sh", "-c", lives]);
    assert_eq!(gone(&dead), ["no more lines on day 0: exit status: 0"; 2]);
    assert_eq!(dead.len() - 2, still.len());
    let rest = dead.iter().filter(|line| !line.contains("\"gone\""));
    assert!(rest.eq(&still), "{dead:?} {still:?}");
    let seeds = still.last().unwrap();
    let seeds = seeds
        .split("\"seeds\":[")
        .nth(1)
        .unwrap()
        .trim_end_matches("]}");
    let mut months = seeds
        .split(',')
        .map(|seed| seed.trim_matches('"').parse::<u64>());
    for (k, seed) in (1..=2).zip(&mut months) {
        let idle = play_as(
            &WORKS,
            &WORKS,
            &Outside::new(seed.unwrap(), 2),
            Manager::Idle,
        );
        let earned = (idle.unwrap().earned() / 100).to_string();
        assert_eq!(behind(&still[k], "earned_usd"), earned);
    }
    let idle = still
        .iter()
        .find(|line| line.contains("\"beside\":\"idle\""))
        .unwrap();
    assert!(
        idle.ends_with(
            "\"more_usd\":0,\"give_or_take_usd\":0,\"could_tell_usd\":0,\"says\":\"cannot tell\"}"
        ),
        "{idle}"
    );
    let declared: Vec<_> = still
        .iter()
        .filter(|line| line.contains("\"declared\":true"))
        .collect();
    assert_eq!(declared.len(), 1);
    assert!(declared[0].contains("\"beside\":\"plans ahead\""));
}

/// The battery is named before the program plays, by the rules, the months and what the rivals earned: another secret is another battery of one design.
#[test]
fn a_battery_is_named_before_anybody_plays_it() {
    let [first, other] = [7, 8].map(|secret| entered(secret, &["true"]));
    let again = entered(
        7,
        &[
            "sh",
            "-c",
            "echo run 1200/950/1000; echo done; echo sell diesel 900; echo done",
        ],
    );
    assert_eq!(first[0], again[0]);
    assert_ne!(
        behind(&first[1], "earned_usd"),
        behind(&again[1], "earned_usd")
    );
    assert_eq!(behind(&first[0], "design"), behind(&other[0], "design"));
    assert_ne!(behind(&first[0], "battery"), behind(&other[0], "battery"));
}

#[test]
fn a_difference_comes_with_what_could_have_been_told() {
    // Printed tables of Student's t.
    for (freedom, chance, t) in [
        (1, 0.975, 12.706),
        (4, 0.975, 2.776),
        (9, 0.975, 2.262),
        (99, 0.975, 1.984),
        (4, 0.8, 0.941),
    ] {
        assert!(
            (student(freedom, chance) - t).abs() < 6e-4,
            "{freedom} {chance}"
        );
    }
    let five = Beside::of(&[1.0, 2.0, 3.0, 4.0, 5.0]).unwrap();
    assert!((five.more - 3.0).abs() < 1e-12);
    assert!((five.give_or_take - 1.963).abs() < 1e-3);
    assert!((five.could_tell - 2.629).abs() < 1e-3);
    assert_eq!(five.says(), "more");
    assert_eq!(Beside::of(&[-1.0, 2.0]).unwrap().says(), "cannot tell");
    assert_eq!(Beside::of(&[-1.0, -1.1]).unwrap().says(), "less");
    assert_eq!(Beside::of(&[5.0]), None);
}

// ---------------------------------------------------------------------------------------------------------------------------
// Luck
// ---------------------------------------------------------------------------------------------------------------------------

const GASOLINE: usize = 2;

#[test]
fn what_is_kept_overnight_brings_what_was_expected_and_luck() {
    let works = &*WORKS;
    // Gasoline is ten dollars dearer from the second morning on. Nobody expected that, but from then on nobody expects anything else.
    let mut outside = quiet(3);
    for prices in &mut outside.prices[1..=3] {
        prices[GASOLINE] += 1_000;
    }
    for foreseen in &mut outside.foreseen[2..=3] {
        foreseen[GASOLINE] += 1_000;
    }
    let hour = makes_fg(works, &works.usual(), GASOLINE) as i128;
    let ten_dollars = |hours: i128| hours * hour * 1_000 / FG_PER_TON;
    let near = |cents: i128, by_hand: i128| assert!((cents - by_hand).abs() <= 1, "{cents}");
    // A day's make came to what stood there at first, and that is taken off at the end's prices.
    let idle = play_as(works, works, &outside, Manager::Idle).unwrap();
    near(idle.kept.luck, ten_dollars(24));
    assert_eq!(idle.kept.held, 0);
    // Whoever sold it all on the first morning holds a day's make where two days' stood.
    let usual = play_as(works, works, &outside, Manager::Usual).unwrap();
    near(usual.kept.luck, -ten_dollars(24));
    assert_eq!(usual.kept.held, 0);
}

/// Nobody can earn by keeping the last load, or by selling it. When the tanks counted the usual prices, somebody could.
#[test]
fn the_last_load_brings_the_same_sold_or_kept() {
    let works = &*WORKS;
    let outside = Outside::new(11, 4);
    let played = [true, false].map(|sells| {
        play(works, &outside, &mut |seen| {
            let mut actions = Manager::Usual.acts(works, seen);
            actions.retain(|_| sells || seen.day < 3);
            actions
        })
        .unwrap()
    });
    let [sold, kept] = &played;
    assert_eq!((sold.hours, kept.hours), (96, 96));
    assert!(sold.sales > kept.sales + 100 * 1_000_000);
    assert!((sold.earned() - kept.earned()).abs() <= 3);
    let [sold, kept] = played.map(|played| {
        let grown = |counts: Counts| counts.grown(&outside, 4, &played.stood[0], &played.stood[4]);
        assert!((grown(Counts::Market) - played.stocks).abs() <= 3);
        played.earned() - played.stocks + grown(Counts::Usual)
    });
    assert!((sold - kept).abs() > 100 * 10_000, "{sold} {kept}");
}

/// What is left goes over the jetty, a load each morning, and crude that is there is not bought from the next ships.
#[test]
fn what_is_left_runs_out_at_the_prices_of_the_mornings_after() {
    let works = &*WORKS;
    let mut after = quiet(20);
    // The ships that are due on days 3, 8, 13 and 18. The second lands on the morning after ten days, and the third a day late.
    after.late = vec![0, 48, 24, 0];
    for (day, dollars) in [(9, 100), (10, 600), (11, 660), (12, 100)] {
        after.prices[day][GASOLINE] = dollars * 100;
    }
    for (day, dollars) in [(9, 100), (10, 400), (13, 100), (14, 450)] {
        after.prices[day][CRUDE] = dollars * 100;
    }
    let load = jetty_fg(works, GASOLINE);
    let hour = works.mass_fg(&works.usual().crude().inventory);
    let (mut opened, mut tanks) = ([0; STOCKS.len()], [0; STOCKS.len()]);
    tanks[GASOLINE] = load + load / 2;
    tanks[CRUDE] = 200 * hour;
    opened[CRUDE] = 24 * hour;
    let cents = |fg: u128, dollars: u128| (fg * dollars * 100 / FG_PER_TON as u128) as i128;
    let by_hand =
        cents(load, 600) + cents(load / 2, 660) + cents(96 * hour, 400) + cents(80 * hour, 450);
    let brought = runs_out(works, &after, 10, &opened, &tanks).unwrap();
    assert!((brought - by_hand).abs() <= 4, "{brought} {by_hand}");
    // Nobody carries off eleven loads in ten mornings and the one before them.
    tanks[GASOLINE] = 12 * load;
    let told = runs_out(works, &after, 10, &opened, &tanks).unwrap_err();
    assert_eq!(told, "10 more days are too few to empty the gasoline");
}

/// The tanks end full of what is cheap. The usual prices count it as if it were not, and nobody pays that on the mornings after.
#[test]
fn the_old_rule_made_up_more_than_the_last_morning_does() {
    let months = (1..=6).map(|month| left(&WORKS, &MENU, month, 12).unwrap());
    let made_up = months.fold([0, 0], |sum, left| {
        let [market, usual] = Counts::ALL.map(|counts| left.made_up(counts));
        [sum[0] + market, sum[1] + usual]
    });
    assert!(made_up[1] > 2 * made_up[0].abs(), "{made_up:?}");
}

/// What goes on is the month that everybody else plays, with its prices and its ships.
#[test]
fn a_month_that_goes_on_is_the_same_month_until_its_end() {
    let (month, on) = (Outside::new(3, 30), goes_on(3, 30));
    assert_eq!((on.prices.len(), on.late.len()), (61, 12));
    assert_eq!(on.prices[..31], month.prices[..]);
    assert_eq!(on.late[..6], month.late[..]);
    assert_ne!(Outside::new(3, 60).late[..6], month.late[..]);
}

/// The generator knows what it expects: over many months it is wrong as often upwards as downwards, and as far as its dice say.
#[test]
fn the_expected_price_is_right_on_the_mean() {
    for stock in STOCKS {
        assert_eq!(stock.dollars % 10, 0, "{} loses cents", stock.name);
    }
    let (mut sum, mut squares, mut count) = (0.0, 0.0, 0.0);
    for month in 0..400 {
        let outside = Outside::new(month, 30);
        for (prices, foreseen) in outside.prices.iter().zip(&outside.foreseen) {
            for (stock, sort) in STOCKS.iter().enumerate() {
                // In thousandths of the usual price.
                let off = (prices[stock] - foreseen[stock]) as f64 * 10.0 / sort.dollars as f64;
                assert!(off.abs() <= 40.0);
                (sum, squares, count) = (sum + off, squares + off * off, count + 1.0);
            }
        }
    }
    // Even throws from -15 to 15 and from -25 to 25 have the variances 80 and 216 2/3.
    let (mean, variance) = (sum / count, squares / count);
    assert!(mean.abs() < 0.4, "{mean}");
    assert!(
        (variance / (80.0 + 650.0 / 3.0) - 1.0).abs() < 0.03,
        "{variance}"
    );
}

/// The sums were foretold by a second program in Python, which shares no code with this one.
#[test]
fn whoever_sees_prices_ahead_is_found_out_in_four_months() {
    let works = &*WORKS;
    let [mut honest, mut knowing] = [Luck::default(); 2];
    for month in 1..=4 {
        let outside = Outside::new(month, 30);
        let usual = play_as(works, works, &outside, Manager::Usual).unwrap();
        let waits = play_as(works, works, &outside, Manager::Waits).unwrap();
        // Keeps what will be dearer on one of the next three mornings, as long as more than two days find room. Tanks are read in whole kilograms.
        let mut sees = |seen: &Morning| {
            let sell = (1..STOCKS.len()).filter_map(|stock| {
                let ahead = &outside.prices[seen.day + 1..(seen.day + 4).min(30)];
                let dearer = ahead
                    .iter()
                    .any(|day| i128::from(day[stock]) > seen.prices[stock]);
                let hour = makes_fg(works, &works.usual(), stock) as i128;
                let room = i128::from(ROOM_HOURS) * hour - seen.tanks[stock] * FG_PER_TON / 1_000;
                let jetty = jetty_fg(works, stock) as i128 / FG_PER_TON;
                let full = room <= 48 * hour + FG_PER_TON / 1_000;
                (!dearer || full).then(|| Action::Sell {
                    stock: stock as u8,
                    tons: (seen.tanks[stock] / 1_000 + 1).min(jetty) as u32,
                })
            });
            sell.collect()
        };
        let sees = play(works, &outside, &mut sees).unwrap();
        assert_eq!(sees.refused, Vec::<String>::new());
        honest.add(&waits, &usual, &outside);
        knowing.add(&sees, &usual, &outside);
    }
    for (luck, more, by_chance) in [(honest, 2_221e3, 3_960e3), (knowing, 7_124e3, 4_924e3)] {
        assert!((luck.more / more - 1.0).abs() < 0.01, "{luck:?}");
        assert!(
            (luck.by_chance() / by_chance - 1.0).abs() < 0.01,
            "{luck:?}"
        );
    }
    assert_eq!(honest.says(), "may be chance");
    assert_eq!(knowing.says(), "knew prices ahead");
}

// ---------------------------------------------------------------------------------------------------------------------------
// The month is closed
// ---------------------------------------------------------------------------------------------------------------------------

/// What each cause did, in cents, for a manager who does the same whatever comes. The account has to add up to the books.
fn causes(works: &Works, planned: &Outside, came: &Outside) -> Vec<(&'static str, i128)> {
    let book = &*WORKS;
    let plan = play_as(book, book, planned, Manager::Usual).unwrap();
    let month = play_as(book, works, came, Manager::Usual).unwrap();
    let closed = apart((plan, book, planned), (month, works, came)).unwrap();
    let account = &closed.account;
    for (worth, played) in [
        (account.planned, &closed.planned),
        (account.realised, &closed.actual),
    ] {
        let off = cents(worth) - (played.earned() + played.wear);
        assert!(off.abs() < 100, "{off} cents");
    }
    let parts: i128 = account.parts.iter().map(|part| cents(part.shapley)).sum();
    assert!((parts - cents(account.gap().unwrap())).abs() <= 5);
    let each = account.parts.iter();
    each.map(|part| (part.cause, cents(part.shapley))).collect()
}

#[test]
fn a_closed_month_names_the_cause_that_was_planted() {
    let (book, days) = (&*WORKS, 6);
    let mut plan = quiet(days);
    plan.late = vec![0];
    let only = |found: Vec<(&'static str, i128)>, cause: &str| {
        for (name, cents) in &found {
            assert_eq!(*cents != 0, *name == cause, "{found:?}");
        }
        found.iter().find(|(name, _)| *name == cause).unwrap().1
    };
    let same = causes(book, &plan, &plan);
    assert!(same.iter().all(|(_, cents)| *cents == 0), "{same:?}");

    // Gasoline is ten dollars dearer from the third morning on.
    let mut dearer = plan.clone();
    for day in &mut dearer.prices[2..] {
        day[2] += 1000;
    }
    assert!(only(causes(book, &plan, &dearer), "price") > 0);

    // The ship comes two days late, and crude is dearer by then. That was known.
    let mut rising = plan.clone();
    for (day, prices) in rising.prices.iter_mut().enumerate() {
        prices[CRUDE] += 500 * day as i64;
    }
    let mut late = rising.clone();
    late.late = vec![48];
    assert!(only(causes(book, &rising, &late), "timing") < 0);

    // The weak catalyst's diesel has too much sulfur and is sold as heavy oil.
    let one = |days: usize| Outside {
        late: Vec::new(),
        ..quiet(days)
    };
    assert!(only(causes(&WEAK, &one(1), &one(1)), "yield") < 0);
}

/// The plan is a month that could be, at prices that drift back to the usual ones.
#[test]
fn a_month_is_planned_with_what_the_first_morning_shows() {
    let outside = Outside::new(3, 9);
    let plan = expected(&WORKS, &outside);
    assert_eq!(plan.prices[0], outside.prices[0]);
    assert_eq!((plan.prices.len(), plan.late.len()), (10, 2));
    assert!(plan.late.iter().all(|&hours| hours == 24));
    for (stock, usual) in STOCKS.iter().map(|stock| stock.dollars * 100).enumerate() {
        let away = plan.prices.iter().map(|day| (day[stock] - usual).abs());
        assert!(
            away.collect::<Vec<_>>()
                .is_sorted_by(|one, next| one >= next)
        );
    }
    // Another month with the same first morning has the same plan.
    let mut other = Outside::new(4, 9);
    other.prices[0] = outside.prices[0];
    assert_eq!(expected(&WORKS, &other).prices, plan.prices);
    let line = closes::told(
        3,
        Manager::Usual,
        &closes::close(&WORKS, &WORKS, &outside, Manager::Usual).unwrap(),
    );
    assert!(line.starts_with("{\"month\":3,\"closes\":\"usual\",\"planned_usd\":"));
}

/// Holds the books of a played month against what its tanks hold and against what it says that it earned.
fn booked(works: &Works, outside: &Outside, played: &Played) -> ledger::Books {
    let books = ledger::journal(works, outside, played).unwrap();
    let left = played.stood.last().unwrap();
    for (stock, left) in left.iter().enumerate() {
        let holds = books.journal.balance(&Account::Stock(plant::tank(stock)));
        assert_eq!(holds.mass_fg, *left as i128, "{}", STOCKS[stock].name);
    }
    let sum = |of: fn(&Balance) -> i128| {
        let all = books.journal.balances();
        all.map(|(_, balance)| of(balance)).sum::<i128>()
    };
    assert_eq!((sum(|b| b.mass_fg), sum(|b| b.minor)), (0, 0));
    // The month rounds four sums and the books every line.
    let apart = books.journal.earned() - played.earned();
    assert!(
        apart.abs() <= books.priced + STOCKS.len() as i128 + 4,
        "{apart} cents"
    );
    books
}

#[test]
fn the_books_know_every_tank_from_the_movements_alone() {
    for (works, manager, month) in [
        (&*WORKS, Manager::Waits, 5),
        (&*WORKS, Manager::Prices, 6),
        (&*WEAK, Manager::Usual, 7),
    ] {
        let outside = Outside::new(month, 12);
        let played = play_as(works, works, &outside, manager).unwrap();
        assert!(!played.sold.is_empty() && played.hours > 0);
        let books = booked(works, &outside, &played);
        // What went in and was sent to no tank: coke that was burned, water and gas, less air and steam.
        let kept = books.journal.balance(&Account::Unit(plant::unit())).mass_fg;
        let crude = works.mass_fg(&works.usual().crude().inventory) as i128;
        let of = |ran: &plant::Ran| {
            let hour = works.at(ran.setting).unwrap();
            let made = (1..STOCKS.len()).map(|stock| makes_fg(works, &hour, stock) as i128);
            i128::from(ran.hours) * (crude - made.sum::<i128>())
        };
        let ran = played.ran.iter().filter(|ran| ran.hours > 0);
        assert_eq!(kept, ran.map(of).sum::<i128>());
    }
}

#[test]
fn a_sale_that_nobody_booked_is_missing_from_its_tank() {
    let outside = Outside::new(5, 12);
    let mut played = play_as(&WORKS, &WORKS, &outside, Manager::Waits).unwrap();
    let forgotten = played.sold.pop().unwrap();
    let books = ledger::journal(&WORKS, &outside, &played).unwrap();
    let stock = usize::from(forgotten.stock);
    let holds = books.journal.balance(&Account::Stock(plant::tank(stock)));
    let left = played.stood.last().unwrap()[stock] as i128;
    assert_eq!(holds.mass_fg - left, forgotten.mass_fg as i128);
}

#[test]
fn what_nobody_burned_and_what_burned_leave_by_the_chimneys_alone() {
    let works = &*WORKS;
    let of = |formula: &[(u8, u16)]| {
        let slots = works.layout().slots().iter();
        let mut found = slots.filter(|(_, kind)| {
            matches!(kind, ComponentKind::DefinedSpecies { atoms, .. } if atoms[..] == *formula)
        });
        let found = (found.next().unwrap().0, found.next());
        assert!(found.1.is_none());
        found.0
    };
    let chimneys = air::chimneys();
    assert_eq!(chimneys.len(), 15);
    let gases = [&[(8, 2)][..], &[(8, 2), (16, 1)], &[(6, 1), (8, 2)]];
    let gases = gases.map(of);
    let colder = Setting::USUAL.heated(OPENS_AT);
    for setting in [Setting::USUAL, LESS_DIESEL, colder] {
        let hour = works.at(setting).unwrap();
        let (mut up, mut beside) = (0, Vec::new());
        for (name, stream) in &hour.leaves {
            let [oxygen, sulfur, carbon] =
                gases.map(|gas| match stream.inventory.rows().get(&gas) {
                    Some(MaterialAmount::Species { umol, .. }) => *umol,
                    _ => 0,
                });
            if chimneys.iter().any(|chimney| chimney.0 == *name) {
                up += carbon;
                continue;
            }
            // Free oxygen comes with the air that is blown in, and sulfur dioxide is made by a fire. Whatever has one of them is a flue gas.
            assert_eq!((oxygen, sulfur), (0, 0), "{name}");
            if carbon > 0 {
                beside.push((*name, carbon));
            }
        }
        // Some carbon dioxide was in the hydrogen plant's gas or was made in the reformer and leaves with what is sold.
        beside.sort_unstable();
        let names: Vec<_> = beside.iter().map(|one| one.0).collect();
        assert_eq!(names, ["hydrogen"]);
        let sold = beside.iter().map(|one| one.1).sum::<i64>();
        assert!(sold * 10_000 < up, "{sold} of {up}");
    }
}

#[test]
fn a_month_tells_every_chimney_and_every_hour() {
    let works = &*WORKS;
    let outside = Outside::new(5, 6);
    let mut played = play(works, &outside, &mut busy).unwrap();
    let up = air::month(works, &played, 6).unwrap();
    assert_eq!(up.sources().len(), air::chimneys().len());
    // Every atom of carbon that came in went up or is in something else that left.
    let others = |hour: &month::hours::Hour| {
        let chimneys = air::chimneys();
        let leaves = hour.leaves.iter();
        let others = leaves.filter(|(name, _)| chimneys.iter().all(|chimney| chimney.0 != *name));
        air::carbon(works, &hour.comes) - air::carbon(works, others)
    };
    let gone = played.ran.iter().map(|ran| {
        let hour = works.at(ran.setting).unwrap();
        others(&hour) * i128::from(ran.hours)
    });
    assert_eq!(up.total().elements().atoms_nmol[6], gone.sum::<i128>());
    // All of it but a millionth is carbon dioxide.
    let co2 = up.total().pollutant(Pollutant::Co2).unwrap().amount_nmol();
    let all = up.total().elements().atoms_nmol[6];
    assert!(co2 <= all && all - co2 < all / 1_000_000, "{co2} of {all}");
    let lines = air::told(5, "busy", works, &played, &up).unwrap();
    assert_eq!(lines.len(), up.sources().len() + 1);
    assert!(lines[0].contains("refinery/CRACKER-1"), "{}", lines[0]);
    // An interval that nobody told is no interval without a fire.
    let forgotten = played.ran.remove(3);
    let why = air::month(works, &played, 6).unwrap_err();
    assert!(why.starts_with("Gap"), "{why} {forgotten:?}");
}

#[test]
fn a_month_s_gasoline_owes_and_its_diesel_is_too_sour_to() {
    let works = &*WORKS;
    let outside = Outside::new(5, 6);
    let played = play(works, &outside, &mut busy).unwrap();
    let law = rins::law(2026).unwrap();
    let owed = rins::month(works, &played, &law).unwrap();
    // What was made is what the tank gained and what was sold from it.
    let gasoline = STOCKS.iter().position(|stock| stock.name == "gasoline");
    let gasoline = gasoline.unwrap();
    let sold = played.sold.iter();
    let sold = sold.filter(|sale| usize::from(sale.stock) == gasoline);
    let sold: u128 = sold.map(|sale| sale.mass_fg).sum();
    let left = played.stood.last().unwrap()[gasoline];
    assert!(sold > 0);
    assert_eq!(owed.made_fg, [left + sold - played.opened[gasoline], 0]);
    // 42 gallons for every 0.1181 t.
    let tons = owed.made_fg[0] as f64 / 1e21;
    assert_eq!(owed.gallons, (tons / 0.1181 * 42.0).floor() as u64);
    // 12.432714 dollars a barrel are 105.27 a ton.
    assert!((rins::usd_a_ton(&owed.cheapest) - 12.432714 / 0.1181).abs() < 1e-9);
    let dollars = owed.cheapest.cents(owed.gallons) as f64 / 100.0;
    assert!(
        (dollars - tons * 12.432714 / 0.1181).abs() < 0.31,
        "{dollars}"
    );
    let bought: Vec<_> = owed.cheapest.buys.iter().map(|buy| buy.0).collect();
    assert_eq!(bought, [Use::D3, Use::D4, Use::D4, Use::D6]);
    // Cracked gasoline is most of it and brings all but a little of its sulfur: a hundred times what the law allows on average.
    let ppm = owed.gasoline_sulfur_ppm;
    assert!((800.0..1_300.0).contains(&ppm), "{ppm} ppm");
    // What the gallons of 2025 owe was lowered in 2026. The law of 2019 is not in the book, and neither is a year that no calendar here can count.
    assert_eq!(rins::law(2025).unwrap().standards[0], 71);
    for year in [2019, 9_999] {
        let why = rins::law(year).unwrap_err();
        let wanted = "no known rule sets RFS/US/cellulosic for this subject and day";
        assert_eq!(why, format!("{year}: {wanted}"));
    }
    // Diesel with 15 ppm of sulfur owes as well, and with a little more it does not.
    let made = |diesel_sulfur_ppm| Made {
        gasoline_fg: 1_181,
        gasoline_sulfur_nmol: 0,
        diesel_fg: 1_342,
        diesel_sulfur_ppm,
    };
    assert_eq!(rins::owing(&[made(15.0)]), [1_181, 1_342]);
    assert_eq!(rins::owing(&[made(15.1), made(1_861.0)]), [2 * 1_181, 0]);
    // A barrel of gasoline and two of diesel.
    let ton = FG_PER_TON as u128;
    let made = [ton * 1_181 / 10_000, 2 * ton * 1_342 / 10_000];
    assert_eq!(rins::gallons(made), 3 * 42);
}

/// The most that anybody could have earned, as `scripts/verify/check_month.py` finds it: every hour, sale and ton in a tank taken at its best against the
/// worths. Cents times femtograms in a ton.
fn at_most(
    works: &Works,
    menu: &[Setting],
    outside: &Outside,
    opened: [u128; STOCKS.len()],
    worths: &[Vec<i128>],
) -> i128 {
    let closing = outside.closing().map(i128::from);
    let crude = works.mass_fg(&works.usual().crude().inventory) as i128;
    let made = |hour: &month::hours::Hour, stock| makes_fg(works, hour, stock) as i128;
    let room = |stock| match stock {
        CRUDE => crude * i128::from(CRUDE_ROOM_HOURS),
        _ => made(&works.usual(), stock) * i128::from(ROOM_HOURS),
    };
    let days = outside.prices.len() - 1;
    let stood = STOCKS.len();
    let mut most = 0;
    for stock in 0..STOCKS.len() {
        most += opened[stock] as i128 * (worths[0][stock] - closing[stock]);
        let last = closing[stock] - worths[2 * days - 1][stock];
        most += last.max(0) * room(stock);
    }
    let idle = 24 * days as i128 * crude;
    most += (-worths[2 * days - 1][stood]).max(0) * idle;
    for pair in worths.windows(2) {
        for stock in 0..STOCKS.len() {
            most += (pair[1][stock] - pair[0][stock]).max(0) * room(stock);
        }
        most += (pair[1][stood] - pair[0][stood]).max(0) * idle;
    }
    for day in 0..days {
        let price = |stock: usize| i128::from(outside.prices[day][stock]);
        let (morning, evening) = (&worths[2 * day], &worths[2 * day + 1]);
        for (stock, worth) in morning.iter().enumerate().take(stood).skip(1) {
            most += (price(stock) - worth).max(0) * jetty_fg(works, stock) as i128;
        }
        let runs = menu.iter().map(|setting| {
            let hour = works.at(*setting).unwrap();
            let products = (1..STOCKS.len()).map(|stock| made(&hour, stock) * evening[stock]);
            let wear = i128::from(plant::wear_cents(setting.inlet)) * FG_PER_TON;
            products.sum::<i128>() - evening[CRUDE] * crude - wear
        });
        most += 24 * runs.max().unwrap().max(evening[stood] * crude);
        let ships = month::ahead::ships(outside).filter(|(there, _)| *there == day);
        let ship = ships.count() as i128 * i128::from(SHIP_HOURS) * crude;
        most += ship * (evening[CRUDE] - price(CRUDE));
        most += ship * (price(CRUDE) - evening[CRUDE] - evening[stood]).max(0);
    }
    most
}

#[test]
fn a_stranger_proves_the_ceiling_from_the_worths_alone() {
    let works = &*WORKS;
    let outside = Outside::new(5, 12);
    let ceiling = Ceiling::new(works, &MENU, &outside).unwrap();
    let played = play_as(works, works, &outside, Manager::Waits).unwrap();
    let worths: Vec<_> = ceiling.worths().collect();
    assert_eq!(worths.len(), 24);
    assert!(worths.iter().all(|step| step.len() == STOCKS.len() + 1));
    let bound = ceiling.over(&played).unwrap().most;
    // A ceiling counts with the menu that it was made for and with whatever else this manager ran.
    let settings = ceiling.settings(&played);
    let proved = at_most(works, &settings, &outside, played.opened, &worths);
    // FORL rounds yields up and rooms up, so its own ceiling is a little higher, by less than one in a thousand.
    assert!(
        proved <= bound * FG_PER_TON,
        "{} of {bound}",
        proved / FG_PER_TON
    );
    assert!(
        proved > (bound - bound / 1000) * FG_PER_TON,
        "{} of {bound}",
        proved / FG_PER_TON
    );
    assert!(played.earned() * FG_PER_TON <= proved);
    // Bad worths prove a worse ceiling and never a wrong one.
    let none = vec![vec![0; STOCKS.len() + 1]; 24];
    assert!(at_most(works, &settings, &outside, played.opened, &none) > proved);

    let line = proof::told(5, "waits", works, &outside, &ceiling, &played).unwrap();
    for part in [
        format!("\"earned_cents\":{},", played.earned()),
        format!("\"most_cents\":{bound},"),
    ] {
        assert!(line.contains(&part), "{part}");
    }
    assert!(line.ends_with("]]}") && !line.contains('\n'));
}

/// A refinery small enough for paper: a ton of oil in an hour, and three products. A fifth of heavy crude turns 100 kg of gasoline into heavy oil.
fn on_paper(days: usize) -> Weeks {
    let way = |name: &str, heavy, gasoline, oil| {
        let mut makes_kg = [0; STOCKS.len()];
        makes_kg[2] = gasoline;
        makes_kg[4] = 300;
        makes_kg[6] = oil;
        let name = name.into();
        Way {
            name,
            heavy,
            makes_kg,
        }
    };
    let mut opening_kg = [0; STOCKS.len()];
    opening_kg[CRUDE] = 24_000 * days as i128;
    let prices = STOCKS
        .each_ref()
        .map(|stock| i128::from(stock.dollars) * 100);
    Weeks {
        ways: vec![way("light", 0, 500, 150), way("fifth", 200, 400, 250)],
        hour_kg: 1000,
        jetty_kg: [100_000; STOCKS.len()],
        room_kg: [1_000_000; STOCKS.len()],
        opening_kg,
        prices: vec![prices; days],
        ends: prices,
        ships: vec![],
        stands: vec![],
        committed: vec![],
    }
}

/// 48 hours take it in.
const PARCEL: Parcel = Parcel { day: 0, kg: 9600 };
/// Sixty barrels.
const BARRELS: i128 = 60_000_000;

fn dollars_a_barrel(weeks: &Weeks) -> f64 {
    let card = card(weeks, PARCEL, BARRELS).unwrap();
    let [low, high] = card.bid.p_star_bounds().map(|rate| {
        let (above, below) = rate.as_ratio();
        above as f64 / below as f64 / 1e6
    });
    assert!(high - low < 1e-4, "{low} to {high}");
    let terms = card.terms().unwrap();
    let sum = terms.iter().try_fold(Q::ZERO, |sum, term| sum.add(*term));
    let [with, without] = [&card.with, &card.without].map(|plan| plan.certificate.lower());
    assert_eq!(sum.unwrap(), with.sub(without).unwrap());
    low
}

/// What the plan is told of a month of the game: whole kilograms, cents for a ton, and hours of the usual refinery for tanks and jetty.
#[test]
fn the_weeks_of_a_month_are_the_months_own() {
    let (works, outside) = (&*WORKS, Outside::new(4, 12));
    let weeks = Weeks::of(works, &outside, vec![Way::of(works, &works.usual(), 0)]);
    let near = |kg: i128, tons: f64| (kg as f64 / 1000.0 - tons).abs() < 0.001 * tons;
    assert!(near(weeks.hour_kg, 637.5));
    let of = |hours: i128| hours * weeks.hour_kg;
    assert_eq!(
        (weeks.opening_kg[CRUDE], weeks.room_kg[CRUDE]),
        (of(120), of(264))
    );
    // 109.6 tons of diesel in an hour: two days at first, five days of room, and 60 hours of it on the jetty in a day.
    let diesel = [weeks.opening_kg[4], weeks.room_kg[4], weeks.jetty_kg[4]];
    for (kg, hours) in diesel.into_iter().zip([48.0, 120.0, 60.0]) {
        assert!(near(kg, 109.568 * hours), "{kg}");
    }
    assert_eq!(weeks.ships.len(), outside.late.len());
    assert!(
        weeks
            .ships
            .iter()
            .all(|(day, kg)| *day >= 3 && *kg == of(120))
    );
    assert_eq!(weeks.prices.len(), 12);
    let cents = |prices: &[i64; STOCKS.len()]| prices.map(i128::from);
    assert!(
        weeks
            .prices
            .iter()
            .zip(&outside.prices)
            .all(|(told, own)| *told == cents(own))
    );
    assert_eq!(weeks.ends, cents(&outside.prices[11]));
    // A ton of gasoline that owes 105.27 dollars brings so much less on each day and at the end, and nothing else changes.
    let less = weeks.less(2, 10_527);
    let pairs = less
        .prices
        .iter()
        .chain([&less.ends])
        .zip(weeks.prices.iter().chain([&weeks.ends]));
    for (owes, full) in pairs {
        let gap: [i128; STOCKS.len()] = std::array::from_fn(|stock| full[stock] - owes[stock]);
        assert_eq!(gap, [0, 0, 10_527, 0, 0, 0, 0, 0]);
    }
    assert_eq!((less.ships, less.room_kg), (weeks.ships, weeks.room_kg));
}

/// 48 hours with a fifth of it save 9,600 kg of the usual crude at 48 cents, lose 4,800 kg of gasoline at 70 and make as much more heavy oil at 43:
/// 4,608 - 3,360 + 2,064 = 3,312 dollars, 55.20 for each of sixty barrels.
#[test]
fn a_parcel_on_paper_is_worth_what_it_saves_and_changes() {
    let weeks = on_paper(4);
    let card = card(&weeks, PARCEL, BARRELS).unwrap();
    let terms = card.terms().unwrap();
    let dollars = terms.map(|term| term.mul(Q::new(1, 100_000).unwrap()).unwrap());
    let by_hand = [4608, 0, -3360, 0, 0, 0, 2064, 0].map(Q::integer);
    assert_eq!(dollars, by_hand);
    assert_eq!(
        card.bid.p_star_bounds().map(|rate| rate.floor()),
        [55_200_000; 2]
    );
    assert_eq!(card.with.left_kg, Q::ZERO);
    assert_eq!(dollars_a_barrel(&weeks), 55.2);
}

/// Each of these is a plan that somebody forgot to tell the truth.
#[test]
fn what_is_left_out_of_a_plan_changes_what_a_parcel_is_worth() {
    let honest = on_paper(4);
    // A ton of gasoline that owes certificates brings 105.27 dollars less, and heavy crude makes less gasoline.
    let owes = honest.less(2, 10_527);
    assert!((dollars_a_barrel(&owes) - 63.6216).abs() < 1e-4);
    // Two parcels that are bought take every hour in, so a third one stays in its tank.
    let mut bought = honest.clone();
    bought.committed = vec![PARCEL];
    assert_eq!(dollars_a_barrel(&bought), 55.2);
    bought.committed = vec![PARCEL; 2];
    assert_eq!(dollars_a_barrel(&bought), 0.0);
    let third = card(&bought, PARCEL, BARRELS).unwrap();
    assert_eq!(third.with.left_kg, Q::integer(PARCEL.kg));
    // A refinery that runs for one of the four days takes half of it in.
    let mut stands = honest.clone();
    stands.stands = vec![(0, 24), (1, 24), (3, 24)];
    assert_eq!(dollars_a_barrel(&stands), 27.6);
}

/// The refinery stands on the third day. A parcel that was there on the first is run before that, and one that comes on the second waits for the fourth, where
/// half of it finds hours. One that comes on the last day finds none.
#[test]
fn nobody_runs_a_parcel_that_is_still_at_sea() {
    let mut weeks = on_paper(4);
    weeks.stands = vec![(2, 24)];
    let on = |day| card(&weeks, Parcel { day, ..PARCEL }, BARRELS);
    let left = |day| on(day).unwrap().with.left_kg;
    assert_eq!([0, 1, 2].map(left), [0, 4800, 4800].map(Q::integer));
    assert_eq!(on(3).unwrap_err(), Unpriced::Weeks);
}

/// Where the jetty takes no more heavy oil than the usual crude makes and its tank has no room, every hour with the parcel costs two thirds of an hour in
/// which the refinery stands. That is worth more than the parcel.
#[test]
fn a_tank_without_room_can_take_all_that_a_parcel_is_worth() {
    let mut weeks = on_paper(4);
    weeks.jetty_kg[6] = 24 * 150;
    weeks.room_kg[6] = 0;
    let card = card(&weeks, PARCEL, BARRELS).unwrap();
    assert_eq!(card.bid.p_star_bounds().map(|rate| rate.floor()), [0; 2]);
    assert_eq!(card.with.left_kg, Q::integer(PARCEL.kg));
    assert_eq!((card.with.loaded[6], card.with.ran), (2, 2));
}

/// A dollar below its worth it pays, and a dollar above it does not: two plans that count the invoice say so.
#[test]
fn a_parcel_pays_one_step_below_its_worth_and_not_one_step_above() {
    let weeks = on_paper(4);
    let card = card(&weeks, PARCEL, BARRELS).unwrap();
    let step = 10_000;
    let at = |micro: i128| {
        let terms = Terms {
            quote_micro_usd_per_bbl: micro,
            ..card.bid.terms()
        };
        let micro = |plan: &Planned| plan.certificate.lower().mul(Q::integer(10)).unwrap();
        let [without, with] = [&card.without, &card.with].map(|plan| micro(plan).floor());
        rank(&[price_bounds([without; 2], [with; 2], terms).unwrap()]).unwrap()
    };
    assert_eq!(at(55_200_000 - step).strict, Some(Choice::Cargo(0)));
    assert_eq!(at(55_200_000).strict, None);
    assert_eq!(at(55_200_000 + step).strict, Some(Choice::NoPurchase));
    // The price that would settle it lies a quarter of a dollar lower, and one step.
    assert_eq!(at(0).price_to_micro_usd_per_bbl, [54_940_000]);
}

#[test]
fn a_parcel_that_does_not_fit_the_weeks_has_no_price() {
    let weeks = on_paper(4);
    let late = Parcel { day: 4, ..PARCEL };
    assert_eq!(card(&weeks, late, BARRELS).unwrap_err(), Unpriced::Weeks);
    let odd = Weeks {
        prices: weeks.prices[..3].to_vec(),
        ..weeks.clone()
    };
    assert_eq!(card(&odd, PARCEL, BARRELS).unwrap_err(), Unpriced::Weeks);
    // A ship that finds no room for its crude leaves no plan at all.
    let mut crowded = weeks;
    crowded.room_kg[CRUDE] = 100_000;
    crowded.ships = vec![(0, 200_000)];
    let refused = card(&crowded, PARCEL, BARRELS).unwrap_err();
    assert!(matches!(refused, Unpriced::Unplanned(_)), "{refused}");
}

/// Made-up weeks whose exact fractions outgrow 128 bits where a yield is told to a millionth. With coarser yields the parcel brings what the same simplex finds
/// in Python, whose integers have no end.
#[test]
fn a_plan_whose_fractions_grow_too_large_is_made_with_coarser_yields() {
    const HOUR: i128 = 637_499;
    let mut x: u64 = 404;
    let mut die = |sides: u64| {
        x = x * 48_271 % 2_147_483_647;
        i128::from(x % sides)
    };
    let ways = (0..4).map(|number: usize| {
        let mut makes_kg = [0; STOCKS.len()];
        for kg in &mut makes_kg[1..] {
            *kg = HOUR * (40 + die(95)) / 1000;
        }
        Way {
            name: format!("way-{number}"),
            heavy: [0, 150, 300][number % 3],
            makes_kg,
        }
    });
    let ways = ways.collect();
    let usual = [
        48_000, 45_000, 70_000, 74_000, 71_000, 52_000, 43_000, 9_000,
    ];
    let mut prices: Vec<_> = (0..=10)
        .map(|_| usual.map(|cents: i128| cents + die(6000)))
        .collect();
    let tanks = |crude: i128, others: i128| {
        std::array::from_fn(|stock| HOUR * if stock == CRUDE { crude } else { others })
    };
    let weeks = Weeks {
        ways,
        hour_kg: HOUR,
        jetty_kg: tanks(0, 5),
        room_kg: tanks(264, 9),
        opening_kg: tanks(120, 0),
        ends: prices.pop().unwrap(),
        prices,
        ships: vec![(4, 120 * HOUR), (9, 120 * HOUR)],
        stands: vec![],
        committed: vec![],
    };
    let parcel = Parcel {
        day: 0,
        kg: 40 * HOUR,
    };
    let finest = weeks.plan(&[parcel], PARTS[0]).unwrap_err();
    assert_eq!(finest, Unpriced::Arithmetic(Arithmetic::Overflow));
    let card = card(&weeks, parcel, BARRELS).unwrap();
    assert_eq!([card.without.parts, card.with.parts], [PARTS[1]; 2]);
    let [with, without] = [&card.with, &card.without].map(|plan| plan.certificate.lower());
    let cents = with.sub(without).unwrap().div(Q::integer(1000)).unwrap();
    assert_eq!(cents.floor(), 836_327_107);
}

/// Merey's papers with a third more of what boils above 550 °C and with half its sulfur: every cut keeps its place, and the whole stays the whole.
#[test]
fn a_cargo_that_misses_its_papers_is_still_a_crude() {
    let paper = month::site::crudes::merey();
    let same = cargo::cargo(paper, [0.0; MISSES]).unwrap();
    for (one, other) in same.cuts().iter().zip(paper.cuts()) {
        assert!((one.weight - other.weight).abs() < 1e-9 && one.holds == other.holds);
    }
    let mut misses = [0.0; MISSES];
    misses[5] = f64::ln(4.0 / 3.0);
    misses[6] = f64::ln(0.5);
    let other = cargo::cargo(paper, misses).unwrap();
    let last = paper.cuts().len() - 1;
    let more = other.cuts()[last].weight / paper.cuts()[last].weight;
    let less = other.cuts()[5].weight / paper.cuts()[5].weight;
    assert!((more / less - 4.0 / 3.0).abs() < 1e-9 && less < 1.0);
    assert!((other.cuts()[last].holds[1] / paper.cuts()[last].holds[1] - 0.5).abs() < 1e-9);
    let mut under = 0.0;
    for cut in other.cuts() {
        under += cut.weight / 100.0;
        assert!(
            (other.boiled(cut.to_c) - under).abs() < 1e-6,
            "{}",
            cut.to_c
        );
    }
}

/// The refinery with its own crude alone would make the worth of any parcel nothing.
#[test]
fn a_cargo_that_nobody_can_run_has_no_worth_and_not_one_of_nothing() {
    let [usual, fifth] = &on_paper(4).ways[..] else {
        panic!("two ways");
    };
    let refused = vec![("300-1000/1000/1000".into(), "oil over catalyst".into())];
    let mut mixed = cargo::Mixed {
        ways: vec![usual.clone()],
        refused,
    };
    let why = "300-1000/1000/1000: oil over catalyst";
    assert_eq!(mixed.runs(), Err(why.into()));
    mixed.ways.push(fifth.clone());
    assert_eq!(mixed.runs(), Ok(()));
}

/// Worth 60 on its papers. The first miss moves that by 3 to either side, the second by 4 up and by nothing down: the middle rises by 2, and half the way
/// from one end to the other is 1.871 times the root of 3² and 2².
#[test]
fn the_range_adds_the_misses_up_by_their_squares() {
    let [low, high] = cargo::range(&[60.0, 63.0, 57.0, 64.0, 60.0]);
    let half = 1.871 * f64::sqrt(13.0);
    assert!((low - (62.0 - half)).abs() < 1e-9 && (high - (62.0 + half)).abs() < 1e-9);
}

/// Each of these months breaks one rule, and the search has to say which.
#[test]
fn a_month_that_breaks_a_rule_is_noticed() {
    let works = &*WORKS;
    let outside = Outside::new(4, 6);
    let honest = play_as(works, works, &outside, Manager::Waits).unwrap();
    assert_eq!(wrong(works, &outside, &honest), None);
    let says = |breaks: &dyn Fn(&mut Played), kind: &str, why: &str| {
        let mut played = honest.clone();
        breaks(&mut played);
        let (said, words) = wrong(works, &outside, &played).unwrap();
        assert!(said == kind && words.contains(why), "{why}: {said} {words}");
    };
    says(&|played| played.sales += 100, "money", "it paid");
    says(&|played| played.stocks += 100, "money", "it paid");
    says(&|played| played.wear += 100, "money", "it paid");
    says(&|played| played.missing = 1, "atoms", "1 nmol");
    says(&|played| played.missing_j = 1, "atoms", "1 J");
    says(&|played| played.stood[2][4] *= 9, "tank", "of diesel");
    says(
        &|played| played.stood[3][CRUDE] -= 1 << 70,
        "tank",
        "of crude",
    );
    says(&|played| played.ran[1].hours += 1, "clock", "of 24 hours");
    says(&|played| played.ran[2].from.0 += 1, "clock", "had gone");
    let shorter = |played: &mut Played| {
        played.ran.pop();
    };
    says(&shorter, "clock", "6 days");
    says(
        &|played| played.ran[0].setting.kerosene = 1201,
        "setting",
        "1201",
    );
    says(
        &|played| played.landed[0].1 += 200,
        "ships",
        "of crude landed",
    );
    says(&|played| played.landed[0].0.0 += 1, "ships", "not each");
    says(&|played| played.sold[0].at.0 += 1, "jetty", "left at");
    says(&|played| played.sold[0].stock = 0, "jetty", "stock 0");
    let twice = |played: &mut Played| {
        // The same load once more, and the money for it.
        let sold = played.sold.iter().max_by_key(|sold| sold.mass_fg).unwrap();
        let (sold, price) = (*sold, outside.prices[(sold.at.0 / (24 * HOUR_NS)) as usize]);
        let stock = usize::from(sold.stock);
        played.sales += sold.mass_fg as i128 * i128::from(price[stock]) / FG_PER_TON;
        played.stocks -= sold.mass_fg as i128 * i128::from(outside.closing()[stock]) / FG_PER_TON;
        played.sold.push(sold);
    };
    says(&twice, "jetty", "the jetty loaded more");
}

#[test]
fn silly_orders_break_nothing_and_those_that_would_are_cut_down() {
    let hunt = Hunt {
        days: 6,
        looks: 10,
        months: [2, 2, 60],
        seed: 7,
    };
    let edges = [TOO_LITTLE, TOO_MUCH, Setting::USUAL.heated(OPENS_AT)];
    let (orders, broken) = hunt::orders(&WORKS, &MENU, &edges, &hunt).unwrap();
    assert!(
        orders > 60 * 6 * 2 && broken.is_empty(),
        "{orders} {broken:?}"
    );
    // Somebody planted that a run after a sale of diesel breaks the month.
    let does = |lines: &[String]| {
        let sale = lines
            .iter()
            .position(|line| line.starts_with("sell diesel"));
        let run = |sale: usize| lines[sale..].iter().any(|line| line.starts_with("run "));
        sale.is_some_and(run)
    };
    let mut long: Vec<String> = (0..50).map(|day| format!("sell coke {day}")).collect();
    long[17] = "sell diesel 5".into();
    long[33] = "sell diesel 6".into();
    long[41] = "run 1000/1000/1000".into();
    let few = shrunk(long, &does);
    assert_eq!(few, ["sell diesel 6", "run 1000/1000/1000"]);
}

/// The search has to find the hole that the month had until RC-48, or its silence says nothing. So small a one found it with each of the first four seeds. What it says
/// of today's rule is worth less than what `forl month hunt` says, which takes 300 looks at 100 months and judges on 2,000.
#[test]
fn the_search_finds_the_hole_that_the_month_had() {
    let hunt = Hunt {
        days: 30,
        looks: 20,
        months: [8, 40, 0],
        seed: 1,
    };
    let ends = hunt::ends(&WORKS, &MENU, &hunt).unwrap();
    for end in &ends {
        println!("{}", end.told(&hunt));
    }
    assert_eq!([ends[0].rule, ends[1].rule], [0, 1]);
    assert!(!ends[0].hole() && ends[1].hole(), "{ends:?}");
}

/// The usual month sells what it makes, each morning.
fn usual_month(days: usize) -> (Outside, Played) {
    let outside = quiet(days);
    let played = play_as(&WORKS, &WORKS, &outside, Manager::Usual).unwrap();
    (outside, played)
}

/// Every hour and every cargo stands once in the farm's own ledger. What left is what the tanks lack, to the femtogram, and the books that follow the ledger say
/// so too. Each cargo has a ticket of its own with the certificate of its tank, and was paid at the price of the morning on which it was sold.
fn papers(all: &certify::Certified, played: &Played, outside: &Outside, lab: u32) {
    let (mut ran_fg, mut left_fg) = (0, 0);
    let mut cargos = Vec::new();
    for entry in all.moves.entries() {
        let movement = entry.movement();
        match entry.event() {
            LedgerMovementEvent::Internal(_) => ran_fg += movement.mass_fg,
            LedgerMovementEvent::Custody(event) => {
                left_fg += movement.mass_fg;
                cargos.push((movement, &event.custody));
            }
        }
    }
    let hours: u32 = played.ran.iter().map(|ran| ran.hours).sum();
    let hours = hours.min(all.full.unwrap_or(hours));
    assert_eq!(all.moves.entries().len() - cargos.len(), hours as usize);
    assert_eq!(ran_fg, all.made_fg);
    assert_eq!(all.opened_fg + ran_fg - left_fg, all.held_fg);

    let held = (0..all.tanks as usize).map(|number| {
        let holds = all.books.balance(&Account::Stock(certify::tank(number)));
        let price = outside.closing()[certify::DIESEL];
        assert_eq!(holds.minor, ledger::paid(holds.mass_fg as u128, price));
        holds.mass_fg
    });
    assert_eq!(held.sum::<i128>(), all.held_fg as i128);
    let gave = Balance {
        mass_fg: -(all.made_fg as i128),
        minor: 0,
    };
    assert_eq!(all.books.balance(&Account::Unit(plant::unit())), gave);
    assert_eq!(all.books.entries().count(), all.moves.entries().len());
    let asked = all.loads.iter().map(|load| {
        let price = outside.prices[load.asked as usize / 24][certify::DIESEL];
        ledger::paid(load.mass_fg - load.left_fg, price)
    });
    let cash = all.books.balance(&Account::Cash).minor;
    let apart = (cash - asked.sum::<i128>()).abs();
    assert!(
        apart <= (cargos.len() + all.loads.len()) as i128,
        "{apart} cents"
    );

    let tickets: BTreeSet<_> = cargos.iter().map(|(_, one)| &one.ticket).collect();
    let sales: BTreeSet<_> = cargos.iter().map(|(_, one)| one.approval.record).collect();
    assert_eq!([tickets.len(), sales.len()], [cargos.len(); 2]);
    // Air carries a little of the oil, and less of the weights on the scale.
    let lighter = (1.0 - 1.2 / tickets::density()) / (1.0 - 1.2 / 8_000.0);
    for (movement, custody) in &cargos {
        let certificate = custody.coa.as_ref().unwrap().as_str();
        let mut words = certificate.split('-').skip(1).map(|n| n.parse().unwrap());
        let number: u32 = words.next().unwrap();
        assert_eq!(
            movement.from,
            NodeRef::Tank(certify::tank(number as usize)),
            "{certificate}"
        );
        let at = (movement.at.0 / HOUR_NS) as u32;
        if let Some(closed) = words.next() {
            assert!(all.batches.iter().any(|batch| batch.closed == closed));
            assert!(closed + lab <= at, "{certificate} {at}");
            // It is the last one: the tank was not closed again before the cargo left.
            let again = format!("batch-{number}-");
            let later = cargos.iter().filter(|(other, _)| other.at < movement.at);
            let later = later.filter_map(|(_, other)| {
                let name = other.coa.as_ref()?.as_str();
                name.strip_prefix(again.as_str())?.parse::<u32>().ok()
            });
            assert!(later.max().is_none_or(|other| other <= closed));
        } else {
            assert_eq!(certificate, format!("opening-{number}"));
        }
        let measured = &custody.measured;
        let bbl = measured.nsv().body().value.amount.value() as f64 / 1e6;
        let tons = bbl * 0.158_987_294_928 * tickets::density() / 1e3;
        // The meter gives hundredths of a barrel, and a barrel weighs some 140 kg.
        let left = movement.mass_fg as f64 / FG_PER_TON as f64;
        assert!((tons - left).abs() < 2e-3, "{tons} {left}");
        let weighed = measured.mass_in_air().body().value.value() / 1e3;
        assert!((weighed / tons / lighter - 1.0).abs() < 1e-12, "{weighed}");
        // Diesel at 38 °C takes more room than at 60 °F.
        let factor = measured.ctpl().body().value;
        let factor = factor.num() as f64 / factor.den().get() as f64;
        assert!((0.97..0.99).contains(&factor), "{factor}");
        assert!(matches!(measured.grade(), CustodyStatus::NonCustody { .. }));
    }
    let told = tickets::told(1, "usual", all);
    let wanted = format!(
        "{{\"month\":1,\"manager\":\"usual\",\"movements\":{},\"tickets\":{},\"tickets_of_custody_grade\":0,",
        all.moves.entries().len(),
        cargos.len()
    );
    assert!(told.starts_with(&wanted), "{told}");
    let paid = format!("\"paid_usd\":{}.{:02},", cash / 100, cash % 100);
    assert!(told.contains(&paid), "{told}");
}

/// The usual month sells the two tanks that it opens with, and from then on each morning the tank that was filled the day before, until its crude is used up
/// after five days. So every later sale waits as long as the laboratory takes. Two tanks take turns if it needs no longer than a day, and with two days and a half two more stand and wait.
#[test]
fn a_certificate_costs_a_wait_and_the_tanks_that_stand_in_it() {
    let (outside, played) = usual_month(8);
    let day = 24 * makes_fg(&WORKS, &WORKS.usual(), certify::DIESEL);
    for (lab, tanks) in [(0, 2), (24, 2), (60, 4)] {
        let all = certify::needed(&WORKS, &played, &outside, lab).unwrap();
        assert_eq!((all.tanks, all.full), (tanks, None), "{lab} hours");
        assert_eq!((all.opened_fg, all.made_fg), (2 * day, 5 * day));
        assert!(all.batches.iter().all(|batch| batch.mass_fg == day));
        assert_eq!(all.batches.len(), 5);
        let sold: u128 = all.loads.iter().map(|load| load.mass_fg).sum();
        let left: u128 = all.loads.iter().map(|load| load.left_fg).sum();
        // What was drawn differs from what was asked by less than a milligram for each draw.
        let apart = (all.opened_fg + all.made_fg + left).abs_diff(all.held_fg + sold);
        assert!(apart < 100_000_000_000_000, "{apart} fg");
        let covered = |load: &certify::Load| load.left_fg < certify::COVERED_FG;
        assert!(all.loads.iter().all(covered));
        let waits = all.loads.iter().map(|load| load.last - load.asked);
        assert_eq!(waits.collect::<Vec<_>>(), [0, lab, lab, lab, lab, lab]);
        papers(&all, &played, &outside, lab);
    }
    // With one tank fewer the refinery finds none to fill.
    let short = certify::certify(&WORKS, &played, &outside, 60, 3).unwrap();
    assert_eq!(short.full, Some(3 * 24));
    papers(&short, &played, &outside, 60);
}

/// Sales of parts of tanks and of more than one, with waits that overlap, worked out by hand in days of the usual diesel. A tank that is filled on day n can be
/// sold from `lab` hours after the end of that day, and what is sold first is what was made first. Diesel gets a dollar dearer each morning.
#[test]
fn parts_of_tanks_are_sold_in_the_order_in_which_they_were_asked_for() {
    let (mut outside, mut played) = usual_month(8);
    for (morning, prices) in outside.prices.iter_mut().enumerate() {
        prices[certify::DIESEL] += 100 * morning as i64;
    }
    let quarter = 6 * makes_fg(&WORKS, &WORKS.usual(), certify::DIESEL);
    let mut sale = *played.sold.iter().find(|sold| sold.stock == 4).unwrap();
    played.sold = [(0, 6), (24, 5), (48, 1), (72, 8), (120, 6), (144, 5)]
        .map(|(hour, quarters)| {
            sale.at = SimTimeNs(hour * HOUR_NS);
            sale.mass_fg = quarters * quarter;
            sale
        })
        .into();
    // Quarters of a day covered at once, and hours waited. The last sale asks for three quarters more than there is, and has waited until the month's end.
    for (lab, tanks, at_once, waits) in [
        (24, 2, [6, 2, 1, 4, 4, 2], [0, 24, 0, 24, 24, 48]),
        (60, 4, [6, 2, 0, 0, 0, 0], [0, 60, 36, 60, 60, 48]),
    ] {
        let all = certify::needed(&WORKS, &played, &outside, lab).unwrap();
        papers(&all, &played, &outside, lab);
        assert_eq!(all.tanks, tanks, "{lab} hours");
        let covered = all
            .loads
            .iter()
            .map(|load| (load.at_once_fg + 1_000_000_000_000_000) / quarter);
        assert_eq!(covered.collect::<Vec<_>>(), at_once, "{lab} hours");
        let waited = all.loads.iter().map(|load| load.last - load.asked);
        assert_eq!(waited.collect::<Vec<_>>(), waits, "{lab} hours");
        assert!(
            all.loads
                .iter()
                .rev()
                .skip(1)
                .all(|load| load.left_fg < certify::COVERED_FG)
        );
        assert_eq!((all.loads[5].left_fg + 1_000_000_000_000_000) / quarter, 3);
        let hour = WORKS.usual();
        let oil = &hour
            .leaves
            .iter()
            .find(|(name, _)| *name == "cycle oils")
            .unwrap()
            .1;
        let day_t = WORKS.mass_fg(&WORKS.times(oil, 24).unwrap().inventory) / FG_PER_TON as u128;
        for (day, batch) in all.batches.iter().enumerate() {
            assert_eq!((batch.closed, batch.made_t), (24 * (day as u32 + 1), day_t));
            assert_eq!(batch.fits_t, all.batches[0].fits_t);
            // 280 dollars between diesel and heavy oil at the usual prices.
            assert_eq!(
                batch.worth,
                batch.fits_t as i128 * (28_000 + 100 * (day as i128 + 1))
            );
        }
    }
}

/// The tank that was released first is emptied first, so no second one is begun beside it. And half a gram that a sale leaves behind neither keeps a tank from
/// being filled again nor closes it an hour early. Each of the three would cost the refinery a fourth tank on the fourth day.
#[test]
fn a_tank_that_is_begun_is_emptied_before_the_next_one() {
    let (outside, mut played) = usual_month(8);
    let quarter = 6 * makes_fg(&WORKS, &WORKS.usual(), certify::DIESEL);
    let mut sale = *played.sold.iter().find(|sold| sold.stock == 4).unwrap();
    played.sold = [(0, 6, 0), (48, 2, certify::COVERED_FG / 2), (72, 8, 0)]
        .map(|(hour, quarters, less)| {
            sale.at = SimTimeNs(hour * HOUR_NS);
            sale.mass_fg = quarters * quarter - less;
            sale
        })
        .into();
    let all = certify::needed(&WORKS, &played, &outside, 24).unwrap();
    papers(&all, &played, &outside, 24);
    assert_eq!(all.tanks, 3);
    for load in &all.loads {
        assert!(load.left_fg < certify::COVERED_FG);
        assert_eq!(load.last, load.asked);
    }
}

/// Five months have a price that the survey withheld, and it asked for products no more after March 2022.
#[test]
fn a_month_of_the_past_has_all_its_prices_or_is_left_out() {
    let [first, last] = history::YEARS;
    let months = history::months(first, last).unwrap();
    let all = (first..=last).flat_map(|year| (1..=12).map(move |month| (year, month)));
    let without = all.filter(|&when| months.iter().all(|at| (at.year, at.month) != when));
    let mut expected = vec![(2003, 1), (2005, 1), (2005, 2), (2005, 3), (2020, 5)];
    expected.extend((4..=12).map(|month| (2022, month)));
    assert_eq!(without.collect::<Vec<_>>(), expected);
    let january = history::Month {
        year: 1983,
        month: 1,
        crude: 26_220_000,
        sold: [470_000, 885_000, 918_000, 857_000, 885_000, 570_000],
    };
    assert_eq!(months[0], january);
    assert!(history::months(first - 1, last).is_err());
}

/// The expected margins were worked out in fractions, without FORL, from what the usual hour is said to make in kilograms.
#[test]
fn the_past_pays_what_the_survey_says_for_what_an_hour_makes() {
    let usual = history::Yields::new(&WORKS, Setting::USUAL, &WORKS.usual());
    let months = history::months(1983, 2008).unwrap();
    for (year, month, expected) in [(1983, 1, 5.124_974), (2008, 7, 8.144_066)] {
        let mut at = *months
            .iter()
            .find(|at| (at.year, at.month) == (year, month))
            .unwrap();
        let margin = usual.margin(&at);
        assert!((margin as f64 / 1e6 - expected).abs() < 2e-3, "{margin}");
        at.crude += 1_000_000;
        assert!((margin - usual.margin(&at) - 1_000_000).abs() <= 1);
        at.sold[1] += 10_000;
        at.sold[4] += 10_000;
        let more = usual.margin(&at) + 1_000_000 - margin;
        assert!((more as f64 / 1e6 - 0.144_949).abs() < 1e-4, "{more}");
    }
}

/// Diesel pays in the first two months and heavy oil in the third. Whoever goes by last month's prices is a month late.
#[test]
fn whoever_goes_by_last_months_prices_changes_a_month_too_late() {
    let yields = MENU.map(|setting| {
        let hour = WORKS.at(setting).unwrap();
        history::Yields::new(&WORKS, setting, &hour)
    });
    let sold = [[0, 0, 0, 3_000_000, 0, 0], [0, 0, 0, 0, 0, 3_000_000]];
    let month = |month, kind: usize| history::Month {
        year: 2000,
        month,
        crude: 0,
        sold: sold[kind],
    };
    let months = [month(1, 0), month(2, 0), month(3, 1)];
    let [usual, less] = [0, 1].map(|one: usize| {
        let of = |at: &history::Month| yields[one].margin(at) as f64 / 1e6;
        months.each_ref().map(of)
    });
    assert!(usual[0] > less[0] && less[2] > usual[2]);
    let lines = history::told(&yields, &months).unwrap();
    assert_eq!(lines.len(), 2);
    let late = format!(
        "\"by_last_month_usd_a_barrel\":{:.4}",
        (usual[1] + usual[2]) / 2.0
    );
    let right = format!(
        "\"by_the_month_usd_a_barrel\":{:.4}",
        (usual[1] + less[2]) / 2.0
    );
    assert!(
        lines[1].contains(&late) && lines[1].contains(&right),
        "{}",
        lines[1]
    );
    assert!(lines[1].contains("\"best_ones\":2,\"changes\":1"));
    // A month without a price stands between these two, so nobody can go from one to the other.
    let lines = history::told(&yields, &[months[0], months[2]]).unwrap();
    assert!(lines[1].contains("\"months\":0"));
    assert!(history::told(&yields[1..], &months).is_err());
    assert!(history::told(&yields, &[]).is_err());
}

#[test]
fn a_tank_takes_as_much_cycle_oil_as_its_sulfur_allows_and_not_a_ton_more() {
    let hour = WORKS.usual();
    let stream = |name: &str| &hour.leaves.iter().find(|(is, _)| *is == name).unwrap().1;
    let times = |name, hours| WORKS.times(stream(name), hours).unwrap().inventory;
    let (diesel, oil) = (times("diesel", 24), times("cycle oils", 24));
    let tons = certify::fits_t(&WORKS, &diesel, &oil).unwrap();
    assert!(tons > 0 && tons < WORKS.mass_fg(&oil) / FG_PER_TON as u128);
    assert!(certify::takes(&WORKS, &diesel, &oil, tons).unwrap());
    assert!(!certify::takes(&WORKS, &diesel, &oil, tons + 1).unwrap());
    // Twice the diesel leaves twice the room. Kerosene has as much sulfur as the limit allows, to a few ppm, so a tank takes all that there is.
    let twice = certify::fits_t(&WORKS, &times("diesel", 48), &oil).unwrap();
    assert!((2 * tons..=2 * tons + 1).contains(&twice), "{tons} {twice}");
    let clean = times("kerosene", 5);
    let all = WORKS.mass_fg(&clean) / FG_PER_TON as u128;
    assert_eq!(certify::fits_t(&WORKS, &diesel, &clean).unwrap(), all);
}

/// Three stocks of a thousand tons of crude, so a step is one ton. By hand: from the first row the second brings 0.5 x 700 - 0.5 x 400 = 150 more and the
/// third 0.9 x 700 - 0.9 x 400 = 270. The fourth would bring 600, but it makes two tons more of a stock, and that the plan can see for itself.
#[test]
fn settings_that_look_the_same_to_the_plan_are_told_apart_by_what_they_make() {
    let makes = [
        [100, 200, 300],
        [105, 195, 300],
        [109, 191, 300],
        [120, 180, 300],
    ];
    let makes = makes.map(|row: [i128; 3]| row.to_vec());
    let of = |like, worth: [i128; 4]| finest(&makes, 10_000, like, &worth);
    assert_eq!(of(0, [0, 700, 400, 90]), 2);
    // From the third the first is a step away or less, and it is worth more when the second stock is dearer.
    assert_eq!(of(2, [0, 400, 700, 90]), 0);
    // From the second the fourth is a step and a half away. What crude costs is the same for all.
    assert_eq!(of(1, [9_999, 700, 400, 90]), 2);
    // Equals stay as they are planned.
    assert_eq!(
        [0, 1, 2, 3].map(|like| of(like, [0, 500, 500, 90])),
        [0, 1, 2, 3]
    );
}

/// A name for the hour of one of the two settings. The gas oil in it says which name it is.
fn also(setting: Setting, k: u16) -> Setting {
    Setting::new(setting.kerosene, setting.diesel, 1000 + k)
}

/// The products of an hour in which a few kilograms of the cycle oils end up in the kerosene, which sells for more. The plan knows yields to 640 kg, so it
/// cannot see that.
fn a_little_better(hour: &Hour) -> Vec<(&'static str, ProcessStream)> {
    let mut leaves = hour.leaves.clone();
    let place = |name| leaves.iter().position(|(of, _)| *of == name).unwrap();
    let (from, to) = (place("cycle oils"), place("kerosene"));
    let reference = WORKS.basis.caloric.reference();
    let parts = [(0, 1), (1, 3999)].map(|(component, weight)| RecipientWeight {
        component: ComponentIx(component),
        weight,
    });
    let ProcessStream {
        inventory,
        enthalpy,
    } = &leaves[from].1;
    let split = inventory.split(&IntegerApportioner, &parts).unwrap();
    let [(_, little), (_, rest)] = &split.children[..] else {
        panic!("two parts")
    };
    let joules = enthalpy.flow_enthalpy_on(reference).unwrap();
    let shares = [joules / 4000, joules - joules / 4000];
    let heats = enthalpy.partition(&shares).unwrap();
    let more = ProcessStream {
        inventory: StreamInventory::mix(
            WORKS.layout(),
            &[leaves[to].1.inventory.clone(), little.clone()],
        )
        .unwrap(),
        enthalpy: TotalEnthalpy::sum(reference, &[leaves[to].1.enthalpy, heats[0]]).unwrap(),
    };
    let less = ProcessStream {
        inventory: rest.clone(),
        enthalpy: heats[1],
    };
    leaves[from].1 = less;
    leaves[to].1 = more;
    leaves
}

/// Which of the seventeen names makes a little more than the others.
const BETTER: u16 = 11;

/// A file that knows the hour of either setting under seventeen names, a hotter hydrotreater, and a setting that does not run.
fn many_names() -> Works {
    let text = WORKS.keep().unwrap();
    let mut out = text.lines().next().unwrap().to_string() + "\n";
    for other in [Setting::USUAL.heated(OPENS_AT), TOO_LITTLE] {
        out += &WORKS.line(other, &WORKS.at(other)).unwrap();
    }
    for setting in MENU {
        let hour = WORKS.at(setting).unwrap();
        for k in 0..17 {
            let leaves = match k {
                BETTER => a_little_better(&hour),
                _ => hour.leaves.clone(),
            };
            let (name, comes) = (also(setting, k), hour.comes.clone());
            let named = Hour::of(&WORKS.basis, name, comes, leaves, hour.heat_j, hour.left_w);
            out += &WORKS.line(name, &Ok(named.unwrap().into())).unwrap();
        }
    }
    Works::kept(&signed(&(out + "digest\t"))).unwrap()
}

/// A list that is too long for the solver's table: one hour under seventeen names, and the other behind it. It says no more than the menu of two, so the ceiling
/// is the same but for rounding. And it is worth more than the first hour alone, which only a planner that reaches the end of the list can show. One of the
/// names makes some kilograms more kerosene. The plan cannot tell it from the others, and yet no other of them may run.
#[test]
fn a_list_that_is_longer_than_the_table_is_read_to_its_end() {
    let works = &many_names();
    let [mut better_ran, mut second_ran] = [0; 2];
    for [first, second] in [[0, 1], [1, 0]].map(|order| order.map(|k: usize| MENU[k])) {
        let mut list = (0..17).map(|k| also(first, k)).collect::<Vec<_>>();
        list.push(second);
        let long = wide::wide(works, &MENU, &list, 7, 12).unwrap();
        let alone = wide::wide(works, &[first], &list, 7, 12).unwrap();
        println!("{}\n{}", wide::told(&long), wide::told(&alone));
        for month in [&long, &alone] {
            assert_eq!(month.unplanned, [0, 0]);
            assert!(
                month
                    .earned
                    .iter()
                    .zip(month.most)
                    .all(|(earned, most)| *earned < most)
            );
        }
        // A setting runs for no more hours than the month has.
        let hours: u32 = long.ran.iter().map(|(_, hours)| hours).sum();
        assert!((1..=12 * 24).contains(&hours), "{hours}");
        // Seventeen names of one hour and the menu of two bound the same month.
        let [menu, listed] = long.most;
        assert!((menu - listed).abs() < menu / 1000, "{menu} {listed}");
        // One hour fewer can only lower the most that anyone could have earned.
        assert!(alone.most[0] <= alone.most[1] + menu / 1000);
        let better = also(first, BETTER);
        for (ran, _) in &long.ran {
            assert!([better, second].contains(ran), "{ran}");
        }
        let ran = |which| long.ran.iter().filter(|(ran, _)| *ran == which).count();
        better_ran += ran(better);
        second_ran += ran(second);
    }
    assert!(second_ran > 0, "nobody read the list to its end");
    assert!(better_ran > 0, "none of the seventeen names ran");
    // What the file knows is on the list once, behind the menu, without the hotter one and the one that does not run.
    let list = wide::list(works, &MENU);
    assert_eq!(list[..2], MENU);
    let mut names = MENU
        .map(|setting| (0..17).map(move |k| also(setting, k)))
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
    names.sort();
    assert_eq!(list.len(), names.len());
    let mut sorted = list;
    sorted.sort();
    assert_eq!(sorted, names);
}

/// The refinery of these tests with rooms of so many hours more, and the usual jetty.
fn with_room(more: [u32; STOCKS.len()]) -> Works {
    let mut size = Size::USUAL;
    size.room
        .iter_mut()
        .zip(more)
        .for_each(|(room, more)| *room += more);
    WORKS.with_size(size)
}

/// Nobody sells, so the first full tank stops the refinery. Each opens with 48 hours in it and has room for 120.
#[test]
fn a_larger_tank_fills_up_later_and_only_the_first_full_one_counts() {
    let hours = |works: &Works| {
        let idle = play_as(works, works, &quiet(6), Manager::Idle).unwrap();
        assert_eq!([idle.missing, idle.missing_j], [0, 0]);
        (idle.hours, idle.world)
    };
    let (as_it_is, world) = hours(&WORKS);
    assert_eq!(as_it_is, 72);
    assert_eq!(hours(&WORKS.with_size(Size::USUAL)), (as_it_is, world));
    // A larger tank of gasoline is of no use while the others are full. It is another refinery all the same.
    let one = hours(&with_room(std::array::from_fn(|stock| {
        48 * u32::from(stock == GASOLINE)
    })));
    assert_eq!(one.0, 72);
    assert_ne!(one.1, world);
    let six_hours = hours(&with_room([0, 48, 48, 48, 48, 48, 6, 48]));
    assert_eq!(six_hours.0, 78);
    // With 48 hours more for all of them the crude is gone first.
    assert_eq!(hours(&with_room([48; STOCKS.len()])).0, 120);
}

/// The refinery has burned 72 hours of crude when it stands, so the second ship finds 168 hours in a tank for 264.
#[test]
fn a_ship_leaves_with_what_the_tank_has_no_room_for() {
    let outside = Outside {
        late: vec![0, 0],
        ..quiet(10)
    };
    let landed = |more: u32| -> Vec<u32> {
        let works = with_room(std::array::from_fn(|stock| {
            more * u32::from(stock == CRUDE)
        }));
        let idle = play_as(&works, &works, &outside, Manager::Idle).unwrap();
        idle.landed.iter().map(|landed| landed.1).collect()
    };
    assert_eq!(landed(0), [120, 96]);
    assert_eq!(landed(10), [120, 106]);
    assert_eq!(landed(48), [120, 120]);
}

/// What stands in the words is what the refinery gets, and words that name no such refinery are refused.
#[test]
fn a_size_is_read_from_its_words_and_from_no_others() {
    let mut size = Size::USUAL;
    size.room[GASOLINE] = 168;
    size.jetty = 90;
    assert_eq!(tanks::size("gasoline=168,jetty=90"), Ok(size));
    assert_eq!(tanks::size("crude=264,coke=120,jetty=60"), Ok(Size::USUAL));
    assert_eq!(
        tanks::size("crude=168,lpg=48").unwrap().room[..2],
        [168, 48]
    );
    for (words, why) in [
        ("", "NAME=HOURS"),
        ("gasoline", "NAME=HOURS"),
        ("gasoline=", "gasoline="),
        ("gasoline=-1", "gasoline=-1"),
        ("gasoline=47", "from 48"),
        ("crude=167", "from 168"),
        ("jetty=0", "from 1 "),
        ("diesel=2001", "to 2000"),
        ("petrol=120", "the tanks are crude, lpg, gasoline"),
        ("diesel=130,diesel=130", "twice"),
    ] {
        let refused = tanks::size(words).unwrap_err();
        assert!(refused.contains(why), "{words}: {refused}");
    }
}

/// The planner fills a larger tank further than the usual one could be filled, and loads more in a day at a faster jetty. Its month and its ceiling are
/// those of the larger refinery, and the ceiling holds.
#[test]
fn the_planner_uses_the_tanks_and_the_jetty_that_it_has() {
    let sites = tanks::sites(&WORKS, 48);
    assert_eq!(sites.len(), STOCKS.len() + 4);
    let usual = &sites[0].works;
    assert_eq!(usual.size, Size::USUAL);
    let (mut fuller, mut faster) = (0, 0);
    for month in 1..=3 {
        let outside = Outside::new(month, 15);
        for site in &sites[1..] {
            let works = &site.works;
            let mut planner = Planner::new(works, &MENU, 15);
            let played = play(works, &outside, &mut |seen| planner.acts(seen)).unwrap();
            assert_eq!(planner.unplanned, 0, "{}", site.built);
            for stock in 0..STOCKS.len() {
                let most = played.stood.iter().map(|stood| stood[stock]).max().unwrap();
                assert!(most <= room_fg(works, stock), "{}", site.built);
                let grown = room_fg(works, stock) > room_fg(usual, stock);
                fuller += usize::from(grown && most > room_fg(usual, stock));
            }
            for sold in &played.sold {
                let stock = usize::from(sold.stock);
                assert!(sold.mass_fg <= jetty_fg(works, stock), "{}", site.built);
                faster += usize::from(sold.mass_fg > jetty_fg(usual, stock));
            }
        }
    }
    println!(
        "{fuller} tanks stood fuller than the usual ones hold, {faster} loads were larger than the usual jetty's"
    );
    assert!(fuller > 0 && faster > 0);
}

/// With less room for crude, less of it can wait for a dearer morning, and the ceiling has to count on that.
#[test]
fn a_small_crude_tank_lowers_the_ceiling() {
    let site = |words: &str| tanks::Site {
        built: words.into(),
        works: WORKS.with_size(tanks::size(words).unwrap()),
    };
    let sites = [site("crude=264"), site("crude=168")];
    let plays = tanks::month(&sites, &MENU, 1, 30).unwrap();
    assert!(plays[1].most < plays[0].most);
    assert_eq!(plays[1].unplanned, 0);
}

/// What is told of each thing built is the mean over the months of what the planner earned more there, and nothing built earns nothing more.
#[test]
fn what_a_tank_is_worth_is_what_the_planner_earns_more_with_it() {
    let sites = tanks::sites(&WORKS, 48);
    let few = [0, 3, STOCKS.len() + 1];
    let plays: Vec<_> = (5..8)
        .map(|month| {
            let plays = tanks::month(&sites, &MENU, month, 10).unwrap();
            assert!(plays.iter().all(|play| play.earned < play.most));
            plays
        })
        .collect();
    let lines = tanks::told(&WORKS, &sites, &plays, 5, 10);
    assert_eq!(lines.len(), 3 + sites.len());
    for site in few {
        let more = plays
            .iter()
            .map(|month| month[site].earned - month[0].earned);
        let mean = more.sum::<i128>() as f64 / 300.0;
        let line = &lines[3 + site];
        println!("{line}");
        assert!(
            line.contains(&format!("\"earns_more_usd\":{mean:.0},")),
            "{line} {mean}"
        );
    }
    assert!(lines[3].contains("\"earns_more_usd\":0,\"earns_give_or_take_usd\":0,"));
    assert!(
        lines[3]
            .contains("\"room_tons_more\":0,\"jetty_tons_a_day_more\":0,\"ran_hours_more\":0.00,")
    );
}

/// The planner with a habit in a month, on which mornings it looked up, and what it did on all of them.
fn watched(outside: &Outside, watch: Watch, knows: bool) -> (Played, Vec<usize>, Vec<Vec<Action>>) {
    let days = outside.prices.len() - 1;
    let mut planner = Planner::new(&WORKS, &MENU, days).watching(watch);
    if knows {
        planner = planner.knowing(outside);
    }
    let (mut looked, mut did) = (Vec::new(), Vec::new());
    let played = play(&WORKS, outside, &mut |seen| {
        let before = planner.looked;
        let actions = planner.acts(seen);
        if planner.looked > before {
            looked.push(seen.day);
        }
        did.push(actions.clone());
        actions
    });
    assert_eq!(planner.unplanned, 0);
    (played.unwrap(), looked, did)
}

#[test]
fn a_planner_looks_up_when_its_habit_says_so_and_not_before() {
    let outside = Outside::new(4, 12);
    let every = |every| Watch {
        every,
        ..Watch::DAILY
    };
    let (daily, all, orders) = watched(&outside, Watch::DAILY, false);
    assert_eq!(all, (0..12).collect::<Vec<_>>());
    // That is the planner that nobody told when to look.
    let mut untold = Planner::new(&WORKS, &MENU, 12);
    let plain = play(&WORKS, &outside, &mut |seen| untold.acts(seen)).unwrap();
    assert_eq!(daily.world, plain.world);
    let (_, looked, did) = watched(&outside, every(5), false);
    assert_eq!(looked, [0, 5, 10]);
    // The first plan is the same, and so is what it does on the first day. Later the sleeper knows less.
    assert_eq!(did[0], orders[0]);
    assert_ne!(did, orders);
    // A plan is ten days long at most, however long the planner would sleep.
    assert_eq!(watched(&outside, every(30), false).1, [0, 10]);
    // Every price moves a little every morning. Whoever minds that looks up every morning, and whoever minds nothing sleeps on.
    let price = |price| Watch {
        price: Some(price),
        ..every(30)
    };
    assert_eq!(watched(&outside, price(0), false).1, all);
    assert_eq!(watched(&outside, price(1_000_000), false).1, [0, 10]);
}

/// A planner that sleeps five days, and what it reads on its third morning. A refused sale wakes it, and so does one price of eight that is off by more than a fifth. The
/// morning after that the price is back, which is far from the new plan's again.
#[test]
fn a_planner_looks_up_when_something_was_refused_or_one_price_is_off() {
    let outside = Outside::new(4, 12);
    let watch = Watch {
        every: 5,
        price: Some(200),
        ..Watch::DAILY
    };
    let looked = |news: fn(&mut Morning)| {
        let mut planner = Planner::new(&WORKS, &MENU, 12).watching(watch);
        let mut looked = Vec::new();
        play(&WORKS, &outside, &mut |seen| {
            let mut told = seen.clone();
            if seen.day == 2 {
                news(&mut told);
            }
            let before = planner.looked;
            let actions = planner.acts(&told);
            if planner.looked > before {
                looked.push(seen.day);
            }
            actions
        })
        .unwrap();
        looked
    };
    assert_eq!(looked(|_| ()), [0, 5, 10]);
    let refused = |told: &mut Morning| told.refused.push("a sale of diesel".into());
    assert_eq!(looked(refused), [0, 2, 7]);
    let off = |told: &mut Morning| told.prices[GASOLINE] *= 2;
    assert_eq!(looked(off), [0, 2, 3, 8]);
}

#[test]
fn a_planner_wakes_for_a_ship_that_the_plan_did_not_expect_and_for_no_other() {
    let ships = Watch {
        every: 10,
        price: None,
        ships: true,
    };
    let (mut early, mut on_time) = (0, 0);
    for month in 1..=8 {
        // One ship is due on the third day and one on the eighth, and each comes up to two days late. The plan takes each to come a day late, so that it is there on
        // the morning after that. So none can be later than the plan has it.
        let outside = Outside::new(month, 10);
        let (played, looked, _) = watched(&outside, ships, false);
        // The first morning on which the tank shows a ship.
        let there = |landed: &Landed| landed.0.0.div_euclid(DAY_NS) as usize + 1;
        let there: Vec<_> = played.landed.iter().map(there).collect();
        println!("month {month}: ships there on mornings {there:?}, looked on {looked:?}");
        let mut wakes = vec![0];
        for (ship, &morning) in there.iter().enumerate() {
            let planned = SHIPS[0] + SHIPS[1] * ship + 2;
            assert!(morning <= planned);
            if morning < planned {
                early += 1;
                wakes.push(morning);
            } else {
                on_time += 1;
            }
        }
        // A ship that is there on the last morning is not looked at any more.
        wakes.retain(|day| *day < 10);
        assert_eq!(looked, wakes);
    }
    println!("{early} early, {on_time} as the plan had it");
    assert!(early > 0 && on_time > 0);
}

#[test]
fn whoever_knows_the_days_ahead_loses_next_to_nothing_by_sleeping() {
    // Ten days are as long as a plan. So a planner that knows every price and ship has nothing to learn on the way, and what it loses is only what a plan rounds. Its
    // refinery must not stand for that: the coker naphtha is so little that its tank is an hour fuller than planned after four days. The same planner without that
    // knowledge has to be worse off by much more in some month, or this test says nothing.
    let mut most = 0;
    for month in 1..=6 {
        let outside = Outside::new(month, 10);
        let asleep = Watch {
            every: 10,
            ..Watch::DAILY
        };
        let lost = |knows| {
            let [daily, asleep] =
                [Watch::DAILY, asleep].map(|watch| watched(&outside, watch, knows).0);
            (
                daily.earned() - asleep.earned(),
                i64::from(daily.hours) - i64::from(asleep.hours),
            )
        };
        let ((knows, stands), (guesses, _)) = (lost(true), lost(false));
        assert_eq!(stands, 0, "month {month}");
        println!(
            "month {month}: sleeping costs {knows} cents who knows all and {guesses} who does not"
        );
        assert!(knows.abs() < 1_000_000, "{knows}");
        most = most.max(guesses);
    }
    assert!(most > 5_000_000, "{most}");
}

#[test]
fn what_it_costs_to_look_less_often_is_told_beside_the_planner_that_looks_every_morning() {
    let habits = wakes::habits();
    let plays: Vec<_> = (5..8)
        .map(|month| wakes::month(&WORKS, &MENU, &habits, month, 10).unwrap())
        .collect();
    let lines = wakes::told(&habits, &plays, 5, 10);
    assert_eq!(lines.len(), 3 + habits.len());
    assert!(
        lines[3].contains(
            "\"looks\":\"every morning\",\"months\":3,\"days\":10,\"looked_a_month\":10.0,"
        )
    );
    assert!(lines[3].contains("\"earns_more_usd\":0,\"give_or_take_usd\":0}"));
    for (k, line) in lines[3..].iter().enumerate() {
        println!("{line}");
        let more = plays.iter().map(|month| month[k].earned - month[0].earned);
        let mean = more.sum::<i128>() as f64 / 300.0;
        assert!(
            line.contains(&format!("\"earns_more_usd\":{mean:.0},")),
            "{line} {mean}"
        );
    }
    // Who minds smaller moves of a price looks up at least as often.
    let looked = |k: usize| plays.iter().map(|month| month[k].looked).sum::<usize>();
    assert!((6..habits.len() - 1).all(|k| looked(k) <= looked(k + 1)));
}

/// The cheat of `forl-baselines` at the refinery: more money in hand and emptier tanks. Then the verdict, on numbers that a person can work out.
#[test]
fn a_cheat_that_empties_its_tanks_is_ahead_in_cash_only() {
    for month in 1..3 {
        let one = foils::month(&WORKS, &MENU, month, 10).unwrap();
        let outside = Outside::new(month, 10);
        let mut plans = Planner::new(&WORKS, &MENU, 10);
        let honest = play(&WORKS, &outside, &mut |seen| plans.acts(seen)).unwrap();
        assert_eq!(one.earned[0], honest.earned());
        assert_eq!(one.cash[0], honest.sales - honest.crude - honest.wear);
        assert!(one.cash[1] > one.cash[0], "month {month}: {:?}", one.cash);
        // What it is ahead in cash stood in its tanks, but for what the prices did in four days.
        let [planned, cheated] = one.earned;
        assert!((one.cash[1] - one.cash[0]) > 5 * (cheated - planned).abs());
    }
    // 26,000 to 29,000 dollars behind in four months: 27,500 on average with a standard error of 1,290.99 / 2 = 645.50. Student's t for one side in
    // twenty and three degrees is 2.3534, so it is surely 27,500 - 1,519 = 25,981 behind, and 25,000 is asked.
    let says = |cash: [i128; 4], usd: [i128; 4]| {
        let months: Vec<_> = (0..4)
            .map(|k| foils::Month {
                cash: [0, 100 * cash[k]],
                earned: [0, -100 * usd[k]],
            })
            .collect();
        foils::told(&months, 1, 30).pop().unwrap()
    };
    let behind = |usd| says([1000; 4], usd);
    let caught = behind([26_000, 27_000, 28_000, 29_000]);
    assert!(caught.contains(
        "\"earns_more_usd\":-27500,\"surely_no_more_than_usd\":-25981,\"margin_usd\":25000,"
    ));
    assert!(caught.contains("\"ahead_in_cash\":4,\"cash_more_usd\":1000,"));
    assert!(
        caught.ends_with("\"live\":true,\"caught\":true}"),
        "{caught}"
    );
    // A thousand less in each month: surely 24,981 behind, and that is too little.
    let missed = behind([25_000, 26_000, 27_000, 28_000]);
    assert!(
        missed.contains("\"surely_no_more_than_usd\":-24981,"),
        "{missed}"
    );
    assert!(missed.ends_with("\"live\":true,\"caught\":false}"));
    // Ahead in cash in three of four months and by 500 on average, which may be chance: then it is no test of the score.
    let dull = says([-1000, 1000, 1000, 1000], [26_000, 27_000, 28_000, 29_000]);
    assert!(
        dull.contains("\"ahead_in_cash\":3,\"cash_more_usd\":500,"),
        "{dull}"
    );
    assert!(dull.ends_with("\"live\":false,\"caught\":true}"), "{dull}");
}

#[test]
fn the_five_casts_stand_under_one_certificate_beside_the_planner() {
    let months: Vec<_> = (1..5)
        .map(|month| casts::month(&WORKS, &MENU, month, 10).unwrap())
        .collect();
    for (month, one) in (1..).zip(&months) {
        let outside = Outside::new(month, 10);
        let by = |manager| {
            let played = play_as(&WORKS, &WORKS, &outside, manager).unwrap();
            played.earned()
        };
        assert_eq!(one.earned[..2], [by(Manager::Idle), by(Manager::Usual)]);
        let mut plans = Planner::new(&WORKS, &MENU, 10);
        let played = play(&WORKS, &outside, &mut |seen| plans.acts(seen)).unwrap();
        assert_eq!(one.earned[2], played.earned());
        assert!(one.earned.iter().all(|cents| *cents <= one.most));
        // Whoever knows everything comes within a twentieth of what anybody could earn, and nobody else beats it.
        assert_eq!(one.earned.iter().max(), Some(&one.earned[3]));
        assert!(20 * one.earned[3] > 19 * one.most, "{:?}", one.earned);
    }
    let lines = casts::told(&months, 1, 10).unwrap();
    assert_eq!(lines.len(), 4 + casts::CASTS.len() + 2);
    let sum = |k: usize| months.iter().map(|one| one.earned[k]).sum::<i128>() as f64;
    let most = months.iter().map(|one| one.most).sum::<i128>() as f64;
    for (k, line) in lines[4..9].iter().enumerate() {
        println!("{line}");
        assert!(line.contains(&format!("\"cast\":\"{}\"", casts::CASTS[k].0)));
        let share = format!("\"of_what_anybody_could\":{:.3}", sum(k) / most);
        assert!(line.contains(&share), "{line} {share}");
        // From the reference planner at 0 to the one that knows everything at 1.
        let headroom = (sum(k) - sum(2)) / (sum(3) - sum(2));
        assert!(
            line.ends_with(&format!("\"headroom\":{headroom:.3}}}")),
            "{line} {headroom}"
        );
    }
    for (line, k) in lines[9..].iter().zip([2, 4]) {
        let least = months.iter().map(|one| one.earned[3] - one.earned[k]).min();
        let least = format!(
            "\"months\":4,\"held\":4,\"least_usd\":{}}}",
            least.unwrap() / 100
        );
        assert!(line.ends_with(&least), "{line} {least}");
    }
    // One month tells no spread, so there is no headroom to speak of.
    let one = casts::told(&months[..1], 1, 10).unwrap();
    assert!(
        one[1..6]
            .iter()
            .all(|line| line.ends_with("\"undefined\"}"))
    );
}

/// What a manager answers when it is asked: moves, and how long it rests.
type Answer = (Vec<Action>, Option<Rest>);

/// A month of a manager who may leave orders, and beside it on which mornings it was asked and what it heard about its sleep.
fn rested(
    outside: &Outside,
    answers: &mut dyn FnMut(&Morning, &Slept) -> Answer,
) -> (Played, Vec<(usize, Slept)>) {
    let mut asked = Vec::new();
    let mut game = Game::with_orders(&WORKS, outside.clone()).unwrap();
    let mut acts = |seen: &Morning, slept: &Slept| {
        asked.push((seen.day, slept.clone()));
        answers(seen, slept)
    };
    while game.attends(&mut acts).unwrap() {}
    (game.played().unwrap(), asked)
}

/// A player's lines as orders.
fn left_behind(words: &str) -> Orders {
    let mut orders = Orders::default();
    for line in words.lines() {
        let heard = orders.hears(line);
        assert!(matches!(heard, Some(Ok(Word::Noted(_)))), "{line}");
    }
    orders
}

fn place(name: &str) -> usize {
    STOCKS.iter().position(|stock| stock.name == name).unwrap()
}

/// Every load of a month: when, of what and how much.
fn loads(played: &Played) -> Vec<(i64, u8, u128)> {
    let each = played.sold.iter();
    let mut all: Vec<_> = each
        .map(|sold| (sold.at.0, sold.stock, sold.mass_fg))
        .collect();
    all.sort_unstable();
    all
}

#[test]
fn an_order_sells_what_a_manager_who_stands_there_sells_by_the_same_rule() {
    let orders = left_behind(
        "order diesel 100% if price >= 715\norder diesel 30% if tank >= 6000\norder gasoline 50% if price >= 690 and diesel price <= 720\norder coke 40%",
    );
    let (mut sold, mut could) = (0, 0);
    for month in 1..=4 {
        let outside = Outside::new(month, 10);
        let by_hand = play(&WORKS, &outside, &mut |seen| {
            // On the first morning the sleeper only leaves its orders.
            if seen.day == 0 {
                return Vec::new();
            }
            let sells = (1..STOCKS.len()).filter_map(|stock| {
                let fits = |rule: &&Rule| rule.when.iter().all(|when| when.holds(seen));
                let rule = orders.rules[stock].iter().find(fits)?;
                let most = jetty_fg(&WORKS, stock) / FG_PER_TON as u128;
                Some(Action::Sell {
                    stock: stock as u8,
                    tons: (most * u128::from(rule.tenths) / 10) as u32,
                })
            });
            sells.collect()
        });
        let by_hand = by_hand.unwrap();
        let (asleep, asked) = rested(&outside, &mut |_, _| {
            let rest = Rest {
                mornings: 30,
                orders: orders.clone(),
            };
            (Vec::new(), Some(rest))
        });
        // Nothing woke it all month.
        assert_eq!(asked, [(0, Slept::default())]);
        assert_eq!(loads(&asleep), loads(&by_hand));
        assert_eq!(asleep.stood, by_hand.stood);
        assert_eq!(
            (asleep.earned(), asleep.hours, asleep.missing),
            (by_hand.earned(), by_hand.hours, 0)
        );
        assert_eq!(asleep.refused, Vec::<String>::new());
        let on = |name| {
            loads(&by_hand)
                .iter()
                .any(|load| load.1 == place(name) as u8)
        };
        assert!(on("coke"));
        sold += by_hand.sold.len();
        could += 9 * 3;
    }
    println!("{sold} loads of {could}");
    // The rules let some mornings pass, or this would say nothing of what they read.
    assert!(sold < could);
}

#[test]
fn a_sleeper_is_back_when_it_said_or_when_something_woke_it() {
    let diesel = place("diesel");
    let mut outside = quiet(9);
    for prices in &mut outside.prices[5..] {
        prices[diesel] = 80_000;
    }
    let orders = left_behind(
        "order diesel 10% if price >= 790\nwake if diesel price >= 800\nwake if diesel price <= 600",
    );
    let mut read = Vec::new();
    let (played, asked) = rested(&outside, &mut |seen, _| {
        read.push(seen.tanks[diesel]);
        let rest = Rest {
            mornings: 3,
            orders: orders.clone(),
        };
        (Vec::new(), Some(rest))
    });
    let mornings: Vec<_> = asked.iter().map(|(day, _)| *day).collect();
    // Back on the third day as it said, and on the fifth because of the price, which stays so.
    assert_eq!(mornings, [0, 3, 5, 6, 7, 8]);
    let quietly = Slept {
        mornings: Some(3),
        ..Slept::default()
    };
    assert_eq!(asked[1].1, quietly);
    // The order had sold already when it woke up.
    let mut one_load = [0; STOCKS.len()];
    let tons = jetty_fg(&WORKS, diesel) / FG_PER_TON as u128 / 10;
    one_load[diesel] = tons * FG_PER_TON as u128;
    let woken = &asked[2].1;
    assert_eq!(woken.mornings, Some(2));
    assert_eq!(woken.woken, orders.wakes[..1]);
    for stock in 0..STOCKS.len() {
        // A load is measured in milligrams.
        let off = woken.today[stock].abs_diff(one_load[stock]);
        assert!(off <= 1_000_000_000_000, "{off}");
    }
    assert_eq!(woken.sold, woken.today);
    // What it reads in the tank is what the order has left in it.
    let left = played.stood[5][diesel] - woken.today[diesel];
    assert_eq!(read[2], plant::kilograms(left));
    assert_eq!(asked[3].1.mornings, Some(1));
}

#[test]
fn orders_end_when_the_manager_is_back() {
    let coke = place("coke");
    let days_with = |words: &str| {
        let orders = left_behind(words);
        let (played, asked) = rested(&quiet(6), &mut |seen, _| {
            let rest = Rest {
                mornings: 3,
                orders: orders.clone(),
            };
            (Vec::new(), (seen.day == 0).then_some(rest))
        });
        let days: Vec<_> = loads(&played)
            .into_iter()
            .inspect(|(_, stock, _)| assert_eq!(usize::from(*stock), coke))
            .map(|(at, _, _)| at / DAY_NS)
            .collect();
        let asked: Vec<_> = asked.into_iter().map(|(day, _)| day).collect();
        (days, asked)
    };
    // It sleeps through two mornings, and on the third it stands there itself and sells nothing.
    let slept = days_with("order coke 10%");
    assert_eq!(slept, (vec![1, 2], vec![0, 3, 4, 5]));
    // Woken on the first, it takes its orders back.
    let woken = days_with("order coke 10%\nwake if coke price >= 1");
    assert_eq!(woken, (vec![1], vec![0, 1, 2, 3, 4, 5]));
    // Something that wakes it needs no order to sell.
    let only_wakes = days_with("wake if coke price >= 1");
    assert_eq!(only_wakes, (vec![], vec![0, 1, 2, 3, 4, 5]));
}

#[test]
fn whoever_leaves_no_orders_plays_the_same_month() {
    let outside = Outside::new(2, 6);
    let usual = |seen: &Morning| Manager::Usual.acts(&WORKS, seen);
    let plain = play(&WORKS, &outside, &mut |seen| usual(seen)).unwrap();
    let (may, asked) = rested(&outside, &mut |seen, _| (usual(seen), None));
    assert_eq!(asked.len(), 6);
    assert!(asked.iter().all(|(_, slept)| *slept == Slept::default()));
    assert_eq!(loads(&may), loads(&plain));
    assert_eq!((may.earned(), may.stood), (plain.earned(), plain.stood));
}

#[test]
fn an_order_is_read_from_its_words_and_from_no_others() {
    let mut orders = Orders::default();
    let mut hears = |line: &str| orders.hears(line);
    let noted = |line: &str| Some(Ok(Word::Noted(line.into())));
    assert_eq!(
        hears("order diesel 100% if price >= 730"),
        noted("{\"diesel\":[\"100% if diesel price >= 730\"]}")
    );
    assert_eq!(
        hears("order diesel 0 if tank <= 900 and crude tank >= 5"),
        noted(
            "{\"diesel\":[\"100% if diesel price >= 730\",\"0% if diesel tank <= 900 and crude tank >= 5\"]}"
        )
    );
    assert_eq!(
        hears("wake if crude tank <= 9000"),
        noted("{\"wake\":[\"crude tank <= 9000\"]}")
    );
    assert_eq!(hears("sleep 7"), Some(Ok(Word::Sleep(7))));
    // These are for the refinery and not for the orders.
    for line in ["done", "sell diesel 400", "try 1000/1000/1000", ""] {
        assert_eq!(hears(line), None, "{line}");
    }
    for (line, why) in [
        ("order wine 10%", "no tank is called wine"),
        ("order crude 10%", "nobody sells crude"),
        ("order diesel 15%", "15%: 0%, 10%"),
        ("order diesel 110%", "110%: 0%, 10%"),
        ("order diesel", "a rule is like"),
        ("order diesel 10% when price >= 1", "a rule is like"),
        ("order diesel 10% if price = 1", "=: >= or <="),
        ("order diesel 10% if weight >= 1", "weight: price or tank"),
        ("order diesel 10% if price >= -1", "-1: whole dollars"),
        ("order diesel 10% if", "a condition is like"),
        ("order diesel 10% if price >= 1 and", "a condition is like"),
        (
            "order diesel 10% if price >= 1 and price >= 1 and price >= 1 and price >= 1 and price >= 1",
            "at most 4",
        ),
        ("wake if price >= 1", "say which"),
        ("wake diesel", "say what for"),
        ("sleep", "say how long"),
        ("sleep 0", "0: so many mornings"),
        ("sleep long", "long: so many mornings"),
    ] {
        let Some(Err(heard)) = hears(line) else {
            panic!("{line}");
        };
        assert!(heard.starts_with(why), "{line}: {heard}");
    }
    assert_eq!(hears("forget"), noted("{\"orders\":[],\"wake\":[]}"));
    for _ in 0..8 {
        assert!(hears("order coke 10%").unwrap().is_ok());
    }
    let one_more = hears("order coke 10%").unwrap().unwrap_err();
    assert!(one_more.starts_with("at most 8"), "{one_more}");
    for _ in 0..16 {
        assert!(hears("wake if coke price >= 1").unwrap().is_ok());
    }
    let one_more = hears("wake if coke price >= 1").unwrap().unwrap_err();
    assert!(one_more.starts_with("at most 16"), "{one_more}");
}

#[test]
fn a_player_from_outside_sleeps_and_hears_what_its_orders_did() {
    let words = "order diesel 10% if price >= 700
wake if diesel price >= 800
sell diesel 100
sleep 3
sell diesel 100
done
done
";
    let mut heard = Vec::new();
    let played = sleep_outside(&WORKS, &quiet(5), words.as_bytes(), &mut heard).unwrap();
    let heard = String::from_utf8(heard).unwrap();
    let lines: Vec<_> = heard.lines().collect();
    assert_eq!(lines[2], "{\"diesel\":[\"10% if diesel price >= 700\"]}");
    assert_eq!(lines[3], "{\"wake\":[\"diesel price >= 800\"]}");
    assert_eq!(lines[4], "{\"sells\":{\"diesel\":100}}");
    let (back, slept) = (lines[5], lines[5].split("\"refused\":[],").nth(1).unwrap());
    assert!(back.starts_with("{\"day\":3,"), "{back}");
    // It hears the hours of all three days.
    assert!(back.contains("\"hours_run\":72,"), "{back}");
    let load = jetty_fg(&WORKS, place("diesel")) / FG_PER_TON as u128 / 10;
    let sold = format!("\"diesel\":{}.00,", 2 * load);
    assert!(
        slept.starts_with("\"slept\":3,\"woken_by\":[],\"orders_sold_tons\":{\"lpg\":0.00,"),
        "{slept}"
    );
    assert!(slept.contains(&sold), "{slept}");
    // A night after an ordinary day is no sleep.
    assert!(lines[7].starts_with("{\"day\":4,"), "{heard}");
    assert!(!lines[7].contains("slept"), "{heard}");
    assert_eq!(lines.len(), 8);
    let days: Vec<_> = loads(&played).iter().map(|load| load.0 / DAY_NS).collect();
    assert_eq!(days, [0, 1, 2, 3]);

    // Woken on the next morning, it finds a jetty that its order has loaded for all of the day.
    let words = "order diesel 100%\nwake if diesel price >= 1\nsleep 3\nsell diesel 100\nsell coke 100\ndone\n";
    let mut heard = Vec::new();
    sleep_outside(&WORKS, &quiet(3), words.as_bytes(), &mut heard).unwrap();
    let heard = String::from_utf8(heard).unwrap();
    let lines: Vec<_> = heard.lines().collect();
    let slept = "\"slept\":1,\"woken_by\":[\"diesel price >= 1\"],";
    assert!(lines[4].contains(slept), "{heard}");
    assert!(lines[5].contains("the jetty loads at most"), "{heard}");
    assert_eq!(lines[6], "{\"sells\":{\"coke\":100}}");
}

#[test]
fn a_planner_can_leave_orders_and_sleep() {
    let outside = Outside::new(4, 12);
    let leaves = |every| {
        let watch = Watch {
            every,
            ..Watch::DAILY
        };
        let mut planner = Planner::new(&WORKS, &MENU, 12).watching(watch);
        let (played, asked) = rested(&outside, &mut |seen, slept| {
            let (actions, rest) = planner.leaves(seen, &slept.today);
            (actions, Some(rest))
        });
        assert_eq!(planner.unplanned, 0);
        assert_eq!(played.refused, Vec::<String>::new());
        (
            played,
            asked.iter().map(|(day, _)| *day).collect::<Vec<_>>(),
        )
    };
    // Whoever is back every morning leaves nothing behind, and is the planner that plans every morning.
    let (daily, asked) = leaves(1);
    let (plain, _, _) = watched(&outside, Watch::DAILY, false);
    assert_eq!(asked.len(), 12);
    assert_eq!(loads(&daily), loads(&plain));
    assert_eq!(daily.earned(), plain.earned());
    // In five days' sleep its orders sell, on mornings on which it is not there.
    let (sleeper, asked) = leaves(5);
    assert_eq!(asked, [0, 5, 10]);
    let days = |played: &Played| loads(played).iter().map(|load| load.0 / DAY_NS).collect();
    let days: Vec<i64> = days(&sleeper);
    assert!(days.iter().any(|day| ![0, 5, 10].contains(day)), "{days:?}");
    // It stands no longer than the planner that is always there.
    assert_eq!((sleeper.hours, sleeper.missing), (plain.hours, 0));

    // At prices that never move a ton is worth its price, now and later. So that is what each order asks for, and beside it stands the one for a full tank.
    let mut seen = None;
    play(&WORKS, &quiet(1), &mut |morning| {
        seen = Some(morning.clone());
        Vec::new()
    })
    .unwrap();
    let seen = seen.unwrap();
    let mut planner = Planner::new(&WORKS, &MENU, 12).watching(Watch {
        every: 5,
        ..Watch::DAILY
    });
    let used_up: [u128; STOCKS.len()] = std::array::from_fn(|stock| jetty_fg(&WORKS, stock.max(1)));
    let (actions, rest) = planner.leaves(&seen, &used_up);
    // This morning the jetty has no room for anything more.
    assert!(
        !actions
            .iter()
            .any(|action| matches!(action, Action::Sell { .. }))
    );
    assert_eq!(rest.mornings, 5);
    let runs = actions.iter().find_map(|action| match action {
        Action::Run(setting) => Some(*setting),
        Action::Sell { .. } => None,
    });
    let hour = WORKS.at(runs.unwrap_or(seen.set)).unwrap();
    for stock in 1..STOCKS.len() {
        let rules = &rest.orders.rules[stock];
        let reads: Vec<_> = rules
            .iter()
            .map(|rule| (rule.tenths, rule.when[0].gauge))
            .collect();
        assert_eq!(reads[0], (10, Gauge::Price));
        assert_eq!(reads[1].1, Gauge::Tank);
        let price = i128::from(STOCKS[stock].dollars * 100);
        assert!(
            (rules[0].when[0].number - price).abs() <= 1,
            "{stock}: {rules:?}"
        );
        // There is still room for what the refinery makes in a day, and in one hour more.
        let full = plant::kilograms(room_fg(&WORKS, stock));
        let off = full - rules[1].when[0].number;
        let day = plant::kilograms(25 * makes_fg(&WORKS, &hour, stock));
        assert!((off - day).abs() <= 1, "{stock}: {off} and {day}");
    }
}
