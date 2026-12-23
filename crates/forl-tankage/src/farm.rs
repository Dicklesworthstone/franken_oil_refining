use crate::model::AdmittedSpec;
use crate::{
    AtomicWeights, ComponentIx, ComponentLayout, CoverageVerdict, Digest32, DrawFraction,
    ExactApportioner, InventoryError, MovementError, MovementKind, MovementReceipt, OriginBudget,
    OriginInflow, OriginPolicy, OriginVec, ReceiptInput, RecipientWeight, ReferenceKind,
    ReleaseCoverage, SegClassId, SegregationRegistry, SimTimeNs, StreamInventory, Tank,
    TankAvailability, TankContents, TankError, TankId, TankSeed, TankSpec, TauRet, Transfer,
    Withdrawal,
};
use forl_stream::SplitError;
use forl_stream::origin::OriginSplitError;
use forl_types::Encoder;
use std::collections::BTreeMap;

/// Pure in-memory physical state. Cloning stages a larger process transaction;
/// only publishing the accepted clone makes its draws/receipts authoritative.
/// Immutable layout and atomic-weight references cannot change while borrowed.
#[derive(Clone)]
pub struct TankFarm<'a> {
    pub(crate) layout: &'a ComponentLayout,
    pub(crate) weights: &'a AtomicWeights,
    segregation: SegregationRegistry,
    origin_policy: OriginPolicy,
    tau: TauRet,
    origin_budget: OriginBudget,
    pub(crate) tanks: BTreeMap<TankId, Tank>,
    // Applied sample identities are retained even after a later release or
    // quality-generation change. Replaying evidence must not refill coverage.
    pub(crate) quality_releases: BTreeMap<ReferenceKind, Digest32>,
    configuration: Digest32,
}

impl std::fmt::Debug for TankFarm<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TankFarm")
            .field("configuration", &self.configuration)
            .field("tanks", &self.tanks)
            .finish()
    }
}

struct PreparedDraw<R> {
    remaining: Tank,
    moved: TankContents,
    mass_fg: u128,
    material_receipts: Vec<R>,
    origin_receipts: Vec<R>,
}

impl<'a> TankFarm<'a> {
    pub fn new(
        layout: &'a ComponentLayout,
        weights: &'a AtomicWeights,
        segregation: SegregationRegistry,
        origin_policy: OriginPolicy,
        seeds: Vec<TankSeed>,
    ) -> Result<Self, TankError> {
        let (origin_policy, tau, origin_budget) = origin_policy.admit()?;
        let mut farm = Self {
            layout,
            weights,
            segregation,
            origin_policy,
            tau,
            origin_budget,
            tanks: BTreeMap::new(),
            quality_releases: BTreeMap::new(),
            // Replaced below before the admitted farm is returned.
            configuration: Digest32::of("forl.tankage.unadmitted", b""),
        };
        for TankSeed { spec, mut contents } in seeds {
            if farm.tanks.contains_key(&spec.id) {
                return Err(TankError::DuplicateTank(spec.id));
            }
            if spec.envelope.withdrawal_floor_fg() > spec.envelope.maximum_fg {
                return Err(TankError::InvalidEnvelope(spec.id));
            }
            if !farm.segregation.contains(&spec.segregation) {
                return Err(TankError::UnknownSegregationClass(spec.segregation));
            }
            let mass_fg = farm.validate_contents(&spec, &contents)?;
            farm.check_maximum(&spec, mass_fg)?;
            if let Some(origins) = &contents.origins {
                // An initial state obeys the declared retention budget too.
                // Opaque residuals requiring history fail closed in the stream
                // layer; no missing original grade is guessed here.
                let retained = OriginVec::merge_n_ary(&[origins], tau, origin_budget)
                    .map_err(TankError::Origin)?;
                retained
                    .check_mass(&contents.inventory, layout, weights)
                    .map_err(TankError::Origin)?;
                contents.origins = Some(retained);
            }
            let spec = AdmittedSpec::new(spec);
            let mut quality = Encoder::new();
            quality.field(spec.digest().as_bytes());
            quality.field(contents.digest().as_bytes());
            let quality_history = Digest32::of(
                "forl.tankage.quality-genesis.provisional.v1",
                &quality.into_bytes(),
            );
            let availability_history = Digest32::of(
                "forl.tankage.availability-genesis.provisional.v1",
                quality_history.as_bytes(),
            );
            farm.tanks.insert(
                spec.id.clone(),
                Tank {
                    spec,
                    contents,
                    mass_fg,
                    generation: 0,
                    quality_history,
                    coverage: None,
                    modeled_specification: None,
                    availability: TankAvailability::InService,
                    availability_history,
                    last_changed_at: None,
                },
            );
        }
        let mut bytes = Encoder::new();
        bytes.field(layout.digest().as_bytes());
        bytes.field(weights.digest().as_bytes());
        bytes.field(farm.segregation.digest().as_bytes());
        origin_policy.encode(&mut bytes);
        bytes.field(&(farm.tanks.len() as u64).to_le_bytes());
        for tank in farm.tanks.values() {
            bytes.field(tank.spec.digest().as_bytes());
        }
        farm.configuration = Digest32::of(
            "forl.tankage.farm-configuration.provisional.v1",
            &bytes.into_bytes(),
        );
        Ok(farm)
    }

