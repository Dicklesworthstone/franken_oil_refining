//! BD-360: the protocols of D5191, D4737, D613 and D6890 report what was measured and what is registered, each under its own key, and say
//! nothing where they do not reach. The measured numbers are in `tests/fixtures/bd_360/measured`, each with its source, and the blends that
//! `forl-tankage`'s ledger made are in `tests/fixtures/bd_360/blends`.

mod support;

use forl_basis::{ComponentIx, ComponentKind, ComponentLayout};
use forl_claim::{
    Additive, Claim, MeasurementStatus, MethodObservable, MethodResult, MethodStandard,
    ObservableQuantity, SubjectWorld,
};
use forl_lab::protocol::{CetaneIndex, DryVapour, EngineNumber, Liquid, Liquids, VapourIndex};
use forl_lab::{Knowns, LabError, Laboratory, Part, ProtocolModel, Sample, SealBook, VirtualLab};
use forl_stream::{AtomicWeights, MaterialAmount, StreamInventory};
use forl_types::{DependencyRef, Digest32, ReferenceKind, SimTimeNs, SpeciesToken};
use std::collections::BTreeMap;
use support::*;

const DISTILLATES: &str =
    include_str!("../../../tests/fixtures/bd_360/measured/venezuela_cetane.tsv");
const WHOLE_OILS: &str = include_str!("../../../tests/fixtures/bd_360/measured/swri_cetane.tsv");
const ETHANOL: &str = include_str!("../../../tests/fixtures/bd_360/measured/ethanol_d5191.tsv");

/// The laboratory for diesel: the index from measured numbers, and both engines.
fn diesel_lab() -> Laboratory {
    lab(vec![
        Box::new(CetaneIndex::of_measured(method(MethodStandard::AstmD4737ProcA)).unwrap()),
        Box::new(EngineNumber::new(method(MethodStandard::AstmD613)).unwrap()),
        Box::new(EngineNumber::new(method(MethodStandard::AstmD6890)).unwrap()),
    ])
}

fn gasoline_lab() -> Laboratory {
    let model = VapourIndex::new(method(MethodStandard::AstmD5191)).unwrap();
    lab(vec![Box::new(model)])
}

/// A material of components by their atoms (C, H, O) and how many µmol there are of each.
fn material(of: &[(&str, [u16; 3], i64)]) -> (ComponentLayout, StreamInventory) {
    let named = |text| ReferenceKind::parse(text).unwrap();
    let digest = Digest32::of("test.basis", b"one");
    let card = DependencyRef {
        kind: named("basis"),
        digest,
    };
    let slot = |(at, &(name, [c, h, o], _)): (usize, &(&str, [u16; 3], i64))| {
        let atoms = [(1, h), (6, c), (8, o)];
        let atoms = atoms.into_iter().filter(|(_, count)| *count > 0);
        let kind = ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse(name).unwrap(),
            standard_state: named("liquid"),
            atoms: atoms.collect(),
        };
        (ComponentIx(at as u32), kind)
    };
    let layout = ComponentLayout::new(card, of.iter().enumerate().map(slot).collect()).unwrap();
    let row = |(at, &(.., umol)): (usize, &(&str, [u16; 3], i64))| {
        let carry_nmol = 0;
        (
            ComponentIx(at as u32),
            MaterialAmount::Species { umol, carry_nmol },
        )
    };
    let rows: Vec<_> = of.iter().enumerate().map(row).collect();
    let stream = StreamInventory::new(&layout, rows, []).unwrap();
    (layout, stream)
}

fn liquids(layout: &ComponentLayout, of: &[Liquid]) -> Liquids {
    let cards = of.iter().enumerate();
    let cards = cards.map(|(at, liquid)| (ComponentIx(at as u32), *liquid));
    Liquids::new(layout.clone(), support::weights(), cards.collect()).unwrap()
}

/// A diesel whose four numbers give ORC-09's second answer, blended from two parts with their own engine numbers.
fn diesel(material: &StreamInventory) -> Sample<'_> {
    let part = |name: &str, litres, number, derived| Part {
        name: name.into(),
        litres,
        ethanol: 0.0,
        known: known([
            ("cetane_number", number),
            ("derived_cetane_number", derived),
        ]),
    };
    Sample {
        known: distilled([840.0, 220.0, 270.0, 330.0]),
        parts: vec![
            part("straight-run", 60_000.0, 52.0, 53.0),
            part("cycle-oil", 20_000.0, 24.0, 26.0),
        ],
        ..sample(material)
    }
}

fn nothing() -> StreamInventory {
    material(&[("C5H12", [5, 12, 0], 0)]).1
}

