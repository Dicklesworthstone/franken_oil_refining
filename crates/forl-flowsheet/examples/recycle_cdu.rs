//! Synthetic L0 CutCard in a closed, exactly audited material recycle.
//!
//! Two invented components carry 2 and 3 J per whole micromole, respectively,
//! on one synthetic formation reference. Every stream is at that same fixed
//! state: this affine fixture law makes enthalpy additive without inferring
//! real temperatures, latent heat, caloric accuracy or refinery throughput.
//! The existing CDU material kernel supplies the component-specific recoveries.
//! Residue recycles through a mixing header until every C0 account and joule
//! agrees exactly. No tear mismatch is discharged as product or holdup.
//!
//! numbers: invented

use forl_balance::plant_energy::PlantEnergyBudget;
use forl_flowsheet::network::*;
use forl_flowsheet::{
    FlowsheetGraph, FlowsheetResult, FlowsheetState, GraphSpec, Link, Port, RunError, StepContext,
    UnitNode,
};
use forl_unitops::cdu::{CutCard, CutError, Draw, FeedAccount};
use std::collections::BTreeMap;

const FORMATION_J_PER_UMOL: [i64; 2] = [2, 3];

#[derive(Debug)]
pub enum ExampleKernelError {
    Network(NetworkKernelError),
    Cut(CutError),
    UnsupportedStock,
    EnergyOverflow,
}

fn toy_enthalpy(
    inventory: &StreamInventory,
    reference: EnthalpyReferenceId,
) -> Result<TotalEnthalpy, ExampleKernelError> {
    let mut joules = 0i128;
    for (&ix, row) in inventory.rows() {
        let coefficient = *FORMATION_J_PER_UMOL
            .get(ix.0 as usize)
            .ok_or(ExampleKernelError::UnsupportedStock)?;
        let MaterialAmount::Species {
            umol,
            carry_nmol: 0,
        } = row
        else {
            return Err(ExampleKernelError::UnsupportedStock);
        };
        joules = joules
            .checked_add(i128::from(*umol) * i128::from(coefficient))
            .ok_or(ExampleKernelError::EnergyOverflow)?;
    }
    if !inventory.traces().is_empty() {
        return Err(ExampleKernelError::UnsupportedStock);
    }
    let joules = i64::try_from(joules).map_err(|_| ExampleKernelError::EnergyOverflow)?;
    TotalEnthalpy::compose(
        FormationEnthalpy::on_reference(reference, joules),
        SensibleEnthalpy::on_reference(reference, 0),
        ResidualEnthalpy::on_reference(reference, 0),
        reference,
    )
    .map_err(|_| ExampleKernelError::EnergyOverflow)
}

fn energy_card(name: &str, reference: EnthalpyReferenceId, digest: Digest32) -> EnergyCard {
    EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse(name).unwrap(),
            digest,
        },
        reference,
        0,
    )
    .unwrap()
}

struct Meter(u64);
impl WorkMeter for Meter {
    fn charge(&mut self, units: WorkUnits) -> Result<(), Stop> {
        self.0 = self.0.checked_sub(units.0).ok_or(Stop::Budget)?;
        Ok(())
    }
    fn remaining(&self) -> WorkUnits {
        WorkUnits(self.0)
    }
}

