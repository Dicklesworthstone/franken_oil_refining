//! Paired true-boiling-point grids for the §14.3 assay and simulation bases.
use crate::{ComponentIx, ComponentKind, ComponentLayout, LayoutError};
use forl_types::{DependencyRef, Digest32, ReferenceKind};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TbpGrid {
    OneDegree,
    FiveDegrees,
}

impl TbpGrid {
    pub const fn bins(self) -> u16 {
        match self {
            Self::OneDegree => 900,
            Self::FiveDegrees => 180,
        }
    }

    pub const fn width_c(self) -> i16 {
        match self {
            Self::OneDegree => 1,
            Self::FiveDegrees => 5,
        }
    }

    /// Half-open atmospheric-equivalent temperature interval in whole °C.
    pub fn bounds_c(self, bin: ComponentIx) -> Option<(i16, i16)> {
        if bin.0 >= u32::from(self.bins()) {
            return None;
        }
        let lower = -50 + bin.0 as i16 * self.width_c();
        Some((lower, lower + self.width_c()))
    }

    pub fn bin_at_c(self, temperature: i16) -> Option<ComponentIx> {
        if !(-50..850).contains(&temperature) {
            return None;
        }
        Some(ComponentIx(((temperature + 50) / self.width_c()) as u32))
    }

    fn layout(
        self,
        characterization: &DependencyRef,
        named: &[ComponentKind],
    ) -> Result<ComponentLayout, TbpLayoutError> {
        let width = self.width_c();
        let bins = u32::from(self.bins());
        let mut slots = Vec::new();
        for i in 0..bins {
            let cut = ReferenceKind::parse(&format!("tbp{width}c.v1.b{i:04}"))
                .expect("bin token has a bounded ASCII representation");
            slots.push((
                ComponentIx(i),
                ComponentKind::Pseudocomponent {
                    cut,
                    characterization: characterization.clone(),
                },
            ));
        }
        for (offset, kind) in named.iter().enumerate() {
            if !matches!(
                kind,
                ComponentKind::DefinedSpecies { .. } | ComponentKind::AttributedLump { .. }
            ) {
                return Err(TbpLayoutError::InvalidNamedSlot(offset));
            }
            let index = u32::try_from(offset)
                .ok()
                .and_then(|n| bins.checked_add(n))
                .ok_or(TbpLayoutError::TooManySlots)?;
            slots.push((ComponentIx(index), kind.clone()));
        }
        let name = format!("tbp{width}c-v1");
        let revision = DependencyRef {
            kind: ReferenceKind::parse(&name).expect("static grid name"),
            digest: Digest32::of("forl.tbp-grid.provisional.v1", name.as_bytes()),
        };
        ComponentLayout::new(revision, slots).map_err(TbpLayoutError::Layout)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum TbpLayoutError {
    InvalidNamedSlot(usize),
    TooManySlots,
    Layout(LayoutError),
}

/// The two layouts share an admitted characterization and identical named slots.
/// Named species, standard states and lump cards are supplied by the caller. No
/// species identity or characterization is inferred from a boiling temperature.
pub struct TbpBasisPair {
    fine: ComponentLayout,
    coarse: ComponentLayout,
}

impl TbpBasisPair {
    pub fn new(
        characterization: &DependencyRef,
        named: &[ComponentKind],
    ) -> Result<Self, TbpLayoutError> {
        Ok(Self {
            fine: TbpGrid::OneDegree.layout(characterization, named)?,
            coarse: TbpGrid::FiveDegrees.layout(characterization, named)?,
        })
    }

    pub fn fine(&self) -> &ComponentLayout {
        &self.fine
    }

    pub fn coarse(&self) -> &ComponentLayout {
        &self.coarse
    }
}