    pub fn configuration_digest(&self) -> Digest32 {
        self.configuration
    }

    pub fn digest(&self) -> Digest32 {
        let mut bytes = Encoder::new();
        bytes.field(self.configuration.as_bytes());
        bytes.field(&(self.tanks.len() as u64).to_le_bytes());
        for tank in self.tanks.values() {
            bytes.field(tank.digest().as_bytes());
        }
        bytes.field(&(self.quality_releases.len() as u64).to_le_bytes());
        for (sample, digest) in &self.quality_releases {
            bytes.field(sample.as_str().as_bytes());
            bytes.field(digest.as_bytes());
        }
        Digest32::of(
            "forl.tankage.farm-state.provisional.v2",
            &bytes.into_bytes(),
        )
    }

    pub fn tank(&self, id: &TankId) -> Option<&Tank> {
        self.tanks.get(id)
    }

    pub fn tanks(&self) -> &BTreeMap<TankId, Tank> {
        &self.tanks
    }

    pub fn origin_policy(&self) -> OriginPolicy {
        self.origin_policy
    }

    pub fn layout_digest(&self) -> Digest32 {
        self.layout.digest()
    }

    pub fn weights_digest(&self) -> Digest32 {
        self.weights.digest()
    }

    fn get(&self, id: &TankId) -> Result<&Tank, TankError> {
        self.tanks
            .get(id)
            .ok_or_else(|| TankError::UnknownTank(id.clone()))
    }

    fn mass(&self, inventory: &StreamInventory) -> Result<u128, TankError> {
        let elements = inventory
            .elements(self.layout)
            .map_err(TankError::Inventory)?;
        let mass = self
            .weights
            .mass_fg(&elements)
            .map_err(TankError::Inventory)?;
        u128::try_from(mass).map_err(|_| TankError::Overflow)
    }

    fn validate_contents(
        &self,
        spec: &TankSpec,
        contents: &TankContents,
    ) -> Result<u128, TankError> {
        if contents.inventory.layout_digest() != self.layout.digest() {
            return Err(TankError::Inventory(InventoryError::LayoutMismatch));
        }
        match (spec.service.tracks_origins(), contents.origins()) {
            (true, None) => return Err(TankError::OriginsRequired(spec.id.clone())),
            (false, Some(_)) => return Err(TankError::OriginsForbidden(spec.id.clone())),
            (_, Some(origins)) => origins
                .check_mass(contents.inventory(), self.layout, self.weights)
                .map_err(TankError::Origin)?,
            (_, None) => {}
        }
        self.mass(contents.inventory())
    }

    fn check_maximum(&self, spec: &TankSpec, mass_fg: u128) -> Result<(), TankError> {
        if mass_fg > spec.envelope.maximum_fg {
            Err(TankError::MaximumMassExceeded {
                tank: spec.id.clone(),
                actual_fg: mass_fg,
                maximum_fg: spec.envelope.maximum_fg,
            })
        } else {
            Ok(())
        }
    }

