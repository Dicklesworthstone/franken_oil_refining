//! The crude tower against its laws' prints, a second solver, its own balances and a refinery (RC-33.14).
mod crude;
mod plant;

use crude::{CUT_K, stripping};
use forl_assay::vacuum::{AbsoluteMmHg, ObservedTemp, VacuumObservation, WatsonFactor};
use forl_thermo_bridge::gas::GasData;
use forl_unitops::crude::CrudeError;
use forl_unitops::crude::cuts::{Cuts, heat, molar_mass, vapor_pressure};
use forl_unitops::crude::tower::{Fractionated, Tower};

const REFERENCE: &str = include_str!("../../../tests/fixtures/plant/crude_tower_reference.tsv");

fn kelvin(fahrenheit: f64) -> f64 {
    (fahrenheit + 459.67) / 1.8
}

fn total(kg: &[f64]) -> f64 {
    kg.iter().sum()
}

/// By `scripts/plant/crude_tower_reference.py`.
fn reference(case: &str, quantity: &str) -> Vec<f64> {
    REFERENCE
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .filter(|cells| cells[0] == case && cells[1] == quantity)
        .map(|cells| cells[3].parse().expect("a number"))
        .collect()
}

/// A tower that no plant runs: all four strippers at work, a hotter feed, and trays that let vapor pass.
fn four_strippers() -> Tower {
    let mut tower = crude::tower([2.0, 1.0, 0.8, 0.5]);
    tower.feed_k += 5.0;
    tower.efficiency = 0.7;
    tower
}

/// Every constant of the three laws stands in `figures.tsv` with its page. Here they are put together again and compared with the code.
#[test]
fn the_laws_are_the_printed_ones() {
    let of = |case: &str, name: &str| plant::plant(&format!("oil/{case}"), name);
    let charts = |name: &str| of("maxwell-bonnell", name);
    for boiling_k in [290.0, 400.0, 550.0, 700.0, 873.0] {
        for t in [357.0, 450.0, 560.0, 632.0] {
            let x = (1.0 / (1.8 * t) - charts("offset"))
                / (charts("scale") * (1.0 / (1.8 * boiling_k) - charts("offset")));
            let branch = if x > charts("low_from") {
                "low"
            } else if x < charts("high_below") {
                "high"
            } else {
                "middle"
            };
            let [a, b, c, d] = ["a", "b", "c", "d"].map(|name| charts(&format!("{branch}_{name}")));
            let mm = 10.0_f64.powf((a * x - b) / (c * x - d));
            let found = vapor_pressure(t, boiling_k).0 / 133.322_368;
            assert!(
                (found / mm - 1.0).abs() < 1e-10,
                "{t} {boiling_k}: {found} {mm}"
            );
        }
    }
    let example = |name: &str| of("maxwell-bonnell-example", name);
    let mm = vapor_pressure(
        kelvin(example("temperature")),
        example("boiling_point") / 1.8,
    )
    .0 / 133.322_368;
    assert!((mm / example("pressure") - 1.0).abs() < 1e-4, "{mm}");

    // `forl-assay` has the same charts the other way round: from a temperature under vacuum to the boiling point.
    // Its constants are rounded in kelvin, which moves a boiling point by up to 0.024 K here.
    for boiling_k in [420.0, 560.0, 700.0] {
        for below in [20.0, 60.0, 110.0] {
            let mm = vapor_pressure(boiling_k - below, boiling_k).0 / 133.322_368;
            let back = VacuumObservation {
                temperature: ObservedTemp::from_fahrenheit(1.8 * (boiling_k - below) - 459.67)
                    .unwrap(),
                pressure: AbsoluteMmHg::new(mm).unwrap(),
                watson: WatsonFactor::new(12.0).unwrap(),
            };
            let found = back.atmospheric_tbp().unwrap().kelvin();
            assert!(
                (found - boiling_k).abs() < 0.03,
                "{boiling_k} {mm}: {found}"
            );
        }
    }

    let law = |name: &str| of("molar-mass", name);
    for (t, s) in [(300.0, 0.65), (500.0, 0.80), (800.0, 0.95)] {
        let (t, s): (f64, f64) = (t, s);
        let power = law("boiling") * 1e-4 * t - law("gravity") * s + law("both") * 1e-3 * t * s;
        let printed = law("factor")
            * power.exp()
            * t.powf(law("boiling_power"))
            * s.powf(law("gravity_power"));
        assert!((molar_mass(t, s) / printed - 1.0).abs() < 1e-12);
    }

    let nbs = |name: &str| of("nbs-1929", name);
    let btu_lb = 2_326.0;
    for (f, d) in [(100.0, 0.70), (400.0, 0.8251), (700.0, 0.9340)] {
        let (f, d): (f64, f64) = (f, d);
        let at = heat(kelvin(f), d);
        let slope = (nbs("heat_at_zero_f") + nbs("heat_slope") * f) / d.sqrt();
        assert!((at.liquid_slope / (1.8 * btu_lb) / slope - 1.0).abs() < 1e-12);
        let latent = (nbs("latent_at_zero_f") - nbs("latent_slope") * f) / d;
        assert!(((at.vapor - at.liquid) / btu_lb / latent - 1.0).abs() < 1e-12);
    }

    // One cut from 200 to 300 °C, so that 95% by volume lies at 295 °C.
    let one = Cuts {
        edges_c: vec![200.0, 300.0],
        boiling_k: vec![523.15],
        gravity: vec![0.8],
        kg_kmol: vec![190.0],
        kg_h: vec![1.0],
        watson: 12.0,
    };
    let api = |name: &str| of("d86-1987", name);
    let rankine = (1.8 * 568.15 / api("a_95_percent")).powf(1.0 / api("b_95_percent"));
    let found = one.d86_95_c(&[1.0]).expect("a point");
    assert!((found - (rankine / 1.8 - 273.15)).abs() < 1e-9, "{found}");
    assert_eq!(one.d86_95_c(&[0.0]), None);

    // The slopes, against differences.
    for t in [320.0, 480.0, 640.0] {
        for b in [290.0, 450.0, 700.0, 873.0] {
            let (pa, slope) = vapor_pressure(t, b);
            let across = vapor_pressure(t + 1e-3, b).0 - vapor_pressure(t - 1e-3, b).0;
            assert!((across / 2e-3 / slope - 1.0).abs() < 1e-5, "{t} {b} {pa}");
        }
        let across = heat(t + 0.5, 0.8).vapor - heat(t - 0.5, 0.8).vapor;
        assert!((across / heat(t, 0.8).vapor_slope - 1.0).abs() < 1e-9);
    }
}

