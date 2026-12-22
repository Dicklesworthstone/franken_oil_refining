//! Synthetic two-bed hydroprocessing and sour-water treatment in one audited graph.
//!
//! HDS spends the available hydrogen first. HDN sees exactly its mixed outlet,
//! including hydrogen sulfide dilution. A prescribed oil/gas separation feeds
//! a two-stage Kremser water wash. Residue gas is exported. A second prescribed
//! split releases dissolved H2 before the rich wash water goes to steam stripping.
//! Both gas exports, oil, stripped water and wet acid gas remain visible.
//!
//! Synthetic coefficients and constant-flow wash are development assumptions.
//! This model omits electrolyte speciation, NH4HS deposition, pressure work,
//! rigorous phase equilibrium and downstream sulfur recovery.
//!
//! Arguments in order are H2 µmol, HDS temperature K, wash H2O µmol, steam µmol.
//! Compare `1600000 600` with `1600000 640` to move H2 between the two beds.
//! Compare `2500000 600 30000000 0` with the default to lose stripping steam.
//!
//! numbers: invented
#[path = "hydroprocessing/material.rs"]
mod material;
pub use material::{CHARGE_UMOL, H2, H2S, NH3, OIL, WATER};
use material::{HIGH_PA, LOW_PA, Materials};

use forl_balance::plant_energy::PlantEnergyBudget;
use forl_flowsheet::network::caloric::CaloricPhase::{Liquid, Vapor};
use forl_flowsheet::network::gas_plant::absorber::AbsorberKernelError;
use forl_flowsheet::network::hdn::HdnKernelError;
use forl_flowsheet::network::hydrotreater::{HydrotreaterKernel, HydrotreaterKernelError};
use forl_flowsheet::network::stripping::StrippingKernelError;
use forl_flowsheet::network::thermal::ThermalKernelError;
use forl_flowsheet::network::*;
use forl_flowsheet::{
    FlowsheetGraph, FlowsheetResult, FlowsheetState, GraphSpec, Link, Port, RunError, StepContext,
    UnitNode,
};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub hydrogen_umol: i64,
    pub hds_temperature_k: f64,
    pub wash_umol: i64,
    pub steam_umol: i64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            hydrogen_umol: 2_500_000,
            hds_temperature_k: 600.0,
            wash_umol: 30_000_000,
            steam_umol: 4_500_000,
        }
    }
}

#[derive(Debug)]
pub enum ExampleError {
    InvalidSettings,
    Hds(HydrotreaterKernelError),
    Hdn(HdnKernelError),
    Separation(ThermalKernelError),
    Wash(AbsorberKernelError),
    Stripping(StrippingKernelError),
}

impl ExampleError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidSettings => Some(110),
            Self::Hds(e) => e.refusal_code(),
            Self::Hdn(e) => e.refusal_code(),
            Self::Separation(e) => e.refusal_code(),
            Self::Wash(e) => e.refusal_code(),
            Self::Stripping(e) => e.refusal_code(),
        }
    }
}

pub fn id(name: &str) -> UnitId {
    UnitId::parse(&format!("hydroprocessing/{name}-1")).unwrap()
}

