//! Independent synthetic L1 reformer witnesses. No calibrated refinery claim.
#[path = "support/reformer.rs"]
mod material;

use forl_balance::ReactionExtent;
use forl_balance::attributed_reaction::AttributedReactionError;
use forl_stream::{AtomicWeights, ComponentLayout, MaterialAmount, StreamInventory, TraceAccount};
use forl_types::{DependencyRef, Digest32, ReferenceKind, Rung, UnitCardId};
use forl_unitops::reformer::{
    CatalystStage, EndOfRunReason, MonotoneSurface, ReformerCard, ReformerError,
    ReformerQualification, Trend,
};
use material::*;

fn assert_closed(inputs: &[&StreamInventory], outputs: &[&StreamInventory]) {
    let sum = |streams: &[&StreamInventory]| {
        streams
            .iter()
            .map(|inventory| carbon_hydrogen_nmol(inventory))
            .fold((0_i128, 0_i128), |total, atoms| {
                (total.0 + atoms.0, total.1 + atoms.1)
            })
    };
    assert_eq!(sum(inputs), sum(outputs));
}

#[test]
fn explicit_c7_reactions_make_hydrogen_lpg_and_real_hydrogen_bearing_coke() {
    let (layout, weights) = context();
    let card = card(&layout, &weights, configuration());
    let feed = feed(&layout, 1000, 1000, 500);
    let recycle = gas(&layout, 100, 0);
    let opening = empty(&layout);
    let result = card
        .run(&layout, &weights, &feed, &recycle, &opening, 100.0)
        .unwrap();
    assert_eq!(
        result.extents,
        vec![
            (0, ReactionExtent(500)),
            (1, ReactionExtent(250)),
            (2, ReactionExtent(100)),
            (3, ReactionExtent(50)),
        ]
    );
    assert_eq!(
        component_atoms(&result.effluent, P),
        [4550, 10_400, 0, 0, 0, 0, 0]
    );
    assert_eq!(
        component_atoms(&result.effluent, N),
        [3500, 7000, 0, 0, 0, 0, 0]
    );
    assert_eq!(
        component_atoms(&result.effluent, A),
        [8400, 9600, 0, 0, 0, 0, 0]
    );
    assert_eq!(
        component_atoms(&result.closing_coke, COKE),
        [350, 100, 0, 0, 0, 0, 0]
    );
    assert_eq!(species_nmol(&result.effluent, H2), 2_650_000);
    assert_eq!(species_nmol(&result.effluent, PROPANE), 100_000);
    assert_eq!(species_nmol(&result.effluent, BUTANE), 100_000);
    assert!(!result.effluent.rows().contains_key(&COKE));
    assert_eq!(carbon_hydrogen_nmol(&feed), (17_500_000, 34_000_000));
    assert_closed(
        &[&feed, &recycle, &opening],
        &[&result.effluent, &result.closing_coke],
    );
    assert_eq!(result.report.net_hydrogen_umol, 2550);
    assert_eq!(result.report.feed_carbon_umol, 17_500);
    assert_eq!(result.report.naphthene_carbon_umol, 7000);
    assert_eq!(result.report.aromatic_feed_carbon_umol, 3500);
    assert!((result.report.feed_index - 0.8).abs() < 1e-14);
    assert_eq!(result.report.feed_mass_fg, 244_000_000_000_000);
    assert_eq!(result.report.coke_added_mass_fg, 4_300_000_000_000);
    assert_eq!(result.report.reformate_carbon_umol, 16_450);
    assert_eq!(result.report.aromatic_product_carbon_umol, 8400);
    assert_eq!(result.report.feed_quality.inventory_digest(), feed.digest());
    assert_eq!(result.rung, Rung::L1);
    assert_eq!(
        result.qualification,
        ReformerQualification::SuppliedUnqualified
    );
}

fn responsive_card(layout: &ComponentLayout, weights: &AtomicWeights) -> ReformerCard {
    let mut config = configuration();
    config.channels[0].fraction = MonotoneSurface {
        values: vec![0.25, 0.5, 0.5, 0.75],
        ron_trend: Trend::Increasing,
        feed_trend: Trend::Increasing,
    };
    config.channels[1].fraction = MonotoneSurface {
        values: vec![0.1, 0.2, 0.2, 0.3],
        ron_trend: Trend::Increasing,
        feed_trend: Trend::Increasing,
    };
    card(layout, weights, config)
}