/// A control liquid: its name, its card, its atoms, and the limits of its total pressure, kPa.
fn controls() -> Vec<(&'static str, Liquid, [u16; 3], [f64; 2])> {
    let rows = measured(CONTROLS);
    let read = |row: &BTreeMap<&'static str, &'static str>| {
        let of = |name| number(row, name);
        let antoine = |[a, b, c]: [f64; 3], kelvin: f64| 100.0 * 10f64.powf(a - b / (kelvin + c));
        let cold = antoine(["cold_a", "cold_b", "cold_c"].map(of), 273.15);
        let warm = ["warm_a", "warm_b", "warm_c"].map(of);
        let [a, b, c] = warm;
        let boils = b / (a - (1.013_25f64).log10()) - c - 273.15;
        let liquid = Liquid {
            g_per_mol: 12.011 * of("carbon") + 1.008 * of("hydrogen"),
            kg_m3: 660.0,
            kpa: [cold, antoine(warm, 310.928)],
            boils_c: [boils, boils],
        };
        let atoms = [of("carbon") as u16, of("hydrogen") as u16, 0];
        let limits = ["low_psia", "high_psia"].map(|name| of(name) * KPA_PER_PSI);
        (row["liquid"], liquid, atoms, limits)
    };
    rows.iter().map(read).collect()
}

/// What D5191 would report of these amounts of liquids, whose equilibrium pressure is as if nothing disturbed them, and that pressure.
fn evaporated(of: &[(Liquid, [u16; 3], i64)]) -> (Claim<MethodObservable>, f64) {
    let named = ["C5H12", "C6H14", "C7H16"];
    let rows: Vec<_> = of
        .iter()
        .zip(named)
        .map(|(of, name)| (name, of.1, of.2))
        .collect();
    let (layout, stream) = material(&rows);
    let cards: Vec<_> = of.iter().map(|of| of.0).collect();
    let all: f64 = of.iter().map(|of| of.2 as f64).sum();
    let pressure = of.iter().map(|of| of.0.kpa[1] * of.2 as f64 / all).sum();
    let model = DryVapour::new(method(MethodStandard::AstmD5191), liquids(&layout, &cards));
    let sample = Sample {
        known: known([(DryVapour::EQUILIBRIUM, pressure)]),
        ..sample(&stream)
    };
    let lab = lab(vec![Box::new(model.unwrap())]);
    let claim = lab.predict(&sample, &key(MethodStandard::AstmD5191));
    (claim.unwrap(), pressure)
}

#[test]
fn control_liquids_come_out_within_the_limits_that_a_laboratory_checks() {
    let mut caught = Vec::new();
    for (name, liquid, atoms, [low, high]) in controls() {
        let (claim, pressure) = evaporated(&[(liquid, atoms, 3_000_000)]);
        let dry = value(&claim);
        let inside = |dry: f64| (low..=high).contains(&total(dry));
        assert!(inside(dry), "{name}: {} kPa", total(dry));
        // A pure liquid loses nothing to the vapour, so its density says nothing.
        let other = Liquid {
            kg_m3: 800.0,
            ..liquid
        };
        let other = value(&evaporated(&[(other, atoms, 3_000_000)]).0);
        assert!((other - dry).abs() < 1e-9);
        // A model that reports the equilibrium pressure instead.
        if !inside(pressure) {
            caught.push(name);
        }
        println!(
            "case {{\"liquid\": \"{name}\", \"equilibrium_kpa\": {pressure:.2}, \"dvpe_kpa\": {dry:.2}}}"
        );
    }
    assert_eq!(caught, ["n-pentane", "2,2,4-trimethylpentane"]);
}

#[test]
fn dvpe_vs_tvp_two_keys() {
    let all = controls();
    let [(_, pentane, five, _), (_, octane, eight, _)] = [all[0], all[1]];
    let [light, heavy] = [3_000_000, 7_000_000];
    let (claim, equilibrium) = evaporated(&[(pentane, five, light), (octane, eight, heavy)]);

    let mol = [light, heavy].map(|umol| umol as f64 * 1e-6);
    let wanted = two_by_hand([pentane, octane], mol);
    let dry = value(&claim);
    assert!((dry - wanted).abs() < 1e-6, "{dry}, not {wanted}");
    assert!((dry - equilibrium).abs() > 0.5, "{dry} and {equilibrium}");

    // The claim is D5191's. What it started from stands in its support, and no method has a key for that.
    let body = claim.body();
    assert_eq!(body.prop_key, key(MethodStandard::AstmD5191).to_string());
    let support = format!("{:?}", body.support);
    assert!(support.contains(DryVapour::EQUILIBRIUM), "{support}");
    assert!(ObservableQuantity::named("equilibrium_kpa").is_none());
    let other = (body.value.under(&key(MethodStandard::AstmD613))).unwrap_err();
    assert_eq!(refused(&LabError::from(other)), MISMATCH);
}

