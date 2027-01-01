//! What the package of an equation of state admits, finds and refuses (BD-109).
//!
//! The splits and heats are held against a second Peng-Robinson equation, written for this file from the paper of 1976. Its constants are the paper's
//! rounded ones, as FrankenSim's are.

use forl_balance::IntegerApportioner;
use forl_qty::det;
use forl_stream::ComponentIx;
use forl_thermo_bridge::EnthalpyReferenceId;
use forl_thermo_bridge::gas::GasData;
use forl_thermo_bridge::package::{
    AlphaLaw, Datum, FRANKENSIM, Family, FlashCondition, FlashReceipt, FlashSpec, KijLaw,
    PhaseWeights, Phases, PrComponentParams, PrPackage, PrPairParams, Purpose, Source, Standing,
    ThermoError, ThermoReplayMode, TransferError, Uncertified, Validity, quantize_fraction,
    remapped,
};
use forl_thermo_bridge::records::{self, GAS_CONSTANT, HeatRecord};
use forl_types::{Digest32, Refusal};

const REFERENCE: EnthalpyReferenceId = EnthalpyReferenceId(Digest32::from_bytes([7; 32]));
const BOX: Validity = Validity {
    kelvin: [300.0, 600.0],
    pascal: [1e5, 6e6],
};
const KNOWN: Source = Source {
    entry: Digest32::from_bytes([1; 32]),
    uncertainty: Some(Digest32::from_bytes([2; 32])),
};
/// What the plan's second subtraction of propane's shift comes to at 3 MPa, J/mol, and the shift behind it.
const SHIFT_J_MOL: f64 = 14.2178;
const SHIFT: f64 = SHIFT_J_MOL / 3e6;

const METHANE: usize = 0;
const ETHANE: usize = 1;
const PROPANE: usize = 2;
const BUTANE: usize = 3;
const NITROGEN: usize = 4;
const SULFIDE: usize = 5;
const HYDROGEN: usize = 6;
const WATER: usize = 7;

/// Methane to n-butane, nitrogen, hydrogen sulfide, hydrogen and water, at slots 10 to 17.
fn row(which: usize) -> PrComponentParams {
    use Family::{Gas, Hydrocarbon, Hydrogen, Water};
    let gas = |name| GasData::gri30().unwrap().record(name).unwrap();
    let (family, critical_k, critical_pa, acentric, kg_mol, gas) = match which {
        METHANE => (
            Hydrocarbon,
            190.564,
            4.5992e6,
            0.011_42,
            16.042_5e-3,
            gas("CH4"),
        ),
        ETHANE => (
            Hydrocarbon,
            305.322,
            4.8722e6,
            0.099_5,
            30.069e-3,
            gas("C2H6"),
        ),
        PROPANE => (
            Hydrocarbon,
            369.89,
            4.2512e6,
            0.152_1,
            44.095_6e-3,
            gas("C3H8"),
        ),
        BUTANE => (
            Hydrocarbon,
            425.125,
            3.796e6,
            0.201,
            58.122_2e-3,
            records::butane(),
        ),
        NITROGEN => (Gas, 126.192, 3.3958e6, 0.037_2, 28.013_4e-3, gas("N2")),
        SULFIDE => (
            Gas,
            373.1,
            9.0e6,
            0.100_5,
            34.081e-3,
            records::hydrogen_sulfide(),
        ),
        HYDROGEN => (Hydrogen, 33.145, 1.2964e6, -0.219, 2.015_88e-3, gas("H2")),
        _ => (Water, 647.096, 22.064e6, 0.344_3, 18.015_27e-3, gas("H2O")),
    };
    PrComponentParams {
        slot: ComponentIx(10 + which as u32),
        family,
        critical_k,
        critical_pa,
        acentric,
        kg_mol,
        shift_m3_mol: 0.0,
        gas,
        datum: Datum::Formation(REFERENCE),
        validity: BOX,
        source: KNOWN,
    }
}

fn rows(which: &[usize]) -> Vec<PrComponentParams> {
    which.iter().map(|&i| row(i)).collect()
}

/// A heavy cut at slot 30.
fn cut(acentric: f64) -> PrComponentParams {
    PrComponentParams {
        slot: ComponentIx(30),
        critical_k: 800.0,
        critical_pa: 1.3e6,
        acentric,
        kg_mol: 0.3,
        gas: HeatRecord::line(20.0, 0.12, [280.0, 700.0]).unwrap(),
        ..row(PROPANE)
    }
}

/// ChemSep's coefficients for this equation, as `hydrocarbons` has them.
fn pair(a: usize, b: usize, value: f64) -> PrPairParams {
    PrPairParams {
        pair: [a, b].map(|i| ComponentIx(10 + i as u32)),
        law: KijLaw::Constant(value),
        validity: BOX,
        source: KNOWN,
    }
}

fn nitrogen() -> Vec<PrPairParams> {
    vec![
        pair(METHANE, NITROGEN, 0.028_9),
        pair(PROPANE, NITROGEN, 0.087_8),
        pair(BUTANE, NITROGEN, 0.071_1),
    ]
}

