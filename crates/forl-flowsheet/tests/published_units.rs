//! RC-33.12: `examples/published_refinery.rs`, whose reactors and amine columns run on published models.
//!
//! Each unit is solved once more by calling its model directly with numbers read off the streams, and must give what the network
//! gave. The heat capacity of the sour gas and the loadings of the solvent are worked out here a second time.

#[path = "light_column/mod.rs"]
mod light_column;
#[allow(dead_code)]
#[path = "../examples/published_refinery.rs"]
mod refinery;
#[path = "reformer_products/mod.rs"]
mod reformer_products;

use forl_flowsheet::RunError;
use forl_flowsheet::drum::kernel::DrumKernel;
use forl_flowsheet::drum::{Drum, Stream};
use forl_flowsheet::light_column::kernel::{ColumnKernel, Cut, Duty, Feed};
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::hydrocarbons::{Hydrocarbons, Side};
use forl_flowsheet::network::{
    ComponentIx, FlowEnthalpyPort, KernelOutput, ProcessStream, StreamInventory, UnitKernel,
};
use forl_flowsheet::oils::{Books, Oils};
use forl_thermo_bridge::gas::GasData;
use forl_thermo_bridge::naphtha::{LUMPS, Lump, vapor};
use forl_thermo_bridge::records::hydrogen_sulfide;
use forl_unitops::amine::contactor::{LeanSolvent, SourGas};
use forl_unitops::amine::equilibrium::{Amine, Loading, Solvent};
use forl_unitops::amine::stripper::RichSolvent;
use forl_unitops::hydrotreater::HydrotreaterConditions;
use forl_unitops::hydrotreater::bed::AdiabaticBed;
use forl_unitops::reformer::train::{index as index_of, molar_mass};
use refinery::{
    BRANCHED, Basis, CO2, Case, DIESEL, ExampleError, H2, H2S, HYDROGEN_PER_SULFUR, LINKS, MDEA,
    N2, Outcome, PRODUCTS, REFORMING, Units, WATER, absorber_operation, amine_system,
    bed_operation, gas_kmol, hds_kinetics, joints, kmol, naphtha,
    plant::{self, plant},
    recycle_gas, reformer_columns, reformer_drums, reformer_train, reforming_tubes,
    regenerator_operation, report, run, substances,
};
use reformer_products::GASES;
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// The refinery of the example, solved once for all tests.
fn settled() -> &'static (Basis, Outcome) {
    static SETTLED: OnceLock<(Basis, Outcome)> = OnceLock::new();
    SETTLED.get_or_init(|| {
        let basis = Basis::new();
        let outcome = run(&basis, &Units::new(&basis), &Case::default()).unwrap();
        (basis, outcome)
    })
}

/// Kilomoles an hour: two answers, and the largest gap that is allowed between them.
fn same(what: &str, network: f64, alone: f64, allowed: f64) {
    println!("{what}: {network} in the network, {alone} alone");
    assert!((network - alone).abs() <= allowed, "{what}");
}

fn elements<'a>(basis: &Basis, streams: impl IntoIterator<Item = &'a ProcessStream>) -> Vec<i128> {
    let mut total = Vec::new();
    for stream in streams {
        let found = stream.inventory.elements(&basis.layout).unwrap();
        total.resize(found.atoms_nmol.len(), 0);
        for (sum, atoms) in total.iter_mut().zip(found.atoms_nmol) {
            *sum += atoms;
        }
    }
    total
}

#[test]
fn every_element_and_every_joule_is_accounted_for() {
    let (basis, outcome) = settled();
    let came = elements(basis, outcome.feeds.values());
    let left = elements(
        basis,
        PRODUCTS.map(|(_, unit, index)| outcome.outlet(unit, index)),
    );
    assert_eq!(came, left);
    let present = came.iter().filter(|&&atoms| atoms > 0).count();
    assert_eq!(present, 5, "hydrogen, carbon, nitrogen, oxygen and sulfur");
    let receipt = &outcome.result.receipt;
    println!("{} passes, {} back", receipt.passes, receipt.retreats);
    assert_eq!(receipt.energy.residual_j, 0);
    assert_eq!(outcome.fire.receipt.energy.residual_j, 0);
    assert_eq!(outcome.columns.receipt.energy.residual_j, 0);

    // What goes round comes back as it left, to the micromole.
    for (from, index, to, inlet, _) in LINKS.into_iter().filter(|link| link.4) {
        let returned = outcome.outlet(from, index);
        assert_eq!(&outcome.inlets(to)[inlet], returned, "{from} to {to}");
    }
    let amine = kmol(&outcome.inlets("REGENERATOR")[0], MDEA);
    assert_eq!(amine, kmol(outcome.outlet("REGENERATOR", 0), MDEA));
    assert!(amine > 100.0);
}

