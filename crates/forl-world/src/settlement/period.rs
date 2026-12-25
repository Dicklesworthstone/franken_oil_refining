//! Exact physical periods over accepted native operating transactions.
//!
//! Material accounting includes every tank and process holdup. Tankage carries
//! no thermal state, so the energy witness deliberately covers the audited
//! process only. This is neither a monetary close nor the gym's PeriodClose.

use super::OperationalState;
use forl_flowsheet::network::{
    AtomicWeights, ComponentLayout, Digest32, ElementInventory, Encoder, InventoryError,
    SimTimeNs, StreamInventory,
};
use forl_flowsheet::SequenceEnergy;
use forl_tankage::ReferenceKind;
use forl_gym_contract::History;

#[derive(Clone, Copy)]
pub struct PeriodContext<'a> {
    pub layout: &'a ComponentLayout,
    pub weights: &'a AtomicWeights,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PhysicalCloseOperation {
    pub at: SimTimeNs,
    pub expected_head: Digest32,
    pub period_id: ReferenceKind,
}

/// Exact atoms in nmol and separately accounted ash in micrograms. Charges,
/// rundowns, blends and internal transfers are not external imports/exports.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PhysicalPeriodMaterial {
    pub opening: ElementInventory,
    pub imports: ElementInventory,
    pub exports: ElementInventory,
    pub sinks: ElementInventory,
    pub closing: ElementInventory,
}

/// Derived views under the pinned atomic weights, never conserved columns.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PhysicalPeriodMass {
    pub opening_fg: i128,
    pub imports_fg: i128,
    pub exports_fg: i128,
    pub sinks_fg: i128,
    pub closing_fg: i128,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PeriodEnergyScope {
    /// Includes process holdups, flow enthalpy, heat, work and residuals.
    /// Tank thermal inventories and logistics energy are not modeled here.
    ProcessOnly,
}

#[derive(Debug, Eq, PartialEq)]
pub enum PeriodAccountingError {
    AlreadyActive,
    NotActive,
    HeadMismatch { expected: Digest32, actual: Digest32 },
    TimeMismatch { expected: SimTimeNs, actual: SimTimeNs },
    InvalidPeriod { start: SimTimeNs, end: SimTimeNs },
    /// A Class-0 close must precede all same-time discrete native effects.
    LateClose { at: SimTimeNs },
    DuplicatePeriod(ReferenceKind),
    ContextLayoutMismatch,
    ContextWeightsMismatch,
    Inventory(InventoryError),
    Overflow,
    StockMismatch,
    ElementResidual { atomic_number: u8, nmol: i128 },
    AshResidual { micrograms: i128 },
    ProcessEnergyResidual { reported_j: i128, actual_j: i128 },
}

impl PeriodAccountingError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Overflow | Self::ElementResidual { .. }
            | Self::Inventory(InventoryError::Overflow) => Some(102),
            Self::AshResidual { .. } => Some(101),
            Self::ProcessEnergyResidual { .. } => Some(103),
            Self::ContextLayoutMismatch | Self::ContextWeightsMismatch => Some(902),
            _ => None,
        }
    }
}

impl std::fmt::Display for PeriodAccountingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{self:?}") }
}
impl std::error::Error for PeriodAccountingError {}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PhysicalAccountingStart {
    at: SimTimeNs,
    previous: Digest32,
    state: Digest32,
    opening: ElementInventory,
    digest: Digest32,
}

impl PhysicalAccountingStart {
    pub fn at(&self) -> SimTimeNs { self.at }
    pub fn previous(&self) -> Digest32 { self.previous }
    pub fn before_state(&self) -> Digest32 { self.state }
    pub fn after_state(&self) -> Digest32 { self.state }
    pub fn opening(&self) -> &ElementInventory { &self.opening }
    pub fn digest(&self) -> Digest32 { self.digest }
}

/// Immutable native close. It commits before any discrete action at `end`,
/// then becomes the opening history anchor of the next contiguous period.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PhysicalPeriodReceipt {
    start: SimTimeNs,
    end: SimTimeNs,
    period_id: ReferenceKind,
    index: u64,
    opening_head: Digest32,
    previous: Digest32,
    opening_state: Digest32,
    closing_state: Digest32,
    material: PhysicalPeriodMaterial,
    mass: PhysicalPeriodMass,
    process_energy: SequenceEnergy,
    settled_intervals: u64,
    logistics_transactions: u64,
    digest: Digest32,
}

