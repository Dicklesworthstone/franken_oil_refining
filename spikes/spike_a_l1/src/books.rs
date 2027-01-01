//! What a run leaves behind: one record a day in a journal of `forl-store`, and a checkpoint of every tank that changed.
//!
//! A record names the receipt of each interval and event of its day, every unit's receipt, and every gauge's reading. Together with the
//! checkpoint before it a day can be run again. The receipts themselves are not kept: their digests are.
use crate::world::{Boundary, Reading, TANKS, World, tank};
use forl_flowsheet::network::{
    ComponentIx, Digest32, Encoder, MaterialAmount, SimTimeNs, StreamInventory,
};
use forl_gym_contract::observation_types::{QuadTemporalStamp, TimeAxis, WorldId};
use forl_store::{Body, CasRef, Entry, Journal, Metadata, StoreError};
use forl_types::{AxisStamp, DecodeError, Decoder, RightsLabel, SchemaId};
use forl_world::scheduling::OperationalEffect;
use std::collections::BTreeMap;
use std::path::Path;

const DAY: &str = "forl.spike-a.day.v1";
const STOCKS: &str = "forl.spike-a.stocks.v1";

#[derive(Debug)]
pub enum BooksError {
    Store(StoreError),
    Blob(String),
    Decode(DecodeError),
    Missing(&'static str),
}

impl From<StoreError> for BooksError {
    fn from(error: StoreError) -> Self {
        Self::Store(error)
    }
}

impl From<DecodeError> for BooksError {
    fn from(error: DecodeError) -> Self {
        Self::Decode(error)
    }
}

pub struct Books {
    journal: Journal,
    /// What each tank held when it was last written down.
    written: BTreeMap<usize, Digest32>,
    /// Bytes of the records and of the checkpoints.
    pub bytes: [u64; 2],
}

fn encode_stock(out: &mut Encoder, stock: &StreamInventory) {
    let mut rows = Encoder::new();
    for (ix, row) in stock.rows() {
        rows.field(&ix.0.to_le_bytes());
        match row {
            MaterialAmount::Attributed { bulk_umol, ash_ug } => {
                let numbers: Vec<u8> = bulk_umol
                    .iter()
                    .chain([ash_ug])
                    .flat_map(|n| n.to_le_bytes())
                    .collect();
                rows.field(&numbers);
            }
            MaterialAmount::Species { umol, carry_nmol } => {
                rows.field(&[&umol.to_le_bytes()[..], &carry_nmol.to_le_bytes()[..]].concat());
            }
        }
    }
    out.field(&rows.into_bytes());
}

/// One interval or event of a day.
fn encode_boundary(boundary: &Boundary) -> Vec<u8> {
    let mut out = Encoder::new();
    out.field(boundary.receipt.digest().as_bytes());
    if let Some(interval) = &boundary.interval {
        let receipt = &interval.flowsheet.receipt;
        out.field(&interval.receipt.start().0.to_le_bytes());
        out.field(&interval.receipt.end().0.to_le_bytes());
        out.field(interval.receipt.digest().as_bytes());
        out.field(receipt.digest().as_bytes());
        out.field(&receipt.passes.to_le_bytes());
        for (id, unit) in &receipt.units {
            out.field(id.as_str().as_bytes());
            out.field(unit.digest().as_bytes());
        }
        for charge in &interval.charges {
            out.field(charge.withdrawal.receipt.digest().as_bytes());
        }
        for rundown in &interval.rundowns {
            out.field(rundown.movement.digest().as_bytes());
        }
    }
    for event in &boundary.events {
        out.field(event.key.id.0.as_bytes());
        match &event.effect {
            OperationalEffect::Logistics(result) => out.field(result.receipt.digest().as_bytes()),
            OperationalEffect::Observation(digest) => out.field(digest.as_bytes()),
            _ => out.field(&[]),
        }
    }
    out.into_bytes()
}

fn encode_reading(reading: &Reading) -> Vec<u8> {
    let levels = reading
        .tonnes
        .iter()
        .flat_map(|tonnes| tonnes.to_le_bytes());
    reading
        .at
        .0
        .to_le_bytes()
        .into_iter()
        .chain(levels)
        .collect()
}

fn encode_blob(out: &mut Encoder, blob: Option<CasRef>) {
    match blob {
        Some(blob) => {
            out.field(blob.digest.as_bytes());
            out.field(&blob.len.to_le_bytes());
        }
        None => {
            out.field(&[]);
            out.field(&[]);
        }
    }
}

/// A number of the log with all that it rests on.
#[derive(Debug, Eq, PartialEq)]
pub struct Explanation {
    /// The receipt of the interval or event at whose end the number was read.
    pub receipt: Digest32,
    /// What the gauge showed, t.
    pub shown_t: i64,
    /// What the tank held at the checkpoint of that day or the last one before it, component by component.
    pub stock: BTreeMap<ComponentIx, Vec<u8>>,
}

impl Books {
    pub fn create(folder: &Path) -> Result<Self, BooksError> {
        Ok(Self {
            journal: Journal::create(folder)?,
            written: BTreeMap::new(),
            bytes: [0; 2],
        })
    }

    pub fn head(&self) -> Digest32 {
        self.journal.head().head
    }

    pub fn days(&self) -> u64 {
        self.journal.head().seq
    }