#[test]
fn a_reactor_does_in_the_network_what_its_model_does_alone() {
    let (basis, outcome) = settled();
    let units = Units::new(basis);
    // Three micromoles: the species that the atoms fix gather the rounding of the others.
    let grain = 3e-9;

    let feed = &outcome.inlets("REFORMER")[0];
    let flows = std::array::from_fn(|i| kmol(feed, ComponentIx(i as u32)));
    let beds = reformer_train().beds(&flows).unwrap();
    let last = beds.last().unwrap();
    for (i, lump) in LUMPS.into_iter().enumerate() {
        let network = kmol(outcome.outlet("REFORMER", 0), ComponentIx(i as u32));
        // The key species of this unit gather the rounding of 19 others, each with up to 21 atoms of hydrogen.
        let allowed = if i < 2 { 100.0 * grain } else { grain };
        same(
            &format!("reformer, {lump:?}"),
            network,
            last.flows[i],
            allowed,
        );
    }
    let run = units.reformer.inner();
    let run = run
        .evaluate_with_report(&basis.layout, &outcome.inlets("REFORMER"), &[])
        .unwrap();
    assert_eq!(run.outlet.kelvin, last.kelvin);

    let feed = &outcome.inlets("SMR")[0];
    let tubes = reforming_tubes();
    let stations = tubes.stations(REFORMING.map(|ix| kmol(feed, ix))).unwrap();
    let last = stations.last().unwrap();
    for (i, ix) in REFORMING.into_iter().enumerate() {
        let network = kmol(outcome.outlet("SMR", 0), ix);
        same(
            &format!("steam reformer, {i}"),
            network,
            last.stream.kmol_h[i],
            grain,
        );
    }
    // The ledger prices the gas with the heat records, and the tubes add up what came through their walls.
    let ledger = outcome.result.units[&refinery::id("SMR")].heat_into_unit_j as f64 / 3600.0;
    println!(
        "steam reformer: {ledger:.0} W on the ledger, {:.0} W through the walls",
        last.heat_w
    );
    assert!((ledger / last.heat_w - 1.0).abs() < 2e-3);
}

/// Kilomoles an hour of the 21 lumps in a stream.
fn lumps(stream: &ProcessStream) -> [f64; 21] {
    std::array::from_fn(|i| kmol(stream, ComponentIx(i as u32)))
}

/// Tonnes an hour.
fn tonnes(basis: &Basis, stream: &ProcessStream) -> f64 {
    basis
        .weights
        .mass_fg(&stream.inventory.elements(&basis.layout).unwrap())
        .unwrap() as f64
        / 1e21
}

/// Each drum once more by `Drum::part`, with the substances put together here. The heats are the equation's alone: the records' heats of formation leave
/// with the same molecules that brought them.
#[test]
fn the_drums_do_in_the_network_what_they_do_alone() {
    let (basis, outcome) = settled();
    let parts = LUMPS.map(substances);
    let names: Vec<_> = parts.iter().flatten().map(|part| part.0).collect();
    let oils = Hydrocarbons::new(&names).unwrap();
    let apart = |flows: [f64; 21]| -> Vec<f64> {
        let each = parts.iter().zip(flows);
        let each = each.flat_map(|(part, flow)| {
            let all: f64 = part.iter().map(|p| p.1).sum();
            part.iter().map(move |p| flow / 3.6 * p.1 / all)
        });
        each.collect()
    };
    let together = |mol_s: &[f64]| -> Vec<f64> {
        let mut rest = mol_s.iter();
        let sums = parts
            .iter()
            .map(|part| rest.by_ref().take(part.len()).sum::<f64>() * 3.6);
        sums.collect()
    };
    // As the network prices what comes in: the equation's heat of the same molecules in the phase that brought them, W.
    let priced = |stream: &ProcessStream, drum: Drum, liquid: bool| {
        let mol_s = apart(lumps(stream));
        let side = if liquid { Side::Liquid } else { Side::Vapor };
        let phase = oils.phase(drum.kelvin, drum.pascal, &mol_s, side).unwrap();
        mol_s.iter().sum::<f64>() * phase.j_mol
    };
    let [separator, first, second] = reformer_drums();
    for (unit, drum, came) in [
        ("REFSEP", separator, vec![]),
        ("RECONTACT1", first, vec![(separator, false)]),
        (
            "RECONTACT2",
            second,
            vec![(first, false), (separator, true)],
        ),
    ] {
        let inlets = outcome.inlets(unit);
        let mut feed = [0.0; 21];
        for inlet in &inlets {
            for (sum, flow) in feed.iter_mut().zip(lumps(inlet)) {
                *sum += flow;
            }
        }
        let feed = Stream {
            mol_s: apart(feed),
            w: 0.0,
        };
        let parted = drum.part(&oils, &[&feed]).unwrap();
        for (index, alone) in [(0, &parted.liquid), (1, &parted.gas)] {
            let network = lumps(outcome.outlet(unit, index));
            for (lump, (network, alone)) in LUMPS
                .iter()
                .zip(network.into_iter().zip(together(&alone.mol_s)))
            {
                // The gas is counted in whole micromoles.
                same(&format!("{unit}.{index}, {lump:?}"), network, alone, 2e-9);
            }
        }
        // The heat of the reactors' outlet is the records' business. Behind the first drum it is the equation's at both ends.
        if !came.is_empty() {
            let before: f64 = came
                .iter()
                .zip(&inlets)
                .map(|(&(drum, liquid), inlet)| priced(inlet, drum, liquid))
                .sum();
            let alone = parted.gas.w + parted.liquid.w - before;
            let network = outcome.unit(unit).heat_into_unit_j as f64 / 3600.0;
            // Between two drums the shares of isomers go back to those of the whole plant, and the ledger prices both sides alike. So a hundredth.
            println!("{unit}: {network:.0} W on the ledger, {alone:.0} W by the equation");
            assert!((network / alone - 1.0).abs() < 1e-2);
        }
        let grain = tonnes(basis, outcome.outlet(unit, 0)) + tonnes(basis, outcome.outlet(unit, 1));
        let came: f64 = inlets.iter().map(|inlet| tonnes(basis, inlet)).sum();
        assert!((grain - came).abs() < 1e-9 * came, "{unit}");
    }
}

