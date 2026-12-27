//! The machines that move the gas of `crude_refinery.rs`, and the power that they need (`forl_flowsheet::gas_machines`, RC-33.74).
//!
//! FORL's units have always taken their gas at the pressure that they need, and nobody said who gives it. Eight machines do. No stream changes: a cooler
//! behind each machine brings the gas back to the temperature that it came with. The cracker's air alone keeps the heat of its blower.
//!
//! - **The blower** takes air of 20 °C up to the pressure of a real cracker's flue gas.
//! - **The rich gas** of cracker and coker passes two casings with a drum between them, as in the plant on which FORL's gas plant is set.
//! - **The reformer** sends its recycle gas around with one machine, and its net gas to both recontacting drums with two others.
//! - **The gas oils' hydrotreater** has a machine for its recycle, whose ratio of pressures is a copy of a machine in Oklahoma, and one for fresh hydrogen.
//!   The naphtha's hydrotreater has one for fresh hydrogen. What it does not use leaves for sale, so that no gas goes round there.
//!
//! None of the gases holds water or argon: FORL's air is nitrogen and oxygen. Fans, motors and generators are not here. The pumps are in `pumps/mod.rs`.
//!
//! numbers: published (tests/fixtures/plant)

use super::own_gas::HOUR_S;
use super::refinery::{
    self, Basis, CO, CO2, ExampleError, H2, H2S, N2, O2, joints, plant::plant, substances,
};
use super::{Whole, gas_plant, lump, naphtha_treater};
use forl_flowsheet::gas_machines::{Kind, Machine, Step};
use forl_flowsheet::heaters::AIR_K;
use forl_flowsheet::network::published::ModelError;
use forl_flowsheet::network::{ComponentIx, ProcessStream};
use forl_flowsheet::oils::Oils;
use forl_flowsheet::staged::ColumnError;
use forl_thermo_bridge::naphtha::{LUMPS, Lump};

/// numbers: exact
const ATMOSPHERE: f64 = 101_325.0;
/// The hydrogen header's, Pa, as `published_refinery.rs` has it. numbers: invented
const HEADER_PA: f64 = 2.8e6;

/// A machine with its gas of one hour.
pub struct Pushed {
    pub name: &'static str,
    pub machine: Machine,
    pub steps: Vec<Step>,
    /// The names of the gas's substances, and their shares.
    pub gas: Vec<(String, f64)>,
}

impl Pushed {
    pub fn watt(&self) -> f64 {
        self.steps.iter().map(|step| step.watt).sum()
    }

    pub fn ideal_w(&self) -> f64 {
        self.steps.iter().map(|step| step.ideal_w).sum()
    }

    pub fn cooled_w(&self) -> f64 {
        self.steps.iter().map(|step| step.cooled_w).sum()
    }
}

