//! Finite carrier lots delivered through the native plant boundary.
//!
//! The carrier position remains exogenous to the plant: its discharged stocks
//! are plant imports. This adapter independently closes the carrier inventory,
//! then submits those exact parcels to one native n-ary receiving transaction.
//! Both states publish together. It supplies no carrier hydraulics, custody
//! authority, nomination economics or whole-company inventory claim.

use crate::{BoundaryContext, BoundaryError, BoundaryOperation, BoundaryResult,
    OperationalState, TankArrival};
use forl_flowsheet::network::{Digest32, Encoder, SimTimeNs};
use forl_flowsheet::settlement::{ApportionmentError, ApportionmentReceipt,
    IntegerApportioner, InventoryBoundary, MaterialBoundaryError, MaterialClosure};
use forl_tankage::{DrawFraction, ReferenceKind, TankId};
use forl_tankage::linefill::{LinefillDischarge, LinefillMovementError, LinefillPosition};
use std::collections::BTreeSet;

/// One requested cut of the current FIFO front. The source supplies grade,
/// segregation, origins and actual material; the request cannot replace them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinefillDelivery {
    pub id: ReferenceKind,
    pub tank: TankId,
    pub expected_front: ReferenceKind,
    pub fraction: DrawFraction,
}

/// Deliveries execute in this vector's order. A partial cut leaves the same
/// lot at the front; no later lot may be selected until that front is exhausted.
/// Native fills still merge all actual parcels once per receiving tank.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinefillArrivalOperation {
    pub at: SimTimeNs,
    pub expected_world_head: Digest32,
    pub expected_line_head: Digest32,
    pub deliveries: Vec<LinefillDelivery>,
}

#[derive(Debug)]
pub struct DeliveredLinefill {
    pub id: ReferenceKind,
    pub tank: TankId,
    pub discharge: LinefillDischarge<ApportionmentReceipt>,
}

