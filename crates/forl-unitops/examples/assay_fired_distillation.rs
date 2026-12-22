//! A measured synthetic crude charge, actual firing fuel, and caloric CDU cuts.
//! Supplied fixed recoveries and caloric coefficients are an L0 development case,
//! not a qualified fractionation, furnace-design, or plant-performance model.
//!
//! numbers: invented
#![forbid(unsafe_code)]

#[path = "assay_distillation.rs"]
#[allow(dead_code)]
mod sample;

use forl_assay::AsOf;
use forl_balance::IntegerApportioner;
use forl_balance::closure::StepMaterials;
use forl_balance::energy::EnergyStep;
use forl_balance::guard::ScheduledStep;
use forl_balance::unit_step::{UnitStep, UnitStepError, UnitStepReceipt, audit_unit_step};
use forl_basis::TbpBasisPair;
use forl_unitops::cdu::{
    Draw,
    assay::{AssayedCharge, AtmosphericCutpoints},
};
use forl_unitops::combustion::{
    CombustionCard, CombustionDomain, CombustionFuel, CombustionSpecies, CombustionTarget,
};
use forl_unitops::network::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_unitops::network::cdu::{CduKernel, CduKernelError, CduOperation, CutOutletState};
use forl_unitops::network::fired_heater::{
    FiredHeaterError, FiredHeaterKernel, FiredHeaterOperation, FiredHeaterReport,
    HeatRecoveryFraction,
};
use forl_unitops::network::*;
use std::collections::BTreeMap;

// Named species follow the 180 five-degree TBP bins. The measured residue slot
// is appended by the assay projection after these named species.
pub const CH4: ComponentIx = ComponentIx(180);
pub const O2: ComponentIx = ComponentIx(181);
pub const CO2: ComponentIx = ComponentIx(182);
pub const WATER: ComponentIx = ComponentIx(183);
pub const N2: ComponentIx = ComponentIx(184);
pub const SO2: ComponentIx = ComponentIx(185);
const FG_PER_KG: i128 = 1_000_000_000_000_000_000;

fn digest(label: &str) -> Digest32 {
    Digest32::of("forl.example.assay-fired-distillation", label.as_bytes())
}

pub fn reference() -> EnthalpyReferenceId {
    EnthalpyReferenceId(digest("synthetic-caloric-reference-300K-v1"))
}

#[derive(Debug)]
pub enum TrainError {
    InvalidFuel,
    FurnaceTargetUnmet { unserved_j: u64 },
    Setup(String),
    Heater(FiredHeaterError),
    Column(CduKernelError),
    Audit(UnitStepError),
}

impl std::fmt::Display for TrainError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for TrainError {}

fn checked<T, E: std::fmt::Debug>(value: Result<T, E>) -> Result<T, TrainError> {
    value.map_err(|error| TrainError::Setup(format!("{error:?}")))
}

pub struct TrainRun {
    pub layout: ComponentLayout,
    pub weights: AtomicWeights,
    pub assay: Digest32,
    pub cargo: Digest32,
    pub feeds: [ProcessStream; 3],
    pub heater: KernelOutput,
    pub heater_report: FiredHeaterReport,
    pub column: KernelOutput,
    pub draw_mass_fg: [i128; 7],
    /// Heater, CDU and complete fuel-to-products boundary, in that order.
    pub audits: [UnitStepReceipt; 3],
    pub digest: Digest32,
}

fn species(name: &str, atoms: &[(u8, u16)]) -> ComponentKind {
    ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(name).unwrap(),
        atoms: atoms.to_vec().into(),
        standard_state: ReferenceKind::parse("synthetic-300K").unwrap(),
    }
}

fn source(id: &str, identity: Digest32) -> Result<EnergyCard, TrainError> {
    checked(EnergyCard::new(
        UnitCardRef {
            id: checked(UnitCardId::parse(id))?,
            digest: identity,
        },
        reference(),
        0,
    ))
}

fn combustion(layout: &ComponentLayout, card: UnitCardRef) -> Result<CombustionCard, TrainError> {
    checked(CombustionCard::new(
        card,
        layout,
        CombustionSpecies {
            oxygen: O2,
            water: WATER,
            carbon_dioxide: CO2,
            sulfur_dioxide: SO2,
        },
        vec![CombustionFuel::Hydrocarbon {
            component: CH4,
            species: SpeciesToken::parse("CH4").unwrap(),
            carbon: 1,
            hydrogen: 4,
        }],
        [N2],
        vec![CombustionTarget {
            fuel: CH4,
            numerator: 1,
            denominator: 1,
        }],
        CombustionDomain {
            temperature_k: [300.0, 1500.0],
            maximum_feed_nmol: Some(250_000_000_000),
        },
    ))
}

