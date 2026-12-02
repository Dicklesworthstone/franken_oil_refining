use super::*;

fn with_hydrogen(
    layout: &ComponentLayout,
    input: &StreamInventory,
    amount: i64,
    carry: i16,
) -> StreamInventory {
    StreamInventory::new(
        layout,
        input
            .rows()
            .iter()
            .filter(|(ix, _)| **ix != H2)
            .map(|(&ix, &stock)| (ix, stock))
            .chain([(H2, species(amount, carry))]),
        input
            .traces()
            .iter()
            .map(|(&account, &stock)| (account, stock)),
    )
    .unwrap()
}

#[test]
fn fully_supplied_policy_preserves_strict_material_extents_and_receipts() {
    let (layout, weights) = context();
    let input = feed(&layout);
    let hard = sulfur_state(&layout, &input);
    let c = card(&layout, coefficients(), 1_000_000_000);
    let strict = c
        .run(&layout, &input, &hard, &weights, conditions())
        .unwrap();
    let limited = c
        .run_with_hydrogen_policy(
            &layout,
            &input,
            &hard,
            &weights,
            conditions(),
            HydrogenPolicy::LimitToAvailable,
        )
        .unwrap();
    assert_eq!(limited.effluent, strict.effluent);
    assert_eq!(limited.refractory, strict.refractory);
    assert_eq!(limited.kinetics, strict.kinetics);
    assert_eq!(limited.extents, strict.extents);
    assert_eq!(limited.receipts, strict.receipts);
    assert_eq!(
        limited.hydrogen_supply.status,
        HydrogenSupplyStatus::Sufficient
    );
    assert_eq!(limited.hydrogen_supply.kinetic_demand_umol, Some(400_000));
    assert_eq!(
        limited.hydrogen_supply.requested_sulfur_removal_umol,
        Some(200_000)
    );
    assert_eq!(limited.hydrogen_supply.consumed_umol, 400_000);
    assert_eq!(limited.sulfur_supply_shortfall_ppmw, 0.0);
    assert_eq!(limited.achieved_removed_fraction, 0.5);
}

#[test]
fn scarce_hydrogen_allocates_exact_extents_and_refractory_subaccounts() {
    let (layout, weights) = context();
    let plentiful = feed(&layout);
    let input = with_hydrogen(&layout, &plentiful, 250_001, -1);
    let snapshot = input.clone();
    let c = card(&layout, coefficients(), 1_000_000_000);
    let out = c
        .run_with_hydrogen_policy(
            &layout,
            &input,
            &sulfur_state(&layout, &input),
            &weights,
            conditions(),
            HydrogenPolicy::LimitToAvailable,
        )
        .unwrap();
    assert_eq!(input, snapshot);
    assert_eq!(out.hydrogen_supply.status, HydrogenSupplyStatus::Limited);
    assert_eq!(out.hydrogen_supply.available_nmol, 250_000_999);
    assert_eq!(out.hydrogen_supply.kinetic_demand_umol, Some(400_000));
    assert_eq!(
        out.hydrogen_supply.requested_sulfur_removal_umol,
        Some(200_000)
    );
    assert_eq!(out.hydrogen_supply.consumed_umol, 250_000);
    assert_eq!(out.hydrogen_consumed_umol, 250_000);
    assert_eq!(out.hydrogen_sulfide_produced_umol, 125_000);
    assert_eq!(molecule_nmol(&out.effluent, H2), 999);
    assert_eq!(out.extents[0].requested_sulfur_removed.0, 50_000);
    assert_eq!(out.extents[1].requested_sulfur_removed.0, 150_000);
    assert_eq!(out.extents[0].sulfur_removed.0, 31_250);
    assert_eq!(out.extents[1].sulfur_removed.0, 93_750);
    assert_eq!(out.extents[0].refractory_removed_umol, 18_750);
    assert_eq!(out.extents[1].refractory_removed_umol, 78_125);
    assert_eq!(out.refractory.amounts_umol()[&OIL_A], 41_250);
    assert_eq!(out.refractory.amounts_umol()[&OIL_B], 171_875);
    assert_eq!(out.refractory.material_digest(), out.effluent.digest());
    assert_eq!(
        input.elements(&layout).unwrap(),
        out.effluent.elements(&layout).unwrap()
    );
    assert_eq!(input.traces(), out.effluent.traces());
    assert_eq!(out.achieved_removed_fraction, 0.3125);
    near(out.sulfur_quantization_residual_ppmw, 0.0, 1e-9);
    assert!(out.sulfur_supply_shortfall_ppmw > 0.0);
    let sufficient = c
        .run(
            &layout,
            &plentiful,
            &sulfur_state(&layout, &plentiful),
            &weights,
            conditions(),
        )
        .unwrap();
    assert!(out.product_sulfur_ppmw > sufficient.product_sulfur_ppmw);
    assert!(out.receipts.len() > sufficient.receipts.len());
    let extents: Vec<_> = out
        .extents
        .iter()
        .map(|cut| (cut.component.0, cut.sulfur_removed))
        .collect();
    audit_molecular_step(
        &UnitId::parse("limited-hds/HT-1").unwrap(),
        SimTimeNs(0),
        &card_ref(),
        &layout,
        &weights,
        &StepMaterials {
            inflows: std::slice::from_ref(&input),
            outflows: std::slice::from_ref(&out.effluent),
            ..Default::default()
        },
        MolecularModel::AttributedReactions {
            card: c.reactions(),
            extents: &extents,
        },
    )
    .unwrap();
}

