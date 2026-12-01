//! Composed first-law accounting on a declared plant boundary (§19.11; BD-120).
//!
//! Internal streams cancel only when their connected ports have exactly the
//! same enthalpy on one reference. Every other port must be explicitly declared
//! at the boundary. Numerical tolerances are supplied independently of the
//! cards' accuracy bands; opposite signed unit errors cannot hide in the sum.
//! This checks supplied energies, not the physical validity of a formation
//! table or reaction heat. Internally consistent but false caloric data still
//! require the independent thermochemical/card qualification checks.

use crate::energy::{EnergyCard, EnergyError, EnergyReceipt, EnergyRole, EnergyStep, audit_energy};
use forl_stream::energy::{
    EnergyReferenceMismatch, EnthalpyReferenceId, FlowEnthalpyPort, StoredEnergyPort,
};
use forl_types::{Digest32, Encoder, SimTimeNs, UnitId};
use std::collections::{BTreeMap, BTreeSet};

/// Index within the inlet, outlet or sink list named by its context.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct EnergyPort {
    pub unit: UnitId,
    pub index: usize,
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct EnergyLink {
    pub outlet: EnergyPort,
    pub inlet: EnergyPort,
}

#[derive(Default)]
pub struct EnergyBoundary<'a> {
    pub inlets: &'a [EnergyPort],
    pub outlets: &'a [EnergyPort],
    pub sinks: &'a [EnergyPort],
}

/// Numerical error budgets for this composition, not model accuracy percentages.
/// These are never inferred by adding the per-card acceptance bands.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PlantEnergyBudget {
    pub max_abs_residual_j: i128,
    pub max_cumulative_abs_residual_j: i128,
}

pub struct PlantEnergyUnit<'a> {
    pub unit: &'a UnitId,
    pub card: &'a EnergyCard,
    pub energy: EnergyStep<'a>,
}

pub struct PlantEnergyStep<'a> {
    pub step: SimTimeNs,
    pub reference: EnthalpyReferenceId,
    /// Caller-owned scope, supplied independently of the unit results.
    /// An explicitly empty plant is valid; a missing unit is not.
    pub expected_units: &'a [UnitId],
    pub units: &'a [PlantEnergyUnit<'a>],
    pub links: &'a [EnergyLink],
    pub boundary: EnergyBoundary<'a>,
    pub budget: PlantEnergyBudget,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum PlantPortRole {
    Inlet,
    Outlet,
    Sink,
}

#[derive(Debug, Eq, PartialEq)]
pub enum PlantEnergyError {
    InvalidBudget,
    DuplicateExpectedUnit(UnitId),
    DuplicateUnit(UnitId),
    MissingUnit(UnitId),
    UnexpectedUnit(UnitId),
    Reference {
        unit: UnitId,
        mismatch: EnergyReferenceMismatch,
    },
    Unit {
        unit: UnitId,
        error: EnergyError,
    },
    UnknownPort {
        role: PlantPortRole,
        port: EnergyPort,
    },
    ReusedPort {
        role: PlantPortRole,
        port: EnergyPort,
    },
    UnaccountedPort {
        role: PlantPortRole,
        port: EnergyPort,
    },
    ConnectionMismatch {
        link: EnergyLink,
        outlet_j: i64,
        inlet_j: i64,
    },
    ArithmeticOverflow,
    BoundaryMismatch {
        boundary_residual_j: i128,
        unit_residual_j: i128,
    },
    OutsideBudget {
        residual_j: i128,
        cumulative_abs_residual_j: i128,
        budget: PlantEnergyBudget,
    },
}

