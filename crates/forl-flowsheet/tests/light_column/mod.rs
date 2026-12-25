//! What both tests of the light column share: a measured column from `figures.tsv`, the two rivals, the posted forecast and the score (RC-33.42).
#![allow(dead_code)]

use crate::plant;
use forl_flowsheet::light_column::{Condenser, Efficiency, Load, Settled, Trays, run};
use forl_flowsheet::network::hydrocarbons::{Hydrocarbons, Side};
use std::collections::HashMap;

pub const ZERO_C: f64 = 273.15;
/// The posted files have six decimals. The two calculations do not differ by more.
const SAME: f64 = 2e-6;
/// So little of a substance does not move a boiling point, but keeps it defined.
const TRACE: f64 = 1e-12;
pub const WAYS: [&str; 3] = ["column", "sharp_cut", "fenske"];

/// A column with its measurements.
pub struct Plant {
    pub case: &'static str,
    /// Its posted forecast.
    pub posted: &'static str,
    /// What the posted file calls the product at the top.
    pub top: &'static str,
    /// Products are compared by mass or by moles.
    pub by_mass: bool,
    /// Kilograms per second in the unit that the paper uses for flows.
    pub flow: f64,
    pub oils: Hydrocarbons,
    pub names: Vec<&'static str>,
    pub trays: Trays,
    pub feed_mol: Vec<f64>,
    pub feed_kg_s: f64,
    pub feed_k: f64,
    pub distillate_kg_s: f64,
    pub reflux_kg_s: f64,
    pub condenser: Condenser,
    /// Posted name, row from the top, and what was measured, °C.
    pub thermometers: Vec<(&'static str, usize, f64)>,
    pub printed: HashMap<&'static str, f64>,
}

/// One forecast: temperatures from the highest tray to the reboiler, and what each product holds, mol/s.
#[derive(Clone)]
pub struct Way {
    pub kelvin: Vec<f64>,
    pub overhead: Vec<f64>,
    pub bottoms: Vec<f64>,
}

/// Every number that a paper prints for a case.
pub fn printed(case: &str) -> HashMap<&'static str, f64> {
    let rows = plant::figures().into_iter().filter(|f| f.case == case);
    rows.map(|f| (f.quantity, f.value())).collect()
}

/// The substances of a feed with their numbers, in the order of the table of figures.
pub fn feed(case: &str) -> (Vec<&'static str>, Vec<f64>) {
    let of_case = plant::figures().into_iter().filter(|f| f.case == case);
    of_case
        .filter(|f| f.unit == "w%" || f.unit == "mol%")
        .filter_map(|f| Some((f.quantity.strip_prefix("feed_")?, f.value())))
        .unzip()
}

