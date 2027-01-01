//! Synthetic whole-oil receiving decisions for the §20.3 order-of-addition witness.
//!
//! numbers: invented
use forl_assay::compat::{
    CompatError, CompatVerdict, FillAssessment, Stock, WieheCard, WieheMethod, WieheScreen,
};
use forl_balance::IntegerApportioner;
use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, StreamInventory,
};
use forl_tankage::{
    CrudeScreenError, DrawFraction, GradeMasses, MassEnvelope, OriginId, OriginPolicy, OriginVec,
    ReceiptInput, SegClassId, SegregationRegistry, TankContents, TankFarm, TankId, TankSeed,
    TankService, TankSpec,
};
use forl_types::{DependencyRef, Digest32, ReferenceKind, SimTimeNs};

const LIGHT: u8 = 1;
const HEAVY: u8 = 2;
// One synthetic whole-oil equivalent has 1 µmol C and 2 µmol H: 14 µg.
// Declared example density is 0.7 g/mL, giving exactly 20 ideal µL per
// 1000 equivalents, or 20 nL per equivalent. Volume scale is chosen below
// independently of the bulk C/H ratio.
const MASS_FG_PER_EQ: i128 = 14_000_000_000;
const DENSITY_FG_PER_UL: u64 = 700_000_000_000;

fn id(tag: u8) -> Digest32 {
    Digest32::from_bytes([tag; 32])
}
fn tank(n: u8) -> TankId {
    TankId::parse(&format!("wiehe/TK-{n}")).unwrap()
}
fn class() -> SegClassId {
    SegClassId::parse("whole-oil").unwrap()
}
fn name(s: &str) -> ReferenceKind {
    ReferenceKind::parse(s).unwrap()
}

fn stock(layout: &ComponentLayout, grade: u8, volume_ul: i64) -> TankContents {
    let equivalents = volume_ul * 50;
    let inventory = StreamInventory::new(
        layout,
        [(
            ComponentIx(0),
            MaterialAmount::Attributed {
                bulk_umol: [equivalents, 2 * equivalents, 0, 0, 0, 0, 0],
                ash_ug: 0,
            },
        )],
        [],
    )
    .unwrap();
    let origin = OriginId {
        source: id(grade + 20),
        card: id(grade),
    };
    TankContents::tracked(
        inventory,
        OriginVec::single(origin, i128::from(equivalents) * MASS_FG_PER_EQ).unwrap(),
    )
}

fn seed(number: u8, contents: TankContents) -> TankSeed {
    TankSeed {
        spec: TankSpec {
            id: tank(number),
            service: TankService::Crude,
            segregation: class(),
            envelope: MassEnvelope {
                heel_fg: 0,
                minimum_stock_fg: 0,
                maximum_fg: u128::MAX,
            },
        },
        contents,
    }
}

fn input(label: &str, contents: TankContents) -> ReceiptInput {
    ReceiptInput {
        id: name(label),
        segregation: class(),
        contents,
    }
}

fn screen() -> WieheScreen {
    let card = |grade, sbn, ins| WieheCard {
        revision: id(grade),
        evidence: id(grade + 10),
        method: WieheMethod::SyntheticFixture,
        density_fg_per_ul: DENSITY_FG_PER_UL,
        sbn_milli: sbn,
        in_milli: ins,
    };
    WieheScreen::new(
        [card(LIGHT, 45_000, 20_000), card(HEAVY, 95_000, 55_000)],
        1400,
    )
    .unwrap()
}

/// What a tank says of an oil, as the screen asks for it.
fn screened(oil: &GradeMasses) -> Stock<'_> {
    Stock {
        known: &oil.known,
        rest_fg: oil.rest_fg,
        may_be: &oil.may_be,
    }
}

fn report(
    model: &WieheScreen,
    heel: &GradeMasses,
    incoming: &GradeMasses,
) -> Result<(FillAssessment, Digest32), CompatError> {
    let result = model.assess_with_rest(screened(heel), screened(incoming))?;
    let result = result.worst;
    let receipt = result.digest();
    Ok((result, receipt))
}

