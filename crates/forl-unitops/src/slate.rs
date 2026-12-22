//! Two physical routing pools for comparing crude slates (§13.10, §15.4).
//!
//! The measured assay projection supplies both the treating and bottoms
//! charges. A sharp cut runs on the existing atmospheric card. Pooling occurs
//! only after verifying exact recombination on the original TBP layout.
//! Measured endpoint residue has no internal curve and stays in bottoms.

use crate::cdu::Draw;
use crate::cdu::assay::{AssayChargeError, AssayedCharge, AtmosphericCutpoints};
use forl_assay::{AssayAmounts, AssayCut, EvidenceLane};
use forl_basis::ComponentIx;
use forl_stream::{InventoryError, MaterialAmount, StreamInventory, TraceAccount};
use forl_types::{Digest32, Encoder};

#[derive(Debug, Eq, PartialEq)]
pub enum ParcelError {
    Assay(AssayChargeError),
    Inventory(InventoryError),
    UnexpectedSpecies(ComponentIx),
    UnexpectedTrace(TraceAccount),
    Unbalanced,
    Overflow,
}

impl ParcelError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Assay(error) => error.refusal_code(),
            Self::Inventory(InventoryError::Overflow) | Self::Overflow | Self::Unbalanced => {
                Some(102)
            }
            _ => None,
        }
    }
}

/// One sample on the assay's absolute inventory basis. No yield multiplier,
/// external companion stock or density conversion is implicit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CrudeParcel {
    revision: Digest32,
    cut: Digest32,
    lane: EvidenceLane,
    cutoff_c: i16,
    whole: AssayAmounts,
    overhead: AssayAmounts,
    bottoms: AssayAmounts,
    digest: Digest32,
}

fn aggregate(stream: &StreamInventory) -> Result<AssayAmounts, ParcelError> {
    let mut sum = AssayAmounts::default();
    for (&ix, &row) in stream.rows() {
        let MaterialAmount::Attributed { bulk_umol, ash_ug } = row else {
            return Err(ParcelError::UnexpectedSpecies(ix));
        };
        for (total, amount) in sum.bulk_umol.iter_mut().zip(bulk_umol) {
            *total = total.checked_add(amount).ok_or(ParcelError::Overflow)?;
        }
        sum.ash_ug = sum
            .ash_ug
            .checked_add(ash_ug)
            .ok_or(ParcelError::Overflow)?;
    }
    // Bound chlorine may be the only nonzero account in a sparse bin.
    for (&trace, &nmol) in stream.traces() {
        if !matches!(trace, TraceAccount::OrganicChlorine(_)) {
            return Err(ParcelError::UnexpectedTrace(trace));
        }
        sum.organic_chlorine_nmol = sum
            .organic_chlorine_nmol
            .checked_add(nmol)
            .ok_or(ParcelError::Overflow)?;
    }
    Ok(sum)
}

impl CrudeParcel {
    /// Pool all TBP bins below `cutoff_c` for treating. Bins starting at the
    /// boundary or above it plus all measured residue feed the bottoms outlet.
    /// The endpoint and five-degree grid checks are the CDU's own checks.
    pub fn from_cut<R>(cut: &AssayCut<R>, cutoff_c: i16) -> Result<Self, ParcelError> {
        use ParcelError::{Assay, Inventory};
        let layout = cut.layout();
        let empty = StreamInventory::new(layout, [], []).map_err(Inventory)?;
        let charge = AssayedCharge::from_cut(cut, &empty).map_err(Assay)?;
        // Collapse the four lighter cuts into the last distillate port.
        let boundaries =
            AtmosphericCutpoints::new([-50, -50, -50, -50, cutoff_c]).map_err(Assay)?;
        let card = charge.cut_card(boundaries, []).map_err(Assay)?;
        let products = card
            .run(layout, charge.inventory())
            .map_err(|error| Assay(AssayChargeError::Cut(error)))?;
        let distillate = products.stream(Draw::AtmosphericGasOil);
        let residue = products.stream(Draw::AtmosphericResidue);
        let recombined = StreamInventory::mix(layout, &[distillate.clone(), residue.clone()])
            .map_err(Inventory)?;
        if &recombined != charge.inventory() {
            return Err(ParcelError::Unbalanced);
        }
        let mut identity = Encoder::new();
        identity.field(cut.revision_digest().as_bytes());
        identity.field(cut.digest().as_bytes());
        identity.field(&cutoff_c.to_le_bytes());
        identity.field(card.configuration_digest().as_bytes());
        identity.field(distillate.digest().as_bytes());
        identity.field(residue.digest().as_bytes());
        Ok(Self {
            revision: cut.revision_digest(),
            cut: cut.digest(),
            lane: cut.lane(),
            cutoff_c,
            whole: aggregate(charge.inventory())?,
            overhead: aggregate(distillate)?,
            bottoms: aggregate(residue)?,
            digest: Digest32::of("forl.unitops.crude-parcel.v1", &identity.into_bytes()),
        })
    }

    pub fn whole(&self) -> AssayAmounts {
        self.whole
    }
    pub fn overhead(&self) -> AssayAmounts {
        self.overhead
    }
    pub fn bottoms(&self) -> AssayAmounts {
        self.bottoms
    }
    pub fn cutoff_c(&self) -> i16 {
        self.cutoff_c
    }
    pub fn lane(&self) -> EvidenceLane {
        self.lane
    }
    pub fn revision_digest(&self) -> Digest32 {
        self.revision
    }
    pub fn cut_digest(&self) -> Digest32 {
        self.cut
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}
