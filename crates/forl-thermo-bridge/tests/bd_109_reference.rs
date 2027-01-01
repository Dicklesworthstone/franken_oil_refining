//! One reference for all energies of a network, few components for many cuts, and no cut in a Gibbs reactor (BD-109, §55.1, §55.3).

use HeatingValueConvention::{Higher, Lower};
use RefPhase::{Gas, Liquid};
use forl_balance::IntegerApportioner;
use forl_basis::{ComponentIx, ComponentKind, ComponentLayout};
use forl_stream::energy::FlowEnthalpyPort;
use forl_thermo_bridge::EnthalpyReferenceId;
use forl_thermo_bridge::gas::{GasData, GasError};
use forl_thermo_bridge::package::{Datum, PhaseWeights, Reduction, Source, ThermoError};
use forl_thermo_bridge::records::{HeatRecord, STANDARD_K};
use forl_thermo_bridge::reference::{
    EnergyPort, EnthalpyReference, EnthalpyTransform, Formation, Heat, HeatCard,
    HeatingValueConvention, RefPhase, STANDARD_PA, gains,
};
use forl_thermo_bridge::tube::LiquidWater;
use forl_thermo_bridge::water::Steam;
use forl_types::{DependencyRef, Digest32, ReferenceKind, Refusal, SpeciesToken};

/// The label of GRI-Mech's polynomials, which count from the elements at 298.15 K.
const GRI: &str = "gri30-reference-elements-298.15K";
const SOURCE: Source = Source {
    entry: Digest32::from_bytes([1; 32]),
    uncertainty: None,
};

/// The plan's table (§55.3), in kJ/mol.
fn table(water: HeatingValueConvention) -> EnthalpyReference {
    let row = |species: &str, phase, gram, kj, within_j_mol| Formation {
        species: species.to_owned(),
        phase,
        kg_mol: gram / 1e3,
        j_mol: kj * 1e3,
        within_j_mol,
        source: SOURCE,
    };
    let rows = vec![
        row("CH4", Gas, 16.043, -74.87, 400.0),
        row("CO2", Gas, 44.009, -393.51, 130.0),
        row("CO", Gas, 28.010, -110.53, 170.0),
        row("H2O", Liquid, 18.015_268, -285.83, 40.0),
        row("H2O", Gas, 18.015_268, -241.83, 40.0),
        row("H2", Gas, 2.015_88, 0.0, 10.0),
        row("O2", Gas, 31.998, 0.0, 10.0),
    ];
    EnthalpyReference::new(rows, [GRI.to_owned()].into(), water).unwrap()
}

fn gri(species: &str) -> HeatRecord {
    GasData::gri30().unwrap().record(species).unwrap()
}

/// A code, a subcase and an exit that the catalogue has for this crate.
fn refused<T: std::fmt::Debug>(result: Result<T, ThermoError>) -> (u16, Option<&'static str>, u8) {
    let error = result.unwrap_err();
    let (code, subcase) = (error.refusal_code().expect("a code"), error.subcase());
    let row = Refusal::new(code, subcase, "forl-thermo-bridge", error.to_string());
    (code, subcase, row.expect("registered").exit().value())
}

const MISMATCH: (u16, Option<&str>, u8) = (924, Some("energy_reference_mismatch"), 5);

#[test]
fn water_counts_from_its_elements_through_the_steam_tables() {
    let reference = table(Higher);
    let transform = reference.steam_tables().unwrap();
    let formation: f64 = -285_830.0 / 0.018_015_268;
    assert!((formation + 15.866e6).abs() < 500.0);
    let there = LiquidWater::at(STANDARD_K, STANDARD_PA).unwrap().j_kg;
    assert!((there - 104.93e3).abs() < 20.0, "{there}");
    assert!((transform.offset_j_kg() - (formation - there)).abs() < 1e-6);
    let at_rest = transform.apply(&Heat::of_steam_tables(there)).unwrap();
    assert!((at_rest.j_kg - formation).abs() < 1e-6);

    // Thin steam by the steam tables, and by the elements and the polynomial of a gas. The table's own numbers leave room for 80 J/mol.
    let gas = reference.record("H2O", Gas, gri("H2O"), &Datum::Named(GRI.to_owned()));
    let gas = gas.unwrap();
    for kelvin in [350.0, 400.0, 500.0, 700.0] {
        let steam = Steam::at(kelvin, 2e3).unwrap();
        let by_steam = transform.apply(&Heat::of_steam_tables(steam.j_kg)).unwrap();
        let by_gas = gas.enthalpy(kelvin).unwrap();
        let apart = by_steam.j_kg * 0.018_015_268 - by_gas;
        assert!(apart.abs() < 80.0, "{kelvin} K: {apart} J/mol");
    }
}

