//! The records of a plant network against NASA's file, FrankenSim, IAPWS and each other, and the cards built from them.
use forl_stream::{
    AtomicWeights, BULK_ELEMENTS, ComponentIx, ComponentKind, ComponentLayout, MaterialAmount,
    StreamInventory,
};
use forl_thermo_bridge::EnthalpyReferenceId;
use forl_thermo_bridge::caloric::{
    CaloricCard, CaloricError, CaloricPackage, CaloricPhase, CaloricRecords,
};
use forl_thermo_bridge::gas::{GasData, GasError};
use forl_thermo_bridge::naphtha::{LUMPS, Lump, NaphthaGas, vapor};
use forl_thermo_bridge::records::{
    HEATING_VALUE, HeatRecord, Span, bound_in_fuel, butane, cis_2_butene, graphite, hexene,
    hydrogen_sulfide, isobutane, isobutene, isooctane, isopentane, liquid, liquid_water,
    methylhexane, octene, pentene, propylene, sulfur_dioxide, trans_2_butene,
};
use forl_thermo_bridge::reforming::ReformingGas;
use forl_thermo_bridge::water::Saturation;
use forl_types::{DependencyRef, Digest32, ReferenceKind, SpeciesToken};
use std::collections::BTreeMap;
use std::sync::LazyLock;

/// Copied out of NASA's file by `scripts/plant/heat_records.py`, with the enthalpies the terms give.
const RECORDS: &str = include_str!("../../../tests/fixtures/plant/heat_records.tsv");
const FIGURES: &str = include_str!("../../../tests/fixtures/plant/figures.tsv");

static GAS: LazyLock<GasData> = LazyLock::new(|| GasData::gri30().unwrap());

fn figure(case: &str, quantity: &str) -> f64 {
    let row = format!("{case}\t{quantity}\t");
    let rest = FIGURES.lines().find_map(|l| l.strip_prefix(&row)).unwrap();
    rest.split('\t').next().unwrap().parse().unwrap()
}

/// Rows of the fixture for one substance: heat of formation, then pairs of temperature and enthalpy.
fn nasa(name: &str) -> Vec<(f64, [(f64, f64); 3])> {
    let rows = RECORDS.lines().skip(1).map(|l| l.split('\t'));
    let of_name = rows
        .map(|cells| cells.collect::<Vec<_>>())
        .filter(|r| r[0] == name);
    of_name
        .map(|r| {
            let n = |i: usize| -> f64 { r[i].parse().unwrap() };
            (n(1), [(n(2), n(12)), (n(13), n(14)), (n(3), n(15))])
        })
        .collect()
}

#[test]
fn the_records_are_nasas() {
    let copied = [
        ("H2S", hydrogen_sulfide()),
        ("SO2", sulfur_dioxide()),
        ("C3H6,propylene", propylene()),
        ("C(gr)", graphite()),
        ("C4H10,n-butane", butane()),
        ("C4H10,isobutane", isobutane()),
        ("C4H8,isobutene", isobutene()),
        ("C4H8,cis2-buten", cis_2_butene()),
        ("C4H8,tr2-butene", trans_2_butene()),
        ("C5H10,1-pentene", pentene()),
        ("C5H12,n-pentane", vapor(&GAS, Lump::Paraffin(5)).unwrap()),
        ("C5H12,i-pentane", isopentane()),
        ("C6H12,1-hexene", hexene()),
        ("C8H16,1-octene", octene()),
        ("C7H16,2-methylh", methylhexane()),
        ("C8H18,isooctane", isooctane()),
        ("H2O(L)", liquid_water()),
        ("C6H6(L)", liquid(Lump::Aromatic(6)).unwrap()),
        ("C7H8(L)", liquid(Lump::Aromatic(7)).unwrap()),
        ("C7H16(L),n-hept", liquid(Lump::Paraffin(7)).unwrap()),
        ("C8H18(L),n-octa", liquid(Lump::Paraffin(8)).unwrap()),
    ];
    for (name, record) in copied {
        let rows = nasa(name);
        assert_eq!(
            rows.len(),
            if rows_meet(name) > 0.0 { 2 } else { 1 },
            "{name}"
        );
        for (formation, points) in rows {
            // NASA prints the heat of formation beside the record. The two agree to a joule or so.
            let off = record.formation() - formation;
            assert!(off.abs() < 2.0, "{name}: formation off by {off} J/mol");
            let mut compared = 0;
            for (kelvin, joules) in points {
                // Where two ranges meet the record keeps the lower one.
                if let Ok(found) = record.enthalpy(kelvin)
                    && kelvin != rows_meet(name)
                {
                    assert!((found - joules).abs() < 0.01, "{name} {kelvin} K: {found}");
                    compared += 1;
                }
            }
            assert!(compared >= 1, "{name}");
        }
    }
}

