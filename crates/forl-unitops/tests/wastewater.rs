//! Physical recovery and refusal witnesses, with independent known inventories.
//! Every removal remains in a returned product. Coefficients are synthetic.
#[path = "wastewater/fixture.rs"]
mod fixture;

use fixture::*;
use forl_balance::ApportionmentError;
use forl_stream::{
    AtomicWeights, ComponentIx, InventoryError, MaterialAmount, StreamInventory, TraceAccount,
};
use forl_types::Digest32;
use forl_unitops::cdu::CutError;
use forl_unitops::wastewater::{
    WastewaterAccount, WastewaterCard, WastewaterContact, WastewaterError, WastewaterProducts,
};

fn close(f: &Fixture, inputs: &[StreamInventory], products: &WastewaterProducts) {
    let input = StreamInventory::mix(&f.layout, inputs).unwrap();
    let output = StreamInventory::mix(
        &f.layout,
        &[
            products.effluent.clone(),
            products.recovered_oil.clone(),
            products.treatment_residue.clone(),
        ],
    )
    .unwrap();
    assert_eq!(input, output);
    assert_eq!(
        input.elements(&f.layout).unwrap(),
        output.elements(&f.layout).unwrap()
    );
    assert_eq!(
        products.report.outlet_mass_fg.iter().sum::<u128>(),
        products.report.feed_mass_fg
    );
    for row in products.report.accounts.values() {
        assert_eq!(row.outlet_mass_fg.iter().sum::<u128>(), row.feed_mass_fg);
    }
    assert_eq!(
        products
            .report
            .accounts
            .values()
            .map(|r| r.feed_mass_fg)
            .sum::<u128>(),
        products.report.feed_mass_fg
    );
}

#[test]
fn removed_oil_ammonia_benzene_and_mercury_have_independent_known_destinations() {
    let f = Fixture::new();
    let inputs = f.feeds(1);
    let card = WastewaterCard::new(&f.layout, &f.weights, f.specification()).unwrap();
    let result = card.run(&f.layout, &f.weights, &inputs).unwrap();
    assert_eq!(result.report.feed_mass_fg, 60_021_500_000_000);
    assert_eq!(
        result.report.outlet_mass_fg,
        [39_795_350_000_000, 12_693_150_000_000, 7_533_000_000_000]
    );
    assert_eq!(nmol(&result.effluent, WATER), 2_000_000);
    assert_eq!(nmol(&result.effluent, AMMONIA), 25_000);
    assert_eq!(nmol(&result.treatment_residue, AMMONIA), 75_000);
    assert_eq!(nmol(&result.effluent, BENZENE), 20_000);
    assert_eq!(nmol(&result.treatment_residue, BENZENE), 80_000);
    assert_eq!(nmol(&result.effluent, H2S), 10_000);
    assert_eq!(
        result.effluent.traces()[&TraceAccount::OrganicChlorine(OIL)],
        10
    );
    assert_eq!(
        result.recovered_oil.traces()[&TraceAccount::OrganicChlorine(OIL)],
        90
    );
    assert_eq!(
        result.effluent.traces()[&TraceAccount::SodiumChloride],
        1000
    );
    assert_eq!(result.effluent.traces()[&TraceAccount::Mercury], 10);
    assert_eq!(
        result.treatment_residue.traces()[&TraceAccount::Mercury],
        90
    );
    assert_eq!(
        result.recovered_oil.rows()[&OIL],
        MaterialAmount::Attributed {
            bulk_umol: [900, 1800, 0, 0, 0, 0, 0],
            ash_ug: 90,
        }
    );
    assert_eq!(
        result.report.inlet_digests,
        inputs
            .iter()
            .map(StreamInventory::digest)
            .collect::<Vec<_>>()
    );
    assert_eq!(result.report.card_digest, card.configuration_digest());
    assert_eq!(result.report.contact, WastewaterContact::Characterized);
    assert!(!result.receipts.is_empty());
    close(&f, &inputs, &result);
}

