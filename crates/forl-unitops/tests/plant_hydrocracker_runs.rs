//! Do the runs of 2022 of the residue hydrocracker in Burgas foretell those of 2023?
//!
//! The rule was written on RC-33.23 before anything was calculated. A rate law for two stirred tanks in series gets its three constants
//! from the 39 dated runs of 2022 and foretells the conversion of the 28 runs of 2023. A straight line gets three constants from the same
//! runs. A copy repeats the last of them. FORL has no such unit, so the law stands here and not in `src`.
//!
//! The straight line is better over the year. The law is nearer when the beds go down by 25 K. This test fits the law by itself, and
//! `scripts/plant/hydrocracker_runs_reference.py` fits it a second time by another method.
use std::collections::BTreeMap;

const R: f64 = 8.314_462_618_153_24;
/// 425 °C, inside the runs. The rate is fitted there, so that it does not run along with the activation energy.
const MIDDLE_K: f64 = 698.15;

fn table(text: &'static str) -> Vec<BTreeMap<&'static str, &'static str>> {
    let mut lines = text.lines().map(|line| line.split('\t'));
    let head: Vec<_> = lines.next().unwrap().collect();
    lines
        .map(|cells| head.iter().copied().zip(cells).collect())
        .collect()
}

#[derive(Clone, Copy, Debug)]
struct Run {
    name: &'static str,
    date: &'static str,
    per_hour: f64,
    mean_c: f64,
    beds_k: [f64; 2],
    /// Net conversion of the residue above 540 °C, wt%.
    conversion: f64,
}

fn runs() -> Vec<Run> {
    let text = include_str!("../../../tests/fixtures/plant/hydrocracker_runs.tsv");
    let read = |cells: BTreeMap<&'static str, &'static str>| {
        let v = |name: &str| cells[name].parse::<f64>().ok();
        let mean_c = v("wabt_c").unwrap();
        Run {
            name: cells["row"],
            date: cells["date"],
            per_hour: v("lhsv").unwrap(),
            mean_c,
            beds_k: ["bed_1_c", "bed_2_c"].map(|bed| v(bed).unwrap_or(mean_c) + 273.15),
            conversion: v("conversion").unwrap(),
        }
    };
    table(text).into_iter().map(read).collect()
}

/// The runs that set the constants, and those that are foretold.
fn years() -> [Vec<Run>; 2] {
    let of = |paper: char, year: &str| {
        runs()
            .into_iter()
            .filter(|run| run.name.starts_with(paper) && run.date.starts_with(year))
            .collect()
    };
    [of('A', "2022"), of('B', "2023")]
}

/// Conversion of two stirred tanks in series with half of the time each: what enters a tank and does not leave it has reacted at the
/// rate `k x^n` of what is left in it. The constants are the logarithm of the rate at 425 °C, the activation energy in kJ/mol, and the order.
fn law([rate, energy, order]: [f64; 3], run: &Run) -> f64 {
    let mut left = 1.0_f64;
    for bed in run.beds_k {
        let k = (rate - 1_000.0 * energy / R * (1.0 / bed - 1.0 / MIDDLE_K)).exp();
        let strength = k / (2.0 * run.per_hour);
        let (mut low, mut high) = (0.0, left);
        for _ in 0..60 {
            let middle = 0.5 * (low + high);
            if middle + strength * f64::powf(middle, order) > left {
                high = middle;
            } else {
                low = middle;
            }
        }
        left = 0.5 * (low + high);
    }
    100.0 * (1.0 - left)
}

/// The solution of three linear equations by Cramer's rule.
fn solve(a: [[f64; 3]; 3], b: [f64; 3]) -> [f64; 3] {
    let det = |m: [[f64; 3]; 3]| {
        m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
            - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
            + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
    };
    std::array::from_fn(|i| {
        let mut m = a;
        for (row, right) in m.iter_mut().zip(b) {
            row[i] = right;
        }
        det(m) / det(a)
    })
}

/// Gauss and Newton's steps, each halved until the sum of squares falls.
fn fit(runs: &[Run], start: [f64; 3], model: impl Fn([f64; 3], &Run) -> f64) -> [f64; 3] {
    let misses = |p: [f64; 3]| -> Vec<f64> {
        runs.iter()
            .map(|run| model(p, run) - run.conversion)
            .collect()
    };
    let squares = |r: &[f64]| r.iter().map(|v| v * v).sum::<f64>();
    let mut p = start;
    for _ in 0..200 {
        let r = misses(p);
        let slopes: [Vec<f64>; 3] = std::array::from_fn(|i| {
            let step = 1e-5 * p[i].abs().max(0.1);
            let side = |sign: f64| {
                let mut q = p;
                q[i] += sign * step;
                misses(q)
            };
            side(1.0)
                .iter()
                .zip(side(-1.0))
                .map(|(up, down)| (up - down) / (2.0 * step))
                .collect()
        });
        let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f64>();
        let normal = std::array::from_fn(|i| std::array::from_fn(|j| dot(&slopes[i], &slopes[j])));
        let step = solve(normal, std::array::from_fn(|i| dot(&slopes[i], &r)));
        let mut share = 1.0;
        let next = loop {
            let q: [f64; 3] = std::array::from_fn(|i| p[i] - share * step[i]);
            if squares(&misses(q)) <= squares(&r) {
                break q;
            }
            share *= 0.5;
            if share < 1e-9 {
                return p;
            }
        };
        let moved = (0..3).all(|i| (next[i] - p[i]).abs() < 1e-9 * p[i].abs().max(0.1));
        p = next;
        if moved {
            return p;
        }
    }
    panic!("the fit does not settle");
}

