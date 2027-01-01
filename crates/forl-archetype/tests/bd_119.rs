//! The vectors of yields of plants that FORL has no model of (BD-119).

use forl_archetype::site::refinery::plant::{figures, plant};
use forl_archetype::site::refinery::{Basis, H2, cards};
use forl_archetype::site::vectors::{
    AMMONIA, CARDS, CUBIC_METERS, FRACTIONS, Parting, blower, hydrocracker, hydrocracker_basis,
    hydrocracker_day, hydrocracker_yields, hydrogen, oil, visbreaker,
};
use forl_balance::closure::StepMaterials;
use forl_flowsheet::network::{
    FlowEnthalpyPort, MaterialAmount, MolecularModel, ProcessStream, Rung, StreamInventory,
    UnitKernel,
};
use forl_flowsheet::yields::{Holds, YieldKernel, YieldRun, YieldVector};

const PLANT: &str = "hydrocracker/chang";

fn day(quantity: &str) -> f64 {
    plant(PLANT, quantity)
}

fn run(basis: &Basis) -> ([ProcessStream; 2], YieldRun) {
    let inlets = hydrocracker_day(basis);
    let kernel = hydrocracker(basis, day("feed_gravity")).unwrap();
    let run = kernel.evaluate_with_report(&basis.layout, &inlets, &[]);
    let run = run.unwrap();
    (inlets, run)
}

fn kilograms(basis: &Basis, stream: &ProcessStream) -> f64 {
    let held = stream.inventory.elements(&basis.layout).unwrap();
    basis.weights.mass_fg(&held).unwrap() as f64 / 1e18
}

/// Kilograms of hydrogen that 100 kg of the plant's oil took up.
fn measured() -> f64 {
    let kmol_h = day("hydrogen_consumption") * day("feed_volume") / CUBIC_METERS;
    kmol_h * 2.016 / day("feed") * 100.0
}

/// The yields by `scripts/plant/hydrocracker_reference.py`, which works them out from the same page in another order.
#[test]
fn the_vector_is_what_the_plant_made() {
    let vector = hydrocracker_yields();
    let lines: Vec<f64> = vector.modes["measured"]
        .conversions
        .values()
        .map(|line| line.base)
        .collect();
    let second = [
        0.261_62, 0.260_98, 1.128_78, 2.755_56, 1.327_00, 99.946_62, 99.930_42, 2.501_44,
        23.024_81, 35.697_56, 33.060_51,
    ];
    assert_eq!(lines.len(), second.len());
    for ((product, line), second) in vector.products.iter().zip(&lines).zip(second) {
        assert!((line - second).abs() < 2e-5, "{}: {line}", product.name);
    }
    let card = cards().get(CARDS[0]).unwrap();
    assert!(card.row().reactions.is_empty());
}

/// Nobody told the unit how much hydrogen the plant used.
#[test]
fn the_atoms_foretell_the_hydrogen() {
    let basis = hydrocracker_basis();
    let (inlets, run) = run(&basis);
    let off = (run.hydrogen / measured() - 1.0) * 100.0;
    println!(
        "verdict hydrogen: foretold {:.3} kg for 100 kg of oil, measured {:.3}, {off:+.1} %",
        run.hydrogen,
        measured()
    );
    assert!((measured() - 2.333).abs() < 1e-3, "{}", measured());
    // The second calculation has the same.
    assert!((off + 6.95).abs() < 0.05, "{off}");
    // The plant's own weights say the same without any law: its products weigh this much more than its oil.
    let heavier: f64 = run.made.iter().map(|one| one.told).sum::<f64>() - 100.0;
    println!("verdict weights: the products weigh {heavier:.3} kg more than 100 kg of oil");
    assert!((heavier - 2.237).abs() < 1e-3, "{heavier}");
    // So the vector and the atoms agree on every product.
    for one in &run.made {
        assert!(one.off().abs() < 0.15, "{one:?}");
    }
    // What is left of the gas leaves with the others.
    let came = kilograms(&basis, &inlets[1]);
    let MaterialAmount::Species { umol, .. } = run.output.outlets[0].inventory.rows()[&H2] else {
        panic!("hydrogen is a molecule");
    };
    let left = umol as f64 / 1e9 * 2.016;
    let taken = run.hydrogen / 100.0 * day("feed");
    assert!((came - left - taken).abs() < 1e-3, "{came} {left} {taken}");
}