fn package(which: &[usize], pairs: Vec<PrPairParams>) -> PrPackage {
    PrPackage::new(REFERENCE, rows(which), pairs).unwrap()
}

fn asked(moles: &[f64], condition: FlashCondition) -> FlashSpec<'_> {
    FlashSpec {
        moles,
        condition,
        phases: Phases::VaporAndLiquid,
        purpose: Purpose::Study,
        evaluations: 1_000_000,
    }
}

fn pt(kelvin: f64, pascal: f64) -> FlashCondition {
    FlashCondition::Pt { kelvin, pascal }
}

fn ph(j_mol: f64, pascal: f64) -> FlashCondition {
    FlashCondition::Ph { j_mol, pascal }
}

/// The code and the subcase of a refusal, whose exit is the catalogue's.
fn refused<T: std::fmt::Debug>(
    result: Result<T, ThermoError>,
    exit: u8,
) -> (u16, Option<&'static str>, ThermoError) {
    let error = result.unwrap_err();
    let code = error.refusal_code().expect("a code");
    // The catalogue knows the code, its subcase and this crate as one that raises it.
    let row = Refusal::new(
        code,
        error.subcase(),
        "forl-thermo-bridge",
        error.to_string(),
    );
    assert_eq!(row.expect("registered").exit().value(), exit);
    (code, error.subcase(), error)
}

/// Fugacity coefficients and heat of one phase, from the second equation.
fn second(
    rows: &[PrComponentParams],
    kappa: &[f64],
    between: &dyn Fn(usize, usize) -> f64,
    shares: &[f64],
    [kelvin, pascal]: [f64; 2],
    liquid: bool,
) -> (Vec<f64>, f64) {
    let (r, t, p) = (GAS_CONSTANT, kelvin, pascal);
    let many = rows.len();
    let root = |i: usize| (t / rows[i].critical_k).sqrt();
    let base = |i: usize| 1.0 + kappa[i] * (1.0 - root(i));
    let strength = |i: usize| {
        0.457_24 * (r * rows[i].critical_k).powi(2) / rows[i].critical_pa * base(i).powi(2)
    };
    let slope = |i: usize| -strength(i) * kappa[i] * root(i) / (base(i) * t);
    let size = |i: usize| 0.077_80 * r * rows[i].critical_k / rows[i].critical_pa;
    let cross = |i: usize, j: usize| (1.0 - between(i, j)) * (strength(i) * strength(j)).sqrt();
    let turn =
        |i: usize, j: usize| cross(i, j) * (slope(i) / strength(i) + slope(j) / strength(j)) / 2.0;
    let all = |f: &dyn Fn(usize) -> f64| (0..many).map(|i| shares[i] * f(i)).sum::<f64>();
    let a = all(&|i| all(&|j| cross(i, j)));
    let da = all(&|i| all(&|j| turn(i, j)));
    let b = all(&size);
    let (big_a, big_b) = (a * p / (r * t).powi(2), b * p / (r * t));
    let mut z = if liquid { big_b } else { 2.0 };
    for _ in 0..500 {
        let value = ((z - (1.0 - big_b)) * z + big_a - 3.0 * big_b * big_b - 2.0 * big_b) * z
            - big_a * big_b
            + big_b * big_b
            + big_b.powi(3);
        let slope = (3.0 * z - 2.0 * (1.0 - big_b)) * z + big_a - 3.0 * big_b * big_b - 2.0 * big_b;
        z -= value / slope;
    }
    let wide = 2.0 * std::f64::consts::SQRT_2;
    let log = det::ln((z + (1.0 + wide / 2.0) * big_b) / (z + (1.0 - wide / 2.0) * big_b));
    let ln_phi = (0..many).map(|i| {
        size(i) / b * (z - 1.0)
            - det::ln(z - big_b)
            - big_a / (wide * big_b) * (2.0 * all(&|j| cross(i, j)) / a - size(i) / b) * log
            - p * rows[i].shift_m3_mol / (r * t)
    });
    let heat =
        r * t * (z - 1.0) + (t * da - a) / (wide * b) * log - p * all(&|i| rows[i].shift_m3_mol);
    (
        ln_phi.collect(),
        heat + all(&|i| rows[i].gas.enthalpy(t).unwrap()),
    )
}

fn kappa_76(acentric: f64) -> f64 {
    0.374_64 + acentric * (1.542_26 - 0.269_92 * acentric)
}

fn kappa_78(acentric: f64) -> f64 {
    0.379_642 + acentric * (1.485_03 + acentric * (-0.164_423 + acentric * 0.016_666))
}

/// Both phases of a receipt balance in the second equation, and its heat is the receipt's.
fn balances(
    rows: &[PrComponentParams],
    kappa: &[f64],
    between: &dyn Fn(usize, usize) -> f64,
    feed: &[f64],
    found: &FlashReceipt,
) {
    assert_eq!(found.standing, Standing::Both, "{found:?}");
    let at = [found.kelvin, found.pascal];
    let (below, wet) = second(rows, kappa, between, &found.liquid_shares, at, true);
    let (above, dry) = second(rows, kappa, between, &found.vapor_shares, at, false);
    for i in 0..rows.len() {
        let liquid = det::ln(found.liquid_shares[i]) + below[i];
        let vapor = det::ln(found.vapor_shares[i]) + above[i];
        assert!((liquid - vapor).abs() < 1e-8, "{i}: {liquid} {vapor}");
    }
    let kg_mol: f64 = feed.iter().zip(rows).map(|(x, row)| x * row.kg_mol).sum();
    let heat = (1.0 - found.vapor) * wet + found.vapor * dry;
    let miss = (heat - found.j_mol.unwrap()) / kg_mol;
    assert!(miss.abs() < 0.1, "{miss} J/kg");
    assert!(found.closure < 1e-10, "{}", found.closure);
}

