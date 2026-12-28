//! The amine plant that moves (`forl_unitops::amine::moving`), laid on the CO₂ plant beside the refinery at Mongstad in Norway.
//!
//! Its sizes, its ten settings at rest and the gas, solvent and heat of its three tests come from the tables in `tests/fixtures/plant/`.
//! `scripts/plant/amine_moves_reference.py` calculates the same plant a second time.

#[path = "plant/mongstad.rs"]
mod mongstad;
#[path = "plant/mod.rs"]
mod plant;

use forl_unitops::amine::equilibrium::{AmineModelError, Loading};
use forl_unitops::amine::moving::{
    CO2_KG_MOL, Given, Packing, Plant, Sizes, Told, uptake_mol_s_pa_m2,
};
use mongstad::{case, given, sizes};

const REFERENCE: &str = include_str!("../../../tests/fixtures/plant/amine_moves_reference.tsv");
const UPTAKE: &str = include_str!("../../../tests/fixtures/plant/mea_uptake.tsv");

/// The rows of the second calculation whose first cell is `run`: minute and numbers.
fn second(run: &str) -> Vec<(&'static str, Vec<f64>)> {
    REFERENCE
        .lines()
        .filter_map(|line| line.split_once('\t').filter(|(name, _)| *name == run))
        .map(|(_, rest)| {
            let (minute, numbers) = rest.split_once('\t').unwrap();
            let numbers = numbers.split('\t').filter(|n| *n != "-");
            (minute, numbers.map(|n| n.parse().unwrap()).collect())
        })
        .collect()
}

/// By how much the greatest gap between two rows of numbers is off, as a share.
fn apart(ours: &[f64], theirs: &[f64]) -> f64 {
    assert_eq!(ours.len(), theirs.len());
    let gaps = ours.iter().zip(theirs).map(|(a, b)| (a / b - 1.0).abs());
    gaps.fold(0.0, |most, gap| {
        assert!(gap.is_finite());
        most.max(gap)
    })
}

fn kg_s(told: &Told) -> [f64; 2] {
    [told.taken_mol_s, told.driven_mol_s].map(|mol| mol * CO2_KG_MOL)
}

#[test]
fn carbon_dioxide_and_heat_are_kept_while_the_plant_moves() {
    let (calm, metres) = case(1);
    let mut plant = Plant::at_rest(sizes(metres), &calm).unwrap();
    let mut was = plant.holds().unwrap();
    let mut worst = [0.0f64; 2];
    let gas = [3.64, 3.98];
    let steps = [
        given(500.0, gas, 17.33, 3_417.0),
        given(500.0, gas, 14.0, 3_417.0),
        given(500.0, gas, 14.0, 2_700.0),
        given(700.0, [3.2, 3.98], 18.0, 3_000.0),
    ];
    for now in steps {
        for _ in 0..40 {
            let told = plant.step(&now, 30.0).unwrap();
            let holds = plant.holds().unwrap();
            let flows = [
                told.taken_mol_s - told.driven_mol_s,
                told.heats_w.iter().sum::<f64>(),
            ];
            let through = [now.co2_mol_s, now.reboiler_w];
            for i in 0..2 {
                let open = ((holds[i] - was[i]) / 30.0 - flows[i]) / through[i];
                assert!(open.is_finite());
                worst[i] = worst[i].max(open.abs());
            }
            was = holds;
        }
    }
    println!(
        "KEPT\tCO2 open by {:.1e} of what comes in, heat by {:.1e} of the reboiler's",
        worst[0], worst[1]
    );
    assert!(worst[0] < 1e-9 && worst[1] < 1e-9, "{worst:?}");
}

#[test]
fn a_second_calculation_gives_the_same_plant_at_rest() {
    let mut worst = 0.0f64;
    for number in 1..=10 {
        let (given, metres) = case(number);
        let mut plant = Plant::at_rest(sizes(metres), &given).unwrap();
        let told = plant.step(&given, 120.0).unwrap();
        let [taken, driven] = kg_s(&told);
        let ours = [taken, driven, told.rich, told.lean, told.boils_k - 273.15];
        println!(
            "STEADY\t{number}\t{taken:.4}\t{driven:.4}\t{:.4}\t{:.4}\t{:.2}",
            ours[2], ours[3], ours[4]
        );
        let theirs = second(&format!("case-{number}"));
        assert_eq!(theirs.len(), 1);
        worst = worst.max(apart(&ours, &theirs[0].1));
        if number == 1 {
            let set_on = plant::plant("amine-plant/mongstad-case-1", "co2_product");
            assert!((driven - set_on).abs() < 5e-4, "{driven}");
        }
    }
    println!("STEADY\tat most {worst:.1e} apart");
    assert!(worst < 1e-5, "{worst}");
}

