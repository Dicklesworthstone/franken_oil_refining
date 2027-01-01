//! BD-141: how the draws of a sealed world behave when a seed, a consumer or an arm changes (§25.7, §34.5, FE-05).
//!
//! These stand here because forl-types, which owns the keys, may not depend on the seed tree, not even in a test. That things
//! at one instant have one order is forl-clock's `bd_060`, and what the loser of a contest is told forl-world's
//! `decision_admission`.

use forl_gym_contract::canon::Canon;
use forl_gym_contract::{SeedBlockId, StreamKey};
use forl_runtime::{RootSeed, SeedTree};
use forl_types::{
    AxisId, AxisKey, DesignId, Digest32, Encoder, EquipId, ItemId, ModeId, PeriodCode, TagId,
    WorldIndex,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// A root for each axis, so that one of them can change alone.
type Roots = BTreeMap<AxisId, RootSeed>;

fn roots() -> Roots {
    let root = |axis: AxisId| RootSeed::from_label(&format!("bd-141/{}", axis.token()));
    AxisId::ALL.map(|axis| (axis, root(axis))).into()
}

fn stream_key(index: &WorldIndex) -> StreamKey {
    StreamKey {
        index: index.clone(),
        block: SeedBlockId::parse("block-1").unwrap(),
        season: 3,
    }
}

fn draws(key: &StreamKey, root: RootSeed) -> [u64; 4] {
    let mut stream = SeedTree::new(root).stream(&key.canonical_bytes());
    std::array::from_fn(|_| stream.next_u64())
}

fn index(axis: AxisId, key: AxisKey) -> WorldIndex {
    let design = DesignId::parse("DESIGN-WK0-01").unwrap();
    WorldIndex::new(design, axis, key).unwrap()
}

fn life(renewal: u32) -> WorldIndex {
    let equipment = EquipId::parse("SITE-1/CDU-1/P-101A").unwrap();
    let mode = ModeId::parse("bearing").unwrap();
    let key = AxisKey::Life {
        equipment,
        mode,
        renewal,
    };
    index(AxisId::Equipment, key)
}

fn sample(k: u64) -> WorldIndex {
    let tag = TagId::parse("TK-101/level").unwrap();
    index(AxisId::Instruments, AxisKey::Sample { tag, k })
}

fn day(axis: AxisId, item: &str, day: u8) -> WorldIndex {
    let bucket = PeriodCode::parse(&format!("D:2027-03-{day:02}")).unwrap();
    let item = Some(ItemId::parse(item).unwrap());
    index(axis, AxisKey::Calendar { bucket, item })
}

/// Something that draws, and the axis that it says it draws on.
struct Consumer {
    name: String,
    axis: AxisId,
    draws: Vec<WorldIndex>,
}

/// The first ten draws of a thing on this axis.
fn honest(axis: AxisId, name: &str) -> Consumer {
    let one = |n: u8| match axis {
        AxisId::Equipment => life(n.into()),
        AxisId::Instruments => sample(n.into()),
        _ => day(axis, name, n + 1),
    };
    Consumer {
        name: name.into(),
        axis,
        draws: (0..10).map(one).collect(),
    }
}

fn consumers() -> Vec<Consumer> {
    AxisId::ALL
        .map(|axis| honest(axis, axis.token()))
        .into_iter()
        .collect()
}

fn table(consumers: &[Consumer], roots: &Roots) -> BTreeMap<String, Digest32> {
    let digest = |consumer: &Consumer| {
        let mut out = Encoder::new();
        for index in &consumer.draws {
            for draw in draws(&stream_key(index), roots[&index.axis()]) {
                out.field(&draw.to_le_bytes());
            }
        }
        Digest32::of("forl.test.bd_141.v1", &out.into_bytes())
    };
    let row = |consumer: &Consumer| (consumer.name.clone(), digest(consumer));
    consumers.iter().map(row).collect()
}

/// Those that move when the seed of an axis changes that they did not name, or stay when that of their own does.
fn astray(consumers: &[Consumer], perturbed: AxisId, seed: &str) -> BTreeSet<String> {
    let honest = roots();
    let mut other = honest.clone();
    other.insert(perturbed, RootSeed::from_label(seed));
    let (before, after) = (table(consumers, &honest), table(consumers, &other));
    let wrong = |c: &&Consumer| {
        let moved = before[&c.name] != after[&c.name];
        moved != (c.axis == perturbed)
    };
    let wrong = consumers.iter().filter(wrong);
    wrong.map(|consumer| consumer.name.clone()).collect()
}

#[test]
fn a_seed_of_one_axis_moves_the_draws_of_that_axis_alone() {
    let all = consumers();
    for n in 0..1_000 {
        let axis = AxisId::ALL[n % AxisId::ALL.len()];
        let found = astray(&all, axis, &format!("perturbed-{n}"));
        assert!(found.is_empty(), "{axis:?}, {n}: {found:?}");
    }
    for (name, digest) in table(&all, &roots()) {
        println!("case {{\"axis\":\"{name}\",\"digest\":\"{digest}\"}}");
    }
}

/// The planted defect: the weather that reads the shocks of a market.
#[test]
fn a_consumer_that_reads_another_axis_is_named() {
    let mut all = consumers();
    all.push(Consumer {
        name: "storm".into(),
        axis: AxisId::Weather,
        draws: honest(AxisId::MarketShocks, "brent").draws,
    });
    let expected: BTreeSet<_> = ["storm".to_owned()].into();
    for axis in AxisId::ALL {
        let found = astray(&all, axis, "perturbed");
        let concerned = matches!(axis, AxisId::Weather | AxisId::MarketShocks);
        assert_eq!(found == expected, concerned, "{axis:?}: {found:?}");
        assert!(concerned || found.is_empty(), "{axis:?}: {found:?}");
    }
}

/// INV-SP-07.
#[test]
fn a_new_consumer_changes_no_stream_that_is_there() {
    let mut all = consumers();
    let before = table(&all, &roots());
    all.insert(0, honest(AxisId::MarketShocks, "brent"));
    all.push(honest(AxisId::Weather, "rain"));
    let after = table(&all, &roots());
    assert_eq!(after.len(), before.len() + 2);
    for (name, digest) in &before {
        assert_eq!(after[name], *digest, "{name}");
    }
    let different: BTreeSet<_> = after.values().collect();
    assert_eq!(different.len(), after.len());
}

/// One arm repairs its pump once, the other twice and at other times. No key says when or in which arm, so both see the same
/// lives for as long as both have them, and a new life has draws that no earlier one had.
#[test]
fn a_repair_brings_a_new_draw_and_never_the_other_arms() {
    let root = roots()[&AxisId::Equipment];
    let arm = |repairs: usize| {
        let mut lives = vec![life(0)];
        for _ in 0..repairs {
            lives.push(lives[lives.len() - 1].next_life().unwrap());
        }
        lives
            .iter()
            .map(|life| draws(&stream_key(life), root))
            .collect::<Vec<_>>()
    };
    let (once, twice) = (arm(1), arm(2));
    assert_eq!(once, twice[..2]);
    assert!(!once.contains(&twice[2]));
    let different: BTreeSet<_> = twice.iter().collect();
    assert_eq!(different.len(), 3);
}

#[test]
fn a_sample_has_its_error_in_every_arm() {
    let root = roots()[&AxisId::Instruments];
    let errors = |arm: &[u64]| -> BTreeMap<u64, [u64; 4]> {
        let error = |&k: &u64| (k, draws(&stream_key(&sample(k)), root));
        arm.iter().map(error).collect()
    };
    // The second arm bought one more sample in between and asked in another order.
    let (one, other) = (errors(&[1, 2, 4]), errors(&[4, 3, 2, 1]));
    for (k, error) in &one {
        assert_eq!(other[k], *error, "sample {k}");
    }
    let different: BTreeSet<_> = other.values().collect();
    assert_eq!(different.len(), 4);
}

/// DR-I-K2: a stream is keyed on the design. A battery's id takes in its commitments, and those hash the seeds.
#[test]
fn a_stream_has_a_design_a_block_and_a_season_and_no_battery() {
    assert_eq!(StreamKey::FIELDS, ["index", "block", "season"]);
    let root = roots()[&AxisId::Equipment];
    let key = stream_key(&life(0));
    let mut seen = BTreeSet::from([draws(&key, root)]);
    let design = DesignId::parse("DESIGN-WK0-02").unwrap();
    let elsewhere = WorldIndex::new(design, AxisId::Equipment, key.index.key().clone()).unwrap();
    let others = [
        stream_key(&elsewhere),
        StreamKey {
            block: SeedBlockId::parse("block-2").unwrap(),
            ..key.clone()
        },
        StreamKey {
            season: 4,
            ..key.clone()
        },
    ];
    for other in others {
        assert!(seen.insert(draws(&other, root)), "{other:?}");
    }
    assert!(!seen.insert(draws(&key, root)));
}

/// INV-OWN-04: no crate names an axis in its sources that is another's to draw on.
#[test]
fn a_crate_draws_on_no_axis_but_its_own() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = 0;
    let mut found = Vec::new();
    for entry in std::fs::read_dir(crates).unwrap() {
        let folder = entry.unwrap().path();
        let name = folder.file_name().unwrap().to_str().unwrap().to_owned();
        let mut open = vec![folder.join("src")];
        while let Some(path) = open.pop() {
            if path.is_dir() {
                let inside = std::fs::read_dir(&path).unwrap();
                open.extend(inside.map(|entry| entry.unwrap().path()));
            } else if path.extension().is_some_and(|end| end == "rs") && name != "forl-types" {
                files += 1;
                let text = std::fs::read_to_string(&path).unwrap();
                let named = |axis: &AxisId| text.contains(&format!("AxisId::{axis:?}"));
                let strays = AxisId::ALL.into_iter().filter(named);
                let strays = strays.filter(|axis| axis.drawn_by() != name);
                found.extend(strays.map(|axis| format!("{}: {axis:?}", path.display())));
            }
        }
    }
    assert!(files > 200, "only {files} files were read");
    assert!(found.is_empty(), "{found:#?}");
}