fn zero(_: usize, _: usize) -> f64 {
    0.0
}

const LIGHT: [usize; 4] = [METHANE, PROPANE, BUTANE, NITROGEN];
const FEED: [f64; 4] = [0.25, 0.4, 0.3, 0.05];

fn light_pair(i: usize, j: usize) -> f64 {
    match (i.min(j), i.max(j)) {
        (0, 3) => 0.028_9,
        (1, 3) => 0.087_8,
        (2, 3) => 0.071_1,
        _ => 0.0,
    }
}

#[test]
fn a_split_and_its_heat_are_those_of_a_second_equation() {
    let light = package(&LIGHT, nitrogen());
    let kappa: Vec<f64> = rows(&LIGHT).iter().map(|r| kappa_76(r.acentric)).collect();
    for (kelvin, pascal) in [
        (300.0, 1e6),
        (310.0, 3e6),
        (320.0, 3e6),
        (330.0, 3e6),
        (325.0, 2e6),
    ] {
        let found = light.flash(&asked(&FEED, pt(kelvin, pascal))).unwrap();
        balances(&rows(&LIGHT), &kappa, &light_pair, &FEED, &found);
        let part: f64 = FEED.iter().zip(&found.recovered).map(|(z, r)| z * r).sum();
        assert!((part - found.vapor).abs() < 1e-10);
        assert!(found.qualified().is_ok());
        // Six pairs, of which three are measured: the rest are hydrocarbons among themselves.
        assert_eq!(found.assumed.len(), 3, "{:?}", found.assumed);
    }
}

#[test]
fn a_mixture_is_found_again_by_its_heat() {
    let light = package(&LIGHT, nitrogen());
    let kg_mol: f64 = FEED
        .iter()
        .zip(rows(&LIGHT))
        .map(|(x, r)| x * r.kg_mol)
        .sum();
    for kelvin in [300.0, 315.0, 345.0, 420.0, 600.0] {
        let there = light.flash(&asked(&FEED, pt(kelvin, 2.5e6))).unwrap();
        let heat = there.j_mol.unwrap();
        let back = light.flash(&asked(&FEED, ph(heat, 2.5e6))).unwrap();
        assert!(
            (back.kelvin - kelvin).abs() < 1e-4,
            "{kelvin} {}",
            back.kelvin
        );
        assert!((back.vapor - there.vapor).abs() < 1e-6);
        assert!((back.residual_j_mol / kg_mol).abs() < 0.1);
        let by_mass = FlashCondition::PhMass {
            j_kg: heat / kg_mol,
            pascal: 2.5e6,
        };
        let again = light.flash(&asked(&FEED, by_mass)).unwrap();
        assert!((again.kelvin - back.kelvin).abs() < 1e-4);
    }
}

/// Where the second equation has propane boiling at a pressure, with its heats as a liquid and as a vapor.
fn boils(pascal: f64) -> (f64, f64, f64) {
    let propane = rows(&[PROPANE]);
    let kappa = [kappa_76(propane[0].acentric)];
    let side = |kelvin, liquid| second(&propane, &kappa, &zero, &[1.0], [kelvin, pascal], liquid);
    let (mut low, mut high) = (300.0, 369.0);
    for _ in 0..200 {
        let middle = f64::midpoint(low, high);
        if side(middle, true).0[0] < side(middle, false).0[0] {
            low = middle;
        } else {
            high = middle;
        }
    }
    (low, side(low, true).1, side(low, false).1)
}

#[test]
fn a_pure_substance_boils_at_one_temperature_with_any_part_of_it_vapor() {
    let propane = package(&[PROPANE], vec![]);
    let kg = row(PROPANE).kg_mol;
    for pascal in [1.2e6, 2e6, 3e6] {
        let (kelvin, wet, dry) = boils(pascal);
        for part in [0.0, 1e-4, 0.4, 0.75, 1.0] {
            let target = wet + part * (dry - wet);
            let found = propane.flash(&asked(&[2.0], ph(target, pascal))).unwrap();
            assert!(
                (found.kelvin - kelvin).abs() < 1e-5,
                "{} {kelvin}",
                found.kelvin
            );
            assert!((found.vapor - part).abs() < 1e-5, "{} {part}", found.vapor);
            assert!((found.residual_j_mol / kg).abs() < 0.1);
        }
        // Beside the boiling point there is one phase, however near.
        for (away, standing) in [
            (-800.0, Standing::Liquid),
            (-1.0, Standing::Liquid),
            (1.0, Standing::Vapor),
            (4_000.0, Standing::Vapor),
        ] {
            let target = if away < 0.0 { wet + away } else { dry + away };
            let found = propane.flash(&asked(&[1.0], ph(target, pascal))).unwrap();
            assert_eq!(found.standing, standing, "{away} {found:?}");
            assert!((found.kelvin - kelvin) * away > 0.0);
            assert!((found.j_mol.unwrap() - target).abs() / kg < 0.1);
        }
    }
    // Colder than the package goes, and hotter.
    for heat in [-200_000.0, 0.0] {
        let (code, _, error) = refused(propane.flash(&asked(&[1.0], ph(heat, 2e6))), 3);
        assert_eq!(code, 923);
        let ThermoError::NotBracketed { target, supported } = error else {
            panic!("{error:?}")
        };
        assert!(target == heat && supported[0] < supported[1]);
        assert!(heat < supported[0] || heat > supported[1]);
    }
}

