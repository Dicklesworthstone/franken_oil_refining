//! Alkylation with one isobutane for each olefin, held against a printed balance, a pilot plant and the plan's own vector (BD-119).
//!
//! numbers: published (Jechura's slides of the Phillips process and of refinery optimization, Albright 1993, NASA CEA), from `tests/fixtures/plant/figures.tsv`

use forl_archetype::site::alkylation::{
    ALKYLATE, CARD, RECYCLE_T, basis, component, feed, kernel, molar, to_propane,
};
use forl_archetype::site::refinery::plant::plant;
use forl_archetype::site::refinery::{Basis, cards, kmol};
use forl_flowsheet::network::{FlowEnthalpyPort, ProcessStream, Rung, UnitKernel};
use forl_unitops::kind::UnitKind;
use forl_unitops::l0::L0Credit;

fn of(quantity: &str) -> f64 {
    plant("alkylation/phillips", quantity)
}

/// What leaves of a substance, over the three products that hold some.
fn out_of(substance: &str) -> f64 {
    let streams: &[&str] = match substance {
        "ethane" | "propane" => &["propane_yield"],
        "isobutane" => &["propane_yield", "butane_yield", "alkylate_yield"],
        "butane" | "pentanes" => &["butane_yield", "alkylate_yield"],
        other => panic!("{other}"),
    };
    let each = streams
        .iter()
        .map(|stream| of(&format!("{stream}_{substance}")));
    each.sum()
}

/// Tons of a substance with so many atoms of carbon and hydrogen.
fn tons(stream: &ProcessStream, name: &str, [carbon, hydrogen]: [f64; 2]) -> f64 {
    kmol(stream, component(name)) * molar(carbon, hydrogen) / 1e3
}

fn run(basis: &Basis) -> ([ProcessStream; 3], ProcessStream, f64) {
    let inlets = feed(basis, RECYCLE_T);
    let kernel = kernel(basis).unwrap();
    let run = kernel.evaluate_with_report(&basis.layout, &inlets, &[]);
    let run = run.unwrap();
    assert_eq!(run.products.credit, L0Credit::DecisionOnly);
    assert_eq!(run.products.rung, Rung::L0);
    let heat = run.output.heat_into_unit_j;
    let [out] = <[ProcessStream; 1]>::try_from(run.output.outlets).unwrap();
    (inlets, out, heat as f64)
}

fn alkylate(out: &ProcessStream) -> f64 {
    tons(out, ALKYLATE[0], [7.0, 16.0]) + tons(out, ALKYLATE[1], [8.0, 18.0])
}

/// Isobutane that came and did not leave again.
fn isobutane(inlets: &[ProcessStream; 3], out: &ProcessStream) -> f64 {
    let held = |stream| tons(stream, "isobutane", [4.0, 10.0]);
    inlets.iter().map(held).sum::<f64>() - held(out)
}

fn in_percent(found: f64, printed: f64) -> f64 {
    (found / printed - 1.0) * 100.0
}

/// The licensor's balance as it was printed: all that comes leaves.
#[test]
fn the_printed_balance_closes() {
    let sum = |names: &[&str]| names.iter().map(|name| of(name)).sum::<f64>();
    let substances = ["propane", "isobutane", "butane", "pentanes"];
    let both = |from: &str| {
        let names = substances.map(|name| format!("{from}_{name}"));
        names.iter().map(|name| of(name)).sum::<f64>()
    };
    let fed = both("olefins") + both("butanes");
    let fed = fed + sum(&["olefins_ethane", "olefins_propylene", "olefins_butenes"]);
    let leaves = ["ethane", "propane", "isobutane", "butane", "pentanes"].map(out_of);
    let made = leaves.iter().sum::<f64>() + sum(&["alkylate_yield_alkylate", "acid_oils"]);
    assert!((fed - of("total")).abs() < 1e-6, "{fed}");
    assert!((made - of("total")).abs() < 1e-6, "{made}");
}