impl PhysicalPeriodReceipt {
    pub fn start(&self) -> SimTimeNs { self.start }
    pub fn end(&self) -> SimTimeNs { self.end }
    pub fn at(&self) -> SimTimeNs { self.end }
    pub fn period_id(&self) -> &ReferenceKind { &self.period_id }
    pub fn index(&self) -> u64 { self.index }
    pub fn opening_head(&self) -> Digest32 { self.opening_head }
    pub fn previous(&self) -> Digest32 { self.previous }
    pub fn opening_state(&self) -> Digest32 { self.opening_state }
    pub fn closing_state(&self) -> Digest32 { self.closing_state }
    /// Closing changes accounting/history only, so both native states coincide.
    pub fn before_state(&self) -> Digest32 { self.closing_state }
    pub fn after_state(&self) -> Digest32 { self.closing_state }
    pub fn material(&self) -> &PhysicalPeriodMaterial { &self.material }
    pub fn mass(&self) -> &PhysicalPeriodMass { &self.mass }
    pub fn process_energy(&self) -> &SequenceEnergy { &self.process_energy }
    pub fn energy_scope(&self) -> PeriodEnergyScope { PeriodEnergyScope::ProcessOnly }
    pub fn settled_intervals(&self) -> u64 { self.settled_intervals }
    pub fn logistics_transactions(&self) -> u64 { self.logistics_transactions }
    pub fn digest(&self) -> Digest32 { self.digest }
}

#[derive(Clone, Debug)]
pub(super) struct PhysicalPeriodAccounting {
    start: SimTimeNs,
    opening_head: Digest32,
    opening_state: Digest32,
    layout: Digest32,
    weights: Digest32,
    material: PhysicalPeriodMaterial,
    energy_baseline: SequenceEnergy,
    settled_intervals: u64,
    logistics_transactions: u64,
    closed: History<ReferenceKind>,
    close_eligible: bool,
}

fn add(target: &mut i128, amount: i128) -> Result<(), PeriodAccountingError> {
    *target = target.checked_add(amount).ok_or(PeriodAccountingError::Overflow)?;
    Ok(())
}

fn accumulate(target: &mut ElementInventory, amount: &ElementInventory) -> Result<(), PeriodAccountingError> {
    for (target, amount) in target.atoms_nmol.iter_mut().zip(&amount.atoms_nmol) { add(target, *amount)?; }
    add(&mut target.ash_ug, amount.ash_ug)
}

fn sum<'a>(layout: &ComponentLayout, inventories: impl IntoIterator<Item = &'a StreamInventory>) -> Result<ElementInventory, PeriodAccountingError> {
    let mut result = ElementInventory::default();
    for inventory in inventories {
        accumulate(&mut result, &inventory.elements(layout).map_err(PeriodAccountingError::Inventory)?)?;
    }
    Ok(result)
}

fn residual(opening: i128, imports: i128, exports: i128, sinks: i128, closing: i128) -> Result<i128, PeriodAccountingError> {
    // Difference form avoids overflowing a large opening stock + imports when
    // net throughput and the actual stock change both fit the declared domain.
    let flow = imports.checked_sub(exports).and_then(|v| v.checked_sub(sinks)).ok_or(PeriodAccountingError::Overflow)?;
    let delta = closing.checked_sub(opening).ok_or(PeriodAccountingError::Overflow)?;
    flow.checked_sub(delta).ok_or(PeriodAccountingError::Overflow)
}

fn check_material(material: &PhysicalPeriodMaterial) -> Result<(), PeriodAccountingError> {
    for z in 0..material.opening.atoms_nmol.len() {
        let value = residual(material.opening.atoms_nmol[z], material.imports.atoms_nmol[z],
            material.exports.atoms_nmol[z], material.sinks.atoms_nmol[z], material.closing.atoms_nmol[z])?;
        if value != 0 { return Err(PeriodAccountingError::ElementResidual { atomic_number: z as u8, nmol: value }); }
    }
    let value = residual(material.opening.ash_ug, material.imports.ash_ug, material.exports.ash_ug, material.sinks.ash_ug, material.closing.ash_ug)?;
    if value != 0 { return Err(PeriodAccountingError::AshResidual { micrograms: value }); }
    Ok(())
}

