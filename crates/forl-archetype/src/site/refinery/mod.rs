//! A refinery whose reactors and amine columns run on published models, each tested against a working plant.
//!
//! ```text
//!                                                 ┌─► fuel gas, LPG
//! naphtha ──► reformer ──► drums ──► liquid ─► stabilizer ─► splitter ─► light and heavy reformate
//!      ▲                       │
//!      └── recycle gas ◄───────┴─► net gas ─► pressure swing ─► header ─► export
//!                                                               ▲  │ make-up
//! gas, steam ─► steam reformer ─► shift ─► knockout ─► purifier ┘  │
//!                     ▲ heat                               │       │
//!      stack ◄───── furnace ◄── off-gas ───────────────────┘       │
//!                     ▲ ▲ purge, natural gas, air                  │
//!                     │ └───────────────────────────────────┐      │
//! diesel ────────────────────► hydrotreater ◄── recycle gas ◄──────┤
//!                                    │                      │      │
//!          clean diesel ◄── separator ──► amine absorber ──► purge ┘
//!                                          ▲          │ rich
//!                                          └─ lean ── regenerator ──► acid gas
//! ```
//!
//! Four plants lend their sizes and settings, and all but the last their feeds, read from
//! `tests/fixtures/plant/figures.tsv`:
//!
//! - the reformer is a unit with circulating catalyst in the Asia Pacific (Pashikanti 2011);
//! - the steam reformer is a tenth of the tubes of Petrokemija's furnace at Kutina (Zečević and Bolf 2020);
//! - the hydrotreater is Bandar Abbas's diesel unit (Daneshvar and Fatemi 2011), its oil's heat capacity from Watson and
//!   Nelson and its hydrogen from a No. 2 fuel oil of the same gravity (Rodgers, Creagh and Prausnitz 1986);
//! - the amine circuit is three of the Signalta gas plant's (MacKenzie et al. 1987). The hydrotreater's gas holds ten times
//!   the hydrogen sulfide of that plant's, so no plant has checked the circuit here.
//!
//! The steam reformer's gas goes on through the shift beds of a design study (NETL 2022). Its purifier recovers what IEAGHG
//! prints for such a plant, and its furnace burns the off-gas of that purifier, the purge gas of the hydrotreater's loop and
//! natural gas for the rest (`forl_flowsheet::hydrogen_plant`, RC-33.32). The furnace gives nothing back to the other units, so
//! it is solved after them.
//!
//! Behind the reformer stand its own drum and two recontacting steps (`forl_flowsheet::drum`, RC-33.46), and behind them its two columns
//! (`forl_flowsheet::light_column`, RC-33.47), all with the settings that the paper's author gave a simulator. The columns give nothing back either, so they
//! are solved after the loops too.
//!
//! These plants never stood on one site. What joins them is invented, and is listed in [`joints`]: separators that part
//! liquid from gas perfectly behind the hydrotreater and the steam reformer, the purge, the temperatures of coolers, and the pressure of the absorber's gas. Streams carry no
//! pressure, so no compressor is counted here. `gas_machines.rs` counts those of the refinery from crude. No heat is recovered between units. The furnaces of the other units are not here.
//!
//! `site` runs the same units on what a crude tower makes of a real crude ([`Site`]). Here each unit gets its own plant's feed, so that the tests can
//! hold it against that plant.
//!
//! numbers: published (tests/fixtures/plant/figures.tsv; those in `joints` are invented)

pub mod plant;

use forl_assay::crude::Crude;
use forl_balance::plant_energy::PlantEnergyBudget;
use forl_flowsheet::drum::Drum;
use forl_flowsheet::drum::kernel::DrumKernel;
use forl_flowsheet::heaters::{APPROACH_K, Exchanged, HeaterError, exchange};
use forl_flowsheet::hydrogen_plant::{
    FurnaceError, FurnaceKernel, FurnaceOperation, FurnaceReport, ShiftBeds,
};
use forl_flowsheet::light_column::kernel::{ColumnKernel, Cut, Duty, Feed};
use forl_flowsheet::light_column::{Efficiency, Trays};
use forl_flowsheet::network::caloric::{CaloricCard, CaloricPackage, CaloricPhase, CaloricRecords};
use forl_flowsheet::network::hydrogen::{HydrogenHeaderKernel, HydrogenHeaderKernelError};
use forl_flowsheet::network::psa::{PsaKernel, PsaKernelError, PsaOperation};
use forl_flowsheet::network::published::ModelError;
use forl_flowsheet::network::published::amine::{
    AbsorberKernel, AbsorberOperation, AmineSystem, RegeneratorKernel, RegeneratorOperation,
};
use forl_flowsheet::network::published::hydrotreater::{
    BedOperation, HydrotreaterBedKernel, NORMAL_M3_MOL,
};
use forl_flowsheet::network::published::reactors::{ReactorKernel, ReformerTrain, ReformingTubes};
use forl_flowsheet::network::thermal::{
    PtFlashSettings, ThermalFlashKernel, ThermalFlashModel, ThermalKernelError,
};
use forl_flowsheet::network::*;
use forl_flowsheet::oils::{Books, Oils, rests};
use forl_flowsheet::{
    FeedFloor, FlowsheetGraph, FlowsheetResult, FlowsheetState, GraphSpec, Link, Port, RunError,
    StepContext, UnitNode,
};
use forl_thermo_bridge::gas::GasData;
use forl_thermo_bridge::naphtha::{LUMPS, Lump, NaphthaGas, vapor};
use forl_thermo_bridge::records::{
    HeatRecord, bound_in_fuel, hydrogen_sulfide, liquid, liquid_water, sulfur_dioxide,
};
use forl_thermo_bridge::reforming::ReformingGas;
use forl_thermo_bridge::water::Saturation;
use forl_unitops::amine::contactor::{ContactStage, Contactor};
use forl_unitops::amine::equilibrium::{Amine, SOLUTION_KG_M3};
use forl_unitops::amine::stripper::Stripper;
use forl_unitops::cards::UnitCards;
use forl_unitops::hydrogen_header::{
    HydrogenConsumer, HydrogenHeaderCard, HydrogenHeaderSpecification, HydrogenPurity,
    HydrogenSource,
};
use forl_unitops::hydrotreater::{
    HdsCoefficients, HdsDomain, HdsKinetics, HdsStoichiometry, HydrotreaterCard,
    HydrotreaterComponent,
};
use forl_unitops::psa::{PsaCard, PsaConditions, PsaPurity, PsaRecoveryCurve};
use forl_unitops::reformer::train::{Bed, Flows, KraneFactors, RateLaw, index, molar_mass};
use forl_unitops::separation::{FlashBinding, FlashConditions, PhaseOutlet};
use forl_unitops::smr::limits::Rupture;
use forl_unitops::smr::pellet::Pellet;
use forl_unitops::smr::tube::{Packing, Tubes};
use plant::plant;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// What joins the four plants. Nobody can point to a source for these.
pub mod joints {
    /// The share of the steam reformer's tubes and feed that stands here.
    pub const TUBE_SHARE: f64 = 0.1;
    /// The separator behind the hydrotreater, the knockout, and what the pressure-swing units give. In the reformer's drums, the heat records
    /// hand over to the equation of state here.
    pub const COOLED_K: f64 = 311.0;
    /// The lean solvent enters a little warmer than the gas, so that no oil condenses in it.
    pub const LEAN_K: f64 = 316.0;
    /// Amine circuits side by side.
    pub const AMINE_TRAINS: f64 = 3.0;
    /// Millionths of the treated gas that leave the hydrotreater's loop.
    pub const PURGE: u64 = 100_000;
    /// Hydrogen in the gas to the hydrotreater. The plant's paper does not print it.
    pub const HYDROGEN_SHARE: [f64; 2] = [0.9, 1.0];
    /// Air and natural gas on their way into the furnace: a kelvin more than the coldest that the gas data know.
    pub const FIRED_K: f64 = 301.0;
    /// Of both pressure-swing units.
    pub const HYDROGEN_PURITY: [u64; 2] = [999, 1000];
}

pub const HOUR: SimDurationNs = SimDurationNs(3_600_000_000_000);

// The first 21 components are the reformer's lumps in their own order.
pub const H2: ComponentIx = ComponentIx(0);
pub const CH4: ComponentIx = ComponentIx(1);
pub const CO: ComponentIx = ComponentIx(21);
pub const CO2: ComponentIx = ComponentIx(22);
pub const WATER: ComponentIx = ComponentIx(23);
pub const N2: ComponentIx = ComponentIx(24);
pub const H2S: ComponentIx = ComponentIx(25);
pub const MDEA: ComponentIx = ComponentIx(26);
pub const O2: ComponentIx = ComponentIx(27);
pub const SO2: ComponentIx = ComponentIx(28);
/// The first of the oils. Another refinery has more of them behind it, and none of them is a molecule.
pub const DIESEL: ComponentIx = ComponentIx(29);
/// The steam reformer's gases, in the order of its model.
pub const REFORMING: [ComponentIx; 6] = [CH4, CO, CO2, H2, WATER, N2];

/// Atomic number and grams per mole, in the order of the oil's element accounts.
const GRAMS: [(u8, f64); 5] = [
    (6, 12.011),
    (1, 1.008),
    (16, 32.06),
    (7, 14.007),
    (8, 15.999),
];
/// Nickel and vanadium, grams per mole. No unit here lets them react, so they count as the metals themselves and bring no heat of formation.
const METALS: [(u8, f64); 2] = [(28, 58.693), (23, 50.942)];

/// Grams per mole of a molecule with these atoms.
pub fn grams(atoms: &[(u8, u16)]) -> f64 {
    let each = |&(z, n): &(u8, u16)| {
        let (_, one) = GRAMS.iter().find(|row| row.0 == z).unwrap();
        f64::from(n) * one
    };
    atoms.iter().map(each).sum()
}

#[derive(Debug)]
pub enum ExampleError {
    Network(NetworkKernelError),
    Thermal(ThermalKernelError),
    Psa(PsaKernelError),
    Header(HydrogenHeaderKernelError),
    /// One of the published models.
    Model(ModelError),
    Furnace(FurnaceError),
    Heater(HeaterError),
}

impl ExampleError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Network(error) => error.refusal_code(),
            Self::Thermal(error) => error.refusal_code(),
            Self::Psa(error) => error.refusal_code(),
            Self::Header(error) => error.refusal_code(),
            Self::Model(error) => error.refusal_code(),
            Self::Furnace(error) => error.refusal_code(),
            Self::Heater(error) => error.refusal_code(),
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Network(error) => error.subcase(),
            Self::Thermal(error) => error.subcase(),
            Self::Psa(error) => error.subcase(),
            Self::Header(error) => error.subcase(),
            Self::Model(error) => error.subcase(),
            Self::Furnace(_) | Self::Heater(_) => None,
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------------------
// What all units share
// ---------------------------------------------------------------------------------------------------------------------------

/// What the two product columns last ran on, and what came of it.
type LastColumns = (ProcessStream, [Duty; 2], Arc<FlowsheetResult>);