/// The Bureau's law on cuts that somebody burned to measure their hydrogen. It was settled here which part of a sour oil the law means, after both answers for the
/// hydrocracker were known: 7 % below the plant for the part without sulfur and 19 % for the whole oil.
#[test]
fn the_law_of_hydrogen_holds_for_what_is_no_sulfur() {
    let all = figures();
    let of = |case: &str, quantity: &str| -> Option<f64> {
        let mut rows = all.iter();
        let found = rows.find(|row| row.case == case && row.quantity == quantity);
        found.and_then(|row| row.printed.parse().ok())
    };
    let mut squares = [0.0; 2];
    for crude in ["leona", "merey"] {
        for number in 4..=9 {
            let case = format!("crude/{crude}-{number}");
            let sulfur = of(&case, "sulfur").unwrap();
            let nitrogen = of(&case, "nitrogen").unwrap_or(0.0) / 1e4;
            let ratio = of(&case, "carbon_to_hydrogen").unwrap();
            let burned = (100.0 - sulfur - nitrogen) / (1.0 + ratio);
            let gravity = of(&case, "specific_gravity").unwrap();
            for (sum, law) in squares
                .iter_mut()
                .zip([hydrogen(gravity, sulfur), hydrogen(gravity, 0.0)])
            {
                *sum += (law - burned).powi(2) / 12.0;
            }
        }
    }
    let [part, whole] = squares.map(f64::sqrt);
    println!("verdict law: misses {part:.3} wt% without the sulfur, {whole:.3} for the whole oil");
    assert!((part - 0.149).abs() < 1e-3 && (whole - 0.225).abs() < 1e-3);
}

/// All atoms and joules, and the network's own replay of what reacts.
fn audit(basis: &Basis, kernel: &YieldKernel, inlets: &[ProcessStream], run: &YieldRun) {
    assert_eq!(kernel.spec().rung, Rung::L0);
    let out = &run.output.outlets;
    let atoms = |streams: &[ProcessStream]| {
        let mut all = [0_i128; 119];
        for stream in streams {
            let held = stream.inventory.elements(&basis.layout).unwrap();
            for (all, held) in all.iter_mut().zip(held.atoms_nmol) {
                *all += held;
            }
        }
        all
    };
    assert_eq!(atoms(inlets), atoms(out));
    let joules = |streams: &[ProcessStream]| -> i128 {
        let zero = basis.caloric.reference();
        let each = streams
            .iter()
            .map(|one| one.flow_enthalpy_on(zero).unwrap());
        each.map(i128::from).sum()
    };
    let heat = i128::from(run.output.heat_into_unit_j);
    assert_eq!(joules(inlets) + heat, joules(out));
    let MolecularModel::AttributedReactions { card, extents } = kernel.molecular_model(&run.output)
    else {
        panic!("its products are other components than its feed");
    };
    let of = |streams: &[ProcessStream]| -> Vec<StreamInventory> {
        streams.iter().map(|one| one.inventory.clone()).collect()
    };
    let (inflows, outflows) = (of(inlets), of(out));
    let step = StepMaterials {
        inflows: &inflows,
        outflows: &outflows,
        holdup_before: &[],
        holdup_after: &[],
        sinks: &[],
    };
    card.audit_materials(&basis.layout, &step, extents).unwrap();
}