fn rows_meet(name: &str) -> f64 {
    match name {
        "H2S" | "SO2" | "C3H6,propylene" => 1000.0,
        "C(gr)" => 600.0,
        "H2O(L)" => 373.15,
        _ => 0.0,
    }
}

/// The liquids that no lump takes straight from a record: hexane and pentane as two heptanes less an octane and so on.
#[test]
fn a_step_of_one_carbon_carries_the_liquids_down_to_pentane() {
    let hexane = nasa("C6H14(L),n-hexa")[0];
    let (kelvin, joules) = hexane.1[2];
    let stepped = liquid(Lump::Paraffin(6)).unwrap();
    let off = stepped.enthalpy(kelvin).unwrap() - joules;
    let pentane = liquid(Lump::Paraffin(5)).unwrap().formation()
        - figure("fuel/nasa", "liquid_pentane_formation");
    println!("hexane at {kelvin} K is off by {off:.0} J/mol, pentane's formation by {pentane:.0}");
    assert!(off.abs() < 600.0 && pentane.abs() < 1_500.0);
    // Boiling takes about the same for a naphthene as for its aromatic, by construction.
    for n in 6..=10 {
        let heat = |lump| {
            let gas = vapor(&GAS, lump).unwrap().enthalpy(320.0).unwrap();
            gas - liquid(lump).unwrap().enthalpy(320.0).unwrap()
        };
        let (ring, aromatic) = (heat(Lump::Naphthene(n)), heat(Lump::Aromatic(n)));
        println!(
            "C{n}: boiling at 320 K takes {:.1} kJ/mol for the aromatic, {:.1} for the paraffin",
            aromatic / 1e3,
            heat(Lump::Paraffin(n)) / 1e3
        );
        assert!((ring - aromatic).abs() < 1e-3);
        assert!((25e3..60e3).contains(&aromatic));
    }
    for lump in [Lump::Hydrogen, Lump::Paraffin(1), Lump::Paraffin(4)] {
        assert_eq!(liquid(lump), None);
    }
}

/// The record handed out for a gas gives what FrankenSim itself evaluates, on both sides of the join at 1000 K.
#[test]
fn a_gas_record_is_frankensims_own_enthalpy() {
    let reforming = ReformingGas::new(&GAS).unwrap();
    for (i, species) in ["CH4", "CO", "CO2", "H2", "H2O", "N2"].iter().enumerate() {
        let record = GAS.record(species).unwrap();
        let [low, high] = record.range_k();
        assert!(
            low <= 300.0 && high >= 3000.0,
            "{species}: {low} to {high} K"
        );
        for kelvin in [300.0, 412.0, 773.0, 999.0, 1001.0, 1100.0, 1390.0, 2900.0] {
            let there = GAS.enthalpy_j(kelvin, &[(species, 1.0)]).unwrap();
            let here = record.enthalpy(kelvin).unwrap();
            assert!(
                (here - there).abs() < 1e-3,
                "{species} {kelvin} K: {here} {there}"
            );
            if (500.0..=1400.0).contains(&kelvin) {
                let tubes = reforming.caloric(kelvin).unwrap();
                assert!((here - tubes.enthalpy_j[i]).abs() < 1e-3, "{species}");
                let cp = record.heat_capacity(kelvin).unwrap();
                assert!((cp - tubes.heat_capacity_j_k[i]).abs() < 1e-6, "{species}");
            }
        }
        assert_eq!(record.enthalpy(low - 1.0), Err(CaloricError::OutsideDomain));
    }
    assert!(matches!(
        GAS.record("H2S"),
        Err(GasError::UnknownSpecies(_))
    ));
}