pub fn port(name: &str, index: usize) -> Port {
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

/// Use the same pinned graph and physical feeds for standalone and campaign runs.
pub fn with_prepared<R>(
    s: Settings,
    execute: impl FnOnce(
        FlowsheetGraph,
        &ComponentLayout,
        &AtomicWeights,
        &BTreeMap<Port, ProcessStream>,
        &BTreeMap<UnitId, &dyn UnitKernel<Error = ExampleError>>,
        &HydrotreaterKernel<'_>,
    ) -> R,
) -> Result<R, RunError<ExampleError>> {
    if !(0..=5_000_000).contains(&s.hydrogen_umol)
        || !(575.0..=650.0).contains(&s.hds_temperature_k)
        || !(15_000_000..=31_000_000).contains(&s.wash_umol)
        || !(0..=7_500_000).contains(&s.steam_umol)
    {
        return Err(RunError::Kernel {
            unit: id("SITE"),
            source: ExampleError::InvalidSettings,
        });
    }
    let m = Materials::new();
    let oil = m.feed(
        OIL,
        MaterialAmount::Attributed {
            bulk_umol: CHARGE_UMOL,
            ash_ug: 0,
        },
        300.0,
        HIGH_PA,
        Liquid,
    );
    let hds = MapError::new(
        m.hds(&oil.inventory, s.hds_temperature_k),
        ExampleError::Hds,
    );
    let hdn = MapError::new(m.hdn(), ExampleError::Hdn);
    let sep = MapError::new(
        m.separator(
            "card:gasplant:l1:series-oil@0.1.0",
            HIGH_PA,
            &[H2, H2S, NH3],
        ),
        ExampleError::Separation,
    );
    let wash = MapError::new(m.wash(), ExampleError::Wash);
    let flash = MapError::new(
        m.separator("card:gasplant:l1:series-letdown@0.1.0", LOW_PA, &[H2]),
        ExampleError::Separation,
    );
    let sws = MapError::new(m.stripper(), ExampleError::Stripping);
    let mut kernels: BTreeMap<UnitId, &dyn UnitKernel<Error = ExampleError>> = BTreeMap::new();
    kernels.insert(id("HDS"), &hds);
    kernels.insert(id("HDN"), &hdn);
    kernels.insert(id("SEP"), &sep);
    kernels.insert(id("WASH"), &wash);
    kernels.insert(id("FLASH"), &flash);
    kernels.insert(id("SWS"), &sws);

    let species = |umol| MaterialAmount::Species {
        umol,
        carry_nmol: 0,
    };
    let feeds = BTreeMap::from([
        (port("HDS", 0), oil),
        (
            port("HDS", 1),
            m.feed(H2, species(s.hydrogen_umol), 300.0, HIGH_PA, Vapor),
        ),
        (
            port("WASH", 1),
            m.feed(WATER, species(s.wash_umol), 300.0, HIGH_PA, Liquid),
        ),
        (
            port("SWS", 1),
            m.feed(WATER, species(s.steam_umol), 400.0, LOW_PA, Vapor),
        ),
    ]);
    let links = [
        ("HDS", 0, "HDN"),
        ("HDN", 0, "SEP"),
        ("SEP", 1, "WASH"),
        ("WASH", 1, "FLASH"),
        ("FLASH", 0, "SWS"),
    ]
    .into_iter()
    .map(|(upstream, index, downstream)| Link {
        outlet: port(upstream, index),
        inlet: port(downstream, 0),
        tear: false,
    })
    .collect();
    let graph = FlowsheetGraph::new(GraphSpec {
        site: id("SITE"),
        reference: m.reference,
        closure_card: m.card("card:ht:l0:series-site@0.1.0").unit_card().clone(),
        units: kernels
            .iter()
            .map(|(unit, kernel)| UnitNode {
                id: unit.clone(),
                spec: kernel.spec().clone(),
                max_feed_mass_fg: None,
            })
            .collect(),
        feeds: feeds.keys().cloned().collect(),
        links,
        products: vec![
            port("SEP", 0),
            port("WASH", 0),
            port("FLASH", 1),
            port("SWS", 0),
            port("SWS", 1),
        ],
    })
    .unwrap();
    Ok(execute(
        graph,
        &m.layout,
        &m.weights,
        &feeds,
        &kernels,
        hds.inner(),
    ))
}

pub fn run_case(s: Settings) -> Result<FlowsheetResult, RunError<ExampleError>> {
    with_prepared(s, |graph, layout, weights, feeds, kernels, _| {
        let mut meter = Meter(kernels.len() as u64);
        graph.run(
            StepContext {
                step: SimTimeNs(0),
                layout,
                weights,
                feeds,
                max_passes: 1,
                meter: &mut meter,
                energy_budget: PlantEnergyBudget {
                    max_abs_residual_j: 0,
                    max_cumulative_abs_residual_j: 0,
                },
            },
            &FlowsheetState::default(),
            kernels,
        )
    })?
}

pub fn species_nmol(stream: &ProcessStream, component: ComponentIx) -> i128 {
    match stream.inventory.rows().get(&component) {
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            1000 * i128::from(*umol) + i128::from(*carry_nmol)
        }
        None => 0,
        _ => panic!("defined species expected"),
    }
}

pub fn oil_atoms(result: &FlowsheetResult) -> [i64; 7] {
    let MaterialAmount::Attributed { bulk_umol, .. } =
        result.products[&port("SEP", 0)].inventory.rows()[&OIL]
    else {
        panic!("attributed oil expected")
    };
    bulk_umol
}

fn main() -> Result<(), String> {
    let mut s = Settings::default();
    let mut args = std::env::args().skip(1);
    if let Some(x) = args.next() {
        s.hydrogen_umol = x.parse::<i64>().map_err(|e| e.to_string())?;
    }
    if let Some(x) = args.next() {
        s.hds_temperature_k = x.parse::<f64>().map_err(|e| e.to_string())?;
    }
    if let Some(x) = args.next() {
        s.wash_umol = x.parse::<i64>().map_err(|e| e.to_string())?;
    }
    if let Some(x) = args.next() {
        s.steam_umol = x.parse::<i64>().map_err(|e| e.to_string())?;
    }
    if args.next().is_some() {
        return Err("expected H2_umol HDS_temperature_K wash_umol steam_umol".into());
    }
    let result = run_case(s).map_err(|e| {
        format!(
            "refusal {:?}: {e:?}",
            e.refusal_code_with(ExampleError::refusal_code),
        )
    })?;
    let oil = oil_atoms(&result);
    println!("lane=synthetic gate_eligible=false");
    println!("oil_sulfur_umol={} oil_nitrogen_umol={}", oil[2], oil[3]);
    println!("product,H2_nmol,H2S_nmol,NH3_nmol,H2O_nmol");
    for (label, outlet) in [
        ("residue-gas", port("WASH", 0)),
        ("flash-gas", port("FLASH", 1)),
        ("stripped-water", port("SWS", 0)),
        ("wet-acid-gas", port("SWS", 1)),
    ] {
        let nmol = |ix| species_nmol(&result.products[&outlet], ix);
        println!(
            "{label},{},{},{},{}",
            nmol(H2),
            nmol(H2S),
            nmol(NH3),
            nmol(WATER)
        );
    }
    eprintln!(
        "sws_heat_j={} plant_energy_residual_j={} receipt={:?}",
        result.units[&id("SWS")].heat_into_unit_j,
        result.receipt.energy.residual_j,
        result.receipt.digest()
    );
    Ok(())
}
