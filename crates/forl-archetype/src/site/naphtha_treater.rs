//! The refinery treats its naphtha before the reformer (RC-33.72).
//!
//! - **It runs behind the refinery**, as the fires do. The bed changes nothing, because this naphtha holds nothing that it could change, so the reformer
//!   does not wait for it. The stripper takes a little vapor away that the reformer still gets here.
//! - **The temperatures** are those of the unit in Kaduna, from its flow diagram. Its pressure lies above the last one at which the equation of state was
//!   held against measurements. The heats are taken at that last one.
//! - **The stripper** has the trays, the reflux and the vapor of the one in Balikpapan, and the efficiency that its paper finds for those trays. Its pressure is chosen so that the bottoms are as hot as in Kaduna.
//! - **The chimneys** of both heaters are Detroit's.

use super::refinery::{self, Case, ExampleError, H2, Kernels, Wiring, id, joints, port, settle};
use super::{Basis, LUMPS, WATER_KG_M3, Whole, dehexanizer, plant, straight_run, tonnes};
use forl_flowsheet::light_column::Trays;
use forl_flowsheet::naphtha_treater::{Duty, TreaterKernel, TreaterRun};
use forl_flowsheet::network::hydrocarbons::RANGE_PA;
use forl_flowsheet::network::published::ModelError;
use forl_flowsheet::network::published::hydrotreater::NORMAL_M3_MOL;
use forl_flowsheet::network::{
    ComponentIx, ComponentLayout, KernelOutput, KernelSpec, MapError, ProcessHoldup, ProcessStream,
    UnitKernel,
};
use forl_flowsheet::oils::{Books, Oils};
use forl_flowsheet::{FlowsheetResult, RunError};
use forl_thermo_bridge::naphtha::Lump;
use std::collections::BTreeMap;
use std::sync::Mutex;

const PURE: &str = include_str!("../../../../tests/fixtures/plant/naphtha_hydrocarbons.tsv");
/// Normal cubic metres of hydrogen that go round for each cubic metre of naphtha. A round number of nobody's: from 50 to 200 the charge heater hardly
/// feels it.
pub const HYDROGEN: f64 = 100.0;
/// Under this pressure the stripper's bottoms leave as hot as those in Kaduna, in the usual hour.
pub const STRIPPER_PA: f64 = 1.5031e6;
/// The unit on the ledger.
pub const TREATER: &str = "NAPHTHATREATER";
pub const PRODUCTS: [(&str, &str, usize); 3] = [
    ("treated naphtha", TREATER, 0),
    ("vapor of the naphtha's stripper", TREATER, 1),
    ("hydrogen", TREATER, 2),
];
/// A technical atmosphere, Pa.
pub const KG_CM2: f64 = 98_066.5;

/// What the unit in Kaduna prints, and the other sources of [`duty`].
pub fn kaduna(quantity: &str) -> f64 {
    plant::plant("naphtha-treater/kaduna", quantity)
}

/// How dense each kind of hydrocarbon is beside water, by its carbon and hydrogen atoms: the mean of the pure ones that a table lists.
fn densities() -> BTreeMap<(usize, usize), f64> {
    let mut pure: BTreeMap<_, Vec<f64>> = BTreeMap::new();
    for line in PURE.lines().skip(1) {
        let cells: Vec<_> = line.split('\t').collect();
        // Hydrogen atoms beyond two for each carbon.
        let more = match cells[0] {
            "paraffin" => 2,
            "naphthene" => 0,
            _ => -6,
        };
        let kg_kmol: f64 = cells[5].parse().unwrap();
        let carbon = ((kg_kmol - f64::from(more) * 1.008) / 14.027).round() as i32;
        let atoms = (carbon as usize, (2 * carbon + more) as usize);
        pure.entry(atoms)
            .or_default()
            .push(cells[4].parse().unwrap());
    }
    let mean = |all: Vec<f64>| all.iter().sum::<f64>() / all.len() as f64;
    pure.into_iter()
        .map(|(atoms, all)| (atoms, mean(all)))
        .collect()
}