/// The gasoline and the diesel that `forl-tankage`'s ledger blended come in as data: what is in the tank, and how many litres went into it. Nothing here asks
/// the ledger, and the test of the gate makes the same blends with it.
#[test]
fn the_ledgers_blends_are_read_as_data() {
    let components = Components::read();
    let blends = components.blends();
    let [gasoline, diesel] = &blends[..] else {
        panic!("{} blends", blends.len())
    };
    let d4737 = method(MethodStandard::AstmD4737ProcA);
    let engine = |standard| Box::new(EngineNumber::new(method(standard)).unwrap());
    let lab = lab(vec![
        Box::new(DryVapour::new(method(MethodStandard::AstmD5191), components.liquids()).unwrap()),
        Box::new(CetaneIndex::of_cuts(d4737, components.liquids()).unwrap()),
        engine(MethodStandard::AstmD613),
        engine(MethodStandard::AstmD6890),
    ]);
    let says = |blend: &Blend, standard| {
        let sample = components.drawn(blend.tank, &blend.stream, &blend.parts);
        value(&lab.predict(&sample, &key(standard)).unwrap())
    };

    let dry = says(gasoline, MethodStandard::AstmD5191);
    let pure = ["n-pentane", "iso-octane"].map(|name| components.of(name).1.liquid);
    let mol: Vec<_> = components
        .kilograms(&gasoline.stream)
        .map(|(one, kg)| 1e3 * kg / one.liquid.g_per_mol)
        .collect();
    let wanted = two_by_hand(pure, [mol[0], mol[1]]);
    assert!((dry - wanted).abs() < 1e-6, "{dry}, not {wanted}");

    // Three numbers of one diesel, and each part counts for the engines by its litres.
    let index = says(diesel, MethodStandard::AstmD4737ProcA);
    let engines = [MethodStandard::AstmD613, MethodStandard::AstmD6890];
    let engines = engines.map(|standard| says(diesel, standard));
    let litres: f64 = diesel.parts.iter().map(|part| part.1).sum();
    for (at, said) in engines.into_iter().enumerate() {
        let of = |&(name, l): &(&str, f64)| l * components.of(name).1.engine.unwrap()[at];
        let wanted = diesel.parts.iter().map(of).sum::<f64>() / litres;
        assert!((said - wanted).abs() < 1e-9, "{said}, not {wanted}");
        assert!((said - index).abs() > 0.5, "{said} and {index}");
    }
    println!(
        "case {{\"dvpe_kpa\": {dry:.3}, \"cetane_index\": {index:.3}, \"cetane_number\": {:.3}, \"derived_cetane_number\": {:.3}}}",
        engines[0], engines[1]
    );
}

#[test]
fn rvp_index_worked() {
    let part = |name: &str, litres, psi: f64| Part {
        name: name.into(),
        litres,
        ethanol: 0.0,
        known: known([(VapourIndex::PART, psi * KPA_PER_PSI)]),
    };
    let material = nothing();
    let sample = Sample {
        known: known([(VapourIndex::BOILS_FROM, 32.0)]),
        parts: vec![part("heavy", 70.0, 8.0), part("light", 30.0, 13.5)],
        ..sample(&material)
    };
    let claim = gasoline_lab().predict(&sample, &key(MethodStandard::AstmD5191));
    let psi = value(&claim.unwrap()) / KPA_PER_PSI;
    assert!((psi - 9.73).abs() < 0.005, "{psi}");
}

/// Gasoline with this share of ethanol, as one part.
fn with_ethanol(gasoline_psi: f64, vol_pct: f64) -> Result<Claim<MethodObservable>, LabError> {
    let material = nothing();
    let sample = Sample {
        known: known([(VapourIndex::BOILS_FROM, 32.0)]),
        parts: vec![Part {
            name: "blend".into(),
            litres: 100.0,
            ethanol: vol_pct / 100.0,
            known: known([(VapourIndex::PART, gasoline_psi * KPA_PER_PSI)]),
        }],
        ..sample(&material)
    };
    gasoline_lab().predict(&sample, &key(MethodStandard::AstmD5191))
}

#[test]
fn ethanol_raises_the_pressure_as_it_was_measured() {
    let (mut off, mut beyond) = (Vec::new(), 0);
    for row in measured(ETHANOL) {
        let of = |name| number(&row, name);
        let [gasoline, ethanol, blend] = ["gasoline_psi", "ethanol_vol_pct", "blend_psi"].map(of);
        let claim = with_ethanol(gasoline, ethanol);
        if ethanol > 15.0 {
            assert_eq!(refused(&claim.unwrap_err()), (106, None, 3, "forl-qty"));
            beyond += 1;
            continue;
        }
        let kpa = value(&claim.unwrap());
        assert!(blend > gasoline && kpa > gasoline * KPA_PER_PSI);
        off.push((kpa - blend * KPA_PER_PSI).abs());
    }
    assert_eq!((off.len(), beyond), (6, 8));
    let worst = off.iter().copied().fold(0.0, f64::max);
    assert!((1.32..1.34).contains(&worst), "{worst}");
    // Without ethanol nothing changes.
    let dry = value(&with_ethanol(8.49, 0.0).unwrap());
    assert!((dry - 8.49 * KPA_PER_PSI).abs() < 1e-9);
}