/// Every atom that comes leaves, the ledger's heat closes to the joule, and streams that a drum does not know are refused.
#[test]
fn a_drum_loses_nothing_and_refuses_what_it_does_not_know() {
    let (basis, outcome) = settled();
    let units = Units::new(basis);
    let reference = basis.caloric.reference();
    let joules = |streams: &[ProcessStream]| -> i128 {
        let each = streams
            .iter()
            .map(|s| s.enthalpy.flow_enthalpy_on(reference));
        each.map(|j| i128::from(j.unwrap())).sum()
    };
    for (unit, drum) in ["REFSEP", "RECONTACT1", "RECONTACT2"]
        .iter()
        .zip(&units.drums)
    {
        let inlets = outcome.inlets(unit);
        let out = drum.inner().evaluate(&basis.layout, &inlets, &[]).unwrap();
        assert_eq!(elements(basis, &inlets), elements(basis, &out.outlets));
        let heat = joules(&out.outlets) - joules(&inlets);
        assert_eq!(heat, i128::from(out.heat_into_unit_j), "{unit}");
    }

    let drum = units.drums[0].inner();
    let gas = |flows: &[(ComponentIx, f64)]| {
        let inventory = basis.molecules(flows.iter().copied());
        basis.stream(inventory, joints::COOLED_K, 1e6, CaloricPhase::Vapor)
    };
    let methane = ComponentIx(1);
    let code = |streams: &[ProcessStream]| {
        let found = drum.evaluate(&basis.layout, streams, &[]);
        found.map(|_| ()).map_err(|error| error.refusal_code())
    };
    assert_eq!(code(&[gas(&[(H2, 3.0), (methane, 1.0)])]), Ok(()));
    assert_eq!(code(&[gas(&[(H2, 3.0), (N2, 1e-3)])]), Err(Some(106)));
    assert_eq!(code(&[gas(&[])]), Err(Some(106)));
    // It was made for one stream.
    let one = gas(&[(H2, 3.0)]);
    assert!(
        drum.evaluate(&basis.layout, &[one.clone(), one], &[])
            .is_err()
    );

    let oils = |parts: &[(ComponentIx, Vec<(&str, f64)>)]| Oils::new(&basis.layout, parts);
    let refused =
        |parts: &[(ComponentIx, Vec<(&str, f64)>)]| oils(parts).unwrap_err().refusal_code();
    let (hydrogen, right) = (
        (H2, vec![("hydrogen", 1.0)]),
        (methane, vec![("methane", 2.0)]),
    );
    assert_eq!(refused(&[(methane, vec![("ethane", 1.0)])]), Some(902));
    assert_eq!(refused(&[(methane, vec![])]), Some(902));
    assert_eq!(refused(&[(methane, vec![("methane", 0.0)])]), Some(902));
    assert_eq!(refused(&[right.clone(), right.clone()]), Some(902));
    assert_eq!(refused(&[(DIESEL, vec![("n-decane", 1.0)])]), Some(106));
    let known = oils(&[hydrogen, right]).unwrap();
    let made = |inlets, pascal| {
        let state = Drum {
            kelvin: 300.0,
            pascal,
        };
        let (weights, caloric) = (&basis.weights, &basis.caloric);
        let books = Books::new(known.clone(), joints::COOLED_K, weights, caloric);
        let kernel = DrumKernel::new(&basis.card("a-drum:l1"), inlets, state, books);
        kernel.map(|_| ()).map_err(|error| error.refusal_code())
    };
    assert_eq!(made(2, 1e6), Ok(()));
    assert_eq!(made(0, 1e6), Err(Some(902)));
    assert_eq!(made(1, 7e6), Err(Some(106)));
}

/// How many of the molecules with four and five carbon atoms are branched in the plant's hydrogen-rich gas, vapor, LPG and reformate together.
#[test]
fn the_branched_shares_are_the_plants() {
    let made = &*reformer_products::PRODUCTS;
    let kg_mol = |name: &str| Hydrocarbons::new(&[name]).unwrap().kg_mol()[0];
    let rich: Vec<_> = GASES
        .iter()
        .map(|(key, name)| (*name, printed_gas("rich_gas", key)))
        .collect();
    let weight: f64 = rich.iter().map(|(name, share)| share * kg_mol(name)).sum();
    let mol_s = plant(PASHIKANTI, "rich_gas_rate") / 3.6 / weight;
    let of = |wanted: &str| -> f64 {
        let gas = rich.iter().filter(|(name, _)| *name == wanted);
        let gas: f64 = gas.map(|(_, share)| share * mol_s).sum();
        let at = made.names.iter().position(|name| *name == wanted).unwrap();
        gas + made.streams.iter().map(|stream| stream[at]).sum::<f64>()
    };
    for (stated, [straight, branched]) in BRANCHED
        .into_iter()
        .zip([["n-butane", "isobutane"], ["n-pentane", "isopentane"]])
    {
        let share = of(branched) / (of(branched) + of(straight));
        assert!((share - stated).abs() < 5e-5, "{branched}: {share}");
    }
}

const PASHIKANTI: &str = "reformer/pashikanti";

/// A share that the plant's analysis prints, and zero where it has no line.
fn printed_gas(stream: &str, key: &str) -> f64 {
    let name = format!("{stream}_{key}");
    let mut found = refinery::plant::figures().into_iter();
    let found = found.find(|f| f.case == PASHIKANTI && f.quantity == name);
    found.map_or(0.0, |f| f.value())
}

/// Percent of hydrogen, methane, ethane, propane, butanes, and pentanes, which hold everything heavier too, in a gas of FORL's and in the plant's.
fn groups(flows: &[f64; 21], heavier: bool) -> [f64; 6] {
    let mut groups: [f64; 6] = std::array::from_fn(|i| flows[i]);
    if heavier {
        groups[5] = flows[5..].iter().sum();
    }
    let all: f64 = groups.iter().sum();
    groups.map(|flow| 100.0 * flow / all)
}