/// Cubic metres of this naphtha as a liquid at 60 °F. A little butane is not counted.
pub fn volume_m3(naphtha: &ProcessStream) -> f64 {
    let known = densities();
    let each = LUMPS.iter().zip(0..).filter_map(|(lump, i)| {
        let [carbon, hydrogen] = lump.atoms();
        let kmol = super::kmol(naphtha, ComponentIx(i));
        let kg = kmol * (carbon as f64 * 12.011 + hydrogen as f64 * 1.008);
        (kmol > 0.0 && carbon >= 5)
            .then(|| kg / known[&(carbon as usize, hydrogen as usize)] / WATER_KG_M3)
    });
    each.sum()
}

/// What the unit is asked for. `kg_m3` is the density of the naphtha that comes.
pub fn duty(kg_m3: f64) -> Duty {
    let celsius = |quantity: &str| kaduna(quantity) + 273.15;
    let design = |quantity: &str| plant::plant("naphtha-stripper/balikpapan", quantity);
    let day = |quantity: &str| plant::plant("naphtha-stripper/balikpapan-2016-11-02", quantity);
    let (fed, up) = (design("feed"), design("top"));
    let count = design("trays") as usize;
    Duty {
        feed_k: celsius("feed_supply"),
        warmed_k: celsius("feed_target"),
        inlet_k: celsius("charge_target"),
        outlet_k: celsius("effluent_supply"),
        bed_pa: (kaduna("pressure") * KG_CM2).min(RANGE_PA[1]),
        hydrogen_mol_kg: HYDROGEN / NORMAL_M3_MOL / kg_m3,
        trays: Trays {
            count,
            // The paper counts from the top.
            feed: count + 1 - design("feed_tray") as usize,
            top_pa: STRIPPER_PA,
            bottom_pa: STRIPPER_PA,
            condenser_pa: None,
        },
        efficiency: design("tray_efficiency") / 100.0,
        stripped_k: celsius("stripper_feed_target"),
        // What rises to the condenser and does not leave comes back.
        reflux: (up - (fed - design("bottom"))) / fed,
        vapor: day("top") / day("feed"),
        came_pa: dehexanizer().trays.bottom_pa,
    }
}

pub fn kernel(basis: &Basis, duty: Duty) -> Result<TreaterKernel<'_>, ModelError> {
    let lumps = LUMPS.iter().zip(0..);
    let parts = lumps.filter(|(lump, _)| **lump == Lump::Hydrogen || lump.atoms()[0] >= 4);
    let parts: Vec<_> = parts
        .map(|(lump, i)| (ComponentIx(i), straight_run(*lump)))
        .collect();
    let oils = Oils::new(&basis.layout, &parts)?;
    let books = Books::new(oils, joints::COOLED_K, &basis.weights, &basis.caloric);
    TreaterKernel::new(
        &basis.unit("card:ht:l2:naphtha-treater-and-stripper@1.0.0"),
        duty,
        books,
        H2,
    )
}

/// The naphtha of this hour and the hydrogen that the header has left.
pub fn feeds(whole: &Whole<'_>) -> [ProcessStream; 2] {
    let naphtha = whole.outlet("DEHEXANIZER", 0).clone();
    [naphtha, whole.rest.outlet("HEADER", 1).clone()]
}

/// Kilograms in a cubic metre of the naphtha of this hour.
pub fn kg_m3(basis: &Basis, whole: &Whole<'_>) -> f64 {
    let naphtha = whole.outlet("DEHEXANIZER", 0);
    1e3 * tonnes(basis, naphtha) / volume_m3(naphtha)
}

/// One hour of the unit: what it did, and its ledger.
pub struct Treated {
    pub duty: Duty,
    pub run: TreaterRun,
    /// The naphtha and the hydrogen that came.
    pub feeds: [ProcessStream; 2],
    pub ledger: FlowsheetResult,
}

/// The solver asks a unit only for what the ledger needs. This keeps the rest too.
struct Kept<'a> {
    kernel: TreaterKernel<'a>,
    run: Mutex<Option<TreaterRun>>,
}

