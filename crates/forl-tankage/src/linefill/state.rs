use super::*;

impl MaterialInterfaceCard {
    pub fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        let Self {
            id,
            from,
            to,
            tail_fraction,
            head_fraction,
            transmix_grade,
        } = self;
        out.field(id.as_str().as_bytes());
        out.field(from.as_str().as_bytes());
        out.field(to.as_str().as_bytes());
        tail_fraction.encode(&mut out);
        head_fraction.encode(&mut out);
        out.field(transmix_grade.as_str().as_bytes());
        Digest32::of(
            "forl.linefill.material-interface.provisional.v1",
            &out.into_bytes(),
        )
    }

    pub(super) fn cuts_material(&self) -> bool {
        self.tail_fraction.withdraw_weight() > 0 || self.head_fraction.withdraw_weight() > 0
    }
}

impl LinefillBatch {
    pub fn digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        let Self {
            id,
            cycle,
            grade,
            contents,
            eligible_at,
        } = self;
        out.field(id.as_str().as_bytes());
        out.field(cycle.as_str().as_bytes());
        out.field(grade.as_str().as_bytes());
        out.field(contents.digest().as_bytes());
        out.field(&eligible_at.0.to_le_bytes());
        Digest32::of(
            "forl.linefill.batch-input.provisional.v1",
            &out.into_bytes(),
        )
    }
}

pub(super) fn lot_digest(lot: &LinefillLot) -> Digest32 {
    let mut out = Encoder::new();
    let LinefillLot {
        id,
        grade,
        segregation,
        contents,
        eligible_at,
        source,
    } = lot;
    out.field(id.as_str().as_bytes());
    out.field(grade.as_str().as_bytes());
    out.field(segregation.as_str().as_bytes());
    out.field(contents.digest().as_bytes());
    out.field(&eligible_at.0.to_le_bytes());
    match source {
        LotSource::Batch { cycle } => {
            out.field(&[0]);
            out.field(cycle.as_str().as_bytes());
        }
        LotSource::Interface { left, right, card } => {
            out.field(&[1]);
            out.field(left.as_str().as_bytes());
            out.field(right.as_str().as_bytes());
            out.field(card.as_str().as_bytes());
        }
    }
    Digest32::of("forl.linefill.lot.provisional.v1", &out.into_bytes())
}

