//! Asphalt blowing told by its oxygen, held against the five stills of a patent and the losses of the Bureau of Standards (BD-119).
//!
//! numbers: published (US 9,447,327 and NBS Reports 7420 and 8660), from `tests/fixtures/plant/figures.tsv`

use forl_archetype::site::refinery::plant::plant;
use forl_archetype::site::refinery::{Basis, N2, O2, WATER, cards, grams, kmol};
use forl_archetype::site::vectors::CARDS;
use forl_archetype::site::vectors::blower::{
    BARE_JET, BLOWN, JET, Run, STILL_250, STIRRED_200, STIRRED_250, basis, blower, feed, softens_c,
};
use forl_flowsheet::network::{FlowEnthalpyPort, MaterialAmount, ProcessStream, UnitKernel};
use forl_flowsheet::yields::YieldRun;
use forl_unitops::kind::UnitKind;

fn run(basis: &Basis, oxygen: f64) -> ([ProcessStream; 2], YieldRun) {
    let inlets = feed(basis, 250.0);
    let unit = blower(basis, oxygen).unwrap();
    let run = unit.evaluate_with_report(&basis.layout, &inlets, &[]);
    (inlets, run.unwrap())
}

/// How far the asphalt of a run softens from where the vector has it, for the same rise from its own start, °C.
fn off(run: Run) -> Vec<f64> {
    let readings = run.readings();
    let from = readings[0].softens_c - STIRRED_200.readings()[0].softens_c;
    let later = readings[1..].iter();
    let known = later.filter_map(|one| Some(one.softens_c - from - softens_c(one.oxygen)?));
    known.collect()
}

/// Worked out a second time in Python, from the same ten lines of the patent.
#[test]
fn the_oxygen_follows_from_what_the_gas_still_held() {
    for (run, by_hand) in [
        (STIRRED_200, 2.3658),
        (STIRRED_250, 2.0268),
        (STILL_250, 2.0717),
        (JET, 2.8194),
        (BARE_JET, 0.5889),
    ] {
        let last = *run.readings().last().unwrap();
        let share = last.oxygen / (last.air * 0.2095 * 31.998 / 22.414 / 10.0) * 100.0;
        println!(
            "verdict oxygen: {} used {:.3} kg, {share:.0} % of its air's",
            run.case, last.oxygen
        );
        assert!((last.oxygen - by_hand).abs() < 1e-4, "{}", last.oxygen);
    }
}

/// The run at 200 °C says where the one at 250 °C softens if they are compared by their oxygen. By their air they are ten degrees apart.
#[test]
fn oxygen_foretells_the_hardness_at_another_temperature() {
    let by_oxygen = off(STIRRED_250);
    let [cold, warm] = [STIRRED_200, STIRRED_250].map(|run| run.readings());
    let by_air = [1, 2].map(|at| {
        assert_eq!(cold[at].air, warm[at].air);
        warm[at].softens_c - cold[at].softens_c
    });
    println!("verdict 250 °C: {by_oxygen:.1?} by oxygen, {by_air:.1?} by air");
    assert!(by_oxygen.iter().all(|off| off.abs() < 1.8));
    assert!(by_air[1] > 9.0);
    // A jet without its dip tube is another kind of still, and agrees too.
    let bare = off(BARE_JET);
    println!("verdict bare jet: {bare:.1?}");
    assert!(bare.len() == 4 && bare.iter().all(|off| off.abs() < 1.9));
}

/// The two that do not fit. A still without a stirrer hardens by half as much for its oxygen, and the jet with its dip tube by three quarters.
#[test]
fn two_stills_use_more_oxygen_for_the_same_hardness() {
    for (run, share) in [(STILL_250, [0.43, 0.45]), (JET, [0.74, 0.76])] {
        let readings = run.readings();
        let rise = |at: usize| readings[at].softens_c - readings[0].softens_c;
        let told = |at: usize| softens_c(readings[at].oxygen).unwrap() - 39.1;
        let found = rise(1) / told(1);
        println!("verdict {}: {found:.2} of the rise", run.case);
        assert!((share[0]..share[1]).contains(&found), "{found}");
    }
    // At its end the jet has used more than the vector was measured with.
    assert!(softens_c(JET.readings()[3].oxygen).is_none());
}

