//! A purge reaches the flare with its composition, and sulfur in a heater's fuel leaves as SO2 at the heater's own stack.

#[allow(
    dead_code,
    reason = "each file that includes this module uses its own part of it"
)]
#[path = "../examples/fuel_utilities/material.rs"]
mod material;

use forl_balance::plant_energy::PlantEnergyBudget;
use forl_emissions::{
    AttributionPlan, OutletDestination, OutletId, OutletRoute, PhysicalEmissions, Pollutant,
    SourceClass, SourceRef,
};
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::fired_heater::{
    FiredHeaterError, FiredHeaterKernel, FiredHeaterOperation, HeatRecoveryFraction,
};
use forl_flowsheet::network::utilities::{
    CombustionKernel, CombustionOperation, UtilitiesKernelError,
};
use forl_flowsheet::{
    FlowsheetGraph, FlowsheetResult, FlowsheetState, GraphSpec, Link, Port, StepContext, UnitNode,
    network::*,
};
use material::{
    C2H6, CH4, CO, CO2, Fixture, H2, H2S, N2, O2, OIL, PRESSURE_PA, PROCESS_UMOL, SO2, WATER,
};
use std::collections::BTreeMap;

/// What circulates in µmol: hydrogen, methane and hydrogen sulfide.
const RECYCLE: [(ComponentIx, i64); 3] = [(H2, 8_000_000), (CH4, 1_000_000), (H2S, 100_000)];
/// What a relief valve lets go in the same step.
const RELIEF: [(ComponentIx, i64); 4] = [(H2, 10_000), (CH4, 80_000), (C2H6, 10_000), (H2S, 1_000)];
const FUEL_METHANE: i64 = 500_000;
/// Enough for either burner.
const AIR: [(ComponentIx, i64); 2] = [(O2, 2_100_000), (N2, 7_900_000)];

fn id(name: &str) -> UnitId {
    UnitId::parse(&format!("test/{name}-1")).unwrap()
}

