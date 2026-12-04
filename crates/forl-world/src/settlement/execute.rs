use super::{
    ChargeReceipt, IntervalOperation, OperationalState, ProductDestination, RundownReceipt,
    SettlementContext, SettlementError, SettlementReceipt, SettlementResult, TankCharge, identity,
};
use forl_flowsheet::network::{
    Digest32, EnergyReferenceMismatch, FlowEnthalpyPort, ProcessStream, StreamInventory,
    TotalEnthalpy, UnitId, UnitKernel,
};
use forl_flowsheet::settlement::{IntegerApportioner, InventoryBoundary};
use forl_flowsheet::{AdvanceError, Port, StepContext};
use forl_tankage::{ReceiptInput, TankContents, TankId};
use std::collections::{BTreeMap, BTreeSet};

impl OperationalState<'_> {
    /// Settle one complete interval before publishing either process state or
    /// tank stocks. Draws occur at start; all product rundowns occur at end.
    ///
    /// The caloric callback must be pure, deterministic and bound by the declared
    /// enthalpy_model. It evaluates the actual integer withdrawal and may not
    /// replace that material. Kernel/callback external side effects cannot be
    /// rolled back by an in-memory candidate transaction and violate this API's
    /// contract. Work spent on rejected process trials remains charged.
    ///
    /// Process cards, graph structure, layout and weights remain pinned by the
    /// admitted FlowsheetSequence. A different operating mode requires an
    /// explicit accepted boundary transition; no automatic repinning occurs.
    pub fn settle<E, F>(
        &mut self,
        context: SettlementContext<'_>,
        mut operation: IntervalOperation,
        kernels: &BTreeMap<UnitId, &dyn UnitKernel<Error = E>>,
        mut enthalpy_for_charge: F,
    ) -> Result<SettlementResult, SettlementError<E>>
    where
        F: FnMut(&TankCharge, &StreamInventory) -> Result<TotalEnthalpy, E>,
    {
        use SettlementError::*;
        if operation.start != self.now() {
            return Err(StartMismatch {
                expected: self.now(),
                actual: operation.start,
            });
        }
        if operation.end <= operation.start {
            return Err(InvalidInterval {
                start: operation.start,
                end: operation.end,
            });
        }
        if context.layout.digest() != self.farm.layout_digest() {
            return Err(ContextLayoutMismatch);
        }
        if context.weights.digest() != self.farm.weights_digest() {
            return Err(ContextWeightsMismatch);
        }
        let reference = self.reference();
        if context.graph.reference() != reference {
            return Err(Reference(EnergyReferenceMismatch {
                expected: reference,
                actual: context.graph.reference(),
            }));
        }

        // Preflight complete maps before evaluating any physical work. Sorting
        // prevents request order from changing native movement witnesses.
        operation.charges.sort_by(|a, b| a.feed.cmp(&b.feed));
        operation
            .product_routes
            .sort_by(|a, b| a.product.cmp(&b.product));
        let mut feeds_seen = BTreeSet::new();
        for feed in operation.external_feeds.keys() {
            if !context.graph.feed_ports().contains(feed) {
                return Err(UnexpectedFeed(feed.clone()));
            }
            feeds_seen.insert(feed.clone());
        }
        let mut tanks_seen = BTreeSet::new();
        for charge in &operation.charges {
            if !context.graph.feed_ports().contains(&charge.feed) {
                return Err(UnexpectedFeed(charge.feed.clone()));
            }
            if !feeds_seen.insert(charge.feed.clone()) {
                return Err(DuplicateFeed(charge.feed.clone()));
            }
            if !tanks_seen.insert(charge.tank.clone()) {
                return Err(DuplicateSourceTank(charge.tank.clone()));
            }
            if self.farm.tank(&charge.tank).is_none() {
                return Err(UnknownTank(charge.tank.clone()));
            }
        }
        for feed in context.graph.feed_ports() {
            if !feeds_seen.contains(feed) {
                return Err(MissingFeed(feed.clone()));
            }
        }
        let mut products_seen = BTreeSet::new();
        for route in &operation.product_routes {
            if !context.graph.product_ports().contains(&route.product) {
                return Err(UnexpectedProduct(route.product.clone()));
            }
            if !products_seen.insert(route.product.clone()) {
                return Err(DuplicateProduct(route.product.clone()));
            }
            if let ProductDestination::Tank { tank, .. } = &route.destination
                && self.farm.tank(tank).is_none()
            {
                return Err(UnknownTank(tank.clone()));
            }
        }
        for product in context.graph.product_ports() {
            if !products_seen.contains(product) {
                return Err(MissingProduct(product.clone()));
            }
        }

        let operation_digest =
            identity::operation(&operation, &context, reference).map_err(Reference)?;
        let mut farm = self.farm.clone();
        let mut process = self.process.clone();
        let mut feeds = operation.external_feeds.clone();
        let mut charges = Vec::with_capacity(operation.charges.len());
        for charge in &operation.charges {
            let withdrawal = match charge.required_spec {
                None => farm.withdraw(
                    &charge.tank,
                    operation.start,
                    charge.fraction,
                    &IntegerApportioner,
                ),
                Some(spec) => farm.withdraw_covered(
                    &charge.tank,
                    operation.start,
                    charge.fraction,
                    spec,
                    &IntegerApportioner,
                ),
            }
            .map_err(|source| Movement {
                feed: charge.feed.clone(),
                source,
            })?;
            let enthalpy = enthalpy_for_charge(charge, withdrawal.contents.inventory())
                .map_err(|source| ChargeEnthalpy {
                    feed: charge.feed.clone(),
                    source,
                })?;
            enthalpy.flow_enthalpy_on(reference).map_err(Reference)?;
            feeds.insert(
                charge.feed.clone(),
                ProcessStream {
                    inventory: withdrawal.contents.inventory().clone(),
                    enthalpy,
                },
            );
            charges.push(ChargeReceipt {
                feed: charge.feed.clone(),
                tank: charge.tank.clone(),
                withdrawal,
                enthalpy,
            });
        }

        let SettlementContext {
            graph,
            layout,
            weights,
            max_passes,
            meter,
            energy_budget,
        } = context;
        let accepted = process
            .advance(
                graph,
                operation.end,
                StepContext {
                    step: operation.start,
                    layout,
                    weights,
                    feeds: &feeds,
                    max_passes,
                    meter,
                    energy_budget,
                },
                kernels,
            )
            .map_err(|error| match error {
                AdvanceError::Run(source) => Flowsheet(source),
                AdvanceError::Sequence(source) => Sequence(source),
            })?;
        let flowsheet = accepted.result;

        let mut exports = BTreeMap::new();
        let mut receiving: BTreeMap<TankId, Vec<(Port, ReceiptInput)>> = BTreeMap::new();
        for product in flowsheet.products.keys() {
            if !products_seen.contains(product) {
                return Err(UnexpectedProduct(product.clone()));
            }
        }
        for route in &operation.product_routes {
            let stream = flowsheet
                .products
                .get(&route.product)
                .ok_or_else(|| MissingProduct(route.product.clone()))?;
            match &route.destination {
                ProductDestination::Export => {
                    exports.insert(route.product.clone(), stream.clone());
                }
                ProductDestination::Tank { tank, segregation } => {
                    receiving.entry(tank.clone()).or_default().push((
                        route.product.clone(),
                        ReceiptInput {
                            id: identity::rundown_input(operation_digest, &route.product),
                            segregation: segregation.clone(),
                            // Origin-bearing destinations refuse natively. A
                            // process origin-transfer law is not inferred.
                            contents: TankContents::plain(stream.inventory.clone()),
                        },
                    ));
                }
            }
        }
        let mut rundowns = Vec::with_capacity(receiving.len());
        for (tank, inputs) in receiving {
            let (products, inputs): (Vec<_>, Vec<_>) = inputs.into_iter().unzip();
            let movement = farm
                .receive(&tank, operation.end, inputs)
                .map_err(|source| Tank {
                    tank: tank.clone(),
                    source,
                })?;
            rundowns.push(RundownReceipt {
                tank,
                products,
                movement,
            });
        }

        // This independent boundary sees the complete physical inventories,
        // not the request quantities or intermediate process transfers.
        // Numerical recycle tears are identities/checkpoints, never holdup.
        let opening: Vec<_> = self
            .farm
            .tanks()
            .values()
            .map(|tank| tank.inventory().clone())
            .chain(
                self.process
                    .state()
                    .holdups
                    .values()
                    .flatten()
                    .map(|holdup| holdup.inventory.clone()),
            )
            .collect();
        let closing: Vec<_> = farm
            .tanks()
            .values()
            .map(|tank| tank.inventory().clone())
            .chain(
                process
                    .state()
                    .holdups
                    .values()
                    .flatten()
                    .map(|holdup| holdup.inventory.clone()),
            )
            .collect();
        let inflows: Vec<_> = operation
            .external_feeds
            .values()
            .map(|stream| stream.inventory.clone())
            .collect();
        let outflows: Vec<_> = exports
            .values()
            .map(|stream| stream.inventory.clone())
            .collect();
        let sinks: Vec<_> = flowsheet
            .units
            .values()
            .flat_map(|output| &output.sinks)
            .map(|stream| stream.inventory.clone())
            .collect();
        let boundary = graph
            .audit_inventory_boundary(
                operation.end,
                layout,
                weights,
                &InventoryBoundary {
                    opening: &opening,
                    closing: &closing,
                    inflows: &inflows,
                    outflows: &outflows,
                    sinks: &sinks,
                },
            )
            .map_err(Boundary)?;
        let period_accounting = self.stage_period_material(
            super::PeriodContext { layout, weights }, &opening, &closing,
            &inflows, &outflows, &sinks, true,
        ).map_err(Accounting)?;

        let after_state = identity::state(&farm, &process);
        let mut receipt = SettlementReceipt {
            start: operation.start,
            end: operation.end,
            sequence: process.steps(),
            previous: self.head,
            before_state: self.digest,
            after_state,
            operation: operation_digest,
            flowsheet: flowsheet.receipt.digest(),
            boundary: boundary.digest,
            enthalpy_model: operation.enthalpy_model,
            // Replaced before any authoritative state is published.
            digest: Digest32::of("forl.world.uncommitted-settlement", b""),
        };
        receipt.digest =
            identity::receipt(&receipt, reference, &charges, &rundowns, &exports)
                .map_err(Reference)?;

        // No fallible work follows publication of the complete checkpoint.
        self.farm = farm;
        self.process = process;
        self.period_accounting = period_accounting;
        self.digest = after_state;
        self.head = receipt.digest();
        Ok(SettlementResult {
            flowsheet,
            exports,
            charges,
            rundowns,
            boundary,
            receipt,
        })
    }
}
