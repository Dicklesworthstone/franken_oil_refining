use forl_balance::{FormulaColumn, ReactionColumn, ReactionError, ReactionExtent, StoichMatrix};
use forl_basis::ComponentIx;
use forl_types::{Digest32, Refusal, SpeciesToken, UnitCardId, UnitCardRef};

fn card() -> UnitCardRef {
    UnitCardRef {
        id: UnitCardId::parse("card:test:l1:reaction@0.1.0").unwrap(),
        digest: Digest32::of("test.card", b"FX-EDR-20"),
    }
}

fn formula(i: u32, token: &str, atoms: &[(u8, u16)]) -> FormulaColumn {
    FormulaColumn {
        component: ComponentIx(i),
        species: SpeciesToken::parse(token).unwrap(),
        atoms: atoms.into(),
    }
}

fn reaction(index: u32, coefficients: &[i32]) -> ReactionColumn {
    ReactionColumn {
        index,
        coefficients: coefficients.into(),
    }
}

fn feed(amounts: &[i64]) -> Vec<(ComponentIx, i64)> {
    amounts
        .iter()
        .enumerate()
        .map(|(i, &n)| (ComponentIx(i as u32), n))
        .collect()
}

fn smr() -> Vec<FormulaColumn> {
    vec![
        formula(0, "CH4", &[(1, 4), (6, 1)]),
        formula(1, "H2O", &[(1, 2), (8, 1)]),
        formula(2, "CO", &[(6, 1), (8, 1)]),
        formula(3, "CO2", &[(6, 1), (8, 2)]),
        formula(4, "H2", &[(1, 2)]),
    ]
}

#[test]
fn combustion_changes_species_and_preserves_each_element() {
    let species = vec![
        formula(0, "CH4", &[(1, 4), (6, 1)]),
        formula(1, "O2", &[(8, 2)]),
        formula(2, "CO2", &[(6, 1), (8, 2)]),
        formula(3, "H2O", &[(1, 2), (8, 1)]),
    ];
    let matrix = StoichMatrix::admit(card(), species, vec![reaction(9, &[-1, -2, 1, 2])]).unwrap();
    let input = feed(&[1_000_000, 2_100_000, 0, 0]);
    let output = matrix
        .apply(&input, &[(9, ReactionExtent(1_000_000))])
        .unwrap();
    assert_eq!(output, feed(&[0, 100_000, 1_000_000, 2_000_000]));
    // An independent element inventory in C, H, O order.
    for state in [&input, &output] {
        let n: Vec<_> = state.iter().map(|&(_, v)| v).collect();
        assert_eq!(
            [n[0] + n[2], 4 * n[0] + 2 * n[3], 2 * n[1] + 2 * n[2] + n[3]],
            [1_000_000, 4_000_000, 4_200_000]
        );
    }
}

#[test]
fn coupled_reforming_and_shift_check_the_joint_result() {
    // Shift comes first, and consumes CO absent from the original feed.
    let matrix = StoichMatrix::admit(
        card(),
        smr(),
        vec![
            reaction(1, &[0, -1, -1, 1, 1]),
            reaction(2, &[-1, -1, 1, 0, 3]),
        ],
    )
    .unwrap();
    let input = feed(&[1_000_000, 3_000_000, 0, 0, 0]);
    let extents = [(1, ReactionExtent(300_000)), (2, ReactionExtent(700_000))];
    assert_eq!(
        matrix.apply(&input, &extents).unwrap(),
        feed(&[300_000, 2_000_000, 400_000, 300_000, 2_400_000])
    );
    let wrong = [(2, ReactionExtent(300_000)), (1, ReactionExtent(700_000))];
    assert_eq!(
        matrix.apply(&input, &wrong),
        Err(ReactionError::ExtentMismatch)
    );
}

#[test]
fn bad_formula_or_unbalanced_card_is_refused_on_load() {
    let bad = vec![reaction(1, &[-1, -1, 1, 0, 2])];
    let failure = StoichMatrix::admit(card(), smr(), bad.clone()).unwrap_err();
    assert_eq!(
        failure,
        ReactionError::NonConserving {
            reaction: 1,
            residual: [(1, -2)].into()
        }
    );
    assert_eq!(failure.subcase(), Some("reaction_matrix_not_conserving"));
    let mut species = smr();
    species[0].atoms = vec![(1, 2), (1, 2)].into();
    assert_eq!(
        StoichMatrix::admit(card(), species, bad),
        Err(ReactionError::InvalidFormula(ComponentIx(0)))
    );
}

/// Species and reactions come in rising order and once each, and there is at least one of both.
#[test]
fn a_card_out_of_order_or_empty_is_refused_on_load() {
    let good = || vec![reaction(1, &[-1, -1, 1, 0, 3])];
    assert!(StoichMatrix::admit(card(), smr(), good()).is_ok());
    let mut twice = smr();
    twice[1].component = twice[0].component;
    let mut swapped = smr();
    swapped.swap(0, 1);
    for (species, reactions) in [
        (twice, good()),
        (swapped, good()),
        (vec![], good()),
        (smr(), vec![]),
        (smr(), [good(), good()].concat()),
    ] {
        assert_eq!(
            StoichMatrix::admit(card(), species, reactions),
            Err(ReactionError::InvalidLayout)
        );
    }
}

