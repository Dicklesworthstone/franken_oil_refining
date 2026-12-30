//! The fsqlite projection (BD-034.2; §62.5, FD-02 at 9433883bb3): the content of [`MemIndex`] in a database file, which
//! answers by record, by schema and by correction without an index in memory. Only its opening through
//! [`Journal::sql_projection`] holds one for a moment, because the file is compared there with a replay of the log.
//!
//! This module exists only in a build with the feature `fsqlite`. Nothing turns the feature on by itself: SQL stays absent
//! until G-STORE-01 has admitted this candidate (BD-294), and [`MemIndex`] serves the reads until then.
//!
//! The file is a cache. It is written after the log has acknowledged a record (step 6), one transaction for each run, so
//! it lags the log and never leads it. It holds nothing that the log does not, and [`Journal::sql_projection`] throws it
//! away and writes it again whenever it cannot be read, cannot be written or disagrees with the log.
//!
//! A run that fails ends its handle: what the engine kept of it is not asked, and the next opening finds out. One handle at
//! a time has the file, so no other moves the watermark under it.
//!
//! [`SqlProjection`] holds the engine's connection, which can neither be sent to another thread nor shared with one, so
//! it stays with the task that opened it:
//!
//! ```compile_fail,E0277
//! fn elsewhere<T: Send>() {}
//! elsewhere::<forl_store::SqlProjection>();
//! ```
//!
//! An as-of read is never asked of the database: it is [`Journal::index_as_of`], a replay of the log (§62.1).

use crate::{
    Anchor, BlobStore, Body, CasRef, Entry, IndexedRecord, Journal, LogRecord, MemIndex,
    Projection, StoreError, projection::check_follows,
};
use forl_types::{AxisStamp, Digest32, RightsLabel, SchemaId};
use fsqlite::blocking::{Connection, Error, OptionalExtension, Params, Row, params};
use std::{
    borrow::Cow,
    collections::BTreeMap,
    fmt,
    fs::{self, File, TryLockError},
    io,
    path::Path,
};

/// The projection's own folder below the journal's: the engine keeps its log, its index and its key envelope beside the
/// database, and all of them go together.
const DIR: &str = "projection.provisional";
const FILE: &str = "index.fsqlite";
/// Where the engine keeps the wrapped key of an encrypted file.
const ENVELOPE: &str = "index.fsqlite-key";
/// Locked by the one handle that has the file.
const HELD: &str = "index.held";
/// The database's name, that of every file the engine keeps beside it, and [`HELD`] begin so.
const STEM: &str = "index.";

/// The version of [`LAYOUT`], in the file's `user_version`. A file of another version is written again.
const LAYOUT_VERSION: i64 = 1;
const LAYOUT: &str = "
BEGIN;
CREATE TABLE watermark (seq INTEGER NOT NULL, head BLOB NOT NULL);
CREATE TABLE record (
    seq INTEGER PRIMARY KEY, head BLOB NOT NULL, schema TEXT NOT NULL, stamp BLOB NOT NULL, rights BLOB NOT NULL,
    corrects INTEGER, body BLOB, blob BLOB, blob_len INTEGER
);
CREATE INDEX record_schema ON record (schema, seq);
CREATE INDEX record_corrects ON record (corrects, seq);
CREATE TABLE recovered (seq INTEGER PRIMARY KEY, bytes INTEGER NOT NULL);
COMMIT;
";
const RECORD: &str =
    "SELECT seq, head, schema, stamp, rights, corrects, body, blob, blob_len FROM record";

/// The key that encrypts the projection's pages. It is a secret (§63.8): it goes to the engine and nowhere else, never into
/// the log, the CAS, an error or a debug print.
pub struct ProjectionKey([u8; 32]);

impl ProjectionKey {
    pub fn new(key: [u8; 32]) -> Self {
        Self(key)
    }
}

impl fmt::Debug for ProjectionKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ProjectionKey(..)")
    }
}