#[test]
fn the_cuts_have_the_crudes_mass_and_volume() {
    for width in [7.5, CUT_K, 30.0] {
        let cuts = crude::crude(width);
        let volume: f64 = cuts
            .kg_h
            .iter()
            .zip(&cuts.gravity)
            .map(|(m, g)| m / g / 999.019)
            .sum();
        assert!((total(&cuts.kg_h) / 637_500.0 - 1.0).abs() < 1e-12);
        assert!((volume / 745.0 - 1.0).abs() < 1e-12);
        assert!(cuts.kg_h.iter().all(|&m| m > 0.0));
        assert!(cuts.kg_kmol.windows(2).all(|w| w[0] < w[1]));
        assert!(cuts.kg_kmol[cuts.kg_kmol.len() - 1] < 700.0);
    }
}

#[test]
fn a_second_solver_finds_the_same_towers() {
    let cuts = crude::crude(CUT_K);
    for (case, tower) in [
        ("as_printed", crude::tower(stripping())),
        ("four_strippers", four_strippers()),
    ] {
        let found = tower.fractionate(&cuts).expect("a tower");
        let mut worst = [0.0_f64; 2];
        let theirs =
            ["kelvin", "liquid_kg_h", "vapor_kg_h"].map(|quantity| reference(case, quantity));
        assert_eq!(theirs[0].len(), found.stages.len());
        for (i, s) in found.stages.iter().enumerate() {
            worst[0] = worst[0].max((s.kelvin - theirs[0][i]).abs());
            for (ours, theirs) in [(&s.liquid, theirs[1][i]), (&s.vapor, theirs[2][i])] {
                worst[1] = worst[1].max((total(ours) / theirs - 1.0).abs());
            }
        }
        for (name, ours) in crude::names().iter().zip(crude::computed(&cuts, &found)) {
            worst[0] = worst[0].max((ours - reference(case, name)[0]).abs());
        }
        println!(
            "{case}: temperatures within {:.1e} K, flows within {:.1e}",
            worst[0], worst[1]
        );
        assert!(worst[0] < 1e-4 && worst[1] < 1e-6, "{case}: {worst:?}");
    }
    let ours = crude::guess(&crude::tower(stripping()));
    for (name, ours) in crude::names().iter().zip(ours) {
        let theirs = reference("guess", name)[0];
        assert!((ours - theirs).abs() < 0.02, "{name}: {ours} {theirs}");
    }
}

