//! A drawing of a refinery as a network of lines between boxes, and what the numbers printed on it leave open (RC-33.29).
//!
//! A line carries at least nothing. A printed number holds within its rounding. Each box gives what it takes, except for a misfit: mass that comes
//! from nowhere, or mass that vanishes. A tonne of misfit costs one. The search is the textbook one for the cheapest flow: as long as some loop
//! of lines saves misfit, flow goes around it. How far one line can move at the smallest misfit is a search for the greatest flow around it.
//!
//! **The search is not trusted.** Each answer comes with a price for every box. `forl_opt::check` takes the numbers and the prices, does the sums in
//! exact fractions, and says whether they prove that no better answer exists.
//!
//! numbers: published (tests/fixtures/plant/taranto_2005_lines.tsv and figures.tsv)

use super::plant;
use forl_opt::check::{Certificate, check};
use forl_plan::{Digest32, Problem, Q, Row, Sense, Variable};
use std::collections::{BTreeSet, VecDeque};

const LINES: &str = include_str!("../../../../tests/fixtures/plant/taranto_2005_lines.tsv");
/// Flows count half tonnes in whole numbers. The finest number on the drawing is one of whole tonnes, and it holds within a half.
pub const PER_KT: i64 = 2_000;
/// A line whose least and greatest flow lie no further apart than half a kiloton follows from the others.
pub const FOLLOWS: i64 = PER_KT / 2;
/// Stands for everything that is not in the drawing: sellers, buyers, burners.
const OUTSIDE: usize = 0;

/// The refinery's drawing for 2005, and the one that it made for its full capacity.
pub const YEAR: &str = "refinery/taranto-2005";
pub const PLAN: &str = "refinery/taranto-plan";

/// The drawing contradicts itself about the tar that the cracker takes back: is it in the thermal tar that it prints, or on top of it?
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Recycle {
    OnTop,
    Inside,
}