#[test]
fn the_actual_pna_carbon_mix_drives_feed_response_and_endogenous_hydrogen() {
    let (layout, weights) = context();
    let card = responsive_card(&layout, &weights);
    let recycle = gas(&layout, 1000, 0);
    let opening = empty(&layout);
    let lean = feed(&layout, 1500, 500, 500);
    let rich = feed(&layout, 1000, 1000, 500);
    let a = card
        .run(&layout, &weights, &lean, &recycle, &opening, 100.0)
        .unwrap();
    let b = card
        .run(&layout, &weights, &rich, &recycle, &opening, 100.0)
        .unwrap();
    assert!((a.report.feed_index - 0.6).abs() < 1e-14);
    assert!((b.report.feed_index - 0.8).abs() < 1e-14);
    assert!((a.report.channels[0].requested_fraction - 0.45).abs() < 1e-14);
    assert!((b.report.channels[0].requested_fraction - 0.475).abs() < 1e-14);
    assert_eq!(
        a.extents,
        vec![
            (0, ReactionExtent(225)),
            (1, ReactionExtent(270)),
            (2, ReactionExtent(150)),
            (3, ReactionExtent(50))
        ]
    );
    assert_eq!(
        b.extents,
        vec![
            (0, ReactionExtent(475)),
            (1, ReactionExtent(190)),
            (2, ReactionExtent(100)),
            (3, ReactionExtent(50))
        ]
    );
    assert_eq!(a.report.net_hydrogen_umol, 1755);
    assert_eq!(b.report.net_hydrogen_umol, 2235);
    assert_closed(&[&lean, &recycle], &[&a.effluent, &a.closing_coke]);
    assert_closed(&[&rich, &recycle], &[&b.effluent, &b.closing_coke]);
}

#[test]
fn severity_changes_actual_aromatics_and_hydrogen_without_relabelling_the_rung() {
    let (layout, weights) = context();
    let card = responsive_card(&layout, &weights);
    let feed = feed(&layout, 1000, 1000, 500);
    let recycle = gas(&layout, 1000, 0);
    let opening = empty(&layout);
    let low = card
        .run(&layout, &weights, &feed, &recycle, &opening, 95.0)
        .unwrap();
    let high = card
        .run(&layout, &weights, &feed, &recycle, &opening, 105.0)
        .unwrap();
    assert_eq!(low.report.net_hydrogen_umol, 1660);
    assert_eq!(high.report.net_hydrogen_umol, 2810);
    assert_eq!(component_atoms(&low.effluent, A)[0], 6580);
    assert_eq!(component_atoms(&high.effluent, A)[0], 9030);
    assert_eq!(low.rung, high.rung);
    assert_ne!(low.request_digest, high.request_digest);
    for (target, result) in [(94.0, 0), (106.0, 1)] {
        assert!(
            matches!(
                card.run(&layout, &weights, &feed, &recycle, &opening, target),
                Err(ReformerError::OutsideDomain { .. })
            ),
            "outside case {result}"
        );
    }
}

#[test]
fn coke_accumulates_physically_and_raises_wait_until_the_complete_interval_refuses() {
    let (layout, weights) = context();
    let card = card(&layout, &weights, configuration());
    let feed = feed(&layout, 1000, 1000, 500);
    let recycle = gas(&layout, 100, 0);
    let initial = empty(&layout);
    let first = card
        .run(&layout, &weights, &feed, &recycle, &initial, 100.0)
        .unwrap();
    assert_eq!(first.report.opening_activity, 1.0);
    assert!((first.report.closing_activity - 0.8419791731684999).abs() < 1e-13);
    assert_eq!(first.report.opening_wait_k, 750.0);
    assert!((first.report.closing_wait_k - 767.2).abs() < 1e-10);
    let second = card
        .run(
            &layout,
            &weights,
            &feed,
            &recycle,
            &first.closing_coke,
            100.0,
        )
        .unwrap();
    assert_eq!(second.report.opening_coke_mass_fg, 4_300_000_000_000);
    assert_eq!(second.report.closing_coke_mass_fg, 8_600_000_000_000);
    assert!((second.report.closing_activity - 0.7089289280495108).abs() < 1e-13);
    assert!((second.report.closing_wait_k - 784.4).abs() < 1e-10);
    assert_eq!(second.extents, first.extents); // Temperature compensates activity at this target.
    assert_closed(
        &[&feed, &recycle, &first.closing_coke],
        &[&second.effluent, &second.closing_coke],
    );
    let before = second.closing_coke.digest();
    assert!(matches!(
        card.run(
            &layout,
            &weights,
            &feed,
            &recycle,
            &second.closing_coke,
            100.0
        ),
        Err(ReformerError::EndOfRun {
            stage: CatalystStage::Closing,
            reason: EndOfRunReason::Temperature
        })
    ));
    assert_eq!(second.closing_coke.digest(), before);
    assert!(initial.rows().is_empty());
    for reason in [EndOfRunReason::CokeMass, EndOfRunReason::Activity] {
        let mut config = configuration();
        match reason {
            EndOfRunReason::CokeMass => config.catalyst.maximum_coke_mass_fg = 4_299_999_999_999,
            EndOfRunReason::Activity => config.catalyst.minimum_activity = 0.9,
            EndOfRunReason::Temperature => unreachable!(),
        }
        let constrained = material::card(&layout, &weights, config);
        assert!(
            matches!(constrained.run(&layout, &weights, &feed, &recycle, &initial, 100.0),
            Err(ReformerError::EndOfRun { stage: CatalystStage::Closing, reason: actual }) if actual == reason)
        );
        assert!(initial.rows().is_empty());
    }
}

