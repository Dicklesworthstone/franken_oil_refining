//! Whole cargo arrivals linked to campaign production (§25.5, §26.2).
//!
//! One event per period, with at most one complete unloading before any
//! withdrawal. Slots encode available berth service and tide clearance.
//! Each feed source has one dedicated raw tank in feed-rate units. Its
//! opening inventory is sunk, and it must run empty by horizon end.
//! Invoice prices belong on the purchase columns only. The downstream
//! campaign still determines all resource, blend, storage and sales flows.

use crate::production::{Account, Campaign, CampaignError, Compiled};
pub use crate::scenario::SimTimeNs;
use crate::{Arithmetic, Digest32, Encoder, ModelError, Problem, Q, Row, Sense, Variable, encode_q};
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
        slot.berth && (!self.high_water || slot.high_water)
            && self.earliest <= slot.at && slot.at <= self.latest
    }
}

#[derive(Clone, Debug)]
pub struct Supply {
    pub slots: Vec<Slot>,
    pub tanks: Vec<Tank>,
    pub cargoes: Vec<Cargo>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidCalendar,
    InvalidTank(usize),
    InvalidCargo(usize),
    UnknownSource(Digest32),
    DuplicateInvoice(Digest32),
    InvalidWitness,
    Arithmetic(Arithmetic),
    Model(ModelError),
    Campaign(CampaignError),
}

impl From<Arithmetic> for Error {
    fn from(e: Arithmetic) -> Self { Self::Arithmetic(e) }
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
    plant: Compiled,
    problem: Problem,
    purchases: Vec<usize>,
    events: Vec<Event>,
    steps: Vec<(usize, Q)>,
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
    pub contribution: Q,
}

fn whole(amount: Q, step: Q) -> Result<bool, Arithmetic> {
    Ok(amount.div(step)?.den() == 1)
}

impl Supply {
    pub fn compile(&self, campaign: &Campaign) -> Result<Schedule, Error> {
        if self.slots.is_empty() || self.tanks.is_empty() || self.slots.len() != campaign.operations.len()
            || self.slots.windows(2).any(|w| w[0].at >= w[1].at)
        {
            return Err(Error::InvalidCalendar);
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
            if tank.opening < Q::ZERO || tank.opening > tank.capacity || tank.step <= Q::ZERO
                || !whole(tank.opening, tank.step)? || sources.insert(tank.source, i).is_some()
            {
                return Err(Error::InvalidTank(i));
            }
            context.field(tank.source.as_bytes());
            for q in [tank.opening, tank.capacity, tank.step] { encode_q(&mut context, q); }
        }
        context.field(&(self.slots.len() as u64).to_le_bytes());
        let mut events = Vec::new();
        for (t, slot) in self.slots.iter().enumerate() {
            context.field(&slot.at.0.to_le_bytes());
            context.field(&[u8::from(slot.berth), u8::from(slot.high_water)]);
            let mut runs = vec![Vec::new(); self.tanks.len()];
            for (feed, index) in campaign.operations[t].feeds.iter().zip(&plant.feeds()[t]) {
                let i = *sources.get(&feed.source).ok_or(Error::UnknownSource(feed.source))?;
                if feed.cost != Q::ZERO { return Err(Error::DuplicateInvoice(feed.source)); }
                let step = self.tanks[i].step;
                runs[i].push(index.rate);
                steps.push((index.rate, step));
                for &j in index.modes.iter().flatten() { steps.push((j, step)); }
            }
            events.push(Event { runs, arrivals: vec![], stock: vec![] });
        }

        let mut purchases = Vec::new();
        let mut ids = BTreeSet::new();
        for (k, lot) in self.cargoes.iter().enumerate() {
            let tank = self.tanks.get(lot.tank).ok_or(Error::InvalidCargo(k))?;
            if !ids.insert(lot.id) || lot.earliest > lot.latest || lot.quantity <= Q::ZERO
                || !whole(lot.quantity, tank.step)? || lot.fees.len() != self.slots.len()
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
                name: format!("purchase.{k}"), lower: if lot.required { Q::ONE } else { Q::ZERO },
                upper: Some(Q::ONE), profit: lot.invoice.neg()?,
            });
            steps.push((purchase, Q::ONE));
            let mut terms = vec![(purchase, Q::integer(-1))];
            for (t, &slot) in self.slots.iter().enumerate() {
                encode_q(&mut context, lot.fees[t]);
                if !lot.fits(slot) { continue; }
                let unload = columns.len();
                columns.push(Variable {
                    name: format!("unload.{k}.{t}"), lower: Q::ZERO, upper: Some(Q::ONE),
                    profit: lot.fees[t].neg()?,
                });
                steps.push((unload, Q::ONE));
                terms.push((unload, Q::ONE));
                events[t].arrivals.push((k, unload));
            }
            // A mandatory lot without a legal slot makes the LP infeasible.
            rows.push(Row {
                name: format!("land_once.{k}"), terms, sense: Sense::Equal, rhs: Q::ZERO,
            });
        }

        let mut previous: Option<Vec<usize>> = None;
        for (t, event) in events.iter_mut().enumerate() {
            rows.push(Row {
                name: format!("berth.{t}"), sense: Sense::AtMost, rhs: Q::ONE,
                terms: event.arrivals.iter().map(|&(_, j)| (j, Q::ONE)).collect(),
            });
            for (i, tank) in self.tanks.iter().enumerate() {
                let mut before = Vec::new();
                let opening = if let Some(v) = &previous {
                    before.push((v[i], Q::ONE));
                    Q::ZERO
                } else { tank.opening };
                for &(k, j) in &event.arrivals {
                    let lot = &self.cargoes[k];
                    if lot.tank == i { before.push((j, lot.quantity)); }
                }
                rows.push(Row {
                    name: format!("raw_peak.{t}.{i}"), sense: Sense::AtMost,
                    terms: before.clone(), rhs: tank.capacity.sub(opening)?,
                });
                let stock = columns.len();
                let ceiling = if t + 1 == self.slots.len() { Q::ZERO } else { tank.capacity };
                columns.push(Variable {
                    name: format!("raw_stock.{t}.{i}"), lower: Q::ZERO, upper: Some(ceiling),
                    profit: Q::ZERO,
                });
                steps.push((stock, tank.step));
                event.stock.push(stock);
                before.push((stock, Q::integer(-1)));
                for &j in &event.runs[i] { before.push((j, Q::integer(-1))); }
                rows.push(Row {
                    name: format!("raw_balance.{t}.{i}"), terms: before,
                    sense: Sense::Equal, rhs: opening.neg()?,
                });
            }
            previous = Some(event.stock.clone());
        }
        let context = Digest32::of("forl.plan.feed-landing.v1", &context.into_bytes());
        let problem = Problem::new(context, columns, rows).map_err(Error::Model)?;
        Ok(Schedule { supply: self.clone(), plant, problem, purchases, events, steps })
    }
}

