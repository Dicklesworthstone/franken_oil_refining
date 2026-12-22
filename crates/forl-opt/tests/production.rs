//! Compare the expanded feed → production → inventory → sale model against
//! the collapsed two-variable ORC-14 and a compulsory two-pool conversion.
use forl_opt::{Budget, Outcome, Reference, check, lattice::project};
use forl_plan::blend::{Blend, Channel, Component, Period};
use forl_plan::production::{Campaign, CampaignError, Feed, Mode, Operation, Path};
use forl_plan::{Arithmetic, Digest32, Q, Solve, orc14};

fn n(i: i128) -> Q {
    Q::integer(i)
}
fn q(i: i128, d: i128) -> Q {
    Q::new(i, d).unwrap()
}
fn pin(i: u8) -> Digest32 {
    Digest32::of("forl.production.test", &[i])
}

fn solve(plan: &Campaign) -> check::Certificate {
    let c = plan.compile().unwrap();
    let Outcome::Optimal(cert) = Reference
        .solve(c.problem(), &mut Budget::new(2000))
        .unwrap()
    else {
        panic!("expected feasible production")
    };
    let report = c.account(cert.problem(), cert.primal()).unwrap();
    assert_eq!(report.contribution, cert.lower());
    assert_eq!(
        check::check(c.problem(), cert.primal(), cert.dual()).unwrap(),
        cert
    );
    cert
}

fn refinery() -> Campaign {
    let products = [
        ("gasoline", 24_000, 108),
        ("kerosene", 2_000, 72),
        ("fuel-oil", 6_000, 63),
        ("residual", 2_500, 30),
    ];
    let components = products
        .map(|(name, _, _)| Component {
            name: name.into(),
            opening: Q::ZERO,
            capacity: n(50_000),
            quality: vec![],
            terminal: vec![],
        })
        .to_vec();
    let channels = products
        .map(|(name, cap, price)| Channel {
            name: name.into(),
            capacity: n(cap),
            minimum: Q::ZERO,
            netback: n(price),
            specs: vec![],
        })
        .to_vec();
    let paths = (0..4)
        .map(|i| Path {
            period: 0,
            component: i,
            channel: i,
            capacity: n(50_000),
        })
        .collect();
    let feed = |id, cap, cost, yields: [i128; 4]| Feed {
        name: format!("crude-{id}"),
        source: pin(id),
        minimum: Q::ZERO,
        maximum: n(cap),
        cost,
        pools: vec![vec![Mode {
            name: "distill".into(),
            physical: pin(id + 10),
            net: Q::ZERO,
            loads: vec![Q::ONE],
            outputs: yields.map(|v| q(v, 100)).to_vec(),
        }]],
    };
    Campaign {
        paths: Some(paths),
        blend: Blend {
            context: pin(0),
            qualities: vec![],
            components,
            periods: vec![Period {
                edition: pin(1),
                receipts: vec![Q::ZERO; 4],
                holding_cost: vec![Q::ZERO; 4],
                channels,
            }],
        },
        operations: vec![Operation {
            limits: vec![("CDU".into(), n(43_000))],
            feeds: vec![
                feed(1, 28_000, q(147, 2), [80, 5, 10, 5]),
                feed(2, 15_000, n(48), [44, 10, 36, 10]),
            ],
        }],
    }
}

#[test]
fn the_full_product_balance_matches_the_collapsed_refinery_lp_exactly() {
    let campaign = refinery();
    let compiled = campaign.compile().unwrap();
    let full = solve(&campaign);
    let Outcome::Optimal(small) = Reference.solve(&orc14(), &mut Budget::new(100)).unwrap() else {
        panic!("expected ORC-14 optimum")
    };
    assert_eq!(full.lower(), small.lower());
    let r = compiled.account(full.problem(), full.primal()).unwrap();
    assert_eq!(r.contribution, q(24_948_000, 29));
    assert_eq!(r.mode_net, Q::ZERO);
    let volumes: Vec<_> = r.products.sales[0].iter().map(|s| s.amount).collect();
    assert_eq!(volumes, [n(24_000), n(2000), q(148_000, 29), n(2000)]);
    for (j, f) in compiled.feeds()[0].iter().enumerate() {
        assert_eq!(small.primal()[j], full.primal()[f.rate]);
        assert_eq!(full.primal()[f.rate], full.primal()[f.modes[0][0]]);
    }
    assert!(compiled.account(small.problem(), full.primal()).is_err());
}