#[test]
fn a_loop_of_water_and_steam_closes_and_the_offset_goes_out() {
    let reference = table(Higher);
    let transform = reference.steam_tables().unwrap();
    let port = EnergyPort {
        reference: reference.id(),
        transform: Some(transform.digest()),
    };
    let there = [
        LiquidWater::at(378.15, 4.5e6).unwrap().j_kg,
        Steam::at(673.15, 4.3e6).unwrap().j_kg,
        Steam::at(673.15, 4.3e6)
            .unwrap()
            .falls_to(4e5)
            .unwrap()
            .j_kg,
        LiquidWater::at(410.0, 4e5).unwrap().j_kg,
    ];
    let kilograms = 12_500.0;
    let flow = |j_kg: f64| {
        let heat = transform.apply(&Heat::of_steam_tables(j_kg)).unwrap();
        let flow = port.takes(kilograms, &heat).unwrap();
        flow.flow_enthalpy_on(reference.id()).unwrap()
    };
    let mut around = 0;
    for i in 0..4 {
        let (from, to) = (there[i], there[(i + 1) % 4]);
        let takes = flow(to) - flow(from);
        assert!((takes as f64 - kilograms * (to - from)).abs() <= 1.0);
        around += takes;
    }
    assert_eq!(around, 0);
}

#[test]
fn methane_gives_off_what_the_table_says_and_two_conventions_are_not_compared() {
    let burnt = |water| {
        let burns = [("CO2", Gas, 1.0), ("O2", Gas, -2.0)];
        table(water)
            .heating_value(("CH4", Gas), &burns, 2.0)
            .unwrap()
    };
    let (higher, lower) = (burnt(Higher), burnt(Lower));
    assert!((higher.j_mol - 890.30e3).abs() < 1e-6 && (lower.j_mol - 802.30e3).abs() < 1e-6);
    assert!((higher.j_kg - 55.495e6).abs() < 1e3, "{}", higher.j_kg);
    assert!((lower.j_kg - 50.009e6).abs() < 1e3, "{}", lower.j_kg);
    let apart = higher.j_mol - lower.j_mol;
    assert!((apart - 2.0 * 44.00e3).abs() < 1e-6);
    assert_eq!(refused(higher.more_than(&lower)), MISMATCH);

    let hydrogen = table(Higher).heating_value(("H2", Gas), &[("O2", Gas, -0.5)], 1.0);
    let more = higher.more_than(&hydrogen.unwrap()).unwrap();
    assert!((more - (890.30e3 - 285.83e3)).abs() < 1e-6);
}

#[test]
fn a_number_from_elsewhere_is_refused_and_none_goes_through_twice() {
    let reference = table(Higher);
    let transform = reference.steam_tables().unwrap();
    let port = EnergyPort {
        reference: reference.id(),
        transform: Some(transform.digest()),
    };
    let bare = Heat::of_steam_tables(Steam::at(600.0, 1e6).unwrap().j_kg);
    let good = transform.apply(&bare).unwrap();
    assert!(port.takes(3.0, &good).is_ok());

    assert_eq!(refused(port.takes(3.0, &bare)), MISMATCH);
    assert_eq!(refused(transform.apply(&good)), MISMATCH, "twice");
    // A steam table's number that says it counts from the elements has come through no transform.
    let liar = Heat {
        datum: Datum::Formation(reference.id()),
        ..bare.clone()
    };
    assert_eq!(refused(port.takes(3.0, &liar)), MISMATCH);
    // Nor through the registered one, if the constant is another.
    let wrong = EnthalpyTransform::between(Datum::If97, 0.0, reference.id(), -15.866e6);
    let wrong = wrong.apply(&bare).unwrap();
    assert_eq!(refused(port.takes(3.0, &wrong)), MISMATCH);
    let elsewhere = EnergyPort {
        reference: table(Lower).id(),
        ..port
    };
    assert_eq!(refused(elsewhere.takes(3.0, &good)), MISMATCH);
    // A number that already counts from there needs no transform, and its port has none.
    let own = EnergyPort {
        transform: None,
        ..port
    };
    assert!(own.takes(3.0, &liar).is_ok());
    assert!(matches!(
        port.takes(1e300, &good),
        Err(ThermoError::Malformed(_))
    ));
}

