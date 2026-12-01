//! Material-basis interface used by stream splits, physical draws and assay cuts.
#![forbid(unsafe_code)]

mod layout;
pub use layout::{ComponentKind, ComponentLayout, FormulaColumn, LayoutError};

mod tbp_named;
pub use tbp_named::{TbpBindingError, TbpLump, TbpSpecies, TbpSpeciesBinding};

mod tbp_curve;
pub use tbp_curve::{TbpCurveError, TbpKnot, TbpShape};

mod tbp;
pub use tbp::{TbpBasisPair, TbpGrid, TbpLayoutError};

mod structural;
pub use structural::{StructuralInventory, StructuralMapError, StructuralProjection};

use forl_types::Digest32;

/// Stable index in the caller's versioned component layout.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ComponentIx(pub u32);

/// A card's exact integer weight. The denominator is the sum of all weights.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RecipientWeight {
    pub component: ComponentIx,
    pub weight: u64,
}

/// Entries correspond one-for-one to the input recipients, in component order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ColumnSplit<R> {
    pub amounts: Box<[i128]>,
    pub receipt: R,
}

/// Inject this interface into lower-layer consumers to keep the dependency
/// from the balance implementation to the material basis one-way.
pub trait ExactApportioner {
    type Receipt;
    type Error;

    /// Split an exact signed quantity over unique, strictly increasing indices.
    /// The column identity supplied by the caller includes its layout revision.
    fn apportion(
        &self,
        column: Digest32,
        total: i128,
        recipients: &[RecipientWeight],
    ) -> Result<ColumnSplit<Self::Receipt>, Self::Error>;
}

pub mod realizability;