/// Every cut and all heat, stage by stage, added up here from what leaves each stage.
fn balances(cuts: &Cuts, tower: &Tower, found: &Fractionated) -> [f64; 2] {
    let (n, kinds) = (found.stages.len(), cuts.kg_h.len());
    let gas = GasData::gri30().expect("gas data");
    let steam_j = |k: f64| gas.enthalpy_j(k, &[("H2O", 1_000.0)]).expect("steam") / 18.015;
    // What comes to each stage less what leaves it: kg/h of each cut, then J/h.
    let mut sum = vec![vec![0.0; kinds + 1]; n];
    let mut carry = |to: usize, kg: &[f64], share: f64, kelvin: f64, vapor: bool, steam: f64| {
        let mut joule = steam * steam_j(kelvin);
        for (c, m) in kg.iter().enumerate() {
            let at = heat(kelvin, cuts.gravity[c]);
            sum[to][c] += share * m;
            joule += share * m * if vapor { at.vapor } else { at.liquid };
        }
        sum[to][kinds] += joule;
    };
    let stage = |i: usize| &found.stages[i];
    for i in 1..n {
        let s = stage(i);
        carry(i, &s.liquid, -1.0, s.kelvin, false, 0.0);
        carry(i, &s.vapor, -1.0, s.kelvin, true, -s.steam_kg_h);
    }
    for i in 1..tower.trays {
        let (above, below) = (stage(i), stage(i + 1));
        carry(i + 1, &above.liquid, 1.0, above.kelvin, false, 0.0);
        carry(i, &below.vapor, 1.0, below.kelvin, true, below.steam_kg_h);
    }
    let reflux = found.reflux_kg_h / total(&stage(0).liquid);
    carry(1, &stage(0).liquid, reflux, stage(0).kelvin, false, 0.0);
    carry(tower.trays, &[], 0.0, tower.steam_k, true, tower.steam_kg_h);
    let mut first = tower.trays + 1;
    for (side, product) in tower.sides.iter().zip(&found.sides) {
        let from = stage(side.tray);
        let mut drawn = total(&product.cuts);
        if side.steam_kg_h > 0.0 {
            let last = first + side.stripper_trays - 1;
            let top = stage(first);
            drawn += total(&top.vapor);
            carry(
                side.vapor_to,
                &top.vapor,
                1.0,
                top.kelvin,
                true,
                top.steam_kg_h,
            );
            let share = drawn / total(&from.liquid);
            carry(first, &from.liquid, share, from.kelvin, false, 0.0);
            for k in first..last {
                carry(k + 1, &stage(k).liquid, 1.0, stage(k).kelvin, false, 0.0);
                let below = stage(k + 1);
                carry(k, &below.vapor, 1.0, below.kelvin, true, below.steam_kg_h);
            }
            carry(last, &[], 0.0, tower.steam_k, true, side.steam_kg_h);
            first = last + 1;
        }
        let share = drawn / total(&from.liquid);
        carry(side.tray + 1, &from.liquid, -share, from.kelvin, false, 0.0);
    }
    for (pump, moved) in tower.pumparounds.iter().zip(&found.pumped_kg_h) {
        let from = stage(pump.tray);
        let share = moved / total(&from.liquid);
        carry(pump.tray + 1, &from.liquid, -share, from.kelvin, false, 0.0);
        let cooler = from.kelvin - pump.cooling_k;
        carry(pump.back_to, &from.liquid, share, cooler, false, 0.0);
    }
    // The feed, flashed here once more from what the tower says evaporates: its heat is checked by the whole tower's balance below.
    for (c, m) in cuts.kg_h.iter().enumerate() {
        sum[tower.feed_tray][c] += m;
    }
    let fed_j = -sum[tower.feed_tray][kinds];
    let whole = total(&cuts.kg_h);
    let mut worst = [0.0_f64; 2];
    for (i, row) in sum.iter().enumerate().skip(1) {
        for &m in &row[..kinds] {
            worst[0] = worst[0].max(m.abs() / whole);
        }
        if i != tower.feed_tray {
            worst[1] = worst[1].max(row[kinds].abs() / fed_j);
        }
    }
    // The feed's heat, from its own flash.
    let over = |c: usize| {
        let pa = tower.top_pa
            + (tower.bottom_pa - tower.top_pa) * (tower.feed_tray - 1) as f64
                / (tower.trays - 1) as f64;
        vapor_pressure(tower.feed_k, cuts.boiling_k[c]).0 / pa
    };
    let kmol: Vec<f64> = cuts
        .kg_h
        .iter()
        .zip(&cuts.kg_kmol)
        .map(|(m, w)| m / w)
        .collect();
    let gone = |f: f64| -> Vec<f64> {
        (0..kinds)
            .map(|c| cuts.kg_h[c] * f * over(c) / (1.0 + f * (over(c) - 1.0)))
            .collect()
    };
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..60 {
        let f = 0.5 * (low + high);
        let left: f64 = (0..kinds)
            .map(|c| kmol[c] * (over(c) - 1.0) / (1.0 + f * (over(c) - 1.0)))
            .sum();
        if left > 0.0 { low = f } else { high = f }
    }
    let flashed = gone(low);
    let own: f64 = (0..kinds)
        .map(|c| {
            let at = heat(tower.feed_k, cuts.gravity[c]);
            (cuts.kg_h[c] - flashed[c]) * at.liquid + flashed[c] * at.vapor
        })
        .sum();
    worst[1] = worst[1].max((fed_j / own - 1.0).abs());
    worst
}

