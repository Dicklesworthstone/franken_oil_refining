//! One log and its projections on a real disk, one process a command, for `scripts/e2e/bd_034_2_projection.sh`: nothing
//! survives between two steps but the files. Every command prints JSON, one object a line.
//!
//! - `fill DIR COUNT` appends COUNT records of three schemas, some of them corrections, some too large to stand inline.
//! - `publish DIR [KEYFILE]` opens the log's database, or writes it again, and brings it up to the head.
//! - `follow DIR COUNT` appends and publishes one record at a time, and says so after each.
//! - `rebuild DIR DEST RECORDS` goes on with the database in DEST, from the log alone, for at most RECORDS records.
//! - `check DIR` holds the database as it lies there against the log, and says where they differ: exit 8.
//! - `serve DIR [KEYFILE]` asks the database and the in-memory index the same questions; an unequal answer is exit 8.
//! - `as-of DIR SEQ...` replays the log to each of these places.
//! - `declare DIR LAYOUT [migration]` and `freeze DIR REGISTRIES [ruled]` move the migration lock of a fixture schema.
//!
//! A refusal is one line of JSON and the refusal's own exit code; anything else that fails ends with 1.

use forl_registry::schemas::{OwnerRulings, RulingStatus};
use forl_store::{
    Anchor, INLINE_LIMIT, Journal, MemIndex, Metadata, Projection, ProjectionKey,
    REGISTRY_LOCK_RULINGS, RegistryLoad, SqlProjection, StoreError, installed_phase, load_registry,
};
use forl_types::{
    AsOf, AxisAsOf, AxisStamp, Digest32, QuadTemporalStamp, RightsLabel, SchemaId, Stop, TimeAxis,
    UtcInstant, WorkMeter, WorkUnits,
};
use std::{fmt::Debug, fs, path::Path, process::ExitCode};

type Failure = Box<dyn std::error::Error>;

/// Two answers, or two tables, that should be equal and are not: exit 8.
#[derive(Debug)]
struct Differs(String);
impl std::fmt::Display for Differs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Differs {}

struct Records(u64);
impl WorkMeter for Records {
    fn charge(&mut self, units: WorkUnits) -> Result<(), Stop> {
        self.0 = self.0.checked_sub(units.0).ok_or(Stop::Budget)?;
        Ok(())
    }
    fn remaining(&self) -> WorkUnits {
        WorkUnits(self.0)
    }
}

fn stamp(at: u64) -> Result<AxisStamp, Failure> {
    let at = UtcInstant(i64::try_from(at)?);
    let stamp = QuadTemporalStamp::new(TimeAxis::Utc, (at, at), None, at, at, None)
        .map_err(|e| format!("{e:?}"))?;
    Ok(AxisStamp::Utc(stamp))
}

/// Record `seq` is the same in every log, so its digests are too, on every host.
fn append(journal: &mut Journal) -> Result<Anchor, Failure> {
    let on = journal.head();
    let seq = on.seq + 1;
    let meta = Metadata {
        schema: SchemaId::parse(["e2e.alpha", "e2e.beta", "e2e.gamma"][(seq % 3) as usize])?,
        stamp: stamp(seq)?,
        rights: RightsLabel::default(),
        corrects: seq.is_multiple_of(17).then_some(seq / 2),
    };
    let mut body = format!("the body of record {seq}").into_bytes();
    if seq.is_multiple_of(250) {
        body.resize(INLINE_LIMIT + 1 + seq as usize, seq as u8);
    }
    Ok(journal.append(on, meta, &body)?)
}

fn key(file: Option<&&str>) -> Result<Option<ProjectionKey>, Failure> {
    Ok(match file {
        None => None,
        Some(file) => Some(ProjectionKey::new(fs::read(file)?.as_slice().try_into()?)),
    })
}

