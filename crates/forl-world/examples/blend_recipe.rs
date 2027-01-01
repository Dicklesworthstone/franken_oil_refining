//! Find and execute a bounded corrective blend from real stock.
//!
//! Run only on an authorized RCH worker or DSR build host:
//! cargo run --locked -p forl-world --example blend_recipe -- 40 7
//! Arguments: maximum estimated viscosity in cSt, candidate transaction budget.
//! The sulfur limit, characterization and atomic weights are synthetic inputs.

use forl_flowsheet::network::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, DependencyRef, Digest32,
    EnergyCard, EnthalpyReferenceId, MaterialAmount, Mixer, PassportId, ReferenceKind,
    SimTimeNs, StreamInventory, UnitCardId, UnitCardRef, UnitId, UnitKernel,
};
use forl_flowsheet::{FlowsheetGraph, FlowsheetSequence, FlowsheetState, GraphSpec, Port, UnitNode};
use forl_tankage::{
    BlendGrade, CharacterizedStock, DrawFraction, ElementMassFractionLimit, ElementQualitySpec,
    MassEnvelope, OriginPolicy, RefutasCard, SegClassId, SegregationRegistry, TankBlendProfile,
    TankContents, TankFarm, TankId, TankSeed, TankService, TankSpec,
};
use forl_world::blend_search::{
    BlendRequirements, BlendSearchRequest, BlendSourceOptions, CharacterizedBlendRequirements,
    search_blend,
};
use forl_world::{BoundaryContext, OperationalState};
use std::collections::BTreeMap;

pub const OIL: ComponentIx = ComponentIx(1);
pub const FG_PER_GRAM: u128 = 1_000_000_000_000_000;
pub const TEMPERATURE_MK: u32 = 313_150;

pub fn digest(name: &str) -> Digest32 {
    Digest32::of("forl.world.blend-recipe-fixture", name.as_bytes())
}

pub fn dependency(name: &str) -> DependencyRef {
    DependencyRef { kind: ReferenceKind::parse("blend-fixture").unwrap(), digest: digest(name) }
}

pub fn tank(number: u16) -> TankId {
    TankId::parse(&format!("blend-recipe/TK-{number}")).unwrap()
}

pub fn class() -> SegClassId { SegClassId::parse("synthetic-oil").unwrap() }

pub struct Materials {
    pub layout: ComponentLayout,
    pub weights: AtomicWeights,
}

impl Materials {
    pub fn new() -> Self {
        Self {
            layout: ComponentLayout::new(dependency("layout"), vec![(OIL,
                ComponentKind::Pseudocomponent {
                    cut: ReferenceKind::parse("oil").unwrap(), characterization: dependency("oil"),
                },
            )]).unwrap(),
            weights: AtomicWeights::new(digest("integer-weights"), &[
                (1, 1_000_000), (6, 12_000_000), (16, 32_000_000),
            ]).unwrap(),
        }
    }

    pub fn oil(&self, carbon_umol: i64, sulfur_umol: i64) -> StreamInventory {
        StreamInventory::new(&self.layout, [(OIL, MaterialAmount::Attributed {
            bulk_umol: [carbon_umol, 0, sulfur_umol, 0, 0, 0, 0], ash_ug: 0,
        })], []).unwrap()
    }

    pub fn empty(&self) -> StreamInventory {
        StreamInventory::new(&self.layout, [], []).unwrap()
    }
}

impl Default for Materials {
    fn default() -> Self {
        Self::new()
    }
}

pub fn seed(number: u16, inventory: StreamInventory) -> TankSeed {
    TankSeed {
        spec: TankSpec {
            id: tank(number), service: if number == 3 { TankService::Blend } else { TankService::Intermediate },
            segregation: class(),
            envelope: MassEnvelope { heel_fg: 0, minimum_stock_fg: 0, maximum_fg: 10_000 * FG_PER_GRAM },
        },
        contents: TankContents::plain(inventory),
    }
}

pub fn make_farm(materials: &Materials, seeds: Vec<TankSeed>) -> TankFarm<'_> {
    TankFarm::new(
        &materials.layout, &materials.weights,
        SegregationRegistry::new(vec![class()], vec![(class(), class())]).unwrap(),
        OriginPolicy { retention_numerator: 1, retention_denominator: 100, max_entries: 8 }, seeds,
    ).unwrap()
}

pub fn opening_farm(materials: &Materials) -> TankFarm<'_> {
    make_farm(materials, vec![
        // 600 g actual low-viscosity, sulfur-free correcting stock.
        seed(1, materials.oil(50_000_000, 0)),
        // 400 g off-spec stock: 360 g C plus 40 g S, at 380 cSt.
        seed(3, materials.oil(30_000_000, 1_250_000)),
    ])
}

pub fn profile(materials: &Materials, farm: &TankFarm<'_>, number: u16, viscosity: f64) -> TankBlendProfile {
    TankBlendProfile::new(farm, &tank(number), CharacterizedStock::new(
        &materials.layout, &materials.weights, farm.tank(&tank(number)).unwrap().inventory().clone(),
        dependency(&format!("stock-{number}")), TEMPERATURE_MK, viscosity,
    ).unwrap()).unwrap()
}

