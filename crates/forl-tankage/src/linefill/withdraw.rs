use super::*;

impl LinefillPosition<'_> {
    /// Discharge only the named FIFO front, never a later ready lot. A fraction
    /// refers to each exact physical account of that lot, not to total mass or
    /// a nominal carrier volume. Retention wins equal allocation remainders.
    ///
    /// Replay returns None for the parcel and never calls the allocator again.
    /// Native recipients must accept only newly produced parcels and stage the
    /// receiving tank and this position together for a larger transaction.
    pub fn drain_front<A: ExactApportioner>(
        &mut self,
        at: SimTimeNs,
        operation: &ReferenceKind,
        expected_front: &ReferenceKind,
        fraction: DrawFraction,
        allocator: &A,
        proof_digest: impl Fn(&A::Receipt) -> Digest32,
    ) -> Result<LinefillDischarge<A::Receipt>, LinefillMovementError<A::Error>> {
        let mut request = Encoder::new();
        request.field(self.configuration.as_bytes());
        request.field(operation.as_str().as_bytes());
        request.field(&at.0.to_le_bytes());
        request.field(expected_front.as_str().as_bytes());
        fraction.encode(&mut request);
        let request = Digest32::of(
            "forl.linefill.discharge-request.provisional.v1",
            &request.into_bytes(),
        );
        if let Some(receipt) = self.preflight(operation, request, at)? {
            return Ok(LinefillDischarge {
                parcel: None,
                receipt,
                material_receipts: Vec::new(),
                origin_receipts: Vec::new(),
                replayed: true,
            });
        }
        if fraction.withdraw_weight() == 0 {
            return Err(LinefillError::InvalidFraction.into());
        }
        let front = self.lots.front().ok_or(LinefillError::EmptyPosition)?;
        if &front.id != expected_front {
            return Err(LinefillError::WrongFront.into());
        }
        if at < front.eligible_at {
            return Err(LinefillError::NotEligible.into());
        }
        let split = self.cut(&front.contents, fraction, allocator)?;
        let moved_mass = self.validate_contents(&split.moved)?;
        let retained_mass = self.validate_contents(&split.retained)?;
        if moved_mass == 0 {
            return Err(LinefillError::ZeroDischarge.into());
        }
        let parcel = LinefillParcel {
            lot: front.id.clone(),
            grade: front.grade.clone(),
            segregation: front.segregation.clone(),
            contents: split.moved,
            transmix: front.is_transmix(),
        };
        let mut candidate = self.clone();
        if retained_mass == 0 {
            candidate.lots.pop_front();
        } else {
            candidate
                .lots
                .front_mut()
                .ok_or(LinefillError::EmptyPosition)?
                .contents = split.retained;
        }
        candidate.mass_fg = candidate
            .mass_fg
            .checked_sub(moved_mass)
            .ok_or(LinefillError::Conservation)?;
        candidate.now = at;
        let material_proofs = split.material_receipts.iter().map(&proof_digest).collect();
        let origin_proofs = split.origin_receipts.iter().map(&proof_digest).collect();
        let receipt = candidate.finish(
            self,
            operation,
            LinefillOperationKind::Discharge,
            request,
            &parcel.contents,
            moved_mass,
            None,
            material_proofs,
            origin_proofs,
        );
        *self = candidate;
        Ok(LinefillDischarge {
            parcel: Some(parcel),
            receipt,
            material_receipts: split.material_receipts,
            origin_receipts: split.origin_receipts,
            replayed: false,
        })
    }
}
