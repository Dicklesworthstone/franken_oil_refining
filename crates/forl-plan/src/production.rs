//! Co-optimize crude purchases, operation, storage, blending and sales.
//!
//! One feed column sets the common throughput of every compulsory pool.
//! Each pool divides its material among mutually exclusive dispositions.
//! A mode supplies fixed-assay components to the blend tanks, consumes a
//! vector of shared resources and may have external sale or processing
//! costs. Values exported in the blend channels must be excluded from
//! the mode credit. Rates and yields are supplied on one feed-unit basis.

use crate::blend::{Allocation, Blend, BlendError, Summary};
use crate::{Arithmetic, Digest32, Encoder, ModelError, Problem, Q, Row, Sense, Variable};
use std::collections::BTreeSet;

#[derive(Clone, Debug)]
pub struct Campaign {
    /// None allows all blend draws for a single compatible product family.
    /// With an explicit path list, every unlisted connection is closed.
    pub paths: Option<Vec<Path>>,
    pub blend: Blend,
    /// Exactly one entry per blend period, including shutdowns.
    pub operations: Vec<Operation>,
}

#[derive(Clone, Copy, Debug)]
pub struct Path {
    pub period: usize,
    pub component: usize,
    pub channel: usize,
    pub capacity: Q,
}

#[derive(Clone, Debug)]
pub struct Operation {
    /// A limit and a name including its unit, in mode load order.
    pub limits: Vec<(String, Q)>,
    pub feeds: Vec<Feed>,
}

#[derive(Clone, Debug)]
pub struct Feed {
    pub name: String,
    /// Upstream assay revision, cut point and price basis.
    pub source: Digest32,
    pub minimum: Q,
    pub maximum: Q,
    pub cost: Q,
    /// For example the distillate and residue of the same barrel.
    pub pools: Vec<Vec<Mode>>,
}