fn port(name: &str, index: usize) -> Port {
    Port::new(id(name), index)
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

type Kernel<'a> = &'a dyn UnitKernel<Error = String>;

fn describe<E: std::fmt::Debug>(error: E) -> String {
    format!("{error:?}")
}

/// A splitter purges tenths of a recycle into the relief header, which feeds a flare that burns 98 % of every fuel. Beside
/// it a heater burns all of its own fuel.
fn run(f: &Fixture, purged_tenths: u8, fuel_acid: i64) -> FlowsheetResult {
    let splitter = EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse("card:header:l0:purge@0.1.0").unwrap(),
            digest: Digest32::of("purge-to-flare", b"splitter"),
        },
        f.reference,
        0,
    )
    .unwrap();
    let parts = [10 - purged_tenths, purged_tenths].map(u64::from).to_vec();
    let purge = MapError::new(
        ExactSplitter::new(splitter, parts).unwrap(),
        describe::<NetworkKernelError>,
    );
    let header = MapError::new(
        Mixer::new(f.mixer_card(), 2).unwrap(),
        describe::<NetworkKernelError>,
    );
    let flare = CombustionKernel::new(
        &f.layout,
        f.card("flare"),
        f.combustion("flare", 98, 100),
        &f.weights,
        &f.caloric,
        CombustionOperation {
            temperature_k: 300.0,
            pressure_pa: PRESSURE_PA,
            heat_duty_j: [-100_000_000, 0],
        },
    );
    let flare = MapError::new(flare.unwrap(), describe::<UtilitiesKernelError>);
    let heater = FiredHeaterKernel::new(
        &f.layout,
        f.card("fired-heater"),
        f.combustion("fired-heater", 1, 1),
        &f.weights,
        &f.caloric,
        FiredHeaterOperation {
            combustion_temperature_k: 1200.0,
            flue_temperature_k: 300.0,
            pressure_pa: PRESSURE_PA,
            process_phase: CaloricPhase::Liquid,
            process_temperature_k: [300.0, 900.0],
            requested_heat_j: 200_000,
            maximum_absorbed_heat_j: 1_000_000,
            recovery: HeatRecoveryFraction {
                numerator: 3,
                denominator: 4,
            },
            maximum_rejected_heat_j: 100_000_000,
            temperature_iterations: 96,
        },
    );
    let heater = MapError::new(heater.unwrap(), describe::<FiredHeaterError>);
    let kernels: BTreeMap<UnitId, Kernel<'_>> = BTreeMap::from([
        (id("PURGE"), &purge as Kernel),
        (id("RELIEF"), &header as Kernel),
        (id("FLARE"), &flare as Kernel),
        (id("HEATER"), &heater as Kernel),
    ]);
    let link = |from, outlet, to| Link {
        outlet: port(from, outlet),
        inlet: port(to, 0),
        tear: false,
    };
    let graph = FlowsheetGraph::new(GraphSpec {
        site: id("SITE"),
        reference: f.reference,
        closure_card: f.card("closure").unit_card().clone(),
        units: kernels
            .iter()
            .map(|(unit, kernel)| UnitNode {
                id: unit.clone(),
                spec: kernel.spec().clone(),
                max_feed_mass_fg: None,
            })
            .collect(),
        links: vec![link("PURGE", 1, "RELIEF"), link("RELIEF", 0, "FLARE")],
        feeds: vec![
            port("PURGE", 0),
            port("RELIEF", 1),
            port("FLARE", 1),
            port("HEATER", 0),
            port("HEATER", 1),
            port("HEATER", 2),
        ],
        products: vec![
            port("PURGE", 0),
            port("FLARE", 0),
            port("HEATER", 0),
            port("HEATER", 1),
        ],
    })
    .unwrap();
    let stream = |rows: &[(ComponentIx, i64)], phase| {
        let rows: Vec<_> = rows.iter().map(|&(ix, umol)| (ix, umol, 0)).collect();
        f.stream(&rows, 300.0, PRESSURE_PA, phase)
    };
    let gas = |rows: &[(ComponentIx, i64)]| stream(rows, CaloricPhase::Vapor);
    let feeds = BTreeMap::from([
        (port("PURGE", 0), gas(&RECYCLE)),
        (port("RELIEF", 1), gas(&RELIEF)),
        (port("FLARE", 1), gas(&AIR)),
        (
            port("HEATER", 0),
            stream(&[(OIL, PROCESS_UMOL)], CaloricPhase::Liquid),
        ),
        (
            port("HEATER", 1),
            gas(&[(CH4, FUEL_METHANE), (H2S, fuel_acid)]),
        ),
        (port("HEATER", 2), gas(&AIR)),
    ]);
    let mut meter = Meter(100);
    let context = StepContext {
        step: SimTimeNs(0),
        layout: &f.layout,
        weights: &f.weights,
        feeds: &feeds,
        max_passes: 1,
        meter: &mut meter,
        energy_budget: PlantEnergyBudget {
            max_abs_residual_j: 0,
            max_cumulative_abs_residual_j: 0,
        },
    };
    graph
        .run(context, &FlowsheetState::default(), &kernels)
        .unwrap()
}

/// Whole µmol of one species.
fn umol(stream: &ProcessStream, component: ComponentIx) -> i64 {
    match stream.inventory.rows().get(&component) {
        None => 0,
        Some(MaterialAmount::Species {
            umol,
            carry_nmol: 0,
        }) => *umol,
        other => panic!("not whole micromoles: {other:?}"),
    }
}

/// Oxygen that these burned amounts take: 1/2, 2, 7/2 and 3/2 a molecule.
fn oxygen_for(hydrogen: i64, methane: i64, ethane: i64, acid: i64) -> i64 {
    hydrogen / 2 + 2 * methane + 7 * ethane / 2 + 3 * acid / 2
}