#[test]
fn ethanol_poured_in_by_itself_makes_the_same_blend() {
    let material = nothing();
    let part = |name: &str, litres, ethanol, known| Part {
        name: name.into(),
        litres,
        ethanol,
        known,
    };
    let gasoline = known([(VapourIndex::PART, 9.0 * KPA_PER_PSI)]);
    let sample = Sample {
        known: known([(VapourIndex::BOILS_FROM, 32.0)]),
        // Nobody has to say a dry equivalent of pure ethanol. The card has its pressure.
        parts: vec![
            part("gasoline", 90.0, 0.0, gasoline),
            part("spirit", 10.0, 1.0, Knowns::new()),
        ],
        ..sample(&material)
    };
    let model = VapourIndex::new(method(MethodStandard::AstmD5191)).unwrap();
    let inputs = model.read(&sample).unwrap();
    let said = model.report(&inputs, &sample.conditioning).unwrap();
    let splashed = with_ethanol(9.0, 10.0).unwrap();
    assert!((said.value - value(&splashed)).abs() < 1e-9);
    // The method's own range is one of total pressures, so the model has to say that one too.
    let pressed = said.on_the_way["total_kpa"];
    assert!((pressed - total(said.value)).abs() < 1e-9, "{pressed}");
}

fn index_of(numbers: [f64; 4]) -> f64 {
    let material = nothing();
    let sample = Sample {
        known: distilled(numbers),
        ..sample(&material)
    };
    let claim = diesel_lab().predict(&sample, &key(MethodStandard::AstmD4737ProcA));
    value(&claim.unwrap())
}

#[test]
fn orc09_known_answers() {
    let (inputs, cci, width) = registered(0);
    assert_eq!((inputs, cci), ([850.0, 215.0, 260.0, 310.0], 45.2));
    let found = index_of(inputs);
    assert!((found - cci).abs() <= width, "{found}");
    println!("case {{\"oracle\": \"ORC-09\", \"case\": 0, \"cci\": {found:.4}}}");
}

#[test]
fn orc09_cci_51727() {
    let (inputs, cci, width) = registered(1);
    assert_eq!((inputs, cci), ([840.0, 220.0, 270.0, 330.0], 51.727));
    let found = index_of(inputs);
    assert!((found - cci).abs() <= width, "{found}");
    println!("case {{\"oracle\": \"ORC-09\", \"case\": 1, \"cci\": {found:.4}}}");
}

#[test]
fn d4737_vs_d613() {
    let material = nothing();
    let sample = diesel(&material);
    let lab = diesel_lab();
    let says = |standard| lab.predict(&sample, &key(standard)).unwrap();
    let (index, engine, derived) = (
        says(MethodStandard::AstmD4737ProcA),
        says(MethodStandard::AstmD613),
        says(MethodStandard::AstmD6890),
    );
    // Three parts of 52 and one of 24, and three of 53 and one of 26.
    assert_eq!((value(&engine), value(&derived)), (45.0, 46.25));
    assert!((value(&index) - 51.727).abs() < 1e-3);
    let all = [&index, &engine, &derived];
    for (at, claim) in all.iter().enumerate() {
        for (other, against) in all.iter().enumerate() {
            let held = claim.body().value.under(against.body().value.key());
            assert_eq!(held.is_ok(), at == other);
            if let Err(error) = held {
                assert_eq!(refused(&error.into()), MISMATCH);
            }
        }
    }
}

/// What the three say of the diesel with so much improver in it. `None` is a reason and no number.
fn improved(dose: f64) -> [Option<f64>; 3] {
    let material = nothing();
    let mut sample = diesel(&material);
    if dose > 0.0 {
        sample.conditioning.holds.insert(Additive::CetaneImprover);
        sample.known.extend(known([(EngineNumber::IMPROVER, dose)]));
    }
    let standards = [
        MethodStandard::AstmD4737ProcA,
        MethodStandard::AstmD613,
        MethodStandard::AstmD6890,
    ];
    standards.map(|standard| {
        let claim = diesel_lab().predict(&sample, &key(standard)).unwrap();
        match claim.body().value.under(&key(standard)).unwrap() {
            MethodResult::InDomain { value, .. } => Some(value.value()),
            MethodResult::OutOfDomain { reason } => {
                assert!(reason.contains("cetane_improver"), "{reason}");
                None
            }
        }
    })
}