fn printed_groups(stream: &str) -> [f64; 6] {
    let mut groups = [0.0; 6];
    for (key, name) in GASES {
        let group = match name {
            "hydrogen" => 0,
            "methane" => 1,
            "ethane" => 2,
            "propane" => 3,
            "isobutane" | "n-butane" => 4,
            _ => 5,
        };
        groups[group] += printed_gas(stream, key);
    }
    let all: f64 = groups.iter().sum();
    groups.map(|share| 100.0 * share / all)
}

/// Moles in the wrong place among 100.
fn misplaced(here: [f64; 6], there: [f64; 6]) -> f64 {
    here.iter()
        .zip(there)
        .map(|(a, b)| (a - b).abs())
        .sum::<f64>()
        / 2.0
}

/// The reformer as it stood in this refinery until RC-33.46: a separator that sends everything up to butane into the gas and the rest into the liquid. What
/// the reactors get and what leaves them.
fn behind_a_perfect_separator() -> [[f64; 21]; 2] {
    let train = reformer_train();
    let fresh = naphtha();
    let printed = recycle_gas(&fresh);
    let through = |back: &[f64; 21]| {
        let feed: [f64; 21] = std::array::from_fn(|i| fresh[i] + back[i]);
        let beds = train.beds(&feed).unwrap();
        (feed, beds.last().unwrap().flows)
    };
    let share = printed[0] / through(&printed).1[0];
    let mut back = printed;
    for _ in 0..500 {
        let (feed, made) = through(&back);
        let next = std::array::from_fn(|i| if i < 5 { share * made[i] } else { 0.0 });
        let moves = |i: usize| (next[i] - back[i]).abs();
        if (0..21).map(moves).fold(0.0, f64::max) < 1e-6 {
            return [feed, made];
        }
        back = next;
    }
    panic!("the loop does not settle")
}

/// The rule of RC-33.46, written before any drum was calculated with the outlet of this reformer: from the naphtha alone, two gases within 2.0 mol in 100
/// and the liquid within 5% of the plant's, and the perfect separator beaten in both gases.
#[test]
fn the_gases_from_the_naphtha_alone_against_the_plants() {
    let (basis, outcome) = settled();
    let [fed, made] = behind_a_perfect_separator();
    let perfect: [f64; 21] = std::array::from_fn(|i| if i < 5 { made[i] } else { 0.0 });
    let (mut held, mut scored) = (Vec::new(), Vec::new());
    for (printed, stream) in [
        ("recycle", outcome.outlet("REFSPLIT", 0)),
        ("rich_gas", outcome.outlet("RECONTACT2", 1)),
    ] {
        let there = printed_groups(printed);
        let gas = lumps(stream);
        println!("verdict {printed}_forl {:.4?}", groups(&gas, true));
        println!("verdict {printed}_perfect {:.4?}", groups(&perfect, true));
        println!("verdict {printed}_printed {there:.4?}");
        let own = misplaced(groups(&gas, true), there);
        let rival = misplaced(groups(&perfect, true), there);
        let alone = misplaced(groups(&gas, false), there);
        println!("verdict {printed}_mol_in_100 {own:.4}");
        println!("verdict {printed}_perfect_mol_in_100 {rival:.4}");
        println!("verdict {printed}_pentanes_alone_mol_in_100 {alone:.4}");
        held.extend([own <= 2.0, own < rival]);
        scored.extend([own, rival, alone]);
    }
    let rates = ["vapor_rate", "lpg_rate", "reformate_rate"];
    let there: f64 = rates.iter().map(|rate| plant(PASHIKANTI, rate)).sum();
    let liquid = tonnes(basis, outcome.outlet("REFOIL", 0));
    println!("verdict liquid_t_h {liquid:.4} {there:.4}");
    held.push((liquid / there - 1.0).abs() <= 0.05);
    scored.push(liquid);
    // The numbers that docs/twin.md states. With the pentanes counted alone the recycle gas would have missed the 2.0.
    let stated = [1.5041, 2.1661, 2.2658, 0.4567, 7.4208, 0.5245, 165.6129];
    for (here, stated) in scored.iter().zip(stated) {
        assert!((here - stated).abs() < 1e-3, "{here} {stated}");
    }

    // Beside the rule: what the recycle gas's new load does to the reactors.
    let feed = lumps(&outcome.inlets("REFORMER")[0]);
    let train = reformer_train();
    let [now, before] = [&feed, &fed].map(|feed| train.beds(feed).unwrap());
    for (i, (now, before)) in (1..).zip(now.iter().zip(&before)) {
        let warmer = now.kelvin - before.kelvin;
        println!("verdict bed_{i}_k {:.4} {warmer:+.4}", now.kelvin);
    }
    let gained = now.last().unwrap().flows[0] - feed[0];
    println!(
        "verdict hydrogen_made_kmol_h {gained:.3} {:.3}",
        made[0] - fed[0]
    );
    for unit in ["REFSEP", "RECONTACT1", "RECONTACT2"] {
        let megawatts = outcome.unit(unit).heat_into_unit_j as f64 / 3.6e9;
        println!("verdict {unit}_mw {megawatts:.4}");
    }
    println!("verdict held {held:?}");
    assert_eq!(held, [true; 5]);
}

/// Percent of hydrogen with methane, ethane, propane, butanes, and pentanes with everything heavier.
fn five(groups: [f64; 6]) -> [f64; 6] {
    let [hydrogen, methane, rest @ ..] = groups;
    let [ethane, propane, butanes, pentanes] = rest;
    [hydrogen + methane, ethane, propane, butanes, pentanes, 0.0]
}

