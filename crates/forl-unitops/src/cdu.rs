//! Material routing at a characterized atmospheric-column operating point (§16.5).
pub mod assay;
use forl_balance::{ApportionmentError, ApportionmentReceipt, IntegerApportioner};
use forl_stream::{
    ComponentIx, ComponentLayout, InventoryError, MaterialAmount, RecipientWeight, SplitError,
    StreamInventory, TraceAccount,
};
use forl_types::{Digest32, Encoder};
use std::collections::BTreeMap;

/// Canonical recovery-vector order. Earlier ports win exact apportionment ties.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(usize)]
pub enum Draw {
    OffGas,
    Naphtha,
    Kerosene,
    Diesel,
    AtmosphericGasOil,
    AtmosphericResidue,
    SourWater,
}

impl Draw {
    pub const ALL: [Self; 7] = [
        Self::OffGas,
        Self::Naphtha,
        Self::Kerosene,
        Self::Diesel,
        Self::AtmosphericGasOil,
        Self::AtmosphericResidue,
        Self::SourWater,
    ];

    pub fn exclusive(self) -> Recoveries {
        let mut weights = [0; 7];
        weights[self as usize] = 1;
        weights
    }
}

/// Relative integer shares, in `Draw::ALL` order, on a single account.
pub type Recoveries = [u64; 7];

#[derive(Clone, Copy, Debug, Ord, PartialOrd, Eq, PartialEq)]
pub enum FeedAccount {
    Component(ComponentIx),
    FreeTrace(TraceAccount),
}

#[derive(Debug, PartialEq, Eq)]
pub enum CutError {
    UnknownComponent(ComponentIx),
    BoundOrganicChlorine(ComponentIx),
    DuplicateRecovery(FeedAccount),
    MissingRecovery(FeedAccount),
    Split(SplitError<ApportionmentError>),
    Inventory(InventoryError),
}

#[derive(Debug)]
pub struct CutCard {
    layout: [u8; 32],
    recoveries: BTreeMap<FeedAccount, Recoveries>,
    digest: Digest32,
}

#[derive(Debug)]
pub struct CutProducts {
    /// Port inventories in `Draw::ALL` order.
    pub streams: [StreamInventory; 7],
    /// Canonical recovery-vector order, then account order within each group.
    pub receipts: Vec<ApportionmentReceipt>,
}

impl CutProducts {
    pub fn stream(&self, draw: Draw) -> &StreamInventory {
        &self.streams[draw as usize]
    }
}

#[derive(Default)]
struct FeedGroup {
    rows: Vec<(ComponentIx, MaterialAmount)>,
    traces: Vec<(TraceAccount, i64)>,
}

impl CutCard {
    /// Bind component identities to the material layout. Every nonzero feed
    /// account must have a recovery on use; inactive slots may be omitted.
    /// Organic chlorine follows the recovery of its bound pseudocomponent.
    pub fn new(
        layout: &ComponentLayout,
        rows: impl IntoIterator<Item = (FeedAccount, Recoveries)>,
    ) -> Result<Self, CutError> {
        let mut recoveries = BTreeMap::new();
        for (account, weights) in rows {
            match account {
                FeedAccount::Component(ix) => {
                    if layout.slots().binary_search_by_key(&ix, |s| s.0).is_err() {
                        return Err(CutError::UnknownComponent(ix));
                    }
                }
                FeedAccount::FreeTrace(TraceAccount::OrganicChlorine(ix)) => {
                    return Err(CutError::BoundOrganicChlorine(ix));
                }
                FeedAccount::FreeTrace(_) => {}
            }
            let denominator = weights.iter().try_fold(0u64, |sum, &w| sum.checked_add(w));
            let err = match denominator {
                Some(0) => Some(ApportionmentError::ZeroDenominator),
                None => Some(ApportionmentError::DenominatorOverflow),
                _ => None,
            };
            if let Some(error) = err {
                return Err(CutError::Split(SplitError::Apportionment(error)));
            }
            if recoveries.insert(account, weights).is_some() {
                return Err(CutError::DuplicateRecovery(account));
            }
        }
        let mut record = Encoder::new();
        record.field(layout.digest().as_bytes());
        record.field(&(recoveries.len() as u64).to_le_bytes());
        for (&account, weights) in &recoveries {
            match account {
                FeedAccount::Component(ix) => {
                    record.field(b"component");
                    record.field(&ix.0.to_le_bytes());
                }
                FeedAccount::FreeTrace(trace) => {
                    record.field(b"free-trace");
                    // Reuse the stream owner's canonical chemical identity.
                    let identity = StreamInventory::new(layout, [], [(trace, 1)])
                        .map_err(CutError::Inventory)?;
                    record.field(identity.digest().as_bytes());
                }
            }
            for weight in weights {
                record.field(&weight.to_le_bytes());
            }
        }
        let digest = Digest32::of("forl.unitops.cut-card.provisional.v1", &record.into_bytes());
        Ok(Self {
            layout: *layout.digest().as_bytes(),
            recoveries,
            digest,
        })
    }

    pub fn layout_digest(&self) -> Digest32 {
        Digest32::from_bytes(self.layout)
    }

    /// Bind the actual recovery table and layout, independent of row order.
    /// This is a model identity, not evidence of operating-point qualification.
    pub fn configuration_digest(&self) -> Digest32 {
        self.digest
    }

    /// Execute one separation interval. These are pre-evaluated recoveries
    /// for this operating point; the material kernel neither estimates nor
    /// renormalizes missing draw weights.
    pub fn run(
        &self,
        layout: &ComponentLayout,
        feed: &StreamInventory,
    ) -> Result<CutProducts, CutError> {
        if self.layout != *layout.digest().as_bytes() || feed.layout_digest() != layout.digest() {
            return Err(CutError::Inventory(InventoryError::LayoutMismatch));
        }
        let weights = |key| {
            self.recoveries
                .get(&key)
                .copied()
                .ok_or(CutError::MissingRecovery(key))
        };
        let mut groups = BTreeMap::<Recoveries, FeedGroup>::new();
        for (&ix, &row) in feed.rows() {
            groups
                .entry(weights(FeedAccount::Component(ix))?)
                .or_default()
                .rows
                .push((ix, row));
        }
        for (&trace, &amount) in feed.traces() {
            let key = match trace {
                TraceAccount::OrganicChlorine(ix) => FeedAccount::Component(ix),
                _ => FeedAccount::FreeTrace(trace),
            };
            groups
                .entry(weights(key)?)
                .or_default()
                .traces
                .push((trace, amount));
        }
        let mut outlets: [Vec<StreamInventory>; 7] = std::array::from_fn(|_| Vec::new());
        let mut receipts = Vec::new();
        for (weights, group) in groups {
            let material = StreamInventory::new(layout, group.rows, group.traces)
                .map_err(CutError::Inventory)?;
            let recipients = Draw::ALL.map(|port| RecipientWeight {
                component: ComponentIx(port as u32),
                weight: weights[port as usize],
            });
            let split = material
                .split(&IntegerApportioner, &recipients)
                .map_err(CutError::Split)?;
            receipts.extend(split.receipts);
            for (outlet, (_, leg)) in outlets.iter_mut().zip(split.children) {
                if !leg.rows().is_empty() || !leg.traces().is_empty() {
                    outlet.push(leg);
                }
            }
        }
        let mut products = Vec::with_capacity(outlets.len());
        for legs in outlets {
            products.push(StreamInventory::mix(layout, &legs).map_err(CutError::Inventory)?);
        }
        Ok(CutProducts {
            streams: products.try_into().expect("one inventory per draw"),
            receipts,
        })
    }
}