#[test]
fn no_atom_and_no_joule_of_the_asphalt_is_lost() {
    let basis = basis();
    let (inlets, run) = run(&basis, 2.3);
    let outlets = &run.output.outlets;
    let atoms = |streams: &[ProcessStream]| {
        let mut all = [0_i128; 4];
        for stream in streams {
            let held = stream.inventory.elements(&basis.layout).unwrap();
            for (sum, z) in all.iter_mut().zip([1, 6, 8, 16]) {
                *sum += held.atoms_nmol[z];
            }
        }
        all
    };
    assert_eq!(atoms(&inlets), atoms(outlets));
    let reference = basis.caloric.reference();
    let joules = |streams: &[ProcessStream]| -> i64 {
        let each = streams.iter().map(|one| one.flow_enthalpy_on(reference));
        each.map(|joules| joules.unwrap()).sum()
    };
    assert_eq!(
        joules(&inlets) + run.output.heat_into_unit_j,
        joules(outlets)
    );
    // All oxygen that is gone left as water, and the nitrogen passed.
    let gas = &outlets[0];
    let used = kmol(&inlets[1], O2) - kmol(gas, O2);
    assert!((used * 2.0 - kmol(gas, WATER)).abs() < 1e-6);
    assert!((used * grams(&[(8, 2)]) / 10.0 - 2.3).abs() < 1e-3);
    assert_eq!(kmol(gas, N2), kmol(&inlets[1], N2));
    // By hand at 25 °C 387 kJ for each mole of oxygen, from the heat of forming steam and what hydrogen brings to an oil that burns. The cold air takes some.
    let air = {
        let warm = basis.molecules([(O2, kmol(&inlets[1], O2)), (N2, kmol(gas, N2))]);
        let phase = forl_flowsheet::network::caloric::CaloricPhase::Vapor;
        joules(&[basis.stream(warm, 473.15, 101_325.0, phase)]) - joules(&inlets[1..])
    };
    let each = (run.output.heat_into_unit_j - air) as f64 / used / 1e6;
    let kilogram = run.output.heat_into_unit_j as f64 / 1e6;
    println!("verdict heat: {each:.0} kJ for a mole of oxygen, {kilogram:.0} kJ for a kilogram");
    assert!((each + 387.0).abs() < 12.0, "{each}");
}

/// The Bureau's stirred stills lost half a kilogram to a kilogram from 100. Hydrogen is a third of that, and the rest is oil that the air carried off.
#[test]
fn hydrogen_alone_is_less_than_what_a_still_loses() {
    let basis = basis();
    let (_, run) = run(&basis, 2.3);
    let MaterialAmount::Attributed { bulk_umol, .. } =
        run.output.outlets[1].inventory.rows()[&BLOWN]
    else {
        panic!("an oil");
    };
    let grams = [12.011, 1.008, 32.06, 14.007, 15.999, 58.693, 50.942];
    let weight = bulk_umol.iter().zip(grams);
    let weight: f64 = weight.map(|(&umol, one)| umol as f64 * one / 1e9).sum();
    let loss = 100.0 - weight / 10.0;
    let least = plant("asphalt/bureau", "stirred_loss_least");
    println!("verdict loss: {loss:.2} kg of hydrogen from 100 kg, a still loses {least} or more");
    assert!((loss - 0.29).abs() < 0.01 && loss < least, "{loss}");
    // The card's own lines say so too, and are not put right by the balance.
    for one in &run.made {
        assert!(one.off().abs() < 1e-3, "{one:?}");
    }
}

#[test]
fn more_oxygen_than_was_tried_is_refused() {
    let basis = basis();
    let most = STIRRED_200.readings().last().unwrap().oxygen;
    assert!(blower(&basis, most).is_ok());
    for oxygen in [-0.01, most + 0.01] {
        let refused = blower(&basis, oxygen).err().map(|one| one.refusal_code());
        assert_eq!(refused, Some(Some(106)));
    }
    assert!(softens_c(most + 0.01).is_none() && softens_c(-0.01).is_none());
    // And so is more than the air holds.
    let inlets = feed(&basis, 20.0);
    let unit = blower(&basis, 2.0).unwrap();
    let refused = unit.evaluate_with_report(&basis.layout, &inlets, &[]);
    let refused = refused.expect_err("a sixth of the air");
    assert_eq!(refused.refusal_code(), Some(106), "{refused}");
}

#[test]
fn the_card_says_what_it_rests_on() {
    let card = cards().get(CARDS[4]).unwrap();
    assert_eq!(card.kind(), UnitKind::AsphaltBlow);
    let basis = basis();
    let unit = blower(&basis, 1.0).unwrap();
    assert_eq!(unit.spec().card.unit_card().id.as_str(), CARDS[4]);
}
