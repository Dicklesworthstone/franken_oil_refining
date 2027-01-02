//! The plan's worked days of an incinerator, a fuel gas system and a flare come out of the burned molecules.

use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, StreamInventory,
};
use forl_types::{DependencyRef, Digest32, ReferenceKind, SpeciesToken, UnitCardId, UnitCardRef};
use forl_unitops::combustion::{
    CombustionCard, CombustionDomain, CombustionFuel, CombustionSpecies, CombustionTarget,
};
use forl_unitops::oxidation::{
    OxidationCard, OxidationDomain, OxidationFuel, OxidationSpecies, OxidationTarget,
};

const H2: ComponentIx = ComponentIx(0);
const CH4: ComponentIx = ComponentIx(1);
const C2H6: ComponentIx = ComponentIx(2);
const H2S: ComponentIx = ComponentIx(3);
const S: ComponentIx = ComponentIx(4);
const CO: ComponentIx = ComponentIx(5);
const O2: ComponentIx = ComponentIx(6);
const N2: ComponentIx = ComponentIx(7);
const WATER: ComponentIx = ComponentIx(8);
const CO2: ComponentIx = ComponentIx(9);
const SO2: ComponentIx = ComponentIx(10);

const KELVIN: f64 = 1_100.0;

/// Atomic numbers with their counts.
type Formula = &'static [(u8, u16)];

fn token(name: &str) -> SpeciesToken {
    SpeciesToken::parse(name).unwrap()
}

fn layout() -> ComponentLayout {
    let state = ReferenceKind::parse("fixture").unwrap();
    let rows: [(ComponentIx, &str, Formula); 11] = [
        (H2, "H2", &[(1, 2)]),
        (CH4, "CH4", &[(1, 4), (6, 1)]),
        (C2H6, "C2H6", &[(1, 6), (6, 2)]),
        (H2S, "H2S", &[(1, 2), (16, 1)]),
        (S, "S", &[(16, 1)]),
        (CO, "CO", &[(6, 1), (8, 1)]),
        (O2, "O2", &[(8, 2)]),
        (N2, "N2", &[(7, 2)]),
        (WATER, "H2O", &[(1, 2), (8, 1)]),
        (CO2, "CO2", &[(6, 1), (8, 2)]),
        (SO2, "SO2", &[(8, 2), (16, 1)]),
    ];
    let slots = rows
        .into_iter()
        .map(|(component, name, atoms)| {
            let kind = ComponentKind::DefinedSpecies {
                species: token(name),
                atoms: atoms.into(),
                standard_state: state.clone(),
            };
            (component, kind)
        })
        .collect();
    ComponentLayout::new(
        DependencyRef {
            kind: state.clone(),
            digest: Digest32::of("worked-days", b"layout"),
        },
        slots,
    )
    .unwrap()
}

fn source(name: &str) -> UnitCardRef {
    UnitCardRef {
        id: UnitCardId::parse(&format!("card:{name}:l1:worked-day@0.1.0")).unwrap(),
        digest: Digest32::of("worked-days", name.as_bytes()),
    }
}

fn stream(layout: &ComponentLayout, rows: &[(ComponentIx, i64)]) -> StreamInventory {
    let rows = rows.iter().map(|&(component, umol)| {
        let amount = MaterialAmount::Species {
            umol,
            carry_nmol: 0,
        };
        (component, amount)
    });
    StreamInventory::new(layout, rows, []).unwrap()
}

fn umol(stream: &StreamInventory, component: ComponentIx) -> i64 {
    match stream.rows().get(&component) {
        None => 0,
        Some(MaterialAmount::Species {
            umol,
            carry_nmol: 0,
        }) => *umol,
        other => panic!("not whole micromoles: {other:?}"),
    }
}

/// The mass of one species of a stream in kg, with W_S = 32.06, W_O = 16.00, W_C = 12.01 and W_H = 1.008.
fn kilograms(layout: &ComponentLayout, from: &StreamInventory, component: ComponentIx) -> f64 {
    let weights = AtomicWeights::new(
        Digest32::of("worked-days", b"weights"),
        &[
            (1, 1_008_000),
            (6, 12_010_000),
            (8, 16_000_000),
            (16, 32_060_000),
        ],
    )
    .unwrap();
    let only = stream(layout, &[(component, umol(from, component))]);
    // 1 kg is 1e18 fg.
    weights.mass_fg(&only.elements(layout).unwrap()).unwrap() as f64 / 1e18
}

