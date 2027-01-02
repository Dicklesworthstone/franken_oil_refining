//! Causal closure of retained prefixes of coupled authority journals (§62.3).
use crate::{Anchor, Entry, Journal, Metadata, SWEEP_SCHEMA, StoreError, bodies, sweep};
use forl_types::{DecodeErrorKind, Decoder, Digest32, Encoder, IdError, SchemaId};
use std::collections::BTreeMap;

pub(crate) const EVENT: &str = "forl.store.coupled-event.v1";
pub(crate) const CUT: &str = "forl.store.consistent-cut.v1";

/// Stable logical journal name embedded in its coupled records.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct LogId(SchemaId);

impl LogId {
    pub fn parse(id: &str) -> Result<Self, IdError> {
        SchemaId::parse(id).map(Self)
    }

    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CutRecordRef {
    pub log: LogId,
    pub anchor: Anchor,
}

impl CutRecordRef {
    fn encode(&self, e: &mut Encoder) {
        e.field(self.log.as_str().as_bytes());
        e.field(&self.anchor.seq.to_le_bytes());
        e.field(self.anchor.head.as_bytes());
    }

    fn decode(d: &mut Decoder<'_>) -> Result<Self, StoreError> {
        Ok(Self {
            log: LogId::parse(d.text()?).map_err(StoreError::Id)?,
            anchor: Anchor {
                seq: u64::from_le_bytes(d.fixed()?),
                head: Digest32::from_bytes(d.fixed()?),
            },
        })
    }
}

/// Each effect commits to the precise records that justify it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CoupledEvent {
    Authorization,
    Reservation,
    TokenSpend,
    Effect {
        authorization: CutRecordRef,
        reservation: CutRecordRef,
        token_spend: CutRecordRef,
    },
}

impl CoupledEvent {
    fn role(&self) -> u8 {
        match self {
            Self::Authorization => 0,
            Self::Reservation => 1,
            Self::TokenSpend => 2,
            Self::Effect { .. } => 3,
        }
    }

    /// Decode a coupled record's body, recovering the original payload schema and bytes.
    pub fn decode(bytes: &[u8]) -> Result<(LogId, Digest32, Self, SchemaId, &[u8]), StoreError> {
        let mut d = Decoder::new(EVENT, bytes);
        let log = LogId::parse(d.text()?).map_err(StoreError::Id)?;
        let operation = Digest32::from_bytes(d.fixed()?);
        let event = match d.fixed::<1>()? {
            [0] => Self::Authorization,
            [1] => Self::Reservation,
            [2] => Self::TokenSpend,
            [3] => Self::Effect {
                authorization: CutRecordRef::decode(&mut d)?,
                reservation: CutRecordRef::decode(&mut d)?,
                token_spend: CutRecordRef::decode(&mut d)?,
            },
            _ => return Err(d.error(DecodeErrorKind::InvalidValue).into()),
        };
        let schema = SchemaId::parse(d.text()?).map_err(StoreError::Id)?;
        let payload = d.field()?;
        d.finish()?;
        Ok((log, operation, event, schema, payload))
    }
}

/// The record of one event of a coupled operation: `payload` and its schema in an envelope that says what it belongs to.
pub(crate) fn envelope(
    log: &LogId,
    operation: Digest32,
    event: &CoupledEvent,
    mut meta: Metadata,
    payload: &[u8],
) -> Result<(Metadata, Vec<u8>), StoreError> {
    let mut e = Encoder::new();
    e.field(log.as_str().as_bytes());
    e.field(operation.as_bytes());
    e.field(&[event.role()]);
    if let CoupledEvent::Effect {
        authorization,
        reservation,
        token_spend,
    } = event
    {
        for reference in [authorization, reservation, token_spend] {
            reference.encode(&mut e);
        }
    }
    e.field(meta.schema.as_str().as_bytes());
    e.field(payload);
    meta.schema = SchemaId::parse(EVENT).map_err(StoreError::Id)?;
    Ok((meta, e.into_bytes()))
}

