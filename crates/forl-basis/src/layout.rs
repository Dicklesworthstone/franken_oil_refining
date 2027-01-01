//! Immutable material layouts and fixed-formula binding (§14.13).
use crate::{ComponentIx, IsomerClass, SpeciesCrosswalkRow, cut::CutAmounts};
use forl_types::{DependencyRef, Digest32, DigestEncoder, Encoder, ReferenceKind, SpeciesToken};
use std::{collections::BTreeMap, sync::Arc};

/// Fixed molecular formula. Atoms are (atomic number, positive count)
/// in strictly increasing atomic-number order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FormulaColumn {
    pub component: ComponentIx,
    pub species: SpeciesToken,
    pub atoms: Box<[(u8, u16)]>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ComponentKind {
    DefinedSpecies {
        species: SpeciesToken,
        atoms: Box<[(u8, u16)]>,
        standard_state: ReferenceKind,
    },
    AttributedLump {
        class: ReferenceKind,
        card: DependencyRef,
    },
    Pseudocomponent {
        cut: ReferenceKind,
        characterization: DependencyRef,
    },
    Unresolved {
        reason: ReferenceKind,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LayoutError {
    EmptyOrUnordered,
    InvalidFormula(ComponentIx),
    ConflictingFormula {
        first: ComponentIx,
        conflicting: ComponentIx,
    },
    MissingComponent(ComponentIx),
    LumpBoundAsMolecule(ComponentIx),
    PseudoBoundAsSpecies(ComponentIx),
    UnresolvedSpecies(ComponentIx),
    /// A crosswalk row for a species stands at a slot that is none, or a row for a lump at the slot of a species.
    IsomerClassKindMismatch(ComponentIx),
    /// A crosswalk row names another species than its slot, or the same one with other atoms or in another state.
    RowOfAnotherSpecies(ComponentIx),
}

impl LayoutError {
    /// The §60.9 molecular bind guard is owned by forl-basis. Nothing but a defined species is a molecule (INV-SP-17), and
    /// material that nobody has characterized yet is none either.
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::LumpBoundAsMolecule(_)
            | Self::PseudoBoundAsSpecies(_)
            | Self::UnresolvedSpecies(_)
            | Self::IsomerClassKindMismatch(_) => Some(917),
            _ => None,
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::LumpBoundAsMolecule(_) => Some("lump_bound_as_molecule"),
            Self::IsomerClassKindMismatch(_) => Some("isomer_class_kind_mismatch"),
            _ => None,
        }
    }
}

/// How many exact columns a slot has that is no defined species: seven elements and the ash. Unresolved material has them too.
const ATTRIBUTED_COLUMNS: u8 = 8;

/// How many slots of each kind a layout has.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Census {
    pub species: usize,
    pub lumps: usize,
    pub cuts: usize,
    pub unresolved: usize,
}

impl Census {
    pub fn slots(&self) -> usize {
        self.species + self.lumps + self.cuts + self.unresolved
    }

    /// What a material would take with every account of every slot written out (§14.4). A cut has the accounts of
    /// [`CutAmounts`], a lump its elements, its ash and its volume, and a species its amount and its volume. Material that is
    /// unresolved counts like a lump. Each is eight bytes. A stream takes less, because it keeps only the slots that it holds.
    pub fn dense_bytes(&self) -> usize {
        let of_a_lump = usize::from(ATTRIBUTED_COLUMNS) + 1;
        let words = self.cuts * CutAmounts::LEN
            + (self.lumps + self.unresolved) * of_a_lump
            + self.species * 2;
        words * size_of::<i64>()
    }
}

/// The names of the columns that a split shares out, for an [`crate::ExactApportioner`]. A name binds the layout, what the
/// column holds and which it is.
///
/// Every split of a material on one layout asks for the same names, so the layout makes them once. Streams share them. Only
/// [`ComponentLayout::new`] makes this value, and nothing can change it.
///
/// ```compile_fail,E0616
/// fn rename(columns: &mut forl_basis::SplitColumns, other: forl_types::Digest32) {
///     columns.layout = other;
/// }
/// ```
#[derive(Debug, Eq, PartialEq)]
pub struct SplitColumns {
    layout: Digest32,
    /// Every slot, and where its names end.
    slots: Box<[(ComponentIx, usize)]>,
    /// In the order of the slots and their columns.
    names: Box<[Digest32]>,
}

