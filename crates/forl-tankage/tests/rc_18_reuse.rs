//! An unchanged tank keeps its digest: it is right, a clone carries it, and a move that is undone brings it back (RC-18.3).
//!
//! `rc_18_random_moves` does a thousand random runs with every kept digest made again at each use.
mod support;

use forl_balance::IntegerApportioner;
use forl_tankage::{
    DrawFraction, MassEnvelope, OriginPolicy, SegregationRegistry, Tank, TankAvailability,
    TankContents, TankFarm, TankSeed, TankService, TankSpec,
};
use forl_types::{Digest32, Encoder, SimTimeNs, probe_digests};
use std::{cell::Cell, rc::Rc};
use support::{Fixture, class, tank};

const TANKS: u8 = 12;

/// Twelve tanks of mercury, of which one nanomole weighs one femtogram.
fn farm(f: &Fixture) -> TankFarm<'_> {
    let seeds = (1..=TANKS)
        .map(|number| TankSeed {
            spec: TankSpec {
                id: tank(number),
                service: TankService::Intermediate,
                segregation: class("clean"),
                envelope: MassEnvelope {
                    heel_fg: 0,
                    minimum_stock_fg: 0,
                    maximum_fg: 9_000_000_000_000,
                },
            },
            contents: TankContents::plain(f.mercury(1_000_000_000 * i64::from(number))),
        })
        .collect();
    let registry =
        SegregationRegistry::new(vec![class("clean")], vec![(class("clean"), class("clean"))])
            .unwrap();
    let policy = OriginPolicy {
        retention_numerator: 1,
        retention_denominator: 100,
        max_entries: 16,
    };
    TankFarm::new(&f.layout, &f.weights, registry, policy, seeds).unwrap()
}

/// How many digests of tanks, contents and farms `work` makes, without those that only check a kept one.
fn made<T>(work: impl FnOnce() -> T) -> (T, usize) {
    let count = Rc::new(Cell::new(0));
    let sink = Rc::clone(&count);
    let result = probe_digests(
        move |record| {
            let ours = record.tag.is_some_and(|tag| {
                tag.starts_with("forl.tankage.tank-state.")
                    || tag.starts_with("forl.tankage.contents.")
                    || tag.starts_with("forl.tankage.farm-state.")
            });
            sink.set(sink.get() + usize::from(ours && !record.verification));
        },
        work,
    );
    (result, count.get())
}

fn of(tag: &'static str, write: impl FnOnce(&mut Encoder)) -> Digest32 {
    let mut out = Encoder::new();
    write(&mut out);
    Digest32::of(tag, &out.into_bytes())
}

/// The digest of a tank of this farm, made from what the tank shows. This is the format of the tank's state, written a second time.
fn recomputed(tank: &Tank) -> Digest32 {
    let spec = tank.spec();
    let specification = of("forl.tankage.specification.provisional.v1", |out| {
        out.field(spec.id.as_str().as_bytes());
        // An intermediate.
        out.field(&[2]);
        out.field(spec.segregation.as_str().as_bytes());
        out.field(&spec.envelope.heel_fg.to_le_bytes());
        out.field(&spec.envelope.minimum_stock_fg.to_le_bytes());
        out.field(&spec.envelope.maximum_fg.to_le_bytes());
    });
    let contents = of("forl.tankage.contents.provisional.v1", |out| {
        out.field(tank.inventory().digest().as_bytes());
        // No origins.
        out.field(&[0]);
    });
    assert_eq!(tank.contents().digest(), contents);
    of("forl.tankage.tank-state.provisional.v3", |out| {
        out.field(specification.as_bytes());
        out.field(contents.as_bytes());
        out.field(&tank.mass_fg().to_le_bytes());
        out.field(&tank.generation().to_le_bytes());
        out.field(tank.quality_history_digest().as_bytes());
        assert_eq!(tank.availability(), TankAvailability::InService);
        out.field(&[0]);
        out.field(tank.availability_history_digest().as_bytes());
        match tank.coverage() {
            None => out.field(&[0]),
            Some(coverage) => {
                out.field(&[1]);
                out.field(coverage.digest().as_bytes());
            }
        }
        // No release by a modeled specification.
        out.field(&[0]);
        match tank.last_changed_at() {
            None => out.field(&[0]),
            Some(at) => {
                out.field(&[1]);
                out.field(&at.0.to_le_bytes());
            }
        }
    })
}

/// A transfer, a draw and a release in turns, round the farm.
fn step(farm: &mut TankFarm<'_>, n: u8) {
    let (from, to) = (tank(1 + n % TANKS), tank(1 + (n + 5) % TANKS));
    let at = SimTimeNs(i64::from(n));
    let part = DrawFraction::new(1, 9).unwrap();
    match n % 3 {
        0 => {
            farm.transfer(&from, &to, at, part, &IntegerApportioner)
                .unwrap();
        }
        1 => {
            farm.withdraw(&from, at, part, &IntegerApportioner).unwrap();
        }
        _ => {
            let specification = Digest32::of("test.rc-18.3", &[n]);
            farm.release(&from, specification, 1).unwrap();
        }
    }
}

#[test]
fn stored_equals_recomputed() {
    let f = Fixture::with_the_lightest_grain();
    let mut farm = farm(&f);
    for n in 0..60 {
        for tank in farm.tanks().values() {
            assert_eq!(tank.digest(), recomputed(tank));
        }
        step(&mut farm, n);
    }
}

/// Nothing changes, so nothing is made: not for the first question, not for a clone and not for a question to the clone.
#[test]
fn clone_carries_digest() {
    let f = Fixture::with_the_lightest_grain();
    let farm = farm(&f);
    let digests = |farm: &TankFarm<'_>| -> Vec<Digest32> {
        let tanks = farm.tanks().values().map(Tank::digest);
        tanks.chain([farm.digest()]).collect()
    };
    let (same, count) = made(|| digests(&farm) == digests(&farm.clone()));
    assert!(same);
    assert_eq!(count, 0);
}

/// A move on a clone changes the clone alone, and it makes digests only for the tanks that it changes and for the farm. Whoever goes
/// back to the original has every old digest without making one.
#[test]
fn rollback_restores_digest() {
    let f = Fixture::with_the_lightest_grain();
    let mut farm = farm(&f);
    for n in 0..60 {
        let before: Vec<Digest32> = farm.tanks().values().map(Tank::digest).collect();
        let opening = farm.digest();
        let mut tried = farm.clone();
        let ((), count) = made(|| step(&mut tried, n));
        let changed = tried.tanks().values().zip(&before);
        let changed = changed.filter(|(tank, old)| tank.digest() != **old).count();
        assert_eq!(changed, if n % 3 == 0 { 2 } else { 1 });
        // Of a changed tank its state and its contents, of what was drawn or received its contents, and one of the farm.
        assert!(
            count <= 3 * changed + 1,
            "step {n}: {count} digests for {changed} changed tanks"
        );
        assert_ne!(tried.digest(), opening);
        drop(tried);
        let ((), count) = made(|| {
            assert!(farm.tanks().values().map(Tank::digest).eq(before));
            assert_eq!(farm.digest(), opening);
        });
        assert_eq!(count, 0);
        step(&mut farm, n);
    }
}
