//! BD-376.3: a lump becomes molecules only with a proof, and otherwise keeps its atoms. An extent takes no species below nothing.

use MolecularSolution::{Composition, Impossible};
use forl_balance::realizability::{MolecularSolution, RealizabilityCheck};
use forl_balance::{ReactionColumn, ReactionExtent, StoichMatrix};
use forl_basis::realizability::{
    MolecularTarget, Realizability, RealizabilityOracle, RealizabilityWitness, SubaccountBound,
};
use forl_basis::{ComponentIx, ComponentKind, ComponentLayout};
use forl_stream::{InventoryError, MaterialAmount, MoleculeError, StreamInventory, TraceAccount};
use forl_types::{DependencyRef, Digest32, FixKind, ReferenceKind, Refusal, SpeciesToken};

const CUT: ComponentIx = ComponentIx(0);
const LUMP: ComponentIx = ComponentIx(1);
const METHANE: ComponentIx = ComponentIx(2);
const ETHANE: ComponentIx = ComponentIx(4);
const GASES: [ComponentIx; 2] = [METHANE, ETHANE];

fn layout() -> ComponentLayout {
    let name = |of| ReferenceKind::parse(of).unwrap();
    let card = DependencyRef {
        kind: name("basis"),
        digest: Digest32::of("test.formula", b"gases"),
    };
    let gas = |token, atoms: [(u8, u16); 2]| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(token).unwrap(),
        atoms: atoms.into(),
        standard_state: name("gas"),
    };
    let cut = ComponentKind::Pseudocomponent {
        cut: name("bin"),
        characterization: card.clone(),
    };
    let lump = ComponentKind::AttributedLump {
        class: name("dry-gas"),
        card: card.clone(),
    };
    let slots = vec![
        (CUT, cut),
        (LUMP, lump),
        (METHANE, gas("CH4", [(1, 4), (6, 1)])),
        (ETHANE, gas("C2H6", [(1, 6), (6, 2)])),
    ];
    ComponentLayout::new(card, slots).unwrap()
}

fn lump(carbon: i64, hydrogen: i64, ash_ug: i64) -> MaterialAmount {
    let bulk_umol = [carbon, hydrogen, 0, 0, 0, 0, 0];
    MaterialAmount::Attributed { bulk_umol, ash_ug }
}

fn species(umol: i64, carry_nmol: i16) -> MaterialAmount {
    MaterialAmount::Species { umol, carry_nmol }
}

