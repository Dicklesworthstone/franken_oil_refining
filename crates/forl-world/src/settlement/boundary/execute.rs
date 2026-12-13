use super::{
    BoundaryContext, BoundaryDestination, BoundaryDrawReceipt, BoundaryError,
    BoundaryFillReceipt, BoundaryOperation, BoundaryReceipt, BoundaryResult, identity,
};
use crate::settlement::{OperationalState, identity as state_identity};
use forl_flowsheet::network::{Digest32, SimTimeNs};
use forl_flowsheet::settlement::{IntegerApportioner, InventoryBoundary};
use forl_tankage::{MovementReceipt, ReceiptInput, TankError, TankFarm, TankId, TankService};
use std::collections::{BTreeMap, BTreeSet};

impl<'a> OperationalState<'a> {
    /// Atomically settle real logistics after the physical interval ending at
    /// `operation.at`. All draws see opening stock; only after every draw do
    /// arrivals and internal transfers reach each destination in one n-ary fill.
    /// Process time, numerical state, budgets and cumulative totals are unchanged.
    pub fn settle_boundary(
        &mut self,
        context: BoundaryContext<'_>,
        operation: BoundaryOperation,
    ) -> Result<BoundaryResult, BoundaryError> {
        self.settle_boundary_with(context, operation, None, |farm, tank, at, inputs| {
            let movement = farm.receive(tank, at, inputs)
                .map_err(|source| BoundaryError::Tank { tank: tank.clone(), source })?;
            Ok((movement, None))
        })
    }

