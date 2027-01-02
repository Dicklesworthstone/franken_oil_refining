//! How wide is a crude tower? A flooding law against a copy, on towers that stand (RC-33.64). **The law fails all three of its judgments.**
//!
//! - The law: the vapor and the liquid on each tray of FORL's first crude tower (RC-33.5), scaled to another plant's throughput, must pass at no more than 85
//!   in 100 of the speed at which Fair's chart says a tray floods. The widest tray gives the width.
//! - The copy: a tower carries as much crude on a square metre as other towers do.
//!
//! The sizes of the towers in Rijeka, Pengerang and Nigeria were known when the rule was written, so nothing here is a blind forecast but one number:
//! the throughput of the tower in Whitegate was opened after the law's answer for it was stamped by two outside authorities (23:30:42 UTC on
//! 2026-12-24). The rule itself was stamped at 23:29:20, before the first calculation.
//!
//! What failed is the law with that tower's load. With the load of the tower on Leona crude it comes near all three, which was seen only afterwards.
//!
//! Lines that begin with `number` or `verdict` go into the log of `scripts/e2e/rc_33_tower_width.sh`.

#[path = "../../forl-unitops/tests/crude/mod.rs"]
mod crude;
#[path = "../../forl-unitops/tests/crude_second/mod.rs"]
mod crude_second;
mod crudes;
#[path = "../../forl-unitops/tests/flooding/mod.rs"]
mod flooding;
#[path = "../../forl-unitops/tests/plant/mod.rs"]
mod plant;
#[path = "../../forl-unitops/tests/vacuum/mod.rs"]
mod vacuum;

use flooding::{Load, net_share};
use forl_flowsheet::width::{LOAD_T_H_M2, RANGE_T_H, SizeError, size};
use forl_unitops::crude::cuts::{Cuts, WATER_KG_M3};
use forl_unitops::crude::tower::{Fractionated, Tower};
use plant::plant;
use std::collections::BTreeMap;
use std::f64::consts::PI;
use std::sync::LazyLock;

const REFERENCE: &str = include_str!("../../../tests/fixtures/plant/tower_width_reference.tsv");
const INCH_MM: f64 = 25.4;
const FOOT_M: f64 = 0.3048;
const BARREL_M3: f64 = 0.158_987_294_928;
/// The rule's limits, in 100.
const ALLOWED: f64 = 15.0;

fn real(tower: &str, quantity: &str) -> f64 {
    plant(&format!("crude-tower/{tower}"), quantity)
}

/// FORL's own tower, t/h of crude.
fn ours_t_h() -> f64 {
    plant("crude-column/radu", "crude") / 24.0
}

/// t/h of a tower whose source prints barrels a day, with the density of the crude of Radu and others.
fn of_barrels(tower: &str) -> f64 {
    let t_m3 = ours_t_h() / plant("crude-column/radu", "crude_volume");
    real(tower, "crude") * BARREL_M3 / 24.0 * t_m3
}