#[test]
fn no_atom_and_no_joule_of_the_hydrocracker_is_lost() {
    let basis = hydrocracker_basis();
    let (inlets, run) = run(&basis);
    let kernel = hydrocracker(&basis, day("feed_gravity")).unwrap();
    audit(&basis, &kernel, &inlets, &run);
    let heat = -run.output.heat_into_unit_j as f64 / 1e9;
    println!("verdict heat: {heat:.1} GJ in an hour leave the unit");
    // The ammonia that the plant washed out, from the nitrogen alone.
    let out = &run.output.outlets;
    let MaterialAmount::Species { umol, .. } = out[0].inventory.rows()[&AMMONIA] else {
        panic!("ammonia is a molecule");
    };
    let ammonia = umol as f64 / 1e9 * 17.031;
    let off = ammonia / day("ammonia_removed") - 1.0;
    println!("verdict ammonia: {ammonia:.2} kg/h, {:+.2} %", 100.0 * off);
    assert!(off.abs() < 0.002, "{off}");
}

#[test]
fn another_oil_is_refused() {
    let basis = hydrocracker_basis();
    let gravity = day("feed_gravity");
    assert!(hydrocracker(&basis, gravity + 0.009).is_ok());
    for other in [gravity + 0.011, gravity - 0.011, f64::NAN] {
        let refused = hydrocracker(&basis, other).err().unwrap();
        assert_eq!(refused.refusal_code(), Some(106), "{refused}");
    }
}

/// Sulfur in the better oil and in the rest, wt%, as the unit makes them, and how far the worst weight came out from its yield.
fn parted(unit: Parting, vector: YieldVector) -> ([f64; 2], f64) {
    let basis = unit.basis();
    let inlets = [unit.feed(&basis)];
    let [feed, ..] = unit.oils();
    let usual = unit.kernel(&basis, feed.gravity).unwrap();
    let card = usual.spec().card.clone();
    let operation = usual.operation().clone();
    let (layout, weights, caloric) = (&basis.layout, &basis.weights, &basis.caloric);
    let kernel = YieldKernel::new(&card, layout, vector, operation, weights, caloric).unwrap();
    let run = kernel.evaluate_with_report(&basis.layout, &inlets, &[]);
    let run = run.unwrap();
    audit(&basis, &kernel, &inlets, &run);
    assert_eq!(run.hydrogen, 0.0);
    let off = (run.made.iter()).fold(0.0_f64, |most, one| most.max(one.off().abs()));
    let sulfur = [1, 2].map(|at| {
        let stream = &run.output.outlets[at];
        let held = stream.inventory.elements(&basis.layout).unwrap();
        held.atoms_nmol[16] as f64 / 1e12 * 32.06 / kilograms(&basis, stream) * 100.0
    });
    (sulfur, off)
}

fn in_percent(found: f64, printed: f64) -> f64 {
    (found / printed - 1.0) * 100.0
}

/// Ten printed runs. The sulfur of both products was measured, and what the feed held decides between them.
#[test]
fn ten_partings_close_and_keep_their_sulfur() {
    let runs = ["a", "b"].map(Parting::Deasphalter);
    let runs = runs.into_iter().chain(FRACTIONS.map(Parting::Extraction));
    // The same in exact fractions: by how many percent both products' printed sulfur has to grow to hold what the feed held.
    let grows = [
        20.71, 4.42, -0.22, 1.32, 2.24, 1.77, 5.31, 0.57, 10.48, 0.36,
    ];
    // Kilograms of the better oil from 100 kg, and how heavy the rest has to be for the volumes to add up.
    let parts = [
        89.0, 85.2, 67.640, 69.164, 61.847, 72.202, 51.703, 64.372, 65.667, 68.498,
    ];
    let rests = [
        1.1169, 1.1253, 1.0057, 0.9575, 1.0082, 0.9819, 1.0192, 0.9901, 0.9988, 0.9580,
    ];
    for (((unit, grows), part), gravity) in runs.zip(grows).zip(parts).zip(rests) {
        let (sulfur, off) = parted(unit, unit.yields());
        let [_, better, rest] = unit.oils();
        assert!((better.part - part).abs() < 1e-3, "{better:?}");
        assert!((rest.gravity - gravity).abs() < 1e-4, "{rest:?}");
        let first = in_percent(sulfur[0], better.sulfur);
        let second = in_percent(sulfur[1], rest.sulfur);
        println!(
            "verdict {unit:?}: sulfur {:.3} and {:.3} wt%, printed {} and {}, {first:+.1} %; weights within {off:.3} kg",
            sulfur[0], sulfur[1], better.sulfur, rest.sulfur
        );
        assert!((first - grows).abs() < 0.4 && (second - grows).abs() < 0.4);
        assert!(off < 0.3, "{unit:?}: {off}");
    }
}

