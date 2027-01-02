//! One journal on a real disk, one process a command, for `scripts/e2e/bd_034_1_log_core.sh`: a separate process
//! writes it, dies, damages it or copies it, so nothing survives between two steps but the files.
//!
//! - `fill DIR COUNT MEGABYTES` opens the journal (or creates it) and appends COUNT records as one job that may write that
//!   much, one line of JSON after each acknowledgement. Every fourth body is larger than the inline limit and goes to the
//!   blob store. With `-` for MEGABYTES the job declares no budget.
//! - `rotate DIR` begins a new segment.
//! - `check DIR` opens it, reads every record and compares its body with the one `fill` writes at that place.
//! - `heads DIR` lists the digest of every record that `fill` appended.
//! - `append DIR SEQ HEAD` appends one record on the head that the caller believes in.
//! - `sweep DIR` removes what interrupted puts left in its blob store.
//! - `backup DIR DEST` copies it to the existing directory DEST.
//! - `verify DIR SEQ HEAD` and `restore SOURCE DEST SEQ HEAD` read a copy against a head kept elsewhere.
//!
//! A refusal is one line of JSON and the refusal's own exit code; anything else that fails ends with 1.

use forl_runtime::{ForlRuntime, JobBudget, JobBudgetDecl, RetryPolicy, ScratchQuota};
use forl_store::{
    Anchor, INLINE_LIMIT, Journal, MemIndex, Metadata, SWEEP_SCHEMA, StoreError, WriteError,
    write_job,
};
use forl_types::{
    AxisStamp, Digest32, QuadTemporalStamp, RightsLabel, SchemaId, TimeAxis, UtcInstant, WorkUnits,
};
use std::{
    io::{self, Write},
    path::Path,
    process::ExitCode,
};

#[path = "shared/json.rs"]
mod json;

type Failure = Box<dyn std::error::Error>;

/// The body at a place in the log: its length and bytes follow from the sequence alone. The limit itself, one byte
/// more, and lengths on either side all occur.
fn body(seq: u64) -> Vec<u8> {
    let length = match seq % 8 {
        0 => INLINE_LIMIT + 1,
        4 => INLINE_LIMIT + 1 + (seq as usize * 37) % 60_000,
        6 => INLINE_LIMIT,
        _ => (seq as usize * 101) % 700,
    };
    let mut bytes = Vec::with_capacity(length + 32);
    let mut block = 0_u64;
    while bytes.len() < length {
        let mut key = seq.to_le_bytes().to_vec();
        key.extend(block.to_le_bytes());
        bytes.extend(Digest32::of_content(&key).as_bytes());
        block += 1;
    }
    bytes.truncate(length);
    bytes
}

fn metadata(seq: u64) -> Result<Metadata, Failure> {
    let at = UtcInstant(i64::try_from(seq)?);
    let stamp = QuadTemporalStamp::new(TimeAxis::Utc, (at, at), Some(at), at, at, None)
        .map_err(|e| format!("{e:?}"))?;
    Ok(Metadata {
        schema: SchemaId::parse("e2e.log-core")?,
        stamp: AxisStamp::Utc(stamp),
        rights: RightsLabel::default(),
        corrects: None,
    })
}

/// One line on standard output, written out before the next record begins.
fn say(line: &str) -> io::Result<()> {
    let mut out = io::stdout().lock();
    writeln!(out, "{line}")?;
    out.flush()
}

fn acknowledged(anchor: Anchor) -> io::Result<()> {
    say(&format!(
        r#"{{"ack":{},"head":"{}"}}"#,
        anchor.seq, anchor.head
    ))
}

/// What a job of this program may use. Its disk is what the caller says.
fn budget(megabytes: &str) -> Result<Option<JobBudget>, Failure> {
    if megabytes == "-" {
        return Ok(None);
    }
    Ok(Some(JobBudget::new(JobBudgetDecl {
        cores: 1,
        mem_bytes: 1 << 30,
        wall_ns: 3_600_000_000_000,
        work: WorkUnits(1),
        poll_quota: u32::MAX,
        priority: 128,
        retries: RetryPolicy::new(1)?,
        scratch: ScratchQuota::new(0, megabytes.parse::<u64>()? << 20),
    })?))
}

fn fill(root: &Path, count: u64, megabytes: &str) -> Result<(), Failure> {
    let budget = budget(megabytes)?;
    let journal = if root.join("journal.provisional").exists() {
        Journal::open(root)?
    } else {
        Journal::create(root)?
    };
    let runtime = ForlRuntime::production()?;
    write_job(&runtime, budget, journal, async move |writer| {
        for _ in 0..count {
            let on = writer.head();
            let seq = on.seq + 1;
            let meta = metadata(seq).map_err(|_| StoreError::Invalid("metadata"))?;
            let anchor = writer.append(on, meta, &body(seq)).await?;
            acknowledged(anchor).map_err(|source| StoreError::Io {
                path: "standard output".into(),
                source,
            })?;
        }
        Ok(())
    })?;
    Ok(())
}