fn caloric(layout: &ComponentLayout) -> Result<CaloricPackage, TrainError> {
    let cards = layout
        .slots()
        .iter()
        .map(|(slot, kind)| {
            let formation = if [CO2, WATER].contains(slot) {
                -10_000_000.0
            } else {
                0.0
            };
            let cp = if matches!(kind, ComponentKind::DefinedSpecies { .. }) {
                1000.0
            } else {
                2000.0
            };
            Ok((
                *slot,
                checked(CaloricCard::new(
                    reference(),
                    CaloricCoefficients {
                        reference_temperature_k: 300.0,
                        liquid_reference_j_per_kg: formation,
                        vaporization_at_reference_j_per_kg: 0.0,
                        liquid_cp_j_per_kg_k: cp,
                        vapor_cp_j_per_kg_k: cp,
                    },
                    CaloricDomain {
                        minimum_temperature_k: 250.0,
                        maximum_temperature_k: 1600.0,
                        minimum_pressure_pa: 100_000.0,
                        maximum_pressure_pa: 200_000.0,
                    },
                ))?,
            ))
        })
        .collect::<Result<BTreeMap<_, _>, TrainError>>()?;
    checked(CaloricPackage::new(
        layout,
        reference(),
        cards,
        BTreeMap::new(),
    ))
}

fn feed(
    layout: &ComponentLayout,
    inventory: StreamInventory,
    weights: &AtomicWeights,
    caloric: &CaloricPackage,
    phase: CaloricPhase,
) -> Result<ProcessStream, TrainError> {
    let enthalpy =
        checked(caloric.evaluate(layout, &inventory, weights, 300.0, 150_000.0, phase))?.enthalpy;
    Ok(ProcessStream {
        inventory,
        enthalpy,
    })
}

#[allow(
    clippy::too_many_arguments,
    reason = "each argument is a separate declared input of the operation"
)]
fn audit(
    unit: &str,
    rung: Rung,
    card: &EnergyCard,
    layout: &ComponentLayout,
    weights: &AtomicWeights,
    inputs: &[ProcessStream],
    output: &KernelOutput,
    model: MolecularModel<'_>,
) -> Result<UnitStepReceipt, TrainError> {
    if !output.closing_holdup.is_empty() || !output.sinks.is_empty() {
        return Err(TrainError::Setup(
            "this train declares only flowing material ports".into(),
        ));
    }
    let material_in: Vec<_> = inputs.iter().map(|s| s.inventory.clone()).collect();
    let material_out: Vec<_> = output.outlets.iter().map(|s| s.inventory.clone()).collect();
    let energy_in: Vec<&dyn FlowEnthalpyPort> =
        inputs.iter().map(|s| s as &dyn FlowEnthalpyPort).collect();
    let energy_out: Vec<&dyn FlowEnthalpyPort> = output
        .outlets
        .iter()
        .map(|s| s as &dyn FlowEnthalpyPort)
        .collect();
    audit_unit_step(UnitStep {
        key: &ScheduledStep {
            unit: checked(UnitId::parse(unit))?,
            step: SimTimeNs(0),
        },
        rung,
        card,
        layout,
        weights,
        materials: StepMaterials {
            inflows: &material_in,
            outflows: &material_out,
            ..Default::default()
        },
        model,
        energy: EnergyStep {
            inlets: &energy_in,
            outlets: &energy_out,
            heat_into_unit_j: output.heat_into_unit_j,
            shaft_work_by_unit_j: output.shaft_work_by_unit_j,
            ..Default::default()
        },
    })
    .map_err(TrainError::Audit)
}

