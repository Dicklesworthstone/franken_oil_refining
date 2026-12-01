use forl_stream::{ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, StreamInventory};
use forl_types::{DependencyRef, Digest32, ReferenceKind};
use forl_unitops::cdu::{CutCard, Draw};
use forl_unitops::draw::{DrawError, DrawFeed, fit_draw};

fn bin(id: u32, rate: u64, n: u32, d: u32) -> DrawFeed {
    DrawFeed {
        component: ComponentIx(id),
        rate,
        odds_numerator: n,
        odds_denominator: d,
    }
}

#[test]
fn a_fitted_boundary_runs_through_the_real_seven_port_material_kernel() {
    let feed = [bin(0, 100, 4, 1), bin(1, 100, 1, 4)];
    let fit = fit_draw(Draw::Diesel, &feed, 100, 0, 32).unwrap();
    assert_eq!((fit.achieved_rate, fit.iterations), (100, 1));
    let reference = DependencyRef {
        kind: ReferenceKind::parse("fixture-assay").unwrap(),
        digest: Digest32::of("fixture", b"draw"),
    };
    let slots = feed.map(|b| {
        (
            b.component,
            ComponentKind::Pseudocomponent {
                cut: ReferenceKind::parse(&format!("bin.{}", b.component.0)).unwrap(),
                characterization: reference.clone(),
            },
        )
    });
    let layout = ComponentLayout::new(reference, Vec::from(slots)).unwrap();
    let row = |rate| MaterialAmount::Attributed {
        bulk_umol: [rate, 0, 0, 0, 0, 0, 0],
        ash_ug: 0,
    };
    let material =
        StreamInventory::new(&layout, feed.map(|b| (b.component, row(b.rate as i64))), []).unwrap();
    let products = CutCard::new(&layout, fit.card_rows())
        .unwrap()
        .run(&layout, &material)
        .unwrap();
    let draw = products.stream(Draw::Diesel).rows();
    assert_eq!(draw[&ComponentIx(0)], row(80));
    assert_eq!(draw[&ComponentIx(1)], row(20));
    assert_eq!(
        StreamInventory::mix(&layout, &products.streams).unwrap(),
        material
    );
}

#[test]
fn zero_full_and_dry_draws_need_no_root_search() {
    let feed = [bin(1, u64::MAX, u32::MAX, 1)];
    for requested in [0, u64::MAX] {
        let fit = fit_draw(Draw::Naphtha, &feed, requested, 0, 0).unwrap();
        assert_eq!((fit.achieved_rate, fit.iterations), (requested, 0));
        let row = fit.recoveries[0];
        assert_eq!(row.draw_weight, u64::from(requested != 0));
        assert_eq!(row.bottoms_weight, u64::from(requested == 0));
    }
    assert!(
        fit_draw(Draw::Naphtha, &[], 0, 0, 0)
            .unwrap()
            .recoveries
            .is_empty()
    );
    assert_eq!(
        fit_draw(Draw::Diesel, &[], 1, 5, 32)
            .unwrap_err()
            .refusal_code(),
        Some(110)
    );
}

#[test]
fn rate_grain_budget_and_invalid_inputs_have_distinct_outcomes() {
    let feed = [bin(0, 1, 1, 1), bin(1, 1, 1, 1)];
    assert_eq!(
        fit_draw(Draw::Kerosene, &feed, 1, 0, 32).unwrap_err(),
        DrawError::ResolutionLimit {
            lower_rate: 0,
            upper_rate: 2
        }
    );
    // Both one-unit ties go to the earlier draw port, as in CutCard::run.
    assert_eq!(
        fit_draw(Draw::Kerosene, &feed, 1, 1, 1)
            .unwrap()
            .achieved_rate,
        2
    );
    assert_eq!(
        fit_draw(Draw::Kerosene, &feed, 1, 0, 3)
            .unwrap_err()
            .refusal_code(),
        Some(107)
    );
    assert_eq!(
        fit_draw(Draw::Kerosene, &[bin(0, 1, 0, 1)], 0, 0, 32).unwrap_err(),
        DrawError::InvalidOdds(ComponentIx(0))
    );
    assert_eq!(
        fit_draw(Draw::Kerosene, &[feed[0], feed[0]], 2, 0, 32).unwrap_err(),
        DrawError::UnorderedComponents
    );
    assert_eq!(
        fit_draw(Draw::Kerosene, &[bin(0, u64::MAX, 1, 1), feed[1]], 0, 0, 32).unwrap_err(),
        DrawError::FeedRateOverflow
    );
    assert_eq!(
        fit_draw(Draw::SourWater, &feed, 1, 0, 32).unwrap_err(),
        DrawError::InvalidDrawPort
    );
}

#[test]
fn fits_noncentral_requests_within_the_declared_grain() {
    let feed = [
        bin(1, 87_000, 8, 3),
        bin(4, 62_001, 5, 11),
        bin(9, 37, 301, 2),
    ];
    for requested in [1, 27, 3_903, 80_000, 120_005, 149_037] {
        let fit = fit_draw(Draw::Diesel, &feed, requested, 1, 32).unwrap();
        assert!(fit.achieved_rate.abs_diff(requested) <= 1);
        assert!(fit.iterations <= 32);
    }
}