#[test]
fn every_cut_and_all_heat_balance_on_every_stage() {
    let cuts = crude::crude(CUT_K);
    for tower in [crude::tower(stripping()), four_strippers()] {
        let found = tower.fractionate(&cuts).expect("a tower");
        let [mass, joule] = balances(&cuts, &tower, &found);
        println!("left on a stage: {mass:.1e} of the crude, {joule:.1e} of its heat");
        assert!(mass < 1e-10 && joule < 1e-9, "{mass:e} {joule:e}");
        // The products asked for are the products made, and nothing is lost between them.
        let kg = |p: &forl_unitops::crude::tower::Product| total(&p.cuts);
        assert!((kg(&found.distillate) / tower.distillate_kg_h - 1.0).abs() < 1e-9);
        for (made, asked) in found.sides.iter().zip(&tower.sides) {
            assert!((kg(made) / asked.product_kg_h - 1.0).abs() < 1e-9);
        }
        for c in 0..cuts.kg_h.len() {
            let out = found.gas[c]
                + found.distillate.cuts[c]
                + found.residue.cuts[c]
                + found.sides.iter().map(|p| p.cuts[c]).sum::<f64>();
            assert!((out / cuts.kg_h[c] - 1.0).abs() < 1e-7, "cut {c}");
        }
        assert!(found.condenser_j_h > 0.0);
    }
}

#[test]
fn twice_the_crude_in_twice_the_tower_separates_alike() {
    let (cuts, tower) = (crude::crude(CUT_K), crude::tower(stripping()));
    let mut large = tower.clone();
    large.distillate_kg_h *= 2.0;
    large.steam_kg_h *= 2.0;
    for side in &mut large.sides {
        side.product_kg_h *= 2.0;
        side.steam_kg_h *= 2.0;
    }
    for pump in &mut large.pumparounds {
        pump.heat_j_h *= 2.0;
    }
    let more = Cuts::new(&crude::curve(), 1_275_000.0, 1_490.0, CUT_K).expect("a crude");
    let one = tower.fractionate(&cuts).expect("a tower");
    let two = large.fractionate(&more).expect("a tower");
    for (a, b) in one.stages.iter().zip(&two.stages) {
        assert!((a.kelvin - b.kelvin).abs() < 1e-6);
        assert!((2.0 * total(&a.liquid) / total(&b.liquid) - 1.0).abs() < 1e-7);
    }
}

