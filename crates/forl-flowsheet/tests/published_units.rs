//! RC-33.12: `examples/published_refinery.rs`, whose reactors and amine columns run on published models.
//!
//! Each unit is solved once more by calling its model directly with numbers read off the streams, and must give what the network
//! gave. The heat capacity of the sour gas and the loadings of the solvent are worked out here a second time.

#[allow(dead_code)]
#[path = "../examples/published_refinery.rs"]
mod refinery;

use forl_flowsheet::RunError;
use forl_flowsheet::network::{ComponentIx, KernelOutput, ProcessStream, StreamInventory};
use forl_thermo_bridge::gas::GasData;
use forl_thermo_bridge::naphtha::{LUMPS, vapor};
use forl_thermo_bridge::records::hydrogen_sulfide;
use forl_unitops::amine::contactor::{LeanSolvent, SourGas};
use forl_unitops::amine::equilibrium::{Amine, Loading, Solvent};
use forl_unitops::amine::stripper::RichSolvent;
use forl_unitops::hydrotreater::HydrotreaterConditions;
use forl_unitops::hydrotreater::bed::AdiabaticBed;
use refinery::{
    Basis, CO2, Case, DIESEL, ExampleError, H2, H2S, HYDROGEN_PER_SULFUR, LINKS, MDEA, N2, Outcome,
    PRODUCTS, REFORMING, Units, WATER, absorber_operation, amine_system, bed_operation, gas_kmol,
    hds_kinetics, joints, kmol, plant::plant, reformer_train, reforming_tubes,
    regenerator_operation, report, run,
};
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
        kinetics: hds_kinetics(),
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
fn the_report_names_the_seven_published_units() {
    let (basis, outcome) = settled();
    let lines = report(basis, &Units::new(basis), outcome);
    let units: Vec<_> = lines.iter().map(|line| (line.unit, line.level)).collect();
    assert_eq!(
        units,
        [
            ("REFORMER", 3),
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