impl SplitColumns {
    fn new(layout: Digest32, slots: &[(ComponentIx, ComponentKind)]) -> Self {
        let mut this = Self {
            layout,
            slots: Box::new([]),
            names: Box::new([]),
        };
        let mut names = Vec::new();
        let slots = slots
            .iter()
            .map(|(ix, kind)| {
                let (what, columns): (&[u8], u8) = match kind {
                    ComponentKind::DefinedSpecies { .. } => (b"species", 1),
                    ComponentKind::AttributedLump { .. }
                    | ComponentKind::Pseudocomponent { .. }
                    | ComponentKind::Unresolved { .. } => (b"attributed", ATTRIBUTED_COLUMNS),
                };
                let key = ix.0.to_le_bytes();
                names.extend((0..columns).map(|column| this.named(what, &key, column)));
                (*ix, names.len())
            })
            .collect();
        this.slots = slots;
        this.names = names.into();
        this
    }

    pub fn layout(&self) -> Digest32 {
        self.layout
    }

    /// The names of one slot's columns. A defined species has one, its whole amount. The columns of any other slot are its
    /// elements, then its ash. Empty if the layout has no such slot.
    pub fn of_slot(&self, ix: ComponentIx) -> &[Digest32] {
        let Ok(at) = self.slots.binary_search_by_key(&ix, |slot| slot.0) else {
            return &[];
        };
        let start = at.checked_sub(1).map_or(0, |before| self.slots[before].1);
        &self.names[start..self.slots[at].1]
    }

