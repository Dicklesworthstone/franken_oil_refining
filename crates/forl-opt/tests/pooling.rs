//! ORC-13, Haverly pooling. A and B enter one homogeneous pool.
//! C can bypass that pool and blend separately at each destination.
use forl_opt::pooling::{Pool, optimize};
use forl_opt::{Budget, check};
use forl_plan::blend::{Blend, Channel, Component, Period, Spec};
use forl_plan::production::{Campaign, Compiled, Feed, Mode, Operation};
use forl_plan::{Digest32, Q};

fn n(x: i128) -> Q {
    Q::integer(x)
}
fn q(a: i128, b: i128) -> Q {
    Q::new(a, b).unwrap()
}
fn pin(i: u8) -> Digest32 {
    Digest32::of("forl.test.haverly", &[i])
}

fn haverly(x: i128, y: i128, cost_b: i128) -> (Campaign, Pool) {
    let total = n(x + y);
    let mut components = Vec::new();
    let mut feeds = Vec::new();
    for (i, (name, sulfur, cost)) in [("A", 3, 6), ("B", 1, cost_b), ("C", 2, 10)]
        .into_iter()
        .enumerate()
    {
        components.push(Component {
            name: name.into(),
            opening: Q::ZERO,
            capacity: total,
            quality: vec![n(sulfur)],
            terminal: vec![],
        });
        let mut outputs = vec![Q::ZERO; 3];
        outputs[i] = Q::ONE;
        feeds.push(Feed {
            name: name.into(),
            source: pin(i as u8),
            minimum: Q::ZERO,
            maximum: total,
            cost: n(cost),
            pools: vec![vec![Mode {
                name: "receive".into(),
                physical: pin(10 + i as u8),
                net: Q::ZERO,
                loads: vec![],
                outputs,
            }]],
        });
    }
    let sale = |name: &str, price, amount, limit| Channel {
        name: name.into(),
        minimum: Q::ZERO,
        capacity: n(amount),
        netback: n(price),
        specs: vec![Spec::Max(limit)],
    };
    let campaign = Campaign {
        paths: None,
        blend: Blend {
            context: pin(20),
            qualities: vec!["sulfur-pct".into()],
            components,
            periods: vec![Period {
                edition: pin(21),
                receipts: vec![Q::ZERO; 3],
                holding_cost: vec![Q::ZERO; 3],
                channels: vec![sale("X", 9, x, q(5, 2)), sale("Y", 15, y, q(3, 2))],
            }],
        },
        operations: vec![Operation {
            limits: vec![],
            feeds,
        }],
    };
    (
        campaign,
        Pool {
            period: 0,
            first: 0,
            second: 1,
            capacity: total,
        },
    )
}

// Check the original purchase, stock and sale equations separately from
// the solver's auxiliary rows. Every positive pool draw has the same assay.
fn replay(c: &Compiled, primal: &[Q], fraction: Q, value: Q) -> Vec<Q> {
    let p = c.problem();
    let witness = check::check(p, primal, &vec![Q::ZERO; p.rows().len()]).unwrap();
    assert_eq!(witness.lower(), value);
    let cash = c.account(p.digest(), primal).unwrap();
    assert_eq!(cash.contribution, value);
    let mut draws = Vec::new();
    let mut through = Q::ZERO;
    for row in &c.blend().periods[0].flows {
        let a = primal[row[0]];
        let b = primal[row[1]];
        let mass = a.add(b).unwrap();
        assert_eq!(a, fraction.mul(mass).unwrap());
        through = through.add(mass).unwrap();
        draws.push(mass);
    }
    assert!(through > Q::ZERO);
    let feeds = &c.feeds()[0];
    let a = primal[feeds[0].rate];
    assert_eq!(a.div(through).unwrap(), fraction);
    assert_eq!(a.add(primal[feeds[1].rate]).unwrap(), through);
    draws
}