/// The projection in a database file. See the module's text.
pub struct SqlProjection {
    db: Connection,
    /// The last record applied, by the open run or by the last one that was committed.
    watermark: Anchor,
    /// The watermark that the file holds.
    committed: Anchor,
    /// A transaction is open.
    running: bool,
    /// A run failed, and this handle answers nothing more.
    failed: bool,
    /// Locked until the handle is dropped, after the connection.
    _held: File,
}

impl From<Error> for StoreError {
    fn from(error: Error) -> Self {
        Self::Projection(error.to_string())
    }
}

impl SqlProjection {
    /// An empty projection in the new folder `dir`. A folder that exists is an error, and nothing in it is touched.
    pub fn create(dir: &Path, key: Option<&ProjectionKey>) -> Result<Self, StoreError> {
        fs::create_dir(dir).map_err(|e| StoreError::io(dir, e))?;
        Self::create_in(dir, key)
    }

    fn create_in(dir: &Path, key: Option<&ProjectionKey>) -> Result<Self, StoreError> {
        let held = hold(dir)?;
        let db = connect(dir, key)?;
        db.execute_batch(LAYOUT)?;
        let watermark = Anchor::genesis();
        db.execute(
            "INSERT INTO watermark (seq, head) VALUES (?1, ?2)",
            params![sql_int(watermark.seq)?, watermark.head.as_bytes()],
        )?;
        // Last, so that a file whose making was cut short does not pass for one of this layout.
        db.execute_batch(&format!("PRAGMA user_version = {LAYOUT_VERSION}"))?;
        Ok(Self::at(db, watermark, held))
    }

    fn at(db: Connection, watermark: Anchor, held: File) -> Self {
        Self {
            db,
            watermark,
            committed: watermark,
            running: false,
            failed: false,
            _held: held,
        }
    }

    /// The projection in the folder `dir`, as its last transaction left it. This looks at the file alone, every page of it;
    /// whether it agrees with a log is [`Journal::check_projection`]'s to say.
    pub fn open(dir: &Path, key: Option<&ProjectionKey>) -> Result<Self, StoreError> {
        // Not the file's fault, so nobody may write it again for this: without the key its bodies would stand there in plain.
        if key.is_none() && dir.join(ENVELOPE).exists() {
            return Err(StoreError::Invalid(
                "the projection is encrypted, and no key was given",
            ));
        }
        if !dir.join(FILE).is_file() {
            return Err(StoreError::Projection("there is none yet".to_owned()));
        }
        let held = hold(dir)?;
        let db = connect(dir, key)?;
        let layout: i64 = db.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        if layout != LAYOUT_VERSION {
            return Err(StoreError::Projection(format!(
                "its layout is version {layout}, this build's is {LAYOUT_VERSION}"
            )));
        }
        // A scan of all rows can be right where a search for one of them goes astray, and reads by record search.
        let pages: String = db.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
        if pages != "ok" {
            return Err(StoreError::Projection(format!(
                "its pages are damaged: {pages}"
            )));
        }
        let watermark = stored_watermark(&db)?;
        Ok(Self::at(db, watermark, held))
    }

    /// Whether the handle may still answer.
    fn serves(&self) -> Result<(), StoreError> {
        if self.failed {
            return Err(StoreError::Projection(
                "a run failed on this handle, and it has to be opened again".to_owned(),
            ));
        }
        Ok(())
    }

    /// The data record at `seq`; `None` for a recovery event or a sequence past the watermark.
    pub fn get(&self, seq: u64) -> Result<Option<IndexedRecord>, StoreError> {
        Ok(self
            .records("WHERE seq = ?1", params![sql_int(seq)?])?
            .pop())
    }

    /// The data records of one schema, in sequence order.
    pub fn of_schema(&self, schema: &SchemaId) -> Result<Vec<IndexedRecord>, StoreError> {
        self.records("WHERE schema = ?1 ORDER BY seq", params![schema.as_str()])
    }

    /// The records that correct `seq`, in sequence order.
    pub fn corrections_of(&self, seq: u64) -> Result<Vec<IndexedRecord>, StoreError> {
        self.records("WHERE corrects = ?1 ORDER BY seq", params![sql_int(seq)?])
    }

