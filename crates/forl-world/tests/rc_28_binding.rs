//! No single fact that a season opens with can change without a change of the world's digest (RC-28).
//!
//! `facts` takes an [`Opening`] apart, so a new field does not compile until it stands here. The test changes one fact after the other in twenty
//! random seasons and opens each again. The farm, the queue, the timeline and the order book have tests of the same kind in their own crates.
#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/provisional_endurance.rs"]
mod endurance;

use endurance::season::{
    FULL_RATE, Materials, Plant, Secret, knobs, opening_of, planner, scheduler, season, set_point,
};
use endurance::{Case, caps};
use forl_clock::{ClockName, ClockSchedule, ClockSet, SimTimeNs};
use forl_gym_contract::observation_types::{ChannelId, Digest32, SeatId, WorldId};
use forl_gym_contract::{
    BranchId, EnvelopeRef, OrderScope, SafeFallbackRef, SeasonId, WorldRunner,
};
use forl_observe::{ChannelDefinition, FreshnessPolicy};
use forl_types::{AccessClass, ClockDecl, ReferenceKind, SimDurationNs};
use forl_world::commands::CommandScope;
use forl_world::decisions::ResourceClaim;
use forl_world::orders::ScopeDefinition;
use forl_world::provisional::{Caps, Opening, ProvisionalRunner, ScopePlan, SeatPlan};
use std::collections::{BTreeMap, BTreeSet};

const HOUR_NS: i64 = 3_600_000_000_000;
const DAYS: i64 = 30;

type Season<'a> = Opening<'a, Plant<'a>>;
type Facts<'b> = Vec<(&'static str, Box<dyn FnOnce() + 'b>)>;

/// A clock of this name that no season has.
fn other(name: &str) -> ClockSchedule {
    ClockSchedule::fixed(
        ClockDecl::fixed(
            ClockName::parse(name).unwrap(),
            5 * HOUR_NS,
            SimDurationNs(0),
        )
        .unwrap(),
    )
    .unwrap()
}

fn of(text: &str) -> Digest32 {
    Digest32::of_content(text.as_bytes())
}

/// Everything that a season is opened with, each with a change that another season could have.
fn facts<'b>(opening: &'b mut Season<'_>) -> Facts<'b> {
    let Opening {
        world,
        state: _,   // Its stocks come from the hidden numbers, which `Secret` lists.
        plant: _,   // The same, and the made-up plant is this example's, not the crate's.
        control: _, // The same.
        channels,
        roles,
        seats,
        scopes,
        clocks,
        events,
        closes,
        end,
        caps,
    } = opening;
    let mut facts: Facts<'b> = vec![
        (
            "world",
            Box::new(move || *world = WorldId::parse("another-season").unwrap()),
        ),
        ("roles", Box::new(move || roles.swap(0, 1))),
        (
            "clocks",
            Box::new(move || *clocks = ClockSet::new(vec![other("ops")]).unwrap()),
        ),
        ("events", Box::new(move || drop(events.pop()))),
        ("end", Box::new(move || end.0 += 1)),
    ];
    let [
        ChannelDefinition {
            channel,
            access,
            freshness,
        },
        ..,
    ] = &mut channels[..]
    else {
        panic!("a season without channels")
    };
    facts.push((
        "channel",
        Box::new(move || *channel = ChannelId::parse("another-channel").unwrap()),
    ));
    facts.push((
        "channel's readers",
        Box::new(move || {
            *access = AccessClass::SeatRestricted([planner(), scheduler()].into());
        }),
    ));
    facts.push((
        "channel's freshness",
        Box::new(move || *freshness = FreshnessPolicy::MaxAgeNs(1)),
    ));
    let [(at, period), ..] = &mut closes[..] else {
        panic!("a season without a close")
    };
    facts.push(("time of a close", Box::new(move || at.0 += 1)));
    facts.push((
        "name of a close",
        Box::new(move || *period = ReferenceKind::parse("another-period").unwrap()),
    ));
    let Caps {
        orders,
        order_receipts,
        order_notices,
        wakes_ahead,
        wake_notices,
        wake_receipts,
    } = caps;
    for (name, cap) in [
        ("cap of the orders", orders),
        ("cap of the orders' receipts", order_receipts),
        ("cap of the orders' notices", order_notices),
        ("cap of the wakes ahead", wakes_ahead),
        ("cap of the wakes' notices", wake_notices),
        ("cap of the wakes' receipts", wake_receipts),
    ] {
        facts.push((name, Box::new(move || *cap += 1)));
    }
    // The scope names the first seat, so the second one changes its name.
    let [
        _,
        SeatPlan {
            seat,
            role,
            max_moves_per_wake,
            wakes_per_season,
            routine,
            on_request,
        },
    ] = &mut seats[..]
    else {
        panic!("two seats")
    };
    facts.push((
        "seat",
        Box::new(move || *seat = SeatId::parse("seat-another").unwrap()),
    ));
    facts.push(("seat's role", Box::new(move || *role = "Planner".into())));
    facts.push(("seat's moves", Box::new(move || *max_moves_per_wake += 1)));
    facts.push(("seat's wakes", Box::new(move || *wakes_per_season += 1)));
    facts.push((
        "seat's own clock",
        Box::new(move || *routine = vec![other("shift")]),
    ));
    facts.push((
        "seat's clock on request",
        Box::new(move || on_request.push(other("extra"))),
    ));
    let [
        ScopePlan {
            scope: CommandScope { definition, claims },
            clock,
        },
    ] = &mut scopes[..]
    else {
        panic!("one scope")
    };
    let ScopeDefinition {
        scope,
        seats,
        domains,
        actions,
        limits,
        fallback,
        fallback_action,
        reference_action,
        critical: _,
    } = definition;
    facts.push(("scope's clock", Box::new(move || *clock = other("hour"))));
    facts.push((
        "scope's claims",
        Box::new(move || claims.push(ResourceClaim::named("unit", "another"))),
    ));
    facts.push(("scope", Box::new(move || *scope = OrderScope(of("scope")))));
    facts.push((
        "scope's seats",
        Box::new(move || assert!(seats.insert(scheduler()))),
    ));
    facts.push((
        "scope's domain",
        Box::new(move || {
            for domain in domains.values_mut() {
                domain.max_age_ns += 1;
            }
        }),
    ));
    facts.push((
        "scope's actions",
        Box::new(move || actions.push(set_point(FULL_RATE / 3))),
    ));
    facts.push((
        "scope's envelope",
        Box::new(move || *limits = EnvelopeRef(of("limits"))),
    ));
    facts.push((
        "scope's fallback",
        Box::new(move || *fallback = SafeFallbackRef(of("fallback"))),
    ));
    facts.push((
        "fallback's action",
        Box::new(move || *fallback_action = set_point(FULL_RATE / 5)),
    ));
    facts.push((
        "reference action",
        Box::new(move || *reference_action = set_point(FULL_RATE / 6)),
    ));
    facts
}