/// The µmol in this many standard cubic feet, at 849.5 scf/kmol (68 °F).
fn from_scf(scf: i64) -> i64 {
    scf * 10_000_000_000 / 8_495
}

/// Burn `percent` of every fuel of the gas in more oxygen than it needs.
fn burn(
    layout: &ComponentLayout,
    gas: &[(ComponentIx, i64)],
    oxygen: i64,
    percent: u32,
) -> StreamInventory {
    let hydrocarbon = |component, name, carbon, hydrogen| CombustionFuel::Hydrocarbon {
        component,
        species: token(name),
        carbon,
        hydrogen,
    };
    let fuels = vec![
        CombustionFuel::Hydrogen(H2),
        hydrocarbon(CH4, "CH4", 1, 4),
        hydrocarbon(C2H6, "C2H6", 2, 6),
        CombustionFuel::HydrogenSulfide(H2S),
    ];
    let targets = fuels
        .iter()
        .map(|fuel| CombustionTarget {
            fuel: fuel.component(),
            numerator: percent,
            denominator: 100,
        })
        .collect();
    let card = CombustionCard::new(
        source("combustion"),
        layout,
        CombustionSpecies {
            oxygen: O2,
            water: WATER,
            carbon_dioxide: CO2,
            sulfur_dioxide: SO2,
        },
        fuels,
        [N2],
        targets,
        CombustionDomain {
            temperature_k: [500.0, 2_200.0],
            maximum_feed_nmol: None,
        },
    )
    .unwrap();
    let mut rows = gas.to_vec();
    rows.push((O2, oxygen));
    let run = card.run(layout, &stream(layout, &rows), KELVIN).unwrap();
    assert!(!run.report.oxygen_limited);
    run.effluent
}

#[test]
fn an_incinerator_turns_all_residual_sulfur_of_a_day_into_sulfur_dioxide() {
    let layout = layout();
    let fuels = [
        OxidationFuel::Hydrogen,
        OxidationFuel::CarbonMonoxide,
        OxidationFuel::Methane,
        OxidationFuel::HydrogenSulfide,
        OxidationFuel::Sulfur,
    ];
    let card = OxidationCard::new(
        source("oxidation"),
        &layout,
        OxidationSpecies {
            hydrogen_sulfide: H2S,
            sulfur_dioxide: SO2,
            sulfur: S,
            oxygen: O2,
            water: WATER,
            hydrogen: H2,
            carbon_monoxide: CO,
            carbon_dioxide: CO2,
            methane: CH4,
            nitrogen: N2,
            ammonia: None,
        },
        [],
        fuels
            .map(|fuel| OxidationTarget {
                fuel,
                numerator: 1,
                denominator: 1,
            })
            .into(),
        OxidationDomain {
            temperature_k: [500.0, 2_200.0],
            ammonia_destruction_temperature_k: 1_523.15,
            maximum_feed_nmol: None,
        },
    )
    .unwrap();
    // 200 t are 2e14 µg, at 32.06 µg/µmol.
    let fed = 20_000_000_000_000_000 / 3_206;
    // 99.9 % recovered, and 97 % with the tail gas unit down: 0.2 t and 6 t of sulfur are left.
    for (left_per_mille, digits, tonnes) in [(1, 2, "0.40"), (30, 1, "12.0")] {
        let residual: i64 = fed / 1_000 * left_per_mille;
        // The tail gas holds two thirds of it as H2S and the rest as vapor of sulfur.
        let acid = residual / 6 * 4;
        let inlet = stream(
            &layout,
            &[
                (H2S, acid),
                (S, residual - acid),
                (H2, residual),
                (N2, 40 * residual),
                (O2, 3 * residual),
            ],
        );
        let run = card.run(&layout, &inlet, KELVIN).unwrap();
        assert_eq!(umol(&run.effluent, SO2), residual);
        assert_eq!(run.report.residual_sulfur_nmol, 0);
        assert!(!run.report.oxygen_limited);
        // 0.2 * 64.06 / 32.06 = 0.3996 and 6 * 64.06 / 32.06 = 11.989.
        let sulfur_dioxide = kilograms(&layout, &run.effluent, SO2) / 1_000.0;
        assert_eq!(format!("{sulfur_dioxide:.digits$}"), tonnes);
    }
}