#[test]
fn signed_nanomole_carries_never_buy_an_unavailable_reaction_quantum() {
    let (layout, weights) = context();
    let mut c = coefficients();
    c.rate_at_reference = 1000.0;
    let c = card(&layout, c, u64::MAX);
    for (amount, carry, expected_s) in [
        (1, 999, 0),
        (2, -1, 0),
        (2, 0, 1),
        (2, 999, 1),
        (4, -1, 1),
        (4, 0, 2),
    ] {
        let input = StreamInventory::new(
            &layout,
            [(OIL_A, oil(1000, 2000, 2)), (H2, species(amount, carry))],
            [],
        )
        .unwrap();
        let hard = RefractorySulfur::new(&layout, &input, [(OIL_A, 1), (OIL_B, 0)]).unwrap();
        let out = c
            .run_with_hydrogen_policy(
                &layout,
                &input,
                &hard,
                &weights,
                conditions(),
                HydrogenPolicy::LimitToAvailable,
            )
            .unwrap();
        assert_eq!(out.hydrogen_sulfide_produced_umol, expected_s);
        assert_eq!(out.hydrogen_consumed_umol, 2 * expected_s);
        assert_eq!(
            molecule_nmol(&out.effluent, H2),
            i128::from(amount) * 1000 + i128::from(carry) - 2000 * expected_s
        );
        assert_eq!(
            input.elements(&layout).unwrap(),
            out.effluent.elements(&layout).unwrap()
        );
        assert!(out.extents[0].refractory_removed_umol <= out.extents[0].sulfur_removed.0);
        assert!(out.extents[0].refractory_retained_umol <= out.extents[0].sulfur_retained_umol);
    }
}