pub fn sulfur(maximum_ppm: u64) -> ElementQualitySpec {
    ElementQualitySpec::new(vec![ElementMassFractionLimit {
        passport: PassportId::parse("PP-SITE-000001-BLEND-1-sulfur").unwrap(),
        element: 16, maximum_numerator: maximum_ppm, maximum_denominator: 1_000_000,
    }]).unwrap()
}

pub fn card() -> RefutasCard {
    RefutasCard::new(dependency("refutas"), TEMPERATURE_MK, [0.3, 2_000.0]).unwrap()
}

pub fn request(maximum_candidates: u64) -> BlendSearchRequest {
    BlendSearchRequest {
        destination: tank(3), at: SimTimeNs(1),
        sources: vec![BlendSourceOptions {
            tank: tank(1),
            fractions: (0..=6).map(|draw| DrawFraction::new(draw, 6 - draw).unwrap()).collect(),
            penalty_per_mass: 1,
        }],
        final_mass_range_fg: [400 * FG_PER_GRAM, 1000 * FG_PER_GRAM],
        maximum_candidates,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() > 2 { return Err("expected [maximum-viscosity-cst] [candidate-budget]".into()); }
    let maximum_cst = args.first().map(|s| s.parse()).transpose()?.unwrap_or(40.0);
    let budget = args.get(1).map(|s| s.parse()).transpose()?.unwrap_or(7);
    let materials = Materials::new();
    let farm = opening_farm(&materials);
    let before = farm.digest();
    let profiles = BTreeMap::from([(tank(1), profile(&materials, &farm, 1, 10.0))]);
    let heel = profile(&materials, &farm, 3, 380.0);
    let elements = sulfur(50_000);
    let card = card();
    let grade = BlendGrade::new(TEMPERATURE_MK, [0.0, maximum_cst])?;
    let requirements = BlendRequirements {
        elements: &elements,
        characterized: Some(CharacterizedBlendRequirements {
            source_profiles: &profiles, heel_profile: Some(&heel), card: &card, grade: &grade,
        }),
    };
    // Attach the opening stock to an accepted process checkpoint. The graph
    // supplies the independently audited material boundary; no process interval
    // is run or advanced by the instantaneous corrective blend.
    let reference = EnthalpyReferenceId(digest("operating-datum"));
    let energy_card = EnergyCard::new(UnitCardRef {
        id: UnitCardId::parse("card:blend:l0:transfer@0.1.0").unwrap(),
        digest: digest("transfer-card"),
    }, reference, 0).map_err(|error| format!("{error:?}"))?;
    let closure_card = energy_card.unit_card().clone();
    let mixer = Mixer::new(energy_card, 1)?;
    let unit = UnitId::parse("blend-recipe/MIX-1").unwrap();
    let port = Port::new(unit.clone(), 0);
    let graph = FlowsheetGraph::new(GraphSpec {
        site: UnitId::parse("blend-recipe/SITE-1").unwrap(), reference, closure_card,
        units: vec![UnitNode { id: unit, spec: mixer.spec().clone(), max_feed_mass_fg: None }],
        links: vec![], feeds: vec![port.clone()], products: vec![port],
    }).map_err(|error| format!("{error:?}"))?;
    let process = FlowsheetSequence::new(
        &graph, &materials.layout, &materials.weights, SimTimeNs(1), FlowsheetState::default(), 0,
    ).map_err(|error| format!("{error:?}"))?;
    let mut world = OperationalState::new(farm, process)?;
    let report = search_blend(world.farm(), request(budget), requirements)?;
    assert_eq!(world.farm().digest(), before);
    eprintln!("lane=synthetic gate_eligible=false completeness={:?} examined={} total={} feasible={} report={}",
        report.completeness(), report.examined(), report.total_candidates(), report.feasible(), report.digest());
    let Some(proposal) = report.best() else {
        eprintln!("no feasible candidate found in examined grid; rejected={:?}; first={:?}",
            report.rejected(), report.first_rejection());
        return Ok(());
    };
    let expected_head = world.head();
    let settled = world.settle_blend(BoundaryContext {
        graph: &graph, layout: &materials.layout, weights: &materials.weights,
    }, expected_head, proposal, requirements)?;
    let execution = &settled.execution;
    println!("tank,draw_weight,retained_weight,moved_mass_fg");
    for (draw, moved) in execution.physical().receipt.draws().iter().zip(&execution.physical().withdrawals) {
        println!("{},{},{},{}", draw.source.as_str(), draw.fraction.withdraw_weight(),
            draw.fraction.retained_weight(), moved.receipt.moved_mass_fg());
    }
    println!("product_mass_fg,sulfur_mass_fg,estimated_viscosity_cst,remaining_clean_stock_fg");
    println!("{},{},{:.12},{}", proposal.final_mass_fg(),
        proposal.element_quality().checks()[0].element_mass_fg,
        proposal.viscosity_quality().unwrap().viscosity_cst(), world.farm().tank(&tank(1)).unwrap().mass_fg());
    eprintln!("proposal={} execution={} final_farm={} world_head={} boundary={} process_time_ns={} {}",
        proposal.digest(), execution.digest(), world.farm().digest(), world.head(),
        settled.boundary.digest, world.now().0, forl_types::NoAuthorityFlags::new());
    Ok(())
}