#[test]
fn a_shift_of_the_volume_is_taken_off_once() {
    let shifted = PrComponentParams {
        shift_m3_mol: SHIFT,
        ..row(PROPANE)
    };
    let shifted = PrPackage::new(REFERENCE, vec![shifted], vec![]).unwrap();
    let plain = package(&[PROPANE], vec![]);
    for kelvin in [320.0, 400.0] {
        let spec = asked(&[1.0], pt(kelvin, 3e6));
        let [with, without] = [&shifted, &plain].map(|p| p.flash(&spec).unwrap());
        let taken = without.j_mol.unwrap() - with.j_mol.unwrap();
        assert!((taken - SHIFT_J_MOL).abs() < 1e-6, "{taken}");
        // Whoever takes it off again asks for another state, and misses by 322 J/kg.
        let twice = ph(with.j_mol.unwrap() - 3e6 * SHIFT, 3e6);
        let wrong = shifted.flash(&asked(&[1.0], twice)).unwrap();
        let miss = (wrong.j_mol.unwrap() - with.j_mol.unwrap()) / row(PROPANE).kg_mol;
        assert!((miss + 322.43).abs() < 0.1, "{miss}");
        assert!((wrong.kelvin - kelvin).abs() > 0.05);
    }
    // In a mixture too, and it leaves the split where it was.
    let mut with = rows(&LIGHT);
    for (row, shift) in with.iter_mut().zip([-5e-6, SHIFT, 6e-6, -4e-6]) {
        row.shift_m3_mol = shift;
    }
    let kappa: Vec<f64> = with.iter().map(|r| kappa_76(r.acentric)).collect();
    let mixed = PrPackage::new(REFERENCE, with.clone(), nitrogen()).unwrap();
    let spec = asked(&FEED, pt(320.0, 3e6));
    let found = mixed.flash(&spec).unwrap();
    balances(&with, &kappa, &light_pair, &FEED, &found);
    let before = package(&LIGHT, nitrogen()).flash(&spec).unwrap();
    assert!((found.vapor - before.vapor).abs() < 1e-9);
}

#[test]
fn a_heavy_cut_follows_the_law_of_1978_and_nobody_vouches_for_it() {
    for (acentric, kappa, other) in [
        (0.6, 1.215_07, 0.610_07),
        (1.0, 1.716_92, 1.071_13),
        (1.5, 2.293_48, 1.830_8),
    ] {
        assert!((kappa_78(acentric) - kappa).abs() < 5e-6);
        assert!(
            (remapped(acentric) - other).abs() < 5e-5,
            "{}",
            remapped(acentric)
        );
        assert!((kappa_76(remapped(acentric)) - kappa_78(acentric)).abs() < 1e-14);

        let mut two = rows(&[PROPANE]);
        two.push(cut(acentric));
        let heavy = PrPackage::new(REFERENCE, two.clone(), vec![]).unwrap();
        assert_eq!(heavy.alpha_laws(), [AlphaLaw::Pr76, AlphaLaw::Pr78Remap]);
        let feed = [0.6, 0.4];
        let found = heavy.flash(&asked(&feed, pt(400.0, 1e6))).unwrap();
        let kappa = [kappa_76(two[0].acentric), kappa_78(acentric)];
        balances(&two, &kappa, &zero, &feed, &found);
        assert_eq!(found.uncertified, [Uncertified::HeavyCut(ComponentIx(30))]);
        assert_eq!(refused(found.qualified(), 3).0, 926);
        // Without the cut the same package is as good as any.
        let light = heavy.flash(&asked(&[1.0, 0.0], pt(400.0, 1e6))).unwrap();
        assert!(light.qualified().is_ok() && light.recovered == [1.0, 0.0]);
    }
    let beyond = PrPackage::new(REFERENCE, vec![cut(1.6)], vec![]);
    assert_eq!(refused(beyond, 3).0, 921);
    let edge = PrPackage::new(REFERENCE, vec![cut(0.49)], vec![]).unwrap();
    assert_eq!(edge.alpha_laws(), [AlphaLaw::Pr76]);
}