fn mass(weights: &AtomicWeights, material: &PhysicalPeriodMaterial) -> Result<PhysicalPeriodMass, PeriodAccountingError> {
    let derive = |elements| weights.mass_fg(elements).map_err(PeriodAccountingError::Inventory);
    Ok(PhysicalPeriodMass {
        opening_fg: derive(&material.opening)?, imports_fg: derive(&material.imports)?,
        exports_fg: derive(&material.exports)?, sinks_fg: derive(&material.sinks)?, closing_fg: derive(&material.closing)?,
    })
}

fn energy_difference(before: &SequenceEnergy, after: &SequenceEnergy) -> Result<SequenceEnergy, PeriodAccountingError> {
    let difference = |a: i128, b: i128| a.checked_sub(b).ok_or(PeriodAccountingError::Overflow);
    let result = SequenceEnergy {
        boundary_inlet_j: difference(after.boundary_inlet_j, before.boundary_inlet_j)?,
        boundary_outlet_j: difference(after.boundary_outlet_j, before.boundary_outlet_j)?,
        boundary_sink_j: difference(after.boundary_sink_j, before.boundary_sink_j)?,
        opening_holdup_j: before.closing_holdup_j,
        closing_holdup_j: after.closing_holdup_j,
        heat_into_plant_j: difference(after.heat_into_plant_j, before.heat_into_plant_j)?,
        shaft_work_by_plant_j: difference(after.shaft_work_by_plant_j, before.shaft_work_by_plant_j)?,
        residual_j: difference(after.residual_j, before.residual_j)?,
        cumulative_abs_residual_j: difference(after.cumulative_abs_residual_j, before.cumulative_abs_residual_j)?,
    };
    let material_energy = residual(result.opening_holdup_j, result.boundary_inlet_j,
        result.boundary_outlet_j, result.boundary_sink_j, result.closing_holdup_j)?;
    let actual = material_energy.checked_add(result.heat_into_plant_j)
        .and_then(|value| value.checked_sub(result.shaft_work_by_plant_j)).ok_or(PeriodAccountingError::Overflow)?;
    if actual != result.residual_j || result.cumulative_abs_residual_j < 0 {
        return Err(PeriodAccountingError::ProcessEnergyResidual { reported_j: result.residual_j, actual_j: actual });
    }
    Ok(result)
}

fn encode_elements(bytes: &mut Encoder, material: &ElementInventory) {
    for value in material.atoms_nmol { bytes.field(&value.to_le_bytes()); }
    bytes.field(&material.ash_ug.to_le_bytes());
}

fn encode_material(bytes: &mut Encoder, material: &PhysicalPeriodMaterial) {
    let PhysicalPeriodMaterial { opening, imports, exports, sinks, closing } = material;
    for value in [opening, imports, exports, sinks, closing] { encode_elements(bytes, value); }
}

fn encode_energy(bytes: &mut Encoder, energy: &SequenceEnergy) {
    for value in [energy.boundary_inlet_j, energy.boundary_outlet_j, energy.boundary_sink_j,
        energy.opening_holdup_j, energy.closing_holdup_j, energy.heat_into_plant_j,
        energy.shaft_work_by_plant_j, energy.residual_j, energy.cumulative_abs_residual_j] { bytes.field(&value.to_le_bytes()); }
}

impl PhysicalPeriodAccounting {
    fn digest(&self) -> Digest32 {
        // A new field does not compile until it is named here (RC-28).
        let Self { start, opening_head, opening_state, layout, weights, material, energy_baseline, settled_intervals, logistics_transactions, closed, close_eligible } = self;
        let mut bytes = Encoder::new();
        bytes.field(&start.0.to_le_bytes());
        for value in [opening_head, opening_state, layout, weights] { bytes.field(value.as_bytes()); }
        encode_material(&mut bytes, material);
        encode_energy(&mut bytes, energy_baseline);
        bytes.field(&settled_intervals.to_le_bytes());
        bytes.field(&logistics_transactions.to_le_bytes());
        bytes.field(&[u8::from(*close_eligible)]);
        closed.write(&mut bytes);
        Digest32::of("forl.world.physical-accounting-state.provisional.v2", &bytes.into_bytes())
    }
}