#[test]
fn improver_moves_only_engine_keys() {
    let [index, engine, derived] = improved(0.0);
    let base = engine.unwrap();
    assert!(index.is_some() && derived.is_some());
    // By hand for a number of 45 at 840 kg/m³ and 0.05 %: 0.16 · 3.9369 · 7.8063 · 0.90859 · 0.62861.
    let [none, engine, derived] = improved(0.05);
    let up = engine.unwrap() - base;
    assert!((up - 2.8085).abs() < 0.0005, "{up}");
    assert!(none.is_none() && derived > improved(0.0)[2]);
    let mut last = base;
    for dose in [0.01, 0.05, 0.1, 0.2, 0.3] {
        let [_, engine, _] = improved(dose);
        assert!(engine.unwrap() > last);
        last = engine.unwrap();
    }

    // The index itself does not know of the improver: for the same four numbers it is the same.
    let model = CetaneIndex::of_measured(method(MethodStandard::AstmD4737ProcA)).unwrap();
    let material = nothing();
    let mut sample = diesel(&material);
    let without = model.report(&model.read(&sample).unwrap(), &sample.conditioning);
    sample.conditioning.holds.insert(Additive::CetaneImprover);
    sample.known.extend(known([(EngineNumber::IMPROVER, 0.3)]));
    let with = model.report(&model.read(&sample).unwrap(), &sample.conditioning);
    assert_eq!(with.unwrap(), without.unwrap());

    // A dose that the conditioning does not speak of, and an improver of which nobody says how much.
    sample.conditioning.holds.clear();
    let engine = key(MethodStandard::AstmD613);
    let error = diesel_lab().predict(&sample, &engine).unwrap_err();
    assert!(error.to_string().contains("holds none"), "{error}");
    sample.conditioning.holds.insert(Additive::CetaneImprover);
    sample.known.remove(EngineNumber::IMPROVER);
    let error = diesel_lab().predict(&sample, &engine).unwrap_err();
    assert!(error.to_string().contains("improver_vol_pct"), "{error}");
    // More than anybody has told of.
    sample.known.extend(known([(EngineNumber::IMPROVER, 0.31)]));
    let error = diesel_lab().predict(&sample, &engine).unwrap_err();
    assert_eq!(refused(&error).0, 106);
}

#[test]
fn biodiesel_out_of_domain() {
    let material = nothing();
    let mut sample = diesel(&material);
    sample.conditioning.holds.insert(Additive::Biodiesel);
    let index = key(MethodStandard::AstmD4737ProcA);
    let claim = diesel_lab().predict(&sample, &index).unwrap();
    let MethodResult::OutOfDomain { reason } = claim.body().value.under(&index).unwrap() else {
        panic!("a number for biodiesel")
    };
    assert!(reason.contains("biodiesel"), "{reason}");
    let engine = diesel_lab().predict(&sample, &key(MethodStandard::AstmD613));
    assert_eq!(value(&engine.unwrap()), 45.0);
}

/// A cut that boils from here to there, with the atoms of CH2 and this density.
fn cut(boils_c: [f64; 2], kg_m3: f64) -> Liquid {
    Liquid {
        g_per_mol: 14.027,
        kg_m3,
        kpa: [0.01, 0.1],
        boils_c,
    }
}

#[test]
fn an_index_from_cuts_is_that_of_their_own_distillation() {
    // Two cuts of the same volume, which together boil evenly from 200 to 360 °C.
    let cards = [cut([200.0, 280.0], 830.0), cut([280.0, 360.0], 870.0)];
    let umol = cards.map(|card| (card.kg_m3 / card.g_per_mol * 1e6).round() as i64);
    let rows = [("C5H10", [1, 2, 0], umol[0]), ("C6H12", [1, 2, 0], umol[1])];
    let (layout, stream) = material(&rows);
    let sample = sample(&stream);
    let d4737 = method(MethodStandard::AstmD4737ProcA);
    let model = CetaneIndex::of_cuts(d4737.clone(), liquids(&layout, &cards)).unwrap();
    let read = model.read(&sample).unwrap();
    let close = |name: &str, wanted: f64, by: f64| {
        assert!((read[name] - wanted).abs() < by, "{name}: {}", read[name]);
    };
    close("density_15c_kg_m3", 850.0, 0.001);
    // By hand with the API's constants, from a TBP of 216, 248, 280, 312 and 344 °C at 10 to 90 %.
    close("recovered_10_c", 233.560, 0.002);
    close("recovered_50_c", 272.849, 0.002);
    close("recovered_90_c", 325.310, 0.002);
    let wanted = index_of(
        [
            "density_15c_kg_m3",
            "recovered_10_c",
            "recovered_50_c",
            "recovered_90_c",
        ]
        .map(|name| read[name]),
    );
    let lab = lab(vec![Box::new(model)]);
    let claim = lab.predict(&sample, &key(MethodStandard::AstmD4737ProcA));
    assert_eq!(value(&claim.unwrap()), wanted);

    // A cut without a card is asked for.
    let less = CetaneIndex::of_cuts(d4737, liquids(&layout, &cards[..1])).unwrap();
    let error = less.read(&sample).unwrap_err();
    assert!(error.to_string().contains("liquid of a component"));
}

