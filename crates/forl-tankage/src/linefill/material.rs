use super::*;

pub(super) struct Cut<R> {
    pub retained: TankContents,
    pub moved: TankContents,
    pub material_receipts: Vec<R>,
    pub origin_receipts: Vec<R>,
}

impl LinefillPosition<'_> {
    pub(super) fn mass(&self, contents: &TankContents) -> Result<u128, LinefillError> {
        let elements = contents
            .inventory()
            .elements(self.layout)
            .map_err(LinefillError::Inventory)?;
        let mass = self
            .weights
            .mass_fg(&elements)
            .map_err(LinefillError::Inventory)?;
        u128::try_from(mass).map_err(|_| LinefillError::Overflow)
    }

    pub(super) fn validate_contents(&self, contents: &TankContents) -> Result<u128, LinefillError> {
        if contents.inventory().layout_digest() != self.layout.digest() {
            return Err(LinefillError::Inventory(InventoryError::LayoutMismatch));
        }
        match (self.spec.track_origins, contents.origins()) {
            (true, None) => return Err(LinefillError::OriginsRequired),
            (false, Some(_)) => return Err(LinefillError::OriginsForbidden),
            (_, Some(origins)) => origins
                .check_mass(contents.inventory(), self.layout, self.weights)
                .map_err(LinefillError::Origin)?,
            (_, None) => {}
        }
        self.mass(contents)
    }

    pub(super) fn prepare_contents(
        &self,
        mut contents: TankContents,
    ) -> Result<TankContents, LinefillError> {
        self.validate_contents(&contents)?;
        if let Some(origins) = contents.origins() {
            let retained = OriginVec::merge_n_ary(&[origins], self.tau, self.origin_budget)
                .map_err(LinefillError::Origin)?;
            retained
                .check_mass(contents.inventory(), self.layout, self.weights)
                .map_err(LinefillError::Origin)?;
            contents = TankContents::tracked(contents.into_inventory(), retained);
        }
        Ok(contents)
    }

    /// Compare complete material accounts after the stream's normal carry
    /// settlement, not just total mass/elements (which could hide trace swaps).
    pub(super) fn conserve(
        &self,
        before: &[StreamInventory],
        after: &[StreamInventory],
    ) -> Result<(), LinefillError> {
        let before = StreamInventory::mix(self.layout, before).map_err(LinefillError::Inventory)?;
        let after = StreamInventory::mix(self.layout, after).map_err(LinefillError::Inventory)?;
        if before != after {
            return Err(LinefillError::Conservation);
        }
        Ok(())
    }

    pub(super) fn cut<A: ExactApportioner>(
        &self,
        contents: &TankContents,
        fraction: DrawFraction,
        allocator: &A,
    ) -> Result<Cut<A::Receipt>, LinefillMovementError<A::Error>> {
        let mass = self.validate_contents(contents)?;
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
        let result = if let Some(origins) = contents.origins() {
            let split = OriginInflow {
                origins,
                residual_history: None,
            }
            .split_stream(
                contents.inventory(),
                self.layout,
                self.weights,
                allocator,
                &recipients,
                self.tau,
                self.origin_budget,
            )
            .map_err(LinefillMovementError::OriginSplit)?;
            let mut rows = split.children.into_iter();
            let (ix0, retained, retained_origins) =
                rows.next().ok_or(LinefillError::Conservation)?;
            let (ix1, moved, moved_origins) = rows.next().ok_or(LinefillError::Conservation)?;
            if ix0 != ComponentIx(0) || ix1 != ComponentIx(1) || rows.next().is_some() {
                return Err(LinefillError::Conservation.into());
            }
            Cut {
                retained: TankContents::tracked(retained, retained_origins),
                moved: TankContents::tracked(moved, moved_origins),
                material_receipts: split.material_receipts,
                origin_receipts: split.origin_receipts,
            }
        } else {
            let split = contents
                .inventory()
                .split(allocator, &recipients)
                .map_err(LinefillMovementError::Split)?;
            let mut rows = split.children.into_iter();
            let (ix0, retained) = rows.next().ok_or(LinefillError::Conservation)?;
            let (ix1, moved) = rows.next().ok_or(LinefillError::Conservation)?;
            if ix0 != ComponentIx(0) || ix1 != ComponentIx(1) || rows.next().is_some() {
                return Err(LinefillError::Conservation.into());
            }
            Cut {
                retained: TankContents::plain(retained),
                moved: TankContents::plain(moved),
                material_receipts: split.receipts,
                origin_receipts: Vec::new(),
            }
        };
        let retained = self.validate_contents(&result.retained)?;
        let moved = self.validate_contents(&result.moved)?;
        if retained.checked_add(moved) != Some(mass) {
            return Err(LinefillError::Conservation.into());
        }
        self.conserve(
            &[contents.inventory().clone()],
            &[
                result.retained.inventory().clone(),
                result.moved.inventory().clone(),
            ],
        )?;
        Ok(result)
    }

    pub(super) fn mix_interface(
        &self,
        left: &TankContents,
        right: &TankContents,
    ) -> Result<TankContents, LinefillError> {
        let inventories = [left.inventory().clone(), right.inventory().clone()];
        let result = match (left.origins(), right.origins()) {
            (Some(a), Some(b)) => {
                let inflows = [
                    OriginInflow {
                        origins: a,
                        residual_history: None,
                    },
                    OriginInflow {
                        origins: b,
                        residual_history: None,
                    },
                ];
                let (inventory, origins) = OriginVec::mix_streams(
                    self.layout,
                    self.weights,
                    &inventories,
                    &inflows,
                    self.tau,
                    self.origin_budget,
                )
                .map_err(LinefillError::Origin)?;
                TankContents::tracked(inventory, origins)
            }
            (None, None) => TankContents::plain(
                StreamInventory::mix(self.layout, &inventories)
                    .map_err(LinefillError::Inventory)?,
            ),
            _ => return Err(LinefillError::OriginsRequired),
        };
        self.validate_contents(&result)?;
        Ok(result)
    }
}