impl UnitKernel for Kept<'_> {
    type Error = ModelError;

    fn spec(&self) -> &KernelSpec {
        self.kernel.spec()
    }

    fn evaluate(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<KernelOutput, ModelError> {
        let run = self
            .kernel
            .evaluate_with_report(layout, inputs, opening_holdup)?;
        let output = run.output.clone();
        *self.run.lock().expect("one thread asks") = Some(run);
        Ok(output)
    }
}

pub fn run(basis: &Basis, whole: &Whole<'_>) -> Result<Treated, RunError<ExampleError>> {
    run_as(basis, whole, duty(kg_m3(basis, whole)))
}

pub fn run_as(
    basis: &Basis,
    whole: &Whole<'_>,
    duty: Duty,
) -> Result<Treated, RunError<ExampleError>> {
    let map: fn(ModelError) -> ExampleError = ExampleError::Model;
    let unit = id(TREATER);
    let kernel = kernel(basis, duty.clone()).map_err(|error| RunError::Kernel {
        unit: unit.clone(),
        source: map(error),
    })?;
    let run = Mutex::new(None);
    let kept = MapError::new(Kept { kernel, run }, map);
    let feeds = feeds(whole);
    let ports = [0, 1].map(|index| port(TREATER, index));
    let comes = ports.into_iter().zip(feeds.clone()).collect();
    let kernels: Kernels<'_> = BTreeMap::from([(unit, &kept as _)]);
    let wiring = Wiring {
        links: &[],
        products: &PRODUCTS,
    };
    let nothing = refinery::nothing();
    let ledger = settle(basis, wiring, &kernels, &comes, &nothing, &Case::default())?;
    let run = kept.inner().run.lock().expect("one thread asks").take();
    let run = run.expect("a unit that the solver has asked");
    Ok(Treated {
        duty,
        run,
        feeds,
        ledger,
    })
}

impl Treated {
    /// The naphtha is the reformer's own, counted once more.
    pub fn comes(&self) -> [(&'static str, &ProcessStream); 1] {
        [("naphtha to be treated, a copy", &self.feeds[0])]
    }

    pub fn leaves(&self) -> [(&'static str, &ProcessStream); 3] {
        PRODUCTS.map(|(name, _, index)| (name, self.outlet(index)))
    }

    /// Heat into the unit, J.
    pub fn heat_j(&self) -> i128 {
        self.ledger.units[&id(TREATER)].heat_into_unit_j.into()
    }

    pub fn outlet(&self, index: usize) -> &ProcessStream {
        &self.ledger.units[&id(TREATER)].outlets[index]
    }
}

/// The report's line of this unit.
pub fn report(basis: &Basis, treated: &Treated) -> refinery::Line {
    let megawatts = |joules: f64| joules / 3600.0 / 1e6;
    let (run, settled) = (&treated.run, &treated.run.settled);
    let last = settled.kelvin.len() - 1;
    refinery::Line {
        unit: TREATER,
        model: "a printed unit's temperatures, an equation of state, a stripper with printed trays",
        level: 1,
        values: vec![
            ("naphtha_t_h", tonnes(basis, &treated.feeds[0])),
            ("stripper_vapor_t_h", tonnes(basis, treated.outlet(1))),
            ("hydrogen_dissolved_kmol_h", run.dissolved_mol / 1e3),
            ("feed_exchanger_mw", megawatts(run.exchanged.joule)),
            ("charge_heater_mw", megawatts(run.charge_j)),
            ("cooler_mw", megawatts(run.cooled_j)),
            ("bottoms_exchanger_mw", megawatts(run.warmed.joule)),
            ("stripper_reboiler_mw", megawatts(settled.reboiler_w)),
            ("stripper_condenser_mw", megawatts(settled.condenser_w)),
            ("stripper_top_c", settled.kelvin[0] - 273.15),
            ("stripper_bottom_c", settled.kelvin[last] - 273.15),
        ],
        seconds: 0.0,
    }
}
