//! Is the drawing that a refinery made of its own year a closed network?
//!
//! It is not. The lines from outside bring 6,418.6 kt. Another 722.4 kt come from nowhere in some box, and 749.4 kt vanish in others.
//! `forl_opt::check` proves that no reading of the unprinted lines makes their sum smaller, and `scripts/plant/whole_site_reference.py` finds the same with
//! another solver. The rule stood on RC-33.29 before either ran. It allows this site level 1 at most, because nothing here is foretold. Lines
//! that begin with `number` go into the log of `scripts/e2e/rc_33_whole_site.sh`.
#[path = "../examples/whole_site.rs"]
mod site;

use site::fires::{CHIMNEYS, NORMAL, burned_in, tosco};
use site::network::{Closed, FOLLOWS, PER_KT, PLAN, Recycle, Site, YEAR};
use site::plant::{figures, plant};
use site::{SMALL, STEP_S, USERS, USES, flue_gas, known, outlet_speed, ranges, state};
use std::collections::{HashMap, HashSet};

const REFERENCE: &str = include_str!("../../../tests/fixtures/plant/whole_site_reference.tsv");

fn number(name: &str, value: f64) {
    println!("number\t{name}\t{value:.6}");
}

fn kt(half_tonnes: i64) -> f64 {
    half_tonnes as f64 / PER_KT as f64
}

fn year() -> (Site, Closed) {
    let site = Site::new(YEAR, Recycle::OnTop);
    let closed = site.close();
    (site, closed)
}

#[test]
fn another_solver_finds_the_same_misfits_and_ranges() {
    let ours = ranges();
    assert_eq!(ours.lines().count(), REFERENCE.lines().count());
    let mut largest: f64 = 0.0;
    for (a, b) in ours.lines().zip(REFERENCE.lines()).skip(1) {
        let [a, b] = [a, b].map(|row| row.split('\t').collect::<Vec<_>>());
        assert_eq!(a[..3], b[..3]);
        for i in [3, 4] {
            let [a, b] = [&a, &b].map(|row| row[i].parse::<f64>().expect("a flow"));
            largest = largest.max((a - b).abs());
        }
    }
    number("largest_difference_between_solvers", largest);
    assert!(largest < 2e-6, "{largest} kt");
}

#[test]
fn every_box_balances_exactly_and_every_printed_flow_holds() {
    let (site, closed) = year();
    let mut gaps: HashMap<&str, i64> = HashMap::new();
    for (line, sum) in site.lines.iter().zip(&closed.sum) {
        let [from, to] = &line.ends;
        *gaps.entry(from).or_default() -= sum;
        *gaps.entry(to).or_default() += sum;
    }
    for name in site.boxes() {
        assert_eq!(gaps[name.as_str()], 0, "{name}");
    }
    for ((line, sum), (least, most)) in site.lines.iter().zip(&closed.sum).zip(&closed.ranges) {
        assert!(least <= most, "{}", line.name);
        let inside = least * closed.found..=most * closed.found;
        assert!(inside.contains(sum), "{}", line.name);
        if let Some((_, value, half)) = line.printed {
            assert!(
                (least - value).abs() <= half && (most - value).abs() <= half,
                "{}",
                line.name
            );
        }
    }
    let kilotons = |mine: &dyn Fn(&site::network::Line) -> bool| -> f64 {
        let each = site.lines.iter().zip(&closed.sum);
        let sum: i64 = each
            .filter(|(line, _)| mine(line))
            .map(|(_, sum)| sum)
            .sum();
        kt(sum) / closed.found as f64
    };
    for (name, flow, expected) in [
        ("comes_in", kilotons(&|l| l.ends[0] == "-"), 6_418.6),
        ("from_nowhere", kilotons(&|l| l.ends[0] == "?"), 722.4),
        ("vanishes", kilotons(&|l| l.ends[1] == "?"), 749.4),
    ] {
        number(name, flow);
        assert!((flow - expected).abs() < 0.06, "{name}: {flow} kt");
    }
    let paid = site
        .lines
        .iter()
        .zip(&closed.sum)
        .filter(|(line, _)| line.misfit);
    assert_eq!(
        paid.map(|(_, sum)| sum).sum::<i64>(),
        closed.misfit * closed.found
    );
}

