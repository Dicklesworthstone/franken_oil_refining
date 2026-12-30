use forl_types::{
    Digest32, Encoder, EventKey, PriorityClass, PriorityOrderRow, SeatId, SimTimeNs, StableId,
    is_role_name,
};
use std::collections::BTreeMap;

/// Explicit fine order for the two seat-facing classes. Other classes use the
/// logical StableId. Role names refer to the caller's admitted priority table;
/// this crate does not invent a second role registry or authority policy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WithinClass {
    Stable,
    Wake {
        role: String,
        seat: SeatId,
    },
    ApplyMove {
        role: String,
        seat: SeatId,
        /// Exact index in the seat's returned move batch, never a hash rank.
        move_index: u32,
    },
}

impl WithinClass {
    pub(crate) fn encode(&self, out: &mut Encoder) {
        match self {
            Self::Stable => out.field(&[0]),
            Self::Wake { role, seat } => {
                out.field(&[1]);
                out.field(role.as_bytes());
                out.field(seat.as_str().as_bytes());
            }
            Self::ApplyMove {
                role,
                seat,
                move_index,
            } => {
                out.field(&[2]);
                out.field(role.as_bytes());
                out.field(seat.as_str().as_bytes());
                out.field(&move_index.to_le_bytes());
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PriorityError {
    IncompleteClassOrder,
    DuplicateClass(PriorityClass),
    InvalidRole(String),
    DuplicateRole(String),
    TooManyRoles,
    SafetyRoleOrder,
    UnknownRole(String),
    MissingSeatOrder(PriorityClass),
    UnexpectedSeatOrder(PriorityClass),
}

impl PriorityError {
    pub const fn refusal_code(&self) -> u16 {
        944
    }
}

impl std::fmt::Display for PriorityError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "FORL-REF-944 event_order_ambiguous: {self:?}")
    }
}

impl std::error::Error for PriorityError {}

/// A complete, explicit permutation of the ten classes and an ordered role
/// table. Its canonical digest binds the actual precedence used by a run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PriorityOrder {
    class_ranks: [u8; 10],
    roles: BTreeMap<String, u32>,
    digest: Digest32,
}

impl PriorityOrder {
    /// Admit a fully declared order, including explicitly declared alternative
    /// orders for sensitivity experiments. Duplicate/missing ranks never fall
    /// back to enum, digest or arrival order.
    pub fn new(classes: Vec<PriorityClass>, roles: Vec<String>) -> Result<Self, PriorityError> {
        if classes.len() != PriorityClass::ALL.len() {
            return Err(PriorityError::IncompleteClassOrder);
        }
        let mut class_ranks = [u8::MAX; 10];
        for (rank, class) in classes.iter().enumerate() {
            let slot = &mut class_ranks[usize::from(class.tag())];
            if *slot != u8::MAX {
                return Err(PriorityError::DuplicateClass(*class));
            }
            *slot = rank as u8;
        }
        let mut role_ranks = BTreeMap::new();
        for (rank, role) in roles.iter().enumerate() {
            if !is_role_name(role) {
                return Err(PriorityError::InvalidRole(role.clone()));
            }
            let rank = u32::try_from(rank).map_err(|_| PriorityError::TooManyRoles)?;
            if role_ranks.insert(role.clone(), rank).is_some() {
                return Err(PriorityError::DuplicateRole(role.clone()));
            }
        }
        let mut out = Encoder::new();
        out.field(&class_ranks);
        out.field(&(roles.len() as u64).to_le_bytes());
        for role in roles {
            out.field(role.as_bytes());
        }
        let digest = Digest32::of("forl.priority_order.v1", &out.into_bytes());
        Ok(Self {
            class_ranks,
            roles: role_ranks,
            digest,
        })
    }

    /// Use §25.4's declared class order. If present, Hse and Reliability must
    /// lead the supplied role order in that order; nothing is silently sorted.
    /// A run with no seat events may declare an empty role table.
    pub fn canonical(roles: Vec<String>) -> Result<Self, PriorityError> {
        let hse = roles.iter().position(|role| role == "Hse");
        let reliability = roles.iter().position(|role| role == "Reliability");
        if hse.is_some_and(|rank| rank != 0)
            || reliability.is_some_and(|rank| rank != usize::from(hse.is_some()))
        {
            return Err(PriorityError::SafetyRoleOrder);
        }
        Self::new(PriorityClass::ALL.to_vec(), roles)
    }

    pub fn digest(&self) -> Digest32 {
        self.digest
    }

    pub fn class_rank(&self, class: PriorityClass) -> u8 {
        self.class_ranks[usize::from(class.tag())]
    }

    pub fn role_rank(&self, role: &str) -> Result<u32, PriorityError> {
        self.roles
            .get(role)
            .copied()
            .ok_or_else(|| PriorityError::UnknownRole(role.to_owned()))
    }

    pub(crate) fn ordered_key(
        &self,
        key: EventKey,
        within: &WithinClass,
    ) -> Result<OrderedKey, PriorityError> {
        let fine = match (key.class, within) {
            (PriorityClass::Wake, WithinClass::Wake { role, seat }) => {
                RankedWithin::Wake(self.role_rank(role)?, seat.clone())
            }
            (
                PriorityClass::ApplyMove,
                WithinClass::ApplyMove {
                    role,
                    seat,
                    move_index,
                },
            ) => RankedWithin::ApplyMove(self.role_rank(role)?, seat.clone(), *move_index),
            (PriorityClass::Wake | PriorityClass::ApplyMove, _) => {
                return Err(PriorityError::MissingSeatOrder(key.class));
            }
            (_, WithinClass::Stable) => RankedWithin::Stable(key.id),
            _ => return Err(PriorityError::UnexpectedSeatOrder(key.class)),
        };
        Ok(OrderedKey {
            at: key.t,
            class_rank: self.class_rank(key.class),
            fine,
        })
    }
}

/// The registered order of `registries/priority.toml`, or the one that a study declares in its place.
impl TryFrom<PriorityOrderRow> for PriorityOrder {
    type Error = PriorityError;

    fn try_from(row: PriorityOrderRow) -> Result<Self, PriorityError> {
        Self::new(row.classes, row.roles)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum RankedWithin {
    Stable(StableId),
    Wake(u32, SeatId),
    ApplyMove(u32, SeatId, u32),
}

/// No StableId fallback follows a seat/move key. Two events with that same
/// semantic key are ambiguous and must be rejected, even with different hashes.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct OrderedKey {
    pub at: SimTimeNs,
    class_rank: u8,
    fine: RankedWithin,
}

impl OrderedKey {
    pub(crate) fn encode(&self) -> Vec<u8> {
        let mut out = Encoder::new();
        out.field(&self.at.0.to_le_bytes());
        out.field(&[self.class_rank]);
        match &self.fine {
            RankedWithin::Stable(id) => {
                out.field(&[0]);
                out.field(id.0.as_bytes());
            }
            RankedWithin::Wake(role, seat) => {
                out.field(&[1]);
                out.field(&role.to_le_bytes());
                out.field(seat.as_str().as_bytes());
            }
            RankedWithin::ApplyMove(role, seat, index) => {
                out.field(&[2]);
                out.field(&role.to_le_bytes());
                out.field(seat.as_str().as_bytes());
                out.field(&index.to_le_bytes());
            }
        }
        out.into_bytes()
    }
}
