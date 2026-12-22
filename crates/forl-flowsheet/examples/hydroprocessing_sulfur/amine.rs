//! Once-through contact of residue gas and fresh aqueous monoethanolamine.
//! No acid enters with this solvent. Rich solvent leaves the site intact.

use super::material::{H2, H2S, HIGH_PA, MEA, Materials, NH3, WATER};
use forl_flowsheet::network::amine::{AmineKernel, AmineOperation};
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::{MaterialAmount, ProcessStream, StreamInventory};
use forl_unitops::amine::{AmineCard, AmineSpecification, LoadingLimit};

const TEMPERATURE_K: f64 = 300.0;

pub fn absorber(m: &Materials) -> AmineKernel<'_> {
    let card = AmineCard::new(
        &m.layout,
        AmineSpecification {
            amine: MEA,
            temperature_k: TEMPERATURE_K,
            pressure_pa: HIGH_PA,
            acid_equilibria: [(H2S, 0.02)].into(),
            // NH3 that escaped the wash passes through this synthetic contact.
            // It can be the only non-acid carrier after H2 exhaustion in HDN.
            gas_carriers: [H2, NH3].into(),
            liquid_carriers: [WATER].into(),
            theoretical_stages: 3,
            maximum_loading: LoadingLimit {
                acid_parts: 45,
                amine_parts: 100,
            },
        },
    )
    .unwrap();
    AmineKernel::new(
        &m.layout,
        m.card("card:amine:l1:series-polisher@0.1.0"),
        card,
        &m.weights,
        &m.caloric,
        AmineOperation {
            temperature_k: TEMPERATURE_K,
            pressure_pa: HIGH_PA,
            heat_duty_j: [-10_000_000, 10_000_000],
        },
    )
    .unwrap()
}

/// The caller bounds MEA to one mole. Diluent water supplies no acid capacity.
pub fn lean(m: &Materials, amine_umol: i64) -> ProcessStream {
    let inventory = StreamInventory::new(
        &m.layout,
        [(MEA, amine_umol), (WATER, 10 * amine_umol)].map(|(ix, umol)| {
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
            TEMPERATURE_K,
            HIGH_PA,
            CaloricPhase::Liquid,
        )
        .unwrap()
        .enthalpy;
    ProcessStream {
        inventory,
        enthalpy,
    }
}