#[test]
fn signed_carries_and_subquantum_accounts_close_without_negative_children() {
    let f = Fixture::new();
    let card = WastewaterCard::new(&f.layout, &f.weights, f.specification()).unwrap();
    for carry in [-999, -501, -1, 0, 1, 499, 999] {
        for amount in [1, 2, 5, 7, 101, 1_000_001] {
            let feed = StreamInventory::new(
                &f.layout,
                [
                    (WATER, species_amount(1000, 0)),
                    (AMMONIA, species_amount(amount, carry)),
                ],
                [(TraceAccount::Mercury, amount)],
            )
            .unwrap();
            let result = card
                .run(&f.layout, &f.weights, std::slice::from_ref(&feed))
                .unwrap();
            close(&f, &[feed], &result);
            for stream in [
                &result.effluent,
                &result.recovered_oil,
                &result.treatment_residue,
            ] {
                assert!(nmol(stream, AMMONIA) >= 0);
            }
            let repeated = card
                .run(
                    &f.layout,
                    &f.weights,
                    &[StreamInventory::mix(
                        &f.layout,
                        &[
                            result.effluent.clone(),
                            result.recovered_oil.clone(),
                            result.treatment_residue.clone(),
                        ],
                    )
                    .unwrap()],
                )
                .unwrap();
            assert_eq!(repeated.effluent, result.effluent);
            assert_eq!(repeated.treatment_residue, result.treatment_residue);
            assert_eq!(repeated.receipts, result.receipts);
        }
    }
}

#[test]
fn a_trace_only_bound_oil_account_keeps_its_recovery() {
    let f = Fixture::new();
    let feed = StreamInventory::new(
        &f.layout,
        [(WATER, species_amount(1, 0))],
        [(TraceAccount::OrganicChlorine(OIL), 7)],
    )
    .unwrap();
    let result = WastewaterCard::new(&f.layout, &f.weights, f.specification())
        .unwrap()
        .run(&f.layout, &f.weights, std::slice::from_ref(&feed))
        .unwrap();
    assert_eq!(
        result.effluent.traces()[&TraceAccount::OrganicChlorine(OIL)],
        1
    );
    assert_eq!(
        result.recovered_oil.traces()[&TraceAccount::OrganicChlorine(OIL)],
        6
    );
    assert_eq!(
        result.report.accounts[&WastewaterAccount::Component(OIL)].feed_mass_fg,
        245_000_000
    );
    close(&f, &[feed], &result);
}

#[test]
fn empty_inputs_are_dry_and_never_infer_removal_efficiency() {
    let f = Fixture::new();
    let card = WastewaterCard::new(&f.layout, &f.weights, f.specification()).unwrap();
    let empty = StreamInventory::new(&f.layout, [], []).unwrap();
    for feeds in [vec![], vec![empty.clone()], vec![empty.clone(), empty]] {
        let result = card.run(&f.layout, &f.weights, &feeds).unwrap();
        assert_eq!(result.report.contact, WastewaterContact::NoFeed);
        assert_eq!(result.report.feed_mass_fg, 0);
        assert_eq!(result.report.outlet_mass_fg, [0; 3]);
        assert!(result.report.accounts.is_empty());
        assert!(result.receipts.is_empty());
        close(&f, &feeds, &result);
    }
}