#[test]
fn a_second_calculation_moves_in_the_same_way() {
    let mut worst = 0.0f64;
    for (test, still) in mongstad::TESTS {
        let theirs = second(test);
        let mut compared = 0;
        let tell = |minute: f64, told: &Told| {
            let Some(row) = theirs.iter().find(|(m, _)| *m == minute.to_string()) else {
                return;
            };
            let [taken, driven] = kg_s(told);
            println!(
                "MOVES\t{test}\t{minute}\t{taken:.4}\t{driven:.4}\t{:.4}",
                told.lean
            );
            worst = worst.max(apart(&[taken, driven, told.lean], &row.1));
            compared += 1;
        };
        mongstad::run(test, still, tell).unwrap();
        assert_eq!(compared, theirs.len());
        assert!(compared >= 24, "{compared}");
    }
    println!("MOVES\tat most {worst:.1e} apart");
    assert!(worst < 1e-5, "{worst}");
}

/// The points on which the law of the uptake was fitted, and those of stronger solvent that it has not seen.
#[test]
fn the_uptake_is_the_one_measured_on_a_wetted_wall() {
    for (role, points, limit) in [("fit", 25, 0.12), ("check", 24, 0.17)] {
        let misses: Vec<f64> = UPTAKE
            .lines()
            .skip(1)
            .map(|line| line.split('\t').collect::<Vec<_>>())
            .filter(|cells| cells[0] == role && cells[5] != "-")
            .map(|cells| {
                let [celsius, loading, measured] =
                    [2, 3, 5].map(|i| cells[i].parse::<f64>().unwrap());
                (uptake_mol_s_pa_m2(loading, celsius + 273.15) / measured).ln()
            })
            .collect();
        let size = misses.iter().map(|m| m.abs()).sum::<f64>() / misses.len() as f64;
        println!(
            "UPTAKE\t{role}\t{} points, mean size of the miss {size:.3}",
            misses.len()
        );
        assert_eq!(misses.len(), points);
        assert!(size < limit, "{role} {size}");
    }
}

#[test]
fn what_no_plant_can_be_is_refused() {
    let (calm, metres) = case(1);
    let good = sizes(metres);
    let bad = [
        Sizes {
            exchanger_w_k: 0.0,
            ..good
        },
        Sizes {
            exchanger_kg_s: f64::NAN,
            ..good
        },
        Sizes {
            pipes_kg: [0.0; 4],
            ..good
        },
        Sizes {
            absorber: Packing {
                cells: 0,
                ..good.absorber
            },
            ..good
        },
        Sizes {
            stripper: Packing {
                area_m2: -1.0,
                ..good.stripper
            },
            ..good
        },
    ];
    for sizes in bad {
        let refused = Plant::at_rest(sizes, &calm).err().unwrap();
        assert_eq!(refused.refusal_code(), Some(902), "{refused:?}");
    }
    let mut plant = Plant::at_rest(good, &calm).unwrap();
    // A step in which the solvent would run through a whole pipe.
    let refused = plant.step(&calm, 3_600.0).unwrap_err();
    assert_eq!(refused.refusal_code(), Some(902), "{refused:?}");
    for wrong in [
        Given {
            rich_kg_s: 0.0,
            ..calm
        },
        Given {
            reboiler_w: f64::NAN,
            ..calm
        },
        Given {
            gas_mol_s: -1.0,
            ..calm
        },
    ] {
        assert_eq!(
            plant.step(&wrong, 30.0).unwrap_err().refusal_code(),
            Some(902)
        );
    }
    // The law of MEA was never laid beside hydrogen sulfide.
    let sour = Loading {
        h2s: 0.01,
        co2: 0.2,
    };
    let refused = good.solvent.equilibrium(313.15, sour).unwrap_err();
    assert!(matches!(
        refused,
        AmineModelError::OutsideDomain {
            variable: "h2s_loading",
            ..
        }
    ));
    assert_eq!(refused.refusal_code(), Some(106));
}
