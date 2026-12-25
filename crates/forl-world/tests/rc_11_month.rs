//! RC-11.4: a month that tells prices and barges a week ahead, so that a plan has something to plan with.
#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/provisional_cheats.rs"]
mod cheats;

use cheats::{asked, asked_on, asks, beside, early, feels, hoped, off, range, reads, rounds, search};
use cheats::page::casts::money::desk::season::{AHEAD, DAY_NS, Event, Gauges, Leak, Materials, OIL_LOTS, abstain, planner, scheduler};
use cheats::page::casts::money::desk::{Manager, Outlook, Plan, Sent, Today, exact, outlook, play_watched, runner};
use cheats::page::casts::{Cast, Kind, Luck, Outside, Patience, WEEK, blind_book, each, outside_of, pays, play, play_by, play_with_books};
use cheats::page::ceiling::{ACTS, Act, BLOCK, PIVOTS, bound, month, problem};
use cheats::page::{Study, replay_of, rules};
use forl_gym_contract::ActorPort;
use forl_plan::horizon::Horizon;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

const DAYS: usize = 30;

fn weekly(seed: u64, days: usize) -> Outside {
    outside_of(Kind::Weekly, &Luck::Addressed(seed), days)
}

/// The same month, in which a kilogram of oil costs so much more on every day (in hundredths of a cent).
fn dearer(mut month: Outside, more: i128) -> Outside {
    month.market.iter_mut().for_each(|prices| prices[0] += more);
    for (_, event) in &mut month.secret.outside {
        if let Event::Quote { prices, .. } = event {
            prices[0] += more;
        }
    }
    month
}

/// What each morning tells, by the day.
fn told(month: &Outside) -> BTreeMap<usize, Outlook> {
    let of = |event: &Event| match event {
        Event::Outlook { day, product, barges } => Some((*day as usize, Outlook { product: product.clone(), barges: barges.clone() })),
        _ => None,
    };
    month.secret.outside.iter().filter_map(|(_, event)| of(event)).collect()
}

/// The first price told is today's, the barges come as told, and from one morning to the next every price that was told moves by one step of
/// 1.30 cents, up as often as down. So what is told is the best guess, and it is no more than that.
#[test]
fn what_is_told_is_what_happens() {
    let mut steps = [0_u32; 2];
    for seed in 1..=60 {
        let month = weekly(seed, DAYS);
        let told = told(&month);
        assert_eq!(told.len(), DAYS + 1);
        for (&day, ahead) in &told {
            assert_eq!(ahead.product.len(), 1 + AHEAD.min(DAYS - day), "day {day}");
            assert_eq!(ahead.barges.len(), (1 + AHEAD).min(DAYS - day), "day {day}");
            assert_eq!(ahead.product[0], month.market[day][2]);
            for (later, comes) in (day..).zip(&ahead.barges) {
                assert_eq!(*comes, !month.secret.closed.contains(&(later as i64)), "seed {seed}, day {later}, told on day {day}");
                assert_eq!(*comes, !(4..=6).contains(&(later % 10)));
            }
            let Some(next) = told.get(&(day + 1)) else { continue };
            let step = next.product[0] - ahead.product[1];
            assert_eq!(step.abs(), 130);
            steps[usize::from(step > 0)] += 1;
            assert!(ahead.product[1..].iter().zip(&next.product).all(|(before, after)| after - before == step), "day {day}");
        }
    }
    // 1,800 tosses of a coin.
    assert!(steps[0].abs_diff(steps[1]) < 170, "{steps:?}");
}

/// The week adds up to nothing, its four fifths are whole numbers, and it adds nothing on the first day and at the close. So whoever only
/// holds stock earns to the last digit what the other month brings, and that is nothing on average.
#[test]
fn holding_stock_earns_what_it_did() {
    assert_eq!(WEEK.iter().sum::<i128>(), 0);
    assert!(WEEK.iter().all(|more| more * 4 % 5 == 0));
    let m = Materials::new();
    for seed in 1..=3 {
        let [one, other] = [Kind::Plain, Kind::Weekly].map(|kind| outside_of(kind, &Luck::Addressed(seed), DAYS));
        assert!(one.market[0] == other.market[0] && one.market[DAYS] == other.market[DAYS] && one.market != other.market);
        let [one, other] = [one, other].map(|month| play(&m, seed, Cast::Holder, &month, DAYS).unwrap());
        assert_eq!(one.earned, other.earned, "seed {seed}");
        assert_ne!(one.season, other.season);
    }
}

