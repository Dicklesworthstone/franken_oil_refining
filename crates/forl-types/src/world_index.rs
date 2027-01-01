//! What a random draw of a sealed world is keyed by (plan §25.7, FE-05; BD-141).
//!
//! Two arms of a comparison that ask for one key get one draw, whatever their agents did before. So a key says which draw
//! it is, and never which arm asks or when. What an agent can move is a part of the key: a repair begins the next life of
//! a machine, and that life has draws of its own. A price that an arm's own volumes move is worked out in that arm. It has
//! no axis.

use crate::ids::{EquipId, IdCell, IdError, ItemId, ModeId, TagId};
use crate::{DesignId, Encoder, PeriodCode, PeriodRule};
use std::fmt;

/// The axes of FE-05. A draw on one of them never moves a draw on another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AxisId {
    MarketShocks,
    CrudeLots,
    Weather,
    Demand,
    Logistics,
    Regulation,
    Counterparty,
    Macro,
    Equipment,
    Instruments,
}

impl AxisId {
    pub const ALL: [Self; 10] = [
        Self::MarketShocks,
        Self::CrudeLots,
        Self::Weather,
        Self::Demand,
        Self::Logistics,
        Self::Regulation,
        Self::Counterparty,
        Self::Macro,
        Self::Equipment,
        Self::Instruments,
    ];

    pub const fn token(self) -> &'static str {
        match self {
            Self::MarketShocks => "market_shocks",
            Self::CrudeLots => "crude_lots",
            Self::Weather => "weather",
            Self::Demand => "demand",
            Self::Logistics => "logistics",
            Self::Regulation => "regulation",
            Self::Counterparty => "counterparty",
            Self::Macro => "macro",
            Self::Equipment => "equipment",
            Self::Instruments => "instruments",
        }
    }

    /// The axis with this name. `carrier` is read as `logistics`, and no other axis has a second name.
    pub fn parse(text: &str) -> Result<Self, IdError> {
        let name = if text == "carrier" { "logistics" } else { text };
        let found = Self::ALL.into_iter().find(|axis| axis.token() == name);
        found.ok_or_else(|| IdError::strict("AxisId", IdCell::Text(text)))
    }

    /// The one crate that draws on it. Market jumps are forl-market's and failures forl-events' (INV-OWN-04), the errors of
    /// instruments forl-observe's. The world samples the rest itself.
    pub const fn drawn_by(self) -> &'static str {
        match self {
            Self::MarketShocks => "forl-market",
            Self::Weather | Self::Equipment => "forl-events",
            Self::Instruments => "forl-observe",
            Self::CrudeLots
            | Self::Demand
            | Self::Logistics
            | Self::Regulation
            | Self::Counterparty
            | Self::Macro => "forl-world",
        }
    }
}

/// Which draw of an axis.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AxisKey {
    /// A period, and which of the axis's series or lots.
    Calendar {
        bucket: PeriodCode,
        item: Option<ItemId>,
    },
    /// A way for a machine to fail in one of its lives. A repair that makes it new begins the next.
    Life {
        equipment: EquipId,
        mode: ModeId,
        renewal: u32,
    },
    /// The k-th sample of an instrument.
    Sample { tag: TagId, k: u64 },
}

/// Why something is no key of an axis.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IndexError {
    /// The axis is keyed by something else.
    Kind(AxisId),
    /// Market shocks are drawn by the day.
    NotADay(PeriodCode),
    /// A deviation of a crude lot that does not say of which lot.
    NoLot,
    /// Only a machine has lives, and it has no more than a `u32` counts.
    NoNextLife,
}

impl fmt::Display for IndexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Kind(axis) => write!(f, "{} has no key of this kind", axis.token()),
            Self::NotADay(bucket) => {
                write!(f, "market shocks are drawn by the day, not by {bucket}")
            }
            Self::NoLot => f.write_str("a draw on crude_lots has to name its lot"),
            Self::NoNextLife => f.write_str("there is no later life"),
        }
    }
}

impl std::error::Error for IndexError {}

/// One draw of the worlds of one design. Only [`new`](Self::new) makes one.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WorldIndex {
    design: DesignId,
    axis: AxisId,
    key: AxisKey,
}

impl WorldIndex {
    pub fn new(design: DesignId, axis: AxisId, key: AxisKey) -> Result<Self, IndexError> {
        match (axis, &key) {
            (AxisId::Equipment, AxisKey::Life { .. })
            | (AxisId::Instruments, AxisKey::Sample { .. }) => {}
            (AxisId::Equipment | AxisId::Instruments, _)
            | (_, AxisKey::Life { .. } | AxisKey::Sample { .. }) => {
                return Err(IndexError::Kind(axis));
            }
            (AxisId::MarketShocks, AxisKey::Calendar { bucket, .. })
                if bucket.rule() != PeriodRule::Day =>
            {
                return Err(IndexError::NotADay(*bucket));
            }
            (AxisId::CrudeLots, AxisKey::Calendar { item: None, .. }) => {
                return Err(IndexError::NoLot);
            }
            (_, AxisKey::Calendar { .. }) => {}
        }
        Ok(Self { design, axis, key })
    }

    pub const fn design(&self) -> &DesignId {
        &self.design
    }

    pub const fn axis(&self) -> AxisId {
        self.axis
    }

    pub const fn key(&self) -> &AxisKey {
        &self.key
    }

    /// The same way to fail in the machine's next life. The count never starts again at nothing.
    pub fn next_life(&self) -> Result<Self, IndexError> {
        let mut next = self.clone();
        let AxisKey::Life { renewal, .. } = &mut next.key else {
            return Err(IndexError::NoNextLife);
        };
        *renewal = renewal.checked_add(1).ok_or(IndexError::NoNextLife)?;
        Ok(next)
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut out = Encoder::new();
        out.field(self.design.as_str().as_bytes());
        out.field(self.axis.token().as_bytes());
        match &self.key {
            AxisKey::Calendar { bucket, item } => {
                out.field(b"Calendar");
                out.field(bucket.to_string().as_bytes());
                // No item has an empty name.
                out.field(item.as_ref().map_or("", ItemId::as_str).as_bytes());
            }
            AxisKey::Life {
                equipment,
                mode,
                renewal,
            } => {
                out.field(b"Life");
                out.field(equipment.as_str().as_bytes());
                out.field(mode.as_str().as_bytes());
                out.field(&renewal.to_le_bytes());
            }
            AxisKey::Sample { tag, k } => {
                out.field(b"Sample");
                out.field(tag.as_str().as_bytes());
                out.field(&k.to_le_bytes());
            }
        }
        out.into_bytes()
    }
}