#[test]
fn the_recycle_comes_on_top_of_the_printed_tar() {
    let misfit = |case, recycle| kt(Site::new(case, recycle).close().misfit);
    for (case, name, on_top, inside) in [
        (YEAR, "2005", 1_471.8, 1_642.7),
        (PLAN, "plan", 1_606.734_5, 1_792.284_5),
    ] {
        let found = [misfit(case, Recycle::OnTop), misfit(case, Recycle::Inside)];
        number(&format!("least_misfit_{name}_on_top"), found[0]);
        number(&format!("least_misfit_{name}_inside"), found[1]);
        assert!(
            (found[0] - on_top).abs() < 1e-3 && (found[1] - inside).abs() < 1e-3,
            "{found:?}"
        );
    }
    // Without its printed number the recycle follows from the cracker's own balance.
    let site = Site::new(YEAR, Recycle::OnTop);
    let line = site
        .lines
        .iter()
        .position(|l| l.name == "cracker_recycle")
        .expect("a recycle");
    let (_, printed, half) = site.lines[line].printed.as_ref().expect("a printed flow");
    let (least, most) = site.foretold(line);
    number("recycle_without_its_number_least", kt(least));
    number("recycle_without_its_number_most", kt(most));
    assert!(least <= printed + half && printed - half <= most && most - least <= FOLLOWS);
}

/// The drawing for full capacity has its gaps where that of 2005 has them. It is the same year scaled up, so this is no second test.
#[test]
fn the_plan_has_the_same_gaps() {
    let gaps = |case| -> HashSet<String> {
        let site = Site::new(case, Recycle::OnTop);
        let ranges = site.close().ranges;
        let open = site
            .lines
            .iter()
            .zip(ranges)
            .filter(|(line, range)| line.misfit && range.1 > PER_KT);
        open.map(|(line, _)| line.name.clone()).collect()
    };
    let [year, plan] = [YEAR, PLAN].map(gaps);
    number("gaps_above_a_kiloton_2005", year.len() as f64);
    number("gaps_above_a_kiloton_plan", plan.len() as f64);
    let mut only: Vec<_> = year.symmetric_difference(&plan).collect();
    only.sort();
    assert_eq!(
        only,
        ["from_nowhere.lpg", "vanishes.claus", "vanishes.pool_sulfur"]
    );
}

#[test]
fn what_the_other_numbers_say_about_each_printed_one() {
    let site = Site::new(YEAR, Recycle::OnTop);
    let (mut back, mut range, mut close, mut far) = (0, 0, 0, vec![]);
    for (i, line) in site.lines.iter().enumerate() {
        let Some((_, value, half)) = line.printed else {
            continue;
        };
        let (least, most) = site.foretold(i);
        let off = (least - value).max(value - most).max(0);
        if off <= half && most - least <= FOLLOWS + 2 * half {
            back += 1;
        } else if off <= half {
            range += 1;
        } else if off <= FOLLOWS {
            close += 1;
        } else {
            far.push((off, &line.name));
        }
    }
    far.sort_unstable();
    for (off, name) in far.iter().rev() {
        println!("contradicted by {:.2} kt: {name}", kt(*off));
    }
    for (name, count) in [
        ("back", back),
        ("range", range),
        ("off_by_half_a_kiloton_at_most", close),
        ("contradicted", far.len()),
    ] {
        number(&format!("left_out_{name}"), count as f64);
    }
    assert_eq!([back, range, close + far.len()], [14, 61, 41]);
}

