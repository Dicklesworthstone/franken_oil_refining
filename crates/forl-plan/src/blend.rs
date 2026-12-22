//! Multiperiod product sales from segregated component stocks (§20.6, §26.2).
//!
//! Quantities share one mass unit. Each stock has fixed linear mass-weighted
//! properties, for example sulfur and nitrogen in ppm by mass. A sale is a
//! direct blend for one channel and destination. No blended stream is split
//! back into its constituents. Nonlinear lab properties, receipt compatibility
//! and authority to release shipments belong outside this formulation.

use crate::{
    Arithmetic, Digest32, Encoder, ModelError, Problem, Q, Row, Sense, Variable, encode_q,
};
use std::collections::BTreeSet;

#[derive(Clone, Debug)]
pub struct Blend {
    /// Site, basis, input lots and planning horizon.
    pub context: Digest32,
    pub qualities: Vec<String>,
    pub components: Vec<Component>,
    pub periods: Vec<Period>,
}

#[derive(Clone, Debug)]
pub struct Component {
    pub name: String,
    /// In the order of Blend::qualities. Use a new stock for a new assay.
    pub quality: Vec<Q>,
    pub opening: Q,
    pub capacity: Q,
    /// Reachable continuation outlets ordered by decreasing marginal value.
    /// No outlet means all of this stock must be used by horizon close.
    pub terminal: Vec<Outlet>,
}

#[derive(Clone, Copy, Debug)]
pub struct Outlet {
    pub capacity: Q,
    /// Net value per unit, negative for a costly disposition.
    pub netback: Q,
}

#[derive(Clone, Debug)]
pub struct Period {
    /// Identifies the forward strip, spec and program editions used here.
    pub edition: Digest32,
    /// Mandatory arrivals, by component, before the period's withdrawals.
    pub receipts: Vec<Q>,
    /// Nonnegative cost per unit of closing stock, by component.
    pub holding_cost: Vec<Q>,
    pub channels: Vec<Channel>,
}

#[derive(Clone, Debug)]
pub struct Channel {
    pub name: String,
    pub minimum: Q,
    pub capacity: Q,
    /// Window-specific (29.1) netback per mass unit, supplied upstream.
    pub netback: Q,
    pub specs: Vec<Spec>,
}