impl Plant {
    pub fn load(&self, feed_pa: Option<f64>) -> Load<'_> {
        Load {
            feed_kg_s: self.feed_kg_s,
            feed_shares: &self.feed_mol,
            feed_k: self.feed_k,
            feed_pa,
            distillate_kg_s: self.distillate_kg_s,
            reflux_kg_s: self.reflux_kg_s,
            condenser: self.condenser,
        }
    }

    pub fn run(&self, feed_pa: Option<f64>, efficiency: Efficiency) -> Settled {
        run(&self.oils, &self.trays, &self.load(feed_pa), efficiency).unwrap()
    }

    fn kg_s(&self, moles: &[f64]) -> f64 {
        let each = moles.iter().zip(self.oils.kg_mol());
        each.map(|(n, m)| n * m).sum()
    }

    /// Dew point of the overhead, bubble point of the bottoms, and an even rise between them.
    fn rival(&self, column: &Settled, overhead: Vec<f64>) -> Way {
        let every = column.distillate_mol_s.iter().zip(&column.bottoms_mol_s);
        let bottoms: Vec<f64> = every.zip(&overhead).map(|((d, b), o)| d + b - o).collect();
        let traced = |moles: &[f64]| moles.iter().map(|n| n + TRACE).collect::<Vec<_>>();
        let last = column.pascal.len() - 1;
        let (above, below) = (traced(&overhead), traced(&bottoms));
        let top = self.oils.condenses(column.pascal[0], &above).unwrap().0;
        let low = self.oils.boils(column.pascal[last], &below).unwrap().0;
        let rise = (low - top) / last as f64;
        Way {
            kelvin: (0..=last).map(|j| top + rise * j as f64).collect(),
            overhead,
            bottoms,
        }
    }

    /// The substances go overhead in the order of their boiling points until the distillate is full.
    pub fn sharp_cut(&self, column: &Settled) -> Way {
        let boils = |name: &&str| {
            let alone = Hydrocarbons::new(&[name]).unwrap();
            alone.boils(101_325.0, &[1.0]).unwrap().0
        };
        let mut order: Vec<_> = self.names.iter().map(boils).zip(0..).collect();
        order.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut overhead = vec![0.0; order.len()];
        let mut room = self.distillate_kg_s;
        for (_, i) in order {
            let kg_mol = self.oils.kg_mol()[i];
            let all: f64 = column.distillate_mol_s[i] + column.bottoms_mol_s[i];
            overhead[i] = all.min(room / kg_mol);
            room -= overhead[i] * kg_mol;
        }
        self.rival(column, overhead)
    }

    /// Endless reflux on as many equilibrium stages as the trays times the column's efficiency, plus the reboiler.
    pub fn fenske(&self, column: &Settled) -> Way {
        let every = column.distillate_mol_s.iter().zip(&column.bottoms_mol_s);
        let all: Vec<f64> = every.map(|(d, b)| d + b).collect();
        let last = column.pascal.len() - 1;
        let pascal = f64::midpoint(column.pascal[0], column.pascal[last]);
        let stages = column.part * last as f64 + 1.0;
        let mut kelvin = 370.0;
        for _ in 0..200 {
            let k = self.oils.ratios(kelvin, pascal, &all, &all).unwrap();
            let easiest = k.iter().copied().fold(0.0, f64::max);
            let overhead = |c: f64| -> Vec<f64> {
                let goes =
                    |(n, k): (&f64, &f64)| n / (1.0 + (-c - stages * (k / easiest).ln()).exp());
                all.iter().zip(&k).map(goes).collect()
            };
            let (mut low, mut high) = (-200.0, 200.0);
            for _ in 0..200 {
                let middle = f64::midpoint(low, high);
                if self.kg_s(&overhead(middle)) < self.distillate_kg_s {
                    low = middle;
                } else {
                    high = middle;
                }
            }
            let way = self.rival(column, overhead(high));
            let next = f64::midpoint(way.kelvin[0], way.kelvin[last]);
            if (next - kelvin).abs() < 1e-10 {
                return way;
            }
            kelvin = next;
        }
        panic!("Fenske did not settle");
    }

    /// The column and both rivals, in the order of [`WAYS`].
    pub fn ways(&self, column: &Settled) -> [Way; 3] {
        [way(column), self.sharp_cut(column), self.fenske(column)]
    }

    /// Parts in 100 of a product, by mass or by moles.
    pub fn percent(&self, moles: &[f64]) -> Vec<f64> {
        let weigh = |(n, kg): (&f64, &f64)| if self.by_mass { n * kg } else { *n };
        let each = moles.iter().zip(self.oils.kg_mol());
        let parts: Vec<f64> = each.map(weigh).collect();
        let all: f64 = parts.iter().sum();
        parts.iter().map(|part| 100.0 * part / all).collect()
    }

    /// A forecast in the names and units of the posted file.
    pub fn quantities(&self, way: &Way) -> Vec<(String, f64)> {
        let kelvin = self.thermometers.iter();
        let mut all: Vec<_> = kelvin
            .map(|(name, row, _)| ((*name).to_owned(), way.kelvin[*row] - ZERO_C))
            .collect();
        all.push(("bottoms".to_owned(), self.kg_s(&way.bottoms) / self.flow));
        for (product, moles) in [(self.top, &way.overhead), ("bottoms", &way.bottoms)] {
            let named = self.names.iter().zip(self.percent(moles));
            all.extend(named.map(|(name, v)| (format!("{product}_{name}"), v)));
        }
        all
    }

    /// Holds a forecast against the posted one, prints both, and returns the largest difference.
    pub fn same(&self, way: usize, quantities: &[(String, f64)]) -> f64 {
        let mut apart: f64 = 0.0;
        for (quantity, forl) in quantities {
            let rows = self
                .posted
                .lines()
                .map(|l| l.split('\t').collect::<Vec<_>>());
            let row = { rows }.find(|cells| cells[0] == quantity.as_str());
            let row = row.unwrap_or_else(|| panic!("{quantity} was not posted"));
            let posted: f64 = row[2 + way].parse().unwrap();
            let name = WAYS[way];
            println!("number {name} {quantity} {posted:.6} {forl:.6}");
            let off = (forl - posted).abs();
            // A flow in kg/h has more digits before the point than a temperature.
            assert!(
                off < SAME * posted.abs().max(1.0),
                "{name} {quantity}: {forl} and {posted}"
            );
            apart = apart.max(off);
        }
        apart
    }

    /// RMS miss of the temperatures in K, and what stands with the wrong substance in 100 parts of the top product and of the bottoms.
    pub fn score(&self, way: &Way) -> [f64; 3] {
        let misses = self.thermometers.iter();
        let misses = misses.map(|(_, row, there)| way.kelvin[*row] - ZERO_C - there);
        let squares: f64 = misses.map(|m| m * m).sum();
        [
            (squares / self.thermometers.len() as f64).sqrt(),
            self.misplaced(self.top, &way.overhead),
            self.misplaced("bottoms", &way.bottoms),
        ]
    }

    /// Half of the sum of the misses. A substance that the paper leaves out of a product counts as none.
    fn misplaced(&self, product: &str, moles: &[f64]) -> f64 {
        let named = self.names.iter().zip(self.percent(moles));
        let miss = |(name, v): (&&str, f64)| {
            let there = self.printed.get(format!("{product}_{name}").as_str());
            (v - there.unwrap_or(&0.0)).abs()
        };
        named.map(miss).sum::<f64>() / 2.0
    }

    /// What enters a stage with the liquid from above and the vapor from below, and what leaves it, for a quantity that every phase carries.
    fn stage(
        &self,
        column: &Settled,
        j: usize,
        reflux: f64,
        cold: f64,
        of: impl Fn(usize, Side) -> f64,
    ) -> [f64; 2] {
        let last = column.pascal.len() - 1;
        let above = match j {
            0 => reflux * cold,
            _ => column.liquid_mol_s[j - 1] * of(j - 1, Side::Liquid),
        };
        let below = if j < last {
            column.vapor_mol_s[j + 1] * of(j + 1, Side::Vapor)
        } else {
            0.0
        };
        let leaves = column.vapor_mol_s[j] * of(j, Side::Vapor)
            + column.liquid_mol_s[j] * of(j, Side::Liquid);
        [above + below, leaves]
    }

    /// Every substance and all heat that go into a stage come out again.
    pub fn nothing_is_lost(&self, column: &Settled) {
        let last = column.pascal.len() - 1;
        let feed_row = self.trays.count - self.trays.feed;
        let distillate: f64 = column.distillate_mol_s.iter().sum();
        let all = distillate + column.bottoms_mol_s.iter().sum::<f64>();
        let (reflux, overhead) = (column.reflux_mol_s, &column.overhead);
        assert!(
            (reflux * dot(&overhead.liquid_shares, self.oils.kg_mol()) / self.reflux_kg_s - 1.0)
                .abs()
                < 1e-9
        );
        let whole: f64 = self.feed_mol.iter().sum();
        let shares = |j: usize, side: Side| match side {
            Side::Liquid => &column.liquid[j],
            Side::Vapor => &column.vapor[j],
        };
        let j_mol = |j: usize, side: Side| {
            let phase = self
                .oils
                .phase(column.kelvin[j], column.pascal[j], shares(j, side), side);
            phase.unwrap().j_mol
        };
        let condenser_pa = self.trays.condenser_pa.unwrap_or(column.pascal[0]);
        let behind = |shares: &[f64], side| {
            let phase = self.oils.phase(overhead.kelvin, condenser_pa, shares, side);
            phase.unwrap().j_mol
        };
        let cold = behind(&overhead.liquid_shares, Side::Liquid);
        for j in 0..=last {
            let fed = if j == feed_row { all } else { 0.0 };
            for (i, name) in self.names.iter().enumerate() {
                let share = |j: usize, side: Side| shares(j, side)[i];
                let [comes, goes] = self.stage(column, j, reflux, overhead.liquid_shares[i], share);
                let comes = comes + fed * self.feed_mol[i] / whole;
                assert!(
                    (comes - goes).abs() < 1e-8 * all,
                    "{name} on stage {j}: {comes} and {goes} mol/s"
                );
            }
            let [comes, goes] = self.stage(column, j, reflux, cold, j_mol);
            let heated = if j == last { column.reboiler_w } else { 0.0 };
            let comes = comes + fed * column.feed.j_mol + heated;
            assert!(
                (comes - goes).abs() < 1e-8 * column.reboiler_w,
                "stage {j}: {comes} and {goes} W"
            );
        }
        // The condenser parts the overhead into vapor and liquid, and what is not reflux leaves.
        let up = column.vapor_mol_s[0];
        for (i, name) in self.names.iter().enumerate() {
            let parted = (1.0 - overhead.vapor) * overhead.liquid_shares[i]
                + overhead.vapor * overhead.vapor_shares[i];
            assert!(
                (parted - column.vapor[0][i]).abs() < 1e-9,
                "{name}: {parted}"
            );
            let leaves = up * column.vapor[0][i] - reflux * overhead.liquid_shares[i];
            assert!(
                (leaves - column.distillate_mol_s[i]).abs() < 1e-8 * all,
                "{name}: {leaves}"
            );
        }
        let mut left = (1.0 - overhead.vapor) * cold;
        if overhead.vapor > 0.0 {
            left += overhead.vapor * behind(&overhead.vapor_shares, Side::Vapor);
        }
        let cooled = up * (j_mol(0, Side::Vapor) - left);
        assert!((cooled / column.condenser_w - 1.0).abs() < 1e-8);
        let bottoms = column.bottoms_mol_s.iter().sum::<f64>() * j_mol(last, Side::Liquid);
        let goes = up * left - reflux * cold + bottoms + column.condenser_w;
        let comes = all * column.feed.j_mol + column.reboiler_w;
        assert!(
            (goes - comes).abs() < 1e-8 * column.reboiler_w,
            "{goes} and {comes} W"
        );
    }
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

