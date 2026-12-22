//! Run one audited oil-to-sulfur train with finite H2, stripping steam and air.
//!
//! The wet overhead is the sole acid-gas supply. Furnace oxygen follows the
//! actual NH3 and H2S loads, and only residual air reaches the incinerator.
//! Oil, residue gas, flash gas and stripped water are non-air exports. The
//! final stack alone enters the physical emissions ledger.
//! `run_parcel` charges the CHNS overhead of a real TBP cut. Its residue
//! belongs to a separate outlet and never enters this train.
//! `run_polished` adds a twelfth unit that treats the wash residue gas
//! with fresh aqueous MEA and exports all rich solvent separately.
//!
//! All coefficients are synthetic. This example prescribes temperatures and
//! phase routes and omits amine regeneration, TGTU recycle, NOx and permitting.
//! Arguments are H2 µmol, steam µmol, available O2 µmol, sulfur trim percent
//! and Claus sulfur capacity nmol. Try `2500000 4500000 0` for loss of air.
//!
//! numbers: invented
#[path = "hydroprocessing_sulfur/amine.rs"]
mod amine;
#[allow(dead_code)]
#[path = "hydroprocessing/material.rs"]
mod material;
#[path = "hydroprocessing_sulfur/recovery.rs"]
mod recovery;

use forl_balance::plant_energy::PlantEnergyBudget;
use forl_emissions::{EmissionError, PhysicalEmissions, Pollutant};
use forl_flowsheet::hydroprocessing::{OilQuality, ProductLimits, QualityError};
use forl_flowsheet::network::amine::AmineKernelError;
use forl_flowsheet::network::caloric::CaloricPhase::{Liquid, Vapor};
use forl_flowsheet::network::claus_air::{AirTrimError, AirTrimKernel, AirTrimSpecies};
use forl_flowsheet::network::gas_plant::absorber::AbsorberKernelError;
use forl_flowsheet::network::hdn::HdnKernelError;
use forl_flowsheet::network::hydrotreater::{HydrotreaterKernel, HydrotreaterKernelError};
use forl_flowsheet::network::stripping::StrippingKernelError;
use forl_flowsheet::network::sulfur::SulfurKernelError;
use forl_flowsheet::network::thermal::ThermalKernelError;
use forl_flowsheet::network::*;
use forl_flowsheet::{
    FlowsheetGraph, FlowsheetResult, FlowsheetState, GraphSpec, Link, Port, RunError, StepContext,
    UnitNode,
};
use forl_unitops::slate::CrudeParcel;
#[allow(
    unused_imports,
    reason = "files that include this one by path use the rest"
)]
pub use material::{
    CH4, CHARGE_UMOL, CO, CO2, H2, H2S, MEA, N2, NH3, O2, OIL, SO2, SULFUR, WATER, atomic_weights,
};
use material::{HIGH_PA, LOW_PA, Materials};
use std::collections::BTreeMap;

pub const WASH_UMOL: i64 = 30_000_000;

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub hydrogen_umol: i64,
    pub steam_umol: i64,
    pub oxygen_umol: i64,
    pub sulfur_trim_percent: u16,
    pub capacity_nmol: i128,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            hydrogen_umol: 2_500_000,
            steam_umol: 4_500_000,
            oxygen_umol: 1_500_000,
            sulfur_trim_percent: 100,
            capacity_nmol: 600_000_000,
        }
    }
}

#[derive(Debug)]
pub enum ExampleError {
    Hds(HydrotreaterKernelError),
    Hdn(HdnKernelError),
    Separation(ThermalKernelError),
    Wash(AbsorberKernelError),
    Amine(AmineKernelError),
    Stripping(StrippingKernelError),
    Air(AirTrimError),
    Network(NetworkKernelError),
    Sulfur(SulfurKernelError),
}

impl ExampleError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Hds(e) => e.refusal_code(),
            Self::Hdn(e) => e.refusal_code(),
            Self::Separation(e) => e.refusal_code(),
            Self::Wash(e) => e.refusal_code(),
            Self::Amine(e) => e.refusal_code(),
            Self::Stripping(e) => e.refusal_code(),
            Self::Air(e) => e.refusal_code(),
            Self::Network(e) => e.refusal_code(),
            Self::Sulfur(e) => e.refusal_code(),
        }
    }
}

#[derive(Debug)]
pub enum CaseError {
    InvalidSettings,
    UnsupportedOverhead,
    Charge(HydrotreaterKernelError),
    Plant(RunError<ExampleError>),
    Emissions(EmissionError),
}

#[derive(Debug)]
pub struct Case {
    pub plant: FlowsheetResult,
    pub emissions: PhysicalEmissions,
}

