//! Does a mixture of two crudes hold what the two held (RC-33.84)?
//!
//! The two crudes here are made up: they only have to be unlike each other. The measured ones are mixed in `crates/forl-flowsheet/tests/crude_choice.rs`.

use forl_assay::crude::{Crude, CrudeError, Cut, HELD, RUNS_C};
use forl_assay::viscosity;

/// Two different crudes, cut at the same temperatures: a naphtha, a gas oil and a residue. The second has no gases.
fn two() -> [Crude; 2] {
    let cut = |from_c, to_c, weight, gravity, sulfur, groups| Cut {
        from_c,
        to_c,
        weight,
        gravity,
        holds: [
            12.0,
            sulfur,
            sulfur / 10.0,
            sulfur / 300.0,
            4.0 * sulfur,
            0.0,
        ],
        groups,
        // The gas oils were measured at both temperatures, the residues only at the higher, and what is lighter at none.
        runs: if from_c < 200.0 {
            [None; 2]
        } else if from_c < 520.0 {
            [Some(20.0 * sulfur), Some(6.0 * sulfur)]
        } else {
            [None, Some(100.0 * sulfur * sulfur * sulfur)]
        },
    };
    let light = vec![
        cut(0.0, 20.0, 1.0, 0.63, 0.0, None),
        cut(20.0, 200.0, 24.0, 0.75, 0.1, Some([60.0, 30.0, 10.0])),
        cut(200.0, 520.0, 45.0, 0.88, 1.0, None),
        cut(520.0, 1000.0, 30.0, 1.0, 2.5, None),
    ];
    let heavy = vec![
        cut(0.0, 20.0, 0.0, 0.63, 0.0, None),
        cut(20.0, 200.0, 6.0, 0.78, 0.2, Some([40.0, 40.0, 20.0])),
        cut(200.0, 520.0, 44.0, 0.93, 2.0, None),
        cut(520.0, 1050.0, 50.0, 1.06, 3.5, None),
    ];
    let first = [[0.0, 0.0], [20.0, 0.01], [200.0, 0.25], [520.0, 0.7]];
    let second = [[0.0, 0.0], [20.0, 0.0], [200.0, 0.06], [520.0, 0.5]];
    [
        ("light", light, first, [1000.0, 1.0]),
        ("heavy", heavy, second, [1050.0, 1.0]),
    ]
    .map(|(name, cuts, curve, end)| {
        let curve = curve.into_iter().chain([end]).collect();
        let volume: f64 = cuts
            .iter()
            .map(|cut| cut.weight / 100.0 / cut.gravity)
            .sum();
        Crude::new(name, 1.0 / volume, cuts, curve).unwrap()
    })
}

fn volume(crude: &Crude) -> f64 {
    let each = crude.cuts().iter();
    each.map(|cut| cut.weight / 100.0 / cut.gravity).sum()
}

fn held(crude: &Crude, what: usize) -> f64 {
    let each = crude.cuts().iter();
    each.map(|cut| cut.weight * cut.holds[what]).sum()
}

#[test]
fn a_mixture_holds_what_its_crudes_held() {
    let [light, heavy] = two();
    let mut worst = 0.0_f64;
    for tenths in 1..10 {
        let share = f64::from(tenths) / 10.0;
        let mixed = Crude::mixed("both", &[(&light, 1.0 - share), (&heavy, share)]).unwrap();
        let both = |of: &dyn Fn(&Crude) -> f64| (1.0 - share) * of(&light) + share * of(&heavy);
        let mut same = |found: f64, wanted: f64| {
            let apart = (found - wanted).abs() / wanted.abs().max(1.0);
            assert!(apart <= 1e-12, "{found} {wanted}");
            worst = worst.max(apart);
        };
        same(volume(&mixed), both(&volume));
        same(1.0 / mixed.gravity(), both(&|crude| 1.0 / crude.gravity()));
        for what in 0..HELD.len() {
            same(held(&mixed, what), both(&|crude| held(crude, what)));
        }
        for at in [
            0.0, 10.0, 20.0, 77.0, 200.0, 519.0, 520.0, 800.0, 1000.0, 1049.0,
        ] {
            same(mixed.boiled(at), both(&|crude| crude.boiled(at).min(1.0)));
        }
        let naphtha = |crude: &Crude, group: usize| {
            crude.cuts()[1].weight * crude.cuts()[1].groups.unwrap()[group]
        };
        for group in 0..3 {
            same(naphtha(&mixed, group), both(&|crude| naphtha(crude, group)));
        }
        assert_eq!(
            mixed.cuts()[3].to_c,
            1050.0,
            "the end is where all has boiled"
        );
    }
    println!("number worst {worst:.1e}");
}

