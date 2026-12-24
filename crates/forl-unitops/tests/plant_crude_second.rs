//! Does the crude tower hold at a second refinery (RC-33.25)?
//!
//! The first one (RC-33.14) is that of Radu, Bumbac and Lavric. This one stands at Baiji in Iraq, runs on other crudes, has 31 trays instead of
//! 42 and two side products instead of four. No law, constant or option was changed for it. The rule stood on the bead before the first run: the
//! four trays whose temperatures the control room shows must be met within 15 K, by the root mean square, and better than by a guess without a
//! tower and by a copy of the first refinery's temperatures.
mod crude;
mod crude_second;
mod plant;

use crude_second::{Setup, as_printed, miss, read, run, total, variants};
use forl_unitops::crude::cuts::GRAVITY_RANGE;

const REFERENCE: &str = include_str!("../../../tests/fixtures/plant/crude_second_reference.tsv");
/// Largest miss that the rule allows, K.
const ALLOWED: f64 = 15.0;

/// By `scripts/plant/crude_second_reference.py`.
fn reference(case: &str, quantity: &str) -> Vec<f64> {
    REFERENCE
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .filter(|cells| cells[0] == case && cells[1] == quantity)
        .map(|cells| cells[3].parse().expect("a number"))
        .collect()
}

#[test]
fn the_blend_has_the_printed_volume_and_the_crudes_masses() {
    let cuts = crude_second::crude(&as_printed());
    let kg_m3 = 0.102 * 853.4 + 0.5 * 905.81 + 0.398 * 849.08;
    assert!((total(&cuts.kg_h) / (333.0 * kg_m3) - 1.0).abs() < 1e-12);
    assert!((cuts.m3_h() / 333.0 - 1.0).abs() < 1e-12);
    assert!(cuts.kg_h.iter().all(|&kg| kg > 0.0));
    // What boils below 0 °C stands with the lowest cut: 3.5% of the volume boil below 15 °C.
    let lowest = cuts.kg_h[0] / cuts.gravity[0] / 999.019 / 333.0;
    println!("the lowest cut holds {lowest:.4} of the volume");
    assert!((lowest - 0.037).abs() < 0.002, "{lowest}");
    let heaviest = cuts.gravity[cuts.gravity.len() - 1];
    println!("gravities of {:.4} to {heaviest:.4}", cuts.gravity[0]);
    assert!(cuts.gravity[0] > GRAVITY_RANGE[0] && heaviest < GRAVITY_RANGE[1]);
}

#[test]
fn a_second_solver_finds_the_same_tower() {
    let (cuts, tower, found) = run(&as_printed(), 1e-9).expect("a tower");
    let theirs =
        ["kelvin", "liquid_kg_h", "vapor_kg_h"].map(|quantity| reference("as_printed", quantity));
    assert_eq!(theirs[0].len(), found.stages.len());
    let mut worst = [0.0_f64; 2];
    for (i, s) in found.stages.iter().enumerate() {
        worst[0] = worst[0].max((s.kelvin - theirs[0][i]).abs());
        for (ours, theirs) in [
            (total(&s.liquid), theirs[1][i]),
            (total(&s.vapor), theirs[2][i]),
        ] {
            worst[1] = worst[1].max((ours - theirs).abs() / total(&cuts.kg_h));
        }
    }
    let ours = [
        ("light_kg_h", tower.distillate_kg_h),
        ("kerosene_kg_h", tower.sides[0].product_kg_h),
        ("gas_oil_kg_h", tower.sides[1].product_kg_h),
        ("top_pumparound_gj_h", tower.pumparounds[0].heat_j_h / 1e9),
        (
            "middle_pumparound_gj_h",
            tower.pumparounds[1].heat_j_h / 1e9,
        ),
    ];
    for (name, ours) in ours {
        worst[1] = worst[1].max((ours / reference("as_printed", name)[0] - 1.0).abs());
    }
    println!(
        "temperatures within {:.1e} K, flows within {:.1e}",
        worst[0], worst[1]
    );
    assert!(worst[0] < 1e-4 && worst[1] < 1e-6, "{worst:?}");
    let guess = crude_second::guess();
    for (ours, theirs) in guess.iter().zip(reference("guess", "celsius")) {
        // The second solver reads the blend's curve at every whole degree.
        assert!((ours - theirs).abs() < 0.2, "{ours} {theirs}");
    }
}