/// The zero of the network's heats, as `registries/unit_cards.toml` calls it.
const ZERO: &str = "elements-298k15";

/// The models of the units.
pub fn cards() -> &'static UnitCards {
    static CARDS: std::sync::OnceLock<UnitCards> = std::sync::OnceLock::new();
    CARDS.get_or_init(|| {
        let table = include_bytes!("../../../../../registries/unit_cards.toml");
        UnitCards::load(table).unwrap_or_else(|error| panic!("{error}"))
    })
}

/// The components, their weights and their heat.
pub struct Basis {
    pub layout: ComponentLayout,
    pub weights: AtomicWeights,
    pub caloric: CaloricPackage,
    /// From [`DIESEL`] on.
    pub oils: Vec<ComponentIx>,
    /// What a site distils whose oils are the cuts of a crude.
    pub crude: Option<Arc<Crude>>,
    /// The site's, for the cards of its units.
    name: &'static str,
    /// The columns take most of a run's time, and the same liquid comes to them in every hour of a day and in every week of a catalyst's
    /// life.
    last_columns: Mutex<Option<LastColumns>>,
}

/// Name, atoms and heat of a vapor.
pub type Gas = (String, Vec<(u8, u16)>, HeatRecord);

/// Components that a site has beside the molecules and the oils of its loops. No unit of the loops meets them.
#[derive(Default)]
pub struct More {
    /// Like the oils: only their elements and their heat are known, per 8.314 kg.
    pub oils: Vec<(String, HeatRecord)>,
    pub gases: Vec<Gas>,
    /// The same with the heat of a liquid.
    pub liquids: Vec<Gas>,
}

/// The diesel's liquid, per 8.314 kg, so that the record's terms are J/(kg K).
fn diesel() -> HeatRecord {
    let oil = |quantity: &str| plant("oil/watson-nelson", quantity);
    let gravity = bandar("density");
    // The platform's own cube root differs in its last digit between Linux and macOS.
    let boils_r = (bandar("boiling_point_50_percent") + 273.15) * 1.8;
    let factor = det::exp(det::ln(boils_r) / 3.0) / gravity;
    let scale = 4186.8 * (oil("k_constant") + oil("k_slope") * factor);
    // Per degree Fahrenheit, and at 0 °F.
    let slope = scale * (oil("slope") - oil("slope_gravity") * gravity) / 1e3;
    let level = scale * (oil("constant") - oil("gravity") * gravity);
    HeatRecord::line(level - 459.67 * slope, 1.8 * slope, [300.0, 700.0]).unwrap()
}

impl Basis {
    #[allow(
        clippy::new_without_default,
        reason = "which molecules a refinery is made of is a choice, not a default"
    )]
    pub fn new() -> Self {
        let oils = vec![("diesel".into(), diesel())];
        Self::with_oils("published-refinery", b"components-v2", oils)
    }

    /// The molecules, and oils of which only the elements and the heat are known.
    pub fn with_oils(name: &'static str, revision: &[u8], oils: Vec<(String, HeatRecord)>) -> Self {
        Self::with_more(name, revision, oils, More::default())
    }

    /// The same with `more` components behind the oils, first its oils and then its gases.
    pub fn with_more(
        name: &'static str,
        revision: &[u8],
        oils: Vec<(String, HeatRecord)>,
        more: More,
    ) -> Self {
        let of_the_loops = oils.len();
        let revision = DependencyRef {
            kind: ReferenceKind::parse("fixture").unwrap(),
            digest: Digest32::of("forl.published-refinery", revision),
        };
        let reference = EnthalpyReferenceId(Digest32::of(
            "forl.published-refinery",
            b"elements at 298.15 K",
        ));
        let gas = GasData::gri30().unwrap();
        type Species = (
            String,
            Vec<(u8, u16)>,
            Option<HeatRecord>,
            Option<HeatRecord>,
        );
        let mut species: Vec<Species> = LUMPS
            .into_iter()
            .map(|lump| {
                let heat = [liquid(lump), Some(vapor(&gas, lump).unwrap())];
                match lump.atoms().map(|n| n as u16) {
                    [0, h] => ("H2".into(), vec![(1, h)], heat[0], heat[1]),
                    [1, h] => (format!("CH{h}"), vec![(1, h), (6, 1)], heat[0], heat[1]),
                    [c, h] => (format!("C{c}H{h}"), vec![(1, h), (6, c)], heat[0], heat[1]),
                }
            })
            .collect();
        let record = |name| Some(gas.record(name).unwrap());
        species.extend([
            ("CO".into(), vec![(6, 1), (8, 1)], None, record("CO")),
            ("CO2".into(), vec![(6, 1), (8, 2)], None, record("CO2")),
            (
                "H2O".into(),
                vec![(1, 2), (8, 1)],
                Some(liquid_water()),
                record("H2O"),
            ),
            ("N2".into(), vec![(7, 2)], None, record("N2")),
            (
                "H2S".into(),
                vec![(1, 2), (16, 1)],
                None,
                Some(hydrogen_sulfide()),
            ),
            // The amine's own units price it. It never leaves them.
            (
                "C5H13NO2".into(),
                vec![(1, 13), (6, 5), (7, 1), (8, 2)],
                None,
                None,
            ),
            ("O2".into(), vec![(8, 2)], None, record("O2")),
            (
                "SO2".into(),
                vec![(8, 2), (16, 1)],
                None,
                Some(sulfur_dioxide()),
            ),
        ]);
        let mut cards = BTreeMap::new();
        let mut card = |ix, kg_per_mol, liquid, vapor| {
            let records = CaloricRecords {
                kg_per_mol,
                liquid,
                vapor,
            };
            let card = CaloricCard::from_records(reference, records, [1e4, 1e7]).unwrap();
            cards.insert(ix, card);
        };
        let mut slots = Vec::new();
        let behind = DIESEL.0 as usize + of_the_loops + more.oils.len();
        let gases = more.gases.into_iter();
        let gases = gases.map(|(name, atoms, vapor)| (name, atoms, None, Some(vapor)));
        let liquids = more.liquids.into_iter();
        let gases =
            gases.chain(liquids.map(|(name, atoms, liquid)| (name, atoms, Some(liquid), None)));
        let species = species.into_iter().enumerate();
        for (i, (name, atoms, liquid, vapor)) in species.chain((behind..).zip(gases)) {
            let ix = ComponentIx(i as u32);
            if liquid.is_some() || vapor.is_some() {
                card(ix, grams(&atoms) / 1e3, liquid, vapor);
            }
            let kind = ComponentKind::DefinedSpecies {
                species: SpeciesToken::parse(&name).unwrap(),
                atoms: atoms.into(),
                standard_state: ReferenceKind::parse("ideal-gas").unwrap(),
            };
            slots.push((ix, kind));
        }
        let mut heavy = Vec::new();
        let oils = oils.into_iter().chain(more.oils);
        for (ix, (oil, record)) in (DIESEL.0..).map(ComponentIx).zip(oils) {
            card(ix, 8.314_462_618, Some(record), None);
            let cut = ComponentKind::Pseudocomponent {
                cut: ReferenceKind::parse(&oil).unwrap(),
                characterization: revision.clone(),
            };
            slots.push((ix, cut));
            heavy.push(ix);
        }

        slots.sort_by_key(|slot| slot.0);
        let layout = ComponentLayout::new(revision.clone(), slots).unwrap();
        let grams = GRAMS.into_iter().chain(METALS);
        let rows: Vec<_> = grams.map(|(z, g)| (z, (g * 1e6).round() as i64)).collect();
        let mut caloric = CaloricPackage::new(&layout, reference, cards, BTreeMap::new()).unwrap();
        let mut bound = bound_in_fuel(GRAMS.map(|(_, g)| g / 1e3)).to_vec();
        bound.extend(METALS.map(|(z, _)| (z, 0.0)));
        for ix in &heavy {
            caloric = caloric.with_bound_elements(&layout, *ix, &bound).unwrap();
        }
        heavy.truncate(of_the_loops);
        Self {
            weights: AtomicWeights::new(revision.digest, &rows).unwrap(),
            layout,
            caloric,
            oils: heavy,
            crude: None,
            name,
            last_columns: Mutex::new(None),
        }
    }

    /// The weights of these books and of elements that they lack, grams per mole.
    pub fn weights_with(&self, others: &[(u8, f64)]) -> AtomicWeights {
        let all = GRAMS.into_iter().chain(METALS);
        let all = all.chain(others.iter().copied());
        let rows: Vec<_> = all.map(|(z, g)| (z, (g * 1e6).round() as i64)).collect();
        AtomicWeights::new(self.weights.revision(), &rows).expect("other elements")
    }

    /// Kilomoles of molecules, to the micromole.
    pub fn molecules(
        &self,
        kilomoles: impl IntoIterator<Item = (ComponentIx, f64)>,
    ) -> StreamInventory {
        let rows = kilomoles.into_iter().map(|(ix, kmol)| {
            let umol = (kmol * 1e9).round() as i64;
            (
                ix,
                MaterialAmount::Species {
                    umol,
                    carry_nmol: 0,
                },
            )
        });
        StreamInventory::new(&self.layout, rows, []).unwrap()
    }

    pub fn stream(
        &self,
        inventory: StreamInventory,
        kelvin: f64,
        pascal: f64,
        phase: CaloricPhase,
    ) -> ProcessStream {
        let found = self
            .caloric
            .evaluate(
                &self.layout,
                &inventory,
                &self.weights,
                kelvin,
                pascal,
                phase,
            )
            .unwrap();
        ProcessStream {
            enthalpy: found.enthalpy,
            inventory,
        }
    }

    /// The card of a unit whose model stands in `registries/unit_cards.toml`.
    pub fn unit(&self, id: &str) -> EnergyCard {
        let card = cards().get(id);
        let card = card.and_then(|card| card.energy(ZERO, self.caloric.reference()));
        card.unwrap_or_else(|error| panic!("{error}"))
    }

    /// The card of what is none of the plan's units, such as a mixer.
    pub fn card(&self, name: &str) -> EnergyCard {
        EnergyCard::new(
            UnitCardRef {
                id: UnitCardId::parse(&format!("card:{name}:{}@0.1.0", self.name)).unwrap(),
                digest: Digest32::of("forl.published-refinery.card", name.as_bytes()),
            },
            self.caloric.reference(),
            0,
        )
        .unwrap()
    }
}

pub fn kmol(stream: &ProcessStream, ix: ComponentIx) -> f64 {
    match stream.inventory.rows().get(&ix) {
        Some(&MaterialAmount::Species { umol, carry_nmol }) => {
            umol as f64 / 1e9 + f64::from(carry_nmol) / 1e12
        }
        _ => 0.0,
    }
}

/// Of all molecules, without the oils.
pub fn gas_kmol(stream: &ProcessStream) -> f64 {
    (0..DIESEL.0).map(|i| kmol(stream, ComponentIx(i))).sum()
}

// ---------------------------------------------------------------------------------------------------------------------------
// The four plants
// ---------------------------------------------------------------------------------------------------------------------------

