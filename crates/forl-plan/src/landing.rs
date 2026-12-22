//! Whole cargo arrivals linked to campaign production (§25.5, §26.2).
//!
//! One event per period, with at most one complete unloading before any
//! withdrawal. Slots encode available berth service and tide clearance.
//! Each feed source has one dedicated raw tank in feed-rate units. Its
//! opening inventory is sunk. By default it must run empty by horizon end;
//! an explicitly supplied continuation values retained crude through finite,
//! declining marginal outlets, including costly disposal when declared.
//! Invoice prices belong on the purchase columns only. The downstream
//! campaign still determines all resource, blend, storage and sales flows.

use crate::blend::Outlet;
use crate::production::{Account, Campaign, CampaignError, Compiled};
use crate::scenario::Decision;
pub use crate::scenario::SimTimeNs;
use crate::terminal::StockValue;
use crate::{
    Arithmetic, Digest32, Encoder, ModelError, Problem, Q, Row, Sense, Variable, encode_q,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug)]
pub struct Slot {
    pub at: SimTimeNs,
    pub berth: bool,
    pub high_water: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Tank {
    pub source: Digest32,
    pub opening: Q,
    pub capacity: Q,
    /// Transfer and processing batch size on this source's feed basis.
    pub step: Q,
}

#[derive(Clone, Debug)]
pub struct Cargo {
    pub id: Digest32,
    pub tank: usize,
    pub quantity: Q,
    /// Delivered price of the entire lot, exclusive of slot charges.
    pub invoice: Q,
    pub required: bool,
    pub earliest: SimTimeNs,
    pub latest: SimTimeNs,
    pub high_water: bool,
    /// Unloading and waiting costs for this cargo at each possible slot.
    pub fees: Vec<Q>,
}

impl Cargo {
    fn fits(&self, slot: Slot) -> bool {
        slot.berth
            && (!self.high_water || slot.high_water)
            && self.earliest <= slot.at
            && slot.at <= self.latest
    }
}

#[derive(Clone, Debug)]
pub struct Supply {
    pub slots: Vec<Slot>,
    pub tanks: Vec<Tank>,
    pub cargoes: Vec<Cargo>,
}

/// Reachable dispositions of one raw tank's closing stock, in that tank's
/// feed units. Every capacity is incremental, and netbacks must be ordered
/// from highest to lowest. Values include any later processing, transport,
/// holding or disposal cost. The edition pins those continuation assumptions.
/// Capacities and allocations use the tank's existing transfer quantum.
/// Capacity shared by several stocks must be allocated between their curves,
/// never counted in full for each stock. A follow-on campaign tests the
/// declared continuation against its actual shared resources and timing.
/// These are model inputs, not independent evaluator marks or cash receipts.
#[derive(Clone, Debug)]
pub struct Continuation {
    pub edition: Digest32,
    pub outlets: Vec<Outlet>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidCalendar,
    InvalidTank(usize),
    InvalidCargo(usize),
    ContinuationLength { expected: usize, actual: usize },
    InvalidContinuation(usize),
    IncorrectContinuation(usize),
    UnknownSource(Digest32),
    DuplicateInvoice(Digest32),
    InvalidPurchaseTimes,
    PurchaseAfterArrival(usize),
    InvalidWitness,
    Arithmetic(Arithmetic),
    Model(ModelError),
    Campaign(CampaignError),
}

impl From<Arithmetic> for Error {
    fn from(e: Arithmetic) -> Self {
        Self::Arithmetic(e)
    }
}

#[derive(Clone, Debug)]
struct Event {
    /// Cargo index and binary unloading decision.
    arrivals: Vec<(usize, usize)>,
    /// Feed-rate columns by source tank.
    runs: Vec<Vec<usize>>,
    stock: Vec<usize>,
}

#[derive(Clone, Debug)]
pub struct Schedule {
    supply: Supply,
    campaign: Campaign,
    plant: Compiled,
    problem: Problem,
    purchases: Vec<usize>,
    events: Vec<Event>,
    steps: Vec<(usize, Q)>,
    continuation: Option<Vec<Continuation>>,
    terminal: Vec<Vec<usize>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Visit {
    pub at: SimTimeNs,
    pub cargo: Option<usize>,
    pub opening: Vec<Q>,
    pub peak: Vec<Q>,
    pub withdrawn: Vec<Q>,
    pub closing: Vec<Q>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Ledger {
    pub visits: Vec<Visit>,
    pub invoices: Q,
    pub fees: Q,
    pub operating: Account,
    /// Closing raw stock, retained in the final visit's tanks. Names are
    /// `raw.0`, `raw.1`, ... in tank order, including empty tanks.
    pub raw_terminal: Vec<StockValue>,
    /// Model continuation value of raw stock, never a receipt or sale.
    pub raw_terminal_value: Q,
    pub contribution: Q,
}

fn whole(amount: Q, step: Q) -> Result<bool, Arithmetic> {
    Ok(amount.div(step)?.den() == 1)
}

impl Supply {
    /// Compile the original empty-raw-tank horizon contract.
    pub fn compile(&self, campaign: &Campaign) -> Result<Schedule, Error> {
        self.compile_inner(campaign, None)
    }

    /// Allow end stock only through a declared continuation for every raw
    /// tank. An empty curve requires that tank to close empty. Each finite
    /// tier is an outlet capacity, not a scalar price on unlimited inventory.
    pub fn compile_with_terminal(
        &self,
        campaign: &Campaign,
        continuation: &[Continuation],
    ) -> Result<Schedule, Error> {
        self.compile_inner(campaign, Some(continuation))
    }

    fn compile_inner(
        &self,
        campaign: &Campaign,
        continuation: Option<&[Continuation]>,
    ) -> Result<Schedule, Error> {
        if self.slots.is_empty()
            || self.tanks.is_empty()
            || self.slots.len() != campaign.operations.len()
            || self.slots.windows(2).any(|w| w[0].at >= w[1].at)
        {
            return Err(Error::InvalidCalendar);
        }
        if let Some(curves) = continuation {
            if curves.len() != self.tanks.len() {
                return Err(Error::ContinuationLength {
                    expected: self.tanks.len(),
                    actual: curves.len(),
                });
            }
            for (i, curve) in curves.iter().enumerate() {
                if curve.outlets.iter().any(|tier| tier.capacity < Q::ZERO)
                    || curve
                        .outlets
                        .windows(2)
                        .any(|w| w[0].netback < w[1].netback)
                {
                    return Err(Error::InvalidContinuation(i));
                }
            }
        }
        let plant = campaign.compile().map_err(Error::Campaign)?;
        let mut columns = plant.problem().variables().to_vec();
        let mut rows = plant.problem().rows().to_vec();
        let mut steps = Vec::new();
        let mut context = Encoder::new();
        context.field(plant.problem().digest().as_bytes());
        context.field(&(self.tanks.len() as u64).to_le_bytes());
        let mut sources = BTreeMap::new();
        for (i, tank) in self.tanks.iter().enumerate() {
            if tank.opening < Q::ZERO
                || tank.opening > tank.capacity
                || tank.step <= Q::ZERO
                || !whole(tank.opening, tank.step)?
                || sources.insert(tank.source, i).is_some()
            {
                return Err(Error::InvalidTank(i));
            }
            if let Some(curves) = continuation {
                for tier in &curves[i].outlets {
                    if !whole(tier.capacity, tank.step)? {
                        return Err(Error::InvalidContinuation(i));
                    }
                }
            }
            context.field(tank.source.as_bytes());
            for q in [tank.opening, tank.capacity, tank.step] {
                encode_q(&mut context, q);
            }
        }
        context.field(&(self.slots.len() as u64).to_le_bytes());
        let mut events = Vec::new();
        for (t, slot) in self.slots.iter().enumerate() {
            context.field(&slot.at.0.to_le_bytes());
            context.field(&[u8::from(slot.berth), u8::from(slot.high_water)]);
            let mut runs = vec![Vec::new(); self.tanks.len()];
            for (feed, index) in campaign.operations[t].feeds.iter().zip(&plant.feeds()[t]) {
                let i = *sources
                    .get(&feed.source)
                    .ok_or(Error::UnknownSource(feed.source))?;
                if feed.cost != Q::ZERO {
                    return Err(Error::DuplicateInvoice(feed.source));
                }
                let step = self.tanks[i].step;
                runs[i].push(index.rate);
                steps.push((index.rate, step));
                for &j in index.modes.iter().flatten() {
                    steps.push((j, step));
                }
            }
            events.push(Event {
                runs,
                arrivals: vec![],
                stock: vec![],
            });
        }

        let mut purchases = Vec::new();
        let mut ids = BTreeSet::new();
        for (k, lot) in self.cargoes.iter().enumerate() {
            let tank = self.tanks.get(lot.tank).ok_or(Error::InvalidCargo(k))?;
            if !ids.insert(lot.id)
                || lot.earliest > lot.latest
                || lot.quantity <= Q::ZERO
                || !whole(lot.quantity, tank.step)?
                || lot.fees.len() != self.slots.len()
                || lot.fees.iter().any(|&f| f < Q::ZERO)
            {
                return Err(Error::InvalidCargo(k));
            }
            context.field(lot.id.as_bytes());
            context.field(&(lot.tank as u64).to_le_bytes());
            context.field(&lot.earliest.0.to_le_bytes());
            context.field(&lot.latest.0.to_le_bytes());
            context.field(&[u8::from(lot.high_water)]);
            encode_q(&mut context, lot.quantity);
            let purchase = columns.len();
            purchases.push(purchase);
            columns.push(Variable {
                name: format!("purchase.{k}"),
                lower: if lot.required { Q::ONE } else { Q::ZERO },
                upper: Some(Q::ONE),
                profit: lot.invoice.neg()?,
            });
            steps.push((purchase, Q::ONE));
            let mut terms = vec![(purchase, Q::integer(-1))];
            for (t, &slot) in self.slots.iter().enumerate() {
                encode_q(&mut context, lot.fees[t]);
                let unload = columns.len();
                columns.push(Variable {
                    name: format!("unload.{k}.{t}"),
                    lower: Q::ZERO,
                    // Keep the action vocabulary stable across uncertain
                    // berth, tide and arrival-window scenarios.
                    upper: Some(if lot.fits(slot) { Q::ONE } else { Q::ZERO }),
                    profit: lot.fees[t].neg()?,
                });
                steps.push((unload, Q::ONE));
                terms.push((unload, Q::ONE));
                events[t].arrivals.push((k, unload));
            }
            // A mandatory lot without a legal slot makes the LP infeasible.
            rows.push(Row {
                name: format!("land_once.{k}"),
                terms,
                sense: Sense::Equal,
                rhs: Q::ZERO,
            });
        }

        let mut previous: Option<Vec<usize>> = None;
        for (t, event) in events.iter_mut().enumerate() {
            rows.push(Row {
                name: format!("berth.{t}"),
                sense: Sense::AtMost,
                rhs: Q::ONE,
                terms: event.arrivals.iter().map(|&(_, j)| (j, Q::ONE)).collect(),
            });
            for (i, tank) in self.tanks.iter().enumerate() {
                let mut before = Vec::new();
                let opening = if let Some(v) = &previous {
                    before.push((v[i], Q::ONE));
                    Q::ZERO
                } else {
                    tank.opening
                };
                for &(k, j) in &event.arrivals {
                    let lot = &self.cargoes[k];
                    if lot.tank == i {
                        before.push((j, lot.quantity));
                    }
                }
                rows.push(Row {
                    name: format!("raw_peak.{t}.{i}"),
                    sense: Sense::AtMost,
                    terms: before.clone(),
                    rhs: tank.capacity.sub(opening)?,
                });
                let stock = columns.len();
                let ceiling = if t + 1 == self.slots.len() && continuation.is_none() {
                    Q::ZERO
                } else {
                    tank.capacity
                };
                columns.push(Variable {
                    name: format!("raw_stock.{t}.{i}"),
                    lower: Q::ZERO,
                    upper: Some(ceiling),
                    profit: Q::ZERO,
                });
                steps.push((stock, tank.step));
                event.stock.push(stock);
                before.push((stock, Q::integer(-1)));
                for &j in &event.runs[i] {
                    before.push((j, Q::integer(-1)));
                }
                rows.push(Row {
                    name: format!("raw_balance.{t}.{i}"),
                    terms: before,
                    sense: Sense::Equal,
                    rhs: opening.neg()?,
                });
            }
            previous = Some(event.stock.clone());
        }
        let mut terminal = vec![Vec::new(); self.tanks.len()];
        if let Some(curves) = continuation {
            context.field(&(curves.len() as u64).to_le_bytes());
            let last = events.last().ok_or(Error::InvalidCalendar)?;
            for (i, curve) in curves.iter().enumerate() {
                context.field(curve.edition.as_bytes());
                context.field(&(curve.outlets.len() as u64).to_le_bytes());
                let mut terms = vec![(last.stock[i], Q::integer(-1))];
                for (k, tier) in curve.outlets.iter().enumerate() {
                    encode_q(&mut context, tier.capacity);
                    encode_q(&mut context, tier.netback);
                    let j = columns.len();
                    columns.push(Variable {
                        name: format!("raw_outlet.{i}.{k}"),
                        lower: Q::ZERO,
                        upper: Some(tier.capacity),
                        profit: tier.netback,
                    });
                    // A continuation cannot subdivide an executable batch
                    // merely to fill the most profitable residual capacity.
                    steps.push((j, self.tanks[i].step));
                    terminal[i].push(j);
                    terms.push((j, Q::ONE));
                }
                rows.push(Row {
                    name: format!("raw_terminal.{i}"),
                    terms,
                    sense: Sense::Equal,
                    rhs: Q::ZERO,
                });
            }
        }
        let tag = if continuation.is_some() {
            "forl.plan.feed-landing.v2"
        } else {
            "forl.plan.feed-landing.v1"
        };
        let context = Digest32::of(tag, &context.into_bytes());
        let problem = Problem::new(context, columns, rows).map_err(Error::Model)?;
        Ok(Schedule {
            supply: self.clone(),
            campaign: campaign.clone(),
            plant,
            problem,
            purchases,
            events,
            steps,
            continuation: continuation.map(<[Continuation]>::to_vec),
            terminal,
        })
    }
}

impl Schedule {
    pub fn problem(&self) -> &Problem {
        &self.problem
    }
    pub fn steps(&self) -> &[(usize, Q)] {
        &self.steps
    }
    pub fn purchases(&self) -> &[usize] {
        &self.purchases
    }
    pub fn plant(&self) -> &Compiled {
        &self.plant
    }
    pub(crate) fn campaign(&self) -> &Campaign {
        &self.campaign
    }
    pub fn tanks(&self) -> &[Tank] {
        &self.supply.tanks
    }

    /// Clock every column from its physical event, including derived
    /// inventories and terminal dispositions. Cargo commitments use the
    /// supplied booking times; those times must precede any possible
    /// arrival in the contractual window, regardless of tide or berth.
    /// Scenario trees may adapt only to information actually released
    /// at each of these clocks through the shared observation filtration.
    pub fn decisions(&self, purchase_times: &[SimTimeNs]) -> Result<Vec<Decision>, Error> {
        if purchase_times.len() != self.purchases.len() {
            return Err(Error::InvalidPurchaseTimes);
        }
        let mut clocks = vec![None; self.problem.variables().len()];
        for (t, slot) in self.supply.slots.iter().enumerate() {
            let blend = &self.plant.blend().periods[t];
            for &j in blend
                .stock
                .iter()
                .chain(&blend.sales)
                .chain(blend.flows.iter().flatten())
            {
                clocks[j] = Some(Decision::at(slot.at));
            }
            for feed in &self.plant.feeds()[t] {
                clocks[feed.rate] = Some(Decision::at(slot.at));
                for &j in feed.modes.iter().flatten() {
                    clocks[j] = Some(Decision::at(slot.at));
                }
            }
            let event = &self.events[t];
            for &(_, j) in &event.arrivals {
                clocks[j] = Some(Decision::at(slot.at));
            }
            for &j in &event.stock {
                clocks[j] = Some(Decision::at(slot.at));
            }
        }
        let end = self.closing_at();
        for &j in self
            .plant
            .blend()
            .terminal
            .iter()
            .chain(&self.terminal)
            .flatten()
        {
            clocks[j] = Some(Decision::at(end));
        }
        for (k, (&j, &at)) in self.purchases.iter().zip(purchase_times).enumerate() {
            let lot = &self.supply.cargoes[k];
            let first_arrival = self
                .supply
                .slots
                .iter()
                .find(|slot| lot.earliest <= slot.at && slot.at <= lot.latest)
                .map_or(lot.latest, |slot| slot.at);
            if at > first_arrival {
                return Err(Error::PurchaseAfterArrival(k));
            }
            clocks[j] = Some(Decision::at(at));
        }
        clocks
            .into_iter()
            .map(|clock| clock.ok_or(Error::InvalidCalendar))
            .collect()
    }
    pub fn closing_at(&self) -> SimTimeNs {
        // Construction requires a nonempty, strictly increasing calendar.
        self.supply.slots[self.supply.slots.len() - 1].at
    }

    /// Original continuation declarations; none retains the empty-close
    /// contract. They do not become evaluator evidence by being solved.
    pub fn continuation(&self) -> Option<&[Continuation]> {
        self.continuation.as_deref()
    }

    /// Rebuild the actual sequence without reading stock from the LP as
    /// authoritative. Confirm the peak before any oil is drawn, the unique
    /// receipt of each purchased lot, and all cash flows on the exact grid.
    pub fn replay(&self, x: &[Q]) -> Result<Ledger, Error> {
        let value = self.problem.feasible_value(x).map_err(Error::Model)?;
        for &(j, step) in &self.steps {
            if !whole(x[j], step)? {
                return Err(Error::InvalidWitness);
            }
        }
        let mut stock: Vec<Q> = self.supply.tanks.iter().map(|tank| tank.opening).collect();
        let mut landed = BTreeSet::new();
        let mut invoices = Q::ZERO;
        let mut fees = Q::ZERO;
        let mut visits = Vec::new();
        for (t, event) in self.events.iter().enumerate() {
            let slot = self.supply.slots[t];
            let opening = stock.clone();
            let mut cargo = None;
            for &(k, j) in &event.arrivals {
                if x[j] == Q::ZERO {
                    continue;
                }
                let lot = &self.supply.cargoes[k];
                if cargo.is_some() || !lot.fits(slot) || !landed.insert(k) {
                    return Err(Error::InvalidWitness);
                }
                cargo = Some(k);
                stock[lot.tank] = stock[lot.tank].add(lot.quantity)?;
                invoices = invoices.add(lot.invoice)?;
                fees = fees.add(lot.fees[t])?;
            }
            let peak = stock.clone();
            let mut withdrawn = vec![Q::ZERO; stock.len()];
            for (i, current) in stock.iter_mut().enumerate() {
                if *current > self.supply.tanks[i].capacity {
                    return Err(Error::InvalidWitness);
                }
                for &j in &event.runs[i] {
                    withdrawn[i] = withdrawn[i].add(x[j])?;
                }
                *current = current.sub(withdrawn[i])?;
                if *current < Q::ZERO || *current != x[event.stock[i]] {
                    return Err(Error::InvalidWitness);
                }
            }
            visits.push(Visit {
                at: slot.at,
                cargo,
                opening,
                peak,
                withdrawn,
                closing: stock.clone(),
            });
        }
        for (k, &j) in self.purchases.iter().enumerate() {
            if (x[j] == Q::ONE) != landed.contains(&k) {
                return Err(Error::InvalidWitness);
            }
        }
        let mut raw_terminal = Vec::with_capacity(stock.len());
        let mut raw_terminal_value = Q::ZERO;
        for (i, &quantity) in stock.iter().enumerate() {
            let mut remaining = quantity;
            let mut planning = Q::ZERO;
            let mut credited = Q::ZERO;
            if let Some(curves) = &self.continuation {
                for (tier, &j) in curves[i].outlets.iter().zip(&self.terminal[i]) {
                    let used = remaining.min(tier.capacity);
                    planning = planning.add(used.mul(tier.netback)?)?;
                    remaining = remaining.sub(used)?;
                    credited = credited.add(x[j].mul(tier.netback)?)?;
                }
            }
            if remaining != Q::ZERO || planning != credited {
                return Err(Error::IncorrectContinuation(i));
            }
            raw_terminal_value = raw_terminal_value.add(planning)?;
            raw_terminal.push(StockValue {
                stock: format!("raw.{i}"),
                quantity,
                planning,
                close: None,
                mismatch: None,
            });
        }
        let n = self.plant.problem().variables().len();
        let operating = self
            .plant
            .account(self.plant.problem().digest(), &x[..n])
            .map_err(Error::Campaign)?;
        let contribution = operating
            .contribution
            .sub(invoices)?
            .sub(fees)?
            .add(raw_terminal_value)?;
        if contribution != value {
            return Err(Error::InvalidWitness);
        }
        Ok(Ledger {
            visits,
            invoices,
            fees,
            operating,
            raw_terminal,
            raw_terminal_value,
            contribution,
        })
    }
}