#[test]
fn hydrogen_and_water_are_told_and_a_third_phase_is_refused() {
    let hydrogen = package(
        &[PROPANE, HYDROGEN],
        vec![pair(PROPANE, HYDROGEN, -0.131_1)],
    );
    for (share, rich) in [(0.01, false), (0.011, true), (0.7, true)] {
        let feed = [1.0 - share, share];
        let found = hydrogen.flash(&asked(&feed, pt(450.0, 1e6))).unwrap();
        let expected = if rich {
            vec![Uncertified::HydrogenRich]
        } else {
            vec![]
        };
        assert_eq!(found.uncertified, expected);
        assert_eq!(found.qualified().is_err(), rich);
    }
    let wet = package(&[PROPANE, WATER], vec![pair(PROPANE, WATER, 0.5)]);
    let found = wet.flash(&asked(&[0.98, 0.02], pt(450.0, 1e6))).unwrap();
    assert_eq!(found.uncertified, [Uncertified::Water(ComponentIx(17))]);
    let third = FlashSpec {
        phases: Phases::AndAThird,
        ..asked(&[0.98, 0.02], pt(450.0, 1e6))
    };
    assert_eq!(refused(wet.flash(&third), 3).0, 921);
}

#[test]
fn a_gas_needs_a_measured_coefficient_and_a_hydrocarbon_does_not() {
    let sour = [ETHANE, PROPANE, SULFIDE];
    let feed = [0.3, 0.5, 0.2];
    let spec = asked(&feed, pt(305.0, 2e6));
    let missing = package(&sour, vec![pair(ETHANE, SULFIDE, 0.095_2)]);
    let (code, _, error) = refused(missing.flash(&spec), 5);
    let named = [ComponentIx(12), ComponentIx(15)];
    assert_eq!((code, error), (927, ThermoError::PairUnsourced(named)));
    // Without propane nobody asks for that pair.
    let without = asked(&[0.6, 0.0, 0.4], pt(305.0, 2e6));
    assert!(missing.flash(&without).is_ok());

    // A measured zero counts, and is another number than the real one.
    let known = |value| {
        let pairs = vec![
            pair(ETHANE, SULFIDE, 0.095_2),
            pair(PROPANE, SULFIDE, value),
        ];
        package(&sour, pairs).flash(&spec).unwrap()
    };
    let (measured, none) = (known(0.087_8), known(0.0));
    assert!(measured.qualified().is_ok() && none.qualified().is_ok());
    assert_eq!(measured.assumed, [[ComponentIx(11), ComponentIx(12)]]);
    assert!((measured.vapor - none.vapor).abs() > 1e-3);

    // The order of the components is no part of the answer.
    let turned = sour.iter().rev().enumerate();
    let turned: Vec<_> = turned
        .map(|(place, &i)| PrComponentParams {
            slot: ComponentIx(place as u32),
            ..row(i)
        })
        .collect();
    let at = |a: u32, b: u32, value| PrPairParams {
        pair: [ComponentIx(a), ComponentIx(b)],
        ..pair(0, 1, value)
    };
    let pairs = vec![at(0, 1, 0.087_8), at(0, 2, 0.095_2)];
    let turned = PrPackage::new(REFERENCE, turned, pairs).unwrap();
    let turned = turned
        .flash(&asked(&[0.2, 0.5, 0.3], pt(305.0, 2e6)))
        .unwrap();
    assert!((turned.vapor - measured.vapor).abs() < 1e-9);
    for (a, b) in turned.vapor_shares.iter().rev().zip(&measured.vapor_shares) {
        assert!((a - b).abs() < 1e-9);
    }
}

#[test]
fn a_coefficient_that_changes_with_temperature_splits_and_knows_no_heat() {
    let law = |law| {
        let row = PrPairParams {
            law,
            ..pair(PROPANE, NITROGEN, 0.0)
        };
        package(&[PROPANE, NITROGEN], vec![row])
    };
    let line = law(KijLaw::LinearInT {
        at_k: 300.0,
        value: 0.026,
        per_k: 2e-4,
    });
    let spec = asked(&[0.8, 0.2], pt(320.0, 3e6));
    let found = line.flash(&spec).unwrap();
    let fixed = law(KijLaw::Constant(0.03)).flash(&spec).unwrap();
    assert_eq!(found.standing, Standing::Both);
    assert_eq!(found.vapor_shares, fixed.vapor_shares);
    assert_eq!((found.j_mol, fixed.j_mol.is_some()), (None, true));
    let slots = [ComponentIx(12), ComponentIx(14)];
    assert_eq!(found.uncertified, [Uncertified::TemperatureLaw(slots)]);
    let heat = asked(&[0.8, 0.2], ph(fixed.j_mol.unwrap(), 3e6));
    assert_eq!(refused(line.flash(&heat), 3).0, 926);
}