impl Journal {
    /// Journal an authority event with its original payload using normal CAS and fsync.
    /// The caller supplies one operation identity shared by all four records.
    pub fn append_coupled(
        &mut self,
        expected: Anchor,
        log: &LogId,
        operation: Digest32,
        event: &CoupledEvent,
        meta: Metadata,
        payload: &[u8],
    ) -> Result<CutRecordRef, StoreError> {
        let (meta, bytes) = envelope(log, operation, event, meta, payload)?;
        let anchor = self.append(expected, meta, &bytes)?;
        Ok(CutRecordRef {
            log: log.clone(),
            anchor,
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConsistentCutWitness {
    heads: Vec<CutRecordRef>,
    closure: Digest32,
}

impl ConsistentCutWitness {
    /// Verify included records and reachable bodies, then prove closure of every effect.
    /// Each head may select an earlier immutable prefix of its journal.
    pub fn capture<'a>(
        logs: impl IntoIterator<Item = (LogId, Anchor, &'a mut Journal)>,
    ) -> Result<Self, StoreError> {
        let mut heads = BTreeMap::new();
        let mut evidence = BTreeMap::new();
        let mut effects = Vec::new();
        for (id, head, journal) in logs {
            if heads.insert(id.clone(), head).is_some() {
                return Err(StoreError::InconsistentCut(format!(
                    "duplicate log {}",
                    id.as_str()
                )));
            }
            journal.visit_prefix(head, |blobs, record| {
                let Entry::Data { meta, body } = record.entry else {
                    return Ok(());
                };
                let bytes = bodies::verified(blobs, &meta.schema, &body)?;
                if meta.schema.as_str() == SWEEP_SCHEMA {
                    // The store's own housekeeping: three numbers, and no effect.
                    return sweep::check(&bytes);
                }
                if meta.schema.as_str() != EVENT {
                    return Err(StoreError::InconsistentCut(format!(
                        "unclassified schema {} in log {} at {}",
                        meta.schema,
                        id.as_str(),
                        record.anchor.seq
                    )));
                }
                let (source, operation, event, _, _) = CoupledEvent::decode(&bytes)?;
                if source != id {
                    return Err(StoreError::InconsistentCut(format!(
                        "log {} record {} belongs to {}",
                        id.as_str(),
                        record.anchor.seq,
                        source.as_str()
                    )));
                }
                let role = event.role();
                if let CoupledEvent::Effect {
                    authorization,
                    reservation,
                    token_spend,
                } = event
                {
                    effects.push((
                        source,
                        record.anchor.seq,
                        operation,
                        [authorization, reservation, token_spend],
                    ));
                } else {
                    evidence.insert(
                        (source, record.anchor.seq),
                        (record.anchor.head, operation, role),
                    );
                }
                Ok(())
            })?;
        }
        if heads.is_empty() {
            return Err(StoreError::InconsistentCut("empty journal set".into()));
        }
        for (source, seq, operation, dependencies) in effects {
            for (role, dependency) in dependencies.into_iter().enumerate() {
                let target_seq = dependency.anchor.seq;
                let target_log = &dependency.log;
                let observed = evidence.get(&(target_log.clone(), target_seq));
                if observed != Some(&(dependency.anchor.head, operation, role as u8))
                    || (target_log == &source && target_seq >= seq)
                {
                    return Err(StoreError::InconsistentCut(format!(
                        "effect {}:{seq} lacks matching {} at {}:{target_seq} ({})",
                        source.as_str(),
                        ["authorization", "reservation", "token spend"][role],
                        target_log.as_str(),
                        dependency.anchor.head
                    )));
                }
            }
        }
        // These heads commit transitively to all record contents, including dependency edges.
        let heads: Vec<_> = heads
            .into_iter()
            .map(|(log, anchor)| CutRecordRef { log, anchor })
            .collect();
        let closure = Digest32::of(CUT, &Self::head_bytes(&heads));
        Ok(Self { heads, closure })
    }

    pub fn heads(&self) -> &[CutRecordRef] {
        &self.heads
    }

    pub fn closure(&self) -> Digest32 {
        self.closure
    }

    fn head_bytes(heads: &[CutRecordRef]) -> Vec<u8> {
        let mut e = Encoder::new();
        for head in heads {
            head.encode(&mut e);
        }
        e.into_bytes()
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut e = Encoder::new();
        e.field(&Self::head_bytes(&self.heads));
        e.field(self.closure.as_bytes());
        e.into_bytes()
    }

    /// Accept a transported witness only against the exact requested named heads and their journals.
    pub fn verify<'a>(
        bytes: &[u8],
        logs: impl IntoIterator<Item = (LogId, Anchor, &'a mut Journal)>,
    ) -> Result<Self, StoreError> {
        let mut d = Decoder::new(CUT, bytes);
        let asserted_heads = d.field()?;
        let asserted = Digest32::from_bytes(d.fixed()?);
        d.finish()?;
        let computed = Digest32::of(CUT, asserted_heads);
        if asserted != computed {
            return Err(StoreError::CutClosureMismatch { asserted, computed });
        }
        let witness = Self::capture(logs)?;
        if asserted_heads != Self::head_bytes(&witness.heads) {
            return Err(StoreError::InconsistentCut(
                "receipt names a different set of anchored prefixes".into(),
            ));
        }
        Ok(witness)
    }
}