#[test]
fn rejects_a_negative_or_unrepresentable_output_without_touching_feed() {
    let matrix = StoichMatrix::admit(card(), smr(), vec![reaction(1, &[-1, -1, 1, 0, 3])]).unwrap();
    let input = feed(&[0, 20, 0, 0, 0]);
    let error = matrix.apply(&input, &[(1, ReactionExtent(1))]).unwrap_err();
    assert_eq!(error, ReactionError::NegativeInventory(ComponentIx(0)));
    assert_eq!(error.refusal_code(), Some(105));
    assert_eq!(error.subcase(), Some("extent_drives_species_negative"));
    let input = feed(&[1, 20, 0, 0, i64::MAX]);
    assert_eq!(
        matrix.apply(&input, &[(1, ReactionExtent(1))]),
        Err(ReactionError::AmountOutOfRange(ComponentIx(4)))
    );
    assert_eq!(input, feed(&[1, 20, 0, 0, i64::MAX]));
    let mut mismatched = input.clone();
    mismatched.swap(1, 2);
    assert_eq!(
        matrix.apply(&mismatched, &[(1, ReactionExtent(1))]),
        Err(ReactionError::InventoryMismatch)
    );
}

#[test]
fn a_species_token_has_one_formula_across_layout_slots() {
    // The declared atoms balance even with the conflicting identity:
    //   CH4(slot 0) -> CH4(slot 1, falsely CH2) + H2.
    let mut columns = vec![
        formula(0, "CH4", &[(1, 4), (6, 1)]),
        formula(1, "CH4", &[(1, 2), (6, 1)]),
        formula(2, "H2", &[(1, 2)]),
    ];
    assert_eq!(
        StoichMatrix::admit(card(), columns.clone(), vec![reaction(1, &[-1, 1, 1])]),
        Err(ReactionError::ConflictingFormula {
            first: ComponentIx(0),
            conflicting: ComponentIx(1)
        }),
    );
    // Transfer between phase slots carrying an identical formula is valid.
    columns[1].atoms = columns[0].atoms.clone();
    let matrix = StoichMatrix::admit(card(), columns, vec![reaction(1, &[-1, 1, 0])]).unwrap();
    assert_eq!(
        matrix
            .apply(&feed(&[1, 0, 0]), &[(1, ReactionExtent(1))])
            .unwrap(),
        feed(&[0, 1, 0])
    );
}

/// Atoms of one element that one turnover of the card's first reaction takes in and gives out, counted from the admitted formulas.
fn both_sides(matrix: &StoichMatrix, element: u8) -> [i64; 2] {
    let mut sides = [0; 2];
    let coefficients = &matrix.reactions()[0].coefficients;
    for (species, &coefficient) in matrix.species().iter().zip(coefficients) {
        for &(z, count) in &species.atoms {
            if z == element {
                sides[usize::from(coefficient > 0)] +=
                    i64::from(coefficient).abs() * i64::from(count);
            }
        }
    }
    sides
}

/// CH4 + 2 O2 = CO2 + 2 H2O has 1 C, 4 H and 4 O on either side, CH4 + H2O = CO + 3 H2 has 1, 6 and 1.
#[test]
fn combustion_and_reforming_have_the_same_atoms_on_both_sides() {
    let burned = vec![
        formula(0, "CH4", &[(1, 4), (6, 1)]),
        formula(1, "O2", &[(8, 2)]),
        formula(2, "CO2", &[(6, 1), (8, 2)]),
        formula(3, "H2O", &[(1, 2), (8, 1)]),
    ];
    for (species, coefficients, atoms) in [
        (burned, vec![-1, -2, 1, 2], [1, 4, 4]),
        (smr(), vec![-1, -1, 1, 0, 3], [1, 6, 1]),
    ] {
        let matrix =
            StoichMatrix::admit(card(), species, vec![reaction(1, &coefficients)]).unwrap();
        for (element, count) in [6, 1, 8].into_iter().zip(atoms) {
            assert_eq!(both_sides(&matrix, element), [count; 2], "{element}");
        }
    }
}

/// C4H4S + 4 H2 = C4H10 + H2S. Without the sulfide two hydrogens and a sulfur are gone. The refusal names the reaction and every element that is off.
#[test]
fn a_desulfurization_card_without_its_sulfide_is_refused_on_load() {
    let species = vec![
        formula(0, "C4H4S", &[(1, 4), (6, 4), (16, 1)]),
        formula(1, "H2", &[(1, 2)]),
        formula(2, "C4H10", &[(1, 10), (6, 4)]),
        formula(3, "H2S", &[(1, 2), (16, 1)]),
    ];
    let load = |species: Vec<_>, coefficients: &[i32]| {
        StoichMatrix::admit(card(), species, vec![reaction(7, coefficients)])
    };
    assert!(load(species.clone(), &[-1, -4, 1, 1]).is_ok());
    // Hydrogen: 10 - 4 - 8 = -2 here, and 2 x 2 - 4 - 2 = -2 for the reforming card with two H2.
    let sulfide: &[(u8, i128)] = &[(1, -2), (16, -1)];
    for (planted, residual) in [
        (load(species, &[-1, -4, 1, 0]), sulfide),
        (load(smr(), &[-1, -1, 1, 0, 2]), &[(1, -2)]),
    ] {
        let failure = planted.unwrap_err();
        assert_eq!(
            failure,
            ReactionError::NonConserving {
                reaction: 7,
                residual: residual.into()
            }
        );
        assert_eq!(failure.refusal_code(), Some(102));
        let refusal = Refusal::new(
            102,
            failure.subcase(),
            "forl-balance",
            format!("{failure:?}"),
        )
        .unwrap();
        assert_eq!(refusal.subcase(), Some("reaction_matrix_not_conserving"));
        assert_eq!(refusal.exit().value(), 3);
    }
}