#[derive(Clone, Debug)]
pub struct Mode {
    pub name: String,
    pub physical: Digest32,
    /// Product credits outside these tanks less the mode's variable costs.
    pub net: Q,
    pub loads: Vec<Q>,
    /// Mass arriving in each segregated component tank per unit run.
    pub outputs: Vec<Q>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CampaignError {
    Horizon,
    InvalidPath(usize),
    InvalidLimits(usize),
    InvalidFeed {
        period: usize,
        feed: usize,
    },
    InvalidMode {
        period: usize,
        feed: usize,
        pool: usize,
    },
    InvalidWitness,
    Arithmetic(Arithmetic),
    Blend(BlendError),
    Model(ModelError),
}

impl From<Arithmetic> for CampaignError {
    fn from(e: Arithmetic) -> Self {
        Self::Arithmetic(e)
    }
}

#[derive(Clone, Debug)]
pub struct FeedIndex {
    pub rate: usize,
    /// Activity columns by pool and mode.
    pub modes: Vec<Vec<usize>>,
}

#[derive(Clone, Debug)]
pub struct Compiled {
    problem: Problem,
    blend: Allocation,
    feeds: Vec<Vec<FeedIndex>>,
    resources: Vec<Vec<usize>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Account {
    pub products: Summary,
    pub feed_cost: Q,
    pub mode_net: Q,
    pub contribution: Q,
}

fn unique(names: &mut BTreeSet<String>, name: &str) -> bool {
    !name.is_empty()
        && name.trim() == name
        && !name.chars().any(char::is_control)
        && names.insert(name.to_owned())
}

impl Campaign {
    pub fn compile(&self) -> Result<Compiled, CampaignError> {
        use CampaignError::*;
        if self.operations.len() != self.blend.periods.len() {
            return Err(Horizon);
        }
        let blend = self.blend.compile().map_err(Blend)?;
        let mut columns = blend.problem.variables().to_vec();
        let mut rows = blend.problem.rows().to_vec();
        if let Some(paths) = &self.paths {
            let mut allowed = BTreeSet::new();
            for (i, path) in paths.iter().enumerate() {
                let j = *blend
                    .periods
                    .get(path.period)
                    .and_then(|p| p.flows.get(path.channel))
                    .and_then(|c| c.get(path.component))
                    .ok_or(InvalidPath(i))?;
                if path.capacity < Q::ZERO || !allowed.insert(j) {
                    return Err(InvalidPath(i));
                }
                columns[j].upper =
                    Some(columns[j].upper.unwrap_or(path.capacity).min(path.capacity));
            }
            for p in &blend.periods {
                for &j in p.flows.iter().flatten() {
                    if !allowed.contains(&j) {
                        columns[j].upper = Some(Q::ZERO);
                    }
                }
            }
        }
        let mut feeds = Vec::new();
        let mut resources = Vec::new();
        let mut pins = Encoder::new();
        pins.field(blend.problem.digest().as_bytes());
        for (t, op) in self.operations.iter().enumerate() {
            let storage = &blend.periods[t];
            let mut names = BTreeSet::new();
            let mut limits = Vec::new();
            for (name, amount) in &op.limits {
                let rhs = *amount;
                if rhs < Q::ZERO || !unique(&mut names, name) {
                    return Err(InvalidLimits(t));
                }
                limits.push(rows.len());
                rows.push(Row {
                    name: format!("resource.{t}.{name}"),
                    rhs,
                    sense: Sense::AtMost,
                    terms: vec![],
                });
            }
            names.clear();
            let mut rates = Vec::new();
            for (f, feed) in op.feeds.iter().enumerate() {
                if !unique(&mut names, &feed.name)
                    || feed.minimum < Q::ZERO
                    || feed.maximum < feed.minimum
                    || feed.pools.is_empty()
                {
                    return Err(InvalidFeed { period: t, feed: f });
                }
                let rate = columns.len();
                pins.field(feed.source.as_bytes());
                columns.push(Variable {
                    name: format!("feed.{t}.{}", feed.name),
                    lower: feed.minimum,
                    upper: Some(feed.maximum),
                    profit: feed.cost.neg()?,
                });
                let mut modes = Vec::new();
                for (k, pool) in feed.pools.iter().enumerate() {
                    let error = InvalidMode {
                        period: t,
                        feed: f,
                        pool: k,
                    };
                    if pool.is_empty() {
                        return Err(error);
                    }
                    let mut selected = Vec::new();
                    let mut labels = BTreeSet::new();
                    let mut terms = vec![(rate, Q::integer(-1))];
                    for mode in pool {
                        if !unique(&mut labels, &mode.name)
                            || mode.loads.len() != limits.len()
                            || mode.outputs.len() != storage.balance.len()
                            || mode.loads.iter().chain(&mode.outputs).any(|&x| x < Q::ZERO)
                        {
                            return Err(error);
                        }
                        let j = columns.len();
                        pins.field(mode.physical.as_bytes());
                        columns.push(Variable {
                            name: format!("run.{t}.{f}.{k}.{}", mode.name),
                            lower: Q::ZERO,
                            upper: Some(feed.maximum),
                            profit: mode.net,
                        });
                        terms.push((j, Q::ONE));
                        selected.push(j);
                        for (&row, &load) in limits.iter().zip(&mode.loads) {
                            if load != Q::ZERO {
                                rows[row].terms.push((j, load));
                            }
                        }
                        for (i, &output) in mode.outputs.iter().enumerate() {
                            if output == Q::ZERO {
                                continue;
                            }
                            rows[storage.balance[i]].terms.push((j, output.neg()?));
                            rows[storage.peak[i]].terms.push((j, output));
                        }
                    }
                    rows.push(Row {
                        name: format!("pool.{t}.{f}.{k}"),
                        terms,
                        sense: Sense::Equal,
                        rhs: Q::ZERO,
                    });
                    modes.push(selected);
                }
                rates.push(FeedIndex { rate, modes });
            }
            resources.push(limits);
            feeds.push(rates);
        }
        let context = Digest32::of("forl.plan.process-campaign.v1", &pins.into_bytes());
        let problem = Problem::new(context, columns, rows).map_err(Model)?;
        Ok(Compiled {
            problem,
            blend,
            feeds,
            resources,
        })
    }
}

impl Compiled {
    pub fn problem(&self) -> &Problem {
        &self.problem
    }
    pub fn blend(&self) -> &Allocation {
        &self.blend
    }
    pub fn feeds(&self) -> &[Vec<FeedIndex>] {
        &self.feeds
    }
    pub fn resources(&self) -> &[Vec<usize>] {
        &self.resources
    }

    /// Check physical feasibility and reconcile the separate cash flows
    /// to the original objective. No intermediate stock earns a second credit.
    pub fn account(&self, problem: Digest32, primal: &[Q]) -> Result<Account, CampaignError> {
        if problem != self.problem.digest() {
            return Err(CampaignError::InvalidWitness);
        }
        let value = self.problem.feasible_value(primal).map_err(|e| match e {
            ModelError::Arithmetic(error) => CampaignError::Arithmetic(error),
            _ => CampaignError::InvalidWitness,
        })?;
        let cols = self.problem.variables();
        let products = self.blend.summarize(primal).map_err(CampaignError::Blend)?;
        let mut feed_cost = Q::ZERO;
        let mut mode_net = Q::ZERO;
        for feed in self.feeds.iter().flatten() {
            feed_cost = feed_cost.sub(primal[feed.rate].mul(cols[feed.rate].profit)?)?;
            for &j in feed.modes.iter().flatten() {
                mode_net = mode_net.add(primal[j].mul(cols[j].profit)?)?;
            }
        }
        let contribution = products.contribution.sub(feed_cost)?.add(mode_net)?;
        if contribution != value {
            return Err(CampaignError::InvalidWitness);
        }
        Ok(Account {
            products,
            feed_cost,
            mode_net,
            contribution,
        })
    }
}