fn pashikanti(quantity: &str) -> f64 {
    plant("reformer/pashikanti", quantity)
}

/// Kilomoles an hour. Its table is in percent by weight.
pub fn naphtha() -> Flows {
    let kilograms = pashikanti("feed_rate") * 1e3;
    let mut flows = [0.0; LUMPS.len()];
    let mut add = |lump: Lump, percent: f64| {
        flows[index(lump)] += kilograms * percent / 100.0 / molar_mass(lump);
    };
    for n in 5..=10 {
        add(Lump::Paraffin(n), pashikanti(&format!("feed_p{n}")));
    }
    // Cyclopentane has no lump of its own.
    add(Lump::Paraffin(5), pashikanti("feed_n5"));
    for n in 6..=10 {
        add(Lump::Naphthene(n), pashikanti(&format!("feed_n{n}")));
    }
    for n in [6, 7, 9] {
        add(Lump::Aromatic(n), pashikanti(&format!("feed_a{n}")));
    }
    for i in 1..=4 {
        add(Lump::Aromatic(8), pashikanti(&format!("feed_a8_{i}")));
    }
    flows
}

/// The plant's own recycle gas, at its ratio of hydrogen to this much oil.
pub fn recycle_gas(naphtha: &Flows) -> Flows {
    let of = |parts: &[&str]| -> f64 {
        let printed = parts.iter().map(|q| pashikanti(&format!("recycle_{q}")));
        printed.sum()
    };
    let shares = [
        of(&["h2"]),
        of(&["c1"]),
        of(&["c2"]),
        of(&["c3", "propylene"]),
        of(&["ic4", "nc4"]),
        of(&["ic5", "nc5"]),
    ];
    let hydrogen = pashikanti("hydrogen_to_oil") * naphtha.iter().sum::<f64>();
    let mut flows = [0.0; LUMPS.len()];
    for (flow, share) in flows.iter_mut().zip(shares) {
        *flow = hydrogen * share / shares[0];
    }
    flows
}

/// Krane's network with three factors set on this same unit (`tests/plant_reformer.rs`).
pub fn reformer_train() -> ReformerTrain {
    ReformerTrain {
        gas: NaphthaGas::new(&GasData::gri30().unwrap()).unwrap(),
        law: RateLaw::Krane(KraneFactors {
            dehydrogenation: 3.10,
            cyclization: 1.11,
            cracking: 1.47,
        }),
        beds: (1..=4)
            .map(|i| Bed {
                catalyst_kg: pashikanti(&format!("catalyst_{i}")),
                inlet_k: pashikanti(&format!("inlet_{i}")) + 273.15,
                pressure_kpa: pashikanti(&format!("pressure_{i}")),
            })
            .collect(),
    }
}

/// Millionths of the drum's gas that go back to the reformer, so that it runs at the plant's ratio of hydrogen to oil.
fn reformer_recycle(
    basis: &Basis,
    train: &ReformerTrain,
    drum: &DrumKernel<'_>,
    fresh: &Flows,
) -> Result<u64, ModelError> {
    let recycle = recycle_gas(fresh);
    let feed = std::array::from_fn(|i| fresh[i] + recycle[i]);
    let outlets = train.beds(&feed)?;
    let last = outlets[outlets.len() - 1].flows;
    let arrives = basis.molecules((0..).map(ComponentIx).zip(last));
    let arrives = basis.stream(arrives, joints::COOLED_K, 1e6, CaloricPhase::Vapor);
    let parted = drum.evaluate(&basis.layout, &[arrives], &[]).unwrap();
    Ok((1e6 * recycle[0] / kmol(&parted.outlets[1], H2)).round() as u64)
}

/// The drum behind the reformer, the step that parts the rest of its gas at a higher pressure, and the one in which that gas meets the
/// drum's liquid. The paper's author entered these states in a simulator.
pub fn reformer_drums() -> [Drum; 3] {
    ["separator", "first_recontactor", "second_recontactor"].map(|step| Drum {
        kelvin: pashikanti(&format!("{step}_temperature")) + 273.15,
        pascal: pashikanti(&format!("{step}_pressure")) * 1e3,
    })
}

/// The two columns behind the drums. The first takes gas, LPG and pentanes off, and its bottoms keep as much pentane as the plant's reformate. The second
/// sends as much overhead as the plant did in six months. Stages, pressures and reflux are what the paper's author entered in a simulator.
pub fn reformer_columns() -> [Duty; 2] {
    let duty = |case: &str, feed, cut, vapor| {
        let read = |quantity: &str| plant(case, quantity);
        let (stages, from_above) = (read("stages") as usize, read("feed_stage") as usize);
        let condenser_pa = 1e3 * read("condenser_pressure");
        Duty {
            trays: Trays {
                count: stages,
                feed: stages - from_above + 1,
                top_pa: condenser_pa + 1e3 * read("condenser_pressure_loss"),
                bottom_pa: 1e3 * read("reboiler_pressure"),
                condenser_pa: Some(condenser_pa),
            },
            // The paper counts stages in equilibrium.
            efficiency: Efficiency::Given(1.0),
            feed,
            cut,
            reflux: read("reflux_ratio"),
            vapor,
        }
    };
    let lump = |lump| ComponentIx(index(lump) as u32);
    // No liquid at the feed's pressure holds all of them.
    let gases = [Lump::Hydrogen, Lump::Paraffin(1), Lump::Paraffin(2)].map(lump);
    let pentane = pashikanti("reformate_paraffin_row_printed_C6") / 100.0;
    let [gas, liquid] = ["vapor_rate", "lpg_rate"].map(pashikanti);
    let month = |m| {
        plant(
            &format!("reformer/pashikanti-month-{m}"),
            "splitter_overhead",
        )
    };
    [
        duty(
            "reformer/pashikanti-da301",
            Feed::Boiling(gases.into()),
            Cut::Leaves(vec![lump(Lump::Paraffin(5))], pentane),
            gas / (gas + liquid),
        ),
        duty(
            "reformer/pashikanti-da302",
            Feed::AsItComes,
            Cut::Overhead((1..=6).map(month).sum::<f64>() / 600.0),
            0.0,
        ),
    ]
}

/// How many of the molecules with four and with five carbon atoms are branched in the plant's four products together
/// (`tests/published_units.rs` adds them up).
pub const BRANCHED: [f64; 2] = [0.5457, 0.6730];

/// The substances that stand for a lump in the equation of state, with their shares.
pub fn substances(lump: Lump) -> Vec<(&'static str, f64)> {
    let two = |straight, branched, share: f64| vec![(straight, 1.0 - share), (branched, share)];
    let one = |name| vec![(name, 1.0)];
    match lump {
        Lump::Hydrogen => one("hydrogen"),
        Lump::Paraffin(1) => one("methane"),
        Lump::Paraffin(2) => one("ethane"),
        Lump::Paraffin(3) => one("propane"),
        Lump::Paraffin(4) => two("n-butane", "isobutane", BRANCHED[0]),
        Lump::Paraffin(5) => two("n-pentane", "isopentane", BRANCHED[1]),
        // The plant prints no isomers from here on.
        Lump::Paraffin(6) => two("n-hexane", "2-methylpentane", 0.5),
        Lump::Paraffin(7) => two("n-heptane", "2-methylhexane", 0.5),
        Lump::Paraffin(8) => two("n-octane", "2-methylheptane", 0.5),
        Lump::Paraffin(9) => one("n-nonane"),
        Lump::Paraffin(_) => one("n-decane"),
        Lump::Naphthene(6) => one("methylcyclopentane"),
        Lump::Naphthene(7) => one("methylcyclohexane"),
        Lump::Naphthene(8) => one("ethylcyclohexane"),
        Lump::Naphthene(9) => one("n-propylcyclohexane"),
        Lump::Naphthene(_) => one("n-butylcyclohexane"),
        Lump::Aromatic(6) => one("benzene"),
        Lump::Aromatic(7) => one("toluene"),
        Lump::Aromatic(8) => {
            let four = ["ethylbenzene", "p-xylene", "m-xylene", "o-xylene"];
            let shares = (1..).map(|i: usize| pashikanti(&format!("reformate_a8_{i}")));
            four.into_iter().zip(shares).collect()
        }
        Lump::Aromatic(9) => one("1,2,4-trimethylbenzene"),
        Lump::Aromatic(_) => one("1,2,4,5-tetramethylbenzene"),
    }
}

fn petrokemija(quantity: &str) -> f64 {
    plant("smr/petrokemija", quantity)
}

/// Kilomoles an hour, in the order of [`REFORMING`]. Methane is what the other printed gases leave.
pub fn steam_reformer_feed() -> [f64; 6] {
    let total = petrokemija("feed_flow") * joints::TUBE_SHARE;
    let share = |quantity: &str| petrokemija(quantity) / 100.0 * total;
    let (h2, co2) = (share("feed_hydrogen"), share("feed_carbon_dioxide"));
    let n2 = share("feed_nitrogen") + share("feed_argon_helium");
    let ch4 = total - h2 - co2 - n2;
    [ch4, 0.0, co2, h2, ch4 * petrokemija("steam_to_carbon"), n2]
}

/// Nothing in it is fitted (`tests/plant_furnace.rs`, which also says how the paper's catalyst is read).
pub fn reforming_tubes() -> ReformingTubes {
    let porosity = petrokemija("catalyst_porosity");
    ReformingTubes {
        gas: ReformingGas::new(&GasData::gri30().unwrap()).unwrap(),
        tubes: Tubes {
            count: petrokemija("tubes") * joints::TUBE_SHARE,
            length_m: petrokemija("tube_heated_length"),
            inner_m: petrokemija("tube_inside_diameter"),
            outer_m: petrokemija("tube_outside_diameter"),
            metal: plant("furnace/aguirre", "tube_metal_conductivity"),
        },
        packing: Packing {
            pellet: Pellet {
                depth_m: petrokemija("catalyst_characteristic_length"),
                density_kg_m3: petrokemija("catalyst_bulk_density") / (1.0 - porosity),
                porosity,
                tortuosity: petrokemija("catalyst_tortuosity"),
                pore_radius_m: petrokemija("catalyst_pore_radius") * 1e-10,
                activity: 1.0,
            },
            outer_m: petrokemija("ring_outside_diameter") * 1e-3,
            void: porosity,
        },
        inlet_k: petrokemija("inlet_temperature"),
        inlet_pa: petrokemija("inlet_pressure") * 1e5,
        // The design figure, with which the test finds the tubes a seventh too eager.
        wall_k: petrokemija("skin_temperature") + 273.15,
        // Of plain HP40, whose chrome and nickel the plant's Manaurite XM has. That steel holds niobium and titanium on top and lasts longer.
        steel: Rupture {
            after_100_000_h: [800, 900].map(|celsius| {
                let stress = plant("steel/hp40", &format!("rupture_stress_{celsius}_degc"));
                [f64::from(celsius) + 273.15, stress * 1e6]
            }),
        },
        steps: 100,
    }
}