    pub(crate) fn check_time(tank: &Tank, at: SimTimeNs) -> Result<(), TankError> {
        if let Some(previous) = tank.last_changed_at
            && at < previous
        {
            return Err(TankError::TimeWentBackwards {
                tank: tank.spec.id.clone(),
                previous,
                at,
            });
        }
        Ok(())
    }

    /// Prepare one canonical simultaneous fill without publishing any state.
    fn receive_into(
        &self,
        tank: &Tank,
        at: SimTimeNs,
        inputs: &[(&SegClassId, &TankContents)],
    ) -> Result<Tank, TankError> {
        Self::check_time(tank, at)?;
        let mut added_fg = 0u128;
        for (class, contents) in inputs {
            self.segregation.check(class, &tank.spec.segregation)?;
            added_fg = added_fg
                .checked_add(self.validate_contents(&tank.spec, contents)?)
                .ok_or(TankError::Overflow)?;
        }
        if added_fg == 0 {
            return Ok(tank.clone());
        }
        if tank.availability != TankAvailability::InService {
            return Err(TankError::OutOfService(tank.spec.id.clone()));
        }
        let expected_mass = tank
            .mass_fg
            .checked_add(added_fg)
            .ok_or(TankError::Overflow)?;
        self.check_maximum(&tank.spec, expected_mass)?;
        let contents: Vec<_> = std::iter::once(&tank.contents)
            .chain(inputs.iter().map(|(_, contents)| *contents))
            .collect();
        let inventories: Vec<_> = contents.iter().map(|c| c.inventory.clone()).collect();
        let merged = if tank.spec.service.tracks_origins() {
            let origins = contents
                .iter()
                .map(|contents| {
                    contents
                        .origins()
                        .map(|origins| OriginInflow {
                            origins,
                            residual_history: None,
                        })
                        .ok_or_else(|| TankError::OriginsRequired(tank.spec.id.clone()))
                })
                .collect::<Result<Vec<_>, _>>()?;
            let (inventory, origins) = OriginVec::mix_streams(
                self.layout,
                self.weights,
                &inventories,
                &origins,
                self.tau,
                self.origin_budget,
            )
            .map_err(TankError::Origin)?;
            TankContents::tracked(inventory, origins)
        } else {
            TankContents::plain(
                StreamInventory::mix(self.layout, &inventories).map_err(TankError::Inventory)?,
            )
        };
        let actual_mass = self.validate_contents(&tank.spec, &merged)?;
        if actual_mass != expected_mass {
            return Err(TankError::Overflow);
        }
        let mut result = tank.clone();
        result.contents = merged;
        result.mass_fg = actual_mass;
        result.generation = result
            .generation
            .checked_add(1)
            .ok_or_else(|| TankError::GenerationOverflow(tank.spec.id.clone()))?;
        result.last_changed_at = Some(at);
        let mut quality = Encoder::new();
        quality.field(tank.quality_history.as_bytes());
        quality.field(&result.generation.to_le_bytes());
        quality.field(&at.0.to_le_bytes());
        quality.field(result.contents.digest().as_bytes());
        result.quality_history = Digest32::of(
            "forl.tankage.quality-generation.provisional.v1",
            &quality.into_bytes(),
        );
        // Keep the old release so callers receive StaleGeneration, not a
        // misleading missing-release diagnosis. A fill never refreshes it.
        Ok(result)
    }