#[test]
fn haverly_recipes_recover_the_three_known_values_and_the_h2_transcription_control() {
    // §64.7 corrects H2 by increasing X demand. Increasing Y instead
    // triples H1's value without changing the pool composition.
    for (x, y, cost_b, value, fraction, segregated) in [
        (100, 200, 16, 400, Q::ZERO, 500),
        (600, 200, 16, 600, Q::ONE, 1000),
        (100, 200, 13, 750, q(1, 4), 875),
        (100, 600, 16, 1200, Q::ZERO, 1300),
    ] {
        let (campaign, pool) = haverly(x, y, cost_b);
        let c = campaign.compile().unwrap();
        let p = optimize(&c, pool, 4, &mut Budget::new(100_000)).unwrap();
        p.verify(&c, pool, &mut Budget::new(100_000)).unwrap();
        assert_eq!(p.lower(), n(value));
        assert_eq!(p.fraction(), fraction);
        assert_eq!(p.segregated(), n(segregated));
        // Y needs at most 1/4 A and X only pays above 1/2 A.
        // None of these intervals can claim both margins at once.
        assert_eq!(p.upper(), p.lower());
        assert!(p.upper() < p.segregated());
        replay(&c, p.primal(), p.fraction(), p.lower());
    }
}

#[test]
fn missing_the_best_recipe_leaves_the_continuous_optimum_inside_the_bounds() {
    let (mut campaign, pool) = haverly(100, 200, 13);
    let c = campaign.compile().unwrap();
    let coarse = optimize(&c, pool, 2, &mut Budget::new(100_000)).unwrap();
    coarse.verify(&c, pool, &mut Budget::new(100_000)).unwrap();
    assert_eq!(coarse.lower(), n(700));
    assert!(coarse.lower() < n(750) && n(750) <= coarse.upper());
    assert!(coarse.upper() <= coarse.segregated());
    // Repricing B, even with identical network geometry, changes the proof.
    campaign.operations[0].feeds[1].cost = n(16);
    let repriced = campaign.compile().unwrap();
    assert!(
        coarse
            .verify(&repriced, pool, &mut Budget::new(100_000))
            .is_err()
    );
}

#[test]
fn two_simultaneous_customers_cannot_draw_different_recipes_from_one_pool() {
    let (mut campaign, pool) = haverly(100, 200, 13);
    campaign.operations[0].feeds[2].maximum = Q::ZERO;
    campaign.blend.periods[0].channels[0].netback = n(14);
    let c = campaign.compile().unwrap();
    let p = optimize(&c, pool, 4, &mut Budget::new(100_000)).unwrap();
    p.verify(&c, pool, &mut Budget::new(100_000)).unwrap();
    assert_eq!(p.fraction(), q(1, 4));
    assert_eq!(p.lower(), n(1025));
    // Separate tanks would let X take 75% A while Y takes 25% A.
    assert_eq!(p.segregated(), n(1375));
    assert_eq!(
        replay(&c, p.primal(), p.fraction(), p.lower()),
        [n(100), n(200)]
    );
    // Exchange a unit between deliveries. The total composition, sales,
    // profit and both product specs still pass the segregated LP.
    let mut altered = p.primal().to_vec();
    for (channel, change) in [(0usize, Q::ONE), (1, n(-1))] {
        let draw = &c.blend().periods[0].flows[channel];
        altered[draw[0]] = altered[draw[0]].add(change).unwrap();
        altered[draw[1]] = altered[draw[1]].sub(change).unwrap();
    }
    let zeros = vec![Q::ZERO; c.problem().rows().len()];
    assert_eq!(
        check::check(c.problem(), &altered, &zeros).unwrap().lower(),
        p.lower()
    );
    assert!(pool.throughput(&c, p.fraction(), &altered).is_err());
}

#[test]
fn a_real_pool_limit_applies_to_combined_draws_but_excludes_bypass() {
    let (campaign, mut pool) = haverly(100, 200, 16);
    let c = campaign.compile().unwrap();
    pool.capacity = n(80);
    let p = optimize(&c, pool, 4, &mut Budget::new(100_000)).unwrap();
    p.verify(&c, pool, &mut Budget::new(100_000)).unwrap();
    assert_eq!(p.lower(), n(320));
    assert_eq!(
        replay(&c, p.primal(), p.fraction(), p.lower()),
        [Q::ZERO, n(80)]
    );
    assert_eq!(p.primal()[c.feeds()[0][2].rate], n(80));
    pool.capacity = n(79);
    assert!(p.verify(&c, pool, &mut Budget::new(100_000)).is_err());
}