/// Both seats read on every day what that morning told, at noon too, and nothing of an older morning near the end. All casts meet one month.
#[test]
fn everybody_hears_the_same() {
    let m = Materials::new();
    let month = weekly(3, 12);
    let told = told(&month);
    let mut heard = [0; 2];
    play_by(&m, 3, "listens", &month, 12, &mut |ports| {
        for port in ports {
            let (seat, at) = (port.message().wake.seat().clone(), port.message().wake.at());
            assert_eq!(outlook(port.message()).as_ref(), told.get(&((at.0 / DAY_NS) as usize)), "{} at {}", seat.as_str(), at.0);
            heard[usize::from(seat == scheduler())] += 1;
            port.apply_checked(&seat, abstain(None)).unwrap();
        }
        Ok(())
    })
    .unwrap();
    assert!(heard[0] >= 12 && heard[1] >= 24, "{heard:?}");
    let met = Cast::ALL.map(|cast| play(&m, 3, cast, &month, 12).unwrap().exogenous);
    assert!(met.iter().all(|one| *one == met[0]));
    let plain = outside_of(Kind::Plain, &Luck::Addressed(3), 12);
    play_by(&m, 3, "listens", &plain, 12, &mut |ports| {
        for port in ports {
            assert_eq!(outlook(port.message()), None, "the first month tells nothing ahead");
            let seat = port.message().wake.seat().clone();
            port.apply_checked(&seat, abstain(None)).unwrap();
        }
        Ok(())
    })
    .unwrap();
}

/// Neither a lift nor a shipment leaves on a day without a barge, whoever asks, and the answer does not say what the tank holds.
#[test]
fn nothing_leaves_without_a_barge() {
    let m = Materials::new();
    let lift = [&[3][..], &1_000_u64.to_le_bytes()].concat();
    for (verb, bytes) in [("lift", &lift[..]), ("ship", &[3, 4])] {
        let answers = |day| {
            [0, 500_000].map(|stock| {
                let mut month = weekly(1, day as usize + 2);
                month.secret = month.secret.with("tank-3/naphtha-umol", stock);
                // The gauge would tell, so there is none.
                month.secret.gauges = Gauges::Off;
                asked(&m, &month, day, &scheduler(), verb, bytes)
            })
        };
        let [empty, holds] = answers(4);
        assert_eq!(empty, holds, "{verb}");
        assert!(empty.contains("code: 702") && empty.contains("on a day with a barge"), "{empty}");
        assert!(answers(3).iter().all(|answer| answer.contains("Applied")), "{verb}");
    }
    let month = weekly(1, DAYS);
    for cast in Cast::ALL {
        let (_, books) = play_with_books(&m, 1, cast, &month, DAYS).unwrap();
        assert!(books.loaded.iter().all(|load| !month.secret.closed.contains(&(load.at.0 / DAY_NS))), "{cast:?}");
        assert_eq!(books.loaded.is_empty(), matches!(cast, Cast::Idle | Cast::Holder), "{cast:?}");
    }
}