    /// Admit one simultaneous external receipt batch. Duplicate IDs in this
    /// call refuse; this physical primitive is not an external idempotency log.
    /// Permuting the batch changes neither the stock nor its movement witness.
    pub fn receive(
        &mut self,
        id: &TankId,
        at: SimTimeNs,
        mut inputs: Vec<ReceiptInput>,
    ) -> Result<MovementReceipt, TankError> {
        let tank = self.get(id)?;
        inputs.sort_by(|a, b| a.id.cmp(&b.id));
        for pair in inputs.windows(2) {
            if pair[0].id == pair[1].id {
                return Err(TankError::DuplicateReceiptInput(pair[0].id.clone()));
            }
        }
        let input_refs: Vec<_> = inputs
            .iter()
            .map(|input| (&input.segregation, &input.contents))
            .collect();
        let updated = self.receive_into(tank, at, &input_refs)?;
        let inventories: Vec<_> = inputs
            .iter()
            .map(|input| input.contents.inventory.clone())
            .collect();
        let received =
            StreamInventory::mix(self.layout, &inventories).map_err(TankError::Inventory)?;
        let moved_mass_fg = self.mass(&received)?;
        let mut bytes = Encoder::new();
        bytes.field(id.as_str().as_bytes());
        bytes.field(&at.0.to_le_bytes());
        bytes.field(&(inputs.len() as u64).to_le_bytes());
        for input in &inputs {
            input.encode(&mut bytes);
        }
        let request_digest = Digest32::of(
            "forl.tankage.receive-request.provisional.v1",
            &bytes.into_bytes(),
        );
        let before_farm_digest = self.digest();
        self.tanks.insert(id.clone(), updated);
        Ok(MovementReceipt {
            kind: MovementKind::Receive,
            at,
            source: None,
            destination: Some(id.clone()),
            before_farm_digest,
            after_farm_digest: self.digest(),
            request_digest,
            material_digest: received.digest(),
            moved_contents_digest: None,
            input_digests: inventories.iter().map(StreamInventory::digest).collect(),
            moved_mass_fg,
        })
    }

    /// Bind a supplied release allowance to the current tank generation and
    /// physical stock. This does not assert quality or confer authority to lift.
    pub fn release(
        &mut self,
        id: &TankId,
        spec_digest: Digest32,
        covered_fg: u128,
    ) -> Result<(), TankError> {
        let tank = self.get(id)?;
        let coverage = ReleaseCoverage::new(
            id.clone(),
            tank.generation,
            spec_digest,
            covered_fg,
            tank.mass_fg,
        )
        .map_err(TankError::Coverage)?;
        let stock = self
            .tanks
            .get_mut(id)
            .ok_or_else(|| TankError::UnknownTank(id.clone()))?;
        stock.coverage = Some(coverage);
        // This legacy trusted allowance does not attest modeled quality. A
        // checked modeled release installs its full immutable specification.
        stock.modeled_specification = None;
        Ok(())
    }

    pub fn check_coverage(
        &self,
        id: &TankId,
        effective_spec: Digest32,
        requested_fg: u128,
    ) -> Result<CoverageVerdict, TankError> {
        let tank = self.get(id)?;
        let coverage = tank
            .coverage
            .as_ref()
            .ok_or_else(|| TankError::NoRelease(id.clone()))?;
        Ok(coverage.check(id, tank.generation, effective_spec, requested_fg))
    }