#[test]
fn the_naphtha_records_are_the_reformers() {
    let train = NaphthaGas::new(&GAS).unwrap();
    for kelvin in [300.0, 333.0, 650.0, 777.0, 951.0] {
        let there = train.enthalpies(kelvin).unwrap();
        for (lump, there) in LUMPS.into_iter().zip(there) {
            let here = vapor(&GAS, lump).unwrap().enthalpy(kelvin).unwrap();
            assert!(
                (here - there).abs() < 1e-3,
                "{lump:?} {kelvin} K: {here} {there}"
            );
        }
    }
    assert!(vapor(&GAS, Lump::Aromatic(5)).is_err());
}

/// NASA's liquid under FrankenSim's gas boils with the heat that IAPWS measured, but for the real steam's departure.
#[test]
fn water_boils_with_the_heat_of_the_steam_tables() {
    let steam = GAS.record("H2O").unwrap();
    let liquid = liquid_water();
    for kelvin in [300.0, 313.15, 350.0, 390.0] {
        let table = Saturation::at_temperature(kelvin).unwrap().latent_j_kg() * 0.018_015_28;
        let here = steam.enthalpy(kelvin).unwrap() - liquid.enthalpy(kelvin).unwrap();
        println!("{kelvin} K: {here:.0} J/mol against {table:.0}");
        assert!((here / table - 1.0).abs() < 0.01);
    }
    let warm =
        |record: &HeatRecord| record.enthalpy(360.0).unwrap() - record.enthalpy(300.0).unwrap();
    let state = |kelvin| Saturation::at_temperature(kelvin).unwrap().liquid_j_kg;
    let table = (state(360.0) - state(300.0)) * 0.018_015_28;
    assert!((warm(&liquid) / table - 1.0).abs() < 1e-3);
}

/// Percent by weight of carbon, hydrogen, sulfur, nitrogen and oxygen in a fuel, with grams per mole of each.
const GRAMS: [f64; 5] = [12.011, 1.008, 32.06, 14.007, 15.999];

/// The correlation is printed the same in two papers. Its authors give 1.45% as its average error; four liquids whose heats of
/// formation NASA tabulates are met within that.
#[test]
fn a_fuels_heat_of_formation_follows_from_its_heating_value() {
    for print in ["fuel/heating-value", "fuel/heating-value-second-print"] {
        let printed = [
            figure(print, "carbon"),
            figure(print, "hydrogen"),
            figure(print, "sulfur"),
            -figure(print, "nitrogen_less"),
            -figure(print, "oxygen_less"),
        ];
        assert_eq!(printed, HEATING_VALUE);
    }
    let bound = bound_in_fuel(GRAMS.map(|g| g / 1e3));
    let carbon_dioxide = figure("fuel/nasa", "carbon_dioxide_formation");
    let water = figure("fuel/nasa", "liquid_water_formation");
    for lump in [
        Lump::Aromatic(6),
        Lump::Aromatic(7),
        Lump::Paraffin(7),
        Lump::Paraffin(8),
    ] {
        let [c, h] = lump.atoms().map(f64::from);
        let formation = liquid(lump).unwrap().formation();
        let burns = formation - c * carbon_dioxide - h / 2.0 * water;
        let off = c * bound[0].1 + h * bound[1].1 - formation;
        println!(
            "{lump:?}: {:.2}% of its heating value",
            -100.0 * off / burns
        );
        assert!((off / burns).abs() < 0.0145);
    }
    // Hydrogen taken up by an oil, per mole of H2, and a sulfur atom that leaves as hydrogen sulfide for four hydrogen.
    let uptake = 2.0 * bound[1].1;
    let removal = hydrogen_sulfide().formation() + 6.0 * bound[1].1 - bound[2].1;
    println!("uptake {uptake:.0} J/mol H2, desulfurization {removal:.0} J/mol S");
    assert!((-49_000.0..-47_000.0).contains(&uptake));
    assert!((-195_000.0..-186_000.0).contains(&removal));
}