    pub(super) fn settle_boundary_with<E: From<BoundaryError>>(
        &mut self,
        context: BoundaryContext<'_>,
        mut operation: BoundaryOperation,
        mut crude_screens: Option<BTreeMap<TankId, Digest32>>,
        mut receive: impl FnMut(&mut TankFarm<'a>, &TankId, SimTimeNs, Vec<ReceiptInput>)
            -> Result<(MovementReceipt, Option<Digest32>), E>,
    ) -> Result<BoundaryResult, E> {
        use BoundaryError::*;
        if operation.at != self.now() {
            return Err(TimeMismatch { expected: self.now(), actual: operation.at }.into());
        }
        if operation.expected_head != self.head {
            return Err(StaleHead { expected: self.head, actual: operation.expected_head }.into());
        }
        if context.graph.digest() != self.process.graph_digest()
            || context.graph.kernel_digest() != self.process.kernel_digest()
        {
            return Err(ContextGraphMismatch.into());
        }
        if context.layout.digest() != self.farm.layout_digest() {
            return Err(ContextLayoutMismatch.into());
        }
        if context.weights.digest() != self.farm.weights_digest() {
            return Err(ContextWeightsMismatch.into());
        }
        if operation.receipts.is_empty() && operation.draws.is_empty() {
            return Err(EmptyOperation.into());
        }

        operation.receipts.sort_by(|a, b| a.id.cmp(&b.id));
        operation.draws.sort_by(|a, b| a.id.cmp(&b.id));
        let mut identities = BTreeSet::new();
        for arrival in &operation.receipts {
            if !identities.insert(arrival.id.clone()) {
                return Err(DuplicateMovement(arrival.id.clone()).into());
            }
            if self.farm.tank(&arrival.tank).is_none() {
                return Err(UnknownTank(arrival.tank.clone()).into());
            }
        }
        let mut sources = BTreeSet::new();
        for draw in &operation.draws {
            if !identities.insert(draw.id.clone()) {
                return Err(DuplicateMovement(draw.id.clone()).into());
            }
            if !sources.insert(draw.source.clone()) {
                return Err(DuplicateSourceTank(draw.source.clone()).into());
            }
            let source = self.farm.tank(&draw.source)
                .ok_or_else(|| UnknownTank(draw.source.clone()))?;
            match &draw.destination {
                BoundaryDestination::Tank(destination) => {
                    if destination == &draw.source {
                        return Err(Tank {
                            tank: destination.clone(),
                            source: TankError::SameTankTransfer(destination.clone()),
                        }.into());
                    }
                    if self.farm.tank(destination).is_none() {
                        return Err(UnknownTank(destination.clone()).into());
                    }
                }
                BoundaryDestination::Export => {
                    if source.spec().service == TankService::Product
                        && draw.required_spec.is_none()
                    {
                        return Err(ProductReleaseRequired(draw.source.clone()).into());
                    }
                }
            }
        }

        let operation_digest = identity::operation(&operation, &context);
        let mut farm = self.farm.clone();
        let mut receiving = BTreeMap::<_, Vec<ReceiptInput>>::new();
        let mut exports = BTreeMap::new();
        let mut draws = Vec::with_capacity(operation.draws.len());

        // Every source is distinct. Staging all source withdrawals before fills
        // means no same-tick arrival or cyclic transfer can fund another draw.
        for draw in &operation.draws {
            let segregation = self.farm.tank(&draw.source)
                .ok_or_else(|| UnknownTank(draw.source.clone()))?
                .spec().segregation.clone();
            let withdrawal = match draw.required_spec {
                Some(spec) => farm.withdraw_covered(
                    &draw.source, operation.at, draw.fraction, spec, &IntegerApportioner,
                ),
                None => farm.withdraw(
                    &draw.source, operation.at, draw.fraction, &IntegerApportioner,
                ),
            }.map_err(|source| Movement { id: draw.id.clone(), source })?;
            match &draw.destination {
                BoundaryDestination::Tank(tank) => {
                    receiving.entry(tank.clone()).or_default().push(ReceiptInput {
                        id: draw.id.clone(), segregation,
                        contents: withdrawal.contents.clone(),
                    });
                }
                BoundaryDestination::Export => {
                    exports.insert(draw.id.clone(), withdrawal.contents.clone());
                }
            }
            draws.push(BoundaryDrawReceipt {
                id: draw.id.clone(), source: draw.source.clone(),
                destination: draw.destination.clone(), withdrawal,
            });
        }
        for arrival in &operation.receipts {
            receiving.entry(arrival.tank.clone()).or_default().push(ReceiptInput {
                id: arrival.id.clone(), segregation: arrival.segregation.clone(),
                contents: arrival.contents.clone(),
            });
        }
        let mut receipts = Vec::with_capacity(receiving.len());
        for (tank, mut inputs) in receiving {
            inputs.sort_by(|a, b| a.id.cmp(&b.id));
            let identities = inputs.iter().map(|input| input.id.clone()).collect();
            let (movement, screen) = receive(&mut farm, &tank, operation.at, inputs)?;
            if let (Some(screens), Some(evidence)) = (&mut crude_screens, screen) {
                screens.insert(tank.clone(), evidence);
            }
            receipts.push(BoundaryFillReceipt { tank, inputs: identities, movement });
        }

        // All physical process holdups are unchanged but explicitly inside the
        // surrounding boundary. Numerical recycle guesses are never inventory.
        let opening: Vec<_> = self.farm.tanks().values()
            .map(|tank| tank.inventory().clone())
            .chain(self.process.state().holdups.values().flatten()
                .map(|holdup| holdup.inventory.clone()))
            .collect();
        let closing: Vec<_> = farm.tanks().values()
            .map(|tank| tank.inventory().clone())
            .chain(self.process.state().holdups.values().flatten()
                .map(|holdup| holdup.inventory.clone()))
            .collect();
        let inflows: Vec<_> = operation.receipts.iter()
            .map(|arrival| arrival.contents.inventory().clone()).collect();
        let outflows: Vec<_> = exports.values()
            .map(|contents| contents.inventory().clone()).collect();
        let boundary = context.graph.audit_inventory_boundary(
            operation.at, context.layout, context.weights,
            &InventoryBoundary {
                opening: &opening, closing: &closing,
                inflows: &inflows, outflows: &outflows, sinks: &[],
            },
        ).map_err(Boundary)?;
        let period_accounting = self.stage_period_material(
            crate::settlement::PeriodContext { layout: context.layout, weights: context.weights },
            &opening, &closing, &inflows, &outflows, &[], false,
        ).map_err(Accounting)?;
        let after_state = state_identity::state(&farm, &self.process);
        let mut receipt = BoundaryReceipt {
            at: operation.at, previous: self.head,
            before_state: self.digest, after_state,
            operation: operation_digest, boundary: boundary.digest, crude_screens,
            digest: Digest32::of("forl.world.uncommitted-boundary", b""),
        };
        receipt.digest = identity::receipt(&receipt, &draws, &receipts, &exports);

        // No fallible work follows publication. The unchanged process sequence
        // retains its cursor, holdups, numerical checkpoint and cumulative audit.
        self.farm = farm;
        self.period_accounting = period_accounting;
        self.digest = after_state;
        self.head = receipt.digest();
        Ok(BoundaryResult { draws, receipts, exports, boundary, receipt })
    }
}