impl PlantEnergyError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Reference { .. } => Some(EnergyReferenceMismatch::CODE),
            Self::Unit { error, .. } => error.refusal_code(),
            Self::ConnectionMismatch { .. }
            | Self::BoundaryMismatch { .. }
            | Self::OutsideBudget { .. } => Some(103),
            Self::ArithmeticOverflow => Some(102),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlantEnergyReceipt {
    pub step: SimTimeNs,
    pub reference: EnthalpyReferenceId,
    /// Sorted by UnitId. Each audit is recomputed from captured port values.
    pub units: BTreeMap<UnitId, EnergyReceipt>,
    pub boundary_inlet_j: i128,
    pub boundary_outlet_j: i128,
    pub boundary_sink_j: i128,
    pub opening_holdup_j: i128,
    pub closing_holdup_j: i128,
    pub heat_into_plant_j: i128,
    pub shaft_work_by_plant_j: i128,
    pub residual_j: i128,
    pub cumulative_abs_residual_j: i128,
    pub budget: PlantEnergyBudget,
    pub digest: Digest32,
}

#[derive(Clone, Copy)]
struct Reading {
    reference: EnthalpyReferenceId,
    joules: i64,
}

impl FlowEnthalpyPort for Reading {
    fn flow_enthalpy_on(
        &self,
        reference: EnthalpyReferenceId,
    ) -> Result<i64, EnergyReferenceMismatch> {
        if reference == self.reference {
            Ok(self.joules)
        } else {
            Err(EnergyReferenceMismatch {
                expected: reference,
                actual: self.reference,
            })
        }
    }
}

impl StoredEnergyPort for Reading {
    fn stored_energy_on(
        &self,
        reference: EnthalpyReferenceId,
    ) -> Result<i64, EnergyReferenceMismatch> {
        self.flow_enthalpy_on(reference)
    }
}

struct CapturedUnit<'a> {
    card: &'a EnergyCard,
    inlets: Vec<Reading>,
    outlets: Vec<Reading>,
    sinks: Vec<Reading>,
    opening: Vec<Reading>,
    closing: Vec<Reading>,
    heat: i64,
    work: i64,
}

fn capture(
    reference: EnthalpyReferenceId,
    role: EnergyRole,
    readings: impl Iterator<Item = Result<i64, EnergyReferenceMismatch>>,
) -> Result<Vec<Reading>, EnergyError> {
    readings
        .enumerate()
        .map(|(index, value)| {
            value
                .map(|joules| Reading { reference, joules })
                .map_err(|mismatch| EnergyError::Reference {
                    role,
                    index,
                    mismatch,
                })
        })
        .collect()
}

impl<'a> CapturedUnit<'a> {
    fn new(
        unit: &PlantEnergyUnit<'a>,
        reference: EnthalpyReferenceId,
    ) -> Result<Self, EnergyError> {
        let e = &unit.energy;
        let flow = |p: &&dyn FlowEnthalpyPort| p.flow_enthalpy_on(reference);
        let stock = |p: &&dyn StoredEnergyPort| p.stored_energy_on(reference);
        Ok(Self {
            card: unit.card,
            inlets: capture(reference, EnergyRole::Inlet, e.inlets.iter().map(flow))?,
            outlets: capture(reference, EnergyRole::Outlet, e.outlets.iter().map(flow))?,
            sinks: capture(reference, EnergyRole::Sink, e.sinks.iter().map(flow))?,
            opening: capture(
                reference,
                EnergyRole::OpeningHoldup,
                e.opening_holdup.iter().map(stock),
            )?,
            closing: capture(
                reference,
                EnergyRole::ClosingHoldup,
                e.closing_holdup.iter().map(stock),
            )?,
            heat: e.heat_into_unit_j,
            work: e.shaft_work_by_unit_j,
        })
    }

    fn audit(&self) -> Result<EnergyReceipt, EnergyError> {
        let inlets: Vec<_> = self
            .inlets
            .iter()
            .map(|p| p as &dyn FlowEnthalpyPort)
            .collect();
        let outlets: Vec<_> = self
            .outlets
            .iter()
            .map(|p| p as &dyn FlowEnthalpyPort)
            .collect();
        let sinks: Vec<_> = self
            .sinks
            .iter()
            .map(|p| p as &dyn FlowEnthalpyPort)
            .collect();
        let opening: Vec<_> = self
            .opening
            .iter()
            .map(|p| p as &dyn StoredEnergyPort)
            .collect();
        let closing: Vec<_> = self
            .closing
            .iter()
            .map(|p| p as &dyn StoredEnergyPort)
            .collect();
        audit_energy(
            self.card,
            &EnergyStep {
                inlets: &inlets,
                outlets: &outlets,
                sinks: &sinks,
                opening_holdup: &opening,
                closing_holdup: &closing,
                heat_into_unit_j: self.heat,
                shaft_work_by_unit_j: self.work,
            },
        )
    }