#[test]
fn a_record_is_raised_or_checked_or_refused_by_what_it_says_of_its_zero() {
    let reference = table(Higher);
    let record = |record, datum: Datum| reference.record("CH4", Gas, record, &datum);
    let gri = gri("CH4");
    let label = || Datum::Named(GRI.to_owned());
    assert_eq!(record(gri, label()), Ok(gri));
    assert_eq!(record(gri, Datum::Formation(reference.id())), Ok(gri));
    // Its word is not enough: it would have to lie where the table has methane.
    let apart = gri.raised(1_000.0);
    assert_eq!(refused(record(apart, label())), (924, None, 5));
    let claims = Datum::Formation(reference.id());
    assert_eq!(refused(record(apart, claims)), MISMATCH);

    // One that counts from 298.15 K gets the heat of formation, and what it says of its zero has to be true.
    let sensible = HeatRecord::line(4.0, 0.001, [250.0, 900.0]).unwrap();
    let from = |zero_k| Datum::SensibleOnly { zero_k };
    let raised = record(sensible, from(STANDARD_K)).unwrap();
    assert!((raised.formation() + 74_870.0).abs() < 1e-6);
    let [low, high] = [400.0, 800.0].map(|k| raised.enthalpy(k).unwrap());
    let [cool, warm] = [400.0, 800.0].map(|k| sensible.enthalpy(k).unwrap());
    assert!((high - low - (warm - cool)).abs() < 1e-6);
    assert_eq!(refused(record(sensible, from(400.0))), (924, None, 5));

    let unknown = Datum::Named("NASA-TP-2002-211556-reference-elements-298.15K-1bar".to_owned());
    assert_eq!(refused(record(gri, unknown)), (924, None, 5));
    let other = Datum::Formation(EnthalpyReferenceId(Digest32::from_bytes([9; 32])));
    assert_eq!(refused(record(gri, other)), MISMATCH);
    assert_eq!(refused(record(gri, Datum::If97)), MISMATCH);
}

#[test]
fn what_reacts_moves_the_offsets_by_its_heats_of_formation_and_no_more() {
    let reference = table(Higher);
    // CH4 + H2O -> CO + 3 H2 and CO + H2O -> CO2 + H2, as columns, and how far each has gone.
    let species = ["CH4", "H2O", "CO", "H2", "CO2"];
    let [reforming, shift] = [[-1, -1, 1, 3, 0], [0, -1, -1, 1, 1]];
    let (far, less_far) = (37, 11);
    let feed = [40, 130, 2, 5, 1];
    let left: [i32; 5] =
        std::array::from_fn(|i| feed[i] + far * reforming[i] + less_far * shift[i]);
    let bare = species.map(|name| {
        let own = gri(name);
        own.raised(-own.formation())
    });
    let raised: Vec<_> = (species.iter().zip(&bare))
        .map(|(name, record)| {
            let zero_k = STANDARD_K;
            let datum = Datum::SensibleOnly { zero_k };
            reference.record(name, Gas, *record, &datum).unwrap()
        })
        .collect();
    let holds = |records: &[HeatRecord], moles: [i32; 5], kelvin| {
        let each = records.iter().zip(moles);
        let each = each.map(|(record, mol)| f64::from(mol) * record.enthalpy(kelvin).unwrap());
        each.sum::<f64>()
    };
    let takes =
        |records: &[HeatRecord]| holds(records, left, 1_123.15) - holds(records, feed, 800.0);
    let changes: Vec<_> = (species.iter().zip(left).zip(feed))
        .map(|((name, after), before)| (*name, Gas, f64::from(after - before)))
        .collect();
    let reaction = reference.reaction_j(&changes).unwrap();
    let kj = f64::from(far) * (241.83 + 74.87 - 110.53)
        + f64::from(less_far) * (241.83 + 110.53 - 393.51);
    assert!((reaction - kj * 1e3).abs() < 1e-6, "{reaction}");
    let moved = takes(&raised) - takes(&bare);
    assert!((moved - reaction).abs() < 1e-5, "{moved} {reaction}");
}