/// Density and the three temperatures of a distillation that is printed in degrees Fahrenheit.
fn distilled_f(row: &BTreeMap<&str, &str>, kg_m3: f64) -> Knowns {
    let [ten, fifty, ninety] =
        ["d86_10_f", "d86_50_f", "d86_90_f"].map(|name| celsius(number(row, name)));
    distilled([kg_m3, ten, fifty, ninety])
}

fn celsius(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) / 1.8
}

/// An American laboratory worked out the same equation for five real oils. Where the model answers, it gives that laboratory's index to the digit that is
/// printed. It refuses the cycle oil and the lighter Fischer-Tropsch oil, whose densities are beyond the equation's range. An engine disagrees with the index.
#[test]
fn five_real_oils_have_the_index_that_was_printed() {
    let index = key(MethodStandard::AstmD4737ProcA);
    let mut beyond = Vec::new();
    for row in measured(WHOLE_OILS) {
        let (empty, oil) = (nothing(), row["oil"]);
        let known = distilled_f(&row, 1e3 * number(&row, "g_ml"));
        let drawn = Sample {
            known,
            ..sample(&empty)
        };
        let says = match diesel_lab().predict(&drawn, &index) {
            Ok(claim) => value(&claim),
            Err(error) => {
                assert_eq!(refused(&error).0, 106);
                beyond.push(oil);
                continue;
            }
        };
        let printed = number(&row, "printed_index");
        assert!(
            (says - printed).abs() < 0.05,
            "{oil}: {says}, printed {printed}"
        );
        if row["engine"] != "-" {
            let short = number(&row, "engine") - says;
            println!(
                "case {{\"oil\": \"{oil}\", \"cetane_index\": {says:.3}, \"short_of_the_engine\": {short:.3}}}"
            );
            assert!((3.8..5.4).contains(&short), "{oil}: {short}");
        }
    }
    assert_eq!(beyond, ["light cycle oil", "Fischer-Tropsch 1"]);
}

/// Two more diesels, each of three cuts of a crude whose cetane numbers an engine measured. The equation holds for none of the cuts alone, as they boil too
/// narrowly, and of the whole diesel it says two to three numbers more than the engine.
#[test]
fn the_index_flatters_two_venezuelan_diesels() {
    let rows = measured(DISTILLATES);
    let index = key(MethodStandard::AstmD4737ProcA);
    for (crude, gap) in [("Leona", 2.765), ("Merey", 2.079)] {
        let cuts: Vec<_> = rows.iter().filter(|row| row["crude"] == crude).collect();
        let kg_m3 = |row: &BTreeMap<&str, &str>| 999.016 * number(row, "specific_gravity");
        for row in &cuts {
            let empty = nothing();
            let known = distilled_f(row, kg_m3(row));
            let alone = Sample {
                known,
                ..sample(&empty)
            };
            let error = diesel_lab().predict(&alone, &index).unwrap_err();
            assert_eq!(refused(&error).0, 106);
        }
        let boils =
            |row: &BTreeMap<&str, &str>| ["from_f", "to_f"].map(|name| celsius(number(row, name)));
        let cards: Vec<_> = cuts.iter().map(|row| cut(boils(row), kg_m3(row))).collect();
        let litres: Vec<_> = cuts
            .iter()
            .map(|row| number(row, "yield_vol_pct"))
            .collect();
        let umol =
            |at: usize| (litres[at] * cards[at].kg_m3 / cards[at].g_per_mol * 1e6).round() as i64;
        let of = [("C5H10", 0), ("C6H12", 1), ("C7H14", 2)]
            .map(|(name, at)| (name, [1, 2, 0], umol(at)));
        let (layout, stream) = material(&of);
        let d4737 = method(MethodStandard::AstmD4737ProcA);
        let model = CetaneIndex::of_cuts(d4737, liquids(&layout, &cards)).unwrap();
        let claim = lab(vec![Box::new(model)]).predict(&sample(&stream), &index);
        let says = value(&claim.unwrap());
        let weighed = cuts
            .iter()
            .zip(&litres)
            .map(|(row, l)| l * number(row, "cetane_number"));
        let engine = weighed.sum::<f64>() / litres.iter().sum::<f64>();
        println!(
            "case {{\"crude\": \"{crude}\", \"cetane_index\": {says:.3}, \"cetane_number_by_volume\": {engine:.3}}}"
        );
        assert!(
            (says - engine - gap).abs() < 0.01,
            "{crude}: {says}, the engine {engine}"
        );
    }
}

