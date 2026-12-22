//! Synthetic cargo decision under a deliberately small branch-node cap.
//! Run with 2 nodes to retain a feasible plan, or 3 to prove both optima.
//! No input here is a measured refinery parameter or a market quotation.
use forl_opt::Budget;
use forl_opt::displacement::{Freight, Offer, evaluate_bounded};
use forl_plan::{Digest32, Problem, Q, Row, Sense, Variable};

fn n(value: i128) -> Q {
    Q::integer(value)
}
fn display(value: Q) -> String {
    if value.den() == 1 {
        value.num().to_string()
    } else {
        format!("{}/{}", value.num(), value.den())
    }
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let limit = match args.get(1).map(|s| s.parse::<u64>()) {
        None => 2,
        Some(Ok(value)) if args.len() == 2 => value,
        _ => {
            eprintln!("usage: bounded_cargo [node-limit-per-arm]");
            std::process::exit(2);
        }
    };
    let variable = |name: &str, upper, profit| Variable {
        name: name.into(),
        lower: n(0),
        upper: Some(upper),
        profit,
    };
    let problem = Problem::new(
        Digest32::of("forl.example.bounded-cargo", b"synthetic"),
        vec![
            variable("routing", n(2), n(0)),
            variable("sales", n(3), n(1)),
            variable("cargo", n(1), Q::new(-1, 2).unwrap()),
        ],
        vec![
            Row {
                name: "yield".into(),
                sense: Sense::AtMost,
                rhs: n(1),
                terms: vec![(0, n(-2)), (1, n(1)), (2, n(-1))],
            },
            Row {
                name: "routing-loss".into(),
                sense: Sense::AtMost,
                rhs: n(3),
                terms: vec![(0, n(1)), (1, n(1))],
            },
        ],
    )
    .unwrap();
    let steps = [(0, n(1)), (1, n(1)), (2, n(1))];
    let offer = Offer {
        column: 2,
        quantity: n(1),
        freight: Freight::Delivered,
        risk: n(0),
    };
    let mut meter = Budget::new(10_000);
    let result = match evaluate_bounded(&problem, &steps, offer, limit, &mut meter) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("no checked cargo valuation: {error:?}");
            std::process::exit(9);
        }
    };
    result.verify(&problem, &steps, offer, &mut meter).unwrap();
    println!("lane=synthetic gate_eligible=false uncalibrated=true node_limit={limit}");
    for (name, arm) in [("without", result.base()), ("with", result.with())] {
        println!(
            "{name}: executable_value={} optimum_upper={} nodes={}",
            display(arm.executed().lower()),
            display(arm.upper()),
            arm.nodes()
        );
    }
    let [low, high] = result.p_star_bounds();
    let [gain_low, gain_high] = result.net_gain_bounds();
    println!(
        "quote={} break_even=[{},{}] optimal_gain=[{},{}] verdict={:?}",
        display(result.quote()),
        display(low),
        display(high),
        display(gain_low),
        display(gain_high),
        result.verdict()
    );
    println!(
        "returned_dispatch_gain={} guaranteed_profitable_bid={}",
        display(result.witness_gain()),
        display(result.price_to(n(0), n(0), Q::new(1, 6).unwrap()).unwrap())
    );
}