    fn prepare_draw<A: ExactApportioner>(
        &self,
        tank: &Tank,
        at: SimTimeNs,
        fraction: DrawFraction,
        effective_spec: Option<Digest32>,
        allocator: &A,
    ) -> Result<PreparedDraw<A::Receipt>, MovementError<A::Error>> {
        Self::check_time(tank, at)?;
        let recipients = [
            RecipientWeight {
                component: ComponentIx(0),
                weight: fraction.retained_weight(),
            },
            RecipientWeight {
                component: ComponentIx(1),
                weight: fraction.withdraw_weight(),
            },
        ];
        let (retained, moved, material_receipts, origin_receipts) =
            if let Some(origins) = tank.origins() {
                let split = OriginInflow {
                    origins,
                    residual_history: None,
                }
                .split_stream(
                    tank.inventory(),
                    self.layout,
                    self.weights,
                    allocator,
                    &recipients,
                    self.tau,
                    self.origin_budget,
                )
                .map_err(MovementError::OriginSplit)?;
                let mut children = split.children.into_iter();
                let (_, retained, retained_origins) = children.next().ok_or(
                    MovementError::OriginSplit(OriginSplitError::InvalidAllocation),
                )?;
                let (_, moved, moved_origins) = children.next().ok_or(
                    MovementError::OriginSplit(OriginSplitError::InvalidAllocation),
                )?;
                (
                    TankContents::tracked(retained, retained_origins),
                    TankContents::tracked(moved, moved_origins),
                    split.material_receipts,
                    split.origin_receipts,
                )
            } else {
                let split = tank
                    .inventory()
                    .split(allocator, &recipients)
                    .map_err(MovementError::Split)?;
                let mut children = split.children.into_iter();
                let (_, retained) = children
                    .next()
                    .ok_or(MovementError::Split(SplitError::InvalidAllocation))?;
                let (_, moved) = children
                    .next()
                    .ok_or(MovementError::Split(SplitError::InvalidAllocation))?;
                (
                    TankContents::plain(retained),
                    TankContents::plain(moved),
                    split.receipts,
                    Vec::new(),
                )
            };
        let remaining_fg = self.validate_contents(&tank.spec, &retained)?;
        let withdrawn_fg = self.validate_contents(&tank.spec, &moved)?;
        if remaining_fg.checked_add(withdrawn_fg) != Some(tank.mass_fg) {
            return Err(MovementError::Split(SplitError::InvalidAllocation));
        }
        // The actual allocation decides whether this is physical flow. A
        // positive requested ratio can round to an empty child exactly.
        if withdrawn_fg > 0 && tank.availability != TankAvailability::InService {
            return Err(TankError::OutOfService(tank.spec.id.clone()).into());
        }
        if withdrawn_fg > 0 && remaining_fg < tank.spec.envelope.withdrawal_floor_fg() {
            return Err(TankError::BelowWithdrawalFloor {
                tank: tank.spec.id.clone(),
                remaining_fg,
                minimum_fg: tank.spec.envelope.withdrawal_floor_fg(),
            }
            .into());
        }
        let mut remaining = tank.clone();
        if let Some(spec_digest) = effective_spec {
            let coverage = remaining
                .coverage
                .as_mut()
                .ok_or_else(|| TankError::NoRelease(tank.spec.id.clone()))?;
            let verdict =
                coverage.consume(&tank.spec.id, tank.generation, spec_digest, withdrawn_fg);
            if !matches!(verdict, CoverageVerdict::Covered { .. }) {
                return Err(TankError::ReleaseRejected(verdict).into());
            }
            if withdrawn_fg > 0
                && let Some(specification) = &remaining.modeled_specification
            {
                // Integer grain allocation can change the child's ratios. A
                // passing parent sample cannot make an off-spec export valid.
                let quality = specification
                    .evaluate(self.layout, self.weights, moved.inventory())
                    .map_err(TankError::ModeledQuality)?;
                if !quality.passed() {
                    return Err(TankError::ModeledOffSpecification(quality).into());
                }
            }
        } else if let Some(coverage) = &mut remaining.coverage {
            coverage.reduce_for_draw(withdrawn_fg);
        }
        if withdrawn_fg > 0 {
            remaining.contents = retained;
            remaining.mass_fg = remaining_fg;
            remaining.last_changed_at = Some(at);
        }
        if let Some(coverage) = &mut remaining.coverage {
            coverage.limit_to_stock(remaining.mass_fg);
        }
        Ok(PreparedDraw {
            remaining,
            moved,
            mass_fg: withdrawn_fg,
            material_receipts,
            origin_receipts,
        })
    }

    pub fn withdraw<A: ExactApportioner>(
        &mut self,
        id: &TankId,
        at: SimTimeNs,
        fraction: DrawFraction,
        allocator: &A,
    ) -> Result<Withdrawal<A::Receipt>, MovementError<A::Error>> {
        self.withdraw_inner(id, at, fraction, None, allocator)
    }

    /// Draw and consume release coverage atomically, using the actual integer
    /// child mass. A failed spec, generation, heel or allocation check publishes
    /// neither the stock change nor any reduction in covered quantity.
    pub fn withdraw_covered<A: ExactApportioner>(
        &mut self,
        id: &TankId,
        at: SimTimeNs,
        fraction: DrawFraction,
        effective_spec: Digest32,
        allocator: &A,
    ) -> Result<Withdrawal<A::Receipt>, MovementError<A::Error>> {
        self.withdraw_inner(id, at, fraction, Some(effective_spec), allocator)
    }