/// How sulfur parts in one run, held against runs that the vector has not seen.
#[test]
fn one_split_foretells_the_sulfur_of_other_oils() {
    let with_split_of = |unit: Parting, other: Parting| {
        let mut vector = unit.yields();
        let seen = other.yields();
        for (product, seen) in vector.products.iter_mut().zip(&seen.products) {
            let (Holds::Oil { beside, .. }, Holds::Oil { beside: split, .. }) =
                (&mut product.holds, &seen.holds)
            else {
                panic!("two oils");
            };
            *beside = *split;
        }
        let (sulfur, _) = parted(unit, vector);
        let [_, better, _] = unit.oils();
        in_percent(sulfur[0], better.sulfur)
    };
    let [a, b] = ["a", "b"].map(Parting::Deasphalter);
    let [light, medium, heavy, residuum] =
        [0, 2, 4, 6].map(|at| Parting::Extraction(FRACTIONS[at]));
    // By exact fractions again.
    for (unit, seen, expected) in [
        (b, a, 3.9),
        (light, medium, 11.0),
        (heavy, medium, -4.8),
        (residuum, medium, -13.7),
    ] {
        let off = with_split_of(unit, seen);
        println!("verdict {unit:?} by the split of {seen:?}: its better oil's sulfur {off:+.1} %");
        assert!((off - expected).abs() < 0.4, "{unit:?}: {off}");
    }
}

#[test]
fn where_the_metals_go_was_not_printed() {
    let unit = Parting::Deasphalter("a");
    let basis = unit.basis();
    let [feed, ..] = unit.oils();
    let kernel = unit.kernel(&basis, feed.gravity).unwrap();
    let mut stream = oil(&basis, 1e3, [10.0, 4.3, 0.0], 400.0);
    let rows = stream.inventory.rows().iter().map(|(ix, amount)| {
        let MaterialAmount::Attributed {
            mut bulk_umol,
            ash_ug,
        } = *amount
        else {
            panic!("an oil");
        };
        bulk_umol[6] = 1;
        (*ix, MaterialAmount::Attributed { bulk_umol, ash_ug })
    });
    stream.inventory = StreamInventory::new(&basis.layout, rows, []).unwrap();
    let refused = kernel.evaluate_with_report(&basis.layout, &[stream], &[]);
    let refused = refused.unwrap_err();
    assert_eq!(refused.refusal_code(), Some(106));
    assert!(refused.to_string().contains("where it goes"), "{refused}");
}

/// No row of the table says something that no unit does.
#[test]
fn each_card_has_its_unit() {
    let basis = hydrocracker_basis();
    let cracker = hydrocracker(&basis, day("feed_gravity")).unwrap();
    let mut ids = vec![cracker.spec().card.unit_card().id.as_str().to_owned()];
    for unit in [Parting::Deasphalter("b"), Parting::Extraction(FRACTIONS[0])] {
        let basis = unit.basis();
        let [feed, ..] = unit.oils();
        let kernel = unit.kernel(&basis, feed.gravity).unwrap();
        ids.push(kernel.spec().card.unit_card().id.as_str().to_owned());
    }
    let residue = visbreaker::basis();
    let coil = visbreaker::visbreaker(&residue, plant("visbreaker/cartagena", "feed_density"));
    ids.push(coil.unwrap().spec().card.unit_card().id.as_str().to_owned());
    let asphalt = blower::basis();
    let still = blower::blower(&asphalt, 1.0).unwrap();
    ids.push(still.spec().card.unit_card().id.as_str().to_owned());
    assert_eq!(ids, CARDS);
}