fn netl(quantity: &str) -> f64 {
    plant("hydrogen-plant/netl", quantity)
}

/// NETL cools the gas before each of its three beds. It prints the temperature before the first, which stands here for all.
pub fn shift_beds() -> ShiftBeds {
    ShiftBeds {
        gas: GasData::gri30().unwrap(),
        inlets_k: vec![netl("shift_inlet_temperature") + 273.15; 3],
        pascal: netl("shift_inlet_pressure") * 1e6,
    }
}

/// How the furnace gives the tubes this heat.
pub fn furnace_operation(tubes_j: u64) -> FurnaceOperation {
    let water = netl("air_water");
    FurnaceOperation {
        tubes_j,
        // Set on the meters of Petrokemija's furnace (`tests/plant_hydrogen_stack.rs` of forl-unitops).
        tubes_share: 0.4767,
        // Ten tests of a hydrogen plant in Detroit found 3.57% on average.
        oxygen: 0.035,
        damp: water / (1.0 - water),
        stack_k: netl("stack_temperature") + 273.15,
    }
}

pub fn furnace(basis: &Basis, o: FurnaceOperation) -> Result<FurnaceKernel<'_>, FurnaceError> {
    let (layout, weights, caloric) = (&basis.layout, &basis.weights, &basis.caloric);
    FurnaceKernel::new(layout, basis.card("furnace:l1"), 2, weights, caloric, o)
}

/// Petrokemija's fuel. Methane is what the other printed gases leave.
pub fn furnace_gas(basis: &Basis) -> StreamInventory {
    let share = |quantity: &str| petrokemija(&format!("fuel_{quantity}")) / 100.0;
    let mut parts = vec![
        (H2, share("hydrogen")),
        (
            ComponentIx(index(Lump::Paraffin(2)) as u32),
            share("ethane"),
        ),
        (CO2, share("carbon_dioxide")),
        (N2, share("nitrogen") + share("argon_helium")),
    ];
    parts.push((CH4, 1.0 - parts.iter().map(|part| part.1).sum::<f64>()));
    basis.molecules(parts)
}

fn bandar(quantity: &str) -> f64 {
    plant("hydrotreater/bandar-abbas", quantity)
}

/// Sulfur in Bandar Abbas's oil, ppm by weight: 1.34%, times the lowest and the highest start of its drawings over the usual one.
pub const SULFUR_PPMW: [f64; 2] = [12_600.0, 14_400.0];

/// Volumes of oil an hour over one of catalyst in Bandar Abbas's own runs.
pub const OIL_OVER_CATALYST: [f64; 2] = [2.1, 2.34];

/// The order and the activation energy of a pilot plant's law, used where Bandar Abbas's own runs lie. At less crude than usual it is used down to the
/// pilot's lowest load, because how the sulfur goes with the load was measured there.
pub fn hds_kinetics(lhsv_per_hour: [f64; 2], inlet_sulfur_ppmw: [f64; 2]) -> HdsKinetics {
    let coefficients = HdsCoefficients {
        order: plant("hydrotreater/shokri", "order"),
        ..HdsKinetics::pilot_gas_oil().coefficients()
    };
    let domain = HdsDomain {
        // From the coldest inlet of its runs, 334 °C, to the pilot's hottest.
        temperature_k: [607.0, 640.2],
        // From the pilot's 50 bar to the highest of the refinery's runs.
        hydrogen_partial_pressure_pa: [5e6, 6.1e6],
        lhsv_per_hour,
        inlet_sulfur_ppmw,
    };
    HdsKinetics::new(coefficients, domain).unwrap()
}

pub fn bed_operation() -> BedOperation {
    BedOperation {
        inlet_k: bandar("inlet_temperature") + 273.15,
        pressure_pa: bandar("pressure") * 1e6,
        bed_m3: bandar("catalyst") / bandar("catalyst_bulk_density"),
        oil_kg_m3: bandar("density") * 1e3,
        // The refinery's catalyst over the pilot's, set on this run (`tests/plant_hydrotreater.rs`).
        activity: 0.170,
        // Its runs with less and with more gas.
        gas_to_oil: [156.0, 184.0],
        hydrogen_share: joints::HYDROGEN_SHARE,
        steps: 200,
        interval: HOUR,
    }
}

/// Kilograms an hour.
fn diesel_rate() -> f64 {
    let o = bed_operation();
    bandar("lhsv") * o.bed_m3 * o.oil_kg_m3
}

/// Kilomoles an hour of gas to the hydrotreater, and of hydrogen that its reactions take.
fn hydrotreater_gas() -> [f64; 2] {
    let gas = bandar("gas_to_oil") * diesel_rate() / bed_operation().oil_kg_m3 / NORMAL_M3_MOL;
    let removed = 1.0 - bandar("sulfur_end") / bandar("sulfur_start");
    let sulfur = diesel_rate() * bandar("sulfur_in") / 100.0 * removed / GRAMS[2].1;
    [gas / 1e3, sulfur * f64::from(HYDROGEN_PER_SULFUR)]
}

/// Moles of hydrogen for each mole of sulfur removed, one of them in the hydrogen sulfide. Of the whole numbers it is the one
/// whose heat comes closest to the warming of the plant's bed. Benzothiophene also takes three.
pub const HYDROGEN_PER_SULFUR: u32 = 3;

fn signalta(quantity: &str) -> f64 {
    plant("amine-circuit/signalta-a", quantity)
}

const US_GALLON_M3: f64 = 0.003_785_411_784;
const POUND_KG: f64 = 0.453_592_37;
const PSI_PA: f64 = 6_894.757;

fn fahrenheit(degrees: f64) -> f64 {
    (degrees + 459.67) / 1.8
}

pub fn amine_system() -> AmineSystem {
    AmineSystem {
        kind: Amine::Methyldiethanolamine,
        // Set on the same test of the plant (`tests/plant_amine.rs`), like the rate below.
        bound_acid: 0.0272,
        amine: MDEA,
        water: WATER,
        hydrogen_sulfide: H2S,
        carbon_dioxide: CO2,
    }
}

/// One circuit's solution, m³/s.
pub fn solution_flow() -> f64 {
    signalta("amine_flow") * US_GALLON_M3 / 60.0
}

pub fn absorber_operation() -> AbsorberOperation {
    // Three trays per equilibrium stage: 6, 6 and 8 trays become 2, 2 and 3 stages.
    let mut stages = Vec::new();
    let mut passing = 0.0;
    for (tray, last, trays, count) in [(1, 6, 6.0, 2), (7, 12, 6.0, 2), (13, 20, 8.0, 3)] {
        let share = signalta(&format!("share_to_tray_{tray}")) / 100.0;
        passing += share;
        let seconds = signalta(&format!("residence_trays_{tray}_{last}"));
        stages.extend((0..count).map(|i| ContactStage {
            lean_share: if i == 0 { share } else { 0.0 },
            liquid_m3: passing * solution_flow() * seconds * trays / f64::from(count),
        }));
    }
    AbsorberOperation {
        contactor: Contactor {
            stages,
            co2_rate_m3_mol_s: 2.26e-4,
        },
        trains: joints::AMINE_TRAINS,
        pressure_pa: bed_operation().pressure_pa,
        interval: HOUR,
    }
}

pub fn regenerator_operation() -> RegeneratorOperation {
    let reboiler_pa = signalta("reboiler_pressure") * PSI_PA;
    let steam = signalta("steam") * POUND_KG / (US_GALLON_M3 * SOLUTION_KG_M3);
    RegeneratorOperation {
        stripper: Stripper {
            // Neither the trays nor the pressure drop is printed.
            stages: 10,
            co2_efficiency: 1.0,
            reboiler_pa,
            top_pa: reboiler_pa - 2.5e4,
            condenser_k: fahrenheit(signalta("condenser_temperature")),
        },
        heat_j_kg: steam * Saturation::at_pressure(reboiler_pa).unwrap().latent_j_kg(),
        feed_k: fahrenheit(signalta("stripper_feed_temperature")),
        lean_k: joints::LEAN_K,
    }
}

// ---------------------------------------------------------------------------------------------------------------------------
// The network
// ---------------------------------------------------------------------------------------------------------------------------

/// What the loops are fed and how large their units are.
#[derive(Clone, Debug)]
pub struct Site {
    /// The reformer's fresh oil, kmol/h.
    pub naphtha: Flows,
    /// The reformer's catalyst over its plant's.
    pub catalyst: f64,
    /// How far the inlets of its beds stand below the plant's, K.
    pub cooler_k: f64,
    /// Millionths of the drum's gas that go back to the reformer beyond what the plant's ratio asks for: 0, unless the loop ran in a circle.
    pub beside: u64,
    pub bed: BedOperation,
    /// What of the molecules comes with the hydrotreater's oil.
    pub with_oil: Vec<ComponentIx>,
    /// Oil over catalyst in the hydrotreater for which its law may be used, 1/h, and sulfur in its oil, ppm by weight.
    pub oil_over_catalyst: [f64; 2],
    pub sulfur_ppmw: [f64; 2],
    /// Kilomoles an hour of gas to the hydrotreater, and of hydrogen that its reactions take. The header's make-up follows from both.
    pub hydrotreater_gas: [f64; 2],
    /// Amine circuits side by side.
    pub amine_trains: f64,
}

impl Site {
    /// The four plants as they stood.
    pub fn published() -> Self {
        Self {
            naphtha: naphtha(),
            catalyst: 1.0,
            cooler_k: 0.0,
            beside: 0,
            bed: bed_operation(),
            with_oil: Vec::new(),
            oil_over_catalyst: OIL_OVER_CATALYST,
            sulfur_ppmw: SULFUR_PPMW,
            hydrotreater_gas: hydrotreater_gas(),
            amine_trains: joints::AMINE_TRAINS,
        }
    }

    /// The reformer's beds with this refinery's catalyst.
    pub fn train(&self) -> ReformerTrain {
        let mut train = reformer_train();
        for bed in &mut train.beds {
            bed.catalyst_kg *= self.catalyst;
            bed.inlet_k -= self.cooler_k;
        }
        train
    }
}

/// Multiples of what the plants were fed, and of the solvent that goes around.
#[derive(Clone, Copy, Debug)]
pub struct Case {
    pub naphtha: f64,
    pub natural_gas: f64,
    pub diesel: f64,
    pub sulfur: f64,
    pub solvent: f64,
    pub max_passes: u32,
    pub retreats: u32,
}

impl Default for Case {
    fn default() -> Self {
        Self {
            naphtha: 1.0,
            natural_gas: 1.0,
            diesel: 1.0,
            sulfur: 1.0,
            solvent: 1.0,
            max_passes: 2_000,
            retreats: 40,
        }
    }
}

type Kernel<'a> = Box<dyn UnitKernel<Error = ExampleError> + 'a>;
type Published<K> = MapError<K, fn(ModelError) -> ExampleError>;