/// Nothing of the one is the other, to the last digit.
#[test]
fn a_crude_alone_stays_as_it_was() {
    let [light, heavy] = two();
    assert_eq!(
        Crude::mixed("x", &[(&light, 1.0), (&heavy, 0.0)]).unwrap(),
        light
    );
    assert_eq!(
        Crude::mixed("x", &[(&light, 0.0), (&heavy, 1.0)]).unwrap(),
        heavy
    );
}

/// A crude mixed with itself keeps every number to within the last digits.
#[test]
fn halves_of_one_crude_make_it_whole() {
    let [light, _] = two();
    let halves = Crude::mixed("light", &[(&light, 0.25), (&light, 0.75)]).unwrap();
    for (found, wanted) in halves.cuts().iter().zip(light.cuts()) {
        let numbers = |cut: &Cut| [cut.weight, cut.gravity, cut.holds[1], cut.holds[4]];
        for (a, b) in numbers(found).into_iter().zip(numbers(wanted)) {
            assert!((a - b).abs() <= 1e-13 * b.abs(), "{a} {b}");
        }
    }
    assert_eq!(halves.curve().len(), light.curve().len());
}

#[test]
fn what_cannot_be_mixed_is_refused() {
    let [light, heavy] = two();
    let mix = |a: f64, b: f64| Crude::mixed("x", &[(&light, a), (&heavy, b)]);
    for (a, b) in [(0.5, 0.4), (1.5, -0.5), (f64::NAN, 1.0), (0.0, 0.0)] {
        assert_eq!(mix(a, b).unwrap_err(), CrudeError::Shares, "{a} {b}");
    }
    assert_eq!(Crude::mixed("x", &[]).unwrap_err(), CrudeError::Shares);

    let other = |change: &dyn Fn(&mut Vec<Cut>)| {
        let mut cuts = heavy.cuts().to_vec();
        change(&mut cuts);
        let crude = Crude::new("other", 0.9, cuts, heavy.curve().to_vec()).unwrap();
        [(&light, &crude), (&crude, &light)]
            .map(|(a, b)| Crude::mixed("x", &[(a, 0.5), (b, 0.5)]).unwrap_err())
    };
    // Cut elsewhere, without the naphtha's groups, or with a cut less.
    let elsewhere = other(&|cuts| {
        cuts[1].to_c = 210.0;
        cuts[2].from_c = 210.0;
    });
    assert_eq!(elsewhere, [CrudeError::Unlike { cut: 1 }; 2]);
    let unknown = other(&|cuts| cuts[1].groups = None);
    assert_eq!(unknown, [CrudeError::Unlike { cut: 1 }; 2]);
    let fewer = other(&|cuts| {
        let last = cuts.pop().unwrap();
        cuts[2].weight += last.weight;
        cuts[2].to_c = last.to_c;
    });
    assert_eq!(fewer, [CrudeError::Unlike { cut: 2 }; 2]);
    assert_eq!(fewer[0].refusal_code(), Some(105));
    assert_eq!(CrudeError::Shares.refusal_code(), None);
}

/// Changes the cuts of a crude and its curve.
type Change<'a> = &'a dyn Fn(&mut Vec<Cut>, &mut Vec<[f64; 2]>);

