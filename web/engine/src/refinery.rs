//! A whole refinery planned on real crude and real prices, and a classic
//! blending puzzle, both solved and proved by FORL's exact optimizer.
//!
//! The crude yields are the Energy Department's assays and the prices are the
//! Energy Information Administration's. The refinery is a sample: its unit sizes
//! and conversion yields are the constants below, typical of a Gulf Coast plant
//! running 100,000 barrels a day. Every number is a fraction of whole numbers,
//! so the solver never rounds and the checker can demand a gap of exactly zero.

use crate::crude::{find, micro, said, table};
use crate::json::{self, Json, Out};
use crate::{Reply, need, need_i64};
use forl_opt::pooling::{Pool, optimize};
use forl_opt::{Budget, Outcome, Reference, check};
use forl_plan::blend::{Blend, Channel, Component, Period, Spec};
use forl_plan::production::{Campaign, Feed, Mode, Operation};
use forl_plan::{Digest32, Problem, Q, Row, Sense, Solve, Variable};

const PRICES: &str = include_str!("../../data/prices.json");
pub const CRUDES: [&str; 8] = [
    "bc-sweet", "wh-sweet", "bm-sweet", "bh-sweet", "bm-sour", "wh-sour", "bc-sour", "bh-sour",
];

fn q(num: i128, den: i128) -> Q {
    Q::new(num, den).unwrap_or(Q::ZERO)
}
fn n(num: i128) -> Q {
    Q::integer(num)
}

/// What one barrel of a crude brings, in thousandths of a barrel, and the
/// sulfur and hydrogen its products need handled.
struct Yield {
    gas: i128,
    light: i128,
    heavy: i128,
    jet: i128,
    middle: i128,
    gasoil: i128,
    residue: i128,
    /// Hundredths of a kilogram of sulfur per barrel, taken out of the distilled cuts.
    sulfur: i128,
    /// Standard cubic feet of hydrogen per barrel of crude, to clean them.
    hydrogen: i128,
    /// Millionths of a percent of sulfur in the whole crude.
    sour: i128,
}

fn yields() -> Result<Vec<Yield>, String> {
    let all = table()?;
    CRUDES
        .iter()
        .map(|id| {
            let crude = find(&all, id)?;
            let cuts = crude.arr("cuts");
            let residue = crude.get("vacuum_residue").ok_or("no residue")?;
            let mut volume = Vec::new();
            for row in cuts {
                volume.push(micro(row, "volume")?);
            }
            volume.push(micro(residue, "volume")?);
            let whole: i128 = volume.iter().sum();
            let part = |i: usize| (volume[i] * 1000 + whole / 2) / whole;
            // Kilograms of a cut per barrel of crude, times its sulfur percent.
            let kg = |i: usize| -> Result<f64, String> {
                Ok(
                    volume[i] as f64 / whole as f64 * micro(&cuts[i], "density")? as f64 / 1e6
                        * 158.83,
                )
            };
            let percent =
                |i: usize| -> Result<f64, String> { Ok(micro(&cuts[i], "sulfur")? as f64 / 1e6) };
            let mut sulfur = 0.0;
            let mut hydrogen = 0.0;
            for i in 3..8 {
                sulfur += kg(i)? * percent(i)? / 100.0;
                // 300 cubic feet a barrel to treat a cut, plus 200 for each percent of sulfur in it.
                hydrogen += volume[i] as f64 / whole as f64 * (300.0 + 200.0 * percent(i)?);
            }
            let [gas, light, heavy, jet, middle, residue] = [
                part(0),
                part(1),
                part(2) + part(3),
                part(4),
                part(5),
                part(8),
            ];
            Ok(Yield {
                gas,
                light,
                heavy,
                jet,
                middle,
                residue,
                // The gas oil takes the rounding, so a barrel in is a barrel out.
                gasoil: 1000 - gas - light - heavy - jet - middle - residue,
                sulfur: (sulfur * 100.0).round() as i128,
                hydrogen: hydrogen.round() as i128,
                sour: micro(crude, "sulfur")?,
            })
        })
        .collect()
}