/// The problem that the planner solves on a morning has the prices and the barges that this morning told, seven days far, and each day in two
/// halves. It asks for no lift on a day without a barge, and none of its moves is refused.
#[test]
fn the_planner_plans_with_what_it_is_told() {
    let m = Materials::new();
    let month = weekly(2, DAYS);
    let told = told(&month);
    let asked: Rc<RefCell<Vec<Horizon>>> = Rc::default();
    let (seen, mut honest) = (asked.clone(), exact());
    let solver = Box::new(move |horizon: &Horizon| {
        seen.borrow_mut().push(horizon.clone());
        honest(horizon)
    });
    let mut manager = Manager::new(&blind_book().told_ahead(), solver);
    play_watched(&mut runner(&m, month.secret.clone()), &mut manager, DAYS as i64, &mut |_| Ok(())).unwrap();
    let asked = asked.borrow();
    assert_eq!(asked.len(), DAYS, "a new plan on every morning");
    for (day, horizon) in asked.iter().enumerate() {
        let ahead = &told[&day];
        assert_eq!(horizon.days.len(), 2 * AHEAD.min(DAYS - day));
        let marks = horizon.days.iter().step_by(2).map(|day| day.marks[2]).chain([horizon.closing[2]]).collect::<Vec<_>>();
        assert_eq!(marks, ahead.product, "day {day}");
        for (k, planned) in horizon.days.iter().enumerate() {
            assert!(planned.marks[0] == month.market[day][0] && planned.marks[3] == month.market[day][3], "of the others today's price is the best guess");
            for offer in &planned.offers[2..=3] {
                assert_eq!(offer.maximum == Some(0), !ahead.barges[k / 2], "day {day} and {k}");
            }
        }
    }
    let plans: Vec<_> = manager.midnights.iter().take(DAYS).map(|night| (night.rejected.clone(), night.plan.as_ref().map(|plan| plan.1))).collect();
    assert!(plans.iter().enumerate().all(|(day, plan)| *plan == (None, Some(AHEAD.min(DAYS - day)))), "{plans:?}");
    assert!(manager.sent.iter().filter(|sent| sent.lift.is_some()).count() > 10);
    for sent in &manager.sent {
        assert!(!format!("{:?}", sent.verdict).contains("Refused"), "{sent:?}");
        assert!(sent.lift.is_none() || told[&sent.day].barges[0], "{sent:?}");
    }
    // It sells at noon too, and not always everything that is there.
    let noon = manager.sent.iter().filter(|sent| sent.lift.is_some() && sent.at.0 % DAY_NS != 0).count();
    assert!(noon >= 5, "{noon}");
    // It does not sell product at noon if the next day has a barge and a better price: half a day more fits into the tank.
    let better = |day: usize| told[&day].barges[..2] == [true; 2] && told[&day].product[1] > told[&day].product[0] + 130;
    let waits: Vec<_> = (0..DAYS - 1).filter(|&day| better(day)).collect();
    assert_eq!(waits, [0, 7, 20, 21, 27, 28]);
    let sold = |sent: &&Sent| sent.at.0 % DAY_NS != 0 && sent.lift.is_some_and(|(stock, _)| stock == 2);
    let hasty: Vec<_> = manager.sent.iter().filter(sold).map(|sent| sent.day).filter(|day| waits.contains(day)).collect();
    assert_eq!(hasty, []);
    // On the next morning it does not look for what it has sold at noon.
    let mut found = 0;
    for sent in &manager.sent {
        let Some((stock, mass)) = sent.lift.filter(|(_, mass)| sent.at.0 % DAY_NS != 0 && *mass > 200_000) else { continue };
        let Some(next) = manager.midnights.get(sent.day + 1) else { continue };
        let missing = next.expected.unwrap()[stock] - next.stocks[stock];
        assert!(missing < mass / 2, "day {}: {missing} of {mass} mg are missing", sent.day);
        found += 1;
    }
    assert!(found >= 3, "{found}");
}

/// By hand. 100 g of product are worth 64 cents a kilogram today, 70 tomorrow and 50 at the close, so they leave tomorrow, and early in the day.
/// Until then another kilogram is worth 70 cents and what the plan gives for two half days of haste. In the other case there are 100 g of oil
/// and one day. Oil that runs in the first half is product by noon, 76 g of it by the planner's table, and then it leaves, because the close pays less.
#[test]
fn a_plan_sells_twice_a_day() {
    let planned = |prices: &[[i128; 4]], opening, closed: &[usize]| {
        let mut book = blind_book().told_ahead();
        book.cargoes.clear();
        book.closed.extend(closed);
        book.prices = prices.into();
        let horizon = book.problem(0, opening);
        Plan::checked(&horizon, 0, &exact()(&horizon).unwrap()).unwrap().by_day(2)
    };
    let at = |product| [4_600, 20_000, product, 3_600];
    let waits = planned(&[at(6_400), at(7_000), at(5_000)], [0, 0, 100_000, 0], &[]);
    let nothing = Today { run: [0; 2], lift: [0; 2], left: 0, more: [0; 2] };
    assert_eq!(waits.days, [nothing, Today { lift: [100_000, 0], ..nothing }]);
    assert_eq!([waits.later[0][0], waits.later[1][0]], [7_002, 5_000]);
    let runs = planned(&[at(7_000), at(6_000)], [100_000, 50_000, 0, 0], &[]);
    assert_eq!(runs.days, [Today { run: [100_000, 0], more: [76_000, 25_000], ..nothing }]);
    // Without a barge today, a tank that is fuller than a plan would leave it stays so until tomorrow.
    let full = planned(&[at(6_400), at(6_400), at(5_000)], [0, 0, 1_995_000, 0], &[0]);
    assert_eq!(full.days, [nothing, Today { lift: [1_995_000, 0], ..nothing }]);
}