#[derive(Clone, Copy, Debug)]
pub enum Spec {
    Any,
    Min(Q),
    Max(Q),
    Band { minimum: Q, maximum: Q },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BlendError {
    EmptyHorizon,
    InvalidName(&'static str),
    InvalidComponent(usize),
    InvalidOutlets(usize),
    InvalidPeriod(usize),
    InvalidChannel { period: usize, channel: usize },
    ShortWitness,
    InvalidIndex,
    Arithmetic(Arithmetic),
    Model(ModelError),
}

impl From<Arithmetic> for BlendError {
    fn from(value: Arithmetic) -> Self {
        Self::Arithmetic(value)
    }
}

#[derive(Clone, Debug)]
pub struct Allocation {
    pub problem: Problem,
    pub periods: Vec<PeriodIndex>,
    /// Column indices by component and outlet.
    pub terminal: Vec<Vec<usize>>,
    quality: Vec<Vec<Q>>,
}

#[derive(Clone, Debug, Default)]
pub struct PeriodIndex {
    /// Closing inventory columns by component.
    pub stock: Vec<usize>,
    /// Sale columns by channel.
    pub sales: Vec<usize>,
    /// Blend draw columns by channel and component.
    pub flows: Vec<Vec<usize>>,
    /// Rows by component, closing + draws − previous closing = receipts.
    pub balance: Vec<usize>,
    /// Rows by component, previous closing ≤ capacity − receipts.
    pub peak: Vec<usize>,
}

fn distinct<'a>(
    axis: &'static str,
    names: impl Iterator<Item = &'a str>,
) -> Result<(), BlendError> {
    let mut unique = BTreeSet::new();
    for name in names {
        if name.is_empty()
            || name.trim() != name
            || name.chars().any(char::is_control)
            || !unique.insert(name)
        {
            return Err(BlendError::InvalidName(axis));
        }
    }
    Ok(())
}

fn add_column(columns: &mut Vec<Variable>, name: String, lower: Q, upper: Q, profit: Q) -> usize {
    let index = columns.len();
    columns.push(Variable {
        name,
        lower,
        upper: Some(upper),
        profit,
    });
    index
}

impl Blend {
    /// Build a single LP over the whole horizon. Opening stock and receipts
    /// are fixed. A peak reached *before* shipment cannot be repaired by a
    /// simultaneous sale. Empty channel lists allow storage-only periods.
    pub fn compile(&self) -> Result<Allocation, BlendError> {
        let count = self.components.len();
        if count == 0 || self.periods.is_empty() {
            return Err(BlendError::EmptyHorizon);
        }
        distinct("quality", self.qualities.iter().map(String::as_str))?;
        distinct("component", self.components.iter().map(|c| c.name.as_str()))?;
        // Preserve even inputs that cancel algebraically, such as opening
        // and receipt quantities or a common shift in assay and spec.
        let mut key = Encoder::new();
        key.field(self.context.as_bytes());
        key.field(&(self.qualities.len() as u64).to_le_bytes());
        for label in &self.qualities {
            key.field(label.as_bytes());
        }
        key.field(&(count as u64).to_le_bytes());
        for (i, c) in self.components.iter().enumerate() {
            if c.quality.len() != self.qualities.len()
                || c.opening < Q::ZERO
                || c.capacity < Q::ZERO
            {
                return Err(BlendError::InvalidComponent(i));
            }
            if c.terminal.iter().any(|v| v.capacity < Q::ZERO)
                || c.terminal.windows(2).any(|w| w[0].netback < w[1].netback)
            {
                return Err(BlendError::InvalidOutlets(i));
            }
            key.field(c.name.as_bytes());
            encode_q(&mut key, c.opening);
            for &q in &c.quality {
                encode_q(&mut key, q);
            }
        }
        let mut variables = Vec::new();
        let mut rows = Vec::new();
        let mut periods: Vec<PeriodIndex> = Vec::new();
        let minus = Q::integer(-1);
        for (t, p) in self.periods.iter().enumerate() {
            if p.receipts.len() != count
                || p.holding_cost.len() != count
                || p.receipts
                    .iter()
                    .chain(&p.holding_cost)
                    .any(|&x| x < Q::ZERO)
            {
                return Err(BlendError::InvalidPeriod(t));
            }
            distinct("channel", p.channels.iter().map(|h| h.name.as_str()))?;
            key.field(p.edition.as_bytes());
            key.field(&(p.channels.len() as u64).to_le_bytes());
            let mut index = PeriodIndex::default();
            for (i, c) in self.components.iter().enumerate() {
                let stock = add_column(
                    &mut variables,
                    format!("stock.{t}.{i}"),
                    Q::ZERO,
                    c.capacity,
                    p.holding_cost[i].neg()?,
                );
                index.stock.push(stock);
                let (opening, available) = match periods.last() {
                    None => (None, c.opening.add(p.receipts[i])?),
                    Some(previous) => (Some(previous.stock[i]), p.receipts[i]),
                };
                index.peak.push(rows.len());
                rows.push(Row {
                    name: format!("peak.{t}.{i}"),
                    sense: Sense::AtMost,
                    terms: opening.map(|j| (j, Q::ONE)).into_iter().collect(),
                    rhs: c.capacity.sub(available)?,
                });
                let mut terms = vec![(stock, Q::ONE)];
                if let Some(previous) = opening {
                    terms.push((previous, minus));
                }
                index.balance.push(rows.len());
                rows.push(Row {
                    name: format!("balance.{t}.{i}"),
                    sense: Sense::Equal,
                    terms,
                    rhs: available,
                });
            }
            for (h, channel) in p.channels.iter().enumerate() {
                if channel.minimum < Q::ZERO
                    || channel.minimum > channel.capacity
                    || channel.specs.len() != self.qualities.len()
                {
                    return Err(BlendError::InvalidChannel {
                        period: t,
                        channel: h,
                    });
                }
                key.field(channel.name.as_bytes());
                let sale = add_column(
                    &mut variables,
                    format!("sale.{t}.{h}"),
                    channel.minimum,
                    channel.capacity,
                    channel.netback,
                );
                index.sales.push(sale);
                let mut flows = Vec::with_capacity(count);
                let mut terms = vec![(sale, minus)];
                for (i, c) in self.components.iter().enumerate() {
                    let flow = add_column(
                        &mut variables,
                        format!("draw.{t}.{h}.{i}"),
                        Q::ZERO,
                        channel.capacity.min(c.capacity),
                        Q::ZERO,
                    );
                    rows[index.balance[i]].terms.push((flow, Q::ONE));
                    terms.push((flow, Q::ONE));
                    flows.push(flow);
                }
                rows.push(Row {
                    name: format!("blend.{t}.{h}"),
                    sense: Sense::Equal,
                    terms,
                    rhs: Q::ZERO,
                });
                for (k, &spec) in channel.specs.iter().enumerate() {
                    let (low, high) = match spec {
                        Spec::Any => (None, None),
                        Spec::Min(q) => (Some(q), None),
                        Spec::Max(q) => (None, Some(q)),
                        Spec::Band { minimum, maximum } if minimum <= maximum => {
                            (Some(minimum), Some(maximum))
                        }
                        Spec::Band { .. } => {
                            return Err(BlendError::InvalidChannel {
                                period: t,
                                channel: h,
                            });
                        }
                    };
                    // Multiply through by the nonnegative sale quantity.
                    // A zero shipment has no fictitious quality measurement.
                    for (is_min, limit) in [(true, low), (false, high)] {
                        let Some(q) = limit else { continue };
                        let side = if is_min { "min" } else { "max" };
                        let mut terms = Vec::with_capacity(count);
                        for (&j, c) in flows.iter().zip(&self.components) {
                            let d = if is_min {
                                q.sub(c.quality[k])?
                            } else {
                                c.quality[k].sub(q)?
                            };
                            if d != Q::ZERO {
                                terms.push((j, d));
                            }
                        }
                        rows.push(Row {
                            name: format!("spec.{t}.{h}.{k}.{side}"),
                            sense: Sense::AtMost,
                            terms,
                            rhs: Q::ZERO,
                        });
                    }
                }
                index.flows.push(flows);
            }
            periods.push(index);
        }

        // Equalities, including for an empty set of outlets, forbid an
        // unpriced disappearance of stock. Profitable tiers run out and
        // negative tiers remain costly even at the end of the horizon.
        let last = periods.last().ok_or(BlendError::EmptyHorizon)?;
        let mut terminal = Vec::with_capacity(count);
        for (i, c) in self.components.iter().enumerate() {
            let mut terms = vec![(last.stock[i], minus)];
            let mut outlets = Vec::new();
            for (k, tier) in c.terminal.iter().enumerate() {
                let j = add_column(
                    &mut variables,
                    format!("outlet.{i}.{k}"),
                    Q::ZERO,
                    tier.capacity,
                    tier.netback,
                );
                terms.push((j, Q::ONE));
                outlets.push(j);
            }
            rows.push(Row {
                name: format!("terminal.{i}"),
                sense: Sense::Equal,
                terms,
                rhs: Q::ZERO,
            });
            terminal.push(outlets);
        }
        let context = Digest32::of("forl.plan.segregated-blend.v1", &key.into_bytes());
        let problem = Problem::new(context, variables, rows).map_err(BlendError::Model)?;
        let quality = self.components.iter().map(|c| c.quality.clone()).collect();
        Ok(Allocation {
            problem,
            periods,
            terminal,
            quality,
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Sale {
    pub amount: Q,
    /// None for a zero-volume shipment.
    pub quality: Option<Vec<Q>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Summary {
    /// One entry per period and channel, in original order.
    pub sales: Vec<Vec<Sale>>,
    pub revenue: Q,
    pub holding_cost: Q,
    pub terminal_value: Q,
    pub contribution: Q,
}

impl Allocation {
    /// Read the blend portion of an independently checked primal. Extra
    /// operating columns may follow. Their costs belong to their own account.
    /// This projection alone cannot establish feasibility or release quality.
    pub fn summarize(&self, primal: &[Q]) -> Result<Summary, BlendError> {
        let variables = self.problem.variables();
        if primal.len() < variables.len() {
            return Err(BlendError::ShortWitness);
        }
        let primal = &primal[..variables.len()];
        let read = |j: usize| primal.get(j).copied().ok_or(BlendError::InvalidIndex);
        let mut revenue = Q::ZERO;
        let mut holding_cost = Q::ZERO;
        let mut terminal_value = Q::ZERO;
        let mut sales = Vec::new();
        for p in &self.periods {
            if p.sales.len() != p.flows.len() || p.stock.len() != self.quality.len() {
                return Err(BlendError::InvalidIndex);
            }
            let mut shipments = Vec::new();
            for &j in &p.stock {
                holding_cost = holding_cost.sub(read(j)?.mul(variables[j].profit)?)?;
            }
            for (&j, flows) in p.sales.iter().zip(&p.flows) {
                if flows.len() != self.quality.len() {
                    return Err(BlendError::InvalidIndex);
                }
                let amount = read(j)?;
                revenue = revenue.add(amount.mul(variables[j].profit)?)?;
                let quality = if amount == Q::ZERO {
                    None
                } else {
                    let mut values = vec![Q::ZERO; self.quality[0].len()];
                    for (&flow, assay) in flows.iter().zip(&self.quality) {
                        let mass = read(flow)?;
                        for (value, &q) in values.iter_mut().zip(assay) {
                            *value = value.add(mass.mul(q)?)?;
                        }
                    }
                    for value in &mut values {
                        *value = value.div(amount)?;
                    }
                    Some(values)
                };
                shipments.push(Sale { amount, quality });
            }
            sales.push(shipments);
        }
        for &j in self.terminal.iter().flatten() {
            terminal_value = terminal_value.add(read(j)?.mul(variables[j].profit)?)?;
        }
        let contribution = revenue.add(terminal_value)?.sub(holding_cost)?;
        Ok(Summary {
            sales,
            revenue,
            holding_cost,
            terminal_value,
            contribution,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn integer(value: i128) -> Q {
        Q::integer(value)
    }

    fn source(n: u8) -> Digest32 {
        Digest32::of("forl.plan.blend.fixture", &[n])
    }

    fn example() -> Blend {
        let lot = |name: &str, mass, sulfur, nitrogen| Component {
            name: name.into(),
            quality: vec![integer(sulfur), integer(nitrogen)],
            opening: integer(mass),
            capacity: integer(100),
            terminal: vec![],
        };
        let channel = |name: &str, price, specs| Channel {
            name: name.into(),
            minimum: Q::ZERO,
            capacity: integer(100),
            netback: integer(price),
            specs,
        };
        Blend {
            context: source(0),
            qualities: vec!["S-ppm".into(), "N-ppm".into()],
            components: vec![lot("A", 60, 10, 8), lot("B", 40, 60, 3)],
            periods: vec![Period {
                edition: source(1),
                receipts: vec![Q::ZERO; 2],
                holding_cost: vec![Q::ZERO; 2],
                channels: vec![
                    channel(
                        "domestic",
                        12,
                        vec![Spec::Max(integer(20)), Spec::Max(integer(7))],
                    ),
                    channel("export", 8, vec![Spec::Max(integer(40)), Spec::Any]),
                    channel("distress", 1, vec![Spec::Any; 2]),
                ],
            }],
        }
    }

    fn residual(row: &Row, x: &[Q]) -> Q {
        let mut sum = Q::ZERO;
        for &(j, a) in &row.terms {
            sum = sum.add(a.mul(x[j]).unwrap()).unwrap();
        }
        sum.sub(row.rhs).unwrap()
    }

    #[test]
    fn two_exact_blends_and_a_fine_off_spec_transfer() {
        let plan = example().compile().unwrap();
        let p = &plan.periods[0];
        let mut x = vec![Q::ZERO; plan.problem.variables().len()];
        for (h, a, b) in [(0, 40, 10), (1, 20, 30)] {
            x[p.sales[h]] = integer(a + b);
            x[p.flows[h][0]] = integer(a);
            x[p.flows[h][1]] = integer(b);
        }
        for row in plan.problem.rows() {
            let r = residual(row, &x);
            match row.sense {
                Sense::Equal => assert_eq!(r, Q::ZERO),
                Sense::AtMost => assert!(r <= Q::ZERO),
            }
        }
        let report = plan.summarize(&x).unwrap();
        assert_eq!(report.contribution, integer(1000));
        assert_eq!(
            report.sales[0][0].quality,
            Some(vec![integer(20), integer(7)])
        );
        assert_eq!(
            report.sales[0][1].quality,
            Some(vec![integer(40), integer(5)])
        );
        assert_eq!(report.sales[0][2].quality, None);
        let grain = Q::new(1, 1_000_000).unwrap();
        for (h, a, b) in [(0, 0, 1), (1, 1, 0)] {
            x[p.flows[h][a]] = x[p.flows[h][a]].sub(grain).unwrap();
            x[p.flows[h][b]] = x[p.flows[h][b]].add(grain).unwrap();
        }
        let bad: Vec<_> = plan
            .problem
            .rows()
            .iter()
            .filter(|r| residual(r, &x) > Q::ZERO)
            .map(|r| r.name.as_str())
            .collect();
        assert_eq!(bad, ["spec.0.0.0.max"]);
    }

    #[test]
    fn a_draw_cannot_rescue_overfill_at_an_earlier_receipt() {
        let mut blend = example();
        let mut later = blend.periods[0].clone();
        blend.periods[0].channels.clear();
        blend.periods[0].holding_cost = vec![Q::ONE, integer(2)];
        later.edition = source(2);
        later.receipts = vec![integer(41), Q::ZERO];
        later.channels.remove(0);
        blend.periods.push(later);
        let plan = blend.compile().unwrap();
        let (a, b) = (&plan.periods[0], &plan.periods[1]);
        let mut x = vec![Q::ZERO; plan.problem.variables().len()];
        x[a.stock[0]] = integer(60);
        x[a.stock[1]] = integer(40);
        x[b.flows[0][0]] = integer(100);
        x[b.sales[0]] = integer(100);
        x[b.flows[1][0]] = Q::ONE;
        x[b.flows[1][1]] = integer(40);
        x[b.sales[1]] = integer(41);
        for (i, row) in plan.problem.rows().iter().enumerate() {
            if i == b.peak[0] {
                continue;
            }
            let r = residual(row, &x);
            match row.sense {
                Sense::Equal => assert_eq!(r, Q::ZERO),
                Sense::AtMost => assert!(r <= Q::ZERO),
            }
        }
        assert_eq!(residual(&plan.problem.rows()[b.peak[0]], &x), Q::ONE);
        assert_eq!(plan.summarize(&x).unwrap().holding_cost, integer(140));
    }

    #[test]
    fn terminal_disposal_is_compulsory_beyond_the_last_profitable_outlet() {
        let mut blend = example();
        blend.components.truncate(1);
        let c = &mut blend.components[0];
        c.capacity = integer(150);
        c.opening = integer(150);
        c.terminal = vec![
            Outlet {
                capacity: integer(100),
                netback: integer(5),
            },
            Outlet {
                capacity: integer(50),
                netback: integer(-2),
            },
        ];
        let p = &mut blend.periods[0];
        p.channels.clear();
        p.receipts.truncate(1);
        p.holding_cost.truncate(1);
        let plan = blend.compile().unwrap();
        let mut x = vec![Q::ZERO; plan.problem.variables().len()];
        x[plan.periods[0].stock[0]] = integer(150);
        x[plan.terminal[0][0]] = integer(100);
        let close = plan.problem.rows().last().unwrap();
        assert_eq!(residual(close, &x), integer(-50));
        x[plan.terminal[0][1]] = integer(50);
        assert_eq!(residual(close, &x), Q::ZERO);
        assert_eq!(plan.summarize(&x).unwrap().terminal_value, integer(400));
        blend.components[0].terminal.reverse();
        assert!(matches!(
            blend.compile(),
            Err(BlendError::InvalidOutlets(0))
        ));
    }

    #[test]
    fn source_reissue_and_reallocated_stock_are_visible_despite_identical_coefficients() {
        let mut b = example();
        let first = b.compile().unwrap().problem;
        b.periods[0].edition = source(3);
        let second = b.compile().unwrap().problem;
        assert_eq!(first.rows(), second.rows());
        assert_ne!(first.digest(), second.digest());
        b.components[0].opening = integer(59);
        b.periods[0].receipts[0] = Q::ONE;
        let third = b.compile().unwrap().problem;
        assert_eq!(second.rows(), third.rows());
        assert_ne!(second.digest(), third.digest());
        b.periods[0].channels[0].specs.pop();
        assert!(matches!(
            b.compile(),
            Err(BlendError::InvalidChannel { .. })
        ));
    }
}