#[test]
fn what_the_units_use_adds_up_to_the_printed_totals() {
    for (quantity, _, _) in USES {
        let sum: f64 = USERS
            .iter()
            .map(|user| plant(YEAR, &format!("{user}_{quantity}")))
            .sum();
        let whole = 1e3 * plant(YEAR, &format!("all_{quantity}"));
        number(&format!("sum_of_{quantity}_over_the_total"), sum / whole);
        assert!(
            (sum / whole - 1.0).abs() < 1e-3,
            "{quantity}: {sum} and {whole}"
        );
    }
}

/// Both files of the refinery print chimneys. They disagree, and the three that burn only gas do not fit their fuel.
#[test]
fn what_the_chimneys_print() {
    for (name, units) in CHIMNEYS.into_iter().chain(SMALL) {
        let case = format!("refinery/taranto-chimney-{name}");
        let of = |what: &str| plant(&case, what);
        let project = |what: &str| plant(&format!("{case}-project"), what);
        let (dry, wet) = flue_gas(name, units);
        let speed = outlet_speed(name, wet);
        let wide = (4.0 * of("outlet_area") / std::f64::consts::PI).sqrt();
        let called_mean =
            project("flue_gas") / plant("refinery/taranto-2003", &format!("flue_gas_{name}"));
        for (what, value) in [
            ("water_percent", 100.0 * (1.0 - dry / wet)),
            ("outlet_speed", speed),
            ("diameter_over_the_other_file", wide / project("diameter")),
            ("called_mean_over_2003", called_mean),
        ] {
            number(&format!("{name}_{what}"), value);
        }
        assert!(
            (0.08..0.20).contains(&(1.0 - dry / wet)),
            "{name}: {dry} dry, {wet} wet"
        );
        assert!((1.0..20.0).contains(&speed), "{name}: {speed} m/s");
    }
    for (name, units) in SMALL {
        let [_, gas] = tosco(&[1, 2]);
        let by_fuel = burned_in(units, "fuel_gas") * gas.flue().dry() * NORMAL / STEP_S;
        number(
            &format!("{name}_printed_gas_over_that_of_its_fuel"),
            flue_gas(name, units).0 / by_fuel,
        );
    }
}

#[test]
fn the_state_file_is_complete() {
    let text = state();
    let (site, closed) = year();
    let head = |key: &str| -> Vec<Vec<&str>> {
        let start = format!("# {key}\t");
        let mine = text
            .lines()
            .filter_map(|line| line.strip_prefix(start.as_str()));
        mine.map(|line| line.split('\t').collect()).collect()
    };
    let (lines, kinds) = (head("connect"), head("known"));
    assert_eq!(lines.len(), kinds.len());
    let mut count: HashMap<&str, usize> = HashMap::new();
    for (line, kind) in lines.iter().zip(&kinds) {
        assert_eq!(line[0], kind[0]);
        let i = site
            .lines
            .iter()
            .position(|l| l.name == line[0])
            .expect("a line");
        assert_eq!(kind[1], known(&site, &closed, i));
        *count.entry(kind[1]).or_default() += 1;
    }
    for kind in ["printed", "follows", "range", "unexplained"] {
        number(&format!("lines_{kind}"), count[kind] as f64);
    }
    let known: HashSet<_> = figures()
        .iter()
        .map(|f| format!("figure:{}/{}", f.case, f.quantity))
        .collect();
    let mut seen = HashSet::new();
    let rows = text
        .lines()
        .skip_while(|line| line.starts_with('#'))
        .skip(1);
    for row in rows {
        let [time, object, quantity, value, _, level, source] =
            row.split('\t').collect::<Vec<_>>()[..]
        else {
            panic!("{row}");
        };
        assert!(seen.insert((object, quantity)), "{row}");
        assert!(time == "0" && value.parse::<f64>().expect("a number").is_finite());
        if level == "printed" {
            assert!(known.contains(source), "{row}");
        } else {
            assert!(level == "1" && source.starts_with("model:"), "{row}");
        }
    }
    number("rows", seen.len() as f64);
}