/// The units with a published model but for the furnace, and those that join them.
pub struct Units<'a> {
    pub site: Site,
    pub reformer: Published<ReactorKernel<'a, ReformerTrain>>,
    pub steam_reformer: Published<ReactorKernel<'a, ReformingTubes>>,
    pub shift: Published<ReactorKernel<'a, ShiftBeds>>,
    pub hydrotreater: Published<HydrotreaterBedKernel<'a>>,
    pub absorber: Published<AbsorberKernel<'a>>,
    pub regenerator: Published<RegeneratorKernel<'a>>,
    /// In the order of [`reformer_drums`].
    pub drums: [Published<DrumKernel<'a>>; 3],
    /// In the order of [`reformer_columns`].
    pub columns: [Published<ColumnKernel<'a>>; 2],
    /// Behind the second column: of what leaves at its top, then of what leaves at its foot (RC-33.89).
    pub coolers: [Kernel<'a>; 2],
    pub joining: BTreeMap<&'static str, Kernel<'a>>,
}

pub fn id(name: &str) -> UnitId {
    UnitId::parse(&format!("refinery/{name}-1")).unwrap()
}

pub fn port(name: &str, index: usize) -> Port {
    Port::new(id(name), index)
}

impl<'a> Units<'a> {
    pub fn new(basis: &'a Basis) -> Self {
        Self::at(basis, Site::published()).expect("the plants as they stood")
    }

    /// The refinery with its hydrotreater at another temperature or with an older catalyst.
    pub fn with_bed(basis: &'a Basis, bed: BedOperation) -> Self {
        let site = Site {
            bed,
            ..Site::published()
        };
        Self::at(basis, site).expect("the plants' own reformer")
    }

    /// The same units on other feeds, and as large as those ask for. The reformer may refuse, because its recycle is set by a run of its beds.
    pub fn at(basis: &'a Basis, site: Site) -> Result<Self, ModelError> {
        let (layout, weights, caloric) = (&basis.layout, &basis.weights, &basis.caloric);
        let model = ExampleError::Model as fn(ModelError) -> ExampleError;
        let train = site.train();
        let parts = LUMPS.map(substances);
        let parts: Vec<_> = (0..).map(ComponentIx).zip(parts).collect();
        let oils = Oils::new(layout, &parts).unwrap();
        let books = Books::new(oils, joints::COOLED_K, weights, caloric);
        let states = reformer_drums();
        let drum = |i: usize, name: &str, inlets: usize| {
            DrumKernel::new(&basis.card(name), inlets, states[i], books.clone()).unwrap()
        };
        let [first, second] = reformer_columns();
        let columns = [
            ("card:gasplant:l2:light-column@1.0.0", first),
            ("card:gasplant:l2:light-column@1.0.0", second),
        ]
        .map(|(name, duty)| {
            let kernel = ColumnKernel::new(&basis.unit(name), duty, books.clone());
            MapError::new(kernel.unwrap(), model)
        });
        let drums = [
            drum(0, "refsep:l1", 1),
            drum(1, "recontact1:l1", 1),
            drum(2, "recontact2:l1", 2),
        ];
        let trays = columns[1].inner().duty().trays;
        let coolers = [
            ("lightcooler:l0", trays.condenser_pa.unwrap_or(trays.top_pa)),
            ("heavycooler:l0", trays.bottom_pa),
        ];
        let coolers = coolers.map(|(name, pascal)| cooler(basis, name, books.clone(), pascal));
        let recycled = reformer_recycle(basis, &train, &drums[0], &site.naphtha)?;
        let lumps = (0..LUMPS.len() as u32).map(ComponentIx).collect();
        let reactor = |id| {
            let source = basis.unit(id);
            (source, cards().get(id).unwrap().reactions())
        };
        let (source, reactions) = reactor("card:reformer:l2:krane-beds@1.0.0");
        let reformer = ReactorKernel::new(
            layout, source, reactions, train, lumps, weights, caloric, HOUR,
        );
        let (source, reactions) = reactor("card:smr:l2:xu-froment-tubes@1.0.0");
        let steam_reformer = ReactorKernel::new(
            layout,
            source,
            reactions,
            reforming_tubes(),
            REFORMING.into(),
            weights,
            caloric,
            HOUR,
        );
        let (source, reactions) = reactor("card:smr:l1:shift-beds-at-equilibrium@1.0.0");
        let shift = ReactorKernel::new(
            layout,
            source,
            reactions,
            shift_beds(),
            REFORMING.into(),
            weights,
            caloric,
            HOUR,
        );

        let hydrotreater = hydrotreater(basis, &site);
        let absorber = AbsorberKernel::new(
            layout,
            basis.unit("card:amine:l1:mdea-contactor@1.0.0"),
            amine_system(),
            weights,
            caloric,
            AbsorberOperation {
                trains: site.amine_trains,
                ..absorber_operation()
            },
        );
        let regenerator = RegeneratorKernel::new(
            layout,
            basis.unit("card:amine:l1:mdea-stripper@1.0.0"),
            amine_system(),
            weights,
            caloric,
            regenerator_operation(),
        );

        let mix = |name: &str| -> Kernel<'a> {
            let mixer = Mixer::new(basis.card(name), 2).unwrap();
            Box::new(MapError::new(mixer, ExampleError::Network))
        };
        let split = |name: &str, millionths: u64| -> Kernel<'a> {
            let parts = vec![millionths, 1_000_000 - millionths];
            let splitter = ExactSplitter::new(basis.card(name), parts).unwrap();
            Box::new(MapError::new(splitter, ExampleError::Network))
        };
        let joining = BTreeMap::from([
            ("NAPHTHA", mix("naphtha:l0")),
            ("REFSPLIT", split("refsplit:l0", recycled + site.beside)),
            ("REFOIL", mix("refoil:l0")),
            ("KNOCKOUT", separator(basis, "knockout:l1", 2.9e6)),
            (
                "PURIFIER",
                pressure_swing(basis, "card:psa:l1:recovery-at-a-purity@1.0.0"),
            ),
            (
                "PSA",
                pressure_swing(basis, "card:psa:l1:recovery-at-a-purity@1.0.0"),
            ),
            ("HEADER", header(basis, site.hydrotreater_gas)),
            ("HTGAS", mix("htgas:l0")),
            (
                "HTSEP",
                separator(basis, "htsep:l1", bed_operation().pressure_pa),
            ),
            ("PURGE", split("purge:l0", 1_000_000 - joints::PURGE)),
        ]);
        Ok(Self {
            reformer: MapError::new(reformer.unwrap(), model),
            steam_reformer: MapError::new(steam_reformer.unwrap(), model),
            shift: MapError::new(shift.unwrap(), model),
            hydrotreater: MapError::new(hydrotreater, model),
            absorber: MapError::new(absorber.unwrap(), model),
            regenerator: MapError::new(regenerator.unwrap(), model),
            drums: drums.map(|drum| MapError::new(drum, model)),
            columns,
            coolers,
            joining,
            site,
        })
    }

    /// The units that the loops need.
    fn kernels(&self) -> Kernels<'_> {
        let [drum, first, second] = &self.drums;
        let published: [(&str, &dyn UnitKernel<Error = ExampleError>); 9] = [
            ("REFORMER", &self.reformer),
            ("SMR", &self.steam_reformer),
            ("SHIFT", &self.shift),
            ("HYDROTREATER", &self.hydrotreater),
            ("ABSORBER", &self.absorber),
            ("REGENERATOR", &self.regenerator),
            ("REFSEP", drum),
            ("RECONTACT1", first),
            ("RECONTACT2", second),
        ];
        let joining = self.joining.iter().map(|(name, kernel)| (*name, &**kernel));
        published
            .into_iter()
            .chain(joining)
            .map(|(name, kernel)| (id(name), kernel))
            .collect()
    }
}

pub fn hydrotreater<'a>(basis: &'a Basis, site: &Site) -> HydrotreaterBedKernel<'a> {
    use HydrotreaterComponent::{Oil, Unreacted};
    let energy = basis.unit("card:ht:l1:diesel-bed-warmed-by-its-reactions@1.0.0");
    let oils = basis.oils.iter().map(|ix| (*ix, Oil));
    let gases = [1, 2, 3, 4].map(ComponentIx);
    let bystanders = gases.into_iter().chain([CO, CO2, N2]);
    let bystanders = bystanders.chain(site.with_oil.iter().copied());
    let reactor = HydrotreaterCard::new(
        energy.unit_card().clone(),
        &basis.layout,
        oils.chain(bystanders.map(|ix| (ix, Unreacted)))
            .collect::<Vec<_>>(),
        HdsStoichiometry {
            hydrogen: H2,
            hydrogen_sulfide: H2S,
            hydrogen_per_sulfur: HYDROGEN_PER_SULFUR as _,
        },
        hds_kinetics(site.oil_over_catalyst, site.sulfur_ppmw),
        [1.0, 3.0],
        // In how many parts the removed share is counted. A billionth of an hour's sulfur is 25 µmol and takes 75 µmol of
        // hydrogen. With parts that coarse the returning gas can jump to and fro and never repeat itself (RC-33.62).
        1_000_000_000_000_000,
    )
    .unwrap();
    let (layout, weights, caloric) = (&basis.layout, &basis.weights, &basis.caloric);
    HydrotreaterBedKernel::new(layout, energy, reactor, weights, caloric, site.bed).unwrap()
}

/// Parts C5 and heavier, water and oils from everything lighter, perfectly.
fn separator<'a>(basis: &'a Basis, name: &str, pressure_pa: f64) -> Kernel<'a> {
    let heavy = |ix: ComponentIx| ix == WATER || ix >= DIESEL || liquid_lump(ix);
    let route = |ix: ComponentIx| {
        FlashBinding::Bypass(if heavy(ix) {
            PhaseOutlet::Liquid
        } else {
            PhaseOutlet::Vapor
        })
    };
    let flash = ThermalFlashKernel::pt(
        basis.card(name),
        &basis.layout,
        ThermalFlashModel {
            weights: &basis.weights,
            caloric: &basis.caloric,
            bindings: (0..DIESEL.0)
                .map(ComponentIx)
                .chain(basis.oils.iter().copied())
                .map(|ix| (ix, route(ix)))
                .collect(),
            free_traces: BTreeMap::new(),
        },
        PtFlashSettings {
            conditions: FlashConditions {
                temperature_k: joints::COOLED_K,
                pressure_pa,
                beta_tolerance: 1e-12,
                iterations: 48,
                recovery_denominator: 1_000_000,
            },
            minimum_heat_into_unit_j: i64::MIN,
            maximum_heat_into_unit_j: i64::MAX,
        },
    );
    Box::new(MapError::new(flash.unwrap(), ExampleError::Thermal))
}