pub fn way(column: &Settled) -> Way {
    Way {
        kelvin: column.kelvin.clone(),
        overhead: column.distillate_mol_s.clone(),
        bottoms: column.bottoms_mol_s.clone(),
    }
}

/// How far a settled column is from the one that its first solver found, in K and in shares, over the condenser, every tray and the reboiler.
///
/// That solver is gone since RC-33.67. It printed `light_column_rows.tsv` on its last day, from commit fdae0815, where these tests held it.
pub fn since_the_first_solver(case: &str, column: &Settled) -> [f64; 2] {
    let table = include_str!("../../../../tests/fixtures/plant/light_column_rows.tsv");
    let own = table.lines().filter_map(|line| line.strip_prefix(case));
    let own: Vec<Vec<&str>> = own.map(|rest| rest.split('\t').skip(1).collect()).collect();
    let over = &column.overhead;
    let kelvin = std::iter::once(&over.kelvin).chain(&column.kelvin);
    let liquid = std::iter::once(&over.liquid_shares).chain(&column.liquid);
    let vapor = std::iter::once(&over.vapor_shares).chain(&column.vapor);
    assert_eq!(own.len(), column.kelvin.len() + 1, "{case}");
    let mut most = [0.0_f64; 2];
    for ((cells, kelvin), (liquid, vapor)) in own.iter().zip(kelvin).zip(liquid.zip(vapor)) {
        most[0] = most[0].max((cells[1].parse::<f64>().unwrap() - kelvin).abs());
        for (cell, shares) in [(cells[2], liquid), (cells[3], vapor)] {
            let there: Vec<f64> = cell.split(' ').map(|x| x.parse().unwrap()).collect();
            assert_eq!(there.len(), shares.len());
            for (a, b) in there.iter().zip(shares) {
                most[1] = most[1].max((a - b).abs());
            }
        }
    }
    println!(
        "verdict first-solver {case}: {:.1e} K and {:.1e} in shares, allowed {SINCE:?}",
        most[0], most[1]
    );
    most
}

/// What the rule of RC-33.67 allows between the two solvers: K, and shares.
pub const SINCE: [f64; 2] = [1e-6, 1e-8];