impl OperationalState<'_> {
    fn period_context(&self, context: PeriodContext<'_>) -> Result<(), PeriodAccountingError> {
        if context.layout.digest() != self.farm.layout_digest() || context.layout.digest() != self.process.layout_digest() {
            return Err(PeriodAccountingError::ContextLayoutMismatch);
        }
        if context.weights.digest() != self.farm.weights_digest() || context.weights.digest() != self.process.weights_digest() {
            return Err(PeriodAccountingError::ContextWeightsMismatch);
        }
        Ok(())
    }

    fn period_stock(&self, layout: &ComponentLayout) -> Result<ElementInventory, PeriodAccountingError> {
        sum(layout, self.farm.tanks().values().map(|tank| tank.inventory())
            .chain(self.process.state().holdups.values().flatten().map(|holdup| &holdup.inventory)))
    }

    /// Start at the actual accepted stock and process-energy baseline. Already
    /// settled process history is deliberately excluded; there is no backfill.
    pub fn begin_physical_accounting(
        &mut self, context: PeriodContext<'_>, expected_head: Digest32,
    ) -> Result<PhysicalAccountingStart, PeriodAccountingError> {
        if expected_head != self.head { return Err(PeriodAccountingError::HeadMismatch { expected: self.head, actual: expected_head }); }
        if self.period_accounting.is_some() { return Err(PeriodAccountingError::AlreadyActive); }
        self.period_context(context)?;
        let opening = self.period_stock(context.layout)?;
        let material = PhysicalPeriodMaterial { opening: opening.clone(), closing: opening.clone(), ..PhysicalPeriodMaterial::default() };
        mass(context.weights, &material)?;
        let mut accounting = PhysicalPeriodAccounting {
            start: self.now(), opening_head: self.head, opening_state: self.digest,
            layout: context.layout.digest(), weights: context.weights.digest(), material,
            energy_baseline: self.process.totals().energy.clone(), settled_intervals: 0,
            logistics_transactions: 0, closed: History::new("forl.world.closed-periods.provisional.v1"), close_eligible: true,
        };
        let mut bytes = Encoder::new();
        bytes.field(accounting.digest().as_bytes());
        bytes.field(self.reference().0.as_bytes());
        let receipt = PhysicalAccountingStart { at: self.now(), previous: self.head, state: self.digest, opening,
            digest: Digest32::of("forl.world.physical-accounting-start.provisional.v1", &bytes.into_bytes()) };
        accounting.opening_head = receipt.digest;
        self.period_accounting = Some(accounting);
        self.head = receipt.digest;
        Ok(receipt)
    }

    pub fn physical_accounting_digest(&self) -> Option<Digest32> {
        self.period_accounting.as_ref().map(PhysicalPeriodAccounting::digest)
    }

    /// Close the preceding half-open period before any same-time discrete
    /// native effect, then start the next contiguous period at this stock.
    /// A failed close changes neither accounting nor native history.
    pub fn close_physical_period(
        &mut self, context: PeriodContext<'_>, operation: PhysicalCloseOperation,
    ) -> Result<PhysicalPeriodReceipt, PeriodAccountingError> {
        use PeriodAccountingError::*;
        if operation.at != self.now() { return Err(TimeMismatch { expected: self.now(), actual: operation.at }); }
        if operation.expected_head != self.head { return Err(HeadMismatch { expected: self.head, actual: operation.expected_head }); }
        self.period_context(context)?;
        let accounting = self.period_accounting.as_ref().ok_or(NotActive)?;
        if accounting.closed.contains_key(&operation.period_id) { return Err(DuplicatePeriod(operation.period_id)); }
        if operation.at <= accounting.start { return Err(InvalidPeriod { start: accounting.start, end: operation.at }); }
        if !accounting.close_eligible { return Err(LateClose { at: operation.at }); }
        if self.period_stock(context.layout)? != accounting.material.closing { return Err(StockMismatch); }
        check_material(&accounting.material)?;
        let mass = mass(context.weights, &accounting.material)?;
        let process_energy = energy_difference(&accounting.energy_baseline, &self.process.totals().energy)?;
        let index = u64::try_from(accounting.closed.len()).map_err(|_| Overflow)?.checked_add(1).ok_or(Overflow)?;
        let mut bytes = Encoder::new();
        bytes.field(accounting.digest().as_bytes());
        bytes.field(&operation.at.0.to_le_bytes());
        bytes.field(operation.period_id.as_str().as_bytes());
        bytes.field(&index.to_le_bytes());
        for value in [self.head, self.digest, self.process.graph_digest(), self.process.kernel_digest(), self.reference().0] { bytes.field(value.as_bytes()); }
        encode_material(&mut bytes, &accounting.material);
        for value in [mass.opening_fg, mass.imports_fg, mass.exports_fg, mass.sinks_fg, mass.closing_fg] { bytes.field(&value.to_le_bytes()); }
        bytes.field(b"energy-scope:process-only");
        encode_energy(&mut bytes, &process_energy);
        let receipt = PhysicalPeriodReceipt {
            start: accounting.start, end: operation.at, period_id: operation.period_id.clone(), index,
            opening_head: accounting.opening_head, previous: self.head, opening_state: accounting.opening_state,
            closing_state: self.digest, material: accounting.material.clone(), mass, process_energy,
            settled_intervals: accounting.settled_intervals, logistics_transactions: accounting.logistics_transactions,
            digest: Digest32::of("forl.world.physical-period-close.provisional.v1", &bytes.into_bytes()),
        };
        let closing = accounting.material.closing.clone();
        let mut next = accounting.clone();
        next.start = operation.at;
        next.opening_head = receipt.digest;
        next.opening_state = self.digest;
        next.material = PhysicalPeriodMaterial { opening: closing.clone(), closing, ..PhysicalPeriodMaterial::default() };
        next.energy_baseline = self.process.totals().energy.clone();
        next.settled_intervals = 0;
        next.logistics_transactions = 0;
        next.closed.insert(operation.period_id, ());
        self.period_accounting = Some(next);
        self.head = receipt.digest;
        Ok(receipt)
    }

    /// Stage only actual external crossings, before publishing physical state.
    /// Native boundary audits are retained separately and are not replaced.
    #[allow(
        clippy::too_many_arguments,
        reason = "each argument is a separate declared input of the operation"
    )]
    pub(super) fn stage_period_material(
        &self, context: PeriodContext<'_>, opening: &[StreamInventory], closing: &[StreamInventory],
        imports: &[StreamInventory], exports: &[StreamInventory], sinks: &[StreamInventory],
        interval: bool,
    ) -> Result<Option<PhysicalPeriodAccounting>, PeriodAccountingError> {
        let Some(mut next) = self.period_accounting.clone() else { return Ok(None); };
        if next.layout != context.layout.digest() { return Err(PeriodAccountingError::ContextLayoutMismatch); }
        if next.weights != context.weights.digest() { return Err(PeriodAccountingError::ContextWeightsMismatch); }
        if next.material.closing != sum(context.layout, opening)? { return Err(PeriodAccountingError::StockMismatch); }
        accumulate(&mut next.material.imports, &sum(context.layout, imports)?)?;
        accumulate(&mut next.material.exports, &sum(context.layout, exports)?)?;
        accumulate(&mut next.material.sinks, &sum(context.layout, sinks)?)?;
        next.material.closing = sum(context.layout, closing)?;
        check_material(&next.material)?;
        mass(context.weights, &next.material)?;
        next.close_eligible = interval;
        if interval { next.settled_intervals = next.settled_intervals.checked_add(1).ok_or(PeriodAccountingError::Overflow)?; }
        else { next.logistics_transactions = next.logistics_transactions.checked_add(1).ok_or(PeriodAccountingError::Overflow)?; }
        Ok(Some(next))
    }

    /// Call only at successful publication of a discrete native effect. A later
    /// Class-0 close at this same instant cannot absorb that effect unnoticed.
    pub(crate) fn note_boundary_effect(&mut self) {
        if let Some(accounting) = &mut self.period_accounting { accounting.close_eligible = false; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::past;

    /// The names of the closed periods are under the digest of the accounting by themselves (RC-18.4). In a season the opening head knows
    /// them as well.
    #[test]
    fn every_closed_period_counts() {
        let of = |text: &str| Digest32::of("test.rc-18.4", text.as_bytes());
        let accounting = PhysicalPeriodAccounting {
            start: SimTimeNs(0), opening_head: of("head"), opening_state: of("state"), layout: of("layout"), weights: of("weights"),
            material: PhysicalPeriodMaterial::default(), energy_baseline: SequenceEnergy::default(), settled_intervals: 0,
            logistics_transactions: 0, closed: History::new("forl.world.closed-periods.provisional.v1"), close_eligible: true,
        };
        past::counts(&accounting, PhysicalPeriodAccounting::digest, |accounting| &mut accounting.closed, 3, |n| {
            (ReferenceKind::parse(&format!("period-{n}")).unwrap(), ())
        });
    }
}