/// Execute one 14 kg synthetic cargo with 0..=20 mol CH4 and fixed actual air.
/// Inadequate firing refuses the declared 600 K feed/product operating point.
pub fn run(methane_moles: u32) -> Result<TrainRun, TrainError> {
    if methane_moles > 20 {
        return Err(TrainError::InvalidFuel);
    }
    let (book, batch, sample_basis, axis) = sample::fixture();
    let ComponentKind::Pseudocomponent {
        characterization, ..
    } = &sample_basis.coarse().slots()[0].1
    else {
        return Err(TrainError::Setup(
            "sample basis has no assay characterization".into(),
        ));
    };
    let basis = checked(TbpBasisPair::new(
        characterization,
        &[
            species("CH4", &[(1, 4), (6, 1)]),
            species("O2", &[(8, 2)]),
            species("CO2", &[(6, 1), (8, 2)]),
            species("H2O", &[(1, 2), (8, 1)]),
            species("N2", &[(7, 2)]),
            species("SO2", &[(8, 2), (16, 1)]),
        ],
    ))?;
    let cutoff = checked(AsOf::at(axis, SimTimeNs(7)))?;
    let revision = checked(book.select("grade:synthetic-medium", &batch, SimTimeNs(0), &cutoff))?;
    let cut = checked(revision.cut_at(SimTimeNs(0), &cutoff, &basis, &IntegerApportioner))?;
    let companions = checked(StreamInventory::new(cut.layout(), [], []))?;
    let sample = checked(AssayedCharge::from_cut(&cut, &companions))?;
    let weights = checked(AtomicWeights::new(
        digest("integer-atomic-weights"),
        &[
            (1, 1_000_000),
            (6, 12_000_000),
            (7, 14_000_000),
            (8, 16_000_000),
            (16, 32_000_000),
        ],
    ))?;
    let cargo =
        checked(sample.scale_to_cargo(digest("synthetic-14kg-lift"), &weights, 14 * FG_PER_KG, 0))?;
    let charge = cargo.charge();
    let layout = charge.layout();
    let properties = caloric(layout)?;
    let species_inventory = |rows: &[(ComponentIx, i64)]| {
        checked(StreamInventory::new(
            layout,
            rows.iter().map(|&(slot, umol)| {
                (
                    slot,
                    MaterialAmount::Species {
                        umol,
                        carry_nmol: 0,
                    },
                )
            }),
            [],
        ))
    };
    let feeds = [
        feed(
            layout,
            charge.inventory().clone(),
            &weights,
            &properties,
            CaloricPhase::Liquid,
        )?,
        feed(
            layout,
            species_inventory(&[(CH4, i64::from(methane_moles) * 1_000_000)])?,
            &weights,
            &properties,
            CaloricPhase::Vapor,
        )?,
        feed(
            layout,
            species_inventory(&[(O2, 40_000_000), (N2, 150_000_000)])?,
            &weights,
            &properties,
            CaloricPhase::Vapor,
        )?,
    ];
    let heater_source = source(
        "card:fired-heater:l1:synthetic-assay@0.1.0",
        digest("furnace-source"),
    )?;
    let reactor = combustion(layout, heater_source.unit_card().clone())?;
    let heater = FiredHeaterKernel::new(
        layout,
        heater_source,
        reactor,
        &weights,
        &properties,
        FiredHeaterOperation {
            combustion_temperature_k: 1200.0,
            flue_temperature_k: 300.0,
            pressure_pa: 150_000.0,
            process_phase: CaloricPhase::Liquid,
            process_temperature_k: [300.0, 600.0],
            requested_heat_j: 8_400_000,
            maximum_absorbed_heat_j: 8_400_000,
            recovery: HeatRecoveryFraction {
                numerator: 3,
                denominator: 4,
            },
            maximum_rejected_heat_j: 20_000_000,
            temperature_iterations: 96,
        },
    )
    .map_err(TrainError::Heater)?;
    let heater_run = heater
        .evaluate_with_report(layout, &feeds, &[])
        .map_err(TrainError::Heater)?;
    let heater_audit = audit(
        "assay-fired/HEATER-1",
        heater.spec().rung,
        &heater.spec().card,
        layout,
        &weights,
        &feeds,
        &heater_run.output,
        heater.molecular_model(&heater_run.output),
    )?;

    let cut_card = checked(charge.cut_card(
        checked(AtmosphericCutpoints::new([-50, 150, 150, 200, 250]))?,
        [],
    ))?;
    let outlets =
        [300.0, 360.0, 400.0, 450.0, 500.0, 600.0, 350.0].map(|temperature_k| CutOutletState {
            temperature_k,
            pressure_pa: 150_000.0,
            phase: CaloricPhase::Liquid,
        });
    let mut operation = CduOperation {
        outlets,
        heat_duty_j: [-20_000_000, 0],
    };
    operation.outlets[0].phase = CaloricPhase::Vapor;
    let column = CduKernel::new(
        layout,
        source("card:cdu:l0:synthetic-assay@0.1.0", digest("column-source"))?,
        cut_card,
        1,
        &weights,
        &properties,
        operation,
    )
    .map_err(TrainError::Column)?;
    let column_inputs = std::slice::from_ref(&heater_run.output.outlets[0]);
    let column_output = column
        .evaluate(layout, column_inputs, &[])
        .map_err(TrainError::Column)?;
    // A thermally possible set of final products alone does not establish that
    // the furnace reached the supplied feed temperature for these recoveries.
    if heater_run.report.unserved_heat_j != 0 {
        return Err(TrainError::FurnaceTargetUnmet {
            unserved_j: heater_run.report.unserved_heat_j,
        });
    }
    let column_audit = audit(
        "assay-fired/CDU-1",
        column.spec().rung,
        &column.spec().card,
        layout,
        &weights,
        column_inputs,
        &column_output,
        column.molecular_model(&column_output),
    )?;

    let mut identity = Encoder::new();
    identity.field(charge.revision_digest().as_bytes());
    identity.field(cargo.digest().as_bytes());
    identity.field(&methane_moles.to_le_bytes());
    identity.field(heater_audit.digest().as_bytes());
    identity.field(column_audit.digest().as_bytes());
    let boundary_card = source(
        "card:assay-fired-train:l0:synthetic@0.1.0",
        Digest32::of(
            "forl.example.assay-fired-train.boundary.v1",
            &identity.into_bytes(),
        ),
    )?;
    let boundary_reactor = combustion(layout, boundary_card.unit_card().clone())?;
    let mut boundary = KernelOutput::transfer(column_output.outlets.clone());
    boundary.outlets.push(heater_run.output.outlets[1].clone());
    boundary.heat_into_unit_j = heater_run
        .output
        .heat_into_unit_j
        .checked_add(column_output.heat_into_unit_j)
        .ok_or_else(|| TrainError::Setup("boundary heat overflow".into()))?;
    boundary.reaction_extents = heater_run.output.reaction_extents.clone();
    let boundary_audit = audit(
        "assay-fired/BOUNDARY-1",
        Rung::L0,
        &boundary_card,
        layout,
        &weights,
        &feeds,
        &boundary,
        MolecularModel::Reactions {
            matrix: boundary_reactor.reactions(),
            extents: &boundary.reaction_extents,
        },
    )?;
    let mut draw_mass_fg = [0; 7];
    for (mass, stream) in draw_mass_fg.iter_mut().zip(&column_output.outlets) {
        *mass = checked(weights.mass_fg(&checked(stream.inventory.elements(layout))?))?;
    }
    let result_digest = boundary_audit.digest();
    Ok(TrainRun {
        layout: layout.clone(),
        weights,
        assay: charge.revision_digest(),
        cargo: cargo.digest(),
        feeds,
        heater: heater_run.output,
        heater_report: heater_run.report,
        column: column_output,
        draw_mass_fg,
        audits: [heater_audit, column_audit, boundary_audit],
        digest: result_digest,
    })
}