    /// The schemas that have at least one record, in order.
    pub fn schemas(&self) -> Result<Vec<SchemaId>, StoreError> {
        self.rows(
            "SELECT DISTINCT schema FROM record ORDER BY schema",
            |row| schema_of(&row.get::<_, String>(0)?),
        )
    }

    /// The recovery events: each one's sequence and the bytes of torn tail it discarded.
    pub fn recovered_tails(&self) -> Result<Vec<(u64, u64)>, StoreError> {
        self.rows("SELECT seq, bytes FROM recovered ORDER BY seq", |row| {
            Ok((log_int(row.get(0)?)?, log_int(row.get(1)?)?))
        })
    }

    /// The number of data records.
    pub fn count(&self) -> Result<u64, StoreError> {
        self.serves()?;
        log_int(
            self.db
                .query_row("SELECT COUNT(*) FROM record", [], |row| row.get(0))?,
        )
    }

    /// The bytes of the record at `seq`: inline bytes as held, CAS bytes read and verified through `blobs`.
    pub fn payload(&self, seq: u64, blobs: &BlobStore) -> Result<Option<Vec<u8>>, StoreError> {
        Ok(match self.get(seq)?.map(|record| record.body) {
            None => None,
            Some(Body::Inline(bytes)) => Some(bytes),
            Some(Body::Cas(blob)) => Some(blobs.read(blob)?),
        })
    }

    fn records(&self, which: &str, given: impl Params) -> Result<Vec<IndexedRecord>, StoreError> {
        self.serves()?;
        let mut statement = self.db.prepare_cached(&format!("{RECORD} {which}"))?;
        let rows = statement.query_and_then(given, record_of)?;
        rows.collect()
    }

    fn rows<T>(
        &self,
        sql: &str,
        read: impl FnMut(&Row<'_>) -> Result<T, StoreError>,
    ) -> Result<Vec<T>, StoreError> {
        self.serves()?;
        let mut statement = self.db.prepare_cached(sql)?;
        let rows = statement.query_and_then([], read)?;
        rows.collect()
    }

    /// The rows of one record, in the open transaction or a new one.
    fn write(&mut self, record: &LogRecord) -> Result<(), StoreError> {
        if !self.running {
            self.db.execute_batch("BEGIN")?;
            self.running = true;
        }
        let seq = sql_int(record.anchor.seq)?;
        match &record.entry {
            Entry::Data { meta, body } => {
                let (inline, blob) = match body {
                    Body::Inline(bytes) => (Some(bytes), None),
                    Body::Cas(blob) => (None, Some(blob)),
                };
                self.db.execute(
                    "INSERT INTO record (seq, head, schema, stamp, rights, corrects, body, blob, blob_len) \
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                    params![
                        seq,
                        record.anchor.head.as_bytes(),
                        meta.schema.as_str(),
                        meta.stamp.encode(),
                        meta.rights.encode(),
                        meta.corrects.map(sql_int).transpose()?,
                        inline,
                        blob.map(|b| b.digest.as_bytes()),
                        blob.map(|b| sql_int(b.len)).transpose()?
                    ],
                )?;
            }
            Entry::RecoveredTail { discarded_bytes } => {
                self.db.execute(
                    "INSERT INTO recovered (seq, bytes) VALUES (?1, ?2)",
                    params![seq, sql_int(*discarded_bytes)?],
                )?;
            }
        }
        Ok(())
    }

    /// The watermark goes with the rows, from where this handle left it and from nowhere else.
    fn commit(&mut self) -> Result<(), StoreError> {
        let moved = self.db.execute(
            "UPDATE watermark SET seq = ?1, head = ?2 WHERE seq = ?3 AND head = ?4",
            params![
                sql_int(self.watermark.seq)?,
                self.watermark.head.as_bytes(),
                sql_int(self.committed.seq)?,
                self.committed.head.as_bytes()
            ],
        )?;
        if moved != 1 {
            return Err(StoreError::Projection(
                "its watermark is not where this handle left it".to_owned(),
            ));
        }
        self.db.execute_batch("COMMIT")?;
        self.running = false;
        self.committed = self.watermark;
        Ok(())
    }