#[test]
fn both_capacities_are_inclusive_and_overload_returns_no_effluent() {
    let f = Fixture::new();
    let inputs = f.feeds(1);
    let mut spec = f.specification();
    spec.maximum_feed_mass_fg = 60_021_500_000_000;
    spec.maximum_removed_mass_fg = Some(20_226_150_000_000);
    let at_limit = WastewaterCard::new(&f.layout, &f.weights, spec.clone())
        .unwrap()
        .run(&f.layout, &f.weights, &inputs)
        .unwrap();
    close(&f, &inputs, &at_limit);
    spec.maximum_feed_mass_fg -= 1;
    let error = WastewaterCard::new(&f.layout, &f.weights, spec.clone())
        .unwrap()
        .run(&f.layout, &f.weights, &inputs)
        .unwrap_err();
    assert_eq!(
        error,
        WastewaterError::FeedCapacityExceeded {
            actual_fg: 60_021_500_000_000,
            maximum_fg: 60_021_499_999_999,
        }
    );
    assert_eq!(error.refusal_code(), Some(111));
    spec.maximum_feed_mass_fg += 1;
    spec.maximum_removed_mass_fg = Some(20_226_149_999_999);
    let error = WastewaterCard::new(&f.layout, &f.weights, spec)
        .unwrap()
        .run(&f.layout, &f.weights, &inputs)
        .unwrap_err();
    assert_eq!(
        error,
        WastewaterError::RemovalCapacityExceeded {
            actual_fg: 20_226_150_000_000,
            maximum_fg: 20_226_149_999_999,
        }
    );
    assert_eq!(error.refusal_code(), Some(111));
}

#[test]
fn missing_characterization_and_uncharacterized_accounts_never_pass_through() {
    let f = Fixture::new();
    let mut spec = f.specification();
    spec.characterization = None;
    assert_eq!(
        WastewaterCard::new(&f.layout, &f.weights, spec).unwrap_err(),
        WastewaterError::MissingCharacterization
    );
    for account in [
        WastewaterAccount::Component(AMMONIA),
        WastewaterAccount::Component(OIL),
        WastewaterAccount::FreeTrace(TraceAccount::SodiumChloride),
    ] {
        let mut spec = f.specification();
        spec.recoveries.remove(&account);
        let error = WastewaterCard::new(&f.layout, &f.weights, spec)
            .unwrap()
            .run(&f.layout, &f.weights, &f.feeds(1))
            .unwrap_err();
        assert_eq!(
            error,
            WastewaterError::Route(CutError::MissingRecovery(account))
        );
        assert_eq!(error.refusal_code(), Some(106));
    }
    let feed = StreamInventory::new(&f.layout, [(AMMONIA, species_amount(1, 0))], []).unwrap();
    let error = WastewaterCard::new(&f.layout, &f.weights, f.specification())
        .unwrap()
        .run(&f.layout, &f.weights, &[feed])
        .unwrap_err();
    assert_eq!(error, WastewaterError::MissingWater);
}

#[test]
fn malformed_cards_refuse_with_native_apportionment_ownership() {
    let f = Fixture::new();
    for parts in [[0, 0, 0], [u64::MAX, u64::MAX - 1, 1]] {
        let mut spec = f.specification();
        spec.recoveries
            .insert(WastewaterAccount::Component(AMMONIA), parts);
        let error = WastewaterCard::new(&f.layout, &f.weights, spec).unwrap_err();
        assert_eq!(error.refusal_code(), Some(102));
        assert_eq!(error.subcase(), Some(ApportionmentError::SUBCASE));
        assert_eq!(error.raised_by(), "forl-balance");
    }
    let mut spec = f.specification();
    spec.recoveries.insert(
        WastewaterAccount::FreeTrace(TraceAccount::OrganicChlorine(OIL)),
        [1, 0, 0],
    );
    assert_eq!(
        WastewaterCard::new(&f.layout, &f.weights, spec).unwrap_err(),
        WastewaterError::Route(CutError::BoundOrganicChlorine(OIL))
    );
    let mut spec = f.specification();
    spec.water = AMMONIA;
    assert_eq!(
        WastewaterCard::new(&f.layout, &f.weights, spec).unwrap_err(),
        WastewaterError::NotWater(AMMONIA)
    );
    let mut spec = f.specification();
    spec.recoveries
        .insert(WastewaterAccount::Component(ComponentIx(999)), [1, 0, 0]);
    assert!(matches!(
        WastewaterCard::new(&f.layout, &f.weights, spec),
        Err(WastewaterError::Route(CutError::UnknownComponent(_)))
    ));
}