/// The rule of RC-33.47, written before either column was calculated with the liquid of this network: vapor and LPG together within 10% of the plant's
/// weight, the reformate within 3%, LPG and vapor each within 5.0 mol in 100, and the rival without a column beaten in both. All four counts fail.
#[test]
fn the_products_from_the_naphtha_alone_miss_the_plants() {
    let (basis, outcome) = settled();
    let rate = |name: &str| plant(PASHIKANTI, name);
    let [bottoms, lpg, vapor] = [0, 1, 2].map(|i| outcome.outlet("STABILIZER", i));
    let (mut held, mut scored) = (Vec::new(), Vec::new());
    for (name, here, there, allowed) in [
        (
            "overhead",
            tonnes(basis, vapor) + tonnes(basis, lpg),
            rate("vapor_rate") + rate("lpg_rate"),
            0.10,
        ),
        (
            "reformate",
            tonnes(basis, bottoms),
            rate("reformate_rate"),
            0.03,
        ),
    ] {
        let off = here / there - 1.0;
        println!("verdict {name}_t_h {here:.4} {there:.4} {off:+.4}");
        held.push(off.abs() <= allowed);
        scored.push(here);
    }

    // Without a column, everything up to pentane goes overhead, and both products have the same shares.
    let mut light = lumps(outcome.outlet("REFOIL", 0));
    for (flow, lump) in light.iter_mut().zip(LUMPS) {
        if !matches!(lump, Lump::Hydrogen | Lump::Paraffin(1..=5)) {
            *flow = 0.0;
        }
    }
    let rival = five(groups(&light, true));
    println!("verdict rival {rival:.4?}");
    for (name, stream) in [("lpg", lpg), ("vapor", vapor)] {
        let there = five(printed_groups(name));
        let here = five(groups(&lumps(stream), true));
        println!("verdict {name}_forl {here:.4?}");
        println!("verdict {name}_printed {there:.4?}");
        let (own, other) = (misplaced(here, there), misplaced(rival, there));
        println!("verdict {name}_mol_in_100 {own:.4}");
        println!("verdict {name}_rival_mol_in_100 {other:.4}");
        held.extend([own <= 5.0, own < other]);
        scored.extend([own, other]);
    }

    // Beside the rule.
    let hydrogen = 100.0 * kmol(vapor, H2) / gas_kmol(vapor);
    println!(
        "verdict hydrogen_in_vapor_percent {hydrogen:.3} {:.3}",
        printed_gas("vapor", "h2")
    );
    let units = Units::new(basis);
    for (unit, kernel, case) in [
        ("STABILIZER", &units.columns[0], "reformer/pashikanti-da301"),
        ("SPLITTER", &units.columns[1], "reformer/pashikanti-da302"),
    ] {
        let run = kernel.inner();
        let run = run
            .evaluate_with_report(&basis.layout, &outcome.inlets(unit), &[])
            .unwrap();
        let settled = &run.settled;
        let mut kelvin = vec![settled.overhead.kelvin];
        kelvin.extend(&settled.kelvin);
        let stages = |quantity: &str| quantity.starts_with("mark_") && quantity.ends_with("_stage");
        let figures = plant::figures().into_iter();
        for mark in figures.filter(|f| f.case == case && stages(f.quantity)) {
            let stage = mark.value();
            let above = stage.floor() as usize;
            let below = kelvin.get(above + 1).unwrap_or(&kelvin[above]);
            let here = kelvin[above] + (stage - stage.floor()) * (below - kelvin[above]) - 273.15;
            let printed = plant(case, &mark.quantity.replace("_stage", "_temperature"));
            println!(
                "verdict {unit}_{} {here:.2} {printed:.2} {:+.2}",
                mark.quantity,
                here - printed
            );
        }
        for (name, watts) in [
            ("condenser", settled.condenser_w),
            ("reboiler", settled.reboiler_w),
            ("warming", run.warming_j),
        ] {
            println!("verdict {unit}_{name}_mw {:.4}", watts / 3.6e9);
        }
    }
    for (name, index) in [("light", 1), ("heavy", 0)] {
        let stream = outcome.outlet("SPLITTER", index);
        let flows = lumps(stream);
        let grams = |lump: Lump| flows[index_of(lump)] * molar_mass(lump);
        let all: f64 = LUMPS.into_iter().map(grams).sum();
        let [benzene, toluene] = [6, 7].map(|n| 100.0 * grams(Lump::Aromatic(n)) / all);
        println!(
            "verdict {name}_reformate {:.4} t/h, benzene {benzene:.3}, toluene {toluene:.3} wt%",
            tonnes(basis, stream)
        );
    }
    println!("verdict held {held:?}");
    // The rule fails, and docs/twin.md says so with these numbers. Only the rival is beaten, in both products.
    assert_eq!(held, [false, false, false, true, false, true]);
    let stated = [19.7711, 145.8417, 6.6198, 17.6842, 12.6377, 33.9558];
    for (here, stated) in scored.iter().zip(stated) {
        assert!((here - stated).abs() < 1e-3, "{here} {stated}");
    }
}