fn solve(atoms: [i64; 2], bounds: &[SubaccountBound<'_>]) -> MolecularSolution {
    let [carbon, hydrogen] = atoms;
    let target = MolecularTarget {
        candidates: &GASES,
        atoms: &[(1, hydrogen), (6, carbon)],
        bounds,
    };
    RealizabilityCheck.solve(&layout(), &target, 0).unwrap()
}

#[test]
fn a_lump_with_a_composition_becomes_its_molecules() {
    let layout = layout();
    let held = [
        (CUT, lump(70, 120, 5)),
        (LUMP, lump(10, 30, 0)),
        (METHANE, species(3, -400)),
    ];
    let traces = [
        (TraceAccount::OrganicChlorine(CUT), 9),
        (TraceAccount::Mercury, 4),
    ];
    let stream = StreamInventory::new(&layout, held, traces).unwrap();
    let Composition(amounts) = solve([10, 30], &[]) else {
        panic!("five ethanes are ten carbons and thirty hydrogens");
    };
    assert_eq!(amounts, [0, 5]);
    let witness = RealizabilityWitness::Composition(&amounts);
    let written = stream
        .as_molecules(&layout, LUMP, &GASES, &[], &RealizabilityCheck, witness)
        .unwrap();
    let expected = [
        (CUT, lump(70, 120, 5)),
        (METHANE, species(3, -400)),
        (ETHANE, species(5, 0)),
    ];
    let expected = StreamInventory::new(&layout, expected, traces).unwrap();
    assert_eq!(written, expected);
    assert_eq!(written.elements(&layout), stream.elements(&layout));

    // Two methanes and four ethanes come on top of the three methanes that are there.
    let held = [(LUMP, lump(10, 32, 0)), (METHANE, species(3, -400))];
    let stream = StreamInventory::new(&layout, held, []).unwrap();
    let Composition(amounts) = solve([10, 32], &[]) else {
        panic!("two methanes and four ethanes are ten carbons and 32 hydrogens");
    };
    let witness = RealizabilityWitness::Composition(&amounts);
    let written = stream
        .as_molecules(&layout, LUMP, &GASES, &[], &RealizabilityCheck, witness)
        .unwrap();
    let expected = [(METHANE, species(5, -400)), (ETHANE, species(4, 0))];
    let expected = StreamInventory::new(&layout, expected, []).unwrap();
    assert_eq!(written, expected);
}

/// Ten carbons have a mixture of these two gases for every even number of hydrogens from 30 to 40, and for no other.
#[test]
fn a_lump_without_a_composition_is_refused_and_keeps_its_atoms() {
    let layout = layout();
    let four_ethanes = [SubaccountBound {
        coefficients: &[0, 1],
        maximum: 4,
    }];
    let mut cases: Vec<_> = (0..=50).map(|hydrogen| (hydrogen, &[][..])).collect();
    cases.push((30, &four_ethanes));
    let mut refused = 0;
    for (hydrogen, bounds) in cases {
        let held = [(LUMP, lump(10, hydrogen, 0))];
        let stream = StreamInventory::new(&layout, held, []).unwrap();
        let solution = solve([10, hydrogen], bounds);
        let there_is_one = bounds.is_empty() && (30..=40).contains(&hydrogen) && hydrogen % 2 == 0;
        let certificate = match solution {
            Composition(_) => {
                assert!(there_is_one, "{hydrogen}");
                continue;
            }
            Impossible(certificate) => certificate,
            other => panic!("{other:?}"),
        };
        assert!(!there_is_one, "{hydrogen}");
        let before = (stream.digest(), stream.elements(&layout).unwrap());
        let witness = certificate.witness();
        let error = stream
            .as_molecules(&layout, LUMP, &GASES, bounds, &RealizabilityCheck, witness)
            .unwrap_err();
        assert!(matches!(error, MoleculeError::NotRealizable(LUMP)));
        let refusal = error.to_refusal().unwrap().unwrap();
        assert_eq!((refusal.code().value(), refusal.exit().value()), (105, 3));
        assert_eq!(refusal.subcase(), Some("molecular_realizability_failed"));
        let class = "attributed_lump";
        assert_eq!(refusal.fix(), &FixKind::NarrowClaim { class });
        // Nothing reached a species, and the lump still has its atoms.
        assert_eq!(stream.rows().keys().collect::<Vec<_>>(), [&LUMP]);
        let after = (stream.digest(), stream.elements(&layout).unwrap());
        assert_eq!(before, after);
        refused += 1;
    }
    assert_eq!(refused, 51 - 6 + 1);
}

/// Says the same to everything.
struct Says(Realizability);

const YES: Says = Says(Realizability::Realizable);

impl RealizabilityOracle for Says {
    type Error = ();

    fn verify(
        &self,
        _: &ComponentLayout,
        _: &MolecularTarget<'_>,
        _: RealizabilityWitness<'_>,
    ) -> Result<Realizability, ()> {
        Ok(self.0)
    }
}

#[test]
fn what_is_no_proof_or_no_mixture_writes_nothing() {
    let layout = layout();
    let stream = |row, traces: &[(TraceAccount, i64)]| {
        StreamInventory::new(&layout, [row], traces.iter().copied()).unwrap()
    };
    let five = RealizabilityWitness::Composition(&[0, 5]);
    // A composition with other atoms proves nothing, and has no code.
    let other = stream((LUMP, lump(10, 32, 0)), &[]);
    let error = other
        .as_molecules(&layout, LUMP, &GASES, &[], &RealizabilityCheck, five)
        .unwrap_err();
    assert!(matches!(error, MoleculeError::NoProof(_)));
    assert!(error.to_refusal().unwrap().is_none());

    // The right atoms, but ash or chlorine beside them.
    let chlorine = [(TraceAccount::OrganicChlorine(CUT), 1)];
    for (slot, stream) in [
        (LUMP, stream((LUMP, lump(10, 30, 1)), &[])),
        (CUT, stream((CUT, lump(10, 30, 0)), &chlorine)),
    ] {
        let five = RealizabilityWitness::Composition(&[0, 5]);
        let error = stream
            .as_molecules(&layout, slot, &GASES, &[], &RealizabilityCheck, five)
            .unwrap_err();
        assert!(matches!(error, MoleculeError::NotRealizable(ix) if ix == slot));
    }

    // The atoms are counted here too, whatever an oracle says. Ten ethanes less ten methanes are ten carbons and twenty hydrogens.
    let twenty = stream((LUMP, lump(10, 20, 0)), &[]);
    for amounts in [&[-10, 10][..], &[0, 5], &[], &[1, 1]] {
        let witness = RealizabilityWitness::Composition(amounts);
        let error = twenty.as_molecules(&layout, LUMP, &GASES, &[], &YES, witness);
        assert_eq!(
            error,
            Err(MoleculeError::NotRealizable(LUMP)),
            "{amounts:?}"
        );
    }

    // Five ethanes would be right. A negative methane beside them is not left out in silence, and an oracle that says no is believed.
    let thirty = stream((LUMP, lump(10, 30, 0)), &[]);
    let no = Says(Realizability::NotRealizable);
    for (amounts, oracle) in [(&[-1, 5], &YES), (&[0, 5], &no)] {
        let witness = RealizabilityWitness::Composition(amounts);
        let error = thirty.as_molecules(&layout, LUMP, &GASES, &[], oracle, witness);
        assert_eq!(
            error,
            Err(MoleculeError::NotRealizable(LUMP)),
            "{amounts:?}"
        );
    }
    // The stream is on a layout, and on another one nothing is even asked.
    let mut slots = layout.slots().to_vec();
    slots.pop();
    let card = DependencyRef {
        kind: ReferenceKind::parse("basis").unwrap(),
        digest: Digest32::of("test.formula", b"methane"),
    };
    let another = ComponentLayout::new(card, slots).unwrap();
    let witness = RealizabilityWitness::Composition(&[1, 1]);
    let error = thirty.as_molecules(&another, LUMP, &GASES, &[], &RealizabilityCheck, witness);
    let elsewhere = InventoryError::LayoutMismatch;
    assert!(matches!(error, Err(MoleculeError::Inventory(why)) if why == elsewhere));

    let error = |slot, to: &[ComponentIx], amounts: &[i64], held: &StreamInventory| {
        let witness = RealizabilityWitness::Composition(amounts);
        held.as_molecules(&layout, slot, to, &[], &YES, witness)
            .unwrap_err()
    };
    // Methane is no lump, and a lump is no molecule.
    let kind = |ix| MoleculeError::Inventory(InventoryError::ComponentKind(ix));
    let gas = stream((METHANE, species(1, 0)), &[]);
    assert_eq!(error(METHANE, &GASES, &[1, 0], &gas), kind(METHANE));
    let two = [(CUT, lump(1, 1, 0)), (LUMP, lump(1, 4, 0))];
    let two = StreamInventory::new(&layout, two, []).unwrap();
    assert_eq!(error(LUMP, &[CUT], &[1], &two), kind(CUT));
    let full = [(LUMP, lump(1, 4, 0)), (METHANE, species(i64::MAX, 0))];
    let full = StreamInventory::new(&layout, full, []).unwrap();
    let overflow = MoleculeError::Inventory(InventoryError::Overflow);
    assert_eq!(error(LUMP, &GASES, &[1, 0], &full), overflow);
}

/// FX-EDR-20's combustion: three methanes burn with four oxygens only as far as the oxygen goes, two of them.
#[test]
fn an_extent_beyond_the_feed_is_refused_with_exit_3() {
    let name = |of| ReferenceKind::parse(of).unwrap();
    let card = DependencyRef {
        kind: name("basis"),
        digest: Digest32::of("test.formula", b"combustion"),
    };
    let gas = |token, atoms: &[(u8, u16)]| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(token).unwrap(),
        atoms: atoms.into(),
        standard_state: name("gas"),
    };
    let kinds = [
        gas("CH4", &[(1, 4), (6, 1)]),
        gas("O2", &[(8, 2)]),
        gas("CO2", &[(6, 1), (8, 2)]),
        gas("H2O", &[(1, 2), (8, 1)]),
    ];
    let slots: Vec<_> = (0..).map(ComponentIx).zip(kinds).collect();
    let layout = ComponentLayout::new(card, slots).unwrap();
    let components = [0, 1, 2, 3].map(ComponentIx);
    let burning = ReactionColumn {
        index: 0,
        coefficients: [-1, -2, 1, 2].into(),
    };
    let unit = forl_types::UnitCardRef {
        id: forl_types::UnitCardId::parse("card:furnace:l0:combustion@1.0.0").unwrap(),
        digest: Digest32::of("test.card", b"combustion"),
    };
    let matrix = StoichMatrix::admit_in_layout(unit, &layout, &components, vec![burning]).unwrap();
    let feed: Vec<_> = components.into_iter().zip([3, 4, 0, 0]).collect();
    let burn = |extent| matrix.apply_in_layout(&layout, &feed, &[(0, ReactionExtent(extent))]);
    let amounts: Vec<_> = burn(2).unwrap().into_iter().map(|row| row.1).collect();
    assert_eq!(amounts, [1, 0, 2, 4]);
    // Three would take two more oxygens than there are, and minus one would make methane out of nothing.
    for extent in [3, -1] {
        let error = burn(extent).unwrap_err();
        let code = error.refusal_code().unwrap();
        let said = format!("{error:?}");
        let refusal = Refusal::new(code, error.subcase(), "forl-balance", said).unwrap();
        assert_eq!((refusal.code().value(), refusal.exit().value()), (105, 3));
        assert_eq!(refusal.subcase(), Some("extent_drives_species_negative"));
        assert_eq!(refusal.fix(), &FixKind::NarrowDomain);
    }
}