#[test]
fn configuration_and_actual_weight_contents_are_bound_but_equivalent_ratios_are_canonical() {
    let f = Fixture::new();
    let original = f.specification();
    let card = WastewaterCard::new(&f.layout, &f.weights, original.clone()).unwrap();
    let mut scaled = original.clone();
    scaled
        .recoveries
        .insert(WastewaterAccount::Component(OIL), [10, 90, 0]);
    assert_eq!(
        card.configuration_digest(),
        WastewaterCard::new(&f.layout, &f.weights, scaled)
            .unwrap()
            .configuration_digest()
    );
    for modified in 0..6 {
        let mut spec = original.clone();
        match modified {
            0 => {
                spec.recoveries
                    .insert(WastewaterAccount::Component(OIL), [2, 8, 0]);
            }
            1 => spec.maximum_feed_mass_fg -= 1,
            2 => spec.maximum_removed_mass_fg = Some(1),
            3 => spec.temperature_k += 1.0,
            4 => spec.pressure_pa += 1.0,
            _ => {
                spec.characterization = Some(Digest32::of("wastewater-test", b"changed-provenance"))
            }
        }
        assert_ne!(
            card.configuration_digest(),
            WastewaterCard::new(&f.layout, &f.weights, spec)
                .unwrap()
                .configuration_digest()
        );
    }
    let foreign =
        AtomicWeights::new(f.weights.revision(), &[(1, 2_000_000), (8, 16_000_000)]).unwrap();
    assert_eq!(
        card.run(&f.layout, &foreign, &[]).unwrap_err(),
        WastewaterError::WeightEditionMismatch
    );
    assert_ne!(
        card.configuration_digest(),
        WastewaterCard::new(&f.layout, &foreign, original)
            .unwrap()
            .configuration_digest()
    );
}

#[test]
fn material_changes_move_real_outputs_and_feed_order_preserves_mix_identity() {
    let f = Fixture::new();
    let card = WastewaterCard::new(&f.layout, &f.weights, f.specification()).unwrap();
    let feeds = f.feeds(1);
    let result = card.run(&f.layout, &f.weights, &feeds).unwrap();
    let reversed = card
        .run(&f.layout, &f.weights, &[feeds[1].clone(), feeds[0].clone()])
        .unwrap();
    assert_eq!(
        result.report.mixed_feed_digest,
        reversed.report.mixed_feed_digest
    );
    assert_eq!(result.report.outlet_digests, reversed.report.outlet_digests);
    assert_eq!(result.receipts, reversed.receipts);
    assert_ne!(result.report.inlet_digests, reversed.report.inlet_digests);
    let changed = card.run(&f.layout, &f.weights, &f.feeds(2)).unwrap();
    assert_eq!(changed.report.feed_mass_fg, 2 * result.report.feed_mass_fg);
    assert_eq!(
        changed.report.outlet_mass_fg,
        result.report.outlet_mass_fg.map(|mass| 2 * mass)
    );
    assert_ne!(changed.report.outlet_digests, result.report.outlet_digests);
}

#[test]
fn large_molecular_carries_and_feed_sum_overflow_refuse_instead_of_wrapping() {
    let f = Fixture::new();
    let mut spec = f.specification();
    spec.maximum_feed_mass_fg = u128::MAX;
    spec.recoveries
        .insert(WastewaterAccount::Component(AMMONIA), [u64::MAX - 1, 1, 0]);
    let card = WastewaterCard::new(&f.layout, &f.weights, spec).unwrap();
    let wide = StreamInventory::new(
        &f.layout,
        [
            (WATER, species_amount(1, 0)),
            (AMMONIA, species_amount(i64::MAX, 999)),
        ],
        [],
    )
    .unwrap();
    let error = card.run(&f.layout, &f.weights, &[wide]).unwrap_err();
    assert_eq!(error.refusal_code(), Some(102));
    assert_eq!(error.raised_by(), "forl-balance");
    let water =
        StreamInventory::new(&f.layout, [(WATER, species_amount(i64::MAX, 0))], []).unwrap();
    assert_eq!(
        card.run(&f.layout, &f.weights, &[water.clone(), water])
            .unwrap_err(),
        WastewaterError::Inventory(InventoryError::Overflow)
    );
}