/// Steam under the lowest tray carries light oil out of the residue. Every step of it must leave less.
#[test]
fn more_steam_leaves_less_light_oil_in_the_residue() {
    let cuts = crude::crude(CUT_K);
    let light = cuts.boiling_k.iter().filter(|&&b| b < 623.15).count();
    let left: Vec<f64> = [0.4, 0.7, 1.0, 1.4, 1.8]
        .iter()
        .map(|part| {
            let mut tower = crude::tower(stripping());
            tower.steam_kg_h *= part;
            let found = tower.fractionate(&cuts).expect("a tower");
            total(&found.residue.cuts[..light])
        })
        .collect();
    println!("oil that boils below 350 °C in the residue, kg/h: {left:.0?}");
    assert!(left.windows(2).all(|w| w[1] < w[0]), "{left:?}");
}

/// Nothing is set on this plant. The rules of the judgement were written on the bead before the first score.
#[test]
fn the_tower_comes_nearer_to_the_plant_than_a_guess_without_one() {
    let (cuts, tower) = (crude::crude(CUT_K), crude::tower(stripping()));
    let found = tower.fractionate(&cuts).expect("a tower");
    let measured = crude::measured();
    let (ours, guess) = (crude::computed(&cuts, &found), crude::guess(&tower));
    for (i, (name, plant)) in measured.iter().enumerate() {
        println!(
            "{name}: plant {plant}, tower {:.1} ({:+.1}), guess {:.1} ({:+.1})",
            ours[i],
            ours[i] - plant,
            guess[i],
            guess[i] - plant
        );
    }
    let [warm, points] = crude::misses(&ours, &measured);
    let [warm_guess, points_guess] = crude::misses(&guess, &measured);
    println!("temperatures: {warm:.2} K against {warm_guess:.2} K");
    println!("95% points: {points:.2} K against {points_guess:.2} K");
    // The guess is poorest at the three top trays, so the same without them.
    let lower = |numbers: &[f64]| {
        let sum: f64 = (3..12).map(|i| (numbers[i] - measured[i].1).powi(2)).sum();
        (sum / 9.0).sqrt()
    };
    let (below, below_guess) = (lower(&ours), lower(&guess));
    println!("temperatures from tray 12 down: {below:.2} K against {below_guess:.2} K");
    assert!(below < 11.0 && below_guess > 21.0, "{below} {below_guess}");
    println!(
        "residue {:.1} t/h (plant 332), gas {:.1} t/h, condenser {:.1} GJ/h",
        total(&found.residue.cuts) / 1e3,
        total(&found.gas) / 1e3,
        found.condenser_j_h / 1e9
    );
    assert!(warm < 9.5 && warm_guess > 35.0, "{warm} {warm_guess}");
    assert!(
        points < 14.5 && points_guess > 37.0,
        "{points} {points_guess}"
    );
}

#[test]
fn what_the_print_leaves_open_does_not_decide() {
    let measured = crude::measured();
    let cuts = crude::crude(CUT_K);
    let judge = |name: &str, cuts: &Cuts, tower: &Tower| {
        let found = tower.fractionate(cuts).expect("a tower");
        let [warm, points] = crude::misses(&crude::computed(cuts, &found), &measured);
        println!("{name}: temperatures {warm:.1} K, 95% points {points:.1} K");
        assert!(warm < 11.0 && points < 20.0, "{name}: {warm} {points}");
    };
    for efficiency in [0.7, 0.5] {
        let mut tower = crude::tower(stripping());
        tower.efficiency = efficiency;
        judge(&format!("efficiency {efficiency}"), &cuts, &tower);
    }
    judge(
        "0.8 t/h to the diesel",
        &cuts,
        &crude::tower([3.0, 0.0, 0.8, 0.23]),
    );
    judge(
        "0.1 t/h to the light diesel",
        &cuts,
        &crude::tower([3.0, 0.1, 0.6, 0.23]),
    );
    for width in [30.0, 7.5] {
        let other = crude::crude(width);
        judge(
            &format!("cuts of {width} K"),
            &other,
            &crude::tower(stripping()),
        );
    }
    let mut curve = crude::curve();
    curve.splice(1..1, crude::MERGED_DOTS);
    let other = crude::crude_of(&curve, CUT_K);
    judge(
        "the chart's merged dots",
        &other,
        &crude::tower(stripping()),
    );
    for part in [0.9, 1.1] {
        let mut tower = crude::tower(stripping());
        for pump in &mut tower.pumparounds {
            pump.heat_j_h *= part;
        }
        judge(&format!("pumparounds times {part}"), &cuts, &tower);
    }
}

