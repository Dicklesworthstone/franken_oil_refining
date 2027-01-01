//! Receive two synthetic assay-derived cargoes in chronological order, then
//! run the tank's admitted inventory through a measured CDU draw card.
//!
//! numbers: invented
#[allow(dead_code)]
#[path = "assay_distillation.rs"]
mod sample;

use forl_assay::compat::{CompatError, FillAssessment, Stock, WieheCard, WieheMethod, WieheScreen};
use forl_assay::{
    AsOf, AssayAmounts, AssayEvidence, AssayKnot, AssayRevision, Digest32, GradeToken,
    ReferenceKind, SimTimeNs,
};
use forl_balance::IntegerApportioner;
use forl_stream::{AtomicWeights, StreamInventory};
use forl_tankage::{
    CrudeScreenError, DrawFraction, GradeMasses, MassEnvelope, OriginId, OriginPolicy, OriginVec,
    ReceiptInput, SegClassId, SegregationRegistry, TankContents, TankFarm, TankId, TankSeed,
    TankService, TankSpec,
};
use forl_unitops::cdu::{
    Draw,
    assay::{AssaySlate, AssayedCharge, AtmosphericCutpoints},
};

pub const FG_PER_KG: i128 = 1_000_000_000_000_000_000;
const DENSITY_FG_PER_UL: u64 = 700_000_000_000;

fn id(label: &str) -> Digest32 {
    Digest32::of("forl.example.crude-slate-dispatch", label.as_bytes())
}
fn name(label: &str) -> ReferenceKind {
    ReferenceKind::parse(label).expect("fixture name")
}
fn checked<T, E: std::fmt::Debug>(result: Result<T, E>) -> Result<T, String> {
    result.map_err(|error| format!("{error:?}"))
}

fn heavy_assay(mut evidence: AssayEvidence) -> Result<AssayRevision, String> {
    evidence.grade = checked(GradeToken::parse("grade:synthetic-heavy"))?;
    evidence.batch = name("heavy-lot");
    evidence.sampling = id("heavy-sample");
    evidence.custody = id("heavy-sample-custody");
    evidence.source = id("heavy-measured-60-40");
    // Both synthetic oils have the same bulk C/H for a simple mass check. The
    // second boils higher: 20% by 250 °C, 60% by 300 °C, 40% measured residue.
    let amount = |n| AssayAmounts {
        bulk_umol: [n, 2 * n, 0, 0, 0, 0, 0],
        ..Default::default()
    };
    let knots = [(200, 0), (250, 20), (300, 60)].map(|(temperature_c, n)| AssayKnot {
        temperature_c,
        cumulative: amount(n),
    });
    checked(AssayRevision::new(
        evidence,
        knots.to_vec(),
        Some(amount(40)),
    ))
}

#[derive(Clone, Copy, Debug)]
pub enum Order {
    LightFirst,
    HeavyFirst,
}

pub struct Arrival {
    pub grade: &'static str,
    pub opening_fg: u128,
    pub closing_fg: u128,
    pub assessment: FillAssessment,
    pub receipt: Option<Digest32>,
}

pub struct Dispatch {
    pub arrivals: Vec<Arrival>,
    pub withdrawn_fg: i128,
    pub draw_fg: [i128; 7],
}

