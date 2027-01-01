//! Walking a retained journal, for the ledgers that rebuild themselves from it.

use crate::IngestError;
use forl_src::Digest32;
use forl_store::{Anchor, Body, Entry, Journal, LogRecord, Metadata, StoreError};

pub(crate) fn genesis() -> Anchor {
    Anchor {
        seq: 0,
        head: Digest32::from_bytes([0; 32]),
    }
}

pub(crate) fn checked_record(
    journal: &mut Journal,
    anchor: Anchor,
) -> Result<LogRecord, IngestError> {
    let record = journal.read(anchor.seq).map_err(IngestError::Store)?;
    match record {
        Some(record) if record.anchor == anchor => Ok(record),
        other => Err(IngestError::Store(StoreError::StaleAnchor {
            expected: anchor,
            actual: other.map_or_else(|| journal.head(), |r| r.anchor),
        })),
    }
}

pub(crate) fn body_bytes(journal: &Journal, body: Body) -> Result<Vec<u8>, IngestError> {
    match body {
        Body::Inline(bytes) => Ok(bytes),
        Body::Cas(blob) => journal
            .blobs()
            .read(blob)
            .map_err(|e| IngestError::Store(StoreError::Blob(e))),
    }
}

/// Refuse a write over a head that the writer has not seen.
pub(crate) fn expect_head(journal: &Journal, expected: Anchor) -> Result<(), IngestError> {
    let actual = journal.head();
    if actual == expected {
        return Ok(());
    }
    Err(IngestError::Store(StoreError::StaleAnchor {
        expected,
        actual,
    }))
}

/// Visit the data records after `from`, up to and with `through`, each of them linked to the one before it.
pub(crate) fn replay(
    journal: &mut Journal,
    from: Anchor,
    through: Anchor,
    mut visit: impl FnMut(&mut Journal, Anchor, Metadata, Body) -> Result<(), IngestError>,
) -> Result<(), IngestError> {
    for anchor in [from, through] {
        if anchor != genesis() {
            checked_record(journal, anchor)?;
        }
    }
    if through.seq < from.seq {
        return Err(IngestError::Store(StoreError::StaleAnchor {
            expected: from,
            actual: through,
        }));
    }
    let mut at = from;
    while at.seq < through.seq {
        let seq = at.seq + 1;
        let record = journal.read(seq).map_err(IngestError::Store)?;
        let linked = record.filter(|record| record.prev == at.head);
        let record = linked.ok_or(IngestError::Store(StoreError::RecordMismatch { seq }))?;
        if let Entry::Data { meta, body } = record.entry {
            visit(journal, record.anchor, meta, body)?;
        }
        at = record.anchor;
    }
    Ok(())
}