/// Run an entirely synthetic problem. Every setup value below is a fixed
/// fixture; the only caller-controlled setting is the bounded tear-pass count.
pub fn run_case(max_passes: u32) -> Result<FlowsheetResult, RunError<ExampleKernelError>> {
    let revision = DependencyRef {
        kind: ReferenceKind::parse("synthetic").unwrap(),
        digest: Digest32::of("forl.example.cdu", b"two-component-layout-v1"),
    };
    let layout = ComponentLayout::new(
        revision,
        vec![
            (
                ComponentIx(0),
                ComponentKind::DefinedSpecies {
                    species: SpeciesToken::parse("fixture.light").unwrap(),
                    atoms: vec![(1, 14), (6, 6)].into(),
                    standard_state: ReferenceKind::parse("synthetic-liquid").unwrap(),
                },
            ),
            (
                ComponentIx(1),
                ComponentKind::DefinedSpecies {
                    species: SpeciesToken::parse("fixture.heavy").unwrap(),
                    atoms: vec![(1, 22), (6, 10)].into(),
                    standard_state: ReferenceKind::parse("synthetic-liquid").unwrap(),
                },
            ),
        ],
    )
    .unwrap();
    let mut energy_reference = Encoder::new();
    energy_reference.field(layout.digest().as_bytes());
    for coefficient in FORMATION_J_PER_UMOL {
        energy_reference.field(&coefficient.to_le_bytes());
    }
    let reference = EnthalpyReferenceId(Digest32::of(
        "forl.example.cdu.synthetic-formation.v1",
        &energy_reference.into_bytes(),
    ));
    let weights = AtomicWeights::new(
        Digest32::of("forl.example.cdu", b"synthetic-integer-weights-v1"),
        &[(1, 1_000_000), (6, 12_000_000)],
    )
    .unwrap();
    let rows = [
        (
            FeedAccount::Component(ComponentIx(0)),
            [0, 4, 0, 0, 0, 1, 0],
        ),
        (
            FeedAccount::Component(ComponentIx(1)),
            [0, 0, 0, 1, 0, 4, 0],
        ),
    ];
    let cut = CutCard::new(&layout, rows).unwrap();
    let mut parameters = Encoder::new();
    parameters.field(layout.digest().as_bytes());
    parameters.field(reference.0.as_bytes());
    for (index, (_, recoveries)) in rows.iter().enumerate() {
        parameters.field(&(index as u32).to_le_bytes());
        for recovery in recoveries {
            parameters.field(&recovery.to_le_bytes());
        }
    }
    let cdu_card = energy_card(
        "card:cdu:l0:synthetic-recycle@1.0.0",
        reference,
        Digest32::of("forl.example.cdu.cut-card.v1", &parameters.into_bytes()),
    );
    let cdu = FnKernel::new(
        KernelSpec {
            card: cdu_card,
            rung: Rung::L0,
            inlet_count: 1,
            outlet_count: 7,
            holdup_count: 0,
            sink_count: 0,
        },
        move |layout: &ComponentLayout,
              inputs: &[ProcessStream],
              _: &[ProcessHoldup]|
              -> Result<KernelOutput, ExampleKernelError> {
            let input = inputs.first().ok_or(ExampleKernelError::UnsupportedStock)?;
            let products = cut
                .run(layout, &input.inventory)
                .map_err(ExampleKernelError::Cut)?;
            let mut output = KernelOutput::transfer(Vec::with_capacity(7));
            output.apportionment_receipts = products.receipts;
            for inventory in products.streams {
                let enthalpy = toy_enthalpy(&inventory, reference)?;
                output.outlets.push(ProcessStream {
                    inventory,
                    enthalpy,
                });
            }
            Ok(output)
        },
    )
    .unwrap();
    let mixer = Mixer::new(
        energy_card(
            "card:header:l0:synthetic-recycle@1.0.0",
            reference,
            Digest32::of("forl.example.cdu", b"mixing-header-v1"),
        ),
        2,
    )
    .unwrap();
    let mixer = FnKernel::new(
        mixer.spec().clone(),
        move |layout: &ComponentLayout, inputs: &[ProcessStream], opening: &[ProcessHoldup]| {
            mixer
                .evaluate(layout, inputs, opening)
                .map_err(ExampleKernelError::Network)
        },
    )
    .unwrap();
    let mixer_id = UnitId::parse("SITE-SYNTH/HEADER-1").unwrap();
    let cdu_id = UnitId::parse("SITE-SYNTH/CDU-1").unwrap();
    let fresh_port = Port::new(mixer_id.clone(), 0);
    let tear_port = Port::new(cdu_id.clone(), Draw::AtmosphericResidue as usize);
    let graph = FlowsheetGraph::new(GraphSpec {
        site: UnitId::parse("SITE-SYNTH/SITE-1").unwrap(),
        closure_card: UnitCardRef {
            id: UnitCardId::parse("card:header:l0:site-closure@1.0.0").unwrap(),
            digest: Digest32::of("forl.example.cdu", b"boundary-closure-v1"),
        },
        reference,
        units: vec![
            UnitNode {
                id: mixer_id.clone(),
                spec: mixer.spec().clone(),
                max_feed_mass_fg: None,
            },
            UnitNode {
                id: cdu_id.clone(),
                spec: cdu.spec().clone(),
                max_feed_mass_fg: None,
            },
        ],
        links: vec![
            Link {
                outlet: Port::new(mixer_id.clone(), 0),
                inlet: Port::new(cdu_id.clone(), 0),
                tear: false,
            },
            Link {
                outlet: tear_port.clone(),
                inlet: Port::new(mixer_id.clone(), 1),
                tear: true,
            },
        ],
        feeds: vec![fresh_port.clone()],
        products: Draw::ALL
            .into_iter()
            .filter(|draw| *draw != Draw::AtmosphericResidue)
            .map(|draw| Port::new(cdu_id.clone(), draw as usize))
            .collect(),
    })
    .unwrap();
    let fresh_inventory = StreamInventory::new(
        &layout,
        [0, 1].map(|i| {
            (
                ComponentIx(i),
                MaterialAmount::Species {
                    umol: 10_000,
                    carry_nmol: 0,
                },
            )
        }),
        [],
    )
    .unwrap();
    let fresh = ProcessStream {
        enthalpy: toy_enthalpy(&fresh_inventory, reference).unwrap(),
        inventory: fresh_inventory,
    };
    let empty = StreamInventory::new(&layout, [], []).unwrap();
    let state = FlowsheetState {
        tears: BTreeMap::from([(
            tear_port,
            ProcessStream {
                enthalpy: toy_enthalpy(&empty, reference).unwrap(),
                inventory: empty,
            },
        )]),
        ..Default::default()
    };
    let feeds = BTreeMap::from([(fresh_port, fresh)]);
    let kernels: BTreeMap<UnitId, &dyn UnitKernel<Error = ExampleKernelError>> = BTreeMap::from([
        (
            mixer_id,
            &mixer as &dyn UnitKernel<Error = ExampleKernelError>,
        ),
        (cdu_id, &cdu as &dyn UnitKernel<Error = ExampleKernelError>),
    ]);
    let mut meter = Meter(2 * u64::from(max_passes));
    graph.run(
        StepContext {
            step: SimTimeNs(0),
            layout: &layout,
            weights: &weights,
            feeds: &feeds,
            max_passes,
            meter: &mut meter,
            energy_budget: PlantEnergyBudget {
                max_abs_residual_j: 0,
                max_cumulative_abs_residual_j: 0,
            },
        },
        &state,
        &kernels,
    )
}