impl Recycle {
    pub fn name(self) -> &'static str {
        match self {
            Self::OnTop => "on_top",
            Self::Inside => "inside",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Line {
    pub name: String,
    /// Where it leaves and where it enters, as the drawing's file calls them.
    pub ends: [String; 2],
    /// The row of `figures.tsv`, and its number with half of its last digit, in half tonnes.
    pub printed: Option<(String, i64, i64)>,
    /// Whether the line is a misfit, which costs one for each half tonne.
    pub misfit: bool,
    from: usize,
    to: usize,
    least: i64,
    most: Option<i64>,
}

#[derive(Clone, Debug)]
pub struct Site {
    pub lines: Vec<Line>,
    /// The first one is the outside.
    boxes: Vec<String>,
}

/// The least and the greatest flow of a line at the smallest misfit.
pub type Range = (i64, i64);

/// All that is known about a drawing.
#[derive(Clone, Debug)]
pub struct Closed {
    /// Half tonnes that come from nowhere or vanish.
    pub misfit: i64,
    pub ranges: Vec<Range>,
    /// A balanced network that stands well inside all ranges: the sum of all that the searches found, and their number.
    pub sum: Vec<i64>,
    pub found: i64,
}

/// `1295,4` is 1295.4 kt within 0.05, `527` holds within 0.5, and `78.232` is a number of whole tonnes.
fn half_tonnes(printed: &str) -> (i64, i64) {
    let (whole, part) = printed.split_once([',', '.']).unwrap_or((printed, ""));
    let digit = PER_KT / 10_i64.pow(part.len() as u32);
    let value: i64 = format!("{whole}{part}").parse().expect("a printed flow");
    (value * digit, digit / 2)
}

/// One step of a loop: a line, and whether the flow in it grows.
type Step = (usize, bool);

impl Site {
    pub fn new(case: &str, recycle: Recycle) -> Self {
        let figures = plant::figures();
        let rows = LINES.lines().skip(1).map(|row| {
            let cells: Vec<_> = row.split('\t').collect();
            <[&str; 5]>::try_from(cells).expect("a line with five columns")
        });
        let rows: Vec<_> = rows
            .filter(|row| ["both", recycle.name()].contains(&row[4]))
            .collect();
        // The burners of a unit lie outside, as a buyer does.
        let ends = rows.iter().flat_map(|row| [row[1], row[2]]);
        let inside: BTreeSet<_> = ends
            .filter(|end| *end != "-" && !end.contains('/'))
            .collect();
        let mut site = Self {
            lines: vec![],
            boxes: ["-"].into_iter().chain(inside).map(String::from).collect(),
        };
        for [name, from, to, figure, _] in rows {
            let printed = (figure != "-").then(|| {
                let row = figures
                    .iter()
                    .find(|f| f.case == case && f.quantity == figure)
                    .unwrap_or_else(|| panic!("{case} {figure} is not in the table"));
                let (value, half) = half_tonnes(row.printed);
                (format!("{case}/{figure}"), value, half)
            });
            let line = Line {
                name: name.into(),
                ends: [from.into(), to.into()],
                misfit: false,
                from: site.place(from),
                to: site.place(to),
                least: printed.as_ref().map_or(0, |p| (p.1 - p.2).max(0)),
                most: printed.as_ref().map(|p| p.1 + p.2),
                printed,
            };
            site.lines.push(line);
        }
        for to_box in [true, false] {
            for place in 1..site.boxes.len() {
                let name = &site.boxes[place];
                let (from, to) = if to_box {
                    (OUTSIDE, place)
                } else {
                    (place, OUTSIDE)
                };
                let (what, ends) = if to_box {
                    ("from_nowhere", ["?".into(), name.clone()])
                } else {
                    ("vanishes", [name.clone(), "?".into()])
                };
                let line = Line {
                    name: format!("{what}.{name}"),
                    ends,
                    printed: None,
                    misfit: true,
                    from,
                    to,
                    least: 0,
                    most: None,
                };
                site.lines.push(line);
            }
        }
        site
    }

    /// The number of a box, or that of the outside.
    fn place(&self, name: &str) -> usize {
        self.boxes.iter().position(|b| b == name).unwrap_or(OUTSIDE)
    }

    pub fn boxes(&self) -> &[String] {
        &self.boxes[1..]
    }

    /// The same drawing with nothing printed on one of its lines.
    pub fn without(&self, line: usize) -> Self {
        let mut other = self.clone();
        (other.lines[line].least, other.lines[line].most) = (0, None);
        other
    }

    fn room(&self, flows: &[i64], (line, grows): Step) -> Option<i64> {
        let Line { least, most, .. } = self.lines[line];
        if grows {
            most.map(|most| most - flows[line])
        } else {
            Some(flows[line] - least)
        }
    }

    fn push(&self, flows: &mut [i64], steps: &[Step]) {
        let amount = steps.iter().filter_map(|&s| self.room(flows, s)).min();
        let amount = amount.expect("a loop that some line bounds");
        for &(line, grows) in steps {
            flows[line] += if grows { amount } else { -amount };
        }
    }

    /// Where a step comes from and where it leads.
    fn ends(&self, (line, grows): Step) -> (usize, usize) {
        let Line { from, to, .. } = self.lines[line];
        if grows { (from, to) } else { (to, from) }
    }

    fn steps(&self) -> impl Iterator<Item = Step> + '_ {
        (0..self.lines.len()).flat_map(|line| [(line, true), (line, false)])
    }

    /// Flows with the smallest misfit, and a price for each box.
    fn cheapest(&self) -> (Vec<i64>, Vec<i64>) {
        let mut flows: Vec<_> = self.lines.iter().map(|line| line.least).collect();
        for place in 1..self.boxes.len() {
            let sum = |end: fn(&Line) -> usize| -> i64 {
                let mine = self
                    .lines
                    .iter()
                    .zip(&flows)
                    .filter(|(l, _)| end(l) == place);
                mine.map(|(_, flow)| flow).sum()
            };
            let gap = sum(|l| l.from) - sum(|l| l.to);
            let nowhere = self.lines.len() - 2 * (self.boxes.len() - 1) + place - 1;
            let vanishes = nowhere + self.boxes.len() - 1;
            flows[if gap > 0 { nowhere } else { vanishes }] += gap.abs();
        }
        loop {
            let mut price = vec![0; self.boxes.len()];
            let mut by: Vec<Option<Step>> = vec![None; self.boxes.len()];
            let mut last = None;
            for _ in 0..self.boxes.len() {
                last = None;
                for step in self.steps() {
                    let (a, b) = self.ends(step);
                    let cost = i64::from(self.lines[step.0].misfit) * if step.1 { 1 } else { -1 };
                    if self.room(&flows, step) != Some(0) && price[a] + cost < price[b] {
                        price[b] = price[a] + cost;
                        by[b] = Some(step);
                        last = Some(b);
                    }
                }
                if last.is_none() {
                    break;
                }
            }
            // A price that still falls after so many rounds stands on a loop that saves misfit.
            let Some(mut place) = last else {
                return (flows, price);
            };
            let back = |place: usize| self.ends(by[place].expect("a step")).0;
            for _ in 0..self.boxes.len() {
                place = back(place);
            }
            let mut steps = vec![];
            let mut at = place;
            loop {
                steps.push(by[at].expect("a step"));
                at = back(at);
                if at == place {
                    break;
                }
            }
            self.push(&mut flows, &steps);
        }
    }

    /// Flows in which one line carries as much as it can, or as little, and a price for each box.
    fn furthest(&self, line: usize, grows: bool, start: &[i64]) -> (Vec<i64>, Vec<i64>) {
        let mut flows = start.to_vec();
        let (goal, origin) = self.ends((line, grows));
        loop {
            if self.room(&flows, (line, grows)) == Some(0) {
                return (flows, vec![0; self.boxes.len()]);
            }
            let mut by: Vec<Option<Step>> = vec![None; self.boxes.len()];
            let mut seen = vec![false; self.boxes.len()];
            seen[origin] = true;
            let mut queue = VecDeque::from([origin]);
            while let Some(place) = queue.pop_front() {
                for step in self.steps() {
                    let (a, b) = self.ends(step);
                    if a == place
                        && !seen[b]
                        && step.0 != line
                        && self.room(&flows, step) != Some(0)
                    {
                        seen[b] = true;
                        by[b] = Some(step);
                        queue.push_back(b);
                    }
                }
            }
            if !seen[goal] {
                return (flows, seen.into_iter().map(i64::from).collect());
            }
            let mut steps = vec![(line, grows)];
            let mut at = goal;
            while at != origin {
                let step = by[at].expect("a step");
                steps.push(step);
                at = self.ends(step).0;
            }
            self.push(&mut flows, &steps);
        }
    }

    /// The proof, by FORL's checker, that these flows are the best for `profit`. Prices count from the outside's.
    fn proof(&self, profit: impl Fn(usize) -> i64, flows: &[i64], price: &[i64]) -> Certificate {
        let q = |n: i64| Q::integer(n.into());
        let variable = |(i, line): (usize, &Line)| Variable {
            name: line.name.clone(),
            lower: q(line.least),
            upper: line.most.map(q),
            profit: q(profit(i)),
        };
        let row = |(place, name): (usize, &String)| {
            let mut terms = vec![];
            for (i, line) in self.lines.iter().enumerate() {
                let sign = i64::from(line.to == place) - i64::from(line.from == place);
                if sign != 0 {
                    terms.push((i, q(sign)));
                }
            }
            Row {
                name: name.clone(),
                sense: Sense::Equal,
                terms,
                rhs: Q::ZERO,
            }
        };
        let problem = Problem::new(
            Digest32::of("forl.example.whole-site", LINES.as_bytes()),
            self.lines.iter().enumerate().map(variable).collect(),
            self.boxes.iter().enumerate().skip(1).map(row).collect(),
        )
        .expect("a well-formed problem");
        let primal: Vec<_> = flows.iter().map(|&n| q(n)).collect();
        let dual: Vec<_> = price[1..].iter().map(|&n| q(n - price[OUTSIDE])).collect();
        let certificate = check(&problem, &primal, &dual).expect("flows that balance");
        assert!(
            certificate.optimal(),
            "the prices prove no optimum: {:?}",
            certificate.gap()
        );
        certificate
    }

    /// The smallest misfit, flows that have it, and the same drawing with every line held where each flow with that misfit has it.
    fn least(&self) -> (i64, Vec<i64>, Self) {
        let (flows, price) = self.cheapest();
        let misfit = |i: usize| i64::from(self.lines[i].misfit);
        let price: Vec<_> = price.iter().map(|p| -p).collect();
        let certificate = self.proof(|i| -misfit(i), &flows, &price);
        let mut held = self.clone();
        for (line, reduced) in held.lines.iter_mut().zip(certificate.reduced_costs()) {
            if *reduced < Q::ZERO {
                line.most = Some(line.least);
            } else if *reduced > Q::ZERO {
                line.least = line.most.expect("a line that ends somewhere");
            }
        }
        let sum = (0..self.lines.len()).map(|i| misfit(i) * flows[i]).sum();
        (sum, flows, held)
    }

    /// How far a line can move in a drawing from `least`, and the flows at both ends.
    fn range(&self, line: usize, flows: &[i64]) -> [Vec<i64>; 2] {
        [false, true].map(|grows| {
            let (end, price) = self.furthest(line, grows, flows);
            let sign = if grows { 1 } else { -1 };
            self.proof(|i| if i == line { sign } else { 0 }, &end, &price);
            end
        })
    }

    pub fn close(&self) -> Closed {
        let (misfit, flows, held) = self.least();
        let mut sum = vec![0; self.lines.len()];
        let ranges = (0..self.lines.len())
            .map(|line| {
                let ends = held.range(line, &flows);
                for end in &ends {
                    sum.iter_mut().zip(end).for_each(|(s, n)| *s += n);
                }
                (ends[0][line], ends[1][line])
            })
            .collect();
        Closed {
            misfit,
            ranges,
            sum,
            found: 2 * self.lines.len() as i64,
        }
    }

    /// What the rest of the drawing says about one line.
    pub fn foretold(&self, line: usize) -> Range {
        let (_, flows, held) = self.without(line).least();
        let [least, most] = held.range(line, &flows);
        (least[line], most[line])
    }
}
