//! A vacuum tower against a real one before and after its rebuild, a second solver and its own balances (RC-33.19).
mod crude;
mod plant;
mod vacuum;

use crude::CUT_K;
use forl_unitops::crude::CrudeError;
use forl_unitops::crude::cuts::{Cuts, heavy_molar_mass, molar_mass};
use forl_unitops::crude::tower::{Tower, flash};
use plant::plant;
use vacuum::{AFTER, BEFORE, Choice, Feed, RULE, SPREAD, fahrenheit, gas_oil};

const REFERENCE: &str = include_str!("../../../tests/fixtures/plant/vacuum_tower_reference.tsv");

fn total(kg: &[f64]) -> f64 {
    kg.iter().sum()
}

/// By `scripts/plant/vacuum_tower_reference.py`.
fn reference(case: &str, quantity: &str) -> Vec<f64> {
    let found: Vec<f64> = REFERENCE
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .filter(|cells| cells[0] == case && cells[1] == quantity)
        .map(|cells| cells[3].parse().expect("a number"))
        .collect();
    assert!(!found.is_empty(), "no {case} {quantity}");
    found
}

fn after_k() -> f64 {
    vacuum::kelvin(plant(AFTER, "flash_zone_temperature"))
}

#[test]
fn the_heavy_molar_mass_is_the_printed_one() {
    let law = |name: &str| plant("oil/molar-mass-heavy", name);
    for (t, s) in [(320.0, 0.70), (650.0, 0.90), (880.0, 0.97), (1_010.0, 1.0)] {
        let (t, s): (f64, f64) = (t, s);
        let power = law("power") + law("power_of_the_ratio") * (t / (law("limit") - t)).ln();
        let printed = law("factor") * t.powf(power) / s;
        assert!((heavy_molar_mass(t, s) / printed - 1.0).abs() < 1e-12);
    }
    // Where one law takes over from the other they are 4 to 5% apart.
    for watson in [11.8, 12.0, 12.2] {
        let gravity = (1.8_f64 * 873.15).cbrt() / watson;
        let part = heavy_molar_mass(873.15, gravity) / molar_mass(873.15, gravity);
        assert!((0.945..0.96).contains(&part), "{part}");
    }
}

/// Four cuts in two states of one tower. They can be one curve only if they rise together, and both states must add up to the same feed.
#[test]
fn the_four_printed_cuts_lie_on_one_curve() {
    let feed = Feed::new(RULE);
    assert!(
        feed.curve
            .windows(2)
            .all(|w| w[1][0] > w[0][0] && w[1][1] > w[0][1])
    );
    for case in [BEFORE, AFTER] {
        assert_eq!(gas_oil(case) + plant(case, "residue"), 56.0);
    }
    for choice in [RULE, SPREAD] {
        let feed = Feed::new(choice);
        assert!((feed.volume.iter().sum::<f64>() - 56.0).abs() < 1e-9);
        assert!(feed.volume.iter().all(|&v| v > 0.0));
    }
}

/// The rule of the bead. Part 1 fails and part 2 holds, so the unit gets level 2 at most.
#[test]
fn an_equilibrium_flash_makes_too_much_gas_oil_after_the_rebuild() {
    let made = gas_oil(AFTER);
    let as_before = made - gas_oil(BEFORE);
    let [boiling_k, pure] = Feed::new(RULE).without_a_mixture();
    let mixture = made - pure;
    println!(
        "plant {made}; rivals: as before {}, without a mixture {pure:.2} ({:.0} °F)",
        gas_oil(BEFORE),
        fahrenheit(boiling_k)
    );
    assert!((reference("rival", "without_a_mixture")[0] - pure).abs() < 1e-6);
    assert!((reference("rival", "boiling_k")[0] - boiling_k).abs() < 1e-6);
    let try_out = |name: &str, choice: Choice| {
        let feed = Feed::new(choice);
        let up = feed.goes_up(AFTER, after_k()).expect("a flash");
        let warm = fahrenheit(
            feed.warm_enough(BEFORE, gas_oil(BEFORE))
                .expect("a flash before"),
        );
        println!("{name}: {up:.2} vol% go up after, {warm:.1} °F are needed before");
        // Part 1: a miss of less than half of the first rival's and less than the second's.
        let holds = (up - made).abs() < as_before / 2.0 && (up - made).abs() < mixture.abs();
        assert!(!holds && up > made, "{name}: {up}");
        up - made
    };
    let miss = try_out("by the rule", RULE);
    assert!((11.3..11.5).contains(&miss), "{miss}");
    for (name, choice) in [
        (
            "Watson's factor 11.8",
            Choice {
                watson: 11.8,
                ..RULE
            },
        ),
        (
            "Watson's factor 12.2",
            Choice {
                watson: 12.2,
                ..RULE
            },
        ),
        (
            "a narrower light end",
            Choice {
                narrow: true,
                ..RULE
            },
        ),
        (
            "cuts of 7.5 K",
            Choice {
                width_k: 7.5,
                ..RULE
            },
        ),
    ] {
        let other = try_out(name, choice);
        assert!((other - miss).abs() < 0.5, "{name}: {other}");
    }
    // Part 2, by the rule's choices.
    let before = fahrenheit(
        Feed::new(RULE)
            .warm_enough(BEFORE, gas_oil(BEFORE))
            .expect("a flash"),
    );
    assert!((690.0..750.0).contains(&before), "{before}");

    // Seen afterwards: most of that miss came from one cut for all oil above 600 °C, a sixth of the crude. Finer cuts still miss.
    let miss = try_out("seen afterwards, cuts up to 680 °C", SPREAD);
    assert!((4.3..4.7).contains(&miss), "{miss}");
}