/// Everything the visitor can change, and the month's prices in cents a barrel.
struct Setting {
    prices: Prices,
    /// Cents off a barrel for each percent of sulfur in it.
    sulfur_discount: i128,
    coker: i128,
    hydrogen: i128,
    sulfur_plant: i128,
    slate: Option<Vec<i128>>,
}
#[derive(Clone)]
struct Prices {
    wti: i128,
    gasoline: i128,
    diesel: i128,
    jet: i128,
    propane: i128,
    fuel_oil: i128,
    /// Cents off a barrel for each percent of sulfur, as this month's crudes sold.
    sulfur: i128,
}

/// By so many hundredths of a percent West Texas Sour has more sulfur than West Texas Intermediate. Published figures lie between 1.1 and 1.6 percent.
const SOURER: i128 = 130;

fn prices(months: &[Json], at: usize) -> Result<(String, Prices), String> {
    let Some(Json::Arr(row)) = months.get(at) else {
        return Err("no prices for that month".into());
    };
    let cents = |i: usize, times: i128| -> Result<i128, String> {
        let text = row
            .get(i)
            .and_then(Json::as_str)
            .ok_or("a price is missing")?;
        let held = Json::Obj(vec![("v".into(), Json::Str(text.into()))]);
        Ok((micro(&held, "v")? * times + 5_000) / 10_000)
    };
    let (wti, sour) = (cents(1, 1)?, cents(7, 1)?);
    // To ten cents, because nobody knows the sulfur better.
    let sulfur = 10 * ((wti - sour) * 20 + SOURER).div_euclid(2 * SOURER);
    Ok((
        row[0].as_str().unwrap_or("").into(),
        Prices {
            wti,
            sulfur,
            gasoline: cents(2, 42)?,
            diesel: cents(3, 42)?,
            jet: cents(4, 42)?,
            propane: cents(5, 42)?,
            fuel_oil: cents(6, 42)?,
        },
    ))
}

/* Columns after the eight crudes. */
const REFORM: usize = 8;
const CRACK: usize = 9;
const COKE: usize = 10;
const HYDROGEN: usize = 11;
const LIGHT: usize = 12;
const GASOLINE: usize = 13;
const JET: usize = 14;
const DIESEL: usize = 15;
const PROPANE: usize = 16;
const NAPHTHA: usize = 17;
const FUEL_OIL: usize = 18;
const PRODUCTS: [(usize, &str); 6] = [
    (GASOLINE, "gasoline"),
    (JET, "jet"),
    (DIESEL, "diesel"),
    (PROPANE, "propane"),
    (NAPHTHA, "naphtha"),
    (FUEL_OIL, "fuel oil"),
];
/// Units with a size, in the order the page draws them: row name, words, and capacity.
const CDU: i128 = 100;
const REFORMER: i128 = 26;
const CRACKER: i128 = 36;
const TREATER: i128 = 42;

/// What a barrel of this crude is offered at, in cents: the month's WTI, less its sulfur.
fn asked(s: &Setting, y: &Yield) -> i128 {
    s.prices.wti - (s.sulfur_discount * y.sour + 500_000).div_euclid(1_000_000)
}