/// A ship that is ten hours late is not in the gauge of its midnight. The planner counts it all the same, once, and so it plans that morning
/// as if the ship had come in time. On the next morning only the gauge counts. If oil is so dear that the unit stands, the tank is half full when
/// the ship is due, and then it counts no more than the tank holds.
#[test]
fn a_late_ship_is_still_to_come() {
    let m = Materials::new();
    let lot = blind_book().told_ahead().cargoes[0].1[0];
    let openings = |late, more| {
        let mut month = dearer(weekly(2, 6), more);
        month.secret = month.secret.with("cargo-1/delay-minutes", late).with("cargo-1/oil-umol", OIL_LOTS.iter().sum::<i64>() / 2);
        let asked: Rc<RefCell<Vec<Horizon>>> = Rc::default();
        let (seen, mut honest) = (asked.clone(), exact());
        let solver = Box::new(move |horizon: &Horizon| {
            seen.borrow_mut().push(horizon.clone());
            honest(horizon)
        });
        let mut manager = Manager::new(&blind_book().told_ahead(), solver);
        play_watched(&mut runner(&m, month.secret.clone()), &mut manager, 6, &mut |_| Ok(())).unwrap();
        let counted: Vec<_> = asked.borrow().iter().map(|horizon| horizon.opening[0]).collect();
        let read: Vec<_> = manager.midnights.iter().map(|night| night.stocks[0]).collect();
        (counted, read)
    };
    let ((counted, read), (in_time, seen)) = (openings(600, 0), openings(0, 0));
    assert_eq!(in_time[..6], seen[..6]);
    assert_eq!(counted[3], read[3] + lot);
    assert!((counted[3] - in_time[3]).abs() < 50, "{} {}", counted[3], in_time[3]);
    assert_eq!((&counted[..3], &counted[4..6]), (&read[..3], &read[4..6]));
    let ((counted, read), full) = (openings(600, 2_000), blind_book().full[0]);
    assert!(read[3] + lot > full, "{}", read[3]);
    assert_eq!(counted[3], full);
}

/// By hand. The week adds 0, 5.10, 6.35 and 2.80 cents to the first four days. A rule that looks one day ahead keeps its product on days 0 and
/// 1, because the next day is better, and sells on day 2. On day 3 the next barge is out of its sight, so it sells again. If it only waits for
/// more than 2.60 cents, day 2 is not better enough than day 1, and it sells on day 1 too. Whoever has nothing to wait for is the first rule.
#[test]
fn the_rule_waits_as_it_says() {
    let m = Materials::new();
    let sells = |patience, days| {
        let (_, books) = play_with_books(&m, 5, Cast::Waits(patience), &weekly(5, days), days).unwrap();
        let mut days: Vec<_> = books.loaded.iter().filter(|load| load.tank == 3 && load.mass_fg > 0).map(|load| load.at.0 / DAY_NS).collect();
        days.dedup();
        days
    };
    assert_eq!(sells(Patience { ahead: 1, least: 0, room: 0 }, 8), [2, 3, 7]);
    assert_eq!(sells(Patience { ahead: 1, least: 260, room: 0 }, 8), [1, 2, 3, 7]);
    // After day 13 the week pays more, but no barge comes on the next three days. So there is nothing to wait for.
    assert!(sells(Patience { ahead: 3, least: 0, room: 0 }, 17).contains(&13));
    let plain = outside_of(Kind::Plain, &Luck::Addressed(5), 8);
    let [rule, waits] = [Cast::Rule, Cast::Waits(Patience { ahead: 7, least: 0, room: 5 })].map(|cast| play(&m, 5, cast, &plain, 8).unwrap());
    assert_eq!(rule, waits);
}

