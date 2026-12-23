//! Canonical simulation event identities. Precedence belongs to the clock's
//! explicitly admitted order, not this enum's declaration order.

use crate::{DecodeError, DecodeErrorKind, Decoder, Digest32, Encoder, SimTimeNs};

/// The ten boundary classes of plan §25.4. Deliberately has no Ord.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PriorityClass {
    Close,
    Expire,
    Exogenous,
    Commit,
    Collect,
    Release,
    Authority,
    Execute,
    Wake,
    ApplyMove,
}

impl PriorityClass {
    /// The plan's explicit default, also the complete set of legal classes.
    /// A clock consumes an admitted permutation; it never sorts these tags.
    pub const ALL: [Self; 10] = [
        Self::Close,
        Self::Expire,
        Self::Exogenous,
        Self::Commit,
        Self::Collect,
        Self::Release,
        Self::Authority,
        Self::Execute,
        Self::Wake,
        Self::ApplyMove,
    ];

    /// Wire identity only, not an ordering rank.
    pub const fn tag(self) -> u8 {
        match self {
            Self::Close => 0,
            Self::Expire => 1,
            Self::Exogenous => 2,
            Self::Commit => 3,
            Self::Collect => 4,
            Self::Release => 5,
            Self::Authority => 6,
            Self::Execute => 7,
            Self::Wake => 8,
            Self::ApplyMove => 9,
        }
    }

    pub fn encode(self) -> Vec<u8> {
        let mut out = Encoder::new();
        out.field(&[self.tag()]);
        out.into_bytes()
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        let mut input = Decoder::new("forl.priority_class.v1", bytes);
        let [tag] = input.fixed()?;
        let value = Self::ALL
            .get(usize::from(tag))
            .copied()
            .ok_or_else(|| input.error(DecodeErrorKind::InvalidValue))?;
        input.finish()?;
        Ok(value)
    }
}

/// Digest of an event's logical identity, independent of insertion order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StableId(pub Digest32);

impl crate::HistoryEntry for StableId {
    fn write(&self, out: &mut impl crate::Fields) {
        out.field(self.0.as_bytes());
    }
}

impl StableId {
    /// Canonical fields name the logical occurrence (for example equipment,
    /// event kind and renewal number). Include the occurrence index for
    /// recurring events; a queue never reuses an acknowledged identity.
    pub fn logical(kind: &str, fields: &[&[u8]]) -> Self {
        let mut out = Encoder::new();
        out.field(kind.as_bytes());
        out.field(&(fields.len() as u64).to_le_bytes());
        for field in fields {
            out.field(field);
        }
        Self(Digest32::of("forl.event_identity.v1", &out.into_bytes()))
    }

    pub fn encode(self) -> Vec<u8> {
        let mut out = Encoder::new();
        out.field(self.0.as_bytes());
        out.into_bytes()
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        let mut input = Decoder::new("forl.stable_id.v1", bytes);
        let id = Self(Digest32::from_bytes(input.fixed()?));
        input.finish()?;
        Ok(id)
    }
}

/// Canonical fields of an event. The admitted priority/role order supplies
/// comparison, so deriving Ord here would bypass that declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EventKey {
    pub t: SimTimeNs,
    pub class: PriorityClass,
    pub id: StableId,
}

impl EventKey {
    pub fn encode(self) -> Vec<u8> {
        let mut out = Encoder::new();
        out.field(&self.t.0.to_le_bytes());
        out.field(&self.class.encode());
        out.field(&self.id.encode());
        out.into_bytes()
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        let mut input = Decoder::new("forl.event_key.v1", bytes);
        let key = Self {
            t: SimTimeNs(i64::from_le_bytes(input.fixed()?)),
            class: PriorityClass::decode(input.field()?)?,
            id: StableId::decode(input.field()?)?,
        };
        input.finish()?;
        Ok(key)
    }

    pub fn digest(self) -> Digest32 {
        Digest32::of("forl.event_key.v1", &self.encode())
    }
}