#[test]
fn missing_tvp_506_pending() {
    let all = controls();
    let (_, pentane, atoms, _) = all[0];
    let (layout, stream) = material(&[("C5H12", atoms, 1_000_000)]);
    let d5191 = method(MethodStandard::AstmD5191);
    let model = DryVapour::new(d5191, liquids(&layout, &[pentane])).unwrap();
    let vapour = lab(vec![Box::new(model)]);
    let asked = key(MethodStandard::AstmD5191);
    let mut nobody = sample(&stream);
    for said in [None, Some(f64::NAN)] {
        let said = said.map(|value| known([(DryVapour::EQUILIBRIUM, value)]));
        nobody.known = said.unwrap_or_default();
        let error = vapour.predict(&nobody, &asked).unwrap_err();
        assert_eq!(refused(&error), (506, None, 5, "forl-lab"));
        let said = error.to_string();
        assert!(said.contains("equilibrium_kpa") && said.contains("TK-104.S1"));
    }
    // The same for what a part has to say, and for a blend of nothing.
    let mut blend = diesel(&stream);
    blend.parts[1].known.clear();
    let engine = key(MethodStandard::AstmD613);
    let error = diesel_lab().predict(&blend, &engine).unwrap_err();
    assert_eq!(refused(&error).0, 506);
    let said = error.to_string();
    assert!(
        said.contains("cetane_number") && said.contains("cycle-oil"),
        "{said}"
    );
    for litres in [0.0, -1.0, f64::NAN] {
        for part in &mut blend.parts {
            part.litres = litres;
        }
        let error = diesel_lab().predict(&blend, &engine).unwrap_err();
        assert!(error.to_string().contains("parts"), "{error}");
    }
    // One of them alone is enough, even if there is something left in all.
    blend.parts[0].litres = 3.0;
    blend.parts[1].litres = -1.0;
    let error = diesel_lab().predict(&blend, &engine).unwrap_err();
    assert!(error.to_string().contains("parts"), "{error}");
}

#[test]
fn air_in_ethanol_is_not_known() {
    // Of ethanol the card for evaporation says nothing, because the air that it holds is another amount.
    let all = controls();
    let (_, pentane, five, _) = all[0];
    let spirit = Liquid {
        g_per_mol: 46.069,
        kg_m3: 794.0,
        kpa: [1.6, 15.94],
        boils_c: [78.3, 78.3],
    };
    let rows = [("C5H12", five, 900_000), ("C2H6O", [2, 6, 1], 100_000)];
    let (layout, stream) = material(&rows);
    let d5191 = method(MethodStandard::AstmD5191);
    let model = DryVapour::new(d5191, liquids(&layout, &[pentane, spirit])).unwrap();
    let sample = Sample {
        known: known([(DryVapour::EQUILIBRIUM, 100.0)]),
        ..sample(&stream)
    };
    let lab = lab(vec![Box::new(model)]);
    let error = (lab.predict(&sample, &key(MethodStandard::AstmD5191))).unwrap_err();
    assert_eq!(refused(&error).0, 106);
    assert!(error.to_string().contains("oxygen_per_carbon"), "{error}");
}

#[test]
fn blend_input_is_data() {
    let material = nothing();
    let sample = diesel(&material);
    let lab = diesel_lab();
    let engine = key(MethodStandard::AstmD613);
    let first = lab.predict(&sample, &engine).unwrap();
    // Who was poured in first says nothing, not even to the claim's name.
    let mut turned = sample.clone();
    turned.parts.reverse();
    let same = lab.predict(&turned, &engine).unwrap();
    assert_eq!((same.id(), value(&same)), (first.id(), value(&first)));
    // Twice as much is the same fuel, and another claim, because it is another blend.
    let mut twice = sample.clone();
    for part in &mut twice.parts {
        part.litres *= 2.0;
    }
    let same = lab.predict(&twice, &engine).unwrap();
    assert_eq!(value(&same), value(&first));
    assert_ne!(same.id(), first.id());
    // Whoever says a number says where from.
    let mut elsewhere = sample;
    for known in elsewhere.parts[0].known.values_mut() {
        known.source = Digest32::of("test.source", b"two");
    }
    let other = lab.predict(&elsewhere, &engine).unwrap();
    assert_eq!(value(&other), value(&first));
    assert_ne!(other.id(), first.id());
}

#[test]
fn real_site_accuracy_212() {
    let material = nothing();
    let sample = Sample {
        world: SubjectWorld::Real("SITE-1".into()),
        ..diesel(&material)
    };
    // What a simulated plant's laboratory says of a real site may be said, and decides nothing there.
    let claim = diesel_lab().predict(&sample, &key(MethodStandard::AstmD613));
    let claim = claim.unwrap();
    assert!(!claim.gate_eligible_for_site_claim());
    let error = LabError::from(claim.may_decide().unwrap_err());
    let missing = (212, Some("transfer_validation_missing"), 3, "forl-claim");
    assert_eq!(refused(&error), missing);
}