#[test]
fn what_is_no_crude_is_refused() {
    let [light, _] = two();
    let with = |change: Change| {
        let (mut cuts, mut curve) = (light.cuts().to_vec(), light.curve().to_vec());
        change(&mut cuts, &mut curve);
        let error = Crude::new("x", light.gravity(), cuts, curve).unwrap_err();
        (error, error.refusal_code())
    };
    let outside = (CrudeError::OutsideRange, None);
    let unordered = (CrudeError::Unordered, Some(105));
    assert_eq!(with(&|cuts, _| cuts[2].gravity = 0.0), outside);
    assert_eq!(with(&|cuts, _| cuts[2].holds[1] = -0.1), outside);
    assert_eq!(with(&|cuts, _| cuts[2].weight = f64::NAN), outside);
    assert_eq!(with(&|_, curve| curve[2][1] = f64::NAN), outside);
    assert_eq!(with(&|cuts, _| cuts[2].from_c = 199.0), unordered);
    assert_eq!(with(&|cuts, _| cuts[2].to_c = 200.0), unordered);
    assert_eq!(with(&|_, curve| curve[2][1] = 0.9), unordered);
    assert_eq!(with(&|_, curve| curve[4][1] = 0.99), unordered);
    assert_eq!(with(&|cuts, _| cuts.clear()), unordered);
    let (error, code) = with(&|cuts, _| cuts[2].weight = 44.0);
    assert_eq!(
        (error, code),
        (CrudeError::NotWhole { weight: 99.0 }, Some(105))
    );
    let gravity = |g| Crude::new("x", g, light.cuts().to_vec(), light.curve().to_vec());
    assert_eq!(gravity(-1.0).unwrap_err(), CrudeError::OutsideRange);
}

/// Sodium mixes by weight. Nobody knows it of a mixture if nobody measured it in one of the crudes.
#[test]
fn a_mixture_holds_the_sodium_of_its_crudes() {
    let [light, heavy] = two();
    assert_eq!(light.sodium_ppm(), None);
    let unknown = Crude::mixed("both", &[(&light, 0.75), (&heavy, 0.25)]).unwrap();
    let [light, salty] = [(light, 4.0), (heavy.clone(), 24.0)].map(|(c, ppm)| c.with_sodium(ppm));
    let [light, salty] = [light.unwrap(), salty.unwrap()];
    let mixed = Crude::mixed("both", &[(&light, 0.75), (&salty, 0.25)]).unwrap();
    assert_eq!(mixed.sodium_ppm(), Some(9.0));
    assert_eq!(mixed.cuts(), unknown.cuts());
    for (share, known) in [(0.75, None), (1.0, Some(4.0))] {
        let parts = [(&light, share), (&heavy, 1.0 - share)];
        let mixed = Crude::mixed("both", &parts).unwrap();
        assert_eq!(mixed.sodium_ppm(), known);
    }
    for wrong in [-1.0, 1e6, f64::NAN] {
        let refused = light.clone().with_sodium(wrong);
        assert_eq!(refused, Err(CrudeError::OutsideRange));
    }
}

#[test]
fn a_mixture_runs_as_its_cuts_do() {
    let [light, heavy] = two();
    assert_eq!(RUNS_C.map(|c| (c * 1.8 + 32.0).round()), [140.0, 210.0]);
    let mixed = Crude::mixed("both", &[(&light, 0.7), (&heavy, 0.3)]).unwrap();
    let mut measured = 0;
    for (number, cut) in mixed.cuts().iter().enumerate() {
        let [a, b] = [&light, &heavy].map(|crude| &crude.cuts()[number]);
        for at in 0..RUNS_C.len() {
            let (Some(thin), Some(thick)) = (a.runs[at], b.runs[at]) else {
                assert_eq!(cut.runs[at], None);
                continue;
            };
            let wanted = viscosity::mixed(&[[0.7 * a.weight, thin], [0.3 * b.weight, thick]]);
            assert_eq!(cut.runs[at], Some(wanted.unwrap()));
            assert!(thin < wanted.unwrap() && wanted.unwrap() < thick);
            measured += 1;
        }
    }
    assert_eq!(measured, 3);

    // What one crude does not know, the mixture does not know either, unless the other has none of it.
    let mut cuts = light.cuts().to_vec();
    cuts[2].runs[1] = None;
    let less = Crude::new("less", light.gravity(), cuts, light.curve().to_vec()).unwrap();
    let mixed = Crude::mixed("both", &[(&less, 0.7), (&heavy, 0.3)]).unwrap();
    assert_eq!(mixed.cuts()[2].runs[1], None);
    assert!(mixed.cuts()[2].runs[0].is_some());
    for wrong in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let mut cuts = light.cuts().to_vec();
        cuts[2].runs[0] = Some(wrong);
        let made = Crude::new("wrong", light.gravity(), cuts, light.curve().to_vec());
        assert_eq!(made, Err(CrudeError::OutsideRange));
    }
}
