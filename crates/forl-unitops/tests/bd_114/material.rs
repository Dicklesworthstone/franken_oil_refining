use super::*;

#[test]
fn complete_inventory_hds_closes_atoms_and_uses_one_integer_extent() {
    let (layout, weights) = context();
    let input = feed(&layout);
    let c = card(&layout, coefficients(), 1_000_000_000);
    let out = c
        .run(
            &layout,
            &input,
            &sulfur_state(&layout, &input),
            &weights,
            conditions(),
        )
        .unwrap();
    assert_eq!(out.removal_parts, 500_000_000);
    assert_eq!(out.hydrogen_sulfide_produced_umol, 200_000);
    assert_eq!(out.hydrogen_consumed_umol, 400_000);
    assert_eq!(
        molecule_nmol(&input, H2) - molecule_nmol(&out.effluent, H2),
        400_000_000
    );
    assert_eq!(
        molecule_nmol(&out.effluent, H2S) - molecule_nmol(&input, H2S),
        200_000_000
    );
    assert_eq!(out.effluent.rows()[&WATER], input.rows()[&WATER]);
    assert_eq!(out.effluent.rows()[&METHANE], input.rows()[&METHANE]);
    assert_eq!(out.effluent.traces(), input.traces());
    for ix in [OIL_A, OIL_B] {
        let before = bulk(&input, ix);
        let after = bulk(&out.effluent, ix);
        let removed = before[2] / 2;
        assert_eq!(after[2], before[2] - removed);
        assert_eq!(after[1], before[1] + 2 * removed);
        for z in [0, 3, 4, 5, 6] {
            assert_eq!(after[z], before[z]);
        }
    }
    assert_eq!(out.refractory.amounts_umol()[&OIL_A], 30_000);
    assert_eq!(out.refractory.amounts_umol()[&OIL_B], 125_000);
    let input_atoms = input.elements(&layout).unwrap();
    let output_atoms = out.effluent.elements(&layout).unwrap();
    assert_eq!(input_atoms, output_atoms);
    assert_eq!(
        weights.mass_fg(&input_atoms).unwrap(),
        weights.mass_fg(&output_atoms).unwrap()
    );
    // Every S atom leaving oil removes 32 mass units; two added oil H atoms
    // restore two. In this synthetic edition each µmol unit is 10^9 fg.
    assert_eq!(
        out.oil_mass_in_fg - out.oil_mass_out_fg,
        200_000 * 30 * 1_000_000_000i128
    );
    assert!(out.product_sulfur_ppmw > out.kinetics.outlet_sulfur_ppmw);
    near(out.sulfur_quantization_residual_ppmw, 0.0, 1e-9);

    let extents: Vec<_> = out
        .extents
        .iter()
        .map(|r| (r.component.0, r.sulfur_removed))
        .collect();
    audit_molecular_step(
        &UnitId::parse("hydrotreater-test/HT-1").unwrap(),
        SimTimeNs(1),
        &card_ref(),
        &layout,
        &weights,
        &StepMaterials {
            inflows: std::slice::from_ref(&input),
            outflows: std::slice::from_ref(&out.effluent),
            ..StepMaterials::default()
        },
        MolecularModel::AttributedReactions {
            card: c.reactions(),
            extents: &extents,
        },
    )
    .unwrap();
}

#[test]
fn refractory_and_ordinary_grains_settle_jointly_with_a_visible_residual() {
    let (layout, weights) = context();
    let input = StreamInventory::new(
        &layout,
        [(OIL_A, oil(1000, 2000, 4)), (H2, species(100, 0))],
        [],
    )
    .unwrap();
    let hard = RefractorySulfur::new(&layout, &input, [(OIL_A, 3), (OIL_B, 0)]).unwrap();
    let c = card(&layout, coefficients(), 2);
    let out = c
        .run(&layout, &input, &hard, &weights, conditions())
        .unwrap();
    // At 1/2 recovery the retained outlet wins both exact ties:
    // refractory 3 -> (2,1), ordinary 1 -> (1,0).
    assert_eq!(out.extents[0].sulfur_removed.0, 1);
    assert_eq!(out.extents[0].sulfur_retained_umol, 3);
    assert_eq!(out.extents[0].refractory_retained_umol, 2);
    assert_eq!(out.extents[0].refractory_removed_umol, 1);
    assert_eq!(bulk(&out.effluent, OIL_A)[2], 3);
    assert_eq!(out.hydrogen_consumed_umol, 2);
    assert!(out.sulfur_quantization_residual_ppmw > 0.0);
    assert_eq!(
        input.elements(&layout).unwrap(),
        out.effluent.elements(&layout).unwrap()
    );
}