#[test]
fn a_tower_that_cannot_be_is_refused() {
    let cuts = crude::crude(CUT_K);
    let sound = crude::tower(stripping());
    let changes: [fn(&mut Tower); 9] = [
        |t| t.trays = 2,
        |t| t.feed_tray = 42,
        |t| t.sides[0].vapor_to = 13,
        |t| t.sides[3].product_kg_h = 0.0,
        |t| t.pumparounds[1].back_to = 0,
        |t| t.pumparounds[0].heat_j_h = f64::NAN,
        |t| t.steam_kg_h = 0.0,
        |t| t.efficiency = 1.1,
        |t| t.distillate_kg_h = 5e5,
    ];
    for (i, change) in changes.iter().enumerate() {
        let mut tower = sound.clone();
        change(&mut tower);
        let refused = tower.fractionate(&cuts).expect_err("a refusal");
        assert_eq!(refused, CrudeError::InvalidSpecification, "change {i}");
        assert_eq!(refused.refusal_code(), Some(902));
    }
    // Hotter than the 1929 law for heat was ever compared.
    let mut hot = sound.clone();
    hot.feed_k = 700.0;
    let refused = hot.fractionate(&cuts).expect_err("a refusal");
    assert!(matches!(
        refused,
        CrudeError::OutsideDomain {
            variable: "feed_k",
            ..
        }
    ));
    assert_eq!(refused.refusal_code(), Some(106));
    // More diesel than its tray holds.
    let mut dry = sound.clone();
    dry.sides[2].product_kg_h = 2.6e5;
    let refused = dry.fractionate(&cuts).expect_err("a refusal");
    assert!(
        matches!(refused.refusal_code(), Some(106 | 107)),
        "{refused}"
    );
    // Little naphtha and a cold condenser: a top so cold that water would fall on the trays.
    let mut wet = sound.clone();
    wet.distillate_kg_h = 5e4;
    wet.condenser_k = 330.0;
    let refused = wet.fractionate(&cuts).expect_err("a refusal");
    assert!(
        refused
            .to_string()
            .starts_with("steam's pressure on a tray"),
        "{refused}"
    );
    // Pumparounds that take more heat than the feed brings leave no vapor for the top.
    let mut cold = sound;
    for pump in &mut cold.pumparounds {
        pump.heat_j_h *= 6.0;
    }
    let refused = cold.fractionate(&cuts).expect_err("a refusal");
    assert!(
        matches!(refused.refusal_code(), Some(106 | 107)),
        "{refused}"
    );
}

#[test]
fn a_crude_that_cannot_be_is_refused() {
    let curve = crude::curve();
    let invalid = |curve: &[[f64; 2]], kg: f64, m3: f64, width: f64| {
        let refused = Cuts::new(curve, kg, m3, width).expect_err("a refusal");
        assert_eq!(refused.refusal_code(), Some(902), "{refused}");
    };
    invalid(&curve[..1], 6e5, 745.0, 15.0);
    invalid(&curve[1..], 6e5, 745.0, 15.0);
    invalid(&curve, f64::NAN, 745.0, 15.0);
    invalid(&curve, 6e5, 745.0, 1.0);
    let mut falling = curve.clone();
    falling.swap(2, 3);
    invalid(&falling, 6e5, 745.0, 15.0);
    // The same boiling curve in a crude that is too heavy and in one that is too light for the laws.
    for (m3, limit) in [
        (720.0, "gravity of a cut"),
        (779.0, "molar mass of a cut"),
        (800.0, "gravity of a cut"),
    ] {
        let refused = Cuts::new(&curve, 6.375e5, m3, 15.0).expect_err("a refusal");
        assert_eq!(refused.refusal_code(), Some(106), "{refused}");
        assert!(refused.to_string().starts_with(limit), "{refused}");
    }
}