    /// The end of a run that failed, and of the handle.
    fn give_up(&mut self) {
        // The transaction may be gone already, and then there is nothing to roll back.
        let _ = self.db.execute_batch("ROLLBACK");
        self.running = false;
        self.failed = true;
        self.watermark = self.committed;
    }
}

impl Projection for SqlProjection {
    /// After a failed run this is the last watermark that was committed.
    fn watermark(&self) -> Anchor {
        self.watermark
    }

    fn apply(&mut self, record: &LogRecord) -> Result<(), StoreError> {
        self.serves()?;
        check_follows(self.watermark, record)?;
        let written = self.write(record);
        match written {
            Ok(()) => self.watermark = record.anchor,
            Err(_) => self.give_up(),
        }
        written
    }

    /// Commit the run, whole or not at all.
    fn settle(&mut self) -> Result<(), StoreError> {
        if !self.running {
            return Ok(());
        }
        let committed = self.commit();
        if committed.is_err() {
            self.give_up();
        }
        committed
    }

    /// Every table read back, row by row. That the indexes and the search trees lead to these rows is what the engine's own
    /// check says at the opening.
    fn content(&self) -> Result<Cow<'_, MemIndex>, StoreError> {
        let mut index = MemIndex {
            watermark: self.watermark,
            ..MemIndex::default()
        };
        let records = self.records("ORDER BY seq", [])?;
        index.records = records.into_iter().map(|r| (r.anchor.seq, r)).collect();
        index.recovered = BTreeMap::from_iter(self.recovered_tails()?);
        for (schema, seq) in self.rows(
            "SELECT schema, seq FROM record ORDER BY schema, seq",
            |row| Ok((schema_of(&row.get::<_, String>(0)?)?, log_int(row.get(1)?)?)),
        )? {
            index.by_schema.entry(schema).or_default().insert(seq);
        }
        for (target, seq) in self.rows(
            "SELECT corrects, seq FROM record WHERE corrects IS NOT NULL ORDER BY corrects, seq",
            |row| Ok((log_int(row.get(0)?)?, log_int(row.get(1)?)?)),
        )? {
            index.corrections.entry(target).or_default().insert(seq);
        }
        Ok(Cow::Owned(index))
    }
}

impl Journal {
    /// This log's projection in a database file, brought up to the head. The file below the journal's folder is used when
    /// it holds what the log says it must; otherwise it is thrown away and written again from the log, and the second value
    /// says why.
    ///
    /// The engine checks every page when the file is opened, and the file at the head is held against a replay of the log.
    /// That costs about as much as writing it again. Damage done while it is open shows at [`Journal::check_projection`] or
    /// at the next opening.
    ///
    /// Two refusals leave the file as it is: another handle has it, or it is encrypted and `key` is `None`. Under another key
    /// it is written again.
    pub fn sql_projection(
        &mut self,
        key: Option<&ProjectionKey>,
    ) -> Result<(SqlProjection, Option<String>), StoreError> {
        let dir = self.root.join(DIR);
        let why = match self.kept_projection(&dir, key) {
            Ok(live) => return Ok((live, None)),
            Err(StoreError::Projection(reason)) => reason,
            Err(StoreError::StaleAnchor { .. }) => "it is not of this log".to_owned(),
            // The log's own trouble, or the caller's. The projection is left as it is.
            Err(other) => return Err(other),
        };
        clear(&dir)?;
        let mut fresh = SqlProjection::create_in(&dir, key)?;
        self.publish(&mut fresh)?;
        Ok((fresh, Some(why)))
    }

    /// The projection that is there, brought up to the head and then compared, so that what the last run wrote is too.
    fn kept_projection(
        &mut self,
        dir: &Path,
        key: Option<&ProjectionKey>,
    ) -> Result<SqlProjection, StoreError> {
        let mut live = SqlProjection::open(dir, key)?;
        self.publish(&mut live)?;
        match self.check_projection(&live)? {
            None => Ok(live),
            Some(at) => Err(StoreError::Projection(format!(
                "its {} {} is not the log's",
                at.table, at.key
            ))),
        }
    }
}