#[test]
fn a_second_solver_finds_the_same_flash_and_the_same_towers() {
    let cases = [
        ("rule", RULE),
        ("spread", SPREAD),
        (
            "watson-12.2",
            Choice {
                watson: 12.2,
                ..SPREAD
            },
        ),
        (
            "narrow",
            Choice {
                narrow: true,
                ..SPREAD
            },
        ),
    ];
    let mut worst = [0.0_f64; 2];
    for (name, choice) in cases {
        let feed = Feed::new(choice);
        let up = feed.goes_up(AFTER, after_k()).expect("a flash");
        let warm = feed.warm_enough(BEFORE, gas_oil(BEFORE)).expect("a flash");
        worst[0] = worst[0].max((warm - reference(name, "kelvin_before")[0]).abs());
        worst[1] = worst[1].max((up / reference(name, "gas_oil_after")[0] - 1.0).abs());
    }
    println!("flash: {:.1e} K, {:.1e} of the yield", worst[0], worst[1]);
    assert!(worst[0] < 1e-5 && worst[1] < 1e-7, "{worst:?}");

    let feed = Feed::new(SPREAD);
    for (case, tower) in [
        ("after", feed.tower(1.0)),
        ("little-steam", vacuum::little_steam(&feed)),
    ] {
        let found = tower.fractionate(&feed.cuts).expect("a tower");
        let theirs =
            ["kelvin", "liquid_kg_h", "vapor_kg_h"].map(|quantity| reference(case, quantity));
        assert_eq!(theirs[0].len(), found.stages.len());
        let mut worst = [0.0_f64; 2];
        for (i, s) in found.stages.iter().enumerate() {
            worst[0] = worst[0].max((s.kelvin - theirs[0][i]).abs());
            for (ours, theirs) in [(&s.liquid, theirs[1][i]), (&s.vapor, theirs[2][i])] {
                worst[1] = worst[1].max((total(ours) / theirs - 1.0).abs());
            }
        }
        let heat = found.condenser_j_h / reference(case, "top_heat")[0];
        worst[1] = worst[1].max((heat - 1.0).abs());
        println!("{case}: {:.1e} K, {:.1e} of a flow", worst[0], worst[1]);
        assert!(worst[0] < 1e-3 && worst[1] < 1e-4, "{case}: {worst:?}");
    }
}

/// The residue of RC-33.14's crude tower, whose crude is another one. Its heaviest oil is spread over cuts as well, up to 645 °C, where a cut of it
/// is as heavy as water and the laws for heat end.
fn from_the_crude_tower() -> (Cuts, Tower) {
    let t_day = plant("crude-column/radu", "crude");
    let m3 = plant("crude-column/radu", "crude_volume");
    let crude =
        Cuts::up_to(&crude::curve(), t_day * 1_000.0 / 24.0, m3, CUT_K, 645.0).expect("a crude");
    let found = crude::tower(crude::stripping())
        .fractionate(&crude)
        .expect("a crude tower");
    let cuts = Cuts {
        kg_h: found.residue.cuts,
        ..crude
    };
    // As much gas oil as leaves an eighth of the feed to fall back into the flash zone.
    let feed = total(&cuts.kg_h);
    let pascal = plant(AFTER, "flash_zone_pressure") * 133.322_368;
    let steam = plant(AFTER, "coil_steam") / 100.0 * feed;
    let up = total(&flash(&cuts, after_k(), pascal, steam).expect("a flash"));
    let made = up - 0.12 * feed;
    let tower = vacuum::tower(&cuts, 1.0, 0.44 * made, 0.56 * made);
    println!(
        "residue of the crude tower {:.1} t/h, Watson's factor {:.2}: {:.1}% of it goes up",
        feed / 1e3,
        cuts.watson,
        100.0 * up / feed
    );
    (cuts, tower)
}