pub fn id(name: &str) -> UnitId {
    UnitId::parse(&format!("hydroprocessing-sulfur/{name}-1")).unwrap()
}

pub fn port(name: &str, index: usize) -> Port {
    Port::new(id(name), index)
}

pub struct Meter(pub u64);
impl WorkMeter for Meter {
    fn charge(&mut self, units: WorkUnits) -> Result<(), Stop> {
        self.0 = self.0.checked_sub(units.0).ok_or(Stop::Budget)?;
        Ok(())
    }

    fn remaining(&self) -> WorkUnits {
        WorkUnits(self.0)
    }
}

/// Borrow the entire physical train, including the original HDS template,
/// so the same cards can serve a single run or a time-dependent campaign.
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
) -> Result<R, CaseError> {
    with_charge(None, s, execute)
}

/// Set up the same eleven units and activity-capable HDS service for either
/// the reference charge or a particular assay. All parcel-specific inventory,
/// refractory sulfur, caloric and operation pins are rebuilt together.
pub fn with_charge<R>(
    parcel: Option<&CrudeParcel>,
    s: Settings,
    execute: impl FnOnce(
        FlowsheetGraph,
        &ComponentLayout,
        &AtomicWeights,
        &BTreeMap<Port, ProcessStream>,
        &BTreeMap<UnitId, &dyn UnitKernel<Error = ExampleError>>,
        &HydrotreaterKernel<'_>,
    ) -> R,
) -> Result<R, CaseError> {
    with_train(parcel, s, None, execute)
}