/// Volumes are thousands of barrels a day and money is thousands of dollars.
fn model(s: &Setting, crudes: &[Yield]) -> Result<Problem, String> {
    let cents = |c: i128| q(c, 100);
    let mut variables = Vec::new();
    for (i, id) in CRUDES.iter().enumerate() {
        // The price asked, plus $1.50 to run it.
        let profit = cents(-(asked(s, &crudes[i]) + 150));
        let (lower, upper) = match &s.slate {
            Some(fixed) => (n(fixed[i]), n(fixed[i])),
            None => (n(0), n(CDU)),
        };
        variables.push(Variable {
            name: (*id).into(),
            lower,
            upper: Some(upper),
            profit,
        });
    }
    let mut add = |name: &str, upper: Option<i128>, profit: Q| {
        variables.push(Variable {
            name: name.into(),
            lower: n(0),
            upper: upper.map(n),
            profit,
        });
    };
    // Running costs a barrel: reformer $2, cracker $3, coker $4. Hydrogen is $4 a thousand cubic feet.
    add("reformer", Some(REFORMER), n(-2));
    add("cracker", Some(CRACKER), n(-3));
    add("coker", Some(s.coker), n(-4));
    add("hydrogen", Some(s.hydrogen), n(-4));
    add("light-naphtha", None, n(0));
    add("gasoline", None, cents(s.prices.gasoline));
    add("jet", None, cents(s.prices.jet));
    add("diesel", None, cents(s.prices.diesel));
    add("propane", None, cents(s.prices.propane));
    add("naphtha", None, cents(s.prices.wti - 500));
    add("fuel-oil", None, cents(s.prices.fuel_oil));

    let over = |f: &dyn Fn(&Yield) -> i128, den: i128| -> Vec<(usize, Q)> {
        crudes
            .iter()
            .enumerate()
            .map(|(i, y)| (i, q(f(y), den)))
            .collect()
    };
    let with = |mut terms: Vec<(usize, Q)>, more: &[(usize, i128)]| {
        terms.extend(more.iter().map(|&(j, v)| (j, q(v, 100))));
        terms
    };
    let row = |name: &str, sense, terms, rhs: i128| Row {
        name: name.into(),
        sense,
        terms,
        rhs: n(rhs),
    };
    use Sense::{AtMost, Equal};
    let rows = vec![
        row("crude unit", AtMost, over(&|_| 1, 1), CDU),
        // Every balance says: what is made, less what is used and sold, is nothing.
        row(
            "propane balance",
            Equal,
            with(
                over(&|y| y.gas, 1000),
                &[(REFORM, 8), (CRACK, 24), (COKE, 8), (PROPANE, -100)],
            ),
            0,
        ),
        row(
            "light naphtha",
            AtMost,
            {
                let mut t: Vec<_> = crudes
                    .iter()
                    .enumerate()
                    .map(|(i, y)| (i, q(-y.light, 1000)))
                    .collect();
                t.push((LIGHT, n(1)));
                t
            },
            0,
        ),
        row(
            "naphtha balance",
            Equal,
            with(
                over(&|y| y.light + y.heavy, 1000),
                &[(COKE, 14), (REFORM, -100), (LIGHT, -100), (NAPHTHA, -100)],
            ),
            0,
        ),
        row(
            "gasoline balance",
            Equal,
            with(
                vec![],
                &[(REFORM, 82), (CRACK, 58), (LIGHT, 100), (GASOLINE, -100)],
            ),
            0,
        ),
        // Octane above 91: reformate has 99, cracked gasoline 92, light naphtha 68.
        row(
            "octane",
            AtMost,
            with(vec![], &[(REFORM, -656), (CRACK, -58), (LIGHT, 2300)]),
            0,
        ),
        row(
            "jet",
            AtMost,
            {
                let mut t: Vec<_> = crudes
                    .iter()
                    .enumerate()
                    .map(|(i, y)| (i, q(-y.jet, 1000)))
                    .collect();
                t.push((JET, n(1)));
                t
            },
            0,
        ),
        row(
            "distillate balance",
            Equal,
            with(
                over(&|y| y.jet + y.middle, 1000),
                &[(CRACK, 18), (COKE, 26), (JET, -100), (DIESEL, -100)],
            ),
            0,
        ),
        // Whatever the cracker and coker leave is sold as heavy fuel oil.
        row(
            "heavy balance",
            Equal,
            with(
                over(&|y| y.gasoil + y.residue, 1000),
                &[(COKE, -70), (CRACK, -100), (FUEL_OIL, -100)],
            ),
            0,
        ),
        row(
            "cracker feed",
            AtMost,
            {
                let mut t: Vec<_> = crudes
                    .iter()
                    .enumerate()
                    .map(|(i, y)| (i, q(-y.gasoil, 1000)))
                    .collect();
                t.extend([(CRACK, n(1)), (COKE, q(-30, 100))]);
                t
            },
            0,
        ),
        row(
            "coker feed",
            AtMost,
            {
                let mut t: Vec<_> = crudes
                    .iter()
                    .enumerate()
                    .map(|(i, y)| (i, q(-y.residue, 1000)))
                    .collect();
                t.push((COKE, n(1)));
                t
            },
            0,
        ),
        row(
            "hydrotreater",
            AtMost,
            with(
                over(&|y| y.jet + y.middle, 1000),
                &[(CRACK, 18), (COKE, 26)],
            ),
            TREATER,
        ),
        // Millions of cubic feet a day. The reformer makes 900 for each barrel it runs.
        row(
            "hydrogen balance",
            AtMost,
            with(
                over(&|y| y.hydrogen, 1000),
                &[(COKE, 40), (REFORM, -90), (HYDROGEN, -100)],
            ),
            0,
        ),
        // Tonnes a day. A coked barrel gives up three kilograms.
        row(
            "sulfur plant",
            AtMost,
            with(over(&|y| y.sulfur, 100), &[(COKE, 300)]),
            s.sulfur_plant,
        ),
    ];
    said(Problem::new(
        Digest32::of("forl.web.sample-refinery", b"spr-crudes+eia-spot"),
        variables,
        rows,
    ))
}