/// Complete trusted physical evidence. The ordinary native result can be used
/// directly as `OperationalEffect::Logistics`; a driver must retain this
/// adapter's receipt in its own digest so the finite source remains bound.
#[derive(Debug)]
pub struct LinefillArrivalResult {
    pub boundary: BoundaryResult,
    pub deliveries: Vec<DeliveredLinefill>,
    pub carrier: MaterialClosure,
    pub receipt: LinefillArrivalReceipt,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinefillArrivalReceipt {
    at: SimTimeNs,
    before_line: Digest32,
    after_line: Digest32,
    previous_line: Digest32,
    line_head: Digest32,
    native_boundary: Digest32,
    carrier_boundary: Digest32,
    operation: Digest32,
    digest: Digest32,
}

impl LinefillArrivalReceipt {
    pub fn at(&self) -> SimTimeNs { self.at }
    pub fn before_line(&self) -> Digest32 { self.before_line }
    pub fn after_line(&self) -> Digest32 { self.after_line }
    pub fn previous_line(&self) -> Digest32 { self.previous_line }
    pub fn line_head(&self) -> Digest32 { self.line_head }
    pub fn native_boundary(&self) -> Digest32 { self.native_boundary }
    pub fn carrier_boundary(&self) -> Digest32 { self.carrier_boundary }
    pub fn operation(&self) -> Digest32 { self.operation }
    pub fn digest(&self) -> Digest32 { self.digest }
}

#[derive(Debug)]
pub enum LinefillArrivalError {
    TimeMismatch { expected: SimTimeNs, actual: SimTimeNs },
    StaleWorldHead { expected: Digest32, actual: Digest32 },
    StaleLineHead { expected: Digest32, actual: Digest32 },
    ContextLayoutMismatch,
    ContextWeightsMismatch,
    EmptyOperation,
    TooManyDeliveries { count: usize, maximum: usize },
    DuplicateDelivery(ReferenceKind),
    /// A remembered carrier discharge is evidence, not another material parcel.
    ReplayedDelivery(ReferenceKind),
    EmptyDelivery(ReferenceKind),
    CarrierMovement {
        id: ReferenceKind,
        source: LinefillMovementError<ApportionmentError>,
    },
    CarrierBoundary(MaterialBoundaryError),
    Plant(BoundaryError),
}

fn operation_digest(operation: &LinefillArrivalOperation, context: &BoundaryContext<'_>) -> Digest32 {
    let mut bytes = Encoder::new();
    bytes.field(&operation.at.0.to_le_bytes());
    for digest in [operation.expected_world_head, operation.expected_line_head,
        context.graph.digest(), context.graph.kernel_digest(), context.layout.digest(),
        context.weights.digest()]
    {
        bytes.field(digest.as_bytes());
    }
    bytes.field(&(operation.deliveries.len() as u64).to_le_bytes());
    for delivery in &operation.deliveries {
        bytes.field(delivery.id.as_str().as_bytes());
        bytes.field(delivery.tank.as_str().as_bytes());
        bytes.field(delivery.expected_front.as_str().as_bytes());
        bytes.field(&delivery.fraction.withdraw_weight().to_le_bytes());
        bytes.field(&delivery.fraction.retained_weight().to_le_bytes());
    }
    Digest32::of("forl.world.linefill-arrival-operation.provisional.v1", &bytes.into_bytes())
}

impl OperationalState<'_> {
    /// Deliver actual FIFO stock atomically with native receiving.
    ///
    /// This helper stages both mutable states even outside the scheduler. A
    /// missing/ineligible front, replay, failed split, receiving refusal or
    /// either material audit leaves both inputs unchanged. It does not retain
    /// mutable aliases or call external code. Within an OperationalDriver,
    /// keep the line in the driver's clone so a later event's failure also
    /// restores the carrier position, preceding physical interval and queue.
    pub fn settle_linefill_arrivals(
        &mut self,
        line: &mut LinefillPosition<'_>,
        context: BoundaryContext<'_>,
        operation: LinefillArrivalOperation,
    ) -> Result<LinefillArrivalResult, LinefillArrivalError> {
        use LinefillArrivalError::*;
        if operation.at != self.now() {
            return Err(TimeMismatch { expected: self.now(), actual: operation.at });
        }
        if operation.expected_world_head != self.head() {
            return Err(StaleWorldHead { expected: self.head(), actual: operation.expected_world_head });
        }
        if operation.expected_line_head != line.head() {
            return Err(StaleLineHead { expected: line.head(), actual: operation.expected_line_head });
        }
        if context.layout.digest() != line.layout_digest() {
            return Err(ContextLayoutMismatch);
        }
        if context.weights.digest() != line.weights_digest() {
            return Err(ContextWeightsMismatch);
        }
        if operation.deliveries.is_empty() {
            return Err(EmptyOperation);
        }
        if operation.deliveries.len() > line.operation_capacity() {
            return Err(TooManyDeliveries {
                count: operation.deliveries.len(), maximum: line.operation_capacity(),
            });
        }
        let mut ids = BTreeSet::new();
        for delivery in &operation.deliveries {
            if !ids.insert(delivery.id.clone()) {
                return Err(DuplicateDelivery(delivery.id.clone()));
            }
        }

        let operation_hash = operation_digest(&operation, &context);
        let opening: Vec<_> = line.lots().iter()
            .map(|lot| lot.contents().inventory().clone()).collect();
        let before_line = line.digest();
        let previous_line = line.head();
        let mut candidate_line = line.clone();
        let mut candidate_world = self.clone();
        let mut deliveries = Vec::with_capacity(operation.deliveries.len());
        let mut arrivals = Vec::with_capacity(operation.deliveries.len());
        for delivery in operation.deliveries {
            let opening_mass = candidate_line.mass_fg();
            let discharge = candidate_line.drain_front(operation.at, &delivery.id,
                &delivery.expected_front, delivery.fraction, &IntegerApportioner,
                ApportionmentReceipt::digest)
                .map_err(|source| CarrierMovement { id: delivery.id.clone(), source })?;
            if discharge.replayed {
                return Err(ReplayedDelivery(delivery.id));
            }
            let parcel = discharge.parcel.as_ref()
                .ok_or_else(|| EmptyDelivery(delivery.id.clone()))?;
            if candidate_line.mass_fg() >= opening_mass {
                return Err(EmptyDelivery(delivery.id));
            }
            arrivals.push(TankArrival {
                id: delivery.id.clone(), tank: delivery.tank.clone(),
                segregation: parcel.segregation.clone(), contents: parcel.contents.clone(),
            });
            deliveries.push(DeliveredLinefill { id: delivery.id, tank: delivery.tank, discharge });
        }
        let closing: Vec<_> = candidate_line.lots().iter()
            .map(|lot| lot.contents().inventory().clone()).collect();
        let discharged: Vec<_> = arrivals.iter()
            .map(|arrival| arrival.contents.inventory().clone()).collect();
        let carrier = context.graph.audit_inventory_boundary(operation.at,
            context.layout, context.weights, &InventoryBoundary {
                opening: &opening, closing: &closing, inflows: &[],
                outflows: &discharged, sinks: &[],
            }).map_err(CarrierBoundary)?;
        let boundary = candidate_world.settle_boundary(context, BoundaryOperation {
            at: operation.at, expected_head: operation.expected_world_head,
            receipts: arrivals, draws: Vec::new(),
        }).map_err(Plant)?;

        let mut receipt = LinefillArrivalReceipt {
            at: operation.at, before_line, after_line: candidate_line.digest(),
            previous_line, line_head: candidate_line.head(),
            native_boundary: boundary.receipt.digest(), carrier_boundary: carrier.digest,
            operation: operation_hash,
            digest: Digest32::of("forl.world.uncommitted-linefill-arrival", b""),
        };
        let mut bytes = Encoder::new();
        bytes.field(&receipt.at.0.to_le_bytes());
        for digest in [receipt.before_line, receipt.after_line, receipt.previous_line,
            receipt.line_head, receipt.native_boundary, receipt.carrier_boundary, receipt.operation]
        {
            bytes.field(digest.as_bytes());
        }
        bytes.field(&(deliveries.len() as u64).to_le_bytes());
        for delivery in &deliveries {
            bytes.field(delivery.id.as_str().as_bytes());
            bytes.field(delivery.tank.as_str().as_bytes());
            bytes.field(delivery.discharge.receipt.digest().as_bytes());
            // Every admitted delivery above has one positive physical parcel.
            // Bind its public lot metadata as well as its full material/origins.
            if let Some(parcel) = &delivery.discharge.parcel {
                bytes.field(parcel.lot.as_str().as_bytes());
                bytes.field(parcel.grade.as_str().as_bytes());
                bytes.field(parcel.segregation.as_str().as_bytes());
                bytes.field(&[u8::from(parcel.transmix)]);
                bytes.field(parcel.contents.digest().as_bytes());
            }
            for proofs in [&delivery.discharge.material_receipts, &delivery.discharge.origin_receipts] {
                bytes.field(&(proofs.len() as u64).to_le_bytes());
                for proof in proofs { bytes.field(proof.digest().as_bytes()); }
            }
        }
        receipt.digest = Digest32::of("forl.world.linefill-arrival-receipt.provisional.v1", &bytes.into_bytes());

        // No fallible work or external effects follow the joint publication.
        *line = candidate_line;
        *self = candidate_world;
        Ok(LinefillArrivalResult { boundary, deliveries, carrier, receipt })
    }
}
