//! Exact reactions between attributed element accounts and defined species.
//!
//! A coordinate names an existing material account on one immutable layout.
//! Attributed atoms remain attached to their cut; they are never represented as
//! fictitious elemental molecules. Card preparation checks A·N = 0, application
//! uses coupled integer µmol extents, and replay checks every actual C0 account.
use crate::closure::StepMaterials;
use crate::{ReactionColumn, ReactionExtent};
use forl_basis::{ComponentIx, ComponentKind, ComponentLayout, LayoutError};
use forl_stream::{BULK_ELEMENTS, InventoryError, MaterialAmount, StreamInventory, TraceAccount};
use forl_types::{Digest32, Encoder, UnitCardRef};

mod audit;

/// Coefficients and extents refer to µmol of molecules for Species and µmol of
/// atoms for AttributedElement. Signed species carries are accounted in nmol.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ReactionCoordinate {
    Species(ComponentIx),
    AttributedElement {
        component: ComponentIx,
        atomic_number: u8,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub enum AttributedReactionError {
    InvalidCoordinates,
    UnknownComponent(ComponentIx),
    UnsupportedElement(ReactionCoordinate),
    SpeciesAsAttributed(ComponentIx),
    LayoutBinding(LayoutError),
    InvalidReaction(u32),
    NonConserving {
        reaction: u32,
        atomic_number: u8,
        residual: i128,
    },
    LayoutMismatch,
    ExtentMismatch,
    NegativeInventory(ReactionCoordinate),
    AmountOutOfRange(ReactionCoordinate),
    Overflow,
    Inventory(InventoryError),
    /// Actual production minus admitted production; species use nmol,
    /// attributed elements use µmol.
    CoordinateResidual {
        coordinate: ReactionCoordinate,
        amount: i128,
    },
    TraceResidual {
        account: TraceAccount,
        nmol: i128,
    },
    AshResidual {
        component: ComponentIx,
        micrograms: i128,
    },
    ElementResidual {
        atomic_number: u8,
        nmol: i128,
    },
}

impl AttributedReactionError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::NonConserving { .. }
            | Self::CoordinateResidual { .. }
            | Self::TraceResidual { .. }
            | Self::ElementResidual { .. }
            | Self::Overflow
            | Self::Inventory(InventoryError::Overflow) => Some(102),
            Self::NegativeInventory(_) => Some(105),
            Self::AshResidual { .. } => Some(101),
            Self::LayoutBinding(error) => error.refusal_code(),
            _ => None,
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::NonConserving { .. } => Some("reaction_matrix_not_conserving"),
            Self::NegativeInventory(_) => Some("extent_drives_species_negative"),
            Self::LayoutBinding(error) => error.subcase(),
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::LayoutBinding(_) => "forl-basis",
            Self::Inventory(_) => "forl-stream",
            _ => "forl-balance",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttributedReactionCard {
    card: UnitCardRef,
    layout: Digest32,
    coordinates: Box<[ReactionCoordinate]>,
    reactions: Box<[ReactionColumn]>,
    digest: Digest32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttributedReactionReceipt {
    digest: Digest32,
}

impl AttributedReactionReceipt {
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

fn bulk_index(atomic_number: u8) -> Option<usize> {
    BULK_ELEMENTS.iter().position(|&z| z == atomic_number)
}

fn encode_coordinate(out: &mut Encoder, coordinate: ReactionCoordinate) {
    match coordinate {
        ReactionCoordinate::Species(ix) => {
            out.field(&[0]);
            out.field(&ix.0.to_le_bytes());
        }
        ReactionCoordinate::AttributedElement {
            component,
            atomic_number,
        } => {
            out.field(&[1]);
            out.field(&component.0.to_le_bytes());
            out.field(&[atomic_number]);
        }
    }
}

impl AttributedReactionCard {
    /// Coordinates and reaction indices must be strictly increasing. Species
    /// formulas come only from the admitted layout. Every non-species material
    /// kind has the same seven attributed atom accounts as StreamInventory.
    pub fn admit_in_layout(
        card: UnitCardRef,
        layout: &ComponentLayout,
        coordinates: Vec<ReactionCoordinate>,
        reactions: Vec<ReactionColumn>,
    ) -> Result<Self, AttributedReactionError> {
        use AttributedReactionError::*;
        if coordinates.is_empty()
            || coordinates.windows(2).any(|p| p[0] >= p[1])
            || reactions.is_empty()
            || reactions.windows(2).any(|p| p[0].index >= p[1].index)
        {
            return Err(InvalidCoordinates);
        }
        let mut formulas: Vec<Box<[(u8, u16)]>> = Vec::with_capacity(coordinates.len());
        for &coordinate in &coordinates {
            let formula = match coordinate {
                ReactionCoordinate::Species(ix) => {
                    layout.bind_species(ix).map_err(LayoutBinding)?.atoms
                }
                ReactionCoordinate::AttributedElement {
                    component,
                    atomic_number,
                } => {
                    let index = layout
                        .slots()
                        .binary_search_by_key(&component, |s| s.0)
                        .map_err(|_| UnknownComponent(component))?;
                    if matches!(
                        layout.slots()[index].1,
                        ComponentKind::DefinedSpecies { .. }
                    ) {
                        return Err(SpeciesAsAttributed(component));
                    }
                    if bulk_index(atomic_number).is_none() {
                        return Err(UnsupportedElement(coordinate));
                    }
                    vec![(atomic_number, 1)].into_boxed_slice()
                }
            };
            formulas.push(formula);
        }
        for reaction in &reactions {
            if reaction.coefficients.len() != coordinates.len()
                || reaction.coefficients.iter().all(|&n| n == 0)
            {
                return Err(InvalidReaction(reaction.index));
            }
            let mut atoms = [0i128; 119];
            for (formula, &coefficient) in formulas.iter().zip(&reaction.coefficients) {
                for &(z, count) in formula.iter() {
                    let contribution = i128::from(count) * i128::from(coefficient);
                    atoms[usize::from(z)] = atoms[usize::from(z)]
                        .checked_add(contribution)
                        .ok_or(Overflow)?;
                }
            }
            if let Some(z) = atoms.iter().position(|&n| n != 0) {
                return Err(NonConserving {
                    reaction: reaction.index,
                    atomic_number: z as u8,
                    residual: atoms[z],
                });
            }
        }
        let mut record = Encoder::new();
        record.field(&card.encode());
        record.field(layout.digest().as_bytes());
        record.field(&(coordinates.len() as u64).to_le_bytes());
        for &coordinate in &coordinates {
            encode_coordinate(&mut record, coordinate);
        }
        record.field(&(reactions.len() as u64).to_le_bytes());
        for reaction in &reactions {
            record.field(&reaction.index.to_le_bytes());
            for coefficient in &reaction.coefficients {
                record.field(&coefficient.to_le_bytes());
            }
        }
        Ok(Self {
            card,
            layout: layout.digest(),
            coordinates: coordinates.into(),
            reactions: reactions.into(),
            digest: Digest32::of(
                "forl.attributed-reaction-card.provisional.v1",
                &record.into_bytes(),
            ),
        })
    }

    pub fn card(&self) -> &UnitCardRef {
        &self.card
    }
    pub fn layout_digest(&self) -> Digest32 {
        self.layout
    }
    pub fn coordinates(&self) -> &[ReactionCoordinate] {
        &self.coordinates
    }
    pub fn reactions(&self) -> &[ReactionColumn] {
        &self.reactions
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }

    fn changes(
        &self,
        extents: &[(u32, ReactionExtent)],
    ) -> Result<Vec<i128>, AttributedReactionError> {
        use AttributedReactionError::*;
        if extents.len() != self.reactions.len()
            || extents
                .iter()
                .zip(&self.reactions)
                .any(|(row, reaction)| row.0 != reaction.index)
        {
            return Err(ExtentMismatch);
        }
        let mut changes = vec![0i128; self.coordinates.len()];
        for (reaction, &(_, ReactionExtent(extent))) in self.reactions.iter().zip(extents) {
            for (change, &coefficient) in changes.iter_mut().zip(&reaction.coefficients) {
                let term = i128::from(coefficient) * i128::from(extent);
                *change = change.checked_add(term).ok_or(Overflow)?;
            }
        }
        Ok(changes)
    }

    /// Apply the coupled net reaction once. Inputs are immutable and failures
    /// publish no partial product. Extents may be signed; permitted directions
    /// and kinetic bounds belong to the calling unit model.
    pub fn apply_to_stream(
        &self,
        layout: &ComponentLayout,
        feed: &StreamInventory,
        extents: &[(u32, ReactionExtent)],
    ) -> Result<StreamInventory, AttributedReactionError> {
        use AttributedReactionError::*;
        if layout.digest() != self.layout || feed.layout_digest() != self.layout {
            return Err(LayoutMismatch);
        }
        let changes = self.changes(extents)?;
        let mut rows = feed.rows().clone();
        for (&coordinate, change) in self.coordinates.iter().zip(changes) {
            match coordinate {
                ReactionCoordinate::Species(ix) => {
                    let (old, mut carry) = match rows.get(&ix) {
                        None => (0, 0),
                        Some(MaterialAmount::Species { umol, carry_nmol }) => (*umol, *carry_nmol),
                        _ => return Err(Inventory(InventoryError::ComponentKind(ix))),
                    };
                    let mut whole = i128::from(old).checked_add(change).ok_or(Overflow)?;
                    if whole < 0 || (whole == 0 && carry < 0) {
                        return Err(NegativeInventory(coordinate));
                    }
                    // Preserve the signed carry, except at the upper storage
                    // boundary where one whole unit must settle into its carry.
                    if whole == i128::from(i64::MAX) + 1 && carry < 0 {
                        whole -= 1;
                        carry += 1000;
                    }
                    let umol = i64::try_from(whole).map_err(|_| AmountOutOfRange(coordinate))?;
                    rows.insert(
                        ix,
                        MaterialAmount::Species {
                            umol,
                            carry_nmol: carry,
                        },
                    );
                }
                ReactionCoordinate::AttributedElement {
                    component,
                    atomic_number,
                } => {
                    let column = bulk_index(atomic_number).ok_or(UnsupportedElement(coordinate))?;
                    let row = rows.entry(component).or_insert(MaterialAmount::Attributed {
                        bulk_umol: [0; 7],
                        ash_ug: 0,
                    });
                    let MaterialAmount::Attributed { bulk_umol, .. } = row else {
                        return Err(Inventory(InventoryError::ComponentKind(component)));
                    };
                    let next = i128::from(bulk_umol[column])
                        .checked_add(change)
                        .ok_or(Overflow)?;
                    if next < 0 {
                        return Err(NegativeInventory(coordinate));
                    }
                    bulk_umol[column] =
                        i64::try_from(next).map_err(|_| AmountOutOfRange(coordinate))?;
                }
            }
        }
        let product =
            StreamInventory::new(layout, rows, feed.traces().iter().map(|(&k, &v)| (k, v)))
                .map_err(Inventory)?;
        self.audit_materials(
            layout,
            &StepMaterials {
                inflows: std::slice::from_ref(feed),
                outflows: std::slice::from_ref(&product),
                ..StepMaterials::default()
            },
            extents,
        )?;
        Ok(product)
    }
}
