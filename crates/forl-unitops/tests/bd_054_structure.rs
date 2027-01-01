//! BD-054: distillation moves what is known of a cut with the cut, through the crude unit's card and through the column.

use forl_basis::cut::{CutAccount, CutAccount::*, OxygenEvidence};
use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, StreamInventory,
    TraceAccount,
};
use forl_thermo_bridge::vapor_pressure::LeeKeslerCard;
use forl_types::{DependencyRef, Digest32, ReferenceKind};
use forl_unitops::cdu::{CutCard, Draw, FeedAccount};
use forl_unitops::column::{ColumnBoundary, TraceOutlet, run_column};
use forl_unitops::pumparound::PumparoundCard;
use std::collections::BTreeMap;

const LIGHT: ComponentIx = ComponentIx(2);
const HEAVY: ComponentIx = ComponentIx(9);

fn layout() -> ComponentLayout {
    let revision = DependencyRef {
        kind: ReferenceKind::parse("basis").unwrap(),
        digest: Digest32::of("structure-fixture", b"cuts"),
    };
    let slot = |ix, name| {
        let cut = ReferenceKind::parse(name).unwrap();
        let characterization = revision.clone();
        (
            ix,
            ComponentKind::Pseudocomponent {
                cut,
                characterization,
            },
        )
    };
    let slots = vec![slot(LIGHT, "light"), slot(HEAVY, "heavy")];
    ComponentLayout::new(revision.clone(), slots).unwrap()
}

fn weights() -> AtomicWeights {
    AtomicWeights::new(
        Digest32::of("structure-fixture", b"weights"),
        &[
            (1, 1_007_940),
            (6, 12_010_700),
            (7, 14_006_700),
            (8, 15_999_400),
            (16, 32_060_000),
            (17, 35_453_000),
            (23, 50_941_500),
            (28, 58_693_400),
        ],
    )
    .unwrap()
}

/// Two cuts of a sour crude. The acid sits in the heavy one. Nobody measured the refractory sulfur of the light one.
fn crude(layout: &ComponentLayout) -> StreamInventory {
    let row = |bulk_umol| MaterialAmount::Attributed {
        bulk_umol,
        ash_ug: 0,
    };
    let light = [8_000_000_000, 16_000_000_000, 20_000_000, 0, 9_000, 0, 0];
    let heavy = [
        4_000_000_000,
        6_000_000_000,
        90_000_000,
        7_000,
        5_000_000,
        40,
        90,
    ];
    let salt = TraceAccount::SodiumChloride;
    let chlorine = TraceAccount::OrganicChlorine(HEAVY);
    let plain = StreamInventory::new(
        layout,
        [(LIGHT, row(light)), (HEAVY, row(heavy))],
        [(salt, 41), (chlorine, 1_200)],
    );
    let of_light = vec![(Acid, 1_500), (ConradsonCarbon, 0)];
    let of_heavy = vec![
        (Acid, 2_100_000),
        (RefractorySulfur, 33_000_001),
        (ConradsonCarbon, 9_000_000_000),
    ];
    let said = [
        (LIGHT, of_light, OxygenEvidence::Declared),
        (HEAVY, of_heavy, OxygenEvidence::Declared),
    ];
    let (known, short) = plain
        .unwrap()
        .with_structure(layout, &weights(), said)
        .unwrap();
    assert!(short.is_empty());
    known
}

fn whole(streams: &[StreamInventory], ix: ComponentIx, account: CutAccount) -> i64 {
    let of = |stream: &StreamInventory| stream.account(ix, account).unwrap();
    streams.iter().map(of).sum()
}