fn big(out: &mut Out, key: &str, v: Q) {
    out.s(key, &format!("{}/{}", v.num(), v.den()));
}
/// Thousands of dollars or barrels, as whole dollars or barrels.
fn whole(v: Q) -> i128 {
    v.mul(n(1000)).map_or(0, Q::round_even)
}

fn solve(s: &Setting, crudes: &[Yield]) -> Result<(Problem, Outcome), String> {
    let problem = model(s, crudes)?;
    let outcome = said(Reference.solve(&problem, &mut Budget::new(10_000)))?;
    Ok((problem, outcome))
}

fn report(out: &mut Out, key: &str, problem: &Problem, outcome: &Outcome, asks: &[i128]) -> Reply {
    out.obj_at(key);
    match outcome {
        Outcome::Optimal(found) => {
            // A second, separate check: it sees the problem and the two answers, never the solver.
            let proof = said(check::check(problem, found.primal(), found.dual()))?;
            out.b("feasible", true)
                .b("proved", proof.optimal() && &proof == found);
            big(out, "earns", proof.lower());
            big(out, "bound", proof.upper().ok_or("no bound")?);
            out.big("dollars", whole(proof.lower())).arr_at("crudes");
            for i in 0..CRUDES.len() {
                out.obj()
                    .s("id", CRUDES[i])
                    .big("barrels", whole(proof.primal()[i]))
                    .big("asks_cents", asks[i])
                    // The price at which this plan would just take one more barrel.
                    .big(
                        "worth_cents",
                        proof.reduced_costs()[i]
                            .sub(problem.variables()[i].profit)
                            .and_then(|v| v.mul(n(100)))
                            .map_or(0, Q::round_even)
                            - 150,
                    )
                    .end_obj();
            }
            out.end_arr().arr_at("units");
            let unit = |out: &mut Out, name: &str, used: Q, size: Q, worth: Q| {
                out.obj()
                    .s("name", name)
                    .big("used", whole(used))
                    .big("size", whole(size))
                    .big("worth_cents", worth.mul(n(100)).map_or(0, Q::round_even))
                    .end_obj();
            };
            let sized = |name: &str| {
                problem
                    .rows()
                    .iter()
                    .position(|r| r.name == name)
                    .unwrap_or(0)
            };
            let by_row = |out: &mut Out, name: &str| {
                let i = sized(name);
                let size = problem.rows()[i].rhs;
                unit(
                    out,
                    name,
                    size.sub(proof.slack()[i]).unwrap_or(size),
                    size,
                    proof.dual()[i],
                );
            };
            let by_column = |out: &mut Out, name: &str, j: usize| {
                let size = problem.variables()[j].upper.unwrap_or(Q::ZERO);
                unit(
                    out,
                    name,
                    proof.primal()[j],
                    size,
                    proof.reduced_costs()[j].max(Q::ZERO),
                );
            };
            by_row(out, "crude unit");
            by_column(out, "reformer", REFORM);
            by_column(out, "cracker", CRACK);
            by_column(out, "coker", COKE);
            by_row(out, "hydrotreater");
            by_column(out, "hydrogen", HYDROGEN);
            by_row(out, "sulfur plant");
            out.end_arr().arr_at("products");
            for (j, name) in PRODUCTS {
                out.obj()
                    .s("name", name)
                    .big("barrels", whole(proof.primal()[j]))
                    .big(
                        "dollars",
                        proof.primal()[j]
                            .mul(problem.variables()[j].profit)
                            .map_or(0, whole),
                    )
                    .end_obj();
            }
            out.end_arr();
        }
        Outcome::Infeasible { dual, .. } => {
            // The multipliers that prove no plan exists. Those not zero name the limits in conflict.
            said(check::farkas(problem, dual))?;
            out.b("feasible", false)
                .b("proved", true)
                .arr_at("blocked_by");
            for (row, &v) in problem.rows().iter().zip(dual) {
                // Hydrogen's limit is on what can be bought, so its balance row speaks for it.
                if v != Q::ZERO && (row.rhs != Q::ZERO || row.name == "hydrogen balance") {
                    out.item_s(&row.name);
                }
            }
            out.end_arr();
        }
        Outcome::Unbounded { .. } => return Err("the plan has no limit".into()),
    }
    out.s("problem", &problem.digest().to_string()).end_obj();
    Ok(())
}