    fn ports(&self, role: PlantPortRole) -> &[Reading] {
        match role {
            PlantPortRole::Inlet => &self.inlets,
            PlantPortRole::Outlet => &self.outlets,
            PlantPortRole::Sink => &self.sinks,
        }
    }
}

fn add(total: &mut i128, value: i128) -> Result<(), PlantEnergyError> {
    *total = total
        .checked_add(value)
        .ok_or(PlantEnergyError::ArithmeticOverflow)?;
    Ok(())
}

fn account_port(
    units: &BTreeMap<UnitId, CapturedUnit<'_>>,
    used: &mut BTreeSet<(PlantPortRole, EnergyPort)>,
    role: PlantPortRole,
    port: &EnergyPort,
) -> Result<i64, PlantEnergyError> {
    let reading = units
        .get(&port.unit)
        .and_then(|u| u.ports(role).get(port.index))
        .ok_or_else(|| PlantEnergyError::UnknownPort {
            role,
            port: port.clone(),
        })?;
    if !used.insert((role, port.clone())) {
        return Err(PlantEnergyError::ReusedPort {
            role,
            port: port.clone(),
        });
    }
    Ok(reading.joules)
}

fn encode_port(body: &mut Encoder, port: &EnergyPort) {
    body.field(port.unit.as_str().as_bytes());
    body.field(&(port.index as u64).to_le_bytes());
}