impl Schedule {
    pub fn problem(&self) -> &Problem { &self.problem }
    pub fn steps(&self) -> &[(usize, Q)] { &self.steps }
    pub fn purchases(&self) -> &[usize] { &self.purchases }
    pub fn plant(&self) -> &Compiled { &self.plant }

    /// Rebuild the actual sequence without reading stock from the LP as
    /// authoritative. Confirm the peak before any oil is drawn, the unique
    /// receipt of each purchased lot, and all cash flows on the exact grid.
    pub fn replay(&self, x: &[Q]) -> Result<Ledger, Error> {
        let value = self.problem.feasible_value(x).map_err(Error::Model)?;
        for &(j, step) in &self.steps {
            if !whole(x[j], step)? { return Err(Error::InvalidWitness); }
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
                if x[j] == Q::ZERO { continue; }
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
                if *current > self.supply.tanks[i].capacity { return Err(Error::InvalidWitness); }
                for &j in &event.runs[i] { withdrawn[i] = withdrawn[i].add(x[j])?; }
                *current = current.sub(withdrawn[i])?;
                if *current < Q::ZERO || *current != x[event.stock[i]] {
                    return Err(Error::InvalidWitness);
                }
            }
            visits.push(Visit { at: slot.at, cargo, opening, peak, withdrawn, closing: stock.clone() });
        }
        for (k, &j) in self.purchases.iter().enumerate() {
            if (x[j] == Q::ONE) != landed.contains(&k) { return Err(Error::InvalidWitness); }
        }
        if stock.iter().any(|&s| s != Q::ZERO) { return Err(Error::InvalidWitness); }
        let n = self.plant.problem().variables().len();
        let operating = self.plant.account(self.plant.problem().digest(), &x[..n])
            .map_err(Error::Campaign)?;
        let contribution = operating.contribution.sub(invoices)?.sub(fees)?;
        if contribution != value { return Err(Error::InvalidWitness); }
        Ok(Ledger { visits, invoices, fees, operating, contribution })
    }
}
