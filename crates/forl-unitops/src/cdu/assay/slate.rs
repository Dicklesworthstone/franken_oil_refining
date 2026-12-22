//! Admit measured lots onto one tank/column layout while retaining each
//! undifferentiated endpoint residue, including its bound chlorine.
use super::{AssayChargeError, AssayedCharge, AtmosphericCutpoints, atmospheric_card};
use crate::cdu::{CutCard, FeedAccount, Recoveries};
use forl_assay::{AsOf, SimTimeNs};
use forl_basis::{ComponentIx, ComponentKind, ComponentLayout, LayoutError, TbpBasisPair};
use forl_stream::{InventoryError, StreamInventory, TraceAccount};
use forl_types::{DependencyRef, Digest32, Encoder, ReferenceKind};
use std::collections::BTreeMap;
use std::ops::RangeInclusive;

#[derive(Debug, Eq, PartialEq)]
pub enum SlateError {
    Empty,
    DifferentBasis,
    DifferentEvidenceLane,
    DifferentTimeAxis,
    ProjectionAfterDecision(Digest32),
    TooManyComponents,
    Layout(LayoutError),
    Inventory(InventoryError),
}

/// Each admitted lot remains available for separate receipts or tank transfers.
#[derive(Debug)]
pub struct SlateLot {
    pub revision: Digest32,
    pub projection: Digest32,
    pub inventory: StreamInventory,
}

#[derive(Debug)]
pub struct AssaySlate {
    layout: ComponentLayout,
    inventory: StreamInventory,
    lots: Vec<SlateLot>,
    residue_slots: BTreeMap<i16, ComponentIx>,
    endpoints: RangeInclusive<i16>,
    as_of: AsOf<SimTimeNs>,
    digest: Digest32,
}