impl<'a> LinefillPosition<'a> {
    pub fn new(
        layout: &'a ComponentLayout,
        weights: &'a AtomicWeights,
        segregation: SegregationRegistry,
        mut spec: LinefillSpec,
        start: SimTimeNs,
    ) -> Result<Self, LinefillError> {
        if spec.capacity_fg == 0
            || spec.capacity_fg > i128::MAX as u128
            || spec.max_lots == 0
            || spec.max_operations == 0
            || spec.max_lot_ids == 0
            || spec.max_lots > spec.max_lot_ids
            || spec.grades.is_empty()
            || spec.grades.len() > 64
            || spec.interfaces.len() > 4096
            || !segregation.contains(&spec.line_class)
        {
            return Err(LinefillError::InvalidConfiguration);
        }
        let (policy, tau, origin_budget) =
            spec.origin_policy.admit().map_err(LinefillError::Tank)?;
        spec.origin_policy = policy;
        let mut grades = BTreeMap::new();
        for row in &spec.grades {
            if grades
                .insert(row.grade.clone(), row.segregation.clone())
                .is_some()
            {
                return Err(LinefillError::DuplicateGrade(row.grade.clone()));
            }
            segregation
                .check(&row.segregation, &spec.line_class)
                .map_err(LinefillError::Tank)?;
        }
        let mut interfaces = BTreeMap::new();
        let mut ids = BTreeSet::new();
        for card in &spec.interfaces {
            if !ids.insert(card.id.clone()) {
                return Err(LinefillError::DuplicateInterface);
            }
            for grade in [&card.from, &card.to, &card.transmix_grade] {
                if !grades.contains_key(grade) {
                    return Err(LinefillError::UnknownGrade(grade.clone()));
                }
            }
            if card.cuts_material() {
                let target = &grades[&card.transmix_grade];
                segregation
                    .check(&grades[&card.from], target)
                    .map_err(LinefillError::Tank)?;
                segregation
                    .check(&grades[&card.to], target)
                    .map_err(LinefillError::Tank)?;
            }
            if interfaces
                .insert((card.from.clone(), card.to.clone()), card.clone())
                .is_some()
            {
                return Err(LinefillError::DuplicateInterface);
            }
        }
        // Registry row order is not physical batch order. Normalize only the
        // frozen catalog; subsequent admitted lots retain the caller's FIFO.
        spec.grades.sort_by(|a, b| a.grade.cmp(&b.grade));
        spec.interfaces
            .sort_by(|a, b| (&a.from, &a.to).cmp(&(&b.from, &b.to)));
        let mut out = Encoder::new();
        out.field(layout.digest().as_bytes());
        out.field(weights.digest().as_bytes());
        out.field(segregation.digest().as_bytes());
        let LinefillSpec {
            line,
            shipper,
            capacity_fg,
            max_lots,
            max_operations,
            max_lot_ids,
            track_origins,
            origin_policy,
            line_class,
            // They follow in the order of their names.
            grades: _,
            interfaces: _,
        } = &spec;
        out.field(line.as_str().as_bytes());
        out.field(shipper.as_str().as_bytes());
        out.field(&capacity_fg.to_le_bytes());
        for limit in [max_lots, max_operations, max_lot_ids] {
            out.field(&(*limit as u64).to_le_bytes());
        }
        out.field(&[u8::from(*track_origins)]);
        origin_policy.encode(&mut out);
        out.field(line_class.as_str().as_bytes());
        out.field(&(grades.len() as u64).to_le_bytes());
        for (grade, class) in &grades {
            out.field(grade.as_str().as_bytes());
            out.field(class.as_str().as_bytes());
        }
        out.field(&(interfaces.len() as u64).to_le_bytes());
        for card in interfaces.values() {
            out.field(card.digest().as_bytes());
        }
        let configuration = Digest32::of(
            "forl.linefill.configuration.provisional.v1",
            &out.into_bytes(),
        );
        let mut genesis = Encoder::new();
        genesis.field(configuration.as_bytes());
        genesis.field(&start.0.to_le_bytes());
        let head = Digest32::of(
            "forl.linefill.genesis.provisional.v1",
            &genesis.into_bytes(),
        );
        Ok(Self {
            layout,
            weights,
            segregation,
            spec,
            grades,
            interfaces,
            tau,
            origin_budget,
            configuration,
            now: start,
            lots: VecDeque::new(),
            mass_fg: 0,
            used_lots: History::new("forl.linefill.used-lots.provisional.v1"),
            applied: History::new("forl.linefill.applied.provisional.v1"),
            receipts: SharedMap::new(),
            head,
        })
    }

    pub fn spec(&self) -> &LinefillSpec {
        &self.spec
    }
    pub fn configuration_digest(&self) -> Digest32 {
        self.configuration
    }
    pub fn layout_digest(&self) -> Digest32 {
        self.layout.digest()
    }
    pub fn weights_digest(&self) -> Digest32 {
        self.weights.digest()
    }
    pub fn operation_capacity(&self) -> usize {
        self.spec.max_operations
    }
    pub fn now(&self) -> SimTimeNs {
        self.now
    }
    pub fn mass_fg(&self) -> u128 {
        self.mass_fg
    }
    pub fn lots(&self) -> &VecDeque<LinefillLot> {
        &self.lots
    }
    pub fn front(&self) -> Option<&LinefillLot> {
        self.lots.front()
    }
    pub fn head(&self) -> Digest32 {
        self.head
    }