    fn withdraw_inner<A: ExactApportioner>(
        &mut self,
        id: &TankId,
        at: SimTimeNs,
        fraction: DrawFraction,
        effective_spec: Option<Digest32>,
        allocator: &A,
    ) -> Result<Withdrawal<A::Receipt>, MovementError<A::Error>> {
        let tank = self.get(id)?;
        let input_digests = vec![tank.inventory().digest()];
        let drawn = self.prepare_draw(tank, at, fraction, effective_spec, allocator)?;
        let mut bytes = Encoder::new();
        bytes.field(id.as_str().as_bytes());
        bytes.field(&at.0.to_le_bytes());
        fraction.encode(&mut bytes);
        match effective_spec {
            None => bytes.field(&[0]),
            Some(spec) => {
                bytes.field(&[1]);
                bytes.field(spec.as_bytes());
            }
        }
        let request_digest = Digest32::of(
            "forl.tankage.withdraw-request.provisional.v1",
            &bytes.into_bytes(),
        );
        let before_farm_digest = self.digest();
        self.tanks.insert(id.clone(), drawn.remaining);
        Ok(Withdrawal {
            receipt: MovementReceipt {
                kind: MovementKind::Withdraw,
                at,
                source: Some(id.clone()),
                destination: None,
                before_farm_digest,
                after_farm_digest: self.digest(),
                request_digest,
                material_digest: drawn.moved.inventory().digest(),
                moved_contents_digest: Some(drawn.moved.digest()),
                input_digests,
                moved_mass_fg: drawn.mass_fg,
            },
            contents: drawn.moved,
            material_receipts: drawn.material_receipts,
            origin_receipts: drawn.origin_receipts,
        })
    }

    /// Move between two existing tanks as one commit. Both endpoint checks,
    /// source coverage reduction and destination quality-generation change are
    /// staged before either endpoint is published. Self-transfers refuse.
    pub fn transfer<A: ExactApportioner>(
        &mut self,
        source: &TankId,
        destination: &TankId,
        at: SimTimeNs,
        fraction: DrawFraction,
        allocator: &A,
    ) -> Result<Transfer<A::Receipt>, MovementError<A::Error>> {
        if source == destination {
            return Err(TankError::SameTankTransfer(source.clone()).into());
        }
        let source_tank = self.get(source)?;
        let destination_tank = self.get(destination)?;
        self.segregation.check(
            &source_tank.spec.segregation,
            &destination_tank.spec.segregation,
        )?;
        let drawn = self.prepare_draw(source_tank, at, fraction, None, allocator)?;
        let received = self.receive_into(
            destination_tank,
            at,
            &[(&source_tank.spec.segregation, &drawn.moved)],
        )?;
        let input_digests = vec![source_tank.inventory().digest()];
        let mut bytes = Encoder::new();
        bytes.field(source.as_str().as_bytes());
        bytes.field(destination.as_str().as_bytes());
        bytes.field(&at.0.to_le_bytes());
        fraction.encode(&mut bytes);
        let request_digest = Digest32::of(
            "forl.tankage.transfer-request.provisional.v1",
            &bytes.into_bytes(),
        );
        let before_farm_digest = self.digest();
        self.tanks.insert(source.clone(), drawn.remaining);
        self.tanks.insert(destination.clone(), received);
        Ok(Withdrawal {
            receipt: MovementReceipt {
                kind: MovementKind::Transfer,
                at,
                source: Some(source.clone()),
                destination: Some(destination.clone()),
                before_farm_digest,
                after_farm_digest: self.digest(),
                request_digest,
                material_digest: drawn.moved.inventory().digest(),
                moved_contents_digest: Some(drawn.moved.digest()),
                input_digests,
                moved_mass_fg: drawn.mass_fg,
            },
            contents: drawn.moved,
            material_receipts: drawn.material_receipts,
            origin_receipts: drawn.origin_receipts,
        })
    }
}
