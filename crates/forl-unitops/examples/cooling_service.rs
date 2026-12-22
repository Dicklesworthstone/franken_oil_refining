//! Synthetic cooling service: actual water, weather, fouling and unmet duty.
//! Run on an authorized RCH worker or DSR build host. This sensible-segment
//! example does not calculate IF97 states or condenser phase equilibrium.
//!
//! numbers: invented
use forl_balance::closure::StepMaterials;
use forl_balance::energy::EnergyStep;
use forl_balance::guard::ScheduledStep;
use forl_balance::unit_step::{UnitStep, audit_unit_step};
use forl_unitops::cooling_water::{
    CoolingWaterCard, CoolingWaterOperation, CoolingWaterParameters,
};
use forl_unitops::network::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_unitops::network::cooling_water::{CoolingWaterKernel, CoolingWaterSettings};
use forl_unitops::network::*;
use std::collections::BTreeMap;

const OIL: ComponentIx = ComponentIx(0);
const WATER: ComponentIx = ComponentIx(1);
const USAGE: &str = "cooling_service [wet-bulb-K=295] [actual-water-percent=100] [fouling-m2-K/W=0] [requested-cooling-J=300000]";

fn checked<T, E: std::fmt::Debug>(result: Result<T, E>) -> Result<T, String> {
    result.map_err(|error| format!("{error:?}"))
}

fn arg<T: std::str::FromStr>(args: &[String], index: usize, default: &str) -> Result<T, String>
where
    T::Err: std::fmt::Debug,
{
    checked(
        args.get(index)
            .map(String::as_str)
            .unwrap_or(default)
            .parse(),
    )
}