/// Neither number was told to the unit.
#[test]
fn one_isobutane_for_each_olefin_foretells_the_isobutane_and_the_alkylate() {
    let basis = basis();
    let (inlets, out, _) = run(&basis);
    let printed = of("olefins_isobutane") + of("butanes_isobutane") - out_of("isobutane");
    let alkylate_printed = of("alkylate_yield_alkylate");
    let (used, made) = (isobutane(&inlets, &out), alkylate(&out));
    let [used_off, made_off] = [
        in_percent(used, printed),
        in_percent(made, alkylate_printed),
    ];
    println!("verdict isobutane: {used:.2} foretold, {printed:.2} printed, {used_off:+.2} %");
    println!(
        "verdict alkylate: {made:.2} foretold, {alkylate_printed:.2} printed, {made_off:+.2} %"
    );
    // Worked out a second time by hand, in moles.
    assert!((used - 205.62).abs() < 0.01 && (printed - 201.63).abs() < 1e-6);
    assert!((made - 394.71).abs() < 0.01);
    // What only passes through comes out as it came, and the propane is the balance's.
    for (name, atoms, printed) in [
        ("ethane", [2.0, 6.0], out_of("ethane")),
        ("propane", [3.0, 8.0], out_of("propane")),
        ("butane", [4.0, 10.0], out_of("butane")),
        ("pentane", [5.0, 12.0], out_of("pentanes")),
    ] {
        assert!((tons(&out, name, atoms) - printed).abs() < 0.01, "{name}");
    }
    assert!((to_propane() - 0.0476).abs() < 1e-4);
    for olefin in ["propylene", "isobutene", "cis-2-butene", "trans-2-butene"] {
        assert!(kmol(&out, component(olefin)) < 1e-3, "{olefin}");
    }
}

/// Albright's pilot plant, with sulfuric acid: 201 to 220 kg of alkylate and 101 to 120 kg of isobutane for 100 kg of olefins, whatever the olefin.
#[test]
fn a_pilot_plant_lies_around_both_numbers() {
    let basis = basis();
    let (inlets, out, _) = run(&basis);
    let olefins = (of("olefins_propylene") + of("olefins_butenes")) / 100.0;
    let (used, made) = (isobutane(&inlets, &out), alkylate(&out));
    let (used, made) = (used / olefins, made / olefins);
    println!("verdict pilot plant: {made:.1} kg of alkylate, {used:.1} kg of isobutane for 100 kg");
    let within = |quantity: &str, value: f64| {
        let of = |end: &str| plant("alkylation/albright", &format!("{quantity}_{end}"));
        assert!((of("least")..=of("most")).contains(&value), "{quantity}");
    };
    within("alkylate", made);
    within("isobutane", used);
}

/// The plan's vector comes from a slide that does not say what it counts. As weights a sixth of the feed would be gone.
#[test]
fn the_plans_vector_counts_volumes() {
    let of = |quantity: &str| plant("alkylation/jechura", quantity);
    let taken = ["butylene", "isobutane"];
    let made = ["butane", "pentane", "alkylate", "bottoms", "tar"];
    let sum = |names: &[&str], weigh: &dyn Fn(&str) -> f64| -> f64 {
        names.iter().map(|name| of(name) * weigh(name)).sum()
    };
    let weights = in_percent(sum(&made, &|_| 1.0), sum(&taken, &|_| 1.0));
    println!("verdict basis: as weights {weights:+.1} %");
    assert!((weights + 16.6).abs() < 0.05);
    // Liquids at 60 °F. The alkylate's is Phillips's, and the others' are wide guesses: no choice among them makes up for a sixth.
    for (butylene, bottoms, tar) in [(0.58, 0.72, 0.9), (0.60, 0.77, 1.0), (0.63, 0.85, 1.1)] {
        let density = |name: &str| match name {
            "butylene" => butylene,
            "isobutane" => 0.562_27,
            "butane" => 0.583_62,
            "pentane" => 0.630_51,
            "alkylate" => plant("alkylation/phillips", "alkylate_gravity"),
            "bottoms" => bottoms,
            "tar" => tar,
            other => panic!("{other}"),
        };
        let volumes = in_percent(sum(&made, &density), sum(&taken, &density));
        println!("verdict basis: as volumes {volumes:+.1} %, butylene at {butylene}");
        assert!(volumes.abs() < 2.0, "{volumes}");
    }
}