/// Every atom that comes leaves, the ledger's heat closes to the joule, the products are the ones that were asked for, and what a column cannot do is refused.
#[test]
fn a_column_loses_nothing_and_refuses_what_it_cannot_do() {
    let (basis, outcome) = settled();
    let units = Units::new(basis);
    let layout = &basis.layout;
    let reference = basis.caloric.reference();
    let joules =
        |stream: &ProcessStream| i128::from(stream.enthalpy.flow_enthalpy_on(reference).unwrap());
    for (unit, column) in ["STABILIZER", "SPLITTER"].iter().zip(&units.columns) {
        let inlets = outcome.inlets(unit);
        let run = column.inner();
        let run = run.evaluate_with_report(layout, &inlets, &[]).unwrap();
        let out = &run.output;
        assert_eq!(out, outcome.unit(unit));
        assert_eq!(elements(basis, &inlets), elements(basis, &out.outlets));
        let heat: i128 = out.outlets.iter().map(joules).sum();
        let heat = heat - joules(&inlets[0]);
        assert_eq!(heat, i128::from(out.heat_into_unit_j), "{unit}");
        // Condenser, reboiler and the warming of the feed are all of it. Below that lies what the shares of isomers do between two units.
        let settled = &run.settled;
        let parts = settled.reboiler_w - settled.condenser_w + run.warming_j;
        println!("{unit}: {heat} J on the ledger, {parts:.0} J in its parts");
        assert!((heat as f64 - parts).abs() < 1e-6 * settled.condenser_w);

        let duty = column.inner().duty();
        let all: Vec<f64> = out.outlets.iter().map(|s| tonnes(basis, s)).collect();
        let overhead: f64 = all[1..].iter().sum();
        if let Some(vapor) = all.get(2) {
            same("vapor in the overhead", vapor / overhead, duty.vapor, 1e-7);
        }
        match &duty.cut {
            Cut::Leaves(_, share) => {
                let flows = lumps(&out.outlets[0]);
                let left = flows[index_of(Lump::Paraffin(5))] * molar_mass(Lump::Paraffin(5));
                same("pentane left", left / 1e3 / all[0], *share, 1e-7);
            }
            Cut::Overhead(share) => {
                same("overhead", overhead / (overhead + all[0]), *share, 1e-7);
            }
        }
        let moles: f64 = out.outlets[1..].iter().map(gas_kmol).sum();
        same(
            "reflux",
            settled.reflux_mol_s / 1e3 / moles,
            duty.reflux,
            1e-7,
        );
    }

    let known = LUMPS.map(substances);
    let known: Vec<_> = (0..).map(ComponentIx).zip(known).collect();
    let known = Oils::new(layout, &known).unwrap();
    let books = Books::new(known, joints::COOLED_K, &basis.weights, &basis.caloric);
    let [right, _] = reformer_columns();
    let made = |duty: Duty| ColumnKernel::new(&basis.card("a-column:l2"), duty, books.clone());
    let refused = |duty: Duty| made(duty).err().and_then(|error| error.refusal_code());
    let with = |change: &dyn Fn(&mut Duty)| {
        let mut duty = right.clone();
        change(&mut duty);
        duty
    };
    assert_eq!(refused(right.clone()), None);
    let wrong: [&dyn Fn(&mut Duty); 6] = [
        &|duty| duty.trays.feed = 0,
        &|duty| duty.reflux = 0.0,
        &|duty| duty.vapor = 1.0,
        &|duty| duty.cut = Cut::Overhead(0.0),
        &|duty| duty.cut = Cut::Leaves(vec![WATER], 0.01),
        &|duty| duty.feed = Feed::Boiling(vec![N2]),
    ];
    for (i, change) in wrong.into_iter().enumerate() {
        assert_eq!(refused(with(change)), Some(902), "{i}");
    }
    let inlets = outcome.inlets("STABILIZER");
    let answer = |duty: Duty, inlets: &[ProcessStream]| {
        let run = made(duty).unwrap().evaluate(layout, inlets, &[]);
        run.map(|_| ()).map_err(|error| error.refusal_code())
    };
    // No overhead leaves more heavy ends below than came.
    let none = with(&|duty| {
        duty.cut = Cut::Leaves(vec![ComponentIx(index_of(Lump::Aromatic(10)) as u32)], 0.9);
    });
    assert_eq!(answer(none, &inlets), Err(Some(107)));
    let gas = |flows: &[(ComponentIx, f64)]| {
        let inventory = basis.molecules(flows.iter().copied());
        basis.stream(inventory, joints::COOLED_K, 1e6, CaloricPhase::Vapor)
    };
    assert_eq!(answer(right.clone(), &[gas(&[])]), Err(Some(106)));
    assert_eq!(
        answer(right.clone(), &[gas(&[(H2, 1.0), (N2, 1.0)])]),
        Err(Some(106))
    );
}

#[test]
fn the_hydrotreater_does_in_the_network_what_its_bed_does_alone() {
    let (basis, outcome) = settled();
    let units = Units::new(basis);
    let inlets = outcome.inlets("HYDROTREATER");
    let run = units.hydrotreater.inner();
    let run = run
        .evaluate_with_report(&basis.layout, &inlets, &[])
        .unwrap();
    let o = bed_operation();
    let kilograms = |stream: &ProcessStream| {
        let mass = stream
            .inventory
            .cut_masses_fg(&basis.layout, &basis.weights);
        mass.unwrap()[&DIESEL] as f64 / 1e18
    };
    let sulfur = |stream: &ProcessStream| {
        elements(basis, [stream])[16] as f64 / 1e9 - 1e3 * kmol(stream, H2S)
    };
    let [oil, gas] = [&inlets[0], &inlets[1]];
    let ppmw = 1e6 * sulfur(oil) * 0.032_06 / kilograms(oil);
    let bed = AdiabaticBed {
        kinetics: hds_kinetics(units.site.oil_over_catalyst, units.site.sulfur_ppmw),
        warming_k: run.warming_k,
    };
    let inlet = HydrotreaterConditions {
        temperature_k: o.inlet_k,
        hydrogen_partial_pressure_pa: o.pressure_pa,
        lhsv_per_hour: kilograms(oil) / o.oil_kg_m3 / o.bed_m3,
        activity: o.activity,
    };
    let bottom = *bed.run(ppmw, inlet, o.steps).unwrap().last().unwrap();
    let left = sulfur(oil) * bottom.sulfur_ppmw / ppmw;
    let product = outcome.outlet("HYDROTREATER", 0);
    // Its card moves sulfur in billionths of what came.
    same(
        "hydrotreater, mol of sulfur left",
        sulfur(product),
        left,
        1e-8 * sulfur(oil),
    );
    let removed = kmol(product, H2S) - kmol(gas, H2S);
    let taken = kmol(gas, H2) - kmol(product, H2);
    same(
        "hydrotreater, hydrogen",
        taken,
        f64::from(HYDROGEN_PER_SULFUR) * removed,
        1e-8,
    );
    assert!((bottom.temperature_k - run.outlet_k).abs() < 1e-6);

    // The plant's bed went from 345 to 366.1 °C and left 1,868 ppm. This one's is two and a half kelvins short of that with
    // three moles of hydrogen for one of sulfur, and four kelvins over with four. The cooler bed leaves more sulfur.
    let bandar = |quantity: &str| plant("hydrotreater/bandar-abbas", quantity);
    let warmed = run.outlet_k - o.inlet_k;
    let plants = bandar("temperature_end") - bandar("inlet_temperature");
    let plants_left = 1e4 * bandar("sulfur_in") * bandar("sulfur_end") / bandar("sulfur_start");
    let product_ppmw = run.products.product_sulfur_ppmw;
    println!(
        "bed: {warmed:.2} K and {product_ppmw:.0} ppm, in the plant {plants:.2} K and {plants_left:.0} ppm"
    );
    assert!((0.85..0.92).contains(&(warmed / plants)));
    assert!((1.05..1.10).contains(&(product_ppmw / plants_left)));
}

