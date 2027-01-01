//! The cards of `registries/unit_cards.toml` (plan §16.2.6, §14.13; BD-111): what model stands behind a unit.
//!
//! forl-registry reads the rows. Here a row becomes a card that a kernel can take: its kind and its service are this crate's types, and forl-balance has
//! balanced its reactions. What forl-balance and forl-registry refuse comes out as they said it.

use crate::kind::{HeaderKind, HtService, LubeService, ServiceTag, UnitKind};
use forl_balance::energy::EnergyCard;
use forl_balance::{FormulaColumn, ReactionColumn, ReactionError, StoichMatrix};
use forl_registry::schemas::{UnitCardRow, UnitCardTable};
use forl_registry::{Milestone, REGISTRY_LOAD_REJECTED, RegistryError, hydrate};
use forl_stream::ComponentIx;
use forl_stream::energy::{EnergyReferenceMismatch, EnthalpyReferenceId};
use forl_types::UnitCardRef;

#[derive(Clone, Debug, PartialEq)]
pub enum UnitCardError {
    /// Refusal 902, forl-registry's: a row that breaks a rule of the table.
    Registry(RegistryError),
    /// Refusal 102, forl-balance's: reactions that make or lose atoms.
    Reaction { card: String, error: ReactionError },
    /// Refusal 924: the network counts its heats from another zero than the card.
    EnergyReference {
        card: String,
        counts_from: String,
        network: String,
    },
    /// The table has no such card, which is a mistake of whoever asks for it.
    Unknown(String),
}

impl UnitCardError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Registry(_) => Some(902),
            Self::Reaction { error, .. } => error.refusal_code(),
            Self::EnergyReference { .. } => Some(EnergyReferenceMismatch::CODE),
            Self::Unknown(_) => None,
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Registry(_) => Some(REGISTRY_LOAD_REJECTED),
            Self::Reaction { error, .. } => error.subcase(),
            Self::EnergyReference { .. } => Some(EnergyReferenceMismatch::SUBCASE),
            Self::Unknown(_) => None,
        }
    }
}

impl std::fmt::Display for UnitCardError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Registry(error) => write!(f, "{error}"),
            Self::Reaction { card, error } => write!(f, "{card}: {error:?}"),
            Self::EnergyReference {
                card,
                counts_from,
                network,
            } => write!(
                f,
                "{card} counts its heats from {counts_from} and the network from {network}"
            ),
            Self::Unknown(card) => write!(f, "registries/unit_cards.toml has no {card}"),
        }
    }
}

impl std::error::Error for UnitCardError {}

/// One model of a unit.
#[derive(Clone, Debug, PartialEq)]
pub struct UnitCard {
    row: UnitCardRow,
    card: UnitCardRef,
    kind: UnitKind,
    service: Option<ServiceTag>,
    reactions: Option<StoichMatrix>,
}

impl UnitCard {
    fn new(row: UnitCardRow) -> Result<Self, UnitCardError> {
        let card = row.card();
        let reactions = if row.reactions.is_empty() {
            None
        } else {
            let matrix = balanced(&row, card.clone());
            let matrix = matrix.map_err(|error| UnitCardError::Reaction {
                card: row.id.as_str().to_owned(),
                error,
            })?;
            row.confirm(matrix.proof())
                .map_err(UnitCardError::Registry)?;
            Some(matrix)
        };
        // `tests/bd_111_cards.rs` holds the registry's names and these enums together.
        let kind = UnitKind::parse(row.kind).expect("a kind that the registry knows");
        let service = row
            .service
            .map(|name| service(kind, name).expect("a service that the registry knows"));
        Ok(Self {
            row,
            card,
            kind,
            service,
            reactions,
        })
    }

    pub fn kind(&self) -> UnitKind {
        self.kind
    }

    pub fn service(&self) -> Option<ServiceTag> {
        self.service
    }

    /// What the table says of it.
    pub fn row(&self) -> &UnitCardRow {
        &self.row
    }

    /// The name by which a receipt knows it.
    pub fn card(&self) -> &UnitCardRef {
        &self.card
    }

    /// `None` for a model without fixed reactions: it has none, or it finds them in the layout.
    pub fn reactions(&self) -> Option<&StoichMatrix> {
        self.reactions.as_ref()
    }

    /// The card for a network whose heats count from `zero`, which the network calls `named`.
    pub fn energy(
        &self,
        named: &str,
        zero: EnthalpyReferenceId,
    ) -> Result<EnergyCard, UnitCardError> {
        if self.row.energy_ref != named {
            return Err(UnitCardError::EnergyReference {
                card: self.row.id.as_str().to_owned(),
                counts_from: self.row.energy_ref.clone(),
                network: named.to_owned(),
            });
        }
        Ok(EnergyCard::new(self.card.clone(), zero, 0).expect("no allowance is none below zero"))
    }
}

/// The name of a service, for a unit of this kind.
fn service(kind: UnitKind, name: &str) -> Option<ServiceTag> {
    match kind {
        UnitKind::Ht => HtService::parse(name).map(ServiceTag::Ht),
        UnitKind::Lube => LubeService::parse(name).map(ServiceTag::Lube),
        UnitKind::Header => HeaderKind::parse(name).map(ServiceTag::Header),
        _ => None,
    }
}

fn balanced(row: &UnitCardRow, card: UnitCardRef) -> Result<StoichMatrix, ReactionError> {
    let species = (0..).zip(&row.species);
    let species = species.map(|(at, (name, atoms))| FormulaColumn {
        component: ComponentIx(at),
        species: name.clone(),
        atoms: atoms.as_slice().into(),
    });
    let reactions = (0..).zip(&row.reactions).map(|(index, reaction)| {
        let of = |name| reaction.coefficients.get(name).copied().unwrap_or(0);
        ReactionColumn {
            index,
            coefficients: row.species.keys().map(of).collect(),
        }
    });
    StoichMatrix::admit(card, species.collect(), reactions.collect())
}

/// The whole table.
#[derive(Clone, Debug, PartialEq)]
pub struct UnitCards(Vec<UnitCard>);

impl UnitCards {
    /// From the bytes of `registries/unit_cards.toml`. One bad card refuses all of them.
    pub fn load(bytes: &[u8]) -> Result<Self, UnitCardError> {
        let rows = hydrate::<UnitCardTable>(Milestone::M1, bytes);
        let rows = rows.map_err(UnitCardError::Registry)?.cards;
        rows.into_iter().map(UnitCard::new).collect()
    }

    pub fn get(&self, id: &str) -> Result<&UnitCard, UnitCardError> {
        let found = self.0.iter().find(|one| one.row.id.as_str() == id);
        found.ok_or_else(|| UnitCardError::Unknown(id.to_owned()))
    }

    pub fn all(&self) -> &[UnitCard] {
        &self.0
    }
}

impl FromIterator<UnitCard> for UnitCards {
    fn from_iter<I: IntoIterator<Item = UnitCard>>(cards: I) -> Self {
        Self(cards.into_iter().collect())
    }
}