#[test]
fn no_atom_and_no_joule_is_lost() {
    let basis = basis();
    let (inlets, out, heat) = run(&basis);
    let atoms = |stream: &ProcessStream| {
        let held = stream.inventory.elements(&basis.layout).unwrap();
        [held.atoms_nmol[1], held.atoms_nmol[6]]
    };
    let fed = [0, 1].map(|at| inlets.iter().map(|one| atoms(one)[at]).sum::<i128>());
    assert_eq!(fed, atoms(&out));
    let reference = basis.caloric.reference();
    let joules = |stream: &ProcessStream| stream.flow_enthalpy_on(reference).unwrap();
    assert_eq!(
        inlets.iter().map(joules).sum::<i64>() + heat as i64,
        joules(&out)
    );
    let olefins: f64 = ["propylene", "isobutene", "cis-2-butene", "trans-2-butene"]
        .iter()
        .map(|name| kmol(&inlets[0], component(name)))
        .sum();
    let each = heat / olefins / 1e6;
    println!("verdict heat: {each:.1} kJ for a mole of olefin, as gases");
    // By hand from the heats of formation at 298 K: 77.2 for the three butenes, 79.6 for propylene and 78.7 for what becomes propane.
    assert!((each + 77.5).abs() < 0.3, "{each}");
}

/// The printed feed holds 0.2 % less isobutane than one for each olefin takes. A plant has the loop for that, and the unit says so if it is missing.
#[test]
fn the_printed_feed_alone_falls_short() {
    let basis = basis();
    let unit = kernel(&basis).unwrap();
    let inlets = feed(&basis, 0.0);
    let held = isobutane(&inlets, &inlets[2]);
    assert!((held - 205.29).abs() < 1e-3, "{held}");
    let refused = unit.evaluate_with_report(&basis.layout, &inlets, &[]);
    let refused = refused.expect_err("too little isobutane");
    assert_eq!(refused.refusal_code(), Some(105), "{refused:?}");
    // A little of the loop mends it.
    let run = unit.evaluate_with_report(&basis.layout, &feed(&basis, 0.34), &[]);
    assert!(run.is_ok());
}

#[test]
fn without_isobutane_nothing_is_made() {
    let basis = basis();
    let inlets = feed(&basis, 0.0);
    let bare = forl_flowsheet::network::StreamInventory::new(&basis.layout, [], []).unwrap();
    let phase = forl_flowsheet::network::caloric::CaloricPhase::Vapor;
    let kernel = kernel(&basis).unwrap();
    let rows = inlets[0].inventory.rows().iter();
    let rows = rows.map(|(ix, amount)| (*ix, *amount));
    let rows = rows.filter(|row| row.0 != component("isobutane"));
    let dry = forl_flowsheet::network::StreamInventory::new(&basis.layout, rows, []).unwrap();
    let inlets = [dry, bare.clone(), bare];
    let inlets = inlets.map(|inventory| basis.stream(inventory, 310.0, 1e5, phase));
    let refused = kernel.evaluate_with_report(&basis.layout, &inlets, &[]);
    let refused = refused.expect_err("no isobutane, no alkylate");
    // forl-balance's own word, passed on.
    assert_eq!(refused.refusal_code(), Some(105), "{refused:?}");
    assert_eq!(refused.subcase(), Some("extent_drives_species_negative"));
    assert_eq!(refused.raised_by(), "forl-balance");
}

#[test]
fn the_card_says_what_it_rests_on() {
    let card = cards().get(CARD).unwrap();
    assert_eq!(card.kind(), UnitKind::Alky);
    assert_eq!(card.row().reactions.len(), 5);
    let basis = basis();
    let kernel = kernel(&basis).unwrap();
    assert_eq!(kernel.spec().card.unit_card().id.as_str(), CARD);
    assert_eq!(kernel.spec().rung, Rung::L0);
}