fn amount(stream: &ProcessStream, ix: u32) -> i64 {
    match stream.inventory.rows().get(&ComponentIx(ix)) {
        Some(MaterialAmount::Species { umol, .. }) => *umol,
        None => 0,
        _ => unreachable!("the fixture contains only defined species"),
    }
}

fn main() -> Result<(), String> {
    eprintln!("lane=synthetic gate_eligible=false");
    let max_passes = std::env::args()
        .nth(1)
        .map(|v| v.parse::<u32>())
        .transpose()
        .map_err(|e| e.to_string())?
        .unwrap_or(128);
    let result =
        run_case(max_passes).map_err(|e| format!("refusal {:?}: {e:?}", e.refusal_code()))?;
    println!("product,light_umol,heavy_umol,enthalpy_j");
    for (port, stream) in &result.products {
        println!(
            "{:?},{},{},{}",
            Draw::ALL[port.index],
            amount(stream, 0),
            amount(stream, 1),
            stream
                .flow_enthalpy_on(result.receipt.energy.reference)
                .map_err(|e| format!("{e:?}"))?
        );
    }
    eprintln!(
        "passes={} material_digest={:?} energy_residual_j={} receipt={:?}",
        result.receipt.passes,
        result.receipt.material.digest,
        result.receipt.energy.residual_j,
        result.receipt.digest()
    );
    Ok(())
}
