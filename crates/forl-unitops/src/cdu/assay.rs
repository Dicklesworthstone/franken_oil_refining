//! Ideal atmospheric cuts on the measured TBP basis (§15.4). Boundaries and
//! named-account recoveries are supplied by the operating point.
mod cargo;
mod slate;
pub use cargo::{CargoError, CargoProjection};
pub use slate::{AssaySlate, SlateError, SlateLot};

use super::{CutCard, CutError, CutProducts, Draw, FeedAccount, Recoveries};
use forl_assay::{AsOf, AssayCut, EvidenceLane, SimTimeNs};
use forl_basis::{ComponentIx, ComponentKind, ComponentLayout, TbpGrid};
use forl_stream::{InventoryError, MaterialAmount, StreamInventory, TraceAccount};
use forl_types::Digest32;
use std::ops::RangeInclusive;

#[derive(Debug, PartialEq, Eq)]
pub enum AssayChargeError {
    InvalidCutpoints,
    /// An undifferentiated measured residue cannot supply an interior yield.
    BeyondMeasuredEndpoint {
        requested_c: i16,
        endpoint_c: i16,
    },
    /// The TBP component or its bound chlorine already belongs to the assay.
    AssayAccountOverride(ComponentIx),
    Inventory(InventoryError),
    Cut(CutError),
}

impl AssayChargeError {
    /// §15.4 refuses extrapolation beyond a measured potstill endpoint.
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::BeyondMeasuredEndpoint { .. } => Some(106),
            _ => None,
        }
    }
}

/// Upper AET boundaries (°C) of off-gas, naphtha, kerosene, diesel and
/// atmospheric gas oil, respectively. All remaining hydrocarbon goes to bottoms.
/// Equal adjacent bounds deliberately leave the corresponding draw empty.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AtmosphericCutpoints([i16; 5]);

impl AtmosphericCutpoints {
    pub fn new(upper_c: [i16; 5]) -> Result<Self, AssayChargeError> {
        if upper_c.windows(2).any(|pair| pair[0] > pair[1])
            || upper_c
                .iter()
                .any(|c| !(-50..=850).contains(c) || c % 5 != 0)
        {
            return Err(AssayChargeError::InvalidCutpoints);
        }
        Ok(Self(upper_c))
    }

    fn draw(&self, lower_c: i16) -> Draw {
        Draw::ALL[self.0.partition_point(|upper| *upper <= lower_c)]
    }
}

fn named_slot(layout: &ComponentLayout, ix: ComponentIx) -> bool {
    layout
        .slots()
        .binary_search_by_key(&ix, |(index, _)| *index)
        .is_ok_and(|i| {
            matches!(
                &layout.slots()[i].1,
                ComponentKind::DefinedSpecies { .. } | ComponentKind::AttributedLump { .. }
            )
        })
}

/// A complete material charge bound to the assay revision and projection that
/// produced it. Native split, mix, tank and process APIs consume its inventory.
#[derive(Debug)]
pub struct AssayedCharge<'a> {
    layout: &'a ComponentLayout,
    inventory: StreamInventory,
    revision: Digest32,
    projection: Digest32,
    base_layout: Digest32,
    lane: EvidenceLane,
    as_of: &'a AsOf<SimTimeNs>,
    endpoint_c: i16,
    residue: Option<ComponentIx>,
}

