use super::*;

impl LinefillPosition<'_> {
    /// Append one supplied batch, applying exactly one declared boundary card
    /// to the present tail. The result is retained-old / transmix / retained-new.
    /// No mixing occurs across any other boundary or during later discharge.
    ///
    /// A nonzero declared card requires a fresh interface_lot identity even
    /// when exact grain rounding creates no interface mass. A zero-mix card or
    /// empty position requires None. All accepted identities remain consumed.
    /// `proof_digest` is the trusted allocator adapter's canonical receipt
    /// identity function; it must cover the whole proof, not a caller label.
    pub fn receive<A: ExactApportioner>(
        &mut self,
        at: SimTimeNs,
        operation: &ReferenceKind,
        batch: LinefillBatch,
        interface_lot: Option<ReferenceKind>,
        allocator: &A,
        proof_digest: impl Fn(&A::Receipt) -> Digest32,
    ) -> Result<LinefillReceive<A::Receipt>, LinefillMovementError<A::Error>> {
        let mut request = Encoder::new();
        request.field(self.configuration.as_bytes());
        request.field(operation.as_str().as_bytes());
        request.field(&at.0.to_le_bytes());
        request.field(batch.digest().as_bytes());
        request.field(
            interface_lot
                .as_ref()
                .map(|id| id.as_str().as_bytes())
                .unwrap_or(&[]),
        );
        let request = Digest32::of(
            "forl.linefill.receive-request.provisional.v1",
            &request.into_bytes(),
        );
        if let Some(receipt) = self.preflight(operation, request, at)? {
            return Ok(LinefillReceive {
                receipt,
                material_receipts: Vec::new(),
                origin_receipts: Vec::new(),
                replayed: true,
            });
        }
        if batch.eligible_at < at {
            return Err(LinefillError::EligibilityBeforeEnqueue.into());
        }
        let class = self
            .grades
            .get(&batch.grade)
            .ok_or_else(|| LinefillError::UnknownGrade(batch.grade.clone()))?
            .clone();
        self.segregation
            .check(&class, &self.spec.line_class)
            .map_err(LinefillError::Tank)?;
        let contents = self.prepare_contents(batch.contents.clone())?;
        let received_mass = self.validate_contents(&contents)?;
        if received_mass == 0 {
            return Err(LinefillError::EmptyLot.into());
        }
        let total_mass = self
            .mass_fg
            .checked_add(received_mass)
            .ok_or(LinefillError::Overflow)?;
        if total_mass > self.spec.capacity_fg {
            return Err(LinefillError::CapacityExceeded {
                actual_fg: total_mass,
                maximum_fg: self.spec.capacity_fg,
            }
            .into());
        }
        let card = self
            .lots
            .back()
            .map(|tail| {
                self.interfaces
                    .get(&(tail.grade.clone(), batch.grade.clone()))
                    .cloned()
                    .ok_or(LinefillError::MissingInterface)
            })
            .transpose()?;
        let cuts = card
            .as_ref()
            .is_some_and(MaterialInterfaceCard::cuts_material);
        match (cuts, interface_lot.as_ref()) {
            (true, None) => return Err(LinefillError::InterfaceIdRequired.into()),
            (false, Some(_)) => return Err(LinefillError::UnexpectedInterfaceId.into()),
            _ => {}
        }
        let mut candidate = self.clone();
        let ids = match interface_lot.as_ref() {
            Some(id) => vec![&batch.id, id],
            None => vec![&batch.id],
        };
        candidate.reserve_lot_ids(&ids)?;
        let mut incoming = LinefillLot {
            id: batch.id.clone(),
            grade: batch.grade,
            segregation: class,
            contents: contents.clone(),
            eligible_at: batch.eligible_at,
            source: LotSource::Batch { cycle: batch.cycle },
        };
        let mut material_receipts = Vec::new();
        let mut origin_receipts = Vec::new();
        let mut interface = None;
        if cuts {
            let card = card.ok_or(LinefillError::MissingInterface)?;
            let interface_id = interface_lot.ok_or(LinefillError::InterfaceIdRequired)?;
            let mut old = candidate
                .lots
                .pop_back()
                .ok_or(LinefillError::EmptyPosition)?;
            let before_material = [
                old.contents.inventory().clone(),
                incoming.contents.inventory().clone(),
            ];
            let old_cut = candidate.cut(&old.contents, card.tail_fraction, allocator)?;
            let new_cut = candidate.cut(&incoming.contents, card.head_fraction, allocator)?;
            let mixed = candidate.mix_interface(&old_cut.moved, &new_cut.moved)?;
            let mixed_mass = candidate.validate_contents(&mixed)?;
            candidate.conserve(
                &before_material,
                &[
                    old_cut.retained.inventory().clone(),
                    mixed.inventory().clone(),
                    new_cut.retained.inventory().clone(),
                ],
            )?;
            let transmix = LinefillLot {
                id: interface_id,
                grade: card.transmix_grade.clone(),
                segregation: candidate
                    .grades
                    .get(&card.transmix_grade)
                    .ok_or_else(|| LinefillError::UnknownGrade(card.transmix_grade.clone()))?
                    .clone(),
                contents: mixed,
                eligible_at: old.eligible_at.max(incoming.eligible_at),
                source: LotSource::Interface {
                    left: old.id.clone(),
                    right: incoming.id.clone(),
                    card: card.id,
                },
            };
            interface = Some(transmix.digest());
            old.contents = old_cut.retained;
            incoming.contents = new_cut.retained;
            if candidate.validate_contents(&old.contents)? > 0 {
                candidate.lots.push_back(old);
            }
            if mixed_mass > 0 {
                candidate.lots.push_back(transmix);
            }
            material_receipts.extend(old_cut.material_receipts);
            material_receipts.extend(new_cut.material_receipts);
            origin_receipts.extend(old_cut.origin_receipts);
            origin_receipts.extend(new_cut.origin_receipts);
        }
        if candidate.validate_contents(&incoming.contents)? > 0 {
            candidate.lots.push_back(incoming);
        }
        if candidate.lots.len() > candidate.spec.max_lots {
            return Err(LinefillError::LotCapacity.into());
        }
        // Check actual stored material, not merely the requested cut weights.
        let mut actual = 0u128;
        for lot in &candidate.lots {
            actual = actual
                .checked_add(candidate.validate_contents(&lot.contents)?)
                .ok_or(LinefillError::Overflow)?;
        }
        if actual != total_mass {
            return Err(LinefillError::Conservation.into());
        }
        candidate.mass_fg = actual;
        candidate.now = at;
        let material_proofs = material_receipts.iter().map(&proof_digest).collect();
        let origin_proofs = origin_receipts.iter().map(&proof_digest).collect();
        let receipt = candidate.finish(
            self,
            operation,
            LinefillOperationKind::Receive,
            request,
            &contents,
            received_mass,
            interface,
            material_proofs,
            origin_proofs,
        );
        *self = candidate;
        Ok(LinefillReceive {
            receipt,
            material_receipts,
            origin_receipts,
            replayed: false,
        })
    }
}