/// A liquid product on its way to its tank: all of it stays together and leaves as warm as [`joints::COOLED_K`]. Water takes its heat.
fn cooler<'a>(basis: &'a Basis, name: &str, books: Books<'a>, pascal: f64) -> Kernel<'a> {
    let kelvin = joints::COOLED_K;
    let mut parameters = Encoder::new();
    parameters.field(basis.weights.digest().as_bytes());
    parameters.field(&basis.caloric.identity_bytes());
    for number in [kelvin, pascal] {
        parameters.field(&number.to_bits().to_le_bytes());
    }
    for name in books.oils().substances().names() {
        parameters.field(name.as_bytes());
    }
    let domain = "forl.published-refinery.cooler-card";
    let spec = KernelSpec {
        card: bind_card(&basis.card(name), domain, &parameters.into_bytes()).unwrap(),
        rung: Rung::L0,
        inlet_count: 1,
        outlet_count: 1,
        holdup_count: 0,
        sink_count: 0,
    };
    let checked = spec.clone();
    let run = move |layout: &ComponentLayout,
                    inputs: &[ProcessStream],
                    opening: &[ProcessHoldup]|
          -> Result<KernelOutput, ModelError> {
        check_inputs(&checked, layout, inputs, opening)?;
        let reference = checked.card.reference();
        check_flow_inlets(layout, inputs, reference)?;
        let hot = &inputs[0];
        let brought = hot.flow_enthalpy_on(reference)?;
        let cold = books.at_rest(layout, &hot.inventory, kelvin, pascal)?;
        let heat = cold.round_ties_even() as i64 - brought;
        let outlet = ProcessStream {
            inventory: hot.inventory.clone(),
            enthalpy: hot.enthalpy.add_heat(heat)?,
        };
        let mut output = KernelOutput::transfer(vec![outlet]);
        output.heat_into_unit_j = heat;
        output.limits = rests(kelvin, pascal);
        Ok(output)
    };
    let model = ExampleError::Model as fn(ModelError) -> ExampleError;
    Box::new(MapError::new(FnKernel::new(spec, run).unwrap(), model))
}

fn liquid_lump(ix: ComponentIx) -> bool {
    LUMPS
        .get(ix.0 as usize)
        .is_some_and(|&lump| liquid(lump).is_some())
}

/// Its recovery is IEAGHG's for the shifted gas of a steam reformer. No source was found for a catalytic reformer's gas. What the drums leave
/// of pentanes and heavier in that gas is taken to stay in the beds, and so it leaves with the tail gas.
fn pressure_swing<'a>(basis: &'a Basis, name: &str) -> Kernel<'a> {
    let [numerator, denominator] = joints::HYDROGEN_PURITY;
    let purity = PsaPurity::new(numerator, denominator).unwrap();
    let recovered = (1e4 * plant("hydrogen-purifier/ieaghg", "recovery")).round() as u64;
    let curve = PsaRecoveryCurve::new(
        vec![2e6, 3e6],
        vec![PsaPurity::new(99, 100).unwrap(), purity],
        vec![recovered; 4],
        1_000_000,
    )
    .unwrap();
    let slips = (1..DIESEL.0)
        .map(ComponentIx)
        .filter(|&ix| ix != MDEA)
        .map(|ix| (ix, vec![if liquid_lump(ix) { 0 } else { 1_000 }; 4]));
    let kernel = PsaKernel::new(
        &basis.layout,
        basis.unit(name),
        PsaCard::new(&basis.layout, H2, curve, slips, None).unwrap(),
        &basis.weights,
        &basis.caloric,
        PsaOperation {
            conditions: PsaConditions {
                feed_pressure_pa: 2.9e6,
                requested_purity: purity,
            },
            temperature_k: joints::COOLED_K,
            product_pressure_pa: 2.8e6,
            tail_gas_pressure_pa: 1.5e5,
            heat_duty_j: [i64::MIN, i64::MAX],
        },
    );
    Box::new(MapError::new(kernel.unwrap(), ExampleError::Psa))
}

/// Gives the hydrotreater the make-up that holds its gas at the plant's ratio to the oil, and exports the rest.
fn header(basis: &Basis, [gas, taken]: [f64; 2]) -> Kernel<'_> {
    let passport = |name: &str| PassportId::parse(&format!("PP-SITE-000001-H2-1-{name}")).unwrap();
    let mut admitted: BTreeSet<_> = (0..DIESEL.0).map(ComponentIx).collect();
    admitted.remove(&MDEA);
    let pressure_pa = 2_800_000;
    let specification = HydrogenHeaderSpecification {
        hydrogen: H2,
        admitted_species: admitted,
        pressure_pa,
        split_denominator: 1_000_000,
        availability_passport: passport("available"),
        sources: ["PSA", "PURIFIER"]
            .map(|unit| HydrogenSource {
                unit: id(unit),
                maximum_hydrogen_nmol: 10_000_000_000_000_000,
                pressure_pa,
                capacity_passport: passport(&format!("{unit}-capacity")),
                pressure_passport: passport("source-pressure"),
            })
            .into(),
        consumers: vec![HydrogenConsumer {
            unit: id("HYDROTREATER"),
            minimum_purity: HydrogenPurity {
                numerator: 99,
                denominator: 100,
            },
            minimum_pressure_pa: pressure_pa,
            purity_passport: passport("purity"),
            pressure_passport: passport("pressure"),
        }],
    };
    let purge = joints::PURGE as f64 / 1e6;
    let make_up = purge * gas + (1.0 - purge) * taken;
    let kernel = HydrogenHeaderKernel::new(
        &basis.layout,
        basis.unit("card:header:l1:hydrogen-by-priority@1.0.0"),
        HydrogenHeaderCard::new(&basis.layout, specification).unwrap(),
        vec![(make_up * 1e12).round() as u128],
    );
    Box::new(MapError::new(kernel.unwrap(), ExampleError::Header))
}

/// Outlet, inlet, and whether the solver guesses it.
pub const LINKS: [(&str, usize, &str, usize, bool); 29] = [
    ("NAPHTHA", 0, "REFORMER", 0, false),
    ("REFORMER", 0, "REFSEP", 0, false),
    ("REFSEP", 1, "REFSPLIT", 0, false),
    ("REFSPLIT", 0, "NAPHTHA", 1, true),
    ("REFSPLIT", 1, "RECONTACT1", 0, false),
    ("RECONTACT1", 1, "RECONTACT2", 0, false),
    ("REFSEP", 0, "RECONTACT2", 1, false),
    ("RECONTACT1", 0, "REFOIL", 0, false),
    ("RECONTACT2", 0, "REFOIL", 1, false),
    ("RECONTACT2", 1, "PSA", 0, false),
    ("REFOIL", 0, "STABILIZER", 0, false),
    ("STABILIZER", 0, "SPLITTER", 0, false),
    ("SPLITTER", 1, "LIGHTCOOLER", 0, false),
    ("SPLITTER", 0, "HEAVYCOOLER", 0, false),
    ("PSA", 0, "HEADER", 0, false),
    ("SMR", 0, "SHIFT", 0, false),
    ("SHIFT", 0, "KNOCKOUT", 0, false),
    ("KNOCKOUT", 1, "PURIFIER", 0, false),
    ("PURIFIER", 0, "HEADER", 1, false),
    ("PURIFIER", 1, "FURNACE", 0, false),
    ("PURGE", 1, "FURNACE", 1, false),
    ("HEADER", 0, "HTGAS", 0, false),
    ("PURGE", 0, "HTGAS", 1, true),
    ("HTGAS", 0, "HYDROTREATER", 1, false),
    ("HYDROTREATER", 0, "HTSEP", 0, false),
    ("HTSEP", 1, "ABSORBER", 0, false),
    ("REGENERATOR", 0, "ABSORBER", 1, true),
    ("ABSORBER", 0, "PURGE", 0, false),
    ("ABSORBER", 1, "REGENERATOR", 0, false),
];

/// What comes to the site, by the inlet it comes to.
pub const FEEDS: [(&str, &str, usize); 5] = [
    ("naphtha", "NAPHTHA", 0),
    ("natural gas and steam", "SMR", 0),
    ("diesel", "HYDROTREATER", 0),
    ("furnace gas", "FURNACE", 2),
    ("air", "FURNACE", 3),
];

/// What leaves the site, by the outlet it leaves from.
pub const PRODUCTS: [(&str, &str, usize); 12] = [
    ("fuel gas", "STABILIZER", 2),
    ("LPG", "STABILIZER", 1),
    ("light reformate", "LIGHTCOOLER", 0),
    ("heavy reformate", "HEAVYCOOLER", 0),
    ("condensate", "KNOCKOUT", 0),
    ("tail gas", "PSA", 1),
    ("hydrogen", "HEADER", 1),
    ("unused source", "HEADER", 2),
    ("second unused source", "HEADER", 3),
    ("diesel", "HTSEP", 0),
    ("acid gas", "REGENERATOR", 1),
    ("flue gas", "FURNACE", 0),
];

/// The links between units, and what leaves the site.
#[derive(Clone, Copy)]
pub struct Wiring {
    pub links: &'static [(&'static str, usize, &'static str, usize, bool)],
    pub products: &'static [(&'static str, &'static str, usize)],
}

const WIRING: Wiring = Wiring {
    links: &LINKS,
    products: &PRODUCTS,
};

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

pub struct Outcome {
    /// All units in the loops and between them.
    pub result: FlowsheetResult,
    /// The two columns behind the drums.
    pub columns: Arc<FlowsheetResult>,
    /// The furnace alone.
    pub fire: FlowsheetResult,
    pub feeds: BTreeMap<Port, ProcessStream>,
}

impl Outcome {
    pub fn unit(&self, unit: &str) -> &KernelOutput {
        let id = id(unit);
        let mut parts = [&self.result, &*self.columns, &self.fire].into_iter();
        parts.find_map(|part| part.units.get(&id)).unwrap()
    }

    /// The furnace as it stood in this hour, with what it did.
    pub fn furnace<'a>(&self, basis: &'a Basis) -> (FurnaceKernel<'a>, FurnaceReport) {
        let tubes_j = self.unit("SMR").heat_into_unit_j as u64;
        let kernel = furnace(basis, furnace_operation(tubes_j)).unwrap();
        let inlets = self.inlets("FURNACE");
        let run = kernel.evaluate_with_report(&basis.layout, &inlets, &[]);
        (kernel, run.unwrap().report)
    }

    /// What came to a unit in the settled pass.
    pub fn inlets(&self, unit: &str) -> Vec<ProcessStream> {
        (0..)
            .map_while(|index| {
                let source = LINKS.iter().find(|l| (l.2, l.3) == (unit, index));
                match source {
                    Some(l) => Some(self.outlet(l.0, l.1).clone()),
                    None => self.feeds.get(&port(unit, index)).cloned(),
                }
            })
            .collect()
    }

    pub fn outlet(&self, unit: &str, index: usize) -> &ProcessStream {
        &self.unit(unit).outlets[index]
    }
}

/// To the steam reformer.
pub fn natural_gas_and_steam(basis: &Basis, case: &Case) -> ProcessStream {
    let tubes = reforming_tubes();
    let gas = REFORMING.into_iter().zip(steam_reformer_feed());
    let gas = basis.molecules(gas.map(|(ix, flow)| (ix, flow * case.natural_gas)));
    basis.stream(gas, tubes.inlet_k, tubes.inlet_pa, CaloricPhase::Vapor)
}