#[test]
fn every_cut_and_all_heat_balance_on_every_stage() {
    let (cuts, tower, found) = run(&as_printed(), 1e-9).expect("a tower");
    let [mass, joule] = crude::balances(&cuts, &tower, &found);
    println!("left on a stage: {mass:.1e} of the crude, {joule:.1e} of its heat");
    assert!(mass < 1e-10 && joule < 1e-9, "{mass:e} {joule:e}");
}

/// The bead's rule, with the first numbers that came out.
#[test]
fn the_tower_holds_at_a_second_refinery() {
    let (cuts, tower, found) = run(&as_printed(), 1e-9).expect("a tower");
    let ours = read(&found);
    let rows = [
        ("plant", crude_second::measured()),
        ("tower", ours),
        ("guess", crude_second::guess()),
        ("copy", crude_second::copy()),
        ("authors", crude_second::authors()),
    ];
    for (name, row) in rows {
        println!("{name:<8}{row:6.1?}  miss {:5.2} K", miss(row));
    }
    println!(
        "crude {:.1} t/h, {:.3} of it vapor at the inlet; residue {:.1} t/h; condenser {:.1} GJ/h; products {:.1} {:.1} {:.1} t/h; \
         pumparounds {:.1} {:.1} GJ/h",
        total(&cuts.kg_h) / 1e3,
        found.flashed_kg_h / total(&cuts.kg_h),
        total(&found.residue.cuts) / 1e3,
        found.condenser_j_h / 1e9,
        tower.distillate_kg_h / 1e3,
        tower.sides[0].product_kg_h / 1e3,
        tower.sides[1].product_kg_h / 1e3,
        tower.pumparounds[0].heat_j_h / 1e9,
        tower.pumparounds[1].heat_j_h / 1e9,
    );
    let misses = rows.map(|(_, row)| miss(row));
    assert!(misses[1] <= ALLOWED && misses[1] < misses[2] && misses[1] < misses[3]);
    assert!((misses[1] - 12.0).abs() < 0.1, "{misses:?}");
    assert!((misses[2] - 30.7).abs() < 0.1 && (misses[3] - 22.1).abs() < 0.1);
    // The authors' own simulation, set up with the plant's data, comes as near.
    assert!((misses[4] - 12.2).abs() < 0.1);
    // The two worst trays: 14 K too cold at the top, 18 K too cold where the gas oil is drawn.
    let seen = crude_second::measured();
    assert!((ours[0] - seen[0] + 14.3).abs() < 0.2 && (ours[2] - seen[2] + 17.7).abs() < 0.2);
}

/// What the print leaves open, one change at a time. The crudes' shares are the authors' trial, not a measurement, and they matter most.
#[test]
fn what_the_print_leaves_open_moves_the_miss() {
    let mut beyond = Vec::new();
    let mut all = Vec::new();
    std::thread::scope(|scope| {
        let runs = variants().map(|(name, setup): (&str, Setup)| {
            (
                name,
                scope.spawn(move || read(&run(&setup, 1e-9).expect("a tower").2)),
            )
        });
        for (name, thread) in runs {
            all.push((name, thread.join().expect("a run")));
        }
    });
    for (name, found) in all {
        for (ours, theirs) in found.iter().zip(reference(name, "celsius")) {
            assert!((ours - theirs).abs() < 1e-4, "{name}: {ours} {theirs}");
        }
        let miss = miss(found);
        println!("{name:<30}{found:6.1?}  miss {miss:5.2} K");
        assert!(miss < 22.1, "{name} is no better than the copy");
        if miss > ALLOWED {
            beyond.push(name);
        }
    }
    // One of nine leaves the rule's 15 K, by 0.03: trays that let three tenths of the vapor pass.
    assert_eq!(beyond, ["efficiency 0.7"]);
}
