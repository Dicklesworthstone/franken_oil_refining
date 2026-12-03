//! Inventory-bound, estimated blending properties for homogeneous Newtonian oils.
//!
//! Characterization is tied to one exact material snapshot, layout, atomic-weight
//! edition and declared temperature. Only a native homogeneous split propagates
//! that characterization to a draw. Refutas evaluates the actual resulting masses;
//! it does not create material or grant laboratory, custody or release authority.
//! Exact elemental constraints remain owned by crate::ElementQualitySpec.

mod grade;
mod rule;

pub use grade::{BlendGrade, GradeAssessment, GradeFailure};
pub use rule::{BlendInput, BlendQuality, BlendReceipt, BlendResult, RefutasCard};

use crate::{
    AtomicWeights, ComponentIx, ComponentLayout, ExactApportioner, InventoryError,
    RecipientWeight, SplitError, StreamInventory,
};
use forl_types::{DependencyRef, Digest32, Encoder, ReferenceKind};

#[derive(Debug, PartialEq)]
pub enum BlendError {
    InvalidCharacterization,
    InvalidCard,
    InvalidGrade,
    LayoutMismatch,
    WeightMismatch,
    StaleInventory {
        expected: Digest32,
        actual: Digest32,
    },
    TemperatureMismatch {
        expected_mk: u32,
        actual_mk: u32,
    },
    OutsideViscosityDomain {
        value_cst: f64,
        bounds_cst: [f64; 2],
    },
    DuplicateInput(ReferenceKind),
    EmptyBlend,
    NonfiniteEvaluation,
    Overflow,
    Inventory(InventoryError),
}

impl BlendError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidCharacterization
            | Self::InvalidCard
            | Self::InvalidGrade
            | Self::DuplicateInput(_) => Some(902),
            Self::TemperatureMismatch { .. }
            | Self::OutsideViscosityDomain { .. }
            | Self::EmptyBlend
            | Self::NonfiniteEvaluation => Some(106),
            Self::Overflow | Self::Inventory(InventoryError::Overflow) => Some(102),
            Self::LayoutMismatch
            | Self::WeightMismatch
            | Self::StaleInventory { .. }
            | Self::Inventory(_) => None,
        }
    }

    pub const fn raised_by(&self) -> &'static str {
        "forl-stream"
    }
}

impl std::fmt::Display for BlendError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for BlendError {}

fn valid_viscosity(value: f64) -> bool {
    value.is_finite() && value > 0.0 && value + 0.8 > 1.0
}

fn physical_mass(
    layout: &ComponentLayout,
    weights: &AtomicWeights,
    inventory: &StreamInventory,
) -> Result<u128, BlendError> {
    let elements = inventory.elements(layout).map_err(BlendError::Inventory)?;
    let mass = weights.mass_fg(&elements).map_err(BlendError::Inventory)?;
    u128::try_from(mass).map_err(|_| BlendError::Overflow)
}

fn source_fields(encoded: &mut Encoder, source: &DependencyRef) {
    encoded.field(source.kind.as_str().as_bytes());
    encoded.field(source.digest.as_bytes());
}

/// A supplied homogeneous-oil characterization bound to its exact inventory.
///
/// The viscosity is an estimate at temperature_mk, in absolute millikelvin. The
/// caller supplies its characterization provenance; admission does not verify an
/// assay or certify that the actual liquid is Newtonian or homogeneous.
/// Empty stocks are admitted so exact zero draws can retain their lineage.
#[derive(Clone, Debug, PartialEq)]
pub struct CharacterizedStock {
    inventory: StreamInventory,
    weights: Digest32,
    source: DependencyRef,
    temperature_mk: u32,
    viscosity_cst: f64,
    mass_fg: u128,
}

impl CharacterizedStock {
    pub fn new(
        layout: &ComponentLayout,
        weights: &AtomicWeights,
        inventory: StreamInventory,
        source: DependencyRef,
        temperature_mk: u32,
        viscosity_cst: f64,
    ) -> Result<Self, BlendError> {
        if temperature_mk == 0 || !valid_viscosity(viscosity_cst) {
            return Err(BlendError::InvalidCharacterization);
        }
        if inventory.layout_digest() != layout.digest() {
            return Err(BlendError::LayoutMismatch);
        }
        let mass_fg = physical_mass(layout, weights, &inventory)?;
        Ok(Self {
            inventory,
            weights: weights.digest(),
            source,
            temperature_mk,
            viscosity_cst,
            mass_fg,
        })
    }

    pub fn inventory(&self) -> &StreamInventory {
        &self.inventory
    }

    pub fn into_inventory(self) -> StreamInventory {
        self.inventory
    }

    pub fn source(&self) -> &DependencyRef {
        &self.source
    }

    pub fn layout_digest(&self) -> Digest32 {
        self.inventory.layout_digest()
    }

    pub fn weights_digest(&self) -> Digest32 {
        self.weights
    }

    pub fn mass_fg(&self) -> u128 {
        self.mass_fg
    }

