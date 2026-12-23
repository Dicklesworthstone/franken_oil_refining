//! What a farm has released and what a line has moved stays under its digest for good (RC-18.4).
//!
//! In a build with debug assertions every `digest()` below makes the digest of these histories again from all their entries and
//! stops if the two differ. The runs add that a refused step, a step that is asked for twice and a step on a copy that is
//! dropped leave no trace.
mod support;

use forl_balance::IntegerApportioner;
use forl_tankage::linefill::{
    GradeToken, LinefillBatch, LinefillError, LinefillGrade, LinefillMovementError,
    LinefillPosition, LinefillSpec, MaterialInterfaceCard,
};
use forl_tankage::{
    DrawFraction, ElementMassFractionLimit, ElementQualitySpec, MassEnvelope, OriginPolicy,
    QualityReleaseError, ReceiptInput, SegregationRegistry, TankContents, TankFarm, TankSeed,
    TankService, TankSpec,
};
use forl_types::{Digest32, PassportId, ReferenceKind, SimTimeNs};
use support::{Fixture, class, tank};

const WATER_FG: u128 = 18_000_000_000; // in one micromole

/// A fixed sequence of numbers without a pattern (xorshift).
struct Random(u64);
impl Random {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

fn id(name: &str) -> ReferenceKind {
    ReferenceKind::parse(name).unwrap()
}

fn origins() -> OriginPolicy {
    OriginPolicy {
        retention_numerator: 1,
        retention_denominator: 100,
        max_entries: 8,
    }
}

fn registry() -> SegregationRegistry {
    SegregationRegistry::new([class("clean")], [(class("clean"), class("clean"))]).unwrap()
}

fn farm(f: &Fixture) -> TankFarm<'_> {
    let seed = TankSeed {
        spec: TankSpec {
            id: tank(1),
            service: TankService::Product,
            segregation: class("clean"),
            envelope: MassEnvelope {
                heel_fg: 0,
                minimum_stock_fg: 0,
                maximum_fg: 1000 * WATER_FG,
            },
        },
        contents: TankContents::plain(f.water(100, 0)),
    };
    TankFarm::new(&f.layout, &f.weights, registry(), origins(), vec![seed]).unwrap()
}

/// Sample the tank, have the results one tick later and release so much of the stock on each of them.
fn release(
    farm: &mut TankFarm<'_>,
    at: i64,
    samples: &[&str],
    covered_fg: u128,
) -> Result<(), QualityReleaseError> {
    let limit = ElementMassFractionLimit {
        passport: PassportId::parse("PP-SITE-000001-TK-1-oxygen").unwrap(),
        element: 8,
        maximum_numerator: 9,
        maximum_denominator: 10,
    };
    let spec = ElementQualitySpec::new(vec![limit]).unwrap();
    let (taken, ready) = (SimTimeNs(at), SimTimeNs(at + 1));
    let mut results = Vec::new();
    for sample in samples {
        let sample = farm.sample_modeled_quality(&tank(1), taken, ready, id(sample), &spec)?;
        results.push(sample.complete(ready)?);
    }
    let decision = Digest32::of("test.rc-18.4", b"decision");
    for result in results {
        farm.release_modeled_quality(&result, ready, &spec, covered_fg, decision)?;
    }
    Ok(())
}