#[test]
fn physically_insufficient_hydrogen_refuses_including_negative_signed_carry() {
    let (layout, weights) = context();
    let mut coefficients = coefficients();
    coefficients.rate_at_reference = 1000.0;
    let c = card(&layout, coefficients, u64::MAX);
    for (amount, carry) in [(0, 0), (1, 999), (2, -1)] {
        let input = StreamInventory::new(
            &layout,
            [(OIL_A, oil(1000, 2000, 1)), (H2, species(amount, carry))],
            [],
        )
        .unwrap();
        let snapshot = input.clone();
        let hard = RefractorySulfur::new(&layout, &input, [(OIL_A, 0), (OIL_B, 0)]).unwrap();
        let error = c
            .run(&layout, &input, &hard, &weights, conditions())
            .unwrap_err();
        assert!(matches!(error, HydrotreaterError::Reaction(_)));
        assert_eq!(error.refusal_code(), Some(105));
        assert_eq!(error.subcase(), Some("extent_drives_species_negative"));
        assert_eq!(error.raised_by(), "forl-balance");
        assert_eq!(input, snapshot);
    }
    let input = StreamInventory::new(
        &layout,
        [(OIL_A, oil(1000, 2000, 1)), (H2, species(2, 0))],
        [],
    )
    .unwrap();
    let hard = RefractorySulfur::new(&layout, &input, [(OIL_A, 0), (OIL_B, 0)]).unwrap();
    let out = c
        .run(&layout, &input, &hard, &weights, conditions())
        .unwrap();
    assert_eq!(out.removal_parts, u64::MAX);
    assert_eq!(molecule_nmol(&out.effluent, H2), 0);
    assert_eq!(molecule_nmol(&out.effluent, H2S), 1000);
    assert_eq!(bulk(&out.effluent, OIL_A)[2], 0);
}

#[test]
fn empty_zero_sulfur_and_zero_activity_are_exact_identity_steps() {
    let (layout, weights) = context();
    let c = card(&layout, coefficients(), u64::MAX);
    let empty = StreamInventory::new(&layout, [], []).unwrap();
    let no_sulfur = StreamInventory::new(
        &layout,
        [(OIL_A, oil(1000, 2000, 0)), (H2, species(3, -1))],
        [(TraceAccount::OrganicChlorine(OIL_A), 17)],
    )
    .unwrap();
    for input in [&empty, &no_sulfur] {
        let hard = RefractorySulfur::new(&layout, input, [(OIL_A, 0), (OIL_B, 0)]).unwrap();
        let out = c
            .run(&layout, input, &hard, &weights, conditions())
            .unwrap();
        assert_eq!(out.effluent, *input);
        assert_eq!(out.hydrogen_consumed_umol, 0);
        assert_eq!(out.product_sulfur_ppmw, 0.0);
    }
    let input = feed(&layout);
    let mut op = conditions();
    op.activity = 0.0;
    let out = c
        .run(
            &layout,
            &input,
            &sulfur_state(&layout, &input),
            &weights,
            op,
        )
        .unwrap();
    assert_eq!(out.effluent, input);
    assert_eq!(out.hydrogen_consumed_umol, 0);
    assert_eq!(out.kinetics.log_exposure, None);
}

#[test]
fn deterministic_material_cases_preserve_every_atom_and_subaccount_bound() {
    let (layout, weights) = context();
    for seed in 0i64..256 {
        let s_a = seed * 17 % 1009;
        let s_b = seed * 31 % 997;
        let input = StreamInventory::new(
            &layout,
            [
                (H2, species(1_000_000, (seed % 999) as i16 - 499)),
                (H2S, species(10, (seed % 499) as i16 - 249)),
                (OIL_A, oil(10_000, 15_000, s_a)),
                (OIL_B, oil(20_000, 32_000, s_b)),
            ],
            [(TraceAccount::OrganicChlorine(OIL_A), seed % 101)],
        )
        .unwrap();
        let hard_a = if s_a == 0 { 0 } else { seed * 13 % (s_a + 1) };
        let hard_b = if s_b == 0 { 0 } else { seed * 23 % (s_b + 1) };
        let hard =
            RefractorySulfur::new(&layout, &input, [(OIL_A, hard_a), (OIL_B, hard_b)]).unwrap();
        let mut coefficients = coefficients();
        coefficients.order = [1.0, 1.5, 2.0][seed as usize % 3];
        coefficients.rate_at_reference = 0.0001 + seed as f64 * 0.01;
        coefficients.refractory_inhibition = seed as f64 / 37.0;
        let denominator = [1, 2, 7, 10_000, u64::MAX][seed as usize % 5];
        let c = card(&layout, coefficients, denominator);
        let out = c
            .run(&layout, &input, &hard, &weights, conditions())
            .unwrap();
        assert_eq!(
            input.elements(&layout).unwrap(),
            out.effluent.elements(&layout).unwrap()
        );
        assert_eq!(out.effluent.traces(), input.traces());
        let removed: i128 = out
            .extents
            .iter()
            .map(|e| i128::from(e.sulfur_removed.0))
            .sum();
        assert_eq!(out.hydrogen_sulfide_produced_umol, removed);
        assert_eq!(out.hydrogen_consumed_umol, 2 * removed);
        for extent in &out.extents {
            assert!(extent.refractory_retained_umol <= extent.sulfur_retained_umol);
            assert!(extent.refractory_removed_umol <= extent.sulfur_removed.0);
            assert_eq!(
                out.refractory.amounts_umol()[&extent.component],
                extent.refractory_retained_umol
            );
            assert_eq!(
                extent.refractory_retained_umol + extent.refractory_removed_umol,
                hard.amounts_umol()[&extent.component]
            );
            assert_eq!(
                bulk(&input, extent.component)[0],
                bulk(&out.effluent, extent.component)[0]
            );
        }
    }
}