fn setting(req: &Json, months: &[Json], at: usize) -> Result<(String, Setting), String> {
    let (month, prices) = prices(months, at)?;
    let slate = req
        .arr("slate")
        .iter()
        .map(|v| v.as_i128().ok_or("a slate entry is not a whole number"))
        .collect::<Result<Vec<_>, _>>()?;
    Ok((
        month,
        Setting {
            sulfur_discount: req.i128("sulfur_discount").unwrap_or(prices.sulfur),
            coker: need(req, "coker")?,
            hydrogen: need(req, "hydrogen")?,
            sulfur_plant: need(req, "sulfur_plant")?,
            slate: (slate.len() == CRUDES.len()).then_some(slate),
            prices,
        },
    ))
}

/// The best plan at one month's prices, and the visitor's own if they sent one.
pub fn refinery(req: &Json, out: &mut Out) -> Reply {
    let table = json::parse(PRICES)?;
    let months = table.arr("months");
    let at = usize::try_from(need_i64(req, "month")?).map_err(|_| "`month` is out of range")?;
    let crudes = yields()?;
    let (month, mut s) = setting(req, months, at)?;
    out.s("month", &month)
        .obj_at("cents")
        .big("wti", s.prices.wti)
        .big("gasoline", s.prices.gasoline)
        .big("diesel", s.prices.diesel)
        .big("jet", s.prices.jet)
        .big("propane", s.prices.propane)
        .big("fuel_oil", s.prices.fuel_oil)
        .big("sulfur", s.prices.sulfur)
        .end_obj();
    let asks: Vec<_> = crudes.iter().map(|y| asked(&s, y)).collect();
    let mine = s.slate.take();
    let (problem, outcome) = solve(&s, &crudes)?;
    out.n("columns", problem.variables().len() as i64)
        .n("rows", problem.rows().len() as i64);
    report(out, "best", &problem, &outcome, &asks)?;
    if mine.is_some() {
        s.slate = mine;
        let (problem, outcome) = solve(&s, &crudes)?;
        report(out, "yours", &problem, &outcome, &asks)?;
    }
    Ok(())
}