/// A dozen releases, receipts and draws. With detours, each comes after one that is refused and one on a copy.
fn farm_run(f: &Fixture, seed: u64, detours: bool) -> (Digest32, usize) {
    let mut random = Random(seed);
    let mut farm = farm(f);
    let mut released: Vec<String> = Vec::new();
    for step in 0..12 {
        let at = 2 * step;
        let (kind, size) = (random.below(4), 1 + random.below(5));
        if detours {
            let before = farm.digest();
            let mut copy = farm.clone();
            release(&mut copy, at, &["elsewhere"], 1).unwrap();
            assert_ne!(copy.digest(), before);
            if let Some(sample) = released.last() {
                let again = release(&mut farm, at, &[sample], 1);
                let refused = QualityReleaseError::SampleAlreadyReleased(id(sample));
                assert_eq!(again, Err(refused));
            }
            assert_eq!(farm.digest(), before);
        }
        match kind {
            0 => {
                let input = ReceiptInput {
                    id: id("arrival"),
                    segregation: class("clean"),
                    contents: TankContents::plain(f.water(size as i64, 0)),
                };
                farm.receive(&tank(1), SimTimeNs(at), vec![input]).unwrap();
            }
            1 => {
                let part = DrawFraction::new(1, 9 + size).unwrap();
                farm.withdraw(&tank(1), SimTimeNs(at), part, &IntegerApportioner)
                    .unwrap();
            }
            _ => {
                let sample = format!("sample-{step}");
                release(&mut farm, at, &[&sample], size.into()).unwrap();
                released.push(sample);
            }
        }
    }
    (farm.digest(), released.len())
}

fn line(f: &Fixture) -> LinefillPosition<'_> {
    let grade = GradeToken::parse("grade:a").unwrap();
    let nothing = DrawFraction::new(0, 1).unwrap();
    let spec = LinefillSpec {
        line: id("line"),
        shipper: id("shipper"),
        capacity_fg: 1000 * WATER_FG,
        max_lots: 32,
        max_operations: 64,
        max_lot_ids: 64,
        track_origins: false,
        origin_policy: origins(),
        line_class: class("clean"),
        grades: vec![LinefillGrade {
            grade: grade.clone(),
            segregation: class("clean"),
        }],
        interfaces: vec![MaterialInterfaceCard {
            id: id("card"),
            from: grade.clone(),
            to: grade.clone(),
            tail_fraction: nothing,
            head_fraction: nothing,
            transmix_grade: grade,
        }],
    };
    LinefillPosition::new(&f.layout, &f.weights, registry(), spec, SimTimeNs(0)).unwrap()
}

/// Put a lot into the line. Returns whether this operation had been done before.
fn fill(
    line: &mut LinefillPosition<'_>,
    f: &Fixture,
    at: i64,
    operation: &str,
    lot: &str,
    umol: u64,
) -> Result<bool, LinefillError> {
    let batch = LinefillBatch {
        id: id(lot),
        cycle: id("cycle"),
        grade: GradeToken::parse("grade:a").unwrap(),
        contents: TankContents::plain(f.water(umol as i64, 0)),
        eligible_at: SimTimeNs(at),
    };
    let operation = id(operation);
    line.receive(
        SimTimeNs(at),
        &operation,
        batch,
        None,
        &IntegerApportioner,
        |receipt| receipt.digest(),
    )
    .map(|done| done.replayed)
    .map_err(|error| match error {
        LinefillMovementError::Linefill(error) => error,
        other => panic!("{other:?}"),
    })
}

/// Twelve lots go in, and now and then the first one comes out.
fn line_run(f: &Fixture, seed: u64, detours: bool) -> Digest32 {
    let mut random = Random(seed);
    let mut line = line(f);
    for step in 0..12 {
        let (lot, umol) = (format!("lot-{step}"), 2 + random.below(40));
        if detours {
            let before = line.digest();
            let mut copy = line.clone();
            assert_eq!(
                fill(&mut copy, f, step, "elsewhere", "elsewhere", 1),
                Ok(false)
            );
            assert_ne!(copy.digest(), before);
            if step > 0 {
                // A lot that the line knows does not come in again, also when it has left.
                let refused = LinefillError::LotIdUsed(id("lot-0"));
                assert_eq!(fill(&mut line, f, step, "again", "lot-0", 1), Err(refused));
            }
            assert_eq!(line.digest(), before);
        }
        let operation = format!("fill-{step}");
        assert_eq!(fill(&mut line, f, step, &operation, &lot, umol), Ok(false));
        if random.below(3) == 0 {
            let front = line.front().unwrap().id().clone();
            let all = DrawFraction::new(1, 0).unwrap();
            let draw = |line: &mut LinefillPosition<'_>| {
                let operation = id(&format!("draw-{step}"));
                line.drain_front(
                    SimTimeNs(step),
                    &operation,
                    &front,
                    all,
                    &IntegerApportioner,
                    |receipt| receipt.digest(),
                )
                .unwrap()
                .replayed
            };
            assert!(!draw(&mut line));
            if detours {
                let after = line.digest();
                assert!(draw(&mut line), "asked for twice, done once");
                assert_eq!(line.digest(), after);
            }
        }
    }
    line.digest()
}