    pub fn temperature_mk(&self) -> u32 {
        self.temperature_mk
    }

    pub fn viscosity_cst(&self) -> f64 {
        self.viscosity_cst
    }

    pub fn digest(&self) -> Digest32 {
        let mut encoded = Encoder::new();
        encoded.field(b"estimated-homogeneous-newtonian-oil");
        encoded.field(self.inventory.digest().as_bytes());
        encoded.field(self.weights.as_bytes());
        source_fields(&mut encoded, &self.source);
        encoded.field(&self.temperature_mk.to_le_bytes());
        encoded.field(&self.viscosity_cst.to_bits().to_le_bytes());
        encoded.field(&self.mass_fg.to_le_bytes());
        Digest32::of(
            "forl.blend.characterized-stock.provisional.v1",
            &encoded.into_bytes(),
        )
    }

    /// Reject reuse after a reaction, receipt, withdrawal, layout change or
    /// atomic-weight change. A matching component index is not a binding.
    pub fn check_binding(
        &self,
        layout: &ComponentLayout,
        weights: &AtomicWeights,
        actual: &StreamInventory,
    ) -> Result<(), BlendError> {
        if self.layout_digest() != layout.digest()
            || actual.layout_digest() != layout.digest()
        {
            return Err(BlendError::LayoutMismatch);
        }
        if self.weights != weights.digest() {
            return Err(BlendError::WeightMismatch);
        }
        let expected = self.inventory.digest();
        let actual = actual.digest();
        if expected != actual {
            return Err(BlendError::StaleInventory { expected, actual });
        }
        Ok(())
    }

    /// Draw physical inventories with the existing exact allocator, then carry
    /// the homogeneous viscosity estimate to each actual child. Grain rounding
    /// affects the child's mass; it never becomes a nominal mass fraction.
    pub fn split<A: ExactApportioner>(
        &self,
        layout: &ComponentLayout,
        weights: &AtomicWeights,
        allocator: &A,
        recipients: &[RecipientWeight],
    ) -> Result<CharacterizedSplit<A::Receipt>, CharacterizedSplitError<A::Error>> {
        self.check_binding(layout, weights, &self.inventory)
            .map_err(CharacterizedSplitError::Blend)?;
        let split = self
            .inventory
            .split(allocator, recipients)
            .map_err(CharacterizedSplitError::Split)?;
        let mut encoded = Encoder::new();
        encoded.field(self.digest().as_bytes());
        encoded.field(&(recipients.len() as u64).to_le_bytes());
        for recipient in recipients {
            encoded.field(&recipient.component.0.to_le_bytes());
            encoded.field(&recipient.weight.to_le_bytes());
        }
        encoded.field(&(split.children.len() as u64).to_le_bytes());
        for (component, inventory) in &split.children {
            encoded.field(&component.0.to_le_bytes());
            encoded.field(inventory.digest().as_bytes());
        }
        let operation = Digest32::of(
            "forl.blend.homogeneous-split.provisional.v1",
            &encoded.into_bytes(),
        );
        let mut children = Vec::with_capacity(split.children.len());
        for (component, inventory) in split.children {
            let mut encoded = Encoder::new();
            encoded.field(operation.as_bytes());
            encoded.field(&component.0.to_le_bytes());
            encoded.field(inventory.digest().as_bytes());
            let source = DependencyRef {
                kind: ReferenceKind::parse("homogeneous-viscosity-draw")
                    .map_err(|_| CharacterizedSplitError::Blend(BlendError::InvalidCard))?,
                digest: Digest32::of(
                    "forl.blend.draw-profile.provisional.v1",
                    &encoded.into_bytes(),
                ),
            };
            let child = Self::new(
                layout,
                weights,
                inventory,
                source,
                self.temperature_mk,
                self.viscosity_cst,
            )
            .map_err(CharacterizedSplitError::Blend)?;
            children.push((component, child));
        }
        let mut encoded = Encoder::new();
        encoded.field(operation.as_bytes());
        for (component, child) in &children {
            encoded.field(&component.0.to_le_bytes());
            encoded.field(child.digest().as_bytes());
        }
        let digest = Digest32::of(
            "forl.blend.profile-split-receipt.provisional.v1",
            &encoded.into_bytes(),
        );
        Ok(CharacterizedSplit {
            children,
            receipts: split.receipts,
            digest,
        })
    }
}

/// Native allocator evidence is preserved separately: the profile lineage does
/// not pretend to encode an unknown generic proof format.
#[derive(Debug)]
pub struct CharacterizedSplit<R> {
    pub children: Vec<(ComponentIx, CharacterizedStock)>,
    pub receipts: Vec<R>,
    pub digest: Digest32,
}

#[derive(Debug, PartialEq)]
pub enum CharacterizedSplitError<E> {
    Blend(BlendError),
    Split(SplitError<E>),
}

impl<E: std::fmt::Debug> std::fmt::Display for CharacterizedSplitError<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl<E: std::fmt::Debug> std::error::Error for CharacterizedSplitError<E> {}