fn feeds(basis: &Basis, case: &Case) -> BTreeMap<Port, ProcessStream> {
    use CaloricPhase::Liquid;
    let lumps = (0..).map(ComponentIx).zip(naphtha());
    let naphtha = basis.molecules(lumps.map(|(ix, flow)| (ix, flow * case.naphtha)));
    let kilograms = diesel_rate() * case.diesel;
    let sulfur = bandar("sulfur_in") / 100.0 * case.sulfur;
    let ratio = plant("oil/lenoir-hipkin", "fuel_oil_2_hydrogen_to_carbon");
    let carbon = kilograms * (1.0 - sulfur) / (GRAMS[0].1 + ratio * GRAMS[1].1);
    let umol = |kmol: f64| (kmol * 1e9).round() as i64;
    let elements = MaterialAmount::Attributed {
        bulk_umol: [
            umol(carbon),
            umol(ratio * carbon),
            umol(kilograms * sulfur / GRAMS[2].1),
            0,
            0,
            0,
            0,
        ],
        ash_ug: 0,
    };
    let diesel = StreamInventory::new(&basis.layout, [(DIESEL, elements)], []).unwrap();
    BTreeMap::from([
        (
            port("NAPHTHA", 0),
            basis.stream(naphtha, joints::COOLED_K, 1e6, Liquid),
        ),
        (port("SMR", 0), natural_gas_and_steam(basis, case)),
        (
            port("HYDROTREATER", 0),
            basis.stream(
                diesel,
                joints::COOLED_K,
                bed_operation().pressure_pa,
                Liquid,
            ),
        ),
    ])
}

/// The solver's first guess of the lean solvent for this many amine circuits side by side.
pub fn lean_guess(
    basis: &Basis,
    absorber: &AbsorberKernel<'_>,
    trains: f64,
    case: &Case,
) -> ProcessStream {
    let kilograms = solution_flow() * SOLUTION_KG_M3 * 3600.0 * trains * case.solvent;
    let share = signalta("amine") / 100.0;
    let amine = kilograms * share / (Amine::Methyldiethanolamine.kg_mol() * 1e3);
    let water = kilograms * (1.0 - share) / (2.0 * GRAMS[1].1 + GRAMS[4].1);
    let lean = basis.molecules([(MDEA, amine), (WATER, water), (H2S, 0.003 * amine)]);
    absorber
        .solvent_stream(&basis.layout, lean, joints::LEAN_K)
        .unwrap()
}

/// Above this temperature the network's own records speak for what flows between the reactors, K. All of it has boiled by then.
pub const BOILED_K: f64 = 500.0;

/// The exchanger in which the last bed's outlet warms the reformer's feed before its first heater, and then what each of its heaters gives to the gas, J.
/// `outlet_pa` is the pressure behind the last bed.
pub fn reformer_fires(
    basis: &Basis,
    units: &Units<'_>,
    outcome: &Outcome,
    outlet_pa: f64,
) -> Result<(Exchanged, Vec<i64>), HeaterError> {
    let reference = basis.caloric.reference();
    let joules = |stream: &ProcessStream| stream.enthalpy.flow_enthalpy_on(reference).unwrap();
    let books = units.drums[0].inner().books();
    let heat = |stream: &ProcessStream, pascal: f64| {
        let inventory = stream.inventory.clone();
        move |kelvin: f64| -> Result<f64, ModelError> {
            if kelvin <= BOILED_K {
                return books.at_rest(&basis.layout, &inventory, kelvin, pascal);
            }
            let gas = basis.stream(inventory.clone(), kelvin, 1e6, CaloricPhase::Vapor);
            Ok(joules(&gas) as f64)
        }
    };
    let feed = &outcome.inlets("REFORMER")[0];
    let first: Flows = std::array::from_fn(|i| kmol(feed, ComponentIx(i as u32)));
    let train = units.site.train();
    let outlets = train.beds(&first).map_err(ModelError::from)?;
    let passed = exchange(
        &heat(feed, 1e3 * train.beds[0].pressure_kpa),
        joules(feed) as f64,
        &heat(outcome.outlet("REFORMER", 0), outlet_pa),
        outlets[outlets.len() - 1].kelvin,
        APPROACH_K,
    )?;
    let heat_in = |flows: Flows, kelvin: f64| {
        let gas = basis.molecules((0..).map(ComponentIx).zip(flows));
        joules(&basis.stream(gas, kelvin, 1e6, CaloricPhase::Vapor))
    };
    let (mut flows, mut arriving) = (first, joules(feed) + passed.joule as i64);
    let given = train.beds.iter().zip(outlets).map(|(bed, outlet)| {
        let given = heat_in(flows, bed.inlet_k) - arriving;
        flows = outlet.flows;
        arriving = heat_in(flows, outlet.kelvin);
        given
    });
    Ok((passed, given.collect()))
}

/// The solver's first guess of the three recycles.
fn opening(basis: &Basis, units: &Units<'_>, case: &Case) -> FlowsheetState {
    let site = &units.site;
    let recycle = recycle_gas(&site.naphtha);
    let recycle = basis.molecules((0..).map(ComponentIx).zip(recycle));
    let [gas, taken] = site.hydrotreater_gas;
    let treated = basis.molecules([(H2, (1.0 - joints::PURGE as f64 / 1e6) * (gas - taken))]);
    let lean = lean_guess(basis, units.absorber.inner(), site.amine_trains, case);
    let vapor = |inventory, kelvin| basis.stream(inventory, kelvin, 1e6, CaloricPhase::Vapor);
    FlowsheetState {
        holdups: BTreeMap::new(),
        tears: BTreeMap::from([
            (port("REFSPLIT", 0), vapor(recycle, joints::COOLED_K)),
            (port("PURGE", 0), vapor(treated, joints::LEAN_K)),
            (port("REGENERATOR", 0), lean),
        ]),
    }
}

pub type Kernels<'k> = BTreeMap<UnitId, &'k dyn UnitKernel<Error = ExampleError>>;

/// Some units of a refinery and the links between them, settled on one ledger.
pub fn settle(
    basis: &Basis,
    wiring: Wiring,
    kernels: &Kernels<'_>,
    feeds: &BTreeMap<Port, ProcessStream>,
    opening: &FlowsheetState,
    case: &Case,
) -> Result<FlowsheetResult, RunError<ExampleError>> {
    settle_above(basis, wiring, kernels, feeds, opening, case, Vec::new())
}

/// [`settle`] with the least that some of the units have to be fed.
pub fn settle_above(
    basis: &Basis,
    wiring: Wiring,
    kernels: &Kernels<'_>,
    feeds: &BTreeMap<Port, ProcessStream>,
    opening: &FlowsheetState,
    case: &Case,
    floors: Vec<FeedFloor>,
) -> Result<FlowsheetResult, RunError<ExampleError>> {
    let here = |unit: &str| kernels.contains_key(&id(unit));
    let inner = wiring.links.iter();
    let inner = inner.filter(|link| here(link.0) && here(link.2));
    let links = inner.map(|&(from, outlet, to, inlet, tear)| Link {
        outlet: port(from, outlet),
        inlet: port(to, inlet),
        tear,
    });
    let away = wiring.links.iter();
    let away = away.filter(|link| here(link.0) && !here(link.2));
    let away = away.map(|link| port(link.0, link.1));
    let products = wiring.products.iter().filter(|product| here(product.1));
    let products = products.map(|&(_, unit, index)| port(unit, index));
    let nodes = kernels.iter().map(|(unit, kernel)| UnitNode {
        id: unit.clone(),
        spec: kernel.spec().clone(),
        max_feed_mass_fg: None,
    });
    let graph = FlowsheetGraph::new(GraphSpec {
        site: id("SITE"),
        reference: basis.caloric.reference(),
        closure_card: basis.card("site:l0").unit_card().clone(),
        units: nodes.collect(),
        links: links.collect(),
        feeds: feeds.keys().cloned().collect(),
        products: products.chain(away).collect(),
    })
    .unwrap()
    .with_feed_floors(floors)
    .unwrap();
    let mut meter = Meter(u64::MAX);
    graph.run_interval_stepping_back(
        SimTimeNs(HOUR.0),
        StepContext {
            step: SimTimeNs(0),
            layout: &basis.layout,
            weights: &basis.weights,
            feeds,
            max_passes: case.max_passes,
            meter: &mut meter,
            energy_budget: PlantEnergyBudget {
                max_abs_residual_j: 0,
                max_cumulative_abs_residual_j: 0,
            },
        },
        opening,
        kernels,
        case.retreats,
    )
}

/// For units without a recycle between them.
pub fn nothing() -> FlowsheetState {
    FlowsheetState {
        holdups: BTreeMap::new(),
        tears: BTreeMap::new(),
    }
}

/// The two product columns, or what they did with this liquid the last time.
fn columns(
    basis: &Basis,
    units: &Units<'_>,
    oil: &ProcessStream,
    nothing: &FlowsheetState,
    case: &Case,
) -> Result<Arc<FlowsheetResult>, RunError<ExampleError>> {
    let duties = units.columns.each_ref().map(|c| c.inner().duty().clone());
    // Held while the columns run, so that the hours of a day wait for one answer.
    let mut last = basis.last_columns.lock().unwrap();
    if let Some((_, _, result)) = last.as_ref().filter(|l| l.0 == *oil && l.1 == duties) {
        return Ok(result.clone());
    }
    let [first, second] = &units.columns;
    let kernels: Kernels<'_> = BTreeMap::from([
        (id("STABILIZER"), first as _),
        (id("SPLITTER"), second as _),
        (id("LIGHTCOOLER"), &*units.coolers[0]),
        (id("HEAVYCOOLER"), &*units.coolers[1]),
    ]);
    let feed = BTreeMap::from([(port("STABILIZER", 0), oil.clone())]);
    let result = Arc::new(settle(basis, WIRING, &kernels, &feed, nothing, case)?);
    *last = Some((oil.clone(), duties, result.clone()));
    Ok(result)
}

/// One hour of the refinery, in steady state.
pub fn run(
    basis: &Basis,
    units: &Units<'_>,
    case: &Case,
) -> Result<Outcome, RunError<ExampleError>> {
    run_on(basis, units, feeds(basis, case), case)
}