    pub fn position_digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        out.field(self.configuration.as_bytes());
        out.field(&self.now.0.to_le_bytes());
        out.field(&self.mass_fg.to_le_bytes());
        out.field(&(self.lots.len() as u64).to_le_bytes());
        for lot in &self.lots {
            out.field(lot.digest().as_bytes());
        }
        Digest32::of("forl.linefill.position.provisional.v1", &out.into_bytes())
    }

    /// Full state/replay identity, excluding the separately linked receipt head
    /// to avoid receipt-after-state self-reference. Applied result identities
    /// bind each prior head, material result, and physical post-state.
    pub fn digest(&self) -> Digest32 {
        let Self {
            // The configuration holds the digests of these.
            layout: _,
            weights: _,
            segregation: _,
            spec: _,
            grades: _,
            interfaces: _,
            tau: _,
            origin_budget: _,
            // The position holds these.
            configuration: _,
            now: _,
            lots: _,
            mass_fg: _,
            used_lots,
            applied,
            // They are made of this digest. Each applied operation holds the result of its receipt.
            receipts: _,
            head: _,
        } = self;
        let mut out = Encoder::new();
        out.field(self.position_digest().as_bytes());
        used_lots.write(&mut out);
        applied.write(&mut out);
        Digest32::of("forl.linefill.state.provisional.v2", &out.into_bytes())
    }

    pub(super) fn preflight(
        &self,
        operation: &ReferenceKind,
        request: Digest32,
        at: SimTimeNs,
    ) -> Result<Option<LinefillReceipt>, LinefillError> {
        if let Some(applied) = self.applied.get(operation) {
            return if applied.request == request {
                Ok(self.receipts.get(operation).cloned())
            } else {
                Err(LinefillError::OperationConflict(operation.clone()))
            };
        }
        if at < self.now {
            return Err(LinefillError::TimeWentBackwards);
        }
        if self.applied.len() >= self.spec.max_operations {
            return Err(LinefillError::OperationCapacity);
        }
        Ok(None)
    }

    pub(super) fn reserve_lot_ids(&mut self, ids: &[&ReferenceKind]) -> Result<(), LinefillError> {
        if self
            .used_lots
            .len()
            .checked_add(ids.len())
            .is_none_or(|n| n > self.spec.max_lot_ids)
        {
            return Err(LinefillError::IdentityCapacity);
        }
        for id in ids {
            if !self.used_lots.insert((*id).clone(), ()) {
                return Err(LinefillError::LotIdUsed((*id).clone()));
            }
        }
        Ok(())
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "each argument is a separate declared input of the operation"
    )]
    pub(super) fn finish(
        &mut self,
        before: &Self,
        operation: &ReferenceKind,
        kind: LinefillOperationKind,
        request: Digest32,
        moved: &TankContents,
        moved_mass_fg: u128,
        interface: Option<Digest32>,
        material_proofs: Vec<Digest32>,
        origin_proofs: Vec<Digest32>,
    ) -> LinefillReceipt {
        let mut result = Encoder::new();
        result.field(request.as_bytes());
        result.field(before.head.as_bytes());
        result.field(self.position_digest().as_bytes());
        result.field(moved.digest().as_bytes());
        result.field(&moved_mass_fg.to_le_bytes());
        result.field(
            interface
                .map(|d| d.as_bytes().to_vec())
                .as_deref()
                .unwrap_or(&[]),
        );
        encode_proofs(&material_proofs, &origin_proofs, &mut result);
        let result = Digest32::of("forl.linefill.result.provisional.v1", &result.into_bytes());
        self.applied
            .insert(operation.clone(), Applied { request, result });
        let mut receipt = LinefillReceipt {
            operation: operation.clone(),
            kind,
            at: self.now,
            request,
            before_state: before.digest(),
            after_state: self.digest(),
            before_position: before.position_digest(),
            after_position: self.position_digest(),
            previous: before.head,
            moved_contents: moved.digest(),
            moved_mass_fg,
            interface,
            material_proofs,
            origin_proofs,
            digest: result,
        };
        let mut out = Encoder::new();
        out.field(operation.as_str().as_bytes());
        out.field(&[match kind {
            LinefillOperationKind::Receive => 0,
            LinefillOperationKind::Discharge => 1,
        }]);
        out.field(&self.now.0.to_le_bytes());
        for d in [
            request,
            receipt.before_state,
            receipt.after_state,
            receipt.before_position,
            receipt.after_position,
            receipt.previous,
            receipt.moved_contents,
        ] {
            out.field(d.as_bytes());
        }
        out.field(&moved_mass_fg.to_le_bytes());
        out.field(
            interface
                .map(|d| d.as_bytes().to_vec())
                .as_deref()
                .unwrap_or(&[]),
        );
        encode_proofs(&receipt.material_proofs, &receipt.origin_proofs, &mut out);
        receipt.digest = Digest32::of("forl.linefill.receipt.provisional.v1", &out.into_bytes());
        self.head = receipt.digest;
        self.receipts.insert(operation.clone(), receipt.clone());
        receipt
    }
}

fn encode_proofs(material: &[Digest32], origins: &[Digest32], out: &mut Encoder) {
    out.field(b"material-allocation-proofs");
    out.field(&(material.len() as u64).to_le_bytes());
    for proof in material {
        out.field(proof.as_bytes());
    }
    out.field(b"origin-allocation-proofs");
    out.field(&(origins.len() as u64).to_le_bytes());
    for proof in origins {
        out.field(proof.as_bytes());
    }
}