    /// Writes down a day that is over.
    pub fn close(&mut self, world: &World<'_>, boundaries: &[Boundary]) -> Result<(), BooksError> {
        let mut stocks = Encoder::new();
        let mut changed = false;
        for n in 1..=TANKS {
            let stock = world
                .state()
                .farm()
                .tank(&tank(n))
                .ok_or(BooksError::Missing("a tank"))?
                .inventory();
            let digest = stock.digest();
            if self.written.insert(n, digest) != Some(digest) {
                changed = true;
                stocks.field(&(n as u64).to_le_bytes());
                encode_stock(&mut stocks, stock);
            }
        }
        let stocks = stocks.into_bytes();
        let blob = if changed {
            Some(
                self.journal
                    .blobs()
                    .put(&stocks)
                    .map_err(|e| BooksError::Blob(format!("{e:?}")))?,
            )
        } else {
            None
        };

        let mut out = Encoder::new();
        out.field(world.digest().as_bytes());
        out.field(world.head().as_bytes());
        encode_blob(&mut out, blob);
        out.field(&(boundaries.len() as u64).to_le_bytes());
        for boundary in boundaries {
            out.field(&encode_boundary(boundary));
        }
        for reading in &world.driver().today {
            out.field(&encode_reading(reading));
        }
        let body = out.into_bytes();
        let now = world.now();
        let axis = TimeAxis::Sim(
            WorldId::parse("spike-a-world").map_err(|_| BooksError::Missing("a world"))?,
        );
        let stamp =
            QuadTemporalStamp::new(axis, (now, SimTimeNs(now.0 + 1)), Some(now), now, now, None)
                .map_err(|_| BooksError::Missing("a time"))?;
        let meta = Metadata {
            schema: SchemaId::parse("spike.a.day").map_err(|_| BooksError::Missing("a schema"))?,
            stamp: AxisStamp::Sim(stamp),
            rights: RightsLabel::default(),
            corrects: None,
        };
        self.journal.append(self.journal.head(), meta, &body)?;
        self.bytes[0] += body.len() as u64;
        self.bytes[1] += if changed { stocks.len() as u64 } else { 0 };
        Ok(())
    }

    fn day(&mut self, day: u64) -> Result<Vec<u8>, BooksError> {
        let record = self
            .journal
            .read(day)?
            .ok_or(BooksError::Missing("the day"))?;
        match record.entry {
            Entry::Data {
                body: Body::Inline(bytes),
                ..
            } => Ok(bytes),
            Entry::Data {
                body: Body::Cas(blob),
                ..
            } => self.blob(blob),
            Entry::RecoveredTail { .. } => Err(BooksError::Missing("the day")),
        }
    }

    fn blob(&self, blob: CasRef) -> Result<Vec<u8>, BooksError> {
        self.journal
            .blobs()
            .read(blob)
            .map_err(|e| BooksError::Blob(format!("{e:?}")))
    }

    /// Where the `reading`-th level of tank `n` on a day comes from. Everything is read back from the disk and checked against its digest.
    pub fn explain(
        &mut self,
        day: u64,
        reading: usize,
        n: usize,
    ) -> Result<Explanation, BooksError> {
        let mut found = None;
        for day in (1..=day).rev() {
            let bytes = self.day(day)?;
            let mut fields = Decoder::new(DAY, &bytes);
            fields.fixed::<32>()?;
            fields.fixed::<32>()?;
            let (digest, len) = (fields.field()?, fields.field()?);
            if found.is_none() {
                let count = u64::from_le_bytes(fields.fixed()?);
                let mut receipts = Vec::new();
                for _ in 0..count {
                    receipts.push(Decoder::new(DAY, fields.field()?).fixed::<32>()?);
                }
                let mut readings = Vec::new();
                while !fields.is_empty() {
                    readings.push(fields.field()?);
                }
                let levels = readings
                    .get(reading)
                    .ok_or(BooksError::Missing("the reading"))?;
                let shown_t = levels
                    .get(8 * n..8 * n + 8)
                    .ok_or(BooksError::Missing("the gauge"))?;
                let receipt = receipts
                    .get(reading)
                    .or(receipts.last())
                    .ok_or(BooksError::Missing("the receipt"))?;
                found = Some((
                    Digest32::from_bytes(*receipt),
                    i64::from_le_bytes(shown_t.try_into().expect("8 bytes")),
                ));
            }
            let (Ok(digest), Ok(len)) = (<[u8; 32]>::try_from(digest), <[u8; 8]>::try_from(len))
            else {
                continue;
            };
            let stocks = self.blob(CasRef {
                digest: Digest32::from_bytes(digest),
                len: u64::from_le_bytes(len),
            })?;
            let mut fields = Decoder::new(STOCKS, &stocks);
            while !fields.is_empty() {
                let (at, rows) = (u64::from_le_bytes(fields.fixed()?), fields.field()?);
                if at != n as u64 {
                    continue;
                }
                let mut fields = Decoder::new(STOCKS, rows);
                let mut stock = BTreeMap::new();
                while !fields.is_empty() {
                    stock.insert(
                        ComponentIx(u32::from_le_bytes(fields.fixed()?)),
                        fields.field()?.to_vec(),
                    );
                }
                let (receipt, shown_t) = found.expect("read above");
                return Ok(Explanation {
                    receipt,
                    shown_t,
                    stock,
                });
            }
        }
        Err(BooksError::Missing("a checkpoint of the tank"))
    }
}
