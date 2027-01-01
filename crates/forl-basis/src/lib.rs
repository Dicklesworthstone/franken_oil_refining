//! Material-basis interface used by stream splits, physical draws and assay cuts.
#![forbid(unsafe_code)]

mod layout;
pub use layout::{
    Census, ComponentKind, ComponentLayout, FormulaColumn, LayoutError, SplitColumns,
};

mod tbp_named;
pub use tbp_named::{TbpBindingError, TbpLump, TbpSpecies, TbpSpeciesBinding};

mod tbp_curve;
pub use tbp_curve::{TbpCurveError, TbpKnot, TbpShape};

mod tbp;
pub use tbp::{TbpBasisPair, TbpGrid, TbpLayoutError};

mod structural;
pub use structural::{StructuralInventory, StructuralMapError, StructuralProjection};

pub mod cut;
pub mod map;

pub mod isomer;
pub use isomer::{
    BANNED_PREFIX_STEMS, CatalogueEntry, CollisionSource, FS_CORPUS_SPECIES_IDS, FS_REV_PINNED,
    FixtureStoreId, ForlCatalogue, FsIdInventory, FsSpeciesIdText, IsomerClass, IsomerError,
    OwnerRulingRef, PrefixScope, QualifiedSpecies, SpeciesCrosswalkRow, SpeciesOrigin,
    UNIQUE_FORMULA_TOKENS, forl_qualified_name, fs_defined_binding, fs_id_to_slot, guard_bind,
    is_banned_prefix, is_forbidden_multi_isomer_formula, is_rejected_r1_formula_spelling,
    lump_isomer_class, parse_catalogue_tsv_bytes, parse_tbp_slot, qualify, qualify_mint_token,
    reject_lump_as_species, slot_isomer_class, slot_lineage_digest, unique_formula_token,
};

use forl_types::Digest32;
use std::sync::Arc;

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

    /// The same split for a caller with many columns for the same recipients. The amounts replace what `amounts` held, and the receipt may share
    /// the list instead of copying it. It says what [`Self::apportion`] says.
    ///
    /// # Errors
    ///
    /// Those of [`Self::apportion`]. What `amounts` holds then means nothing.
    fn apportion_into(
        &self,
        column: Digest32,
        total: i128,
        recipients: &Arc<[RecipientWeight]>,
        amounts: &mut Vec<i128>,
    ) -> Result<Self::Receipt, Self::Error> {
        let split = self.apportion(column, total, recipients)?;
        amounts.clear();
        amounts.extend_from_slice(&split.amounts);
        Ok(split.receipt)
    }
}

pub mod realizability;
