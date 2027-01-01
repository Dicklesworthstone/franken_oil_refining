//! Ideal atmospheric cuts on the measured TBP basis (§15.4). Boundaries and
//! named-account recoveries are supplied by the operating point.
mod cargo;
mod slate;
pub use cargo::{CargoError, CargoProjection};
pub use slate::{AssaySlate, SlateError, SlateLot};

use super::{CutCard, CutError, CutProducts, Draw, FeedAccount, Recoveries};
use forl_assay::contaminants::{Contaminant, ContaminantError};
use forl_assay::{AsOf, AssayCut, EvidenceLane, SimTimeNs};
use forl_basis::cut::{CutAccount, OxygenEvidence, OxygenShort};
use forl_basis::{ComponentIx, ComponentKind, ComponentLayout, TbpGrid};
use forl_stream::{
    AtomicWeights, InventoryError, MaterialAmount, StreamInventory, StructureError, TraceAccount,
};
use forl_types::Digest32;
use std::collections::{BTreeMap, BTreeSet};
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
    /// The crude's contaminants come from its assay, and the light ends name one as well.
    ContaminantOverride(TraceAccount),
    /// This slot does not take the crude's water.
    NotWater(ComponentIx),
    /// An unknown contaminant is 203, which forl-assay raises.
    Contaminant(ContaminantError),
    Structure(StructureError),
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

    /// A whole crude with every contaminant of §15.5. The salts, the metals, the water and the sediment come from the assay as well as the acid of
    /// each cut, so `light_ends` may hold none of them. The crude's basic nitrogen and refractory sulfur go along if they are known. `water` and
    /// `sediment` are their slots in the layout of the cut.
    ///
    /// Beside the charge comes each cut whose measured oxygen is too little for its acids to be carboxylic.
    ///
    /// # Errors
    ///
    /// 203 if a contaminant is not known. A stream cannot say of a trace that nobody measured it, so it must not say zero.
    pub fn from_crude<R>(
        cut: &'a AssayCut<R>,
        light_ends: &StreamInventory,
        weights: &AtomicWeights,
        water: ComponentIx,
        sediment: ComponentIx,
    ) -> Result<(Self, BTreeMap<ComponentIx, OxygenShort>), AssayChargeError> {
        use AssayChargeError::{AssayAccountOverride, ContaminantOverride, NotWater};
        let layout = cut.layout();
        let kinds = |ix| layout.slots().iter().find(|(i, _)| *i == ix).map(|s| &s.1);
        if !matches!(kinds(water), Some(ComponentKind::DefinedSpecies { atoms, .. }) if atoms.as_ref() == [(1, 2), (8, 1)])
        {
            return Err(NotWater(water));
        }
        for slot in [water, sediment] {
            if light_ends.rows().contains_key(&slot) {
                return Err(AssayAccountOverride(slot));
            }
        }
        if let Some(&trace) = light_ends.traces().keys().next() {
            return Err(ContaminantOverride(trace));
        }
        let mut rows: Vec<_> = light_ends.rows().iter().map(|(&ix, &n)| (ix, n)).collect();
        let mut traces = Vec::new();
        for contaminant in Contaminant::ALL {
            let amount = cut
                .contaminant(contaminant)
                .map_err(AssayChargeError::Contaminant)?
                .amount;
            let trace = match contaminant {
                Contaminant::SodiumChloride => TraceAccount::SodiumChloride,
                Contaminant::MagnesiumChloride => TraceAccount::MagnesiumChloride,
                Contaminant::CalciumChloride => TraceAccount::CalciumChloride,
                Contaminant::Sodium => TraceAccount::Sodium,
                Contaminant::Mercury => TraceAccount::Mercury,
                Contaminant::Arsenic => TraceAccount::Arsenic,
                Contaminant::Silicon => TraceAccount::Silicon,
                Contaminant::Water => {
                    let (umol, carry_nmol) = (amount, 0);
                    rows.push((water, MaterialAmount::Species { umol, carry_nmol }));
                    continue;
                }
                Contaminant::Sediment => {
                    let (bulk_umol, ash_ug) = ([0; 7], amount);
                    rows.push((sediment, MaterialAmount::Attributed { bulk_umol, ash_ug }));
                    continue;
                }
            };
            traces.push((trace, amount));
        }
        let companions = StreamInventory::new(layout, rows, traces);
        let companions = companions.map_err(AssayChargeError::Inventory)?;
        let mut charge = Self::from_cut(cut, &companions)?;

        cut.bound(CutAccount::Acid)
            .map_err(AssayChargeError::Contaminant)?;
        let mut known = BTreeMap::<ComponentIx, Vec<_>>::new();
        for account in [
            CutAccount::Acid,
            CutAccount::BasicNitrogen,
            CutAccount::RefractorySulfur,
        ] {
            let Ok(held) = cut.bound(account) else {
                continue;
            };
            // A cut that has none of it says so.
            let cuts: BTreeSet<_> = cut.rows().keys().chain(held.keys()).collect();
            for ix in cuts {
                let amount = held.get(ix).copied().unwrap_or(0);
                known.entry(*ix).or_default().push((account, amount));
            }
        }
        let oxygen = match cut.lane() {
            EvidenceLane::SyntheticTruth => OxygenEvidence::Declared,
            _ => OxygenEvidence::Measured,
        };
        let known = known.into_iter().map(|(ix, said)| (ix, said, oxygen));
        let (inventory, short) = charge
            .inventory
            .with_structure(layout, weights, known)
            .map_err(AssayChargeError::Structure)?;
        charge.inventory = inventory;
        Ok((charge, short))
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
