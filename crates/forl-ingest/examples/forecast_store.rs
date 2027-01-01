//! Move the registered forecasts of `forecasts/wk0` into a journal, list them, and take some out again (BD-049).
//!
//! ```text
//! forecast_store migrate FORECASTS STORE   write what STORE does not have yet, in the order of the ledger
//! forecast_store list STORE                a line for each forecast: number, id, series, proven, lead, policy, counts;
//!                                          one that was refused has the code of its refusal for a lead
//! forecast_store take STORE FOLDER ID...   the body of each, what the verifiers found, and its tokens, as they were stamped,
//!                                          in FOLDER/ID; FOLDER is new
//! ```
//!
//! STORE is a journal's directory; `migrate` creates it. One program at a time can open it. `proven` is in nanoseconds since 1970. `list` and `take` read the
//! whole journal first, so they answer for nothing that is damaged. Exit: 0 done; 1 refused, with the reason on stderr.
//! `scripts/e2e/bd_049_forecast_store.sh` lets `openssl ts` check the tokens that `take` writes.

use forl_claim::{ForecastRegistrationId, QuestionRef, ResolutionRule};
use forl_ingest::{ForecastLedger, IngestError, Standing, Wk0Files, Wk0Forecast};
use forl_src::{JsonValue, RightsLabel, SourceCatalog, SourceId, UtcInstant};
use forl_store::{Journal, installed_phase};
use std::error::Error;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

type Outcome<T> = Result<T, Box<dyn Error>>;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match args[..] {
        ["migrate", forecasts, store] => migrate(Path::new(forecasts), Path::new(store)),
        ["list", store] => list(Path::new(store)),
        ["take", store, folder, ref ids @ ..] => take(Path::new(store), Path::new(folder), ids),
        _ => Err("migrate FORECASTS STORE | list STORE | take STORE FOLDER ID...".into()),
    };
    match done {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            let refusal = error.downcast_ref::<IngestError>();
            let refusal = refusal.and_then(|error| error.to_refusal().ok().flatten());
            let code = refusal.map_or(String::new(), |r| format!("{} ", r.code().value()));
            eprintln!("{code}{error}");
            ExitCode::FAILURE
        }
    }
}

fn migrate(from: &Path, store: &Path) -> Outcome<String> {
    let read = |path: String| fs::read(from.join(&path)).map_err(|e| format!("{path}: {e}"));
    let registries = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../registries");
    let catalogue = SourceCatalog::load(&registries, installed_phase(&registries)?)?;
    let label = |source: &SourceId| -> Outcome<RightsLabel> {
        let rights = catalogue.row(source)?.rights();
        Ok(rights.ok_or("the catalogue states no rights")?.label())
    };
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let now = UtcInstant(i64::try_from(now)?);

    let mut journal = if store.exists() {
        Journal::open(store)?
    } else {
        fs::create_dir(store)?;
        Journal::create(store)?
    };
    let mut ledger = open(&mut journal)?;
    let before = ledger.forecasts().len();
    // FORL wrote the format and the questions itself, so no source has a say in them.
    let own = RightsLabel::default;
    let (head, bytes) = (journal.head(), read("format.json".into())?);
    let format = ledger.keep_document(&mut journal, head, &bytes, own(), now)?;
    for line in String::from_utf8(read("ledger.jsonl".into())?)?.lines() {
        let line = JsonValue::parse(line).map_err(|error| format!("ledger.jsonl: {error:?}"))?;
        let id = line.get("id").and_then(JsonValue::as_str);
        let id = id.and_then(|id| id.strip_prefix("blake3:"));
        let id = id.ok_or("ledger.jsonl: a line without an id")?;
        let body = read(format!("registrations/{id}.json"))?;
        let said = Wk0Forecast::read(&body)?.commitment;
        let (QuestionRef::Public { frozen, .. }, ResolutionRule::Release { source, .. }) =
            (&said.question, &said.resolution)
        else {
            return Err("a forecast that is not about the public world".into());
        };
        let questions = read(format!("question_sets/{frozen}.json"))?;
        let head = journal.head();
        ledger.keep_document(&mut journal, head, &questions, own(), now)?;

        let mut tokens = Vec::new();
        for file in fs::read_dir(from.join("receipts").join(id))? {
            let path = file?.path();
            if path.extension().is_some_and(|end| end == "tsr") {
                let name = path.file_stem().and_then(|name| name.to_str());
                let name = name.ok_or("a token without a name")?.to_owned();
                tokens.push((name, fs::read(&path)?));
            }
        }
        let tokens: Vec<_> = tokens
            .iter()
            .map(|(name, token)| (name.as_str(), token.as_slice()))
            .collect();
        let envelope = read(format!("admissions/{id}.json"))?;
        let files = Wk0Files {
            body: &body,
            envelope: &envelope,
            tokens: &tokens,
            format,
        };
        let head = journal.head();
        ledger.register(&mut journal, head, files, label(source)?, now)?;
    }
    let all = ledger.forecasts().len();
    Ok(format!("{} written, {before} were there\n", all - before))
}

fn open(journal: &mut Journal) -> Result<ForecastLedger, IngestError> {
    let head = journal.head();
    ForecastLedger::rebuild(journal, head)
}

fn list(store: &Path) -> Outcome<String> {
    let mut out = String::new();
    for kept in open(&mut Journal::open(store)?)?.forecasts() {
        let (lead, policy) = match &kept.standing {
            Standing::Admitted(known) => (
                format!("{:?}", known.lead()),
                format!("{:?}", known.policy()),
            ),
            Standing::Refused { why, .. } => {
                (why.refusal()?.code().value().to_string(), "-".into())
            }
        };
        writeln!(
            out,
            "{}\t{}\t{}\t{}\t{lead}\t{policy}\t{}",
            kept.anchor.seq,
            kept.id().0,
            kept.commitment().observable.series,
            kept.proven().0,
            kept.counts()
        )?;
    }
    Ok(out)
}

fn take(store: &Path, into: &Path, ids: &[&str]) -> Outcome<String> {
    let ledger = open(&mut Journal::open(store)?)?;
    fs::create_dir(into)?;
    for id in ids {
        let id = ForecastRegistrationId(id.parse()?);
        let kept = ledger.get(id).ok_or("no such forecast")?;
        let folder = into.join(id.0.to_string());
        fs::create_dir(&folder)?;
        fs::write(folder.join("body.json"), &kept.stored.body)?;
        fs::write(folder.join("envelope.json"), &kept.stored.envelope)?;
        for (authority, token) in &kept.stored.tokens {
            // The name comes out of the journal and becomes a file's.
            if !authority.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
                return Err(format!("{authority:?} is no name for a file").into());
            }
            fs::write(folder.join(format!("{authority}.tsr")), token)?;
        }
    }
    Ok(String::new())
}
