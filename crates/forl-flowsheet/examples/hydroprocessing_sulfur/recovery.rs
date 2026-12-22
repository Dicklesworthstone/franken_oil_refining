//! Coupled furnace, Claus converter train, and final stack accounting.
use super::material::*;
use forl_emissions::{
    AttributionPlan, EmissionError, OutletDestination, OutletId, OutletRoute, PhysicalEmissions,
    SourceClass, SourceRef,
};
use forl_flowsheet::FlowsheetResult;
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::sulfur::{
    ClausKernel, ClausOperation, OxidationKernel, OxidationOperation,
};
use forl_flowsheet::network::*;
use forl_unitops::oxidation::{
    OxidationCard, OxidationDomain, OxidationFuel, OxidationSpecies, OxidationTarget,
};
use forl_unitops::sru::{ClausStageCard, ClausTrainCard, SruSpecies};
use std::collections::BTreeMap;

const DUTY_J: [i64; 2] = [-10_000_000, 10_000_000];

pub fn air(m: &Materials, oxygen_umol: i64) -> ProcessStream {
    let inventory = StreamInventory::new(
        &m.layout,
        [(O2, oxygen_umol), (N2, oxygen_umol * 79 / 21)].map(|(ix, umol)| {
            (
                ix,
                MaterialAmount::Species {
                    umol,
                    carry_nmol: 0,
                },
            )
        }),
        [],
    )
    .unwrap();
    let enthalpy = m
        .caloric
        .evaluate(
            &m.layout,
            &inventory,
            &m.weights,
            300.0,
            LOW_PA,
            CaloricPhase::Vapor,
        )
        .unwrap()
        .enthalpy;
    ProcessStream {
        inventory,
        enthalpy,
    }
}

pub fn oxidation<'a>(m: &'a Materials, name: &str) -> OxidationKernel<'a> {
    let source = m.card(name);
    // The air controller reserves the first oxygen packets for NH3.
    let targets = [
        OxidationFuel::Ammonia,
        OxidationFuel::HydrogenSulfide,
        OxidationFuel::Sulfur,
        OxidationFuel::Hydrogen,
        OxidationFuel::CarbonMonoxide,
        OxidationFuel::Methane,
    ]
    .map(|fuel| OxidationTarget {
        fuel,
        numerator: 1,
        denominator: 1,
    })
    .into();
    let material = OxidationCard::new(
        source.unit_card().clone(),
        &m.layout,
        OxidationSpecies {
            hydrogen_sulfide: H2S,
            sulfur_dioxide: SO2,
            sulfur: SULFUR,
            oxygen: O2,
            water: WATER,
            hydrogen: H2,
            carbon_monoxide: CO,
            carbon_dioxide: CO2,
            methane: CH4,
            nitrogen: N2,
            ammonia: Some(NH3),
        },
        [],
        targets,
        OxidationDomain {
            temperature_k: [1523.15, 1800.0],
            ammonia_destruction_temperature_k: 1523.15,
            maximum_feed_nmol: None,
        },
    )
    .unwrap();
    OxidationKernel::new(
        &m.layout,
        source,
        material,
        &m.weights,
        &m.caloric,
        OxidationOperation {
            temperature_k: 1600.0,
            pressure_pa: LOW_PA,
            heat_duty_j: DUTY_J,
        },
    )
    .unwrap()
}

pub fn converters(m: &Materials, capacity_nmol: i128) -> ClausKernel<'_> {
    let source = m.card("card:sru:l1:series-claus@0.1.0");
    let stages = [(1300.0, 0.65), (650.0, 0.70), (600.0, 0.70)]
        .map(|(temperature_k, maximum_conversion)| ClausStageCard {
            temperature_k,
            maximum_conversion,
            ratio_penalty: 0.08,
            sulfur_dew_point_k: 500.0,
            dew_margin_k: 20.0,
        })
        .into();
    let train = ClausTrainCard::new(
        source.unit_card().clone(),
        &m.layout,
        SruSpecies {
            hydrogen_sulfide: H2S,
            sulfur_dioxide: SO2,
            water: WATER,
            elemental_sulfur: SULFUR,
        },
        [NH3, O2, N2, CO2, H2, CO, CH4],
        stages,
        capacity_nmol,
    )
    .unwrap();
    ClausKernel::new(
        &m.layout,
        source,
        train,
        &m.weights,
        &m.caloric,
        ClausOperation {
            tail_gas_temperature_k: 600.0,
            sulfur_temperature_k: 450.0,
            pressure_pa: LOW_PA,
            heat_duty_j: DUTY_J,
        },
    )
    .unwrap()
}

/// The graph and the attribution plan must agree on the non-air exports.
pub fn non_air(polished: bool) -> Vec<(&'static str, u16)> {
    let mut products = vec![("SEP", 0)];
    if polished {
        products.extend([("AMINE", 0), ("AMINE", 1)]);
    } else {
        products.push(("WASH", 0));
    }
    products.extend([("FLASH", 1), ("SWS", 0), ("CLAUS", 1)]);
    products
}

/// The incinerator is the sole exhaust. The wash gas leaves directly or
/// feeds the polisher, whose treated gas and rich solvent are both exports.
pub fn emissions(
    m: &Materials,
    plant: &FlowsheetResult,
) -> Result<PhysicalEmissions, EmissionError> {
    let stack = OutletId {
        unit: super::id("INCINERATOR"),
        port: 0,
    };
    let products = non_air(plant.units.contains_key(&super::id("AMINE")));
    let routes = products.into_iter().map(|(name, port)| OutletRoute {
        outlet: OutletId {
            unit: super::id(name),
            port,
        },
        destination: OutletDestination::NonAir,
    });
    let plan = AttributionPlan::new(
        plant.receipt.graph,
        routes.chain([OutletRoute {
            outlet: stack.clone(),
            destination: OutletDestination::Air(SourceRef {
                unit: stack.unit.clone(),
                class: SourceClass::SruTailGas,
                stack: None,
            }),
        }]),
    )?;
    for port in plant.products.keys() {
        plan.source_for(&OutletId {
            unit: port.unit.clone(),
            port: u16::try_from(port.index).map_err(|_| EmissionError::ArithmeticOverflow)?,
        })?;
    }
    let exhaust = plant
        .products
        .get(&super::port("INCINERATOR", 0))
        .ok_or_else(|| EmissionError::MissingAirOutlet(stack.clone()))?;
    PhysicalEmissions::evaluate(
        &plan,
        &m.layout,
        &m.weights,
        plant.receipt.step,
        &BTreeMap::from([(stack, exhaust.inventory.clone())]),
    )
}