/// The best plan at each of a run of months' prices, and what a fixed recipe would have earned.
pub fn season(req: &Json, out: &mut Out) -> Reply {
    let table = json::parse(PRICES)?;
    let months = table.arr("months");
    let from = usize::try_from(need_i64(req, "from")?).map_err(|_| "`from` is out of range")?;
    let to = usize::try_from(need_i64(req, "to")?)
        .map_err(|_| "`to` is out of range")?
        .min(months.len());
    let crudes = yields()?;
    out.n("months", months.len() as i64).arr_at("plans");
    for at in from..to {
        let (month, mut s) = setting(req, months, at)?;
        let fixed = match s.slate {
            Some(_) => match solve(&s, &crudes)?.1 {
                Outcome::Optimal(found) => Some(whole(found.lower())),
                _ => None,
            },
            None => None,
        };
        s.slate = None;
        let (_, outcome) = solve(&s, &crudes)?;
        let Outcome::Optimal(found) = outcome else {
            return Err(format!("no plan for {month}"));
        };
        let sour: i128 = (4..8).map(|i| whole(found.primal()[i])).sum();
        let all: i128 = (0..8).map(|i| whole(found.primal()[i])).sum();
        out.obj()
            .s("month", &month)
            .big("dollars", whole(found.lower()))
            .big("sour", sour)
            .big("crude", all)
            .big("gasoline", whole(found.primal()[GASOLINE]))
            .big("diesel", whole(found.primal()[DIESEL]))
            .big("jet", whole(found.primal()[JET]))
            .b("proved", found.optimal());
        if let Some(earned) = fixed {
            out.big("fixed", earned);
        }
        out.end_obj();
    }
    out.end_arr();
    Ok(())
}

/* ---------- One tank, two stocks, two peaks ---------- */

/// Haverly's pooling problem, as FORL's own test sets it up
/// (crates/forl-opt/tests/pooling.rs). A and B must share one tank, C can go
/// round it, and the two customers have different sulfur limits.
pub fn pool(req: &Json, out: &mut Out) -> Reply {
    let (x, y) = (need(req, "x_demand")?, 200);
    let cost_b = need(req, "cost_b")?;
    let steps = u32::try_from(need_i64(req, "steps")?.clamp(1, 100)).unwrap_or(1);
    let total = n(x + y);
    let pin = |i: u8| Digest32::of("forl.web.haverly", &[i]);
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
    let plant = said(
        Campaign {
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
        }
        .compile(),
    )?;
    let tank = Pool {
        period: 0,
        first: 0,
        second: 1,
        capacity: total,
    };
    let value = |lo: Q, hi: Q| -> Result<Option<i128>, String> {
        let problem = said(tank.restrict(&plant, lo, hi))?;
        Ok(
            match said(Reference.solve(&problem, &mut Budget::new(10_000)))? {
                Outcome::Optimal(found) => Some(found.lower().mul(n(100)).map_or(0, Q::round_even)),
                _ => None,
            },
        )
    };
    let share = |i: u32| q(i.into(), steps.into());
    out.arr_at("recipes");
    for i in 0..=steps {
        out.item_big(value(share(i), share(i))?.unwrap_or(0));
    }
    out.end_arr().arr_at("ceilings");
    for i in 0..steps {
        out.item_big(value(share(i), share(i + 1))?.unwrap_or(0));
    }
    out.end_arr();
    let study = said(optimize(&plant, tank, steps, &mut Budget::new(1_000_000)))?;
    let cents = |v: Q| v.mul(n(100)).map_or(0, Q::round_even);
    out.big("best", cents(study.lower()))
        .big("ceiling", cents(study.upper()))
        .big("two_tanks", cents(study.segregated()))
        .n(
            "at",
            (study.fraction().num() * i128::from(steps) / study.fraction().den()) as i64,
        )
        .b("proved", study.lower() == study.upper());
    Ok(())
}