fn main() -> Result<(), TrainError> {
    let mut args = std::env::args().skip(1);
    let fuel = args
        .next()
        .map(|value| checked(value.parse::<u32>()))
        .transpose()?
        .unwrap_or(20);
    if args.next().is_some() {
        return Err(TrainError::Setup(
            "usage: assay_fired_distillation [methane-moles-0-through-20]".into(),
        ));
    }
    let run = run(fuel)?;
    println!("lane=synthetic gate_eligible=false truth_qualified=false");
    println!(
        "assay={} cargo={} boundary={}",
        run.assay, run.cargo, run.digest
    );
    println!(
        "methane_mol={fuel} absorbed_heat_j={} rejected_heat_j={} cdu_heat_j={}",
        run.heater_report.absorbed_heat_j,
        run.heater_report.rejected_heat_j,
        run.column.heat_into_unit_j
    );
    println!("draw,mass_fg,enthalpy_j");
    for (i, draw) in Draw::ALL.into_iter().enumerate() {
        println!(
            "{draw:?},{},{}",
            run.draw_mass_fg[i],
            checked(run.column.outlets[i].flow_enthalpy_on(reference()))?
        );
    }
    for receipt in run.audits {
        println!(
            "audit={} digest={} energy_residual_j={}",
            receipt.key().unit,
            receipt.digest(),
            receipt.energy().residual_j
        );
    }
    Ok(())
}