fn with_train<R>(
    parcel: Option<&CrudeParcel>,
    s: Settings,
    amine_umol: Option<i64>,
    execute: impl FnOnce(
        FlowsheetGraph,
        &ComponentLayout,
        &AtomicWeights,
        &BTreeMap<Port, ProcessStream>,
        &BTreeMap<UnitId, &dyn UnitKernel<Error = ExampleError>>,
        &HydrotreaterKernel<'_>,
    ) -> R,
) -> Result<R, CaseError> {
    if !(0..=5_000_000).contains(&s.hydrogen_umol)
        || !(0..=7_500_000).contains(&s.steam_umol)
        || !(0..=4_000_000).contains(&s.oxygen_umol)
        || s.sulfur_trim_percent > 300
        || s.capacity_nmol < 0
        || amine_umol.is_some_and(|n| parcel.is_none() || !(0..=1_000_000).contains(&n))
    {
        return Err(CaseError::InvalidSettings);
    }
    let (m, bulk_umol) = if let Some(parcel) = parcel {
        let charge = parcel.overhead();
        let [carbon, hydrogen, _, _, oxygen, nickel, vanadium] = charge.bulk_umol;
        // This synthetic card has no pathway for the other assay accounts.
        // Refuse unsupported material instead of discarding it from the feed.
        if carbon <= 0
            || hydrogen <= 0
            || oxygen != 0
            || nickel != 0
            || vanadium != 0
            || charge.ash_ug != 0
            || charge.organic_chlorine_nmol != 0
        {
            return Err(CaseError::UnsupportedOverhead);
        }
        (
            parcel_materials(parcel, amine_umol.is_some()),
            charge.bulk_umol,
        )
    } else {
        (Materials::with_sulfur(), CHARGE_UMOL)
    };
    let oil = m
        .try_feed(
            OIL,
            MaterialAmount::Attributed {
                bulk_umol,
                ash_ug: 0,
            },
            300.0,
            HIGH_PA,
            Liquid,
        )
        .map_err(|e| CaseError::Charge(HydrotreaterKernelError::Caloric(e)))?;
    let hds = MapError::new(
        m.try_hds(&oil.inventory, 600.0)
            .map_err(CaseError::Charge)?,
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
    let air = MapError::new(
        AirTrimKernel::new(
            &m.layout,
            m.card("card:header:l0:claus-air@0.1.0"),
            AirTrimSpecies {
                hydrogen_sulfide: H2S,
                ammonia: NH3,
                water: WATER,
                oxygen: O2,
                nitrogen: N2,
            },
            s.sulfur_trim_percent,
        )
        .unwrap(),
        ExampleError::Air,
    );
    let furnace = MapError::new(
        recovery::oxidation(&m, "card:sru:l1:series-furnace@0.1.0"),
        ExampleError::Sulfur,
    );
    let claus = MapError::new(
        recovery::converters(&m, s.capacity_nmol),
        ExampleError::Sulfur,
    );
    let stack_air = MapError::new(
        Mixer::new(m.card("card:header:l0:series-stack-air@0.1.0"), 2).unwrap(),
        ExampleError::Network,
    );
    let incinerator = MapError::new(
        recovery::oxidation(&m, "card:sru:l1:series-incinerator@0.1.0"),
        ExampleError::Sulfur,
    );
    let polisher;
    let mut kernels: BTreeMap<UnitId, &dyn UnitKernel<Error = ExampleError>> = BTreeMap::new();
    kernels.insert(id("HDS"), &hds);
    kernels.insert(id("HDN"), &hdn);
    kernels.insert(id("SEP"), &sep);
    kernels.insert(id("WASH"), &wash);
    kernels.insert(id("FLASH"), &flash);
    kernels.insert(id("SWS"), &sws);
    kernels.insert(id("AIR"), &air);
    kernels.insert(id("FURNACE"), &furnace);
    kernels.insert(id("CLAUS"), &claus);
    kernels.insert(id("STACKAIR"), &stack_air);
    kernels.insert(id("INCINERATOR"), &incinerator);

    let species = |umol| MaterialAmount::Species {
        umol,
        carry_nmol: 0,
    };
    let mut feeds = BTreeMap::from([
        (port("HDS", 0), oil),
        (
            port("HDS", 1),
            m.feed(H2, species(s.hydrogen_umol), 300.0, HIGH_PA, Vapor),
        ),
        (
            port("WASH", 1),
            m.feed(WATER, species(WASH_UMOL), 300.0, HIGH_PA, Liquid),
        ),
        (
            port("SWS", 1),
            m.feed(WATER, species(s.steam_umol), 400.0, LOW_PA, Vapor),
        ),
        (port("AIR", 1), recovery::air(&m, s.oxygen_umol)),
    ]);
    let mut links: Vec<_> = [
        ("HDS", 0, "HDN", 0),
        ("HDN", 0, "SEP", 0),
        ("SEP", 1, "WASH", 0),
        ("WASH", 1, "FLASH", 0),
        ("FLASH", 0, "SWS", 0),
        ("SWS", 1, "AIR", 0),
        ("AIR", 0, "FURNACE", 0),
        ("AIR", 1, "STACKAIR", 1),
        ("FURNACE", 0, "CLAUS", 0),
        ("CLAUS", 0, "STACKAIR", 0),
        ("STACKAIR", 0, "INCINERATOR", 0),
    ]
    .into_iter()
    .map(|(from, out, to, input)| Link {
        outlet: port(from, out),
        inlet: port(to, input),
        tear: false,
    })
    .collect();
    if let Some(umol) = amine_umol {
        polisher = MapError::new(amine::absorber(&m), ExampleError::Amine);
        kernels.insert(id("AMINE"), &polisher);
        feeds.insert(port("AMINE", 1), amine::lean(&m, umol));
        links.push(Link {
            outlet: port("WASH", 0),
            inlet: port("AMINE", 0),
            tear: false,
        });
    }
    let mut products: Vec<_> = recovery::non_air(amine_umol.is_some())
        .into_iter()
        .map(|(name, outlet)| port(name, usize::from(outlet)))
        .collect();
    products.push(port("INCINERATOR", 0));
    let graph = FlowsheetGraph::new(GraphSpec {
        site: id("SITE"),
        reference: m.reference,
        closure_card: m
            .card("card:header:l0:series-sulfur-site@0.1.0")
            .unit_card()
            .clone(),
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
        products,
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

fn parcel_materials(parcel: &CrudeParcel, polished: bool) -> Materials {
    if polished {
        Materials::for_polished_parcel(parcel.digest())
    } else {
        Materials::for_parcel(parcel.digest())
    }
}

/// Project the actual external stack of an already solved sulfur train.
pub fn emissions(plant: &FlowsheetResult) -> Result<PhysicalEmissions, EmissionError> {
    recovery::emissions(&Materials::with_sulfur(), plant)
}

/// A stale revision produces a different layout even if all amounts match.
/// The emissions owner checks the inventory against this exact layout.
pub fn parcel_emissions(
    parcel: &CrudeParcel,
    plant: &FlowsheetResult,
) -> Result<PhysicalEmissions, EmissionError> {
    let m = parcel_materials(parcel, plant.units.contains_key(&id("AMINE")));
    recovery::emissions(&m, plant)
}

pub fn run_case(s: Settings) -> Result<Case, CaseError> {
    run_charge(None, s, None)
}

pub fn run_parcel(parcel: &CrudeParcel, s: Settings) -> Result<Case, CaseError> {
    run_charge(Some(parcel), s, None)
}

/// Charge 0–1 mol active MEA plus ten mol water per mol MEA. A zero
/// charge preserves both AMINE outlets and passes the residue gas through.
pub fn run_polished(parcel: &CrudeParcel, s: Settings, amine_umol: i64) -> Result<Case, CaseError> {
    run_charge(Some(parcel), s, Some(amine_umol))
}

fn run_charge(
    parcel: Option<&CrudeParcel>,
    s: Settings,
    amine_umol: Option<i64>,
) -> Result<Case, CaseError> {
    let plant = with_train(
        parcel,
        s,
        amine_umol,
        |graph, layout, weights, feeds, kernels, _| {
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
        },
    )?
    .map_err(CaseError::Plant)?;
    let emissions = match parcel {
        Some(parcel) => parcel_emissions(parcel, &plant),
        None => emissions(&plant),
    }
    .map_err(CaseError::Emissions)?;
    Ok(Case { plant, emissions })
}

impl Case {
    /// Grade only the separated oil, using the same layout and mass basis
    /// as the charged parcel. A reissued assay cannot grade an older run.
    pub fn parcel_oil(
        &self,
        parcel: &CrudeParcel,
        limits: ProductLimits,
    ) -> Result<OilQuality, QualityError> {
        let m = parcel_materials(parcel, self.plant.units.contains_key(&id("AMINE")));
        let oil = self
            .plant
            .products
            .get(&port("SEP", 0))
            .ok_or(QualityError::EmptyOil)?;
        limits.measure(&m.layout, &m.weights, &oil.inventory)
    }

    pub fn nmol(&self, unit: &str, outlet: usize, component: ComponentIx) -> i128 {
        let stream = &self.plant.units[&id(unit)].outlets[outlet];
        species_nmol(stream, component)
    }

    pub fn oil_atoms(&self) -> [i64; 7] {
        let MaterialAmount::Attributed { bulk_umol, .. } =
            self.plant.products[&port("SEP", 0)].inventory.rows()[&OIL]
        else {
            panic!("attributed oil expected")
        };
        bulk_umol
    }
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

fn main() -> Result<(), String> {
    let mut s = Settings::default();
    let mut args = std::env::args().skip(1);
    if let Some(x) = args.next() {
        s.hydrogen_umol = x.parse::<i64>().map_err(|e| e.to_string())?;
    }
    if let Some(x) = args.next() {
        s.steam_umol = x.parse::<i64>().map_err(|e| e.to_string())?;
    }
    if let Some(x) = args.next() {
        s.oxygen_umol = x.parse::<i64>().map_err(|e| e.to_string())?;
    }
    if let Some(x) = args.next() {
        s.sulfur_trim_percent = x.parse::<u16>().map_err(|e| e.to_string())?;
    }
    if let Some(x) = args.next() {
        s.capacity_nmol = x.parse::<i128>().map_err(|e| e.to_string())?;
    }
    if args.next().is_some() {
        return Err("expected H2_umol steam_umol O2_umol trim_percent capacity_nmol".into());
    }
    let case = run_case(s).map_err(|e| match e {
        CaseError::Plant(error) => format!(
            "refusal {:?}: {error:?}",
            error.refusal_code_with(ExampleError::refusal_code),
        ),
        CaseError::Emissions(error) => format!("emissions: {error:?}"),
        CaseError::UnsupportedOverhead => "unsupported oil charge".to_string(),
        CaseError::Charge(error) => format!("oil charge: {error:?}"),
        CaseError::InvalidSettings => "invalid settings".to_string(),
    })?;
    let oil = case.oil_atoms();
    println!("lane=synthetic gate_eligible=false");
    println!("oil_sulfur_umol={} oil_nitrogen_umol={}", oil[2], oil[3]);
    println!("stream,H2S_nmol,NH3_nmol,O2_nmol,SO2_nmol,S_nmol");
    for (label, unit, outlet) in [
        ("residue-gas", "WASH", 0),
        ("flash-gas", "FLASH", 1),
        ("stripped-water", "SWS", 0),
        ("wet-acid-gas", "SWS", 1),
        ("furnace-feed", "AIR", 0),
        ("surplus-air", "AIR", 1),
        ("claus-feed", "FURNACE", 0),
        ("liquid-sulfur", "CLAUS", 1),
        ("tail-gas", "CLAUS", 0),
        ("stack", "INCINERATOR", 0),
    ] {
        let nmol = |ix| case.nmol(unit, outlet, ix);
        println!(
            "{label},{},{},{},{},{}",
            nmol(H2S),
            nmol(NH3),
            nmol(O2),
            nmol(SO2),
            nmol(SULFUR)
        );
    }
    for p in [Pollutant::So2, Pollutant::H2s] {
        let mass = case.emissions.total().pollutant(p).unwrap().mass_fg();
        println!("stack_{}_fg={mass}", p.as_str());
    }
    eprintln!(
        "plant_energy_residual_j={} receipt={:?} emissions={:?}",
        case.plant.receipt.energy.residual_j,
        case.plant.receipt.digest(),
        case.emissions.digest()
    );
    Ok(())
}