#[test]
fn a_hundred_parts_per_million_of_hydrogen_sulfide_make_151_kilograms_a_day() {
    let layout = layout();
    // 20 million scf a day with 2000 scf of H2S: 2000 / 849.5 = 2.354 kmol.
    let acid = from_scf(2_000);
    assert_eq!(format!("{:.3}", acid as f64 / 1e9), "2.354");
    let methane = from_scf(20_000_000 - 2_000);
    let flue = burn(&layout, &[(CH4, methane), (H2S, acid)], 3 * methane, 100);
    assert_eq!(umol(&flue, SO2), acid);
    assert_eq!(umol(&flue, H2S), 0);
    // 2.354 * 64.06.
    let sulfur_dioxide = kilograms(&layout, &flue, SO2);
    assert_eq!(format!("{sulfur_dioxide:.0}"), "151");
}

#[test]
fn a_flare_at_98_percent_leaves_its_carbon_dioxide_and_its_methane() {
    let layout = layout();
    // A million scf a day: 1e6 / 849.5 = 1177.2 kmol with one carbon atom a molecule.
    let gas = from_scf(1_000_000);
    assert_eq!(format!("{:.1}", gas as f64 / 1e9), "1177.2");
    let tenth = gas / 10;
    let feed = [(CH4, 8 * tenth), (C2H6, tenth), (H2, tenth)];
    let plume = burn(&layout, &feed, 3 * gas, 98);
    // 0.98 * 1177.2 * 44.01 / 1000 and 0.02 * 0.8 * 1177.2 * 16.04 / 1000.
    let carbon_dioxide = kilograms(&layout, &plume, CO2) / 1_000.0;
    let methane = kilograms(&layout, &plume, CH4) / 1_000.0;
    assert_eq!(format!("{carbon_dioxide:.1}"), "50.8");
    assert_eq!(format!("{methane:.2}"), "0.30");
}

/// Whatever comes from a relief valve: its atoms leave the flame as they came, and two in a hundred of each fuel leave unburned.
#[test]
fn ten_thousand_releases_keep_their_atoms() {
    let layout = layout();
    let nmol = |from: &StreamInventory, component| match from.rows().get(&component) {
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            i128::from(*umol) * 1_000 + i128::from(*carry_nmol)
        }
        _ => 0,
    };
    // Knuth's 64-bit linear congruential generator.
    let mut state = 118_u64;
    let mut next = |below: u64| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (state >> 24) % below
    };
    let fuels = [H2, CH4, C2H6, H2S];
    for _ in 0..10_000 {
        // From a whiff to some tons, and each third fuel is missing.
        let scale = 10_u64.pow(next(9) as u32 + 2);
        let gas = fuels.map(|fuel| match next(3) {
            0 => (fuel, 0),
            _ => (fuel, next(scale) as i64 + 1),
        });
        let oxygen = 4 * gas.iter().map(|one| one.1).sum::<i64>() + 1;
        let mut rows = gas.to_vec();
        rows.push((O2, oxygen));
        let came = stream(&layout, &rows);
        let plume = burn(&layout, &gas, oxygen, 98);
        let atoms = |of: &StreamInventory| of.elements(&layout).unwrap().atoms_nmol;
        assert_eq!(atoms(&came), atoms(&plume), "{gas:?}");
        for (fuel, fed) in gas {
            let left = nmol(&plume, fuel) - i128::from(fed) * 20;
            // Whole steps of a reaction burn, and all but methane's take two molecules at once. What is too little for a step stays.
            let step = if fuel == CH4 { 1_000 } else { 2_000 };
            assert!((0..step).contains(&left), "{fuel:?} {left} of {gas:?}");
        }
        let sulfur = nmol(&plume, SO2) + nmol(&plume, H2S);
        assert_eq!(sulfur, i128::from(gas[3].1) * 1_000);
    }
}
