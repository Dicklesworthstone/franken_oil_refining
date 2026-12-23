use forl_balance::{FormulaColumn, ReactionColumn, ReactionError, ReactionExtent, StoichMatrix};
use forl_basis::ComponentIx;
use forl_types::{Digest32, SpeciesToken, UnitCardId, UnitCardRef};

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
            atomic_number: 1,
            residual: -2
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
    assert_eq!(
        matrix.apply(&input, &[(1, ReactionExtent(1))]),
        Err(ReactionError::NegativeInventory(ComponentIx(0)))
    );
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