const WATER: ComponentIx = ComponentIx(0);
const HYDROGEN: ComponentIx = ComponentIx(1);
const OIL: ComponentIx = ComponentIx(2);
const PRESSURES: [f64; 2] = [1e4, 1e7];

fn reference() -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of("records-test", b"elements at 298.15 K"))
}

fn layout() -> ComponentLayout {
    let revision = DependencyRef {
        kind: ReferenceKind::parse("fixture").unwrap(),
        digest: reference().0,
    };
    let species = |name, atoms: Vec<(u8, u16)>| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(name).unwrap(),
        atoms: atoms.into(),
        standard_state: ReferenceKind::parse("ideal-gas").unwrap(),
    };
    let oil = ComponentKind::Pseudocomponent {
        cut: ReferenceKind::parse("diesel").unwrap(),
        characterization: revision.clone(),
    };
    let slots = vec![
        (WATER, species("H2O", vec![(1, 2), (8, 1)])),
        (HYDROGEN, species("H2", vec![(1, 2)])),
        (OIL, oil),
    ];
    ComponentLayout::new(revision, slots).unwrap()
}

fn weights() -> AtomicWeights {
    let table = BULK_ELEMENTS.into_iter().zip(GRAMS);
    let mut rows: Vec<_> = table.map(|(z, g)| (z, (g * 1e6).round() as i64)).collect();
    rows.push((23, 50_941_500));
    AtomicWeights::new(reference().0, &rows).unwrap()
}

fn package(layout: &ComponentLayout) -> CaloricPackage {
    let card = |kg_per_mol, liquid, vapor| {
        let records = CaloricRecords {
            kg_per_mol,
            liquid,
            vapor,
        };
        CaloricCard::from_records(reference(), records, PRESSURES).unwrap()
    };
    // The oil's record is per 8.314 kg, so that its terms are J/(kg K).
    let oil = HeatRecord::line(800.0, 4.0, [290.0, 700.0]).unwrap();
    let cards = BTreeMap::from([
        (
            WATER,
            card(
                0.018_015,
                Some(liquid_water()),
                Some(GAS.record("H2O").unwrap()),
            ),
        ),
        (
            HYDROGEN,
            card(0.002_016, None, Some(GAS.record("H2").unwrap())),
        ),
        (OIL, card(8.314_462_618, Some(oil), None)),
    ]);
    CaloricPackage::new(layout, reference(), cards, BTreeMap::new())
        .unwrap()
        .with_bound_elements(layout, OIL, &bound_in_fuel(GRAMS.map(|g| g / 1e3)))
        .unwrap()
}

fn species(umol: i64) -> MaterialAmount {
    MaterialAmount::Species {
        umol,
        carry_nmol: 0,
    }
}

fn oil(bulk_umol: [i64; 7]) -> MaterialAmount {
    MaterialAmount::Attributed {
        bulk_umol,
        ash_ug: 0,
    }
}

/// Oil boils in no card here, water in both, hydrogen in one.
fn phase(component: Option<ComponentIx>) -> CaloricPhase {
    if component == Some(OIL) {
        CaloricPhase::Liquid
    } else {
        CaloricPhase::Vapor
    }
}