#[test]
fn a_hydrocracking_request_cannot_spend_a_missing_hydrogen_nanograin() {
    let (layout, weights) = context();
    let mut config = configuration();
    for channel in &mut config.channels {
        channel.fraction = constant(if channel.reaction == 2 { 1.0 } else { 0.0 });
    }
    let card = card(&layout, &weights, config);
    let feed = feed(&layout, 100, 0, 0);
    let opening = empty(&layout);
    let short = gas(&layout, 100, -1);
    let before = (feed.digest(), short.digest(), opening.digest());
    let error = card
        .run(&layout, &weights, &feed, &short, &opening, 100.0)
        .unwrap_err();
    assert!(matches!(
        error,
        ReformerError::Reaction(AttributedReactionError::NegativeInventory(_))
    ));
    assert_eq!(error.refusal_code(), Some(105));
    assert_eq!(error.raised_by(), "forl-balance");
    assert_eq!((feed.digest(), short.digest(), opening.digest()), before);
    let enough = gas(&layout, 100, 0);
    let result = card
        .run(&layout, &weights, &feed, &enough, &opening, 100.0)
        .unwrap();
    assert_eq!(species_nmol(&result.effluent, H2), 0);
    assert_eq!(species_nmol(&result.effluent, PROPANE), 100_000);
    assert_eq!(species_nmol(&result.effluent, BUTANE), 100_000);
    assert_closed(&[&feed, &enough], &[&result.effluent, &result.closing_coke]);
}

#[test]
fn traces_ash_heteroatoms_and_signed_recycle_carries_are_preserved() {
    let (layout, weights) = context();
    let card = card(&layout, &weights, configuration());
    let normal = feed(&layout, 1000, 1000, 500);
    let mut rows = normal.rows().to_map();
    rows.insert(
        P,
        MaterialAmount::Attributed {
            bulk_umol: [7000, 16_000, 0, 1, 2, 3, 4],
            ash_ug: 17,
        },
    );
    let feed = StreamInventory::new(
        &layout,
        rows,
        [
            (TraceAccount::OrganicChlorine(P), 11),
            (TraceAccount::SodiumChloride, 13),
            (TraceAccount::Mercury, 17),
        ],
    )
    .unwrap();
    let recycle = gas(&layout, 100, -1);
    let result = card
        .run(&layout, &weights, &feed, &recycle, &empty(&layout), 100.0)
        .unwrap();
    assert_eq!(result.report.feed_mass_fg, 244_445_539_000_000);
    assert_eq!(result.effluent.traces(), feed.traces());
    assert_eq!(
        result.effluent.rows()[&P],
        MaterialAmount::Attributed {
            bulk_umol: [4550, 10_400, 0, 1, 2, 3, 4],
            ash_ug: 17,
        }
    );
    assert_eq!(
        result.effluent.rows()[&H2],
        MaterialAmount::Species {
            umol: 2650,
            carry_nmol: -1
        }
    );
    assert_closed(
        &[&feed, &recycle],
        &[&result.effluent, &result.closing_coke],
    );
}

#[test]
fn exact_extent_ties_preserve_one_whole_quantum_even_above_binary64_precision() {
    let (layout, weights) = context();
    let mut config = configuration();
    for channel in &mut config.channels {
        channel.fraction = constant(if channel.reaction == 1 { 0.5 } else { 0.0 });
    }
    let card = card(&layout, &weights, config);
    for amount in [3_i64, (1_i64 << 54) - 1] {
        let feed = feed(&layout, amount, 0, 0);
        let empty = empty(&layout);
        let result = card
            .run(&layout, &weights, &feed, &empty, &empty, 100.0)
            .unwrap();
        let converted = amount / 2;
        assert_eq!(result.extents[1], (1, ReactionExtent(converted)));
        assert_eq!(
            component_atoms(&result.effluent, P)[0],
            7 * (amount - converted)
        );
        assert_eq!(component_atoms(&result.effluent, A)[0], 7 * converted);
        assert_eq!(
            species_nmol(&result.effluent, H2),
            i128::from(converted) * 4000
        );
        assert!(!result.receipts.is_empty());
        assert_closed(&[&feed], &[&result.effluent, &result.closing_coke]);
    }
}