#[test]
fn cards_that_make_heat_on_a_round_trip_are_found() {
    let card = |from, to, takes_j_kg| HeatCard {
        from,
        to,
        takes_j_kg,
    };
    // Water boils, falls through a turbine and condenses. The turbine's work is what the steam gives off there.
    let honest = [
        card(0, 1, 2.75e6),
        card(1, 2, -0.60e6),
        card(2, 0, -2.15e6),
        card(1, 0, -2.75e6),
        card(0, 3, 0.4e6),
        card(3, 1, 2.35e6),
    ];
    assert_eq!(gains(&honest, 0.1), None);
    assert_eq!(gains(&[], 0.1), None);

    // Each of these is within 15 % of the truth, and nobody would refuse one alone.
    let mut two = honest;
    two[4].takes_j_kg *= 0.88;
    two[2].takes_j_kg *= 1.12;
    for (now, then) in two.iter().zip(&honest) {
        assert!((now.takes_j_kg / then.takes_j_kg - 1.0).abs() < 0.15);
    }
    let (trip, gives) = gains(&two, 0.1).unwrap();
    let mut state = two[trip[0]].from;
    for &i in &trip {
        assert_eq!(two[i].from, state);
        state = two[i].to;
    }
    assert_eq!(state, two[trip[0]].from, "a round trip");
    assert!(trip.contains(&2) || trip.contains(&4), "{trip:?}");
    let sum: f64 = trip.iter().map(|&i| two[i].takes_j_kg).sum();
    assert!(gives > 0.04e6 && (gives + sum).abs() < 1e-6);

    // Too little to be more than what the cards may be wrong by, and a card that costs heat is no gain.
    let pair = |off| [card(0, 1, 2.75e6 - off), card(1, 0, -2.75e6)];
    assert_eq!(gains(&pair(0.19), 0.1), None);
    assert_eq!(gains(&pair(0.21), 0.1).unwrap().0.len(), 2);
    assert_eq!(gains(&pair(-1e5), 0.1), None);
    assert_eq!(gains(&[card(4, 4, -1.0)], 0.1), Some((vec![0], 1.0)));
    // Roads that lead out of the trip are no part of it, though they are the last to get shorter.
    let roads = [
        card(0, 1, -2.0),
        card(1, 0, 1.0),
        card(1, 2, 0.0),
        card(2, 3, 0.0),
    ];
    let (mut trip, gives) = gains(&roads, 0.0).unwrap();
    trip.sort();
    assert_eq!((trip, gives), (vec![0, 1], 1.0));
}

/// 180 cuts, five kelvin wide.
fn cuts() -> Vec<f64> {
    (0..180).map(|i| 302.5 + 5.0 * f64::from(i)).collect()
}