/// Joules per mole and kelvin.
fn sour_gas_heat_capacity(gas: &ProcessStream, kelvin: f64) -> f64 {
    let data = GasData::gri30().unwrap();
    let mut total = 0.0;
    for (i, lump) in (0..).zip(LUMPS) {
        let record = vapor(&data, lump).unwrap();
        total += kmol(gas, ComponentIx(i)) * record.heat_capacity(kelvin).unwrap();
    }
    for (ix, record) in [
        (refinery::CO, data.record("CO").unwrap()),
        (CO2, data.record("CO2").unwrap()),
        (N2, data.record("N2").unwrap()),
        (H2S, hydrogen_sulfide()),
    ] {
        total += kmol(gas, ix) * record.heat_capacity(kelvin).unwrap();
    }
    total / gas_kmol(gas)
}

/// The solution that a stream holds, and kilograms of it an hour without its gases.
fn solution(stream: &ProcessStream) -> (Solvent, Loading, f64) {
    let kind = Amine::Methyldiethanolamine;
    let amine = kmol(stream, MDEA);
    let kilograms = amine * kind.kg_mol() * 1e3;
    let whole = kilograms + kmol(stream, WATER) * 18.015;
    let solvent = Solvent {
        amine: kind,
        mass_fraction: kilograms / whole,
        bound_acid: amine_system().bound_acid,
    };
    let loading = Loading {
        h2s: kmol(stream, H2S) / amine,
        co2: kmol(stream, CO2) / amine,
    };
    (solvent, loading, whole)
}

#[test]
fn the_amine_columns_do_in_the_network_what_they_do_alone() {
    let (basis, outcome) = settled();
    let units = Units::new(basis);
    let inlets = outcome.inlets("ABSORBER");
    let [sour, lean] = [&inlets[0], &inlets[1]];
    let o = absorber_operation();
    let per_second = 1e3 / 3600.0 / o.trains;
    let gas = SourGas {
        mol_s: gas_kmol(sour) * per_second,
        h2s: kmol(sour, H2S) / gas_kmol(sour),
        co2: kmol(sour, CO2) / gas_kmol(sour),
        temperature_k: joints::COOLED_K,
        pressure_pa: o.pressure_pa,
        heat_capacity_j_mol_k: sour_gas_heat_capacity(sour, joints::COOLED_K),
    };
    let (solvent, loading, kilograms) = solution(lean);
    let lean = LeanSolvent {
        solvent,
        loading,
        temperature_k: joints::LEAN_K,
        kg_s: kilograms / 3600.0 / o.trains,
    };
    let alone = o.contactor.absorb(&gas, &lean).unwrap();
    let treated = outcome.outlet("ABSORBER", 0);
    let passed = gas_kmol(sour) * (1.0 - gas.h2s - gas.co2) / (1.0 - alone.h2s - alone.co2);
    // A ten-millionth of the sulfide that passes through: the stream's temperature is only known to its joule.
    same(
        "treated gas, sulfide",
        kmol(treated, H2S),
        passed * alone.h2s,
        1e-7 * kmol(sour, H2S),
    );
    let rich = outcome.outlet("ABSORBER", 1);
    let (solvent, loading, kilograms) = solution(rich);
    same("rich solvent, mol/mol", loading.h2s, alone.rich.h2s, 1e-7);
    let run = units.absorber.inner();
    let run = run
        .evaluate_with_report(&basis.layout, &inlets, &[])
        .unwrap();
    println!(
        "absorber: {:.2} K, the ledger {:+.3} K off",
        alone.rich_k, run.rich_gap_k
    );
    assert!((run.absorption.rich_k - alone.rich_k).abs() < 1e-4 && run.rich_gap_k.abs() < 0.2);

    let o = regenerator_operation();
    let rich = RichSolvent {
        solvent,
        loading,
        temperature_k: o.feed_k,
    };
    let alone = o.stripper.regenerate(&rich, o.heat_j_kg).unwrap();
    let (_, loading, _) = solution(outcome.outlet("REGENERATOR", 0));
    same("lean solvent, mol/mol", loading.h2s, alone.lean.h2s, 1e-9);
    let run = units.regenerator.inner();
    let run = run
        .evaluate_with_report(&basis.layout, &outcome.inlets("REGENERATOR"), &[])
        .unwrap();
    let reboiler = run.evaluation.utilities.heating_j as f64;
    assert!((reboiler / (o.heat_j_kg * kilograms) - 1.0).abs() < 1e-6);
}