#[test]
fn outside_of_a_row_the_variable_the_model_and_the_range_are_named() {
    let light = package(&LIGHT, nitrogen());
    let named = |result: Result<FlashReceipt, _>| {
        let (code, _, error) = refused(result, 3);
        assert_eq!(code, 106);
        let ThermoError::OutsideValidity {
            variable,
            supported,
            model,
            ..
        } = error
        else {
            panic!("{error:?}")
        };
        assert_eq!(model, "Peng-Robinson 1976");
        (variable, supported)
    };
    let cold = light.flash(&asked(&FEED, pt(299.9, 1e6)));
    assert_eq!(named(cold), ("temperature_k", [300.0, 600.0]));
    let thin = light.flash(&asked(&FEED, pt(350.0, 9.9e4)));
    assert_eq!(named(thin), ("pressure_pa", [1e5, 6e6]));

    // A pair's range counts as much as a component's, and only where both are there.
    let mut pairs = nitrogen();
    pairs[0].validity.kelvin = [310.0, 400.0];
    pairs[1].validity.pascal = [2e5, 4e6];
    let narrow = package(&LIGHT, pairs);
    let warm = narrow.flash(&asked(&FEED, pt(401.0, 1e6)));
    assert_eq!(named(warm), ("temperature_k", [310.0, 400.0]));
    let dense = narrow.flash(&asked(&FEED, pt(350.0, 5e6)));
    assert_eq!(named(dense), ("pressure_pa", [2e5, 4e6]));
    let without = [0.25, 0.4, 0.35, 0.0];
    assert!(narrow.flash(&asked(&without, pt(401.0, 5e6))).is_ok());

    // Each component's own range counts, wherever it stands, and so does that of its record of heat.
    for which in 0..2 {
        let mut two = rows(&[PROPANE, BUTANE]);
        two[which].validity.kelvin = [320.0, 500.0];
        two[1 - which].gas = HeatRecord::line(8.0, 0.01, [280.0, 450.0]).unwrap();
        let two = PrPackage::new(REFERENCE, two, vec![]).unwrap();
        let hot = two.flash(&asked(&[0.5, 0.5], pt(470.0, 1e6)));
        assert_eq!(named(hot), ("temperature_k", [320.0, 450.0]));
    }

    let crowd = |many: u32| {
        let each = (0..many).map(|i| PrComponentParams {
            slot: ComponentIx(i),
            ..row(PROPANE)
        });
        PrPackage::new(REFERENCE, each.collect(), vec![])
    };
    assert!(crowd(64).is_ok());
    let (code, _, error) = refused(crowd(65), 3);
    assert_eq!(code, 106);
    assert!(
        error.to_string().contains("components 65 outside [1, 64]"),
        "{error}"
    );
}

#[test]
fn a_package_counts_heat_from_one_reference() {
    let with = |datum: Datum| {
        let mut two = rows(&[METHANE, PROPANE]);
        two[1].datum = datum;
        let (code, subcase, error) = refused(PrPackage::new(REFERENCE, two, vec![]), 5);
        assert!(
            matches!(error, ThermoError::ForeignDatum { slot: Some(slot), .. } if slot.0 == 12)
        );
        (code, subcase)
    };
    let foreign = EnthalpyReferenceId(Digest32::from_bytes([8; 32]));
    let subcase = Some("energy_reference_mismatch");
    assert_eq!(with(Datum::Formation(foreign)), (924, subcase));
    assert_eq!(with(Datum::SensibleOnly { zero_k: 298.15 }), (924, None));
    let label = "NASA-TP-2002-211556-reference-elements-298.15K-1bar".to_owned();
    assert_eq!(with(Datum::Named(label)), (924, None));
}

#[test]
fn a_decision_wants_to_know_how_sure_every_number_is() {
    let silent = Source {
        uncertainty: None,
        ..KNOWN
    };
    let decide = |moles| FlashSpec {
        purpose: Purpose::Decision,
        ..asked(moles, pt(350.0, 1e6))
    };
    let sure = package(&LIGHT, nitrogen());
    assert!(sure.flash(&decide(&FEED)).is_ok());

    let mut unsure = rows(&LIGHT);
    unsure[1].source = silent;
    let unsure = PrPackage::new(REFERENCE, unsure, nitrogen()).unwrap();
    assert!(
        unsure.flash(&asked(&FEED, pt(350.0, 1e6))).is_ok(),
        "a study may"
    );
    let (code, _, error) = refused(unsure.flash(&decide(&FEED)), 3);
    let propane = vec![ComponentIx(12)];
    assert_eq!(
        (code, error),
        (203, ThermoError::UncertaintyUnknown(propane))
    );
    assert!(unsure.flash(&decide(&[0.4, 0.0, 0.5, 0.1])).is_ok());

    let mut pairs = nitrogen();
    pairs[2].source = silent;
    let error = package(&LIGHT, pairs).flash(&decide(&FEED)).unwrap_err();
    let both = vec![ComponentIx(13), ComponentIx(14)];
    assert_eq!(error, ThermoError::UncertaintyUnknown(both));
}

#[test]
fn near_a_critical_point_and_out_of_work_there_is_no_answer() {
    let propane = package(&[PROPANE], vec![]);
    let critical = propane.flash(&asked(&[1.0], pt(369.95, 4.2535e6)));
    assert_eq!(refused(critical, 3).0, 922);
    // A little further off there is one again.
    assert!(propane.flash(&asked(&[1.0], pt(385.0, 4.2535e6))).is_ok());

    let light = package(&LIGHT, nitrogen());
    let enough = light
        .flash(&asked(&FEED, pt(320.0, 3e6)))
        .unwrap()
        .evaluations;
    let with = |evaluations| FlashSpec {
        evaluations,
        ..asked(&FEED, pt(320.0, 3e6))
    };
    assert!(light.flash(&with(enough)).is_ok());
    for few in [0, 1, enough - 1] {
        let (code, _, error) = refused(light.flash(&with(few)), 4);
        assert_eq!(
            (code, error),
            (903, ThermoError::WorkExhausted { evaluations: few })
        );
    }
    let boiling = FlashSpec {
        evaluations: 20,
        ..asked(&[1.0], ph(-95_000.0, 2e6))
    };
    assert_eq!(refused(propane.flash(&boiling), 4).0, 903);
}

