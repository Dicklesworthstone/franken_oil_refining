//! A season's past stays under its digests and costs nothing more with every month (RC-18.4).
//!
//! The digests that keep a history agree with all its entries: a build with debug assertions checks that whenever one is used, and the thousand
//! random seasons of `rc_19_fuzz` run that way, with their refused moves. That no entry can change, go missing or move without another digest is a
//! property of `forl_types::History`, tested there. Here and in the unit tests of `orders`, `wakes` and `settlement::period` it is shown for
//! each history of this crate that it is under the digest of what holds it.
#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/provisional_endurance.rs"]
mod endurance;

use endurance::digested;
use endurance::season::{Call, DAY_NS, Event, Landed, Loaded, Materials, Offered, Plant, opening, perform, script, season};
use forl_clock::{ClockName, PriorityOrder, SimTimeNs};
use forl_flowsheet::network::{Stop, WorkMeter, WorkUnits};
use forl_gym_contract::observation_types::{Digest32, SeatId, WorldId};
use forl_gym_contract::{BranchId, SeasonId, WorldRunner};
use forl_types::ReferenceKind;
use forl_world::decisions::DecisionAdapter;
use forl_world::provisional::{Opening, ProvisionalRunner, SyntheticPlant};
use forl_world::scheduling::OperationalDriver;
use forl_world::wakes::{NativeWakeRuntime, WakeRuntimeLimits, WakeSeat};
use std::collections::BTreeMap;

const MONTH: usize = 30;

/// The scripted seats do the same on the same days of every month, but a cargo may come late and a tank may hold more kinds of oil. So the number
/// of digests may differ a little. What one digest reads may not grow with the past: after two months, a state that lists it would be many times
/// as long.
#[test]
fn a_late_day_digests_no_more_than_an_early_one() {
    let m = Materials::new();
    let days = digested(&m, 1, "scripted", 2 * MONTH as i64 + 6, 1).unwrap();
    let cost = |from: usize| {
        let mut sum: BTreeMap<_, [u64; 2]> = BTreeMap::new();
        for (&tag, &[made, bytes]) in days[from..from + 4].iter().flatten() {
            let row = sum.entry(tag).or_default();
            row[0] += made;
            row[1] += bytes;
        }
        sum
    };
    let (early, late) = (cost(2), cost(2 + 2 * MONTH));
    let digests = |cost: &BTreeMap<_, [u64; 2]>| cost.values().map(|row| row[0]).sum::<u64>();
    assert!(digests(&late) * 10 < digests(&early) * 11, "{} digests, then {}", digests(&early), digests(&late));
    let longer: Vec<_> = late
        .iter()
        .map(|(tag, &row)| (tag, early.get(tag).copied().unwrap_or(row), row))
        .filter(|(_, [made, bytes], [late_made, late_bytes])| late_bytes * made * 5 > bytes * late_made * 6)
        .collect();
    assert!(longer.is_empty(), "digests and bytes of four days, early and late: {longer:?}");
}

struct Unlimited;
impl WorkMeter for Unlimited {
    fn charge(&mut self, _: WorkUnits) -> Result<(), Stop> {
        Ok(())
    }
    fn remaining(&self) -> WorkUnits {
        WorkUnits(u64::MAX)
    }
}

/// One wake at each of these clocks' words, one after the other. In the end nothing waits, and the seat has used as many wakes in every case.
fn after_wakes(clocks: [&str; 4]) -> Digest32 {
    let clock = |name: &str| ClockName::parse(name).unwrap();
    let seat = SeatId::parse("seat-planner").unwrap();
    let priority = PriorityOrder::canonical(vec!["Planner".into()]).unwrap();
    let planner = WakeSeat {
        seat: seat.clone(),
        role: "Planner".into(),
        clocks: vec![clock("day"), clock("week")],
        budget_per_season: 10,
    };
    let world = WorldId::parse("world-history-test").unwrap();
    let mut wakes = NativeWakeRuntime::new(world, SimTimeNs(0), priority, vec![planner], WakeRuntimeLimits::default()).unwrap();
    for (at, name) in (1..).zip(clocks) {
        let mut asked = wakes.request_clock(&seat, SimTimeNs(at), &clock(name), &mut Unlimited).unwrap();
        let event = asked.events.remove(0);
        wakes.handle(event.key(), event.within(), event.payload(), &mut Unlimited).unwrap();
    }
    wakes.evaluator_digest()
}