fn print_span(order: &str, result: &FillAssessment) {
    if let Some(span) = result.incompatible_span() {
        println!(
            "order={order} incoming_ul={} incompatible_from_fraction={}/{} through_fraction={}/{} closing={:?} path={:?}",
            result.incoming_ul(),
            span.start.numerator,
            span.start.denominator,
            span.end.numerator,
            span.end.denominator,
            result.closing().verdict,
            result.worst()
        );
    }
}

fn main() {
    let layout_revision = DependencyRef {
        kind: name("synthetic"),
        digest: id(7),
    };
    let layout = ComponentLayout::new(
        layout_revision.clone(),
        vec![(
            ComponentIx(0),
            ComponentKind::Pseudocomponent {
                cut: name("toy-whole-oil"),
                characterization: layout_revision,
            },
        )],
    )
    .unwrap();
    let weights = AtomicWeights::new(id(8), &[(1, 1_000_000), (6, 12_000_000)]).unwrap();
    let model = screen();
    let mut farm = TankFarm::new(
        &layout,
        &weights,
        SegregationRegistry::new(vec![class()], vec![(class(), class())]).unwrap(),
        OriginPolicy {
            retention_numerator: 1,
            retention_denominator: 100,
            max_entries: 8,
        },
        vec![
            seed(1, stock(&layout, LIGHT, 30_000)),
            seed(2, stock(&layout, HEAVY, 140_000)),
        ],
    )
    .unwrap();
    println!("lane=synthetic model=well-mixed-point-wiehe safety_factor=1.4");
    let heavy = input("heavy-cargo", stock(&layout, HEAVY, 140_000));
    let first = farm
        .assess_crude_receipt(
            &tank(1),
            SimTimeNs(1),
            vec![heavy.clone()],
            |heel, incoming| report(&model, heel, incoming),
        )
        .unwrap();
    print_span("heavy-first", first.assessment());

    let mut light_first = farm.clone();
    light_first
        .receive_screened_crude(
            &tank(1),
            SimTimeNs(1),
            vec![input("light-cargo", stock(&layout, LIGHT, 300_000))],
            |heel, incoming| model.admit_with_rest(screened(heel), screened(incoming)),
        )
        .unwrap();
    let prior = light_first.digest();
    let second = light_first.receive_screened_crude(
        &tank(1),
        SimTimeNs(2),
        vec![heavy],
        |heel, incoming| model.admit_with_rest(screened(heel), screened(incoming)),
    );
    let Err(CrudeScreenError::Screen(CompatError::PathRefused(assessment))) = second else {
        panic!("the heavy cargo into the enlarged light heel should refuse");
    };
    print_span("light-first", &assessment);
    assert_eq!(light_first.digest(), prior);

    // Reverse the direction: the actual light tank contents can safely enter
    // the larger heavy heel. Native allocation, both stocks and assay evidence
    // are bound together in the published transfer.
    let mut partial = farm.clone();
    let grain = partial
        .transfer_screened_crude(
            &tank(1),
            &tank(2),
            SimTimeNs(1),
            DrawFraction::new(1, 1_499_999).unwrap(),
            &IntegerApportioner,
            |heel, incoming| model.admit_with_rest(screened(heel), screened(incoming)),
        )
        .unwrap();
    assert_eq!(
        grain.movement().receipt.moved_mass_fg(),
        MASS_FG_PER_EQ as u128
    );
    println!(
        "order=light-into-heavy small_transfer_fg={} actual_incoming_ul={} result={:?}",
        grain.movement().receipt.moved_mass_fg(),
        grain.assessment().incoming_ul(),
        grain.assessment().worst()
    );
    let accepted = farm
        .transfer_screened_crude(
            &tank(1),
            &tank(2),
            SimTimeNs(1),
            DrawFraction::new(1, 0).unwrap(),
            &IntegerApportioner,
            |heel, incoming| model.admit_with_rest(screened(heel), screened(incoming)),
        )
        .unwrap();
    assert_eq!(accepted.assessment().worst(), CompatVerdict::Compatible);
    println!(
        "order=light-into-heavy moved_fg={} final_volume_ul={} result={:?} receipt={}",
        accepted.movement().receipt.moved_mass_fg(),
        accepted.assessment().closing().ideal_volume_ul,
        accepted.assessment().worst(),
        accepted.digest()
    );
}