impl AssaySlate {
    /// All lots must use a common fine/coarse characterization, named-component
    /// roster, evidence lane and simulation world. Input ordering is immaterial.
    /// Both availability and ledger cutoffs of every input projection must be
    /// at or before the slate decision. Individual lots may have arrived earlier.
    pub fn new(
        basis: &TbpBasisPair,
        as_of: &AsOf<SimTimeNs>,
        charges: &[&AssayedCharge<'_>],
    ) -> Result<Self, SlateError> {
        let first = charges.first().ok_or(SlateError::Empty)?;
        let base = basis.coarse();
        let mut residues = BTreeMap::new();
        let mut shallowest = first.endpoint_c;
        let mut deepest = first.endpoint_c;
        for &charge in charges {
            if charge.base_layout != base.digest() {
                return Err(SlateError::DifferentBasis);
            }
            if charge.lane != first.lane {
                return Err(SlateError::DifferentEvidenceLane);
            }
            if charge.as_of.axis() != as_of.axis() {
                return Err(SlateError::DifferentTimeAxis);
            }
            if charge.as_of.available_through() > as_of.available_through()
                || charge.as_of.recorded_through() > as_of.recorded_through()
            {
                return Err(SlateError::ProjectionAfterDecision(charge.projection));
            }
            shallowest = shallowest.min(charge.endpoint_c);
            deepest = deepest.max(charge.endpoint_c);
            if charge.residue.is_some() {
                // AssayCut always appends its residue after the full named roster.
                residues.insert(charge.endpoint_c, charge.layout);
            }
        }

        let (layout, residue_slots) = common_layout(base, &residues)?;
        let mut sorted = charges.to_vec();
        sorted.sort_by_cached_key(|c| (c.revision, c.projection, c.inventory.digest()));
        let mut inventories = Vec::with_capacity(sorted.len());
        for charge in &sorted {
            let destination = residue_slots.get(&charge.endpoint_c).copied();
            let slot = |index| {
                if Some(index) == charge.residue {
                    destination.expect("all measured residue endpoints received a slot")
                } else {
                    index
                }
            };
            let rows = charge
                .inventory
                .rows()
                .iter()
                .map(|(&ix, &amount)| (slot(ix), amount));
            let traces = charge.inventory.traces().iter().map(|(&trace, &amount)| {
                let account = match trace {
                    TraceAccount::OrganicChlorine(ix) => TraceAccount::OrganicChlorine(slot(ix)),
                    other => other,
                };
                (account, amount)
            });
            inventories
                .push(StreamInventory::new(&layout, rows, traces).map_err(SlateError::Inventory)?);
        }

        let inventory =
            StreamInventory::mix(&layout, &inventories).map_err(SlateError::Inventory)?;
        let mut record = Encoder::new();
        record.field(&as_of.available_through().0.to_le_bytes());
        record.field(&as_of.recorded_through().0.to_le_bytes());
        record.field(layout.digest().as_bytes());
        record.field(inventory.digest().as_bytes());
        record.field(&(sorted.len() as u64).to_le_bytes());
        let lots = sorted
            .into_iter()
            .zip(inventories)
            .map(|(source, inventory)| {
                record.field(source.revision.as_bytes());
                record.field(source.projection.as_bytes());
                record.field(inventory.digest().as_bytes());
                SlateLot {
                    revision: source.revision,
                    projection: source.projection,
                    inventory,
                }
            })
            .collect();
        let digest = Digest32::of(
            "forl.unitops.measured-crude-slate.provisional.v1",
            &record.into_bytes(),
        );
        Ok(Self {
            layout,
            inventory,
            lots,
            residue_slots,
            endpoints: shallowest..=deepest,
            as_of: as_of.clone(),
            digest,
        })
    }

    pub fn layout(&self) -> &ComponentLayout {
        &self.layout
    }
    pub fn inventory(&self) -> &StreamInventory {
        &self.inventory
    }
    pub fn as_of(&self) -> &AsOf<SimTimeNs> {
        &self.as_of
    }
    pub fn lots(&self) -> &[SlateLot] {
        &self.lots
    }
    pub fn residue_slots(&self) -> &BTreeMap<i16, ComponentIx> {
        &self.residue_slots
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }

    /// Usable on the whole slate or a physical tank withdrawal on this layout.
    /// The shallowest supported endpoint limits the operating cut. Deeper
    /// *measured* TBP bins from other lots therefore also go to bottoms.
    pub fn cut_card(
        &self,
        cutpoints: AtmosphericCutpoints,
        companion_recoveries: impl IntoIterator<Item = (FeedAccount, Recoveries)>,
    ) -> Result<CutCard, AssayChargeError> {
        atmospheric_card(
            &self.layout,
            self.endpoints.clone(),
            self.residue_slots.values().copied(),
            cutpoints,
            companion_recoveries,
        )
    }
}

fn common_layout(
    base: &ComponentLayout,
    residues: &BTreeMap<i16, &ComponentLayout>,
) -> Result<(ComponentLayout, BTreeMap<i16, ComponentIx>), SlateError> {
    if residues.is_empty() {
        return Ok((base.clone(), BTreeMap::new()));
    }
    if residues.len() == 1 {
        // Keep the original layout identity when every residue has the same endpoint.
        let (&endpoint, &source) = residues.first_key_value().expect("one residue");
        let (index, _) = source.slots().last().expect("residue after coarse roster");
        return Ok((source.clone(), BTreeMap::from([(endpoint, *index)])));
    }
    let mut slots = base.slots().to_vec();
    let mut indices = BTreeMap::new();
    let mut revision = Encoder::new();
    revision.field(base.digest().as_bytes());
    for (&endpoint, source) in residues {
        let index =
            ComponentIx(u32::try_from(slots.len()).map_err(|_| SlateError::TooManyComponents)?);
        let kind: &ComponentKind = &source.slots()[base.slots().len()].1;
        slots.push((index, kind.clone()));
        indices.insert(endpoint, index);
        revision.field(&endpoint.to_le_bytes());
        revision.field(source.digest().as_bytes());
    }
    let revision = DependencyRef {
        kind: ReferenceKind::parse("tbp5c-measured-slate").expect("static reference"),
        digest: Digest32::of(
            "forl.unitops.slate-layout.provisional.v1",
            &revision.into_bytes(),
        ),
    };
    Ok((
        ComponentLayout::new(revision, slots).map_err(SlateError::Layout)?,
        indices,
    ))
}