/// The lock of the projection in `dir`, which lasts as long as the file is open.
fn hold(dir: &Path) -> Result<File, StoreError> {
    let path = dir.join(HELD);
    let file = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&path)
        .map_err(|e| StoreError::io(&path, e))?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => {
            Err(StoreError::Invalid("another handle has this projection"))
        }
        Err(TryLockError::Error(e)) => Err(StoreError::io(&path, e)),
    }
}

/// The folder without the database and all that the engine keeps beside it. What else lies there is not the store's to remove.
fn clear(dir: &Path) -> Result<(), StoreError> {
    let entries = match fs::read_dir(dir) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return fs::create_dir(dir).map_err(|e| StoreError::io(dir, e));
        }
        found => found.map_err(|e| StoreError::io(dir, e))?,
    };
    for entry in entries {
        let entry = entry.map_err(|e| StoreError::io(dir, e))?;
        if !entry.file_name().to_string_lossy().starts_with(STEM) {
            continue;
        }
        let path = entry.path();
        fs::remove_file(&path).map_err(|e| StoreError::io(&path, e))?;
    }
    Ok(())
}

fn connect(dir: &Path, key: Option<&ProjectionKey>) -> Result<Connection, StoreError> {
    let db = Connection::open(dir.join(FILE))?;
    if let Some(ProjectionKey(key)) = key {
        let hex: String = key.iter().map(|byte| format!("{byte:02x}")).collect();
        // The engine's own message is not passed on: the statement holds the key.
        db.execute_batch(&format!("PRAGMA hexkey = '{hex}'"))
            .map_err(|_| StoreError::Projection("its key does not open it".to_owned()))?;
    }
    // Step 5 has made the log durable. What a power cut takes from this file is written again.
    db.execute_batch("PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;")?;
    Ok(db)
}

fn stored_watermark(db: &Connection) -> Result<Anchor, StoreError> {
    let (seq, head) = db
        .query_row("SELECT seq, head FROM watermark", [], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, [u8; 32]>(1)?))
        })
        .optional()?
        .ok_or_else(|| StoreError::Projection("it holds no watermark".to_owned()))?;
    Ok(Anchor {
        seq: log_int(seq)?,
        head: Digest32::from_bytes(head),
    })
}

fn record_of(row: &Row<'_>) -> Result<IndexedRecord, StoreError> {
    let seq = log_int(row.get(0)?)?;
    // A row that does not decode is the projection's damage, never the log's, whatever code the type would raise.
    let damaged = |what: &str| StoreError::Projection(format!("record {seq} holds no {what}"));
    let body = match (
        row.get::<_, Option<Vec<u8>>>(6)?,
        row.get::<_, Option<[u8; 32]>>(7)?,
        row.get::<_, Option<i64>>(8)?,
    ) {
        (Some(bytes), None, None) => Body::Inline(bytes),
        (None, Some(digest), Some(len)) => Body::Cas(CasRef {
            digest: Digest32::from_bytes(digest),
            len: log_int(len)?,
        }),
        _ => return Err(damaged("body")),
    };
    Ok(IndexedRecord {
        anchor: Anchor {
            seq,
            head: Digest32::from_bytes(row.get(1)?),
        },
        schema: schema_of(&row.get::<_, String>(2)?)?,
        stamp: AxisStamp::decode(&row.get::<_, Vec<u8>>(3)?).map_err(|_| damaged("stamp"))?,
        rights: RightsLabel::decode(&row.get::<_, Vec<u8>>(4)?)
            .map_err(|_| damaged("rights label"))?,
        corrects: row.get::<_, Option<i64>>(5)?.map(log_int).transpose()?,
        body,
    })
}

fn schema_of(text: &str) -> Result<SchemaId, StoreError> {
    SchemaId::parse(text)
        .map_err(|_| StoreError::Projection(format!("{text:?} is no schema's name")))
}

/// SQL's integers are signed. A log of 2^63 records is out of reach, and its sizes are too.
fn sql_int(value: u64) -> Result<i64, StoreError> {
    i64::try_from(value).map_err(|_| StoreError::Projection(format!("{value} exceeds SQL's range")))
}

fn log_int(value: i64) -> Result<u64, StoreError> {
    u64::try_from(value).map_err(|_| StoreError::Projection(format!("{value} is below zero")))
}
