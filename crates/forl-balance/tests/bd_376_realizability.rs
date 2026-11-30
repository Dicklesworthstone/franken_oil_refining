use forl_balance::realizability::{RealizabilityCheck, WitnessError};
use forl_basis::{
    ComponentIx, ComponentKind, ComponentLayout,
    realizability::{MolecularTarget, Realizability, RealizabilityOracle, RealizabilityWitness, SubaccountBound},
};
use forl_types::{DependencyRef, Digest32, ReferenceKind, SpeciesToken};

const CANDIDATES: &[ComponentIx] = &[ComponentIx(1), ComponentIx(3)];

fn layout() -> ComponentLayout {
    let reference = DependencyRef {
        kind: ReferenceKind::parse("basis").unwrap(),
        digest: Digest32::of("test.formula", b"hydrocarbons"),
    };
    let gas = |token, h, c| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(token).unwrap(),
        atoms: vec![(1, h), (6, c)].into(),
        standard_state: ReferenceKind::parse("gas").unwrap(),
    };
    ComponentLayout::new(reference, vec![
        (ComponentIx(1), gas("CH4", 4, 1)),
        (ComponentIx(3), gas("C2H6", 6, 2)),
    ]).unwrap()
}

#[test]
fn realizability_requires_nonnegative_integral_species_and_exact_atom_totals() {
    use RealizabilityWitness::*;
    let layout = layout();
    // Enumerate all H targets at fixed C=10. Use the integer, separating,
    // or lattice witness from the plan, then deliberately corrupt each one.
    for h in 0..=50i64 {
        let target = MolecularTarget { candidates: CANDIDATES, atoms: &[(1, h), (6, 10)], bounds: &[] };
        let verify = |w| RealizabilityCheck.verify(&layout, &target, w);
        if !(30..=40).contains(&h) {
            let y: &[(u8, i64)] = if h < 30 { &[(1, 1), (6, -3)] } else { &[(1, -1), (6, 4)] };
            assert_eq!(verify(Separation { elements: y, bounds: &[] }).unwrap(), Realizability::NotRealizable);
        } else if h % 2 != 0 {
            assert_eq!(verify(Lattice { elements: &[(1, 1)], modulus: 2 }).unwrap(), Realizability::NotRealizable);
        } else {
            let ethane = (40 - h) / 2;
            let quantities = [10 - 2 * ethane, ethane];
            assert_eq!(RealizabilityCheck.verify(&layout, &target, Composition(&quantities)).unwrap(), Realizability::Realizable);
        }
        assert!(verify(Composition(&[-10, 10])).is_err());
        assert!(verify(Separation { elements: &[], bounds: &[] }).is_err());
        assert!(verify(Lattice { elements: &[(1, 1)], modulus: 1 }).is_err());
    }
}

#[test]
fn subaccount_bound_can_rule_out_an_atom_balanced_composition() {
    use RealizabilityWitness::*;
    let layout = layout();
    // H=40 and C=10 uniquely require 10 methane. Add the bound methane <= 9.
    let bounds = [SubaccountBound { coefficients: &[1, 0], maximum: 9 }];
    let target = MolecularTarget { candidates: CANDIDATES, atoms: &[(1, 40), (6, 10)], bounds: &bounds };
    let verify = |w| RealizabilityCheck.verify(&layout, &target, w);
    assert!(matches!(verify(Composition(&[10, 0])), Err(WitnessError::InvalidWitness)));
    assert_eq!(verify(Separation { elements: &[(1, -1), (6, 3)], bounds: &[1] }).unwrap(),
               Realizability::NotRealizable);
    assert!(verify(Separation { elements: &[(1, -1), (6, 3)], bounds: &[-1] }).is_err());
    assert!(verify(Separation { elements: &[(1, -1), (6, 3)], bounds: &[0] }).is_err());
}