/// The same with other streams at the inlets of the loops.
pub fn run_on(
    basis: &Basis,
    units: &Units<'_>,
    mut feeds: BTreeMap<Port, ProcessStream>,
    case: &Case,
) -> Result<Outcome, RunError<ExampleError>> {
    let result = settle(
        basis,
        WIRING,
        &units.kernels(),
        &feeds,
        &opening(basis, units, case),
        case,
    )?;
    let refused = |error: FurnaceError| RunError::Kernel {
        unit: id("FURNACE"),
        source: ExampleError::Furnace(error),
    };
    let tubes_j = result.units[&id("SMR")].heat_into_unit_j as u64;
    let kernel = furnace(basis, furnace_operation(tubes_j)).map_err(refused)?;
    let mut comes: Vec<_> = LINKS.iter().filter(|link| link.2 == "FURNACE").collect();
    comes.sort_by_key(|link| link.3);
    let gases = comes
        .iter()
        .map(|link| &result.units[&id(link.0)].outlets[link.1]);
    let mut inlets: Vec<_> = gases.cloned().collect();
    let burned: Vec<_> = inlets.iter().map(|gas| &gas.inventory).collect();
    let filled = kernel.fill(&basis.layout, &burned, &furnace_gas(basis));
    let fed = filled.map_err(refused)?;
    inlets.extend(fed.map(|gas| basis.stream(gas, joints::FIRED_K, 1e5, CaloricPhase::Vapor)));
    let all = (0..).map(|index| port("FURNACE", index)).zip(inlets);
    let all: BTreeMap<_, _> = all.collect();
    let kernel = MapError::new(kernel, ExampleError::Furnace);
    let alone: Kernels<'_> = BTreeMap::from([(id("FURNACE"), &kernel as _)]);
    let nothing = nothing();
    let fire = settle(basis, WIRING, &alone, &all, &nothing, case)?;
    feeds.extend(all.into_iter().skip(comes.len()));

    let oil = &result.units[&id("REFOIL")].outlets[0];
    let columns = columns(basis, units, oil, &nothing, case)?;
    Ok(Outcome {
        result,
        columns,
        fire,
        feeds,
    })
}

// ---------------------------------------------------------------------------------------------------------------------------
// The report
// ---------------------------------------------------------------------------------------------------------------------------

/// A published unit, its model, the model's level in `docs/twin.md`, and what it did.
pub struct Line {
    pub unit: &'static str,
    pub model: &'static str,
    pub level: u8,
    pub values: Vec<(&'static str, f64)>,
    pub seconds: f64,
}

/// Each published unit solved once more at what came to it.
pub fn report(basis: &Basis, units: &Units<'_>, outcome: &Outcome) -> Vec<Line> {
    let layout = &basis.layout;
    let megawatts = |joules: f64| joules / 3600.0 / 1e6;
    let mut lines = Vec::new();
    let mut add = |unit, model, level, solve: &dyn Fn() -> Vec<(&'static str, f64)>| {
        let start = Instant::now();
        let values = solve();
        lines.push(Line {
            unit,
            model,
            level,
            values,
            seconds: start.elapsed().as_secs_f64(),
        });
    };
    add("REFORMER", "Krane 1959, set on this unit", 3, &|| {
        let inlets = outcome.inlets("REFORMER");
        let kernel = units.reformer.inner();
        let run = kernel.evaluate_with_report(layout, &inlets, &[]).unwrap();
        let made = kmol(&run.output.outlets[0], H2) - kmol(&inlets[0], H2);
        let oil: f64 = units.site.naphtha.iter().sum();
        vec![
            ("hydrogen_to_oil", kmol(&inlets[0], H2) / oil),
            ("outlet_c", run.outlet.kelvin - 273.15),
            ("hydrogen_made_kmol_h", made),
            ("heat_mw", megawatts(run.output.heat_into_unit_j as f64)),
        ]
    });
    for (unit, drum) in ["REFSEP", "RECONTACT1", "RECONTACT2"]
        .into_iter()
        .zip(&units.drums)
    {
        add(
            unit,
            "FrankenSim's equation of state, nothing fitted",
            1,
            &|| {
                let drum = drum.inner();
                let inlets = outcome.inlets(unit);
                let run = drum.evaluate_with_report(layout, &inlets, &[]).unwrap();
                let [liquid, gas] = &run.output.outlets[..] else {
                    panic!("a drum has two outlets")
                };
                let lumps = (0..21).map(ComponentIx);
                let heavy: f64 = lumps
                    .filter(|ix| liquid_lump(*ix))
                    .map(|ix| kmol(gas, ix))
                    .sum();
                let elements = liquid.inventory.elements(layout).unwrap();
                let tonnes = basis.weights.mass_fg(&elements).unwrap() as f64 / 1e21;
                vec![
                    ("outlet_c", drum.drum().kelvin - 273.15),
                    ("pressure_bar", drum.drum().pascal / 1e5),
                    ("gas_kmol_h", gas_kmol(gas)),
                    (
                        "gas_hydrogen_percent",
                        100.0 * kmol(gas, H2) / gas_kmol(gas),
                    ),
                    (
                        "gas_pentane_and_heavier_percent",
                        100.0 * heavy / gas_kmol(gas),
                    ),
                    ("liquid_t_h", tonnes),
                    (
                        "heat_and_work_mw",
                        megawatts(run.output.heat_into_unit_j as f64),
                    ),
                ]
            },
        );
    }
    for (unit, column) in ["STABILIZER", "SPLITTER"].into_iter().zip(&units.columns) {
        add(
            unit,
            "FrankenSim's equation of state, tray by tray, nothing fitted",
            2,
            &|| {
                let inlets = outcome.inlets(unit);
                let run = column.inner();
                let run = run.evaluate_with_report(layout, &inlets, &[]).unwrap();
                let settled = &run.settled;
                let tonnes = |i: usize| {
                    let elements = run.output.outlets[i].inventory.elements(layout).unwrap();
                    basis.weights.mass_fg(&elements).unwrap() as f64 / 1e21
                };
                let stages = settled.kelvin.len();
                let mut values = vec![
                    ("bottoms_t_h", tonnes(0)),
                    ("distillate_t_h", tonnes(1)),
                    ("condenser_c", settled.overhead.kelvin - 273.15),
                    ("top_c", settled.kelvin[0] - 273.15),
                    ("reboiler_c", settled.kelvin[stages - 1] - 273.15),
                    ("condenser_mw", megawatts(settled.condenser_w)),
                    ("reboiler_mw", megawatts(settled.reboiler_w)),
                    ("warming_mw", megawatts(run.warming_j)),
                ];
                if run.output.outlets.len() > 2 {
                    values.push(("vapor_t_h", tonnes(2)));
                }
                values
            },
        );
    }
    add(
        "SMR",
        "Xu and Froment 1989 in tubes, nothing fitted",
        3,
        &|| {
            let inlets = outcome.inlets("SMR");
            let kernel = units.steam_reformer.inner();
            let run = kernel.evaluate_with_report(layout, &inlets, &[]).unwrap();
            let gas = &run.output.outlets[0];
            let dry = gas_kmol(gas) - kmol(gas, WATER);
            vec![
                ("outlet_c", run.outlet.kelvin - 273.15),
                ("methane_dry_percent", 100.0 * kmol(gas, CH4) / dry),
                ("hydrogen_made_kmol_h", kmol(gas, H2) - kmol(&inlets[0], H2)),
                ("heat_mw", megawatts(run.output.heat_into_unit_j as f64)),
            ]
        },
    );
    add("SHIFT", "three beds at equilibrium", 2, &|| {
        let inlets = outcome.inlets("SHIFT");
        let kernel = units.shift.inner();
        let run = kernel.evaluate_with_report(layout, &inlets, &[]).unwrap();
        let gas = &run.output.outlets[0];
        let dry = gas_kmol(gas) - kmol(gas, WATER);
        let left = kmol(gas, CO) / kmol(&inlets[0], CO);
        vec![
            ("outlet_c", run.outlet.kelvin - 273.15),
            ("converted_percent", 100.0 * (1.0 - left)),
            ("steam_to_dry_gas", kmol(gas, WATER) / dry),
            ("hydrogen_made_kmol_h", kmol(gas, H2) - kmol(&inlets[0], H2)),
            ("heat_mw", megawatts(run.output.heat_into_unit_j as f64)),
        ]
    });
    add(
        "FURNACE",
        "complete combustion, the tubes' share set on their plant",
        3,
        &|| {
            let (kernel, report) = outcome.furnace(basis);
            let inlets = outcome.inlets("FURNACE");
            let net = |i: usize| {
                let heat = kernel.net_heat(layout, &inlets[i].inventory).unwrap();
                megawatts(heat)
            };
            let flue = outcome.outlet("FURNACE", 0);
            let dry = gas_kmol(flue) - kmol(flue, WATER);
            vec![
                ("off_gas_mw", net(0)),
                ("purge_gas_mw", net(1)),
                ("natural_gas_mw", net(2)),
                ("tubes_mw", megawatts(report.tubes_j as f64)),
                (
                    "steam_and_walls_mw",
                    megawatts(report.steam_and_walls_j as f64),
                ),
                ("dry_flue_gas_kmol_h", dry),
                ("water_percent", 100.0 * kmol(flue, WATER) / gas_kmol(flue)),
                ("carbon_dioxide_dry_percent", 100.0 * kmol(flue, CO2) / dry),
                ("oxygen_dry_percent", 100.0 * kmol(flue, O2) / dry),
                ("sulfur_dioxide_dry_ppm", 1e6 * kmol(flue, SO2) / dry),
            ]
        },
    );
    add(
        "HYDROTREATER",
        "Shokri 2010 in an adiabatic bed, rate set on this unit",
        3,
        &|| {
            let inlets = outcome.inlets("HYDROTREATER");
            let kernel = units.hydrotreater.inner();
            let run = kernel.evaluate_with_report(layout, &inlets, &[]).unwrap();
            vec![
                ("lhsv_per_h", run.lhsv_per_hour),
                ("gas_to_oil_nm3_m3", run.gas_to_oil),
                ("outlet_c", run.outlet_k - 273.15),
                ("sulfur_left_ppmw", run.products.product_sulfur_ppmw),
                (
                    "hydrogen_taken_kmol_h",
                    run.products.hydrogen_consumed_umol as f64 / 1e9,
                ),
                ("heat_mw", megawatts(run.output.heat_into_unit_j as f64)),
            ]
        },
    );
    add(
        "ABSORBER",
        "MDEA equilibrium stages, set on one test of the gas plant",
        3,
        &|| {
            let inlets = outcome.inlets("ABSORBER");
            let kernel = units.absorber.inner();
            let run = kernel.evaluate_with_report(layout, &inlets, &[]).unwrap();
            vec![
                ("sour_h2s_percent", 100.0 * run.gas.h2s),
                ("treated_h2s_ppm", 1e6 * run.absorption.h2s),
                ("rich_h2s_mol_mol", run.absorption.rich.h2s),
                ("rich_c", run.absorption.rich_k - 273.15),
                ("rich_gap_k", run.rich_gap_k),
            ]
        },
    );
    add(
        "REGENERATOR",
        "MDEA equilibrium stages, set on one test of the gas plant",
        3,
        &|| {
            let inlets = outcome.inlets("REGENERATOR");
            let kernel = units.regenerator.inner();
            let run = kernel.evaluate_with_report(layout, &inlets, &[]).unwrap();
            let acid = &run.evaluation.output.outlets[1];
            vec![
                ("lean_h2s_mol_mol", run.regeneration.lean.h2s),
                ("reflux_kg_kg", run.regeneration.reflux_kg_kg),
                ("acid_gas_h2s_kmol_h", kmol(acid, H2S)),
                (
                    "reboiler_mw",
                    megawatts(run.evaluation.utilities.heating_j as f64),
                ),
            ]
        },
    );
    lines
}