/// Name, t/h of crude and width in m of the three towers that judge.
fn three() -> [(&'static str, f64, f64); 3] {
    [
        ("rijeka", real("rijeka", "crude")),
        ("pengerang", of_barrels("pengerang")),
        ("whitegate", real("whitegate", "crude") / 24.0),
    ]
    .map(|(name, t_h)| (name, t_h, real(name, "diameter")))
}

fn load((_, t_h, width): (&str, f64, f64)) -> f64 {
    t_h / (PI / 4.0 * width * width)
}

/// What the trays of a tower carry, from the top.
fn loads(cuts: &Cuts, tower: &Tower, found: &Fractionated) -> Vec<Load> {
    let trays = &found.stages[1..=tower.trays];
    trays.iter().map(|stage| Load::of(cuts, stage)).collect()
}

/// Those of the tower of RC-33.5.
static OURS: LazyLock<Vec<Load>> = LazyLock::new(|| {
    let (cuts, tower) = (crude::crude(crude::CUT_K), crude::tower(crude::stripping()));
    loads(&cuts, &tower, &tower.fractionate(&cuts).unwrap())
});

/// Those of the tower on Leona crude, with the water that the desalter leaves in it.
static LEONA: LazyLock<Vec<Load>> = LazyLock::new(|| {
    let (cuts, mut tower) = (
        crudes::slices(crudes::leona()),
        crudes::tower(crudes::leona()),
    );
    let left = plant("desalter/southeast-asia", "water_and_sediment_out") / 100.0;
    tower.feed_steam_kg_h = left * WATER_KG_M3 * cuts.m3_h();
    loads(&cuts, &tower, &tower.fractionate(&cuts).unwrap())
});

/// What the rule leaves to be varied.
#[derive(Clone, Copy)]
struct Law {
    /// Share of the speed at flood.
    flood: f64,
    net: f64,
    /// One pass of the liquid instead of two or more.
    one_pass: bool,
}

fn law() -> Law {
    Law {
        flood: plant("trays/design-practice", "largest_flood") / 100.0,
        net: net_share(),
        one_pass: false,
    }
}

/// Distance between the trays of a tower this wide, mm.
fn spacing(width: f64, one_pass: bool) -> f64 {
    let of = |name: &str| plant("trays/design-practice", name) * INCH_MM;
    match (one_pass, width > 20.0 * FOOT_M, width > 10.0 * FOOT_M) {
        (true, _, true) => of("one_pass_from_10_ft"),
        (false, true, _) => of("two_passes_from_20_ft"),
        _ => of("two_passes_to_20_ft"),
    }
}

/// Width of the widest tray, m, with `scale` times the load. `None` outside the chart.
fn widest(loads: &[Load], scale: f64, law: Law, spacing_mm: f64) -> Option<f64> {
    let each = loads
        .iter()
        .map(|load| load.width(spacing_mm, law.flood, law.net));
    let all: Option<Vec<f64>> = each.collect();
    Some(all?.into_iter().fold(0.0, f64::max) * scale.sqrt())
}

/// The width that fits its own distance between trays, and that distance, mm. If neither fits, the larger distance counts.
fn by_law(loads: &[Load], scale: f64, law: Law) -> [f64; 2] {
    let close = spacing(0.0, law.one_pass);
    let narrow = widest(loads, scale, law, close).expect("on the chart");
    if spacing(narrow, law.one_pass) == close {
        return [narrow, close];
    }
    let far = spacing(f64::MAX, law.one_pass);
    [widest(loads, scale, law, far).expect("on the chart"), far]
}

fn miss(found: f64, real: f64) -> f64 {
    100.0 * (found / real - 1.0)
}

fn rms(misses: [f64; 3]) -> f64 {
    (misses.iter().map(|m| m * m).sum::<f64>() / 3.0).sqrt()
}

/// The width of tower `i` of the three from the load of the other two.
fn by_copy(i: usize) -> f64 {
    let towers = three();
    let others = (0..3).filter(|&other| other != i).map(|k| load(towers[k]));
    let mean = others.product::<f64>().sqrt();
    (4.0 * towers[i].1 / mean / PI).sqrt()
}

/// t/h of crude at which a tower as wide as Whitegate's floods, with trays this far apart.
fn whitegate_floods(spacing_mm: f64) -> f64 {
    let at_flood = Law {
        flood: 1.0,
        ..law()
    };
    let ours = widest(&OURS, 1.0, at_flood, spacing_mm).unwrap();
    ours_t_h() * (real("whitegate", "diameter") / ours).powi(2)
}

/// Judgments 1 to 4 of the rule.
#[test]
fn the_flooding_law_makes_standing_towers_too_wide_and_a_copy_does_better() {
    let mut found = [0.0; 3];
    for (i, tower @ (name, t_h, width)) in three().into_iter().enumerate() {
        let one_pass = name == "whitegate";
        let [ours, apart] = by_law(&OURS, t_h / ours_t_h(), Law { one_pass, ..law() });
        found[i] = miss(ours, width);
        println!(
            "number {name}:width law {ours:.3} copy {:.3} real {width} m, trays {:.0} inches apart",
            by_copy(i),
            apart / INCH_MM
        );
        println!(
            "number {name}:load {:.2} t/h on a square metre",
            load(tower)
        );
    }
    // 1. Rijeka and Pengerang.
    println!(
        "verdict width law {:+.1} {:+.1} allowed {ALLOWED}",
        found[0], found[1]
    );
    assert!(found[..2].iter().all(|&m| m > ALLOWED), "{found:?}");

    // 2. Nigeria, whose sizes hold what stands out of the shell.
    let over_all = real("nigeria", "height_over_all");
    let t_h = of_barrels("nigeria");
    let [ours, _] = by_law(&OURS, t_h / ours_t_h(), law());
    println!(
        "verdict nigeria law {ours:.2} wanted {:.2} to {over_all}",
        0.8 * over_all
    );
    assert!(ours > over_all);
    let copied = (4.0 * t_h / LOAD_T_H_M2 / PI).sqrt();
    println!("number nigeria:width copy {copied:.2} over all {over_all} m, outside the three");

    // 3. Whitegate carried more than the law lets its tower carry.
    let carried = real("whitegate", "crude") / 24.0;
    let floods = whitegate_floods(spacing(real("whitegate", "diameter"), true));
    let closer = whitegate_floods(spacing(0.0, true));
    println!(
        "verdict whitegate law {:.0} at {:.0} carried {:.0} t/day, miss {:.1} allowed -{ALLOWED}",
        24.0 * floods,
        30,
        24.0 * carried,
        miss(floods, carried)
    );
    println!(
        "number whitegate:flood law {:.0} t/day with trays 24 inches apart",
        24.0 * closer
    );
    assert!(miss(floods, carried) < -ALLOWED);
    // As it was foretold and stamped before the article's throughput was opened.
    assert!((24.0 * floods - 5_660.0).abs() < 0.5 && (24.0 * closer - 4_869.0).abs() < 0.5);

    // 4. The copy.
    let copy = [0, 1, 2].map(|i| miss(by_copy(i), three()[i].2));
    println!("verdict copy law {:.1} copy {:.1}", rms(found), rms(copy));
    assert!(rms(copy) < 5.0 && rms(found) > 4.0 * rms(copy), "{copy:?}");
}

/// Told, not judged. The tower that lends its load decides more than every other choice that the rule left open.
///
/// The rule named the tower of RC-33.5. Its crude leaves about half of itself as residue, Leona's two thirds, so less vapor rises on Leona's trays. With
/// that load the law comes near all three towers, and with the load of the second tower it misses them by a third and more. No source prints how much
/// of its crude stays residue. Pengerang's is called medium to heavy, as Leona is, but Whitegate ran on crude from the North Sea, and Rijeka's is not
/// named. To choose Leona's tower now would be to choose it by the answers.
#[test]
fn the_tower_that_lends_its_load_decides_more_than_any_other_choice() {
    let rest = law();
    // Rijeka, Pengerang, Whitegate, and Nigeria against all that was shipped.
    let misses = |loads: &[Load], per_t_h: f64, law: Law| {
        let [rijeka, pengerang, whitegate] = three();
        let nigeria = (
            "nigeria",
            of_barrels("nigeria"),
            real("nigeria", "height_over_all"),
        );
        [rijeka, pengerang, whitegate, nigeria].map(|(name, t_h, width)| {
            let one_pass = name == "whitegate";
            let [ours, _] = by_law(loads, t_h / per_t_h, Law { one_pass, ..law });
            miss(ours, width)
        })
    };
    let first = ours_t_h();
    let with = |change: &dyn Fn(&mut Law)| {
        let mut law = rest;
        change(&mut law);
        misses(&OURS, first, law)
    };
    let even: Vec<_> = OURS
        .iter()
        .map(|&load| Load { mn_m: 20.0, ..load })
        .collect();

    let leona_t_h = crudes::kg_h() / 1e3;
    let (cuts, tower, found) = crude_second::run(&crude_second::as_printed(), 1e-4).unwrap();
    let second = loads(&cuts, &tower, &found);
    let second_t_h = cuts.kg_h.iter().sum::<f64>() / 1e3;

    let told: BTreeMap<&str, [f64; 4]> = [
        ("as_the_rule_says", misses(&OURS, first, rest)),
        ("80_in_100_of_flood", with(&|law| law.flood = 0.80)),
        ("at_flood", with(&|law| law.flood = 1.0)),
        ("foaming_0.85", with(&|law| law.flood *= 0.85)),
        ("tension_20_mn_m", misses(&even, first, rest)),
        ("net_0.80", with(&|law| law.net = 0.80)),
        ("net_0.90", with(&|law| law.net = 0.90)),
        ("load_of_leona", misses(&LEONA, leona_t_h, rest)),
        ("load_of_the_second", misses(&second, second_t_h, rest)),
    ]
    .into();
    for (choice, m) in &told {
        println!(
            "number {choice}:misses {:+.1} {:+.1} {:+.1} nigeria {:+.1}",
            m[0], m[1], m[2], m[3]
        );
    }
    // With the load that the rule names, the towers would have to be wider than they are even at the very speed of flood, with nothing in reserve.
    assert!(told["at_flood"][..3].iter().all(|&m| m > 0.0), "{told:?}");
    // The load alone moves the answer from near to far.
    let near = &told["load_of_leona"][..3];
    assert!(near.iter().all(|m| m.abs() < ALLOWED), "{near:?}");
    let far = &told["load_of_the_second"][..3];
    assert!(far.iter().all(|&m| m > 2.0 * ALLOWED), "{far:?}");

    // FORL's own refinery runs on Leona: there the law and the copy say nearly the same.
    let [own, apart] = by_law(&LEONA, 1.0, rest);
    let copied = size(leona_t_h, 42).unwrap().diameter_m;
    println!(
        "number forl:width law {own:.2} copy {copied:.2} m, trays {:.0} inches apart by the law",
        apart / INCH_MM
    );
    assert!(miss(own, copied).abs() < 5.0, "{own} {copied}");

    // Trays 18 inches apart flood sooner still, and 36 inches lie outside the chart.
    let as_ruled = told["as_the_rule_says"];
    for (i, (name, t_h, width)) in three().into_iter().enumerate() {
        let ours = widest(&OURS, t_h / first, rest, 18.0 * INCH_MM).unwrap();
        println!("number {name}:near law {ours:.3} m with trays 18 inches apart");
        assert!(miss(ours, width) > as_ruled[i]);
    }
    assert_eq!(widest(&OURS, 1.0, rest, 36.0 * INCH_MM), None);
}

/// Judgment 5: the calculation without FORL gives every width within a millimetre. It takes Leona's trays from the day file.
#[test]
fn the_second_calculation_gives_every_width_within_a_millimetre() {
    let far = spacing(f64::MAX, false);
    let mut ours = BTreeMap::new();
    for (case, loads) in [("radu", &*OURS), ("leona", &*LEONA)] {
        for (i, load) in loads.iter().enumerate() {
            let width = load.width(far, law().flood, law().net).unwrap();
            ours.insert(format!("{case}/tray.{}", i + 1), width);
        }
    }
    for (i, (name, t_h, _)) in three().into_iter().enumerate() {
        let one_pass = name == "whitegate";
        let [width, _] = by_law(&OURS, t_h / ours_t_h(), Law { one_pass, ..law() });
        ours.insert(format!("{name}/law"), width);
        ours.insert(format!("{name}/copy"), by_copy(i));
    }
    let [nigeria, _] = by_law(&OURS, of_barrels("nigeria") / ours_t_h(), law());
    ours.insert("nigeria/law".into(), nigeria);
    let own = size(crudes::kg_h() / 1e3, crudes::tower(crudes::leona()).trays).unwrap();
    ours.insert("forl/diameter".into(), own.diameter_m);
    ours.insert("forl/height".into(), own.height_m);
    ours.insert("forl/tray_distance".into(), own.tray_distance_m);

    let second: BTreeMap<String, f64> = REFERENCE
        .lines()
        .skip(1)
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .map(|cells| {
            (
                format!("{}/{}", cells[0], cells[1]),
                cells[2].parse().unwrap(),
            )
        })
        .collect();
    assert!(ours.keys().eq(second.keys()), "{:?}", second.keys());
    let gap = |name: &String| (ours[name] - second[name]).abs();
    let largest = ours.keys().map(gap).fold(0.0, f64::max);
    println!(
        "verdict second-calculation gap {largest:.1e} m numbers {} allowed 0.001",
        ours.len()
    );
    assert!(largest < 1e-3, "{largest}");
}

/// The numbers in the library are those of the three towers, and FORL's tower gets its size from them.
#[test]
fn the_library_copies_the_three_towers_and_nothing_beyond_them() {
    let towers = three();
    let mean = towers.map(load).iter().product::<f64>().cbrt();
    assert!((LOAD_T_H_M2 / mean - 1.0).abs() < 1e-14, "{mean}");
    assert!((RANGE_T_H[0] - towers[2].1).abs() < 1e-9 && (RANGE_T_H[1] - towers[1].1).abs() < 1e-9);

    // Rijeka's own height comes back, and Pengerang's trays stand further apart.
    let trays = real("rijeka", "trays") as usize;
    let rijeka = size(real("rijeka", "crude"), trays).unwrap();
    assert!((rijeka.height_m - real("rijeka", "height")).abs() < 1e-9);
    let far = spacing(f64::MAX, false) / 1e3;
    assert!((rijeka.tray_distance_m - spacing(0.0, false) / 1e3).abs() < 1e-12);
    assert!((size(1_700.0, trays).unwrap().tray_distance_m - far).abs() < 1e-12);

    let own = size(crudes::kg_h() / 1e3, crudes::tower(crudes::leona()).trays).unwrap();
    println!(
        "number forl:size width {:.2} m, height {:.1} m, trays {:.4} m apart, {:.1} t/h",
        own.diameter_m,
        own.height_m,
        own.tray_distance_m,
        crudes::kg_h() / 1e3
    );
    let twice = size(1_200.0, 42).unwrap().diameter_m / size(600.0, 42).unwrap().diameter_m;
    assert!((twice * twice - 2.0).abs() < 1e-12, "{twice}");

    for wrong in [
        size(600.0, 0),
        size(f64::NAN, 42),
        size(-1.0, 42),
        size(0.0, 42),
    ] {
        assert_eq!(wrong, Err(SizeError::InvalidTower));
    }
    for crude_t_h in [294.9, 1_700.6] {
        let refused = size(crude_t_h, 42).unwrap_err();
        assert_eq!(refused, SizeError::OutsideRange { crude_t_h });
        assert_eq!(refused.refusal_code(), 106);
    }
    assert_eq!(SizeError::InvalidTower.refusal_code(), 110);
}

/// Ujile's worked column comes back, twice the load asks for twice the area, and a tray without vapor or off the chart has no answer.
#[test]
fn the_law_does_its_arithmetic() {
    let of = |name: &str| plant("trays/ujile-example", name);
    let example = Load {
        up: of("vapor_flow") / 3_600.0,
        down: of("liquid_flow") / 3_600.0,
        vapor_kg_m3: of("vapor_density"),
        liquid_kg_m3: of("liquid_density"),
        mn_m: of("surface_tension"),
    };
    let share = of("flooding") / 100.0 * of("system_factor");
    let width = example.width(of("spacing"), share, net_share()).unwrap();
    let area = PI / 4.0 * width * width;
    assert!((area / of("cross_section") - 1.0).abs() < 0.005, "{area}");

    let twice = Load {
        up: 2.0 * example.up,
        down: 2.0 * example.down,
        ..example
    };
    let wider = twice.width(of("spacing"), share, net_share()).unwrap();
    assert!((wider / width).powi(2) - 2.0 < 1e-12, "{wider}");
    let still = Load { up: 0.0, ..example };
    assert_eq!(still.width(of("spacing"), share, net_share()), None);
    assert_eq!(example.width(914.4, share, net_share()), None);
}