#[test]
fn incremental_equals_full() {
    let f = Fixture::new();
    let mut releases = 0;
    for seed in 1..=1000 {
        let (straight, count) = farm_run(&f, seed, false);
        assert_eq!(farm_run(&f, seed, true), (straight, count));
        assert_eq!(line_run(&f, seed, true), line_run(&f, seed, false));
        releases += count;
    }
    assert!(releases > 5000, "{releases}");
}

#[test]
fn rollback_restores_head() {
    let f = Fixture::new();
    let mut farm = farm(&f);
    release(&mut farm, 0, &["first"], 1).unwrap();
    let (kept, before) = (farm.clone(), farm.digest());
    release(&mut farm, 2, &["second"], 1).unwrap();
    let after = farm.digest();
    assert_ne!(after, before);
    farm = kept;
    assert_eq!(farm.digest(), before);
    release(&mut farm, 2, &["second"], 1).unwrap();
    assert_eq!(farm.digest(), after);
}

/// The last release alone shows in the tank. A change of an earlier one shows only because the farm keeps them all.
#[test]
fn any_change_changes_head() {
    let f = Fixture::new();
    let after = |samples: [(&str, u128); 4]| {
        let mut farm = farm(&f);
        for (at, (sample, covered_fg)) in samples.into_iter().enumerate() {
            release(&mut farm, 2 * at as i64, &[sample], covered_fg).unwrap();
        }
        farm.digest()
    };
    let samples = [("a", 1), ("b", 2), ("c", 3), ("d", 4)];
    let whole = after(samples);
    for at in 0..samples.len() {
        let mut renamed = samples;
        renamed[at].0 = "e";
        assert_ne!(after(renamed), whole);
        let mut larger = samples;
        larger[at].1 += 10;
        assert_ne!(after(larger), whole);
    }
}

/// Two samples release the tank at the same instant. Which one came first is part of what happened.
#[test]
fn history_order_matters() {
    let f = Fixture::new();
    let after = |samples: [&str; 2]| {
        let mut farm = farm(&f);
        release(&mut farm, 0, &samples, 1).unwrap();
        release(&mut farm, 2, &["last"], 1).unwrap();
        farm.digest()
    };
    assert_ne!(after(["a", "b"]), after(["b", "a"]));
}

/// The same lots lie in the same places. Only the names of the operations that brought them differ.
#[test]
fn a_line_remembers_which_operation_did_what() {
    let f = Fixture::new();
    let after = |operations: [&str; 2]| {
        let mut line = line(&f);
        for (at, operation) in (0..).zip(operations) {
            fill(&mut line, &f, at, operation, &format!("lot-{at}"), 3).unwrap();
        }
        (line.position_digest(), line.digest())
    };
    let [first, swapped, renamed] = [["a", "b"], ["b", "a"], ["a", "c"]].map(after);
    assert_eq!([swapped.0, renamed.0], [first.0; 2]);
    assert_ne!(swapped.1, first.1);
    assert_ne!(renamed.1, first.1);
}

#[test]
fn duplicate_sample_refused() {
    let f = Fixture::new();
    let mut farm = farm(&f);
    for step in 0..300 {
        release(&mut farm, 2 * step, &[&format!("sample-{step}")], 1).unwrap();
    }
    let before = farm.digest();
    for step in 0..300 {
        let sample = format!("sample-{step}");
        let refused = QualityReleaseError::SampleAlreadyReleased(id(&sample));
        assert_eq!(release(&mut farm, 600, &[&sample], 1), Err(refused));
    }
    assert_eq!(farm.digest(), before);
}