#[test]
fn every_cut_and_all_heat_balance_on_every_stage() {
    let feed = Feed::new(SPREAD);
    let (cuts, tower) = from_the_crude_tower();
    for (name, cuts, tower) in [
        ("after the rebuild", &feed.cuts, feed.tower(1.0)),
        ("little steam", &feed.cuts, vacuum::little_steam(&feed)),
        ("behind the crude tower", &cuts, tower),
    ] {
        let found = tower.fractionate(cuts).expect("a tower");
        let [mass, joule] = crude::balances(cuts, &tower, &found);
        println!("{name}: left on a stage {mass:.1e} of the feed, {joule:.1e} of its heat");
        assert!(mass < 1e-10 && joule < 1e-9, "{name}: {mass:e} {joule:e}");
        for (made, asked) in found.sides.iter().zip(&tower.sides) {
            assert!((total(&made.cuts) / asked.product_kg_h - 1.0).abs() < 1e-9);
        }
        assert_eq!(total(&found.distillate.cuts), 0.0);
        for c in 0..cuts.kg_h.len() {
            let sides: f64 = found.sides.iter().map(|p| p.cuts[c]).sum();
            let left = cuts.kg_h[c] - found.gas[c] - found.residue.cuts[c] - sides;
            assert!(left.abs() < 1e-9 * total(&cuts.kg_h), "{name}: cut {c}");
        }
        // Light oil goes up and heavy oil down.
        let k = |i: usize| found.stages[i].kelvin;
        assert!((1..=tower.trays).all(|i| k(i) > k(i - 1)), "{name}");
        let r = vacuum::report(cuts, &tower, &found);
        println!(
            "  light {:.0} °F, heavy {:.0} °F, overflash {:.1} wt% of the feed, {:.0} and {:.0} Btu for each lb of gas oil",
            r.light_f, r.heavy_f, r.overflash, r.light_heat, r.heavy_heat
        );
    }
}

/// With the plant's yields, what an equilibrium flash sends up too much has to fall back. An overflash of a ninth of the feed is what the rule's
/// miss looks like inside the tower. The tower of 1992 recycled 12% of its feed as slop.
#[test]
fn what_the_flash_makes_too_much_falls_back_as_overflash() {
    let feed = Feed::new(SPREAD);
    let tower = feed.tower(1.0);
    let found = tower.fractionate(&feed.cuts).expect("a tower");
    let r = vacuum::report(&feed.cuts, &tower, &found);
    println!(
        "overflash {:.2} wt%, light 95% {:.0} °F, heavy 5% {:.0} °F",
        r.overflash, r.light_95_f, r.heavy_5_f
    );
    assert!((10.5..11.5).contains(&r.overflash), "{}", r.overflash);
    let slop = plant("vacuum-column/glitsch-3", "slop_oil_recycle");
    let all: f64 = ["light_gas_oil", "heavy_gas_oil", "residue"]
        .iter()
        .map(|name| plant("vacuum-column/glitsch-3", name))
        .sum();
    assert!((0.115..0.125).contains(&(slop / all)), "{}", slop / all);
    // The two pumparounds share the heat as at that tower: 35 and 65%.
    let light = r.light_heat / (r.light_heat + r.heavy_heat);
    assert!((0.33..0.39).contains(&light), "{light}");
}

#[test]
fn a_vacuum_tower_that_cannot_be_is_refused() {
    let feed = Feed::new(SPREAD);
    let sound = feed.tower(1.0);
    let changes: [fn(&mut Tower); 4] = [
        |t| t.feed_steam_kg_h = 0.0, // Nothing left that could leave at the cold top.
        |t| t.feed_steam_kg_h = -1.0,
        |t| t.feed_tray = 11,
        |t| t.feed_tray = 9, // Liquid would fall below the feed onto a tray without vapor.
    ];
    for (i, change) in changes.iter().enumerate() {
        let mut tower = sound.clone();
        change(&mut tower);
        let refused = tower.fractionate(&feed.cuts).expect_err("a refusal");
        assert_eq!(refused, CrudeError::InvalidSpecification, "change {i}");
        assert_eq!(refused.refusal_code(), Some(902));
    }
    // More gas oil than the flash sends up, and more heat for the heavy pumparound than leaves vapor for the light section.
    let mut greedy = sound.clone();
    greedy.sides[1].product_kg_h *= 1.4;
    let mut dry = sound;
    dry.pumparounds[0].heat_j_h /= vacuum::PART;
    for tower in [greedy, dry] {
        let refused = tower.fractionate(&feed.cuts).expect_err("a refusal");
        assert!(
            matches!(refused.refusal_code(), Some(106 | 107)),
            "{refused}"
        );
    }
    // The furnace of the plant is hotter than the law for heat was ever compared: 780 against 750 °F.
    let refused = flash(&feed.cuts, vacuum::kelvin(780.0), 2_000.0, 0.0).expect_err("a refusal");
    assert_eq!(refused.refusal_code(), Some(106));
    let refused = flash(&feed.cuts, 650.0, 0.0, 0.0).expect_err("a refusal");
    assert_eq!(refused.refusal_code(), Some(902));
    // Cuts end between 600 °C and the end of Goossens' law.
    for last_c in [590.0, 740.0, f64::NAN] {
        let refused =
            Cuts::up_to(&crude::curve(), 6.375e5, 745.0, CUT_K, last_c).expect_err("a refusal");
        assert_eq!(refused.refusal_code(), Some(902), "{last_c}");
    }
}