impl<'a> AssayedCharge<'a> {
    /// Measured bulk, ash and bound organic chlorine come from the assay.
    /// The companion inventory carries separately measured named light ends,
    /// salts and free traces on the cut's actual (possibly extended) layout.
    pub fn from_cut<R>(
        cut: &'a AssayCut<R>,
        companions: &StreamInventory,
    ) -> Result<Self, AssayChargeError> {
        let layout = cut.layout();
        if companions.layout_digest() != layout.digest() {
            return Err(AssayChargeError::Inventory(InventoryError::LayoutMismatch));
        }
        for &slot in companions.rows().keys() {
            if !named_slot(layout, slot) {
                return Err(AssayChargeError::AssayAccountOverride(slot));
            }
        }
        for trace in companions.traces().keys() {
            if let TraceAccount::OrganicChlorine(slot) = trace {
                return Err(AssayChargeError::AssayAccountOverride(*slot));
            }
        }
        let rows = cut.rows().iter().map(|(&ix, amount)| {
            (
                ix,
                MaterialAmount::Attributed {
                    bulk_umol: amount.bulk_umol,
                    ash_ug: amount.ash_ug,
                },
            )
        });
        let chlorine = cut
            .rows()
            .iter()
            .filter(|(_, a)| a.organic_chlorine_nmol != 0)
            .map(|(&ix, a)| (TraceAccount::OrganicChlorine(ix), a.organic_chlorine_nmol));
        let inventory = StreamInventory::new(
            layout,
            rows.chain(companions.rows().iter().map(|(&ix, &amount)| (ix, amount))),
            chlorine.chain(
                companions
                    .traces()
                    .iter()
                    .map(|(&account, &amount)| (account, amount)),
            ),
        )
        .map_err(AssayChargeError::Inventory)?;
        Ok(Self {
            layout,
            inventory,
            revision: cut.revision_digest(),
            projection: cut.digest(),
            base_layout: cut.base_layout_digest(),
            lane: cut.lane(),
            as_of: cut.as_of(),
            endpoint_c: cut.endpoint_c(),
            residue: cut.residue_slot(),
        })
    }

    pub fn inventory(&self) -> &StreamInventory {
        &self.inventory
    }
    pub fn layout(&self) -> &ComponentLayout {
        self.layout
    }
    pub fn revision_digest(&self) -> Digest32 {
        self.revision
    }
    pub fn projection_digest(&self) -> Digest32 {
        self.projection
    }

    /// Construct the same native card used by the operating flowsheet. Any
    /// proportional charge stored or drawn on this layout can reuse the card.
    /// External rows may specify only named-stock and free-trace recoveries.
    pub fn cut_card(
        &self,
        cutpoints: AtmosphericCutpoints,
        companion_recoveries: impl IntoIterator<Item = (FeedAccount, Recoveries)>,
    ) -> Result<CutCard, AssayChargeError> {
        atmospheric_card(
            self.layout,
            self.endpoint_c..=self.endpoint_c,
            self.residue,
            cutpoints,
            companion_recoveries,
        )
    }

    /// Run the full supplied charge once. Named components and free traces
    /// without explicit recoveries fail through the native CutCard checks.
    pub fn distill(
        &self,
        cutpoints: AtmosphericCutpoints,
        companion_recoveries: impl IntoIterator<Item = (FeedAccount, Recoveries)>,
    ) -> Result<CutProducts, AssayChargeError> {
        self.cut_card(cutpoints, companion_recoveries)?
            .run(self.layout, &self.inventory)
            .map_err(AssayChargeError::Cut)
    }
}

fn atmospheric_card(
    layout: &ComponentLayout,
    measured_endpoints: RangeInclusive<i16>,
    residues: impl IntoIterator<Item = ComponentIx>,
    cutpoints: AtmosphericCutpoints,
    companion_recoveries: impl IntoIterator<Item = (FeedAccount, Recoveries)>,
) -> Result<CutCard, AssayChargeError> {
    let shallowest = *measured_endpoints.start();
    if cutpoints.0[4] > shallowest {
        return Err(AssayChargeError::BeyondMeasuredEndpoint {
            requested_c: cutpoints.0[4],
            endpoint_c: shallowest,
        });
    }
    let mut rows = Vec::new();
    for &(ix, _) in layout.slots() {
        if let Some((lower_c, _)) = TbpGrid::FiveDegrees.bounds_c(ix)
            && lower_c < *measured_endpoints.end()
        {
            rows.push((
                FeedAccount::Component(ix),
                cutpoints.draw(lower_c).exclusive(),
            ));
        }
    }
    for ix in residues {
        rows.push((
            FeedAccount::Component(ix),
            Draw::AtmosphericResidue.exclusive(),
        ));
    }
    for (account, recovery) in companion_recoveries {
        match account {
            FeedAccount::Component(ix) if !named_slot(layout, ix) => {
                return Err(AssayChargeError::AssayAccountOverride(ix));
            }
            FeedAccount::FreeTrace(TraceAccount::OrganicChlorine(ix)) => {
                return Err(AssayChargeError::AssayAccountOverride(ix));
            }
            _ => rows.push((account, recovery)),
        }
    }
    CutCard::new(layout, rows).map_err(AssayChargeError::Cut)
}