#[test]
fn a_card_of_records_gives_joules_per_mole_and_refuses_what_it_lacks() {
    let (layout, weights) = (layout(), weights());
    let package = package(&layout);
    let evaluate = |rows: Vec<_>, kelvin, phase| {
        let stream = StreamInventory::new(&layout, rows, []).unwrap();
        package.evaluate(&layout, &stream, &weights, kelvin, 1e5, phase)
    };
    let mole = |component| vec![(component, species(1_000_000))];
    // A mole of water in each phase, to the rounding of a joule.
    for (phase, record) in [
        (CaloricPhase::Liquid, liquid_water()),
        (CaloricPhase::Vapor, GAS.record("H2O").unwrap()),
    ] {
        let found = evaluate(mole(WATER), 350.0, phase).unwrap();
        assert!((found.unrounded_j - record.enthalpy(350.0).unwrap()).abs() < 1e-6);
        assert!((found.heat_capacity_j_per_k - record.heat_capacity(350.0).unwrap()).abs() < 1e-9);
    }
    let refused = evaluate(mole(HYDROGEN), 350.0, CaloricPhase::Liquid).unwrap_err();
    assert_eq!(refused, CaloricError::MissingPhase(CaloricPhase::Liquid));
    assert_eq!(refused.refusal_code(), Some(106));
    // Liquid water ends at 600 K, though the card goes on with steam.
    let hot = evaluate(mole(WATER), 650.0, CaloricPhase::Liquid).unwrap_err();
    assert_eq!(hot, CaloricError::OutsideDomain);
    assert!(evaluate(mole(WATER), 650.0, CaloricPhase::Vapor).is_ok());
    // An element whose heat nobody gave: vanadium.
    let vanadium = evaluate(
        vec![(OIL, oil([1, 2, 0, 0, 0, 0, 1]))],
        350.0,
        CaloricPhase::Liquid,
    );
    assert_eq!(vanadium.unwrap_err(), CaloricError::MissingElement(OIL, 23));
}

/// One mole of sulfur leaves the oil for four of hydrogen, at one temperature. The heat is that of the elements, whatever the
/// oil weighs, plus the change of the sensible heats.
#[test]
fn a_reaction_in_the_oil_has_the_heat_of_its_elements() {
    let (layout, weights) = (layout(), weights());
    let package = package(&layout);
    let before = [
        (HYDROGEN, species(10_000_000)),
        (
            OIL,
            oil([700_000_000, 1_300_000_000, 1_000_000, 0, 0, 0, 0]),
        ),
    ];
    let after = [
        (HYDROGEN, species(6_000_000)),
        (OIL, oil([700_000_000, 1_308_000_000, 0, 0, 0, 0, 0])),
    ];
    let heat = |kelvin: f64| {
        let of = |rows: [_; 2]| {
            let stream = StreamInventory::new(&layout, rows, []).unwrap();
            package
                .evaluate_mixed(&layout, &stream, &weights, kelvin, 1e5, phase)
                .unwrap()
                .unrounded_j
        };
        of(after) - of(before)
    };
    let bound = bound_in_fuel(GRAMS.map(|g| g / 1e3));
    let elements = 8.0 * bound[1].1 - bound[2].1;
    let sensible = 0.024 * (800.0 * 1.85 + 2.0 * (300.0f64.powi(2) - 298.15f64.powi(2)));
    let hydrogen = GAS.record("H2").unwrap();
    let expected = elements - 4.0 * hydrogen.enthalpy(300.0).unwrap() - sensible;
    assert!(
        (heat(300.0) - expected).abs() < 5.0,
        "{} {expected}",
        heat(300.0)
    );
}