/// The gas plant's gas held 3% of carbon dioxide. The refinery's holds a few moles an hour that slip through the pressure-swing
/// unit. The columns must come to the same answer for none as for less and less.
#[test]
fn no_carbon_dioxide_is_the_limit_of_little() {
    let (basis, outcome) = settled();
    let units = Units::new(basis);
    let inlets = outcome.inlets("ABSORBER");
    assert!((1e-3..1e-1).contains(&kmol(&inlets[0], CO2)));
    let others = |stream: &ProcessStream| {
        let known = (0..DIESEL.0).map(ComponentIx).filter(|&ix| ix != CO2);
        basis.molecules(
            known
                .map(|ix| (ix, kmol(stream, ix)))
                .filter(|row| row.1 > 0.0),
        )
    };
    let absorber = units.absorber.inner();
    let lean = absorber
        .solvent_stream(&basis.layout, others(&inlets[1]), joints::LEAN_K)
        .unwrap();
    let clean = |kilomoles: f64| -> [f64; 3] {
        let dioxide = basis.molecules([(CO2, kilomoles)]);
        let mixed = [others(&inlets[0]), dioxide];
        let sour = StreamInventory::mix(&basis.layout, &mixed).unwrap();
        let sour = basis.stream(
            sour,
            joints::COOLED_K,
            1e6,
            forl_flowsheet::network::caloric::CaloricPhase::Vapor,
        );
        let solve = |out: KernelOutput| out.outlets;
        let gases = [sour, lean.clone()];
        let absorbed = absorber
            .evaluate_with_report(&basis.layout, &gases, &[])
            .unwrap();
        let absorbed = solve(absorbed.output);
        let regenerator = units.regenerator.inner();
        let regenerated = regenerator
            .evaluate_with_report(&basis.layout, &absorbed[1..], &[])
            .unwrap();
        let regenerated = solve(regenerated.evaluation.output);
        assert_eq!(kmol(&regenerated[1], CO2) > 0.0, kilomoles > 0.0);
        [
            kmol(&absorbed[0], H2S),
            kmol(&regenerated[0], H2S),
            kmol(&regenerated[1], H2S),
        ]
    };
    let none = clean(0.0);
    let mut before = f64::INFINITY;
    for kilomoles in [1.0, 0.1, 0.01] {
        let some = clean(kilomoles);
        let gap = |i: usize| (some[i] / none[i] - 1.0).abs();
        let most = gap(0).max(gap(1)).max(gap(2));
        println!("{kilomoles} kmol/h of carbon dioxide: {some:?}, {most:.2e} from none");
        assert!(most < before / 5.0);
        before = most;
    }
    assert!(before < 1e-3);
}

/// The answer does not come from any card of the caller's: what a model was not made for is refused, and by that unit.
#[test]
fn a_feed_that_a_model_was_not_made_for_is_refused_by_its_unit() {
    let (basis, _) = settled();
    let units = Units::new(basis);
    let usual = Case::default();
    let cases = [
        (
            "a tenth more diesel",
            "HYDROTREATER",
            106,
            Case {
                diesel: 1.1,
                ..usual
            },
        ),
        (
            "a tenth more sulfur",
            "HYDROTREATER",
            106,
            Case {
                sulfur: 1.1,
                ..usual
            },
        ),
        (
            "twice the natural gas",
            "SMR",
            106,
            Case {
                natural_gas: 2.0,
                ..usual
            },
        ),
        (
            "a third of the solvent",
            "ABSORBER",
            106,
            Case {
                solvent: 0.33,
                ..usual
            },
        ),
        (
            "a tenth of the naphtha",
            "REFORMER",
            110,
            Case {
                naphtha: 0.1,
                ..usual
            },
        ),
    ];
    let mut wrong = BTreeMap::new();
    for (name, expected, code, case) in cases {
        match run(basis, &units, &case) {
            Err(RunError::Kernel { unit, source }) => {
                println!(
                    "{name}: {} refuses {:?}: {source:?}",
                    unit.as_str(),
                    source.refusal_code()
                );
                let known = matches!(source, ExampleError::Model(_));
                if unit != refinery::id(expected) || !known || source.refusal_code() != Some(code) {
                    wrong.insert(name, format!("{} {source:?}", unit.as_str()));
                }
            }
            Err(error) => _ = wrong.insert(name, format!("{error:?}")),
            Ok(outcome) => {
                _ = wrong.insert(
                    name,
                    format!("settled in {}", outcome.result.receipt.passes),
                );
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn the_report_names_the_twelve_published_units() {
    let (basis, outcome) = settled();
    let lines = report(basis, &Units::new(basis), outcome);
    let units: Vec<_> = lines.iter().map(|line| (line.unit, line.level)).collect();
    assert_eq!(
        units,
        [
            ("REFORMER", 3),
            ("REFSEP", 1),
            ("RECONTACT1", 1),
            ("RECONTACT2", 1),
            ("STABILIZER", 2),
            ("SPLITTER", 2),
            ("SMR", 3),
            ("SHIFT", 2),
            ("FURNACE", 3),
            ("HYDROTREATER", 3),
            ("ABSORBER", 3),
            ("REGENERATOR", 3)
        ]
    );
    for line in &lines {
        assert!(
            line.values.iter().all(|(_, value)| value.is_finite()),
            "{}",
            line.unit
        );
    }
}