#[test]
fn component_ties_and_structural_ties_have_repeatable_exact_allocations() {
    let (layout, weights) = context();
    let mut c = coefficients();
    c.rate_at_reference = 1000.0;
    let c = card(&layout, c, u64::MAX);
    let rows = [
        (OIL_A, oil(1000, 2000, 2)),
        (OIL_B, oil(1000, 2000, 2)),
        (H2, species(2, 0)),
    ];
    let input = StreamInventory::new(&layout, rows, []).unwrap();
    let hard = RefractorySulfur::new(&layout, &input, [(OIL_A, 1), (OIL_B, 1)]).unwrap();
    let out = c
        .run_with_hydrogen_policy(
            &layout,
            &input,
            &hard,
            &weights,
            conditions(),
            HydrogenPolicy::LimitToAvailable,
        )
        .unwrap();
    // One supported sulfur atom: lower ComponentIx wins the cut tie. Within
    // that cut ordinary sulfur wins the declared subaccount tie.
    assert_eq!(out.extents[0].sulfur_removed.0, 1);
    assert_eq!(out.extents[1].sulfur_removed.0, 0);
    assert_eq!(out.extents[0].refractory_removed_umol, 0);
    assert_eq!(out.extents[0].refractory_retained_umol, 1);
    assert_eq!(out.extents[1].refractory_retained_umol, 1);
    let reversed = StreamInventory::new(&layout, rows.into_iter().rev(), []).unwrap();
    let hard = RefractorySulfur::new(&layout, &reversed, [(OIL_B, 1), (OIL_A, 1)]).unwrap();
    let again = c
        .run_with_hydrogen_policy(
            &layout,
            &reversed,
            &hard,
            &weights,
            conditions(),
            HydrogenPolicy::LimitToAvailable,
        )
        .unwrap();
    assert_eq!(out.effluent, again.effluent);
    assert_eq!(out.extents, again.extents);
    assert_eq!(out.receipts, again.receipts);
    assert_eq!(out.hydrogen_supply, again.hydrogen_supply);
}

#[test]
fn absent_hydrogen_is_an_explicit_domain_checked_no_reaction_branch() {
    let (layout, weights) = context();
    let input = with_hydrogen(&layout, &feed(&layout), 0, 0);
    let hard = sulfur_state(&layout, &input);
    let c = card(&layout, coefficients(), 1_000_000_000);
    let mut op = conditions();
    op.hydrogen_partial_pressure_pa = 0.0;
    let out = c
        .run_with_hydrogen_policy(
            &layout,
            &input,
            &hard,
            &weights,
            op,
            HydrogenPolicy::LimitToAvailable,
        )
        .unwrap();
    assert_eq!(out.effluent, input);
    assert_eq!(out.refractory, hard);
    assert_eq!(out.hydrogen_supply.status, HydrogenSupplyStatus::NoHydrogen);
    assert_eq!(out.hydrogen_supply.kinetic_demand_umol, None);
    assert_eq!(out.hydrogen_supply.requested_sulfur_removal_umol, None);
    assert_eq!(out.hydrogen_supply.consumed_umol, 0);
    assert_eq!(out.achieved_removed_fraction, 0.0);
    assert_eq!(out.kinetics.log_exposure, None);
    for invalid in [
        HydrotreaterConditions {
            temperature_k: 549.0,
            ..op
        },
        HydrotreaterConditions {
            lhsv_per_hour: 0.0,
            ..op
        },
        HydrotreaterConditions {
            activity: 1.1,
            ..op
        },
        HydrotreaterConditions {
            activity: f64::NAN,
            ..op
        },
        HydrotreaterConditions {
            hydrogen_partial_pressure_pa: 5_000_000.0,
            ..op
        },
    ] {
        let error = c
            .run_with_hydrogen_policy(
                &layout,
                &input,
                &hard,
                &weights,
                invalid,
                HydrogenPolicy::LimitToAvailable,
            )
            .unwrap_err();
        assert_eq!(
            error,
            HydrotreaterError::Kinetics(HdsKineticError::OutsideDomain)
        );
    }
    // A small positive pressure remains outside the fitted kinetic box. The
    // explicit absent-H2 branch never becomes a low-pressure extrapolator.
    let input = with_hydrogen(&layout, &input, 1, 0);
    op.hydrogen_partial_pressure_pa = 1.0;
    assert_eq!(
        c.run_with_hydrogen_policy(
            &layout,
            &input,
            &sulfur_state(&layout, &input),
            &weights,
            op,
            HydrogenPolicy::LimitToAvailable
        )
        .unwrap_err()
        .refusal_code(),
        Some(106)
    );
}