#[test]
fn a_purge_reaches_the_flare_with_the_composition_of_the_gas_it_is_taken_from() {
    let f = Fixture::new();
    for purged_tenths in [1, 2] {
        let result = run(&f, purged_tenths, 0);
        let share = i64::from(purged_tenths);
        let purge = &result.units[&id("PURGE")].outlets[1];
        let vent = &result.units[&id("RELIEF")].outlets[0];
        let plume = &result.products[&port("FLARE", 0)];
        assert_eq!(purge.inventory.rows().len(), RECYCLE.len());
        for (component, circulating) in RECYCLE {
            assert_eq!(umol(purge, component), circulating * share / 10);
        }

        // The flare's fuel is the purge and the relief gas, species by species.
        let relieved = BTreeMap::from(RELIEF);
        let fuels = [H2, CH4, C2H6, H2S];
        assert_eq!(vent.inventory.rows().len(), fuels.len());
        let burned = fuels.map(|component| {
            let arrives = umol(purge, component) + relieved[&component];
            assert_eq!(umol(vent, component), arrives);
            // 2 % of every fuel stays unburned.
            let left = arrives / 50;
            assert_eq!(umol(plume, component), left);
            arrives - left
        });
        let [hydrogen, methane, ethane, acid] = burned;
        for (component, expected) in [
            (CO2, methane + 2 * ethane),
            (WATER, hydrogen + 2 * methane + 3 * ethane + acid),
            (SO2, acid),
            (O2, AIR[0].1 - oxygen_for(hydrogen, methane, ethane, acid)),
            (N2, AIR[1].1),
            (CO, 0),
        ] {
            assert_eq!(umol(plume, component), expected, "{component:?}");
        }

        // No atom is lost on the way from the purge valve to the plume.
        let feeds = [&RECYCLE[..], &RELIEF[..], &AIR[..]].map(|rows| {
            let rows: Vec<_> = rows.iter().map(|&(ix, umol)| (ix, umol, 0)).collect();
            f.stream(&rows, 300.0, PRESSURE_PA, CaloricPhase::Vapor)
                .inventory
        });
        let kept = result.products[&port("PURGE", 0)].inventory.clone();
        let out = StreamInventory::mix(&f.layout, &[kept, plume.inventory.clone()]).unwrap();
        assert_eq!(
            StreamInventory::mix(&f.layout, &feeds)
                .unwrap()
                .elements(&f.layout)
                .unwrap(),
            out.elements(&f.layout).unwrap()
        );
    }
}

#[test]
fn sulfur_in_the_fuel_of_a_heater_is_sulfur_dioxide_at_the_stack_of_that_heater() {
    let f = Fixture::new();
    let outlet = |name, index| OutletId {
        unit: id(name),
        port: index,
    };
    let source = |name, class| SourceRef {
        unit: id(name),
        class,
        stack: None,
    };
    let stack = source("HEATER", SourceClass::StationaryCombustion);
    let flare = source("FLARE", SourceClass::Flare);
    for fuel_acid in [0, 4_000] {
        let result = run(&f, 1, fuel_acid);
        let route = |name, index, destination| OutletRoute {
            outlet: outlet(name, index),
            destination,
        };
        let plan = AttributionPlan::new(
            result.receipt.graph,
            [
                route("PURGE", 0, OutletDestination::NonAir),
                route("HEATER", 0, OutletDestination::NonAir),
                route("HEATER", 1, OutletDestination::Air(stack.clone())),
                route("FLARE", 0, OutletDestination::Air(flare.clone())),
            ],
        )
        .unwrap();
        let to_air = |name, index| {
            let leaving = &result.products[&port(name, usize::from(index))];
            (outlet(name, index), leaving.inventory.clone())
        };
        let report = PhysicalEmissions::evaluate(
            &plan,
            &f.layout,
            &f.weights,
            result.receipt.step,
            &BTreeMap::from([to_air("HEATER", 1), to_air("FLARE", 0)]),
        )
        .unwrap();
        let nmol = |from: &SourceRef, pollutant| {
            let record = report.sources()[from].pollutant(pollutant).unwrap();
            record.amount_nmol()
        };
        let sulfur = i128::from(fuel_acid) * 1_000;
        assert_eq!(nmol(&stack, Pollutant::So2), sulfur);
        assert_eq!(nmol(&stack, Pollutant::H2s), 0);
        assert_eq!(
            nmol(&stack, Pollutant::Co2),
            i128::from(FUEL_METHANE) * 1_000
        );
        // With these weights SO2 is 64 g/mol, and 1 nmol of it 64e6 fg.
        let mass = report.sources()[&stack].pollutant(Pollutant::So2).unwrap();
        assert_eq!(mass.mass_fg(), sulfur * 64_000_000);

        // The flare's sulfur does not depend on the heater's: 98 % of 10,000 from the purge and 1000 from the relief.
        assert_eq!(nmol(&flare, Pollutant::So2), 10_780_000);
        assert_eq!(nmol(&flare, Pollutant::H2s), 220_000);
        assert_eq!(
            report.total().elements().atoms_nmol[16],
            sulfur + 11_000_000
        );
    }
}
