use forl_balance::{ReactionColumn, ReactionError, ReactionExtent, StoichMatrix};
use forl_basis::{ComponentIx, ComponentKind, ComponentLayout, LayoutError};
use forl_types::{DependencyRef, Digest32, ReferenceKind, SpeciesToken, UnitCardId, UnitCardRef};

fn name(value: &str) -> ReferenceKind {
    ReferenceKind::parse(value).unwrap()
}

fn reference(value: &str) -> DependencyRef {
    DependencyRef {
        kind: name(value),
        digest: Digest32::of("fixture.source", value.as_bytes()),
    }
}

fn species(token: &str, atoms: &[(u8, u16)], phase: &str) -> ComponentKind {
    ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(token).unwrap(),
        atoms: atoms.into(),
        standard_state: name(phase),
    }
}

fn slots() -> Vec<(ComponentIx, ComponentKind)> {
    vec![
        (ComponentIx(1), species("H2O", &[(1, 2), (8, 1)], "liquid")),
        (ComponentIx(5), species("H2O", &[(1, 2), (8, 1)], "vapour")),
        (
            ComponentIx(8),
            ComponentKind::AttributedLump {
                class: name("FAME"),
                card: reference("ester-card"),
            },
        ),
        (
            ComponentIx(9),
            ComponentKind::AttributedLump {
                class: name("renewable-diesel"),
                card: reference("rd-card"),
            },
        ),
        (
            ComponentIx(12),
            ComponentKind::Pseudocomponent {
                cut: name("cut-010"),
                characterization: reference("cut-map"),
            },
        ),
        (
            ComponentIx(13),
            ComponentKind::Unresolved {
                reason: name("awaiting-characterization"),
            },
        ),
    ]
}

fn card() -> UnitCardRef {
    UnitCardRef {
        id: UnitCardId::parse("card:test:l1:phase@0.1.0").unwrap(),
        digest: Digest32::of("fixture.card", b"transfer"),
    }
}

fn transfer() -> Vec<ReactionColumn> {
    vec![ReactionColumn {
        index: 0,
        coefficients: vec![-1, 1].into(),
    }]
}

#[test]
fn binding_and_application_share_the_verified_layout() {
    let layout = ComponentLayout::new(reference("basis-v1"), slots()).unwrap();
    let matrix = StoichMatrix::admit_in_layout(
        card(),
        &layout,
        &[ComponentIx(1), ComponentIx(5)],
        transfer(),
    )
    .unwrap();
    assert_eq!(matrix.layout_digest(), Some(layout.digest()));
    let feed = [(ComponentIx(1), 4), (ComponentIx(5), 0)];
    let extent = [(0, ReactionExtent(3))];
    assert_eq!(
        matrix.apply_in_layout(&layout, &feed, &extent).unwrap(),
        vec![(ComponentIx(1), 1), (ComponentIx(5), 3)]
    );
    assert_eq!(
        matrix.apply(&feed, &extent),
        Err(ReactionError::LayoutRequired)
    );
    let revised = ComponentLayout::new(reference("basis-v2"), slots()).unwrap();
    assert_eq!(
        matrix.apply_in_layout(&revised, &feed, &extent),
        Err(ReactionError::LayoutMismatch)
    );

    // A locally authored standalone card cannot assert another layout's identity.
    let local = StoichMatrix::admit(card(), matrix.species().to_vec(), transfer()).unwrap();
    assert_eq!(
        local.apply_in_layout(&layout, &feed, &extent),
        Err(ReactionError::LayoutMismatch)
    );
}

#[test]
fn both_renewable_lumps_and_the_cut_refuse_molecular_binding() {
    let layout = ComponentLayout::new(reference("basis-v1"), slots()).unwrap();
    for index in [8, 9, 12] {
        let err = StoichMatrix::admit_in_layout(
            card(),
            &layout,
            &[ComponentIx(1), ComponentIx(index)],
            transfer(),
        )
        .unwrap_err();
        assert_eq!(err.refusal_code(), Some(917));
        if index != 12 {
            assert_eq!(err.subcase(), Some("lump_bound_as_molecule"));
        }
    }
    assert_eq!(
        layout.bind_species(ComponentIx(13)),
        Err(LayoutError::UnresolvedSpecies(ComponentIx(13)))
    );
    assert_eq!(
        layout.bind_species(ComponentIx(14)),
        Err(LayoutError::MissingComponent(ComponentIx(14)))
    );
}

#[test]
fn content_identity_binds_slots_state_formula_revision_and_nonmolecular_references() {
    let build = |rows| ComponentLayout::new(reference("basis-v1"), rows).unwrap();
    let original = build(slots());
    assert_eq!(original.digest(), build(slots()).digest());
    for changed in [0, 1, 2, 3] {
        let mut rows = slots();
        match changed {
            0 => rows[0].0 = ComponentIx(2),
            1 => rows[0].1 = species("H2O", &[(1, 2), (8, 1)], "aqueous"),
            2 => {
                rows[2].1 = ComponentKind::AttributedLump {
                    class: name("FAME"),
                    card: reference("revised"),
                }
            }
            _ => {
                rows[5].1 = ComponentKind::Unresolved {
                    reason: name("reanalysis"),
                }
            }
        }
        let modified = build(rows);
        assert_ne!(original.digest(), modified.digest());
        assert_eq!(original.formula_table(), modified.formula_table());
    }
    let mut rows = slots();
    rows[0].1 = species("DIMER", &[(1, 4), (8, 2)], "liquid");
    let modified = build(rows);
    assert_ne!(original.formula_table(), modified.formula_table());
    assert_ne!(original.digest(), modified.digest());
}

#[test]
fn reject_inconsistent_formulas_and_noncanonical_slots_before_card_selection() {
    let mut rows = slots();
    rows[1].1 = species("H2O", &[(1, 1), (8, 1)], "vapour");
    assert_eq!(
        ComponentLayout::new(reference("basis-v1"), rows),
        Err(LayoutError::ConflictingFormula {
            first: ComponentIx(1),
            conflicting: ComponentIx(5)
        })
    );
    let mut rows = slots();
    rows.reverse();
    assert_eq!(
        ComponentLayout::new(reference("basis-v1"), rows),
        Err(LayoutError::EmptyOrUnordered)
    );
    let mut rows = slots();
    rows[1].0 = rows[0].0;
    assert_eq!(
        ComponentLayout::new(reference("basis-v1"), rows),
        Err(LayoutError::EmptyOrUnordered)
    );
}