#[test]
fn simultaneous_channels_cannot_overdraw_shared_naphtha() {
    let (layout, weights) = context();
    let mut config = configuration();
    config.channels[1].fraction = constant(0.75);
    config.channels[2].fraction = constant(0.75);
    let card = card(&layout, &weights, config);
    let feed = feed(&layout, 1000, 1000, 500);
    let recycle = gas(&layout, 10_000, 0);
    let before = feed.digest();
    assert!(matches!(
        card.run(&layout, &weights, &feed, &recycle, &empty(&layout), 100.0),
        Err(ReformerError::Reaction(
            AttributedReactionError::NegativeInventory(_)
        ))
    ));
    assert_eq!(feed.digest(), before);
}

#[test]
fn sulfur_guard_uses_actual_mass_and_the_strict_half_ppm_feed_boundary() {
    let (layout, weights) = context();
    let config = configuration();
    let sulfur_feed = |ash_ug| {
        StreamInventory::new(
            &layout,
            [(
                P,
                MaterialAmount::Attributed {
                    bulk_umol: [4_479_993, 10_239_984, 1, 0, 0, 0, 0],
                    ash_ug,
                },
            )],
            [],
        )
        .unwrap()
    };
    let exact = sulfur_feed(68);
    let native = config
        .feed_quality
        .evaluate(&layout, &weights, &exact)
        .unwrap();
    assert_eq!(native.total_mass_fg(), 64_000_000_000_000_000);
    assert_eq!(native.checks()[0].element_mass_fg, 32_000_000_000);
    assert!(native.passed()); // The generic maximum is inclusive.
    let card = card(&layout, &weights, config);
    let empty = empty(&layout);
    let refused = card
        .run(&layout, &weights, &exact, &empty, &empty, 100.0)
        .unwrap_err();
    assert_eq!(refused.refusal_code(), Some(106));
    // One additional microgram of actual ash places this supplied feed below
    // the strict reformer limit, without changing its P/N/A carbon response.
    let below = sulfur_feed(69);
    let accepted = card
        .run(&layout, &weights, &below, &empty, &empty, 100.0)
        .unwrap();
    assert_eq!(accepted.report.feed_index, 0.0);
    assert_eq!(component_atoms(&accepted.effluent, P)[2], 1);
}

#[test]
fn coke_hc_band_can_refuse_an_element_conserving_but_invalid_product() {
    let (layout, weights) = context();
    let mut config = configuration();
    let coke = config
        .hydrogen_to_carbon
        .iter_mut()
        .find(|band| band.component == COKE)
        .unwrap();
    coke.minimum = [0, 1];
    coke.maximum = [1, 4]; // Actual synthetic coke H/C = 2/7, strictly above 1/4.
    let card = card(&layout, &weights, config);
    let feed = feed(&layout, 1000, 1000, 500);
    let empty = empty(&layout);
    assert!(matches!(
        card.run(&layout, &weights, &feed, &empty, &empty, 100.0),
        Err(ReformerError::ProductHydrogenCarbon(COKE))
    ));
}

#[test]
fn composition_roles_layout_and_actual_weights_are_checked_before_evaluation() {
    let (layout, weights) = context();
    let card = card(&layout, &weights, configuration());
    let feed = feed(&layout, 1000, 1000, 500);
    let empty = empty(&layout);
    assert!(matches!(
        card.run(&layout, &weights, &feed, &feed, &empty, 100.0),
        Err(ReformerError::InvalidRecycle)
    ));
    assert!(matches!(
        card.run(&layout, &weights, &feed, &empty, &feed, 100.0),
        Err(ReformerError::InvalidCokeInventory)
    ));
    let gas_as_naphtha = StreamInventory::new(
        &layout,
        [(
            N2,
            MaterialAmount::Species {
                umol: 1,
                carry_nmol: 0,
            },
        )],
        [],
    )
    .unwrap();
    assert!(matches!(
        card.run(&layout, &weights, &gas_as_naphtha, &empty, &empty, 100.0),
        Err(ReformerError::UncharacterizedFeed(N2))
    ));
    let foreign = ComponentLayout::new(
        DependencyRef {
            kind: ReferenceKind::parse("foreign-layout").unwrap(),
            digest: Digest32::of("reformer.fixture", b"foreign"),
        },
        layout.slots().to_vec(),
    )
    .unwrap();
    assert!(matches!(
        card.run(&foreign, &weights, &feed, &empty, &empty, 100.0),
        Err(ReformerError::LayoutMismatch)
    ));
    let changed_weights =
        AtomicWeights::new(weights.revision(), &[(1, 1_000_001), (6, 12_000_000)]).unwrap();
    assert!(matches!(
        card.run(&layout, &changed_weights, &feed, &empty, &empty, 100.0),
        Err(ReformerError::WeightsMismatch)
    ));
}