#[test]
fn any_change_changes_head() {
    let whole = after_wakes(["day"; 4]);
    assert_eq!(after_wakes(["day"; 4]), whole);
    for at in 0..4 {
        let mut other = ["day"; 4];
        other[at] = "week";
        assert_ne!(after_wakes(other), whole);
    }
}

#[test]
fn history_order_matters() {
    assert_ne!(after_wakes(["day", "week", "day", "day"]), after_wakes(["week", "day", "day", "day"]));
}

/// The host after the first two days of a season whose books are closed under these names. Nothing else differs, and no seat has answered since:
/// an answer holds the head of the state, which knows the names as well.
fn host_after_days_called(m: &Materials, names: [&str; 2]) -> Digest32 {
    let mut runner = ProvisionalRunner::new(|id: &SeasonId| {
        let mut opening: Opening<'_, Plant<'_>> = opening(m, id)?;
        opening.closes.sort();
        for ((_, period), name) in opening.closes.iter_mut().zip(names) {
            *period = ReferenceKind::parse(name).unwrap();
        }
        Some(opening)
    });
    runner.open(&season(), BranchId(0)).unwrap();
    for call in script(&[], true) {
        perform(&mut runner, &call).unwrap();
        if matches!(call, Call::Until(at) if at.0 == 2 * DAY_NS) {
            break;
        }
    }
    let host = runner.world().unwrap().driver();
    assert_eq!(host.closes().len(), 2);
    OperationalDriver::digest(host)
}

#[test]
fn the_host_remembers_which_periods_it_closed() {
    let m = Materials::new();
    let whole = host_after_days_called(&m, ["monday", "tuesday"]);
    assert_eq!(host_after_days_called(&m, ["monday", "tuesday"]), whole);
    for other in [["sunday", "tuesday"], ["monday", "sunday"], ["tuesday", "monday"]] {
        assert_ne!(host_after_days_called(&m, other), whole, "{other:?}");
    }
}

/// Two cargoes, two outages and two loads.
struct Record {
    landed: [Landed; 2],
    outside: [Offered; 2],
    loaded: [Loaded; 2],
}

/// Every field of every entry, and the order of the entries. What a cargo and an outage were is in the plant's digest, the loads are in the
/// control's.
#[test]
fn a_season_remembers_its_cargoes_its_loads_and_what_came_from_outside() {
    let m = Materials::new();
    let opening: Opening<'_, Plant<'_>> = opening(&m, &season()).unwrap();
    let digests = |change: fn(&mut Record)| {
        let [first, second] = [DAY_NS, 2 * DAY_NS].map(SimTimeNs);
        let mut record = Record {
            landed: [Landed(first, [5, 6]), Landed(second, [7, 8])],
            outside: [Offered(first, Event::Outage { hours: 5 }), Offered(second, Event::Outage { hours: 6 })],
            loaded: [(first, 3), (second, 4)].map(|(at, tank)| Loaded { at, tank, mass_fg: 5, on_grade: true }),
        };
        change(&mut record);
        let (mut plant, mut control) = (opening.plant.clone(), opening.control.clone());
        record.landed.into_iter().for_each(|entry| plant.landed.push(entry));
        record.outside.into_iter().for_each(|entry| plant.outside.push(entry));
        record.loaded.into_iter().for_each(|entry| control.loaded.push(entry));
        [SyntheticPlant::digest(&plant), DecisionAdapter::digest(&control)]
    };
    let whole = digests(|_| ());
    assert_eq!(digests(|_| ()), whole);
    let of_the_plant: [fn(&mut Record); 7] = [
        |record| record.landed.swap(0, 1),
        |record| record.landed[0].0.0 += 1,
        |record| record.landed[0].1[0] += 1,
        |record| record.landed[0].1[1] += 1,
        |record| record.outside.swap(0, 1),
        |record| record.outside[0].0.0 += 1,
        |record| record.outside[0].1 = Event::Outage { hours: 9 },
    ];
    let of_the_control: [fn(&mut Record); 5] = [
        |record| record.loaded.swap(0, 1),
        |record| record.loaded[0].at.0 += 1,
        |record| record.loaded[0].tank += 1,
        |record| record.loaded[0].mass_fg += 1,
        |record| record.loaded[0].on_grade = false,
    ];
    for (n, change) in of_the_plant.into_iter().enumerate() {
        let [plant, control] = digests(change);
        assert!(plant != whole[0] && control == whole[1], "change {n} of the plant");
    }
    for (n, change) in of_the_control.into_iter().enumerate() {
        let [plant, control] = digests(change);
        assert!(plant == whole[0] && control != whole[1], "change {n} of the control");
    }
}