#[test]
fn status_and_edition_kept() {
    let material = nothing();
    let sample = diesel(&material);
    let lab = diesel_lab();
    for (standard, card) in [
        (MethodStandard::AstmD4737ProcA, "lab-d4737a-measured"),
        (MethodStandard::AstmD613, "lab-d613-blending"),
        (MethodStandard::AstmD6890, "lab-d6890-blending"),
    ] {
        let claim = lab.predict(&sample, &key(standard)).unwrap();
        let body = claim.body();
        let MeasurementStatus::Estimated { card: named } = body.value.status() else {
            panic!("an estimate says that it was measured")
        };
        assert_eq!((named.as_str(), &*body.scope.validity_box), (card, card));
        let edition = body.value.key().method().edition();
        assert!(edition.as_str().ends_with("-fixture"));
    }
    // A model takes only its own standard.
    let engine = method(MethodStandard::AstmD613);
    for wrong in [
        CetaneIndex::of_measured(engine.clone()).err(),
        VapourIndex::new(engine).err(),
        EngineNumber::new(method(MethodStandard::AstmD5191)).err(),
    ] {
        assert!(matches!(wrong, Some(LabError::Model { .. })));
    }
}

fn engine_claim() -> Claim<MethodObservable> {
    let material = nothing();
    let engine = key(MethodStandard::AstmD613);
    diesel_lab().predict(&diesel(&material), &engine).unwrap()
}

#[test]
fn receipt_sealed_before_result() {
    let mut book = SealBook::default();
    let receipt = book.seal(&engine_claim(), SimTimeNs(100)).unwrap();
    let came = result(key(MethodStandard::AstmD613), "TK-104.S1", 44.1);
    let (said, measured) = book.against(&receipt, &came, SimTimeNs(101)).unwrap();
    let number = |result: &MethodResult| match result {
        MethodResult::InDomain { value, .. } => value.value(),
        MethodResult::OutOfDomain { reason } => panic!("{reason}"),
    };
    assert_eq!((number(said), number(measured)), (45.0, 44.1));
}

#[test]
fn prediction_receipt_late_refuses() {
    let mut book = SealBook::default();
    let receipt = book.seal(&engine_claim(), SimTimeNs(100)).unwrap();
    let came = result(key(MethodStandard::AstmD613), "TK-104.S1", 44.1);
    for there in [100, 99, 0] {
        let error = book.against(&receipt, &came, SimTimeNs(there));
        assert_eq!(refused(&error.unwrap_err()), LATE);
    }
}

#[test]
fn receipt_bound_to_seal_event() {
    let claim = engine_claim();
    let came = result(key(MethodStandard::AstmD613), "TK-104.S1", 44.1);
    let mut book = SealBook::default();
    let first = book.seal(&claim, SimTimeNs(200)).unwrap();
    // Somebody writes an early time on a receipt, in a book of their own. This book never saw it.
    let early = SealBook::default().seal(&claim, SimTimeNs(100)).unwrap();
    let error = book.against(&early, &came, SimTimeNs(150)).unwrap_err();
    assert_eq!(refused(&error), LATE);
    // Nor does it take an early time now.
    let head = book.head();
    let error = book.seal(&claim, SimTimeNs(199)).unwrap_err();
    assert!(error.to_string().contains("199"), "{error}");
    assert_eq!((refused(&error), book.head()), (LATE, head));
    // A receipt of another sample under the same key.
    let other = result(key(MethodStandard::AstmD613), "TK-104.S2", 44.1);
    let error = book.against(&first, &other, SimTimeNs(300)).unwrap_err();
    assert!(error.to_string().contains("TK-104.S2"), "{error}");
    assert_eq!(refused(&error), LATE);

    // Every seal and its place count for the head.
    let second = book.seal(&claim, SimTimeNs(200)).unwrap();
    assert_eq!(second, first);
    assert_ne!(book.head(), head);
    assert!(book.against(&first, &came, SimTimeNs(201)).is_ok());
    let mut two = [SealBook::default(), SealBook::default()];
    for (book, times) in two.iter_mut().zip([[1, 2], [1, 3]]) {
        for at in times {
            book.seal(&claim, SimTimeNs(at)).unwrap();
        }
    }
    assert_ne!(two[0].head(), two[1].head());
}

#[test]
fn nobody_makes_a_card_of_something_that_is_no_liquid() {
    let (layout, _) = material(&[("C5H12", [5, 12, 0], 1)]);
    let weights = || AtomicWeights::new(Digest32::of("test.weights", b"one"), &[]).unwrap();
    let good = cut([100.0, 200.0], 700.0);
    let with = |liquid| {
        let cards = [(ComponentIx(0), liquid)].into();
        Liquids::new(layout.clone(), weights(), cards)
    };
    assert!(with(good).is_ok());
    for wrong in [
        Liquid { kg_m3: 0.0, ..good },
        Liquid {
            g_per_mol: f64::NAN,
            ..good
        },
        Liquid {
            kpa: [2.0, 1.0],
            ..good
        },
        Liquid {
            kpa: [1.0, f64::INFINITY],
            ..good
        },
        Liquid {
            boils_c: [200.0, 100.0],
            ..good
        },
    ] {
        assert!(
            matches!(with(wrong), Err(LabError::Model { .. })),
            "{wrong:?}"
        );
    }
}