fn check(root: &Path) -> Result<(), Failure> {
    let mut journal = Journal::open(root)?;
    let head = journal.head();
    let index: MemIndex = journal.rebuild(head)?;
    let (mut held, mut sweeps) = (0, 0);
    for seq in 1..=head.seq {
        if index
            .get(seq)
            .is_some_and(|record| record.schema.as_str() == SWEEP_SCHEMA)
        {
            sweeps += 1;
            continue;
        }
        if let Some(bytes) = index.payload(seq, journal.blobs())? {
            if bytes != body(seq) {
                return Err(format!("record {seq} does not hold what was appended").into());
            }
            held += 1;
        }
    }
    let recovered: Vec<String> = index
        .recovered_tails()
        .map(|(seq, bytes)| format!(r#"{{"seq":{seq},"discarded_bytes":{bytes}}}"#))
        .collect();
    say(&format!(
        r#"{{"records":{held},"sweeps":{sweeps},"seq":{},"head":"{}","mmr_root":"{}","recovered":[{}]}}"#,
        head.seq,
        head.head,
        journal.mmr_root(),
        recovered.join(",")
    ))?;
    Ok(())
}

fn anchor(seq: &str, head: &str) -> Result<Anchor, Failure> {
    Ok(Anchor {
        seq: seq.parse()?,
        head: head.parse()?,
    })
}

fn run(words: &[&str]) -> Result<(), Failure> {
    match words {
        ["fill", root, count, megabytes] => fill(Path::new(root), count.parse()?, megabytes),
        ["rotate", root] => {
            let header = Journal::open(Path::new(root))?.rotate()?;
            Ok(say(&format!(
                r#"{{"segment":{},"first_seq":{},"prev_last":"{}"}}"#,
                header.segment, header.first_seq, header.prev_last
            ))?)
        }
        ["check", root] => check(Path::new(root)),
        ["heads", root] => {
            let mut journal = Journal::open(Path::new(root))?;
            let index: MemIndex = journal.rebuild(journal.head())?;
            for at in (1..=journal.head().seq).filter_map(|seq| index.get(seq)) {
                say(&format!(
                    r#"{{"seq":{},"head":"{}"}}"#,
                    at.anchor.seq, at.anchor.head
                ))?;
            }
            Ok(())
        }
        ["append", root, seq, head] => {
            let mut journal = Journal::open(Path::new(root))?;
            let on = anchor(seq, head)?;
            let seq = on.seq + 1;
            Ok(acknowledged(journal.append(on, metadata(seq)?, &body(seq))?)?)
        }
        ["sweep", root] => {
            let mut journal = Journal::open(Path::new(root))?;
            let Metadata { stamp, rights, .. } = metadata(journal.head().seq + 1)?;
            let found = journal.sweep_blobs(stamp, rights)?;
            Ok(say(&format!(
                r#"{{"files":{},"bytes":{},"unreferenced":{}}}"#,
                found.files,
                found.bytes,
                found.unreferenced.len()
            ))?)
        }
        ["backup", root, dest] => {
            let head = Journal::open(Path::new(root))?.backup_to(Path::new(dest))?;
            Ok(say(&format!(
                r#"{{"seq":{},"head":"{}"}}"#,
                head.seq, head.head
            ))?)
        }
        ["verify", root, seq, head] => Ok(Journal::verify_snapshot(
            Path::new(root),
            anchor(seq, head)?,
        )?),
        ["restore", source, dest, seq, head] => Ok(Journal::restore_verified(
            Path::new(source),
            anchor(seq, head)?,
            Path::new(dest),
        )?),
        _ => Err("usage: log_core fill|rotate|check|heads|append|sweep|backup|verify|restore ... (see the file's head)".into()),
    }
}

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let Err(failure) = run(&words) else {
        return ExitCode::SUCCESS;
    };
    eprintln!("log_core: {failure}");
    let refusal = failure
        .downcast_ref::<StoreError>()
        .and_then(|error| error.to_refusal().ok().flatten())
        .or_else(|| {
            let error = failure.downcast_ref::<WriteError>()?;
            error.to_refusal().ok().flatten()
        });
    let Some(refusal) = refusal else {
        return ExitCode::FAILURE;
    };
    let exit = refusal.exit().value();
    println!(
        r#"{{"refused":{},"key":"{}","class":"{}","exit":{exit},"owner":"{}","raised_by":"{}","fix":"{}","subcase":"{}","why":{}}}"#,
        refusal.code().value(),
        refusal.key(),
        refusal.class().key(),
        refusal.owner(),
        refusal.raised_by(),
        refusal.fix().key(),
        refusal.subcase().unwrap_or_default(),
        json::quoted(&failure.to_string())
    );
    ExitCode::from(exit)
}