#[test]
fn a_receipt_names_what_it_came_from() {
    let light = package(&LIGHT, nitrogen());
    let spec = asked(&FEED, pt(320.0, 3e6));
    let found = light.flash(&spec).unwrap();
    assert_eq!(light.flash(&spec).unwrap().digest(), found.digest());
    assert_eq!(found.package, light.digest());
    assert_eq!(found.scope.host, forl_types::HostScope::OneHost);
    assert!(include_str!("../Cargo.toml").contains(&format!("rev = \"{FRANKENSIM}\"")));

    // Two machines may differ in these. The weights are what a replay goes by.
    let weights = found.weights(1 << 40).unwrap();
    println!(
        "case {{\"package\": \"{}\", \"flash\": \"{}\", \"weights\": \"{}\"}}",
        found.package,
        found.digest(),
        weights.digest()
    );

    // Each number and each source of a row is in the package's name.
    let mut names = vec![light.digest()];
    let mut change = |edit: &dyn Fn(&mut PrComponentParams)| {
        let mut other = rows(&LIGHT);
        edit(&mut other[2]);
        let other = PrPackage::new(REFERENCE, other, nitrogen()).unwrap();
        names.push(other.digest());
    };
    change(&|r| r.critical_k += 1e-9);
    change(&|r| r.critical_pa += 1.0);
    change(&|r| r.acentric += 1e-9);
    change(&|r| r.kg_mol += 1e-12);
    change(&|r| r.shift_m3_mol = 1e-12);
    change(&|r| r.gas = r.gas.raised(1e-3));
    change(&|r| r.validity.kelvin[1] = 599.0);
    change(&|r| r.source.entry = Digest32::from_bytes([3; 32]));
    change(&|r| r.source.uncertainty = None);
    change(&|r| r.family = Family::Gas);
    let mut pairs = nitrogen();
    pairs[1].law = KijLaw::Constant(0.087_9);
    names.push(package(&LIGHT, pairs).digest());
    names.push(package(&LIGHT, vec![]).digest());
    let many = names.len();
    names.sort_unstable_by_key(|name| *name.as_bytes());
    names.dedup();
    assert_eq!((names.len(), many), (13, 13));

    // Numbers from another source give the same split and another receipt.
    let mut other = rows(&LIGHT);
    other[0].source.uncertainty = None;
    let other = PrPackage::new(REFERENCE, other, nitrogen()).unwrap();
    let same = other.flash(&spec).unwrap();
    assert_eq!(same.recovered, found.recovered);
    assert_ne!(same.digest(), found.digest());

    // It comes out the same however many are at work.
    let expected = found.digest();
    for workers in [1, 2, 4, 8] {
        std::thread::scope(|scope| {
            let each = (0..workers).map(|_| scope.spawn(|| light.flash(&spec).unwrap().digest()));
            let each: Vec<_> = each.collect();
            for one in each {
                assert_eq!(one.join().unwrap(), expected);
            }
        });
    }
}