/// The world's digest when the season has just opened, after this change.
fn opened(m: &Materials, secret: &Secret, change: impl Fn(&mut Season<'_>)) -> Digest32 {
    let mut runner = ProvisionalRunner::new(|id: &SeasonId| {
        let mut opening = opening_of(m, id, secret)?;
        change(&mut opening);
        Some(opening)
    });
    runner.open(&season(), BranchId(0)).unwrap();
    runner.world().unwrap().digest()
}

#[test]
fn one_field_changes_digest() {
    let m = Materials::new();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for seed in 1..=20 {
        let secret = Case::storm(seed, DAYS).secret(caps(DAYS));
        let before = opened(&m, &secret, |_| ());
        assert_eq!(before, opened(&m, &secret, |_| ()), "the same season twice");
        let mut opening = opening_of(&m, &season(), &secret).unwrap();
        let names: Vec<_> = facts(&mut opening)
            .into_iter()
            .map(|(name, _)| name)
            .collect();
        for (index, name) in names.iter().enumerate() {
            let after = opened(&m, &secret, |opening| facts(opening).swap_remove(index).1());
            assert_ne!(after, before, "season {seed}: {name} is free");
            *seen.entry((*name).into()).or_default() += 1;
        }
        for (index, knob) in knobs().into_iter().enumerate() {
            let mut other = secret.clone();
            other.hidden[index] += 1;
            assert_ne!(
                opened(&m, &other, |_| ()),
                before,
                "season {seed}: {} is free",
                knob.name
            );
            *seen.entry(knob.name).or_default() += 1;
        }
    }
    println!(
        "{} facts, {} changes",
        seen.len(),
        seen.values().sum::<usize>()
    );
    assert!(seen.values().all(|&seasons| seasons == 20), "{seen:?}");
    assert_eq!(seen.len(), 32 + knobs().len());
}

/// What is still to come is under the digest too: when it comes, what it is, and that it comes at all.
#[test]
fn what_is_still_to_come_counts() {
    use endurance::season::Event;
    let m = Materials::new();
    let at = |hour: i64| SimTimeNs(hour * HOUR_NS);
    let with = |outside: Vec<(SimTimeNs, Event)>| {
        opened(
            &m,
            &Secret {
                outside,
                ..Secret::usual()
            },
            |_| (),
        )
    };
    let cargo = |oil_umol, hydrogen_umol| Event::Cargo {
        oil_umol,
        hydrogen_umol,
    };
    let quote = |day, residue| Event::Quote {
        day,
        prices: [1, 2, 3, residue],
    };
    let outlook = |day, price, comes| Event::Outlook {
        day,
        product: vec![5, price],
        barges: vec![true, comes],
    };
    let seasons = [
        with(Vec::new()),
        with(vec![(at(30), cargo(1_000_000, 0))]),
        with(vec![(at(31), cargo(1_000_000, 0))]),
        with(vec![(at(30), cargo(1_000_001, 0))]),
        with(vec![(at(30), cargo(1_000_000, 1))]),
        with(vec![(at(30), Event::Outage { hours: 5 })]),
        with(vec![(at(30), Event::Outage { hours: 6 })]),
        with(vec![(at(30), quote(1, 4))]),
        with(vec![(at(30), quote(2, 4))]),
        with(vec![(at(30), quote(1, 5))]),
        with(vec![(at(30), outlook(1, 6, true))]),
        with(vec![(at(30), outlook(2, 6, true))]),
        with(vec![(at(30), outlook(1, 7, true))]),
        with(vec![(at(30), outlook(1, 6, false))]),
    ];
    assert_eq!(seasons.iter().collect::<BTreeSet<_>>().len(), seasons.len());
}