/// Recompute all unit balances and the independently declared plant boundary.
/// Ports are captured once before balance arithmetic, so stateful adapters
/// cannot present one value to the unit audit and another to the connection audit.
pub fn audit_plant_energy(
    step: PlantEnergyStep<'_>,
) -> Result<PlantEnergyReceipt, PlantEnergyError> {
    use PlantEnergyError::*;
    let budget = step.budget;
    if budget.max_abs_residual_j < 0 || budget.max_cumulative_abs_residual_j < 0 {
        return Err(InvalidBudget);
    }
    let mut expected = BTreeSet::new();
    for id in step.expected_units {
        if !expected.insert(id.clone()) {
            return Err(DuplicateExpectedUnit(id.clone()));
        }
    }
    let mut candidates = BTreeMap::new();
    for unit in step.units {
        if !expected.contains(unit.unit) {
            return Err(UnexpectedUnit(unit.unit.clone()));
        }
        if candidates.insert(unit.unit.clone(), unit).is_some() {
            return Err(DuplicateUnit(unit.unit.clone()));
        }
    }
    for id in &expected {
        if !candidates.contains_key(id) {
            return Err(MissingUnit(id.clone()));
        }
    }
    let mut units = BTreeMap::new();
    for (id, unit) in candidates {
        if unit.card.reference() != step.reference {
            return Err(Reference {
                unit: id,
                mismatch: EnergyReferenceMismatch {
                    expected: step.reference,
                    actual: unit.card.reference(),
                },
            });
        }
        let captured = CapturedUnit::new(unit, step.reference).map_err(|error| Unit {
            unit: id.clone(),
            error,
        })?;
        units.insert(id, captured);
    }
    let mut used = BTreeSet::new();
    let mut body = Encoder::new();
    body.field(&step.step.0.to_le_bytes());
    body.field(step.reference.0.as_bytes());
    body.field(&budget.max_abs_residual_j.to_le_bytes());
    body.field(&budget.max_cumulative_abs_residual_j.to_le_bytes());
    let mut links: Vec<_> = step.links.iter().collect();
    links.sort_unstable();
    body.field(&(links.len() as u64).to_le_bytes());
    for link in links {
        let outlet_j = account_port(&units, &mut used, PlantPortRole::Outlet, &link.outlet)?;
        let inlet_j = account_port(&units, &mut used, PlantPortRole::Inlet, &link.inlet)?;
        if outlet_j != inlet_j {
            return Err(ConnectionMismatch {
                link: link.clone(),
                outlet_j,
                inlet_j,
            });
        }
        encode_port(&mut body, &link.outlet);
        encode_port(&mut body, &link.inlet);
    }
    let mut boundary_totals = [0; 3];
    for (i, role, ports) in [
        (0, PlantPortRole::Inlet, step.boundary.inlets),
        (1, PlantPortRole::Outlet, step.boundary.outlets),
        (2, PlantPortRole::Sink, step.boundary.sinks),
    ] {
        let mut ports: Vec<_> = ports.iter().collect();
        ports.sort_unstable();
        body.field(&(ports.len() as u64).to_le_bytes());
        for port in ports {
            let value = account_port(&units, &mut used, role, port)?;
            add(&mut boundary_totals[i], i128::from(value))?;
            encode_port(&mut body, port);
        }
    }
    for (id, unit) in &units {
        for role in [
            PlantPortRole::Inlet,
            PlantPortRole::Outlet,
            PlantPortRole::Sink,
        ] {
            for index in 0..unit.ports(role).len() {
                let port = EnergyPort {
                    unit: id.clone(),
                    index,
                };
                if !used.contains(&(role, port.clone())) {
                    return Err(UnaccountedPort { role, port });
                }
            }
        }
    }
    let mut audits = BTreeMap::new();
    let (mut opening, mut closing, mut heat, mut work, mut residual, mut absolute) =
        (0, 0, 0, 0, 0, 0);
    body.field(&(units.len() as u64).to_le_bytes());
    for (id, unit) in units {
        let audit = unit.audit().map_err(|error| Unit {
            unit: id.clone(),
            error,
        })?;
        add(&mut opening, audit.opening_holdup.joules)?;
        add(&mut closing, audit.closing_holdup.joules)?;
        add(&mut heat, i128::from(audit.heat_into_unit_j))?;
        add(&mut work, i128::from(audit.shaft_work_by_unit_j))?;
        add(&mut residual, i128::from(audit.residual_j))?;
        add(&mut absolute, i128::from(audit.residual_j).abs())?;
        body.field(id.as_str().as_bytes());
        body.field(audit.digest.as_bytes());
        audits.insert(id, audit);
    }
    let boundary_residual = boundary_totals[0]
        .checked_sub(boundary_totals[1])
        .and_then(|v| v.checked_sub(boundary_totals[2]))
        .and_then(|v| v.checked_add(opening))
        .and_then(|v| v.checked_sub(closing))
        .and_then(|v| v.checked_add(heat))
        .and_then(|v| v.checked_sub(work))
        .ok_or(ArithmeticOverflow)?;
    if boundary_residual != residual {
        return Err(BoundaryMismatch {
            boundary_residual_j: boundary_residual,
            unit_residual_j: residual,
        });
    }
    if residual.unsigned_abs() > budget.max_abs_residual_j as u128
        || absolute > budget.max_cumulative_abs_residual_j
    {
        return Err(OutsideBudget {
            residual_j: residual,
            cumulative_abs_residual_j: absolute,
            budget,
        });
    }
    for value in [
        boundary_totals[0],
        boundary_totals[1],
        boundary_totals[2],
        opening,
        closing,
        heat,
        work,
        residual,
        absolute,
    ] {
        body.field(&value.to_le_bytes());
    }
    Ok(PlantEnergyReceipt {
        step: step.step,
        reference: step.reference,
        units: audits,
        boundary_inlet_j: boundary_totals[0],
        boundary_outlet_j: boundary_totals[1],
        boundary_sink_j: boundary_totals[2],
        opening_holdup_j: opening,
        closing_holdup_j: closing,
        heat_into_plant_j: heat,
        shaft_work_by_plant_j: work,
        residual_j: residual,
        cumulative_abs_residual_j: absolute,
        budget,
        digest: Digest32::of(
            "forl.balance.plant-energy.provisional.v1",
            &body.into_bytes(),
        ),
    })
}