/// What a projection holds, in one line.
fn say(projection: &impl Projection, rewritten: Option<&str>) -> Result<(), Failure> {
    let content = projection.content()?;
    println!(
        r#"{{"seq":{},"head":"{}","digest":"{}","records":{},"recovered":{},"rewritten":{}}}"#,
        content.watermark().seq,
        content.watermark().head,
        content.digest(),
        content.len(),
        content.recovered_tails().count(),
        rewritten.map_or("null".to_owned(), |why| format!(
            "\"{}\"",
            why.escape_default()
        ))
    );
    Ok(())
}

fn same<T: PartialEq + Debug>(question: &str, sql: T, index: T) -> Result<(), Failure> {
    if sql == index {
        return Ok(());
    }
    Err(Differs(format!(
        "{question}: the database has {sql:?}, the index {index:?}"
    ))
    .into())
}

fn serve(journal: &mut Journal, sql: &SqlProjection) -> Result<(), Failure> {
    let index: MemIndex = journal.rebuild(journal.head())?;
    let mut asked = 3;
    same("watermark", sql.watermark(), index.watermark())?;
    same("count", sql.count()?, index.len() as u64)?;
    let schemas = sql.schemas()?;
    same(
        "schemas",
        schemas.clone(),
        index.schemas().cloned().collect(),
    )?;
    for schema in schemas {
        asked += 1;
        let held = index.of_schema(&schema).cloned().collect();
        same(schema.as_str(), sql.of_schema(&schema)?, held)?;
    }
    for seq in (0..=index.watermark().seq + 1).step_by(7) {
        asked += 3;
        same(
            &format!("record {seq}"),
            sql.get(seq)?,
            index.get(seq).cloned(),
        )?;
        let held = index.corrections_of(seq).cloned().collect();
        same(
            &format!("corrections of {seq}"),
            sql.corrections_of(seq)?,
            held,
        )?;
        let blobs = journal.blobs();
        same(
            &format!("body {seq}"),
            sql.payload(seq, blobs)?,
            index.payload(seq, blobs)?,
        )?;
    }
    println!(r#"{{"questions":{asked},"digest":"{}"}}"#, index.digest());
    Ok(())
}

fn as_of(journal: &mut Journal, seq: u64) -> Result<(), Failure> {
    let record = journal.read(seq)?.ok_or("the log ends before that")?;
    let through: MemIndex = journal.rebuild(record.anchor)?;
    // The record at `seq` was recorded at the instant `seq`, so a cut of the whole log there holds the same records.
    let at = UtcInstant(i64::try_from(seq)?);
    let query = AsOf::new(TimeAxis::Utc, at, at).map_err(|e| format!("{e:?}"))?;
    let recorded = journal.index_as_of(journal.head(), &AxisAsOf::Utc(query))?;
    println!(
        r#"{{"seq":{seq},"through":"{}","recorded":"{}","records":[{},{}]}}"#,
        through.digest(),
        recorded.digest(),
        through.len(),
        recorded.len()
    );
    Ok(())
}

fn lock(words: &[&str]) -> Result<(), Failure> {
    let journal = &mut Journal::open(Path::new(words[1]))?;
    let (head, domain) = (journal.head(), SchemaId::parse("forl.fixture.widget")?);
    let at = stamp(head.seq + 1)?;
    match words {
        ["declare", _, layout, migration @ ..] => {
            let layout = Digest32::of_content(layout.as_bytes());
            let migration = match migration {
                [] => None,
                [text, ..] => Some(journal.blobs().put(text.as_bytes())?),
            };
            journal.declare_schema(head, &domain, layout, migration, at, RightsLabel::default())?;
        }
        ["freeze", _, registries, ruled @ ..] => {
            let dir = Path::new(registries);
            let RegistryLoad::Loaded(loaded) =
                load_registry::<OwnerRulings>(dir, installed_phase(dir)?)?
            else {
                return Err("owner_rulings.toml is not installed".into());
            };
            let mut rows = loaded.rows;
            if !ruled.is_empty() {
                // A fixture ruling, in this process's copy of the rows and never in the file.
                for id in REGISTRY_LOCK_RULINGS {
                    let row = rows.rulings.get_mut(id).ok_or("no such ruling")?;
                    row.status = RulingStatus::Ruled;
                    row.adr = Some("fixture".to_owned());
                }
            }
            journal.freeze_schema(head, &domain, &rows, at, RightsLabel::default())?;
        }
        _ => {
            return Err(
                "usage: declare DIR LAYOUT [migration] | freeze DIR REGISTRIES [ruled]".into(),
            );
        }
    }
    let head = journal.head();
    let lock = journal.migration_lock(head)?;
    let schema = lock.schema(&domain).ok_or("not declared")?;
    println!(
        r#"{{"version":{},"versions":{},"frozen":{}}}"#,
        schema.current().0,
        schema.versions.len(),
        schema.is_frozen()
    );
    Ok(())
}

fn run(words: &[&str]) -> Result<(), Failure> {
    let [
        "fill" | "publish" | "follow" | "rebuild" | "check" | "serve" | "as-of",
        root,
        rest @ ..,
    ] = words
    else {
        return match words {
            ["declare" | "freeze", _, _, ..] => lock(words),
            _ => Err("usage: projection_db COMMAND DIR ... (see the file's head)".into()),
        };
    };
    let root = Path::new(root);
    if words[0] == "fill" && !root.join("journal.provisional").exists() {
        drop(Journal::create(root)?);
    }
    let mut journal = Journal::open(root)?;
    match (words[0], rest) {
        ("fill", [count]) => {
            for _ in 0..count.parse::<u64>()? {
                append(&mut journal)?;
            }
            println!(
                r#"{{"seq":{},"head":"{}"}}"#,
                journal.head().seq,
                journal.head().head
            );
        }
        ("publish", file) => {
            let (live, why) = journal.sql_projection(key(file.first())?.as_ref())?;
            say(&live, why.as_deref())?;
        }
        ("follow", [count]) => {
            let (mut live, _) = journal.sql_projection(None)?;
            for _ in 0..count.parse::<u64>()? {
                append(&mut journal)?;
                println!(r#"{{"published":{}}}"#, journal.publish(&mut live)?.seq);
            }
        }
        ("rebuild", [dest, records]) => {
            let dest = Path::new(dest);
            let mut fresh = if dest.exists() {
                SqlProjection::open(dest, None)?
            } else {
                SqlProjection::create(dest, None)?
            };
            let head = journal.head();
            let mut budget = Records(records.parse()?);
            match journal.catch_up_within(&mut fresh, head, &mut budget) {
                Err(StoreError::Stopped(_)) => say(&fresh, Some("stopped by its budget"))?,
                ended => {
                    ended?;
                    say(&fresh, None)?;
                }
            }
        }
        ("check", []) => {
            let live = SqlProjection::open(&root.join("projection.provisional"), None)?;
            if let Some(at) = journal.check_projection(&live)? {
                return Err(Differs(format!("{} {}", at.table, at.key)).into());
            }
            say(&live, None)?;
        }
        ("serve", file) => {
            let (live, _) = journal.sql_projection(key(file.first())?.as_ref())?;
            serve(&mut journal, &live)?;
        }
        ("as-of", places) => {
            for seq in places {
                as_of(&mut journal, seq.parse()?)?;
            }
        }
        _ => return Err("usage: projection_db COMMAND DIR ... (see the file's head)".into()),
    }
    Ok(())
}

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let Err(failure) = run(&words) else {
        return ExitCode::SUCCESS;
    };
    eprintln!("projection_db: {failure}");
    if let Some(differs) = failure.downcast_ref::<Differs>() {
        println!(r#"{{"differs":"{}"}}"#, differs.0.escape_default());
        return ExitCode::from(8);
    }
    let refusal = failure
        .downcast_ref::<StoreError>()
        .and_then(|error| error.to_refusal().ok().flatten());
    let Some(refusal) = refusal else {
        return ExitCode::FAILURE;
    };
    let exit = refusal.exit().value();
    println!(
        r#"{{"refused":{},"exit":{exit},"subcase":"{}","why":"{}"}}"#,
        refusal.code().value(),
        refusal.subcase().unwrap_or_default(),
        failure.to_string().escape_default()
    );
    ExitCode::from(exit)
}