#[test]
fn the_crude_unit_hands_on_what_is_known_of_its_cuts() {
    let layout = layout();
    let feed = crude(&layout);
    let salt = FeedAccount::FreeTrace(TraceAccount::SodiumChloride);
    let card = CutCard::new(
        &layout,
        [
            (FeedAccount::Component(LIGHT), Draw::Naphtha.exclusive()),
            (FeedAccount::Component(HEAVY), [0, 0, 0, 1, 0, 3, 0]),
            (salt, Draw::SourWater.exclusive()),
        ],
    );
    let products = card.unwrap().run(&layout, &feed).unwrap();
    let naphtha = products.stream(Draw::Naphtha);
    assert_eq!(naphtha.account(LIGHT, Acid), Some(1_500));
    assert_eq!(naphtha.account(LIGHT, RefractorySulfur), None);
    let diesel = products.stream(Draw::Diesel);
    let residue = products.stream(Draw::AtmosphericResidue);
    let of_both = |account| [diesel, residue].map(|s| s.account(HEAVY, account).unwrap());
    assert_eq!(of_both(Acid), [525_000, 1_575_000]);
    // A quarter of 33,000,001 is 8,250,000.25.
    assert_eq!(of_both(RefractorySulfur), [8_250_000, 24_750_001]);
    assert_eq!(of_both(ConradsonCarbon), [2_250_000_000, 6_750_000_000]);
    // Each keeps the acid number of the cut it came from, and what is lighter has nearly none.
    let weights = weights();
    let acid = |stream: &StreamInventory| {
        let number = stream.acid_number(&layout, &weights, LIGHT..=HEAVY);
        number.unwrap().unwrap()
    };
    let heavy = feed.acid_number(&layout, &weights, HEAVY..=HEAVY);
    let heavy = heavy.unwrap().unwrap();
    assert!((1.0..3.0).contains(&heavy), "{heavy} mg KOH/g");
    for stream in [diesel, residue] {
        assert!((acid(stream) / heavy - 1.0).abs() < 1e-6);
    }
    assert!(acid(naphtha) < 0.01);
    assert_eq!(
        StreamInventory::mix(&layout, &products.streams).unwrap(),
        feed
    );
}

#[test]
fn the_column_hands_it_on_too() {
    let layout = layout();
    let feed = crude(&layout);
    let stage = |outlet, requested_kg_per_hour| ColumnBoundary {
        outlet,
        temperature_k: 400.0,
        requested_kg_per_hour,
        duty_j_per_hour: 0,
        pumparound: PumparoundCard::new(100, 300_000, 2.0, 1.0, 2, 32).unwrap(),
    };
    let card = |tb, pc, w, low, high| LeeKeslerCard::new(tb, pc, w, low, high).unwrap();
    let properties = BTreeMap::from([
        (LIGHT, card(500.0, 3.0e6, 0.20, 300.0, 490.0)),
        (HEAVY, card(650.0, 2.0e6, 0.40, 320.0, 600.0)),
    ]);
    let run = run_column(
        &layout,
        &feed,
        &weights(),
        3600,
        &properties,
        &BTreeMap::from([(TraceAccount::SodiumChloride, TraceOutlet::SourWater)]),
        &[stage(Draw::Naphtha, 80), stage(Draw::Diesel, 40)],
    )
    .unwrap();
    let streams = &run.products.streams;
    for account in [Acid, RefractorySulfur, ConradsonCarbon] {
        let expected = feed.account(HEAVY, account).unwrap();
        assert_eq!(whole(streams, HEAVY, account), expected, "{account:?}");
    }
    assert_eq!(whole(streams, LIGHT, Acid), 1_500);
    assert_eq!(StreamInventory::mix(&layout, streams).unwrap(), feed);
    // The top holds more of the light cut than the feed does, so its acid number is lower.
    let weights = weights();
    let acid = |stream: &StreamInventory| {
        let number = stream.acid_number(&layout, &weights, LIGHT..=HEAVY);
        number.unwrap().unwrap()
    };
    let residue = run.products.stream(Draw::AtmosphericResidue);
    assert!(acid(run.products.stream(Draw::Naphtha)) < acid(&feed));
    assert!(acid(&feed) < acid(residue));
}