fn on_line([start, per_hour, per_c]: [f64; 3], run: &Run) -> f64 {
    start + per_hour * run.per_hour + per_c * run.mean_c
}

fn rms(values: impl Iterator<Item = f64>) -> f64 {
    let (n, sum) = values.fold((0.0, 0.0), |(n, sum), v| (n + 1.0, sum + v * v));
    (sum / n).sqrt()
}

/// What the second calculation says: both sets of constants, then the law and the line for each run.
fn second() -> (Vec<[f64; 3]>, BTreeMap<&'static str, [f64; 2]>) {
    let text = include_str!("../../../tests/fixtures/plant/hydrocracker_runs_reference.tsv");
    let (mut constants, mut foretold) = (Vec::new(), BTreeMap::new());
    for cells in table(text) {
        let [a, b, c] = ["first", "second", "third"].map(|name| cells[name].parse().unwrap());
        if cells["kind"] == "constant" {
            constants.push([a, b, c]);
        } else {
            foretold.insert(cells["name"], [a, b]);
        }
    }
    (constants, foretold)
}

#[test]
fn the_runs_stand_as_the_rule_takes_them() {
    let runs = runs();
    let [old, new] = years();
    assert_eq!((runs.len(), old.len(), new.len()), (85, 39, 28));
    assert_eq!((old[0].date, old[38].date), ("2022-04-11", "2022-11-28"));
    assert_eq!((new[0].date, new[27].date), ("2023-01-03", "2023-08-11"));
    for run in old.iter().chain(&new) {
        let mean = (run.beds_k[0] + run.beds_k[1]) / 2.0 - 273.15;
        assert!((mean - run.mean_c).abs() < 1e-9, "{run:?}");
    }
    // Both papers print 13 of the runs, with conversions within half a point. That leaves 69 dated runs.
    let (first, other): (Vec<&Run>, Vec<&Run>) = runs.iter().partition(|r| r.name.starts_with('A'));
    let mut both = 0;
    for (a, b) in first.iter().flat_map(|a| other.iter().map(move |b| (a, b))) {
        if a.date == b.date {
            assert!((a.conversion - b.conversion).abs() < 0.51 && a.mean_c == b.mean_c);
            both += 1;
        }
    }
    let dated = runs.iter().filter(|r| r.date != "-").count();
    assert_eq!((both, dated - both), (13, 69));
    // What lies outside of everything that sets the constants: five runs that are cooler, and 17 whose oil stays longer, 12 of them warm.
    let least = |value: fn(&Run) -> f64| old.iter().map(value).fold(f64::MAX, f64::min);
    let (coldest, slowest) = (least(|r| r.mean_c), least(|r| r.per_hour));
    let cool = new.iter().filter(|r| r.mean_c < coldest).count();
    let slow = new.iter().filter(|r| r.per_hour < slowest);
    let warm = slow.clone().filter(|r| r.mean_c >= coldest).count();
    assert_eq!((coldest, slowest), (414.5, 0.139));
    assert_eq!((cool, slow.count(), warm), (5, 17, 12));
}

#[test]
fn two_calculations_give_the_same_law() {
    let [old, _] = years();
    let (constants, foretold) = second();
    let ours = fit(&old, [-1.0, 150.0, 1.2], law);
    let line = fit(&old, [0.0, 0.0, 0.0], on_line);
    println!("law {ours:.4?}, line {line:.4?}");
    // The three constants run along with one another, so the conversions are the sharper comparison.
    for i in 0..3 {
        assert!((ours[i] / constants[0][i] - 1.0).abs() < 1e-3, "{ours:?}");
        assert!((line[i] / constants[1][i] - 1.0).abs() < 1e-5, "{line:?}");
    }
    let mut compared = 0;
    for run in runs() {
        if let Some([a, b]) = foretold.get(run.name) {
            assert!((law(ours, &run) - a).abs() < 1e-3, "{run:?}");
            assert!((on_line(line, &run) - b).abs() < 1e-3, "{run:?}");
            compared += 1;
        }
    }
    assert_eq!(compared, 70);
}

#[test]
fn the_line_is_better_over_the_year_and_the_law_at_the_step() {
    let [old, new] = years();
    let (_, foretold) = second();
    let ours = fit(&old, [-1.0, 150.0, 1.2], law);
    let line = fit(&old, [0.0, 0.0, 0.0], on_line);
    let copy = old[38].conversion;
    let mut misses = [const { Vec::new() }; 3];
    for run in &new {
        let made = [law(ours, run), on_line(line, run), copy];
        println!(
            "number {} conversion {:.1} {:.2} {:.2} {:.2}",
            run.name, run.conversion, made[0], made[1], foretold[run.name][0]
        );
        for (list, foretold) in misses.iter_mut().zip(made) {
            list.push(foretold - run.conversion);
        }
    }
    // Part 3 of the rule: the typical miss over the whole year.
    let year = misses.clone().map(|list| rms(list.into_iter()));
    println!("verdict year {:.2} {:.2} {:.2}", year[0], year[1], year[2]);
    // Part 4: the mean of the five runs at 405 °C, 9.5 K below anything that set the constants.
    let step = misses.map(|list| {
        let cold = list.iter().zip(&new).filter(|(_, run)| run.mean_c < 410.0);
        cold.map(|(miss, _)| miss).sum::<f64>() / 5.0
    });
    println!("verdict step {:.2} {:.2} {:.2}", step[0], step[1], step[2]);
    assert!(year[0] < year[2] && year[0] > year[1], "{year:?}");
    assert!(step[0].abs() < 3.0, "{step:?}");
    assert!(step[0].abs() < step[1].abs() && step[0].abs() < step[2].abs());
}