    /// The name of a column that the layout alone does not fix, made at each call.
    pub fn named(&self, what: &[u8], key: &[u8], column: u8) -> Digest32 {
        let mut name = DigestEncoder::new("forl.stream-apportionment.provisional.v1");
        name.field(self.layout.as_bytes());
        name.field(what);
        name.field(key);
        name.field(&[column]);
        name.digest()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComponentLayout {
    revision: DependencyRef,
    slots: Box<[(ComponentIx, ComponentKind)]>,
    formula_table: Digest32,
    columns: Arc<SplitColumns>,
}

type Formulas<'a> = BTreeMap<&'a SpeciesToken, (ComponentIx, &'a [(u8, u16)])>;

fn add_formula<'a>(
    known: &mut Formulas<'a>,
    component: ComponentIx,
    species: &'a SpeciesToken,
    atoms: &'a [(u8, u16)],
) -> Result<(), LayoutError> {
    if atoms.is_empty()
        || atoms
            .iter()
            .any(|&(z, count)| !(1..=118).contains(&z) || count == 0)
        || atoms.windows(2).any(|p| p[0].0 >= p[1].0)
    {
        return Err(LayoutError::InvalidFormula(component));
    }
    let (first, previous) = known.entry(species).or_insert((component, atoms));
    if *previous != atoms {
        return Err(LayoutError::ConflictingFormula {
            first: *first,
            conflicting: component,
        });
    }
    Ok(())
}

impl FormulaColumn {
    /// Validate standalone fixed-formula cards through the same checks as a layout.
    pub fn validate_all(columns: &[Self]) -> Result<(), LayoutError> {
        let mut known = BTreeMap::new();
        for column in columns {
            add_formula(&mut known, column.component, &column.species, &column.atoms)?;
        }
        Ok(())
    }
}

impl ComponentLayout {
    /// `revision` names the contributing basis revision. The computed layout
    /// identity also binds every slot, kind, material reference, state and formula.
    pub fn new(
        revision: DependencyRef,
        slots: Vec<(ComponentIx, ComponentKind)>,
    ) -> Result<Self, LayoutError> {
        if slots.is_empty() || slots.windows(2).any(|p| p[0].0 >= p[1].0) {
            return Err(LayoutError::EmptyOrUnordered);
        }
        let mut known = BTreeMap::new();
        let mut body = Encoder::new();
        body.field(&revision.encode());
        for (ix, kind) in &slots {
            let mut row = Encoder::new();
            row.field(&ix.0.to_le_bytes());
            match kind {
                ComponentKind::DefinedSpecies {
                    species,
                    atoms,
                    standard_state,
                } => {
                    add_formula(&mut known, *ix, species, atoms)?;
                    row.field(b"defined-species");
                    row.field(species.as_str().as_bytes());
                    row.field(standard_state.as_str().as_bytes());
                }
                ComponentKind::AttributedLump { class, card } => {
                    row.field(b"attributed-lump");
                    row.field(class.as_str().as_bytes());
                    row.field(&card.encode());
                }
                ComponentKind::Pseudocomponent {
                    cut,
                    characterization,
                } => {
                    row.field(b"pseudocomponent");
                    row.field(cut.as_str().as_bytes());
                    row.field(&characterization.encode());
                }
                ComponentKind::Unresolved { reason } => {
                    row.field(b"unresolved");
                    row.field(reason.as_str().as_bytes());
                }
            }
            body.field(&row.into_bytes());
        }
        // Formulas are keyed by species, independent of slot placement and
        // phase. The layout itself binds the assignment of species to slots.
        let mut table = Encoder::new();
        for (species, (_, atoms)) in known {
            let mut row = Encoder::new();
            row.field(species.as_str().as_bytes());
            for &(z, count) in atoms {
                row.field(&[z]);
                row.field(&count.to_le_bytes());
            }
            table.field(&row.into_bytes());
        }
        let formula_table = Digest32::of("forl.basis.formulas.provisional.v1", &table.into_bytes());
        body.field(formula_table.as_bytes());
        let digest = Digest32::of("forl.basis.layout.provisional.v1", &body.into_bytes());
        Ok(Self {
            revision,
            columns: Arc::new(SplitColumns::new(digest, &slots)),
            slots: slots.into(),
            formula_table,
        })
    }

    pub fn digest(&self) -> Digest32 {
        self.columns.layout
    }
    /// The layout's digest and the names of its columns, to share with every material on it.
    pub fn split_columns(&self) -> &Arc<SplitColumns> {
        &self.columns
    }
    pub fn formula_table(&self) -> Digest32 {
        self.formula_table
    }
    pub fn revision(&self) -> &DependencyRef {
        &self.revision
    }
    pub fn slots(&self) -> &[(ComponentIx, ComponentKind)] {
        &self.slots
    }

    pub fn census(&self) -> Census {
        let mut census = Census::default();
        for (_, kind) in &self.slots {
            *match kind {
                ComponentKind::DefinedSpecies { .. } => &mut census.species,
                ComponentKind::AttributedLump { .. } => &mut census.lumps,
                ComponentKind::Pseudocomponent { .. } => &mut census.cuts,
                ComponentKind::Unresolved { .. } => &mut census.unresolved,
            } += 1;
        }
        census
    }

    pub fn kind(&self, ix: ComponentIx) -> Result<&ComponentKind, LayoutError> {
        self.slots
            .binary_search_by_key(&ix, |slot| slot.0)
            .map(|at| &self.slots[at].1)
            .map_err(|_| LayoutError::MissingComponent(ix))
    }

    /// The molecule that a crosswalk row names for a slot (§54.2). First the row has to be of the slot's kind.
    pub fn bind_row(
        &self,
        ix: ComponentIx,
        row: &SpeciesCrosswalkRow,
    ) -> Result<FormulaColumn, LayoutError> {
        let kind = self.kind(ix)?;
        let has_species = matches!(kind, ComponentKind::DefinedSpecies { .. });
        if has_species != (row.isomer != IsomerClass::Lump) {
            return Err(LayoutError::IsomerClassKindMismatch(ix));
        }
        if let ComponentKind::DefinedSpecies {
            species,
            atoms,
            standard_state,
        } = kind
            && (species, &atoms[..], standard_state)
                != (&row.token, &row.elements[..], &row.std_state)
        {
            return Err(LayoutError::RowOfAnotherSpecies(ix));
        }
        // A lump's row at a lump or a cut agrees with it, and still there is no molecule.
        self.bind_species(ix)
    }

    /// Obtain the admitted species and formula at an exact component index.
    pub fn bind_species(&self, ix: ComponentIx) -> Result<FormulaColumn, LayoutError> {
        match self.kind(ix)? {
            ComponentKind::DefinedSpecies { species, atoms, .. } => Ok(FormulaColumn {
                component: ix,
                species: species.clone(),
                atoms: atoms.clone(),
            }),
            ComponentKind::AttributedLump { .. } => Err(LayoutError::LumpBoundAsMolecule(ix)),
            ComponentKind::Pseudocomponent { .. } => Err(LayoutError::PseudoBoundAsSpecies(ix)),
            ComponentKind::Unresolved { .. } => Err(LayoutError::UnresolvedSpecies(ix)),
        }
    }
}