#[test]
fn many_cuts_part_as_their_lumps_do() {
    let kg: Vec<f64> = (0..180).map(|i| 1.0 + f64::from(i * 37 % 11)).collect();
    let thirds = Reduction::new(cuts(), (0..180).map(|i| i / 3).collect()).unwrap();
    let lumps = thirds.lumps(&kg).unwrap();
    assert_eq!(lumps.len(), 60);
    let whole: f64 = lumps.iter().map(|lump| lump.kg).sum();
    assert_eq!(whole, kg.iter().sum::<f64>());
    let moment = |kg: &[f64], k: &[f64]| kg.iter().zip(k).map(|(m, k)| m * k).sum::<f64>();
    let (of, at): (Vec<_>, Vec<_>) = lumps.iter().map(|l| (l.kg, l.boils_k.unwrap())).unzip();
    assert!((moment(&of, &at) / moment(&kg, &cuts()) - 1.0).abs() < 1e-14);
    // To reduce the lumps again changes nothing.
    let again = Reduction::new(at, (0..60).collect()).unwrap();
    assert_eq!(again.lumps(&of).unwrap(), lumps);
    let empty = thirds.lumps(&[&[0.0; 3], &kg[3..]].concat()).unwrap();
    assert_eq!((empty[0].kg, empty[0].boils_k), (0.0, None));

    // A lump out of cuts that lie on both sides of another's stands for neither.
    let mixed: Vec<usize> = (0..180)
        .map(|i| if i / 30 == 2 { 1 } else { i / 30 })
        .collect();
    let mixed: Vec<usize> = mixed.iter().map(|&l| [0, 1, 1, 0, 2, 3][l]).collect();
    let mixed = Reduction::new(cuts(), mixed).unwrap();
    assert_eq!(refused(mixed.lumps(&kg)), (925, None, 3));
    // It is the stream that decides: with nothing on the far side the mean stays at home.
    let mut near = kg.clone();
    near[90..120].fill(0.0);
    assert!(mixed.lumps(&near).is_ok());

    // Of three cuts the outer two are one lump. It boils on average where one of them does, or where the cut between them does.
    let around = Reduction::new(vec![300.0, 310.0, 320.0], vec![0, 1, 0]).unwrap();
    for (lightest, own) in [(0.8, true), (0.7, false), (0.3, false), (0.2, true)] {
        let said = around.lumps(&[lightest, 1.0, 1.0 - lightest]);
        assert_eq!(said.is_ok(), own, "{lightest}: {said:?}");
    }
    let sixty_five = Reduction::new(cuts(), (0..180).map(|i: usize| i.min(64)).collect());
    assert_eq!(refused(sixty_five), (106, None, 3));
    for (boils, lump_of) in [
        (cuts(), vec![0; 179]),
        (vec![400.0, 300.0], vec![0, 1]),
        (vec![300.0, 400.0], vec![0, 2]),
        (vec![300.0, f64::INFINITY], vec![0, 0]),
    ] {
        let bad = Reduction::new(boils, lump_of);
        assert!(matches!(bad, Err(ThermoError::Malformed(_))), "{bad:?}");
    }
    assert!(thirds.lumps(&kg[1..]).is_err());

    // The split of the lumps, as a flash would leave it: every third part more of each is vapor.
    let parts = 1_000_u64;
    let vapor = |lump: usize| parts - 1 - 16 * lump as u64;
    let mut record = [5; 32].to_vec();
    record.extend(parts.to_le_bytes());
    for lump in 0..60 {
        record.extend((lump as u32).to_le_bytes());
        record.extend(vapor(lump).to_le_bytes());
    }
    let split = PhaseWeights::decode(&record).unwrap();
    let slots: Vec<_> = (100..280).map(ComponentIx).collect();
    let of_cuts = thirds.cuts(&split, &slots).unwrap();
    assert_eq!(of_cuts.receipt(), split.receipt());
    let stock: Vec<_> = slots
        .iter()
        .map(|&slot| (slot, i128::from(slot.0) * 1_000_003))
        .collect();
    let parted = of_cuts.transfer(&IntegerApportioner, &stock).unwrap();
    for (i, (one, (_, amount))) in parted.iter().zip(&stock).enumerate() {
        assert_eq!(one.liquid + one.vapor, *amount);
        let exact = *amount as f64 * vapor(i / 3) as f64 / parts as f64;
        assert!((one.vapor as f64 - exact).abs() <= 1.0, "{i}");
    }
    assert!(thirds.cuts(&split, &slots[1..]).is_err());
    let few = PhaseWeights::decode(&record[..40 + 12 * 59]).unwrap();
    assert!(thirds.cuts(&few, &slots).is_err());
}