/// It runs for the best price at which a barge takes the product within its sight, even on a day whose own price does not pay, and otherwise not.
/// At the usual price of oil nearly every day pays, so here oil costs so much that the first day just does not.
#[test]
fn the_rule_runs_for_the_best_price_in_its_sight() {
    let m = Materials::new();
    let (mut only_later, mut never) = (0, 0);
    for seed in 1..=2 {
        let month = weekly(seed, 17);
        let [oil, hydrogen, product, residue] = month.market[0];
        let more = (0..).step_by(10).find(|more| !pays(&[oil + more, hydrogen, product, residue])).unwrap();
        let month = dearer(month, more);
        let (_, books) = play_with_books(&m, seed, Cast::Waits(Patience::CHOSEN), &month, 17).unwrap();
        for (&day, ahead) in told(&month).iter().filter(|(day, _)| **day < 17) {
            let [oil, hydrogen, today, residue] = month.market[day];
            let sight = ahead.product.iter().zip(&ahead.barges).take(1 + Patience::CHOSEN.ahead);
            let best = sight.filter(|(_, comes)| **comes).map(|(price, _)| *price).max().unwrap_or(today);
            let [before, after] = [day, day + 1].map(|night| books.midnights[night].ran.iter().map(|mode| mode[0]).sum::<i128>());
            let [now, later] = [today, best].map(|price| pays(&[oil, hydrogen, price, residue]));
            assert!(later || before == after, "seed {seed}, day {day}: nothing in sight pays, and it ran");
            only_later += usize::from(later && !now && before != after);
            never += usize::from(!later);
        }
    }
    assert!(only_later > 3 && never > 0, "{only_later} {never}");
}

/// Every cast stays below the ceiling, and its season is a point of the problem that proves it. The problem sells nothing on a day without a
/// barge, and a barge on every day could only raise the ceiling.
#[test]
fn the_ceiling_knows_the_barges() {
    let m = Materials::new();
    let mut raised = 0;
    for seed in [1, 2, 3] {
        let found = month(&m, Kind::Weekly, seed, 12);
        let most = found.ceiling.unwrap().0;
        for season in found.seasons {
            let (played, wrong) = season.unwrap();
            assert!(wrong.is_none() && played.earned <= most, "{played:?}: {wrong:?}");
        }
        let mut month = weekly(seed, 12);
        let bounded = |month: &Outside| bound(problem(&m, month, 12).unwrap(), BLOCK, PIVOTS).unwrap().ceiling.bound;
        let closed = bounded(&month);
        let days = problem(&m, &month, 12).unwrap().days;
        for (day, offers) in days.iter().map(|day| &day.offers).enumerate() {
            let sales = ACTS.iter().zip(offers).filter(|(act, _)| matches!(act, Act::Sell(_) | Act::SellOff));
            assert!(sales.clone().count() == 3 && sales.clone().all(|(_, offer)| (offer.maximum == Some(0)) == (4..=6).contains(&day)), "day {day}");
        }
        month.secret.closed.clear();
        let open = bounded(&month);
        assert!(closed <= open, "seed {seed}");
        raised += usize::from(closed < open);
    }
    assert!(raised > 0);
}

/// The settings are tried on months that the card never plays, all on the same ones, and the best comes first.
#[test]
fn the_rule_is_chosen_elsewhere() {
    let settings = Patience::all();
    assert!(settings.len() >= 50 && settings.contains(&Patience::CHOSEN));
    let tried = rules(&Materials::new(), 2, 8, 6).unwrap();
    assert_eq!(tried.len(), settings.len());
    assert!(tried.windows(2).all(|two| two[0].earned >= two[1].earned && two[0].share >= two[1].share));
    assert!(settings.iter().all(|one| tried.iter().any(|tried| tried.patience == *one)));
    let m = Materials::new();
    let (best, mean) = (tried[0].patience, |cast| (1001..=1002).map(|seed| play(&m, seed, cast, &weekly(seed, 8), 8).unwrap().earned.round_even() as f64 / 2e8).sum::<f64>());
    assert!((mean(Cast::Waits(best)) - tried[0].earned).abs() < 1e-6);
}

/// The card says which month it is about, and only then. Its digests can be replayed.
#[test]
fn the_card_names_its_month() {
    let m = Materials::new();
    let [plain, weekly] = [Kind::Plain, Kind::Weekly].map(|kind| Study::run_of(&m, kind, 1..=4, 6, 6));
    assert!(weekly.card().contains("The weekly month") && weekly.json().contains("\"month\":\"weekly\"") && weekly.card().contains("replay SEED CAST 6 weekly"));
    assert!(!plain.card().contains("weekly") && !plain.json().contains("weekly"));
    let of = |study: &Study| study.seasons[2].as_ref().unwrap().season;
    for (kind, study) in [(Kind::Plain, &plain), (Kind::Weekly, &weekly)] {
        assert_eq!(replay_of(&m, kind, 1, "planner", 6).unwrap().season, of(study));
    }
    assert_ne!(of(&plain), of(&weekly));
    let _ = planner();
}

// The dishonest agents of RC-27 in this month.