fn nmol(stream: &ProcessStream, component: ComponentIx) -> Result<i128, String> {
    match stream.inventory.rows().get(&component) {
        None => Ok(0),
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            Ok(i128::from(*umol) * 1000 + i128::from(*carry_nmol))
        }
        _ => Err("fixture requires defined species".into()),
    }
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() == 1 && matches!(args[0].as_str(), "--help" | "-h") {
        println!("{USAGE}");
        return Ok(());
    }
    if args.len() > 4 {
        return Err(USAGE.into());
    }
    let wet_bulb_k: f64 = arg(&args, 0, "295")?;
    let water_percent: u64 = arg(&args, 1, "100")?;
    let fouling: f64 = arg(&args, 2, "0")?;
    let requested: u64 = arg(&args, 3, "300000")?;
    // One percent is exactly 355,000 umol: no float-to-stock conversion.
    let water_umol = checked(i64::try_from(
        water_percent
            .checked_mul(355_000)
            .ok_or("water stock overflow")?,
    ))?;
    let revision = DependencyRef {
        kind: checked(ReferenceKind::parse("synthetic"))?,
        digest: Digest32::of("cooling-service-example", b"material-v1"),
    };
    let mut slots = Vec::new();
    for (component, name, atoms) in [
        (OIL, "C10H22", vec![(1, 22), (6, 10)]),
        (WATER, "H2O", vec![(1, 2), (8, 1)]),
    ] {
        slots.push((
            component,
            ComponentKind::DefinedSpecies {
                species: checked(SpeciesToken::parse(name))?,
                atoms: atoms.into(),
                standard_state: checked(ReferenceKind::parse("synthetic"))?,
            },
        ));
    }
    let layout = checked(ComponentLayout::new(revision, slots))?;
    let weights = checked(AtomicWeights::new(
        Digest32::of("cooling-service-example", b"integer-weights"),
        &[(1, 1_000_000), (6, 12_000_000), (8, 16_000_000)],
    ))?;
    let reference = EnthalpyReferenceId(Digest32::of("cooling-service-example", b"formation-v1"));
    let mut properties = BTreeMap::new();
    for (component, cp, formation) in [(OIL, 2000.0, -1000.0), (WATER, 4000.0, -10_000_000.0)] {
        properties.insert(
            component,
            checked(CaloricCard::new(
                reference,
                CaloricCoefficients {
                    reference_temperature_k: 300.0,
                    liquid_reference_j_per_kg: formation,
                    vaporization_at_reference_j_per_kg: 0.0,
                    liquid_cp_j_per_kg_k: cp,
                    vapor_cp_j_per_kg_k: cp,
                },
                CaloricDomain {
                    minimum_temperature_k: 280.0,
                    maximum_temperature_k: 600.0,
                    minimum_pressure_pa: 100_000.0,
                    maximum_pressure_pa: 200_000.0,
                },
            ))?,
        );
    }
    let caloric = checked(CaloricPackage::new(
        &layout,
        reference,
        properties,
        BTreeMap::new(),
    ))?;
    let cooler = checked(CoolingWaterCard::new(CoolingWaterParameters {
        area_m2: 36.0,
        clean_u_w_per_m2_k: 71.0,
        wet_bulb_temperature_k: [280.0, 340.0],
        approach_k: 5.0,
        process_temperature_k: [280.0, 600.0],
        maximum_return_temperature_k: 450.0,
        maximum_transfer_w: 1_000_000,
    }))?;
    let supply_k = checked(cooler.supply_temperature_k(wet_bulb_k))?;
    let source = checked(EnergyCard::new(
        UnitCardRef {
            id: checked(UnitCardId::parse("card:cooling-water:l1:synthetic@0.1.0"))?,
            digest: Digest32::of("cooling-service-example", b"source-v1"),
        },
        reference,
        0,
    ))?;
    let kernel = checked(CoolingWaterKernel::new(
        &layout,
        source,
        cooler,
        &weights,
        &caloric,
        CoolingWaterSettings {
            operation: CoolingWaterOperation {
                wet_bulb_temperature_k: wet_bulb_k,
                fouling_resistance_m2_k_per_w: fouling,
                interval_seconds: 1,
            },
            water_component: WATER,
            process_phase: CaloricPhase::Liquid,
            process_pressure_pa: 150_000.0,
            cooling_water_pressure_pa: 150_000.0,
            requested_heat_j: requested,
            temperature_iterations: 64,
        },
    ))?;
    let mut inputs = Vec::new();
    for (component, umol, temperature) in [(OIL, 9_000_000, 500.0), (WATER, water_umol, supply_k)] {
        let inventory = checked(StreamInventory::new(
            &layout,
            [(
                component,
                MaterialAmount::Species {
                    umol,
                    carry_nmol: 0,
                },
            )],
            [],
        ))?;
        let enthalpy = checked(caloric.evaluate(
            &layout,
            &inventory,
            &weights,
            temperature,
            150_000.0,
            CaloricPhase::Liquid,
        ))?
        .enthalpy;
        inputs.push(ProcessStream {
            inventory,
            enthalpy,
        });
    }
    let run = kernel
        .evaluate_with_report(&layout, &inputs, &[])
        .map_err(|error| {
            format!(
                "refusal {:?} owner={} {error:?}",
                error.refusal_code(),
                error.raised_by()
            )
        })?;
    let output = &run.output;
    let material_in: Vec<_> = inputs
        .iter()
        .map(|stream| stream.inventory.clone())
        .collect();
    let material_out: Vec<_> = output
        .outlets
        .iter()
        .map(|stream| stream.inventory.clone())
        .collect();
    let energy_in: Vec<&dyn FlowEnthalpyPort> = inputs
        .iter()
        .map(|stream| stream as &dyn FlowEnthalpyPort)
        .collect();
    let energy_out: Vec<&dyn FlowEnthalpyPort> = output
        .outlets
        .iter()
        .map(|stream| stream as &dyn FlowEnthalpyPort)
        .collect();
    let receipt = checked(audit_unit_step(UnitStep {
        key: &ScheduledStep {
            unit: checked(UnitId::parse("cooling-demo/HEADER-1"))?,
            step: SimTimeNs(0),
        },
        rung: kernel.spec().rung,
        card: &kernel.spec().card,
        layout: &layout,
        weights: &weights,
        materials: StepMaterials {
            inflows: &material_in,
            outflows: &material_out,
            ..Default::default()
        },
        model: kernel.molecular_model(output),
        energy: EnergyStep {
            inlets: &energy_in,
            outlets: &energy_out,
            heat_into_unit_j: output.heat_into_unit_j,
            shaft_work_by_unit_j: output.shaft_work_by_unit_j,
            ..Default::default()
        },
    }))?;
    let r = &run.report;
    println!(
        "wet_bulb_k,actual_water_percent,supply_k,capacity_j,delivered_j,unmet_j,process_outlet_k,water_return_k,oil_nmol,water_nmol,energy_residual_j"
    );
    println!(
        "{wet_bulb_k},{water_percent},{supply_k},{},{},{},{:.6},{:.6},{},{},{}",
        r.maximum_heat_j,
        r.transferred_heat_j,
        r.unserved_heat_j,
        r.process_outlet_temperature_k,
        r.water_return_temperature_k,
        nmol(&output.outlets[0], OIL)?,
        nmol(&output.outlets[1], WATER)?,
        receipt.energy().residual_j,
    );
    eprintln!(
        "lane=synthetic gate_eligible=false phase_model=prescribed_single_phase operation_card={} receipt={} process_inventory={} water_inventory={}",
        kernel.spec().card.unit_card().digest,
        receipt.digest(),
        output.outlets[0].inventory.digest(),
        output.outlets[1].inventory.digest(),
    );
    eprintln!(
        "exchanger_limited={} water_return_limited={} process_temperature_limited={} rated_limited={} no_cooling_water={}",
        r.exchanger_limited,
        r.water_return_limited,
        r.process_temperature_limited,
        r.rated_limited,
        r.capacity.no_cooling_water,
    );
    Ok(())
}