#[test]
fn malformed_surfaces_and_mislabeled_rungs_are_not_admitted() {
    let (layout, weights) = context();
    let mut wrong_driver = configuration();
    wrong_driver.channels[2].driver = A;
    assert!(matches!(
        ReformerCard::new(
            &layout,
            &weights,
            reactions(&layout, source("v1")),
            wrong_driver
        ),
        Err(ReformerError::InvalidCard(_))
    ));
    let mut bad = configuration();
    bad.channels[0].fraction = MonotoneSurface {
        values: vec![0.5, 0.4, 0.6, 0.8],
        ron_trend: Trend::Increasing,
        feed_trend: Trend::Increasing,
    };
    assert!(matches!(
        ReformerCard::new(&layout, &weights, reactions(&layout, source("v1")), bad),
        Err(ReformerError::InvalidCard(_))
    ));
    let mut bad = configuration();
    bad.grid.n_plus_2a = vec![0.0, 2.0, 1.0];
    assert!(ReformerCard::new(&layout, &weights, reactions(&layout, source("v1")), bad).is_err());
    let mut wrong_rung = source("l0");
    wrong_rung.id = UnitCardId::parse("card:reformer:l0:synthetic-c7@0.1.0").unwrap();
    assert!(matches!(
        ReformerCard::new(
            &layout,
            &weights,
            reactions(&layout, wrong_rung),
            configuration()
        ),
        Err(ReformerError::NonL1ReformerCard)
    ));
}

#[test]
fn absent_reactants_cannot_be_replaced_by_a_desired_hydrogen_yield() {
    let (layout, weights) = context();
    let mut config = configuration();
    config.channels[3].fraction = constant(0.0);
    let card = card(&layout, &weights, config);
    let feed = feed(&layout, 0, 0, 500);
    let empty = empty(&layout);
    let result = card
        .run(&layout, &weights, &feed, &empty, &empty, 100.0)
        .unwrap();
    assert_eq!(result.report.feed_index, 2.0);
    assert_eq!(result.report.net_hydrogen_umol, 0);
    assert_eq!(result.effluent, feed);
    assert!(result.closing_coke.rows().is_empty());
    assert!(result.extents.iter().all(|(_, extent)| extent.0 == 0));
}

#[test]
fn source_parameters_severity_and_real_opening_coke_are_bound_to_evidence() {
    let (layout, weights) = context();
    let card = card(&layout, &weights, configuration());
    let feed = feed(&layout, 1000, 1000, 500);
    let recycle = gas(&layout, 100, 0);
    let empty = empty(&layout);
    let first = card
        .run(&layout, &weights, &feed, &recycle, &empty, 100.0)
        .unwrap();
    let revised = card.rebind(&layout, source("v2")).unwrap();
    assert_eq!(card.configuration_digest(), revised.configuration_digest());
    let second = revised
        .run(&layout, &weights, &feed, &recycle, &empty, 100.0)
        .unwrap();
    assert_eq!(first.effluent, second.effluent);
    assert_ne!(first.request_digest, second.request_digest);
    assert_ne!(first.receipts[0].digest(), second.receipts[0].digest());
    let later = card
        .run(
            &layout,
            &weights,
            &feed,
            &recycle,
            &first.closing_coke,
            100.0,
        )
        .unwrap();
    assert_ne!(first.request_digest, later.request_digest);
    let other_target = card
        .run(&layout, &weights, &feed, &recycle, &empty, 101.0)
        .unwrap();
    assert_eq!(first.effluent, other_target.effluent);
    assert_ne!(first.request_digest, other_target.request_digest);
    let mut changed = configuration();
    changed.channels[0].fraction = constant(0.6);
    let changed = material::card(&layout, &weights, changed);
    assert_ne!(card.configuration_digest(), changed.configuration_digest());
}