#[test]
fn whole_numbers_part_an_inventory_and_a_replay_asks_no_equation() {
    // Halves of an odd number: binary64 would give both sides 2^53.
    let half = PrPackage::new(REFERENCE, rows(&[PROPANE]), vec![]).unwrap();
    let (_, wet, dry) = boils(2e6);
    let mut found = half
        .flash(&asked(&[1.0], ph(f64::midpoint(wet, dry), 2e6)))
        .unwrap();
    found.recovered = vec![0.5];
    let slot = ComponentIx(12);
    let odd = (1i128 << 54) - 1;
    let parted = found.weights(2).unwrap();
    let parted = parted
        .transfer(&IntegerApportioner, &[(slot, odd)])
        .unwrap();
    assert_eq!(
        (parted[0].liquid, parted[0].vapor),
        (9_007_199_254_740_992, 9_007_199_254_740_991)
    );
    let nearest: Vec<u64> = [0.0, 0.25, 0.5, 0.75, 1.0]
        .iter()
        .map(|&part| quantize_fraction(part, 2))
        .collect();
    assert_eq!(nearest, [0, 0, 1, 2, 2]);

    let light = package(&LIGHT, nitrogen());
    let spec = asked(&FEED, pt(320.0, 3e6));
    let parts = 1 << 40;
    let fresh = light
        .weights(&spec, parts, ThermoReplayMode::Recompute)
        .unwrap();
    let stock: Vec<_> = [(10, 1), (12, 0), (13, -17), (14, i128::from(i64::MAX))]
        .map(|(slot, amount)| (ComponentIx(slot), amount))
        .to_vec();
    let once = fresh.transfer(&IntegerApportioner, &stock).unwrap();
    for (one, (slot, amount)) in once.iter().zip(&stock) {
        assert_eq!((one.slot, one.liquid + one.vapor), (*slot, *amount));
    }
    let nitrogen_part = once[3].vapor as f64 / i64::MAX as f64;
    let receipt = light.flash(&spec).unwrap();
    assert!((nitrogen_part - receipt.recovered[3]).abs() < 1e-11);

    // The replay has no work to spend, and gives the same bytes.
    let record = fresh.encode();
    let idle = FlashSpec {
        evaluations: 0,
        ..spec
    };
    let recorded = |receipt, weights| {
        light.weights(
            &idle,
            parts,
            ThermoReplayMode::Recorded { receipt, weights },
        )
    };
    let again = recorded(receipt.digest(), &record).unwrap();
    assert_eq!(
        (again.encode(), again.digest()),
        (record.clone(), fresh.digest())
    );
    assert_eq!(again.transfer(&IntegerApportioner, &stock).unwrap(), once);
    let recompute = light.weights(&idle, parts, ThermoReplayMode::Recompute);
    assert_eq!(refused(recompute, 4).0, 903);

    // Another flash, another card and a damaged record are none.
    assert!(recorded(Digest32::from_bytes([9; 32]), &record).is_err());
    let other = ThermoReplayMode::Recorded {
        receipt: receipt.digest(),
        weights: &record,
    };
    assert!(light.weights(&idle, parts + 1, other).is_err());
    for end in 0..record.len() {
        // A record that ends with a whole row is one of fewer components.
        let whole = end >= 40 && (end - 40) % 12 == 0;
        assert_eq!(PhaseWeights::decode(&record[..end]).is_ok(), whole, "{end}");
    }
    let mut heavy = record.clone();
    heavy[44..52].copy_from_slice(&(parts + 1).to_le_bytes());
    assert!(PhaseWeights::decode(&heavy).is_err(), "more than all of it");
    let mut turned = record.clone();
    turned[40..44].copy_from_slice(&99u32.to_le_bytes());
    assert!(PhaseWeights::decode(&turned).is_err(), "slots out of order");
    let foreign = fresh.transfer(&IntegerApportioner, &[(ComponentIx(11), 5)]);
    assert_eq!(foreign, Err(TransferError::NoWeight(ComponentIx(11))));
    assert!(receipt.weights(0).is_err());
}

#[test]
fn a_hundred_thousand_splits_lose_nothing() {
    let propane = package(&[PROPANE], vec![]);
    let mut found = propane.flash(&asked(&[1.0], pt(400.0, 1e6))).unwrap();
    let mut state = 0x0109_u64;
    let mut draw = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        state ^ (state >> 29)
    };
    for _ in 0..100_000 {
        let part = (draw() >> 11) as f64 / (1u64 << 53) as f64;
        let parts = draw() | 1;
        let amount = i128::from(draw() as i64);
        found.recovered = vec![part];
        let weights = found.weights(parts).unwrap();
        let split = weights.transfer(&IntegerApportioner, &[(ComponentIx(12), amount)]);
        let split = &split.unwrap()[0];
        assert_eq!(split.liquid + split.vapor, amount);
        assert!(
            (split.vapor as f64 - amount as f64 * part).abs()
                <= 1.0 + (amount as f64).abs() * 1e-15 + 1.0
        );
    }
}

#[test]
fn what_is_no_package_and_no_question_is_refused() {
    let bad = |rows, pairs| {
        let error = PrPackage::new(REFERENCE, rows, pairs).unwrap_err();
        assert!(matches!(error, ThermoError::Malformed(_)), "{error:?}");
    };
    bad(rows(&[PROPANE, METHANE]), vec![]);
    bad(rows(&[PROPANE, PROPANE]), vec![]);
    bad(rows(&LIGHT), vec![pair(METHANE, ETHANE, 0.0)]);
    bad(rows(&LIGHT), vec![pair(NITROGEN, METHANE, 0.0)]);
    let twice = pair(METHANE, NITROGEN, 0.0);
    bad(rows(&LIGHT), vec![twice, twice]);
    bad(rows(&LIGHT), vec![pair(METHANE, NITROGEN, f64::NAN)]);
    let mut nothing = row(PROPANE);
    nothing.critical_pa = 0.0;
    bad(vec![nothing], vec![]);
    let mut backwards = row(PROPANE);
    backwards.validity.kelvin = [600.0, 300.0];
    bad(vec![backwards], vec![]);

    let light = package(&LIGHT, nitrogen());
    let none: [&[f64]; 5] = [
        &[],
        &[1.0; 3],
        &[0.0; 4],
        &[1.0, -0.1, 1.0, 1.0],
        &[1.0, f64::INFINITY, 1.0, 1.0],
    ];
    for moles in none {
        let error = light.flash(&asked(moles, pt(350.0, 1e6))).unwrap_err();
        assert!(matches!(error, ThermoError::Malformed(_)), "{error:?}");
        assert_eq!(error.refusal_code(), None);
    }
    let error = light.flash(&asked(&FEED, ph(f64::NAN, 1e6))).unwrap_err();
    assert!(matches!(error, ThermoError::Malformed(_)));
}