pub fn run(order: Order) -> Result<Dispatch, String> {
    let (book, batch, basis, axis) = sample::fixture();
    let as_of = checked(AsOf::at(axis, SimTimeNs(7)))?;
    let light = checked(book.select("grade:synthetic-medium", &batch, SimTimeNs(7), &as_of))?;
    let heavy = heavy_assay(light.evidence().clone())?;
    let light_cut = checked(light.cut_as_of(&as_of, &basis, &IntegerApportioner))?;
    let heavy_cut = checked(heavy.cut_as_of(&as_of, &basis, &IntegerApportioner))?;
    let empty =
        |layout: &forl_basis::ComponentLayout| checked(StreamInventory::new(layout, [], []));
    let weights = checked(AtomicWeights::new(
        id("synthetic-atomic-weights"),
        &[(6, 12_000_000), (1, 1_000_000)],
    ))?;
    let light_sample = checked(AssayedCharge::from_cut(
        &light_cut,
        &empty(light_cut.layout())?,
    ))?;
    let heavy_sample = checked(AssayedCharge::from_cut(
        &heavy_cut,
        &empty(heavy_cut.layout())?,
    ))?;
    // At the declared equal densities these targets correspond exactly to 30
    // and 140 m³. Both are integral multiples of their representative samples.
    let light_cargo =
        checked(light_sample.scale_to_cargo(id("light-lift"), &weights, 21_000 * FG_PER_KG, 0))?;
    let heavy_cargo =
        checked(heavy_sample.scale_to_cargo(id("heavy-lift"), &weights, 98_000 * FG_PER_KG, 0))?;
    let slate = checked(AssaySlate::new(
        &basis,
        &as_of,
        &[light_cargo.charge(), heavy_cargo.charge()],
    ))?;
    let layout = slate.layout();
    let card = |revision, evidence, sbn_milli, in_milli| WieheCard {
        revision,
        evidence,
        method: WieheMethod::SyntheticFixture,
        density_fg_per_ul: DENSITY_FG_PER_UL,
        sbn_milli,
        in_milli,
    };
    let screen = checked(WieheScreen::new(
        [
            card(light.digest(), id("light-wiehe"), 45_000, 20_000),
            card(heavy.digest(), id("heavy-wiehe"), 95_000, 55_000),
        ],
        1400,
    ))?;
    let tank = checked(TankId::parse("slate/TK-1"))?;
    let class = checked(SegClassId::parse("whole-crude"))?;
    let spec = TankSpec {
        id: tank.clone(),
        service: TankService::Crude,
        segregation: class.clone(),
        envelope: MassEnvelope {
            heel_fg: 0,
            minimum_stock_fg: 0,
            maximum_fg: (119_000 * FG_PER_KG) as u128,
        },
    };
    let seed = TankSeed {
        spec,
        contents: TankContents::tracked(empty(layout)?, OriginVec::default()),
    };
    let mut farm = checked(TankFarm::new(
        layout,
        &weights,
        checked(SegregationRegistry::new(
            vec![class.clone()],
            vec![(class.clone(), class.clone())],
        ))?,
        OriginPolicy {
            retention_numerator: 1,
            retention_denominator: 100,
            max_entries: 8,
        },
        vec![seed],
    ))?;
    let light_lift = ("light", light.digest());
    let heavy_lift = ("heavy", heavy.digest());
    let sequence = match order {
        Order::LightFirst => [light_lift, heavy_lift],
        Order::HeavyFirst => [heavy_lift, light_lift],
    };
    let mut arrivals = Vec::new();
    for (at, (grade, revision)) in [SimTimeNs(8), SimTimeNs(9)].into_iter().zip(sequence) {
        let lot = slate
            .lots()
            .iter()
            .find(|lot| lot.revision == revision)
            .expect("slate contains both candidates");
        let mass_fg = checked(weights.mass_fg(&checked(lot.inventory.elements(layout))?))?;
        let origin = OriginId {
            source: lot.projection,
            card: lot.revision,
        };
        let input = ReceiptInput {
            id: name(grade),
            segregation: class.clone(),
            contents: TankContents::tracked(
                lot.inventory.clone(),
                checked(OriginVec::single(origin, mass_fg))?,
            ),
        };
        let opening_fg = farm.tank(&tank).expect("seeded tank").mass_fg();
        let before = farm.digest();
        let (assessment, receipt) =
            match farm.receive_screened_crude(&tank, at, vec![input], |heel, incoming| {
                screen.admit_with_rest(screened(heel), screened(incoming))
            }) {
                Ok(admitted) => {
                    let (_, result, receipt) = admitted.into_parts();
                    (result, Some(receipt))
                }
                Err(CrudeScreenError::Screen(CompatError::PathRefused(reason))) => {
                    if farm.digest() != before {
                        return Err("refused arrival changed tank stock or history".into());
                    }
                    (*reason, None)
                }
                Err(error) => return Err(format!("{grade} receipt failed: {error:?}")),
            };
        arrivals.push(Arrival {
            grade,
            opening_fg,
            closing_fg: farm.tank(&tank).expect("seeded tank").mass_fg(),
            assessment,
            receipt,
        });
    }
    let actual_feed = checked(farm.withdraw(
        &tank,
        SimTimeNs(10),
        checked(DrawFraction::new(1, 0))?,
        &IntegerApportioner,
    ))?;
    let feed = actual_feed.contents.inventory();
    let withdrawn_fg = checked(weights.mass_fg(&checked(feed.elements(layout))?))?;
    let cut = checked(slate.cut_card(
        checked(AtmosphericCutpoints::new([-50, 150, 150, 200, 250]))?,
        [],
    ))?;
    let products = checked(cut.run(layout, feed))?;
    if checked(StreamInventory::mix(layout, &products.streams))? != *feed {
        return Err("column products failed to reconstruct the tank withdrawal".into());
    }
    let mut draw_fg = [0; 7];
    for draw in Draw::ALL {
        draw_fg[draw as usize] =
            checked(weights.mass_fg(&checked(products.stream(draw).elements(layout))?))?;
    }
    Ok(Dispatch {
        arrivals,
        withdrawn_fg,
        draw_fg,
    })
}

/// What a tank says of an oil, as the screen asks for it.
fn screened(oil: &GradeMasses) -> Stock<'_> {
    Stock {
        known: &oil.known,
        rest_fg: oil.rest_fg,
        may_be: &oil.may_be,
    }
}

fn main() -> Result<(), String> {
    let orders = match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => vec![Order::LightFirst, Order::HeavyFirst],
        [s] if s == "light-first" => vec![Order::LightFirst],
        [s] if s == "heavy-first" => vec![Order::HeavyFirst],
        _ => return Err("usage: crude_slate_dispatch [light-first|heavy-first]".into()),
    };
    for order in orders {
        let result = run(order)?;
        println!("lane=synthetic gate_eligible=false order={order:?}");
        for arrival in &result.arrivals {
            let outcome = match arrival.receipt {
                Some(id) => format!("admitted receipt={id}"),
                None => "refused".into(),
            };
            println!(
                "arrival={} opening_fg={} {outcome} closing_fg={} path={:?} proposed_final={:?}",
                arrival.grade,
                arrival.opening_fg,
                arrival.closing_fg,
                arrival.assessment.worst(),
                arrival.assessment.closing().verdict
            );
            if let Some(span) = arrival.assessment.incompatible_span() {
                println!("incompatible_fill_fraction={}..{}", span.start, span.end);
            }
        }
        println!("withdrawn_fg={}\ndraw,mass_fg", result.withdrawn_fg);
        for draw in Draw::ALL {
            println!("{draw:?},{}", result.draw_fg[draw as usize]);
        }
    }
    Ok(())
}