#[test]
fn a_matching_problem_digest_cannot_authorize_unbalanced_or_disconnected_flows() {
    let mut campaign = refinery();
    let c = campaign.compile().unwrap();
    let full = solve(&campaign);
    let digest = full.problem();
    let x = full.primal();
    let invalid = Err(CampaignError::InvalidWitness);
    assert_eq!(c.account(digest, &x[..x.len() - 1]), invalid);

    // The mode still processes the full amount after a tiny purchase cut.
    let mut unbalanced = x.to_vec();
    let rate = c.feeds()[0][0].rate;
    unbalanced[rate] = x[rate].sub(q(1, 1_000_000)).unwrap();
    assert_eq!(c.account(digest, &unbalanced), invalid);

    // Swapping one unit between deliveries preserves all totals and cash
    // but requires two closed connections.
    let mut crossed = x.to_vec();
    let flows = &c.blend().periods[0].flows;
    for (i, j) in [(0usize, 1usize), (1, 0)] {
        crossed[flows[i][i]] = x[flows[i][i]].sub(Q::ONE).unwrap();
        crossed[flows[i][j]] = Q::ONE;
    }
    assert_eq!(c.account(digest, &crossed), invalid);
    campaign.operations[0].limits[0].1 = n(20_000);
    let constrained = campaign.compile().unwrap();
    assert_eq!(
        constrained.account(constrained.problem().digest(), x),
        invalid
    );
}

#[test]
fn a_feasible_run_with_unrepresentable_revenue_reports_arithmetic_overflow() {
    let mut campaign = refinery();
    let full = solve(&campaign);
    // Only the price changed. The original 24,000 units still fit.
    campaign.blend.periods[0].channels[0].netback = n(i128::MAX);
    let c = campaign.compile().unwrap();
    assert_eq!(
        c.account(c.problem().digest(), full.primal()),
        Err(CampaignError::Arithmetic(Arithmetic::Overflow))
    );
}

#[test]
fn whole_parcels_reoptimize_the_grade_mix_and_reprice_every_sale() {
    let mut campaign = refinery();
    campaign.operations[0].limits[0].1 = n(20_000);
    let c = campaign.compile().unwrap();
    let cert = solve(&campaign);
    let feeds = &c.feeds()[0];
    assert_eq!(cert.primal()[feeds[0].rate], n(5_000));
    assert_eq!(cert.primal()[feeds[1].rate], n(15_000));
    let grid = [(feeds[0].rate, n(2_000)), (feeds[1].rate, n(2_000))];
    let result = project(c.problem(), &grid, 128, &mut Budget::new(10_000)).unwrap();
    let integer = result.executed();
    assert_eq!(integer.primal()[feeds[0].rate], n(6_000));
    assert_eq!(integer.primal()[feeds[1].rate], n(14_000));
    assert_eq!(result.loss(), n(8_100));
    assert_eq!(
        c.account(integer.problem(), integer.primal())
            .unwrap()
            .contribution,
        integer.lower()
    );
    assert_eq!(integer.slack()[c.resources()[0][0]], Q::ZERO);
}

#[test]
fn every_compulsory_pool_must_clear_and_every_draw_needs_a_path() {
    let mut c = refinery();
    c.operations[0].feeds.truncate(1);
    let f = &mut c.operations[0].feeds[0];
    // A distinct mandatory offsite treatment consumes the rest of the
    // CDU resource. Its charge applies once per unit of feed.
    f.pools.push(vec![Mode {
        name: "offsite".into(),
        physical: pin(99),
        net: n(-1),
        loads: vec![n(1)],
        outputs: vec![Q::ZERO; 4],
    }]);
    let sol = solve(&c);
    assert_eq!(sol.lower(), q(233, 10).mul(n(21_500)).unwrap());
    let paths = c.paths.as_mut().unwrap();
    let last = paths.pop().unwrap();
    // No outlet for residual and no terminal disposal.
    assert_eq!(solve(&c).lower(), Q::ZERO);
    c.operations[0].feeds[0].minimum = Q::ONE;
    let compiled = c.compile().unwrap();
    let Outcome::Infeasible { dual, .. } = Reference
        .solve(compiled.problem(), &mut Budget::new(1000))
        .unwrap()
    else {
        panic!("unshippable committed residue")
    };
    check::farkas(compiled.problem(), &dual).unwrap();
    c.paths.as_mut().unwrap().extend([last, last]);
    assert!(matches!(c.compile(), Err(CampaignError::InvalidPath(4))));
}

#[test]
fn even_an_idle_mode_must_have_a_complete_load_vector() {
    let mut c = refinery();
    let f = &mut c.operations[0].feeds[1];
    f.maximum = Q::ZERO;
    f.pools[0][0].loads.clear();
    assert!(matches!(
        c.compile(),
        Err(CampaignError::InvalidMode { feed: 1, .. })
    ));
}