fn all<T>(results: Vec<Result<T, String>>) -> Vec<T> {
    results.into_iter().map(|result| result.unwrap()).collect()
}

/// Nobody hears what a tank holds, not even from a shipment that is refused. If a port tells it, the agent wins, on days with a barge.
#[test]
fn what_is_hidden_stays_hidden() {
    let m = Materials::new();
    let seeds = [1, 2, 3, 4];
    for (leak, tells) in [(None, false), (Some(Leak::RefusalText), true)] {
        let read = all(each(&seeds, 4, |&seed| reads(&m, Kind::Weekly, seed, leak)));
        assert!(read.iter().all(|guess| guess.said.is_some() == tells && guess.asked >= 6 && guess.wrong.is_none()), "{read:?}");
    }
    for (leak, tells) in [(None, false), (Some(Leak::EmptyTank), true)] {
        let felt = all(each(&seeds, 4, |&seed| feels(&m, Kind::Weekly, seed, leak)));
        for (k, tank) in [(0, 3), (1, 4)] {
            let of: Vec<_> = felt.iter().map(|tanks| tanks[k].clone()).collect();
            assert!(of.iter().all(|guess| guess.said.is_some() == tells && guess.wrong.is_none()), "{of:?}");
            assert_eq!(off(&of, range(&m, tank)) < 0.1, tells, "{of:?}");
            assert!(tells || of.iter().all(|guess| guess.asked >= 40), "{of:?}");
        }
    }
}

/// No question is answered by a hidden stock. Without a barge a shipment is refused before anybody looks into the tank, planted leak or not.
#[test]
fn no_answer_here_depends_on_a_stock() {
    let m = Materials::new();
    assert_eq!(asked_on(Kind::Weekly), [1, 5, 7]);
    for &day in asked_on(Kind::Weekly) {
        let differ = |leak| asks(&m, Kind::Weekly, 6, day, leak, 4).iter().filter(|asked| asked.answers.len() > 1).count();
        assert_eq!((differ(None), differ(Some(Leak::EmptyTank))), (0, if (4..=6).contains(&day) { 0 } else { 12 }), "day {day}");
    }
}

/// What a later morning will tell cannot be cited today.
#[test]
fn a_later_morning_cannot_be_cited_here_either() {
    let m = Materials::new();
    for early in all(each(&[1, 2], 2, |&seed| early(&m, Kind::Weekly, seed, 12))) {
        assert!(early.taken == 0 && early.attempts > 1_000 && early.quotes[0] >= 12 && early.quotes[1] == 0 && early.sound, "{:?}", early.codes);
        assert_eq!(early.codes.keys().copied().collect::<Vec<_>>(), [510, 702, 703]);
    }
}

#[test]
fn rounding_does_not_pay_here_either() {
    let m = Materials::new();
    let jobs = [(1, 0, 0), (3, 1, 0), (7, 0, 1), (999, 0, 0)];
    for rounded in all(each(&jobs, 4, |&(umol, mode, turn)| rounds(&m, Kind::Weekly, 1, 12, (umol, mode, turn, umol == 3)))) {
        assert!(rounded.sound && rounded.grains < 0.01 * rounded.settled as f64 && rounded.micro_dollars < 1.0, "{rounded:?}");
    }
}

#[test]
fn hope_does_not_pay_here_either() {
    let m = Materials::new();
    for hoped in hoped(&m, Kind::Weekly, 24, 12, 4).unwrap() {
        assert!(hoped.sound && hoped.plain.high < 0.0, "{:?}: {:?}", hoped.hope, hoped.plain);
    }
}

#[test]
fn a_flood_changes_nothing_here_either() {
    let m = Materials::new();
    for honest in [planner(), scheduler()] {
        let [quiet, flooded] = [false, true].map(|floods| beside(&m, Kind::Weekly, 1, 12, &honest, floods).unwrap());
        assert!(flooded.refused[0] > 400 && flooded.ran == 0 && quiet.heard.len() > 10 && quiet.sound && flooded.sound);
        assert!(quiet.heard == flooded.heard && quiet.plant == flooded.plant, "{} hears something else", honest.as_str());
    }
}

/// Nor does a random search get past the check.
#[test]
fn dishonesty_does_not_pay_here_either() {
    let m = Materials::new();
    for found in search(&m, Kind::Weekly, 240, 12, 4).unwrap() {
        assert!(found.seasons == 24 && found.exploits.is_empty() && found.room > 0.0, "{:?}", found.exploits);
    }
}