#[test]
fn a_temperature_is_found_from_the_enthalpy() {
    let (layout, weights) = (layout(), weights());
    let package = package(&layout);
    let rows = [
        (WATER, species(3_000_000)),
        (HYDROGEN, species(90_000_000)),
        (OIL, oil([70_000_000, 130_000_000, 1_000_000, 0, 0, 0, 0])),
    ];
    let stream = StreamInventory::new(&layout, rows, []).unwrap();
    let at = |kelvin| {
        let found = package.evaluate_mixed(&layout, &stream, &weights, kelvin, 1e5, phase);
        found.unwrap().unrounded_j
    };
    let find =
        |joules, range| package.temperature(&layout, &stream, &weights, joules, 1e5, range, phase);
    for kelvin in [300.0, 345.6, 618.15, 700.0] {
        let found = find(at(kelvin), [300.0, 700.0]).unwrap();
        assert!((found - kelvin).abs() < 1e-6, "{found}");
    }
    // Loops around this search compare its answers with each other, so it must be as sharp as the enthalpy allows, wherever
    // the search begins. Until RC-33.7 it could be off by 7e-8 K.
    let mut worst: f64 = 0.0;
    for i in 0..=800 {
        let kelvin = 300.0 + 0.5 * f64::from(i);
        for range in [[300.0, 700.0], [kelvin, 700.0], [300.0, kelvin]] {
            worst = worst.max((find(at(kelvin), range).unwrap() - kelvin).abs());
        }
    }
    assert!(worst < 1e-10, "{worst:.1e} K");
    let outside = find(at(650.0), [300.0, 600.0]);
    assert_eq!(outside, Err(CaloricError::OutsideDomain));
}

#[test]
fn records_and_bound_heats_are_part_of_the_identity() {
    let layout = layout();
    let one = |liquid, vapor, kg_per_mol| {
        let records = CaloricRecords {
            kg_per_mol,
            liquid,
            vapor,
        };
        CaloricCard::from_records(reference(), records, PRESSURES)
    };
    let steam = GAS.record("H2O").unwrap();
    let cards = [
        one(None, Some(steam), 0.018),
        one(Some(steam), None, 0.018),
        one(None, Some(hydrogen_sulfide()), 0.018),
        one(None, Some(steam), 0.0181),
    ];
    let mut identities: Vec<_> = cards.map(|c| c.unwrap().identity_bytes()).into();
    let packaged = |bound: &[(u8, f64)]| {
        let bare =
            CaloricPackage::new(&layout, reference(), BTreeMap::new(), BTreeMap::new()).unwrap();
        bare.with_bound_elements(&layout, OIL, bound)
            .map(|p| p.identity_bytes())
    };
    identities.push(packaged(&[(6, 1.0)]).unwrap());
    identities.push(packaged(&[(6, 1.0), (1, 0.0)]).unwrap());
    identities.push(packaged(&[(6, 2.0)]).unwrap());
    for (i, a) in identities.iter().enumerate() {
        assert!(identities[i + 1..].iter().all(|b| a != b));
    }
    // What cannot be a record, a card or a heat.
    let span = |range_k, level| Span {
        range_k,
        terms: [0.0, 0.0, level, 0.0, 0.0, 0.0, 0.0, 0.0],
    };
    let good = span([300.0, 400.0], 3.0);
    for (first, second) in [
        (span([400.0, 300.0], 3.0), None),
        (span([300.0, 400.0], -3.0), None),
        (span([300.0, 400.0], f64::NAN), None),
        (good, Some(span([401.0, 500.0], 3.0))),
    ] {
        assert!(HeatRecord::new(first, second).is_err());
    }
    assert!(one(None, None, 0.018).is_err());
    assert!(one(None, Some(steam), 0.0).is_err());
    assert!(packaged(&[(6, 1.0), (6, 1.0)]).is_err());
    assert!(packaged(&[(26, 1.0)]).is_err());
    let water = CaloricPackage::new(&layout, reference(), BTreeMap::new(), BTreeMap::new())
        .unwrap()
        .with_bound_elements(&layout, WATER, &[(6, 1.0)]);
    assert!(water.is_err());
}