type Part = (ComponentIx, Vec<(&'static str, f64)>);

fn alone(ix: ComponentIx, name: &'static str) -> Part {
    (ix, vec![(name, 1.0)])
}

/// Hydrogen with the traces that a pressure-swing unit and a purge leave in it.
fn hydrogen() -> Vec<Part> {
    let light = (1..=4).map(Lump::Paraffin);
    let light = light.map(|paraffin| (lump(paraffin), substances(paraffin)));
    let others = [
        alone(H2, "hydrogen"),
        alone(CO, "carbon monoxide"),
        alone(CO2, "carbon dioxide"),
        alone(N2, "nitrogen"),
        alone(H2S, "hydrogen sulfide"),
    ];
    others.into_iter().chain(light).collect()
}

/// What each machine pushes, from where to where.
fn asked<'a>(
    whole: &'a Whole<'_>,
) -> Vec<(&'static str, Machine, Vec<Part>, Vec<&'a ProcessStream>)> {
    use Kind::{Pistons, Turbo};
    let rest = |unit, index| whole.rest.outlet(unit, index);
    let reformer = |step: &str| 1e3 * plant("reformer/pashikanti", &format!("{step}_pressure"));
    let [separator, first, second] =
        ["separator", "first_recontactor", "second_recontactor"].map(reformer);
    let bed = 1e3 * plant("reformer/pashikanti", "pressure_1");
    let drums = refinery::reformer_drums();
    let loop_pa = 1e6 * plant("hydrotreater/bandar-abbas", "pressure");
    let oklahoma = |end: &str| plant("compressor/oklahoma-730", &format!("{end}_pressure"));
    let loop_ratio = oklahoma("discharge") / oklahoma("suction");
    let blown = ATMOSPHERE + 1e5 * plant("cracker/trecate", "flue_gas_pressure");
    let rich = 1e6 * plant("compressor/sun-2023", "suction_pressure");
    let absorber = whole.front.gas_plant.inner().duty().absorber.pascal;
    let kaduna = naphtha_treater::KG_CM2 * naphtha_treater::kaduna("pressure");
    let lumps = || (0..).map(ComponentIx).zip(LUMPS.map(substances)).collect();
    let casings = Machine {
        steps: 2,
        drum_k: Some(joints::COOLED_K),
        ..Machine::new(Turbo, [rich, absorber], joints::COOLED_K)
    };
    let air = &whole.feeds[&refinery::port("CRACKER", 1)];
    let one = Machine::new;
    vec![
        (
            "air-blower",
            one(Turbo, [ATMOSPHERE, blown], AIR_K),
            vec![alone(N2, "nitrogen"), alone(O2, "oxygen")],
            vec![air],
        ),
        (
            "rich-gas",
            casings,
            gas_plant::gases(),
            vec![whole.outlet("CRACKER", 0), whole.outlet("COKER", 1)],
        ),
        (
            "reformer-recycle",
            one(Turbo, [separator, bed], drums[0].kelvin),
            lumps(),
            vec![rest("REFSPLIT", 0)],
        ),
        (
            "net-gas-1",
            one(Pistons, [separator, first], drums[0].kelvin),
            lumps(),
            vec![rest("REFSPLIT", 1)],
        ),
        (
            "net-gas-2",
            one(Pistons, [first, second], drums[1].kelvin),
            lumps(),
            vec![rest("RECONTACT1", 1)],
        ),
        (
            "gas-oil-recycle",
            one(Turbo, [loop_pa / loop_ratio, loop_pa], joints::LEAN_K),
            hydrogen(),
            vec![rest("PURGE", 0)],
        ),
        (
            "gas-oil-hydrogen",
            one(Pistons, [HEADER_PA, loop_pa], joints::COOLED_K),
            hydrogen(),
            vec![rest("HEADER", 0)],
        ),
        (
            "naphtha-hydrogen",
            one(Pistons, [HEADER_PA, kaduna], joints::COOLED_K),
            hydrogen(),
            vec![rest("HEADER", 1)],
        ),
    ]
}

pub fn refused(error: ColumnError) -> ModelError {
    match error {
        ColumnError::Gas(error) => ModelError::Gas(error),
        _ => ModelError::InvalidOperation,
    }
}

/// All machines in one hour.
pub fn run(basis: &Basis, whole: &Whole<'_>) -> Result<Vec<Pushed>, ExampleError> {
    let push = |(name, machine, parts, streams): (_, Machine, Vec<Part>, Vec<&ProcessStream>)| {
        let oils = Oils::with_oils(&basis.layout, &basis.weights, &parts, &[])?;
        let mut mol_s = vec![0.0; oils.substances().kg_mol().len()];
        for stream in streams {
            for (all, mol) in mol_s.iter_mut().zip(oils.moles(&stream.inventory)?) {
                *all += mol / HOUR_S;
            }
        }
        let all: f64 = mol_s.iter().sum();
        let names = oils.substances().names().map(str::to_owned);
        Ok(Pushed {
            name,
            machine,
            steps: machine.push(oils.substances(), &mol_s).map_err(refused)?,
            gas: names.zip(mol_s.iter().map(|n| n / all)).collect(),
        })
    };
    let each = asked(whole).into_iter().map(push);
    each.collect::<Result<_, ModelError>>()
        .map_err(ExampleError::Model)
}
