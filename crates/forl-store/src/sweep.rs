//! What interrupted writers leave in the blob store, and how a journal clears it away (§62.3, the table of the steps).

use crate::{Body, Entry, Journal, Metadata, StoreError, bodies};
use forl_types::{AxisStamp, Decoder, Digest32, Encoder, RightsLabel, SchemaId};
use std::collections::HashSet;

/// The schema id of a sweep's record. Provisional: the migration lock has frozen no schema yet.
pub const SWEEP_SCHEMA: &str = "forl.store.sweep.v1";

/// What one sweep of the blob store found.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Sweep {
    /// The files of puts that ended before their blob had its name, and their bytes. They are gone now.
    pub files: u64,
    pub bytes: u64,
    /// The whole blobs that no record of this journal names. They stay: a commit may have ended between its blob and
    /// its record, and the records of another crate can name blobs that this store does not know of.
    pub unreferenced: Vec<Digest32>,
}

impl Sweep {
    fn encode(&self) -> Vec<u8> {
        let mut e = Encoder::new();
        for count in [self.files, self.bytes, self.unreferenced.len() as u64] {
            e.field(&count.to_le_bytes());
        }
        e.into_bytes()
    }
}

/// Refuse a body that is not a sweep's. It holds three numbers and room for nothing else.
pub(crate) fn check(body: &[u8]) -> Result<(), StoreError> {
    let mut d = Decoder::new(SWEEP_SCHEMA, body);
    for _ in 0..3 {
        d.fixed::<8>()?;
    }
    d.finish()?;
    Ok(())
}

impl Journal {
    /// Remove the files that interrupted puts left behind, and name the whole blobs that no record reaches. The record
    /// of it is acknowledged before the first file goes. A sweep that ends in between leaves a record that says too
    /// much and never a removal without one, and the next sweep finds what is left. If there is nothing to remove,
    /// nothing is recorded. A put that is still going on, also in another process, keeps its file.
    pub fn sweep_blobs(
        &mut self,
        stamp: AxisStamp,
        rights: RightsLabel,
    ) -> Result<Sweep, StoreError> {
        let mut reached = HashSet::new();
        self.visit_prefix(self.head(), |blobs, record| {
            let Entry::Data { meta, body } = record.entry else {
                return Ok(());
            };
            let bytes = match body {
                Body::Inline(bytes) => bytes,
                Body::Cas(blob) => {
                    reached.insert(blob.digest);
                    if bodies::is_own(&meta.schema) {
                        blobs.read(blob)?
                    } else {
                        Vec::new()
                    }
                }
            };
            reached.extend(bodies::cited(&meta.schema, &bytes).map(|blob| blob.digest));
            Ok(())
        })?;
        let (interrupted, mut unreferenced) = self.blobs().scan()?;
        unreferenced.retain(|digest| !reached.contains(digest));
        let sweep = Sweep {
            files: interrupted.len() as u64,
            bytes: interrupted.iter().map(|(_, len)| len).sum(),
            unreferenced,
        };
        if !interrupted.is_empty() {
            let meta = Metadata {
                schema: SchemaId::parse(SWEEP_SCHEMA).map_err(StoreError::Id)?,
                stamp,
                rights,
                corrects: None,
            };
            self.append(self.head(), meta, &sweep.encode())?;
            self.blobs().remove(&interrupted)?;
        }
        Ok(sweep)
    }
}
