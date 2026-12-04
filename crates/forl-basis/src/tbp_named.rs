//! Named slots shared by the two §14.3 refining grids. Molecular identities
//! and standard-state references come from the caller's admitted crosswalk.
use crate::{ComponentIx, ComponentKind, TbpBasisPair, TbpGrid, TbpLayoutError};
use forl_types::{DependencyRef, ReferenceKind, SpeciesToken};
use std::collections::BTreeSet;

macro_rules! species_table {
    ($( $name:ident => [$($atom:expr),+]),+ $(,)?) => {
        // Declaration order is the §14.3 v1 layout order.
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        #[repr(u8)]
        pub enum TbpSpecies { $( $name ),+ }

        impl TbpSpecies {
            pub const ALL: [Self; 23] = [$(Self::$name),+];

            /// Atomic number and atoms per admitted unit of this species.
            pub fn formula(self) -> &'static [(u8, u16)] {
                match self { $(Self::$name => &[$($atom),+]),+ }
            }

            /// Index in a complete layout admitted by `TbpBasisPair::refinery`.
            pub fn slot(self, grid: TbpGrid) -> ComponentIx {
                ComponentIx(u32::from(grid.bins()) + self as u32)
            }
        }
    }
}

species_table! {
    Hydrogen => [(1, 2)],
    HydrogenSulfide => [(1, 2), (16, 1)],
    Ammonia => [(1, 3), (7, 1)],
    Water => [(1, 2), (8, 1)],
    Nitrogen => [(7, 2)],
    Oxygen => [(8, 2)],
    CarbonMonoxide => [(6, 1), (8, 1)],
    CarbonDioxide => [(6, 1), (8, 2)],
    Methane => [(1, 4), (6, 1)],
    Ethane => [(1, 6), (6, 2)],
    Ethene => [(1, 4), (6, 2)],
    Propane => [(1, 8), (6, 3)],
    Propene => [(1, 6), (6, 3)],
    Isobutane => [(1, 10), (6, 4)],
    NormalButane => [(1, 10), (6, 4)],
    Isopentane => [(1, 12), (6, 5)],
    NormalPentane => [(1, 12), (6, 5)],
    Benzene => [(1, 6), (6, 6)],
    Toluene => [(1, 8), (6, 7)],
    Mtbe => [(1, 12), (6, 5), (8, 1)],
    Ethanol => [(1, 6), (6, 2), (8, 1)],
    ElementalSulfur => [(16, 1)],
    SulfurDioxide => [(8, 2), (16, 1)],
}

impl TbpSpecies {
    // Protect known upstream and unique-formula tokens, including the kitchen
    // pack's specific meaning of C4H10. Multi-isomer formulas need distinct
    // named identities (§54.2). Qualification of new pack IDs stays upstream.
    fn accepts_token(self, token: &SpeciesToken) -> bool {
        use TbpSpecies::*;
        let owner = match token.as_str() {
            "H2" => Hydrogen,
            "H2S" => HydrogenSulfide,
            "NH3" => Ammonia,
            "H2O" => Water,
            "N2" => Nitrogen,
            "O2" => Oxygen,
            "CO" => CarbonMonoxide,
            "CO2" => CarbonDioxide,
            "CH4" => Methane,
            "C2H6" => Ethane,
            "C2H4" => Ethene,
            "C3H8" => Propane,
            "C4H10" => NormalButane,
            "S" => ElementalSulfur,
            "SO2" => SulfurDioxide,
            "C3H6" | "C5H12" | "C6H6" | "C7H8" | "C5H12O" | "C2H6O" | "Ar" | "He" | "Ne"
            | "SF6" => return false,
            other => {
                return !crate::isomer::is_forbidden_multi_isomer_formula(other)
                    && !crate::isomer::is_rejected_r1_formula_spelling(other)
                    && !crate::isomer::is_banned_prefix(other);
            }
        };
        self == owner
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum TbpLump {
    C4Olefins,
    C5Olefins,
    C8Aromatics,
    Coke,
    Fame,
    RenewableDiesel,
}

impl TbpLump {
    pub const ALL: [Self; 6] = [
        Self::C4Olefins,
        Self::C5Olefins,
        Self::C8Aromatics,
        Self::Coke,
        Self::Fame,
        Self::RenewableDiesel,
    ];

    /// Index in a complete layout admitted by `TbpBasisPair::refinery`.
    pub fn slot(self, grid: TbpGrid) -> ComponentIx {
        ComponentIx(u32::from(grid.bins()) + TbpSpecies::ALL.len() as u32 + self as u32)
    }

    fn class(self) -> &'static str {
        match self {
            Self::C4Olefins => "c4-olefins",
            Self::C5Olefins => "c5-olefins",
            Self::C8Aromatics => "c8-aromatics",
            Self::Coke => "coke",
            Self::Fame => "FAME",
            Self::RenewableDiesel => "renewable-diesel",
        }
    }
}

pub struct TbpSpeciesBinding {
    pub token: SpeciesToken,
    pub standard_state: ReferenceKind,
}

#[derive(Debug, PartialEq, Eq)]
pub enum TbpBindingError {
    MissingSpecies(TbpSpecies),
    MissingLumpCard(TbpLump),
    DuplicateSpecies(SpeciesToken),
    ReservedSpecies(SpeciesToken),
    Layout(TbpLayoutError),
}

impl TbpBasisPair {
    /// Admit the complete refining census in stable order. The crosswalk
    /// supplies the token for each species; this constructor does not mint
    /// shared pack identities. Lump cards supply variable composition.
    pub fn refinery(
        characterization: &DependencyRef,
        mut species: impl FnMut(TbpSpecies) -> Option<TbpSpeciesBinding>,
        mut lump_card: impl FnMut(TbpLump) -> Option<DependencyRef>,
    ) -> Result<Self, TbpBindingError> {
        let mut named = Vec::with_capacity(TbpSpecies::ALL.len() + TbpLump::ALL.len());
        let mut tokens = BTreeSet::new();
        for slot in TbpSpecies::ALL {
            let binding = species(slot).ok_or(TbpBindingError::MissingSpecies(slot))?;
            if !slot.accepts_token(&binding.token) {
                return Err(TbpBindingError::ReservedSpecies(binding.token));
            }
            if !tokens.insert(binding.token.clone()) {
                return Err(TbpBindingError::DuplicateSpecies(binding.token));
            }
            named.push(ComponentKind::DefinedSpecies {
                species: binding.token,
                atoms: slot.formula().into(),
                standard_state: binding.standard_state,
            });
        }
        for slot in TbpLump::ALL {
            named.push(ComponentKind::AttributedLump {
                class: ReferenceKind::parse(slot.class()).expect("static lump class"),
                card: lump_card(slot).ok_or(TbpBindingError::MissingLumpCard(slot))?,
            });
        }
        Self::new(characterization, &named).map_err(TbpBindingError::Layout)
    }
}