#[test]
fn a_cut_or_a_lump_is_no_feed_for_a_gibbs_reactor() {
    let name = |of: &str| ReferenceKind::parse(of).unwrap();
    let card = || DependencyRef {
        kind: name("fixture-card"),
        digest: Digest32::from_bytes([4; 32]),
    };
    let molecule = |token: &str, atoms: &[(u8, u16)]| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(token).unwrap(),
        atoms: atoms.into(),
        standard_state: name("ideal-gas"),
    };
    let slots = vec![
        molecule("test.methane", &[(1, 4), (6, 1)]),
        molecule("test.steam", &[(1, 2), (8, 1)]),
        ComponentKind::Pseudocomponent {
            cut: name("cut"),
            characterization: card(),
        },
        ComponentKind::AttributedLump {
            class: name("lump"),
            card: card(),
        },
        molecule("test.hydrogen-sulfide", &[(1, 2), (16, 1)]),
    ];
    let slots = slots.into_iter().enumerate();
    let slots = slots
        .map(|(i, kind)| (ComponentIx(i as u32), kind))
        .collect();
    let layout = ComponentLayout::new(card(), slots).unwrap();
    let gas = GasData::gri30().unwrap();
    let ask = |feed: &[(u32, &str, f64)]| {
        let feed: Vec<_> = feed
            .iter()
            .map(|&(i, gas, mol)| (ComponentIx(i), gas, mol))
            .collect();
        gas.equilibrium_of(1_100.0, 2e6, &layout, &feed)
    };
    let good = ask(&[(0, "CH4", 1.0), (1, "H2O", 3.0)]).unwrap();
    let plain = gas.equilibrium(1_100.0, 2e6, &[("CH4", 1.0), ("H2O", 3.0)]);
    assert_eq!(good, plain.unwrap());

    for (slot, subcase) in [(2, None), (3, Some("lump_bound_as_molecule"))] {
        let error = ask(&[(0, "CH4", 1.0), (slot, "C3H8", 1.0)]).unwrap_err();
        let GasError::Layout(cause) = &error else {
            panic!("{error:?}")
        };
        assert_eq!(
            (error.refusal_code(), cause.subcase()),
            (Some(917), subcase)
        );
        let row = Refusal::new(917, subcase, "forl-thermo-bridge", error.to_string());
        assert_eq!(row.expect("registered").exit().value(), 5);
    }
    // Another gas's name, an element that the gases do not have, and a gas that is none.
    assert_eq!(
        ask(&[(0, "C2H4", 1.0)]),
        Err(GasError::OtherAtoms("C2H4".to_owned()))
    );
    assert_eq!(
        ask(&[(4, "H2", 1.0)]),
        Err(GasError::OtherAtoms("H2".to_owned()))
    );
    assert_eq!(
        ask(&[(0, "CH5", 1.0)]),
        Err(GasError::UnknownSpecies("CH5".to_owned()))
    );
}

#[test]
fn a_reference_is_named_by_everything_in_it() {
    let row = |j_mol, source| Formation {
        species: "CO".to_owned(),
        phase: Gas,
        kg_mol: 0.02801,
        j_mol,
        within_j_mol: 170.0,
        source,
    };
    let known = Source {
        uncertainty: Some(Digest32::from_bytes([2; 32])),
        ..SOURCE
    };
    let of = |rows, labels: &[&str], water| {
        let labels = labels.iter().map(|&label| label.to_owned()).collect();
        EnthalpyReference::new(rows, labels, water)
    };
    let one = |row, labels: &[&str], water| of(vec![row], labels, water).unwrap().id();
    let first = one(row(-110_530.0, SOURCE), &[], Higher);
    assert_eq!(first, one(row(-110_530.0, SOURCE), &[], Higher));
    let solid = Formation {
        phase: RefPhase::Solid,
        ..row(-110_530.0, SOURCE)
    };
    for other in [
        one(row(-110_530.0, SOURCE), &[], Lower),
        one(row(-110_531.0, SOURCE), &[], Higher),
        one(row(-110_530.0, known), &[], Higher),
        one(row(-110_530.0, SOURCE), &["a"], Higher),
        one(solid, &[], Higher),
    ] {
        assert_ne!(first, other);
    }
    let twice = of(vec![row(1.0, SOURCE), row(2.0, SOURCE)], &[], Higher);
    let nothing = of(vec![row(f64::NAN, SOURCE)], &[], Higher);
    for bad in [twice, nothing] {
        assert!(matches!(bad, Err(ThermoError::Malformed(_))));
    }
    assert!(table(Higher).formation("CO", Liquid).is_err());
}
