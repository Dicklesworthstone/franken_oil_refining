//! BD-049: the real registrations of `forecasts/wk0` in a journal. They come back from it as they went in, and a journal that
//! says anything else about one of them is refused when it is read. 902 covers most of that, so each case names its rule.

use forl_ingest::{ForecastLedger, IngestError, Standing, Wk0Files, Wk0Forecast};
use forl_src::{
    AxisStamp, Digest32, FORECAST_LEDGER_SCHEMA, ForecastEntry, JsonValue, QuadTemporalStamp,
    RightsLabel, SchemaId, SourceId, StoredForecast, TimeAxis, UtcInstant,
};
use forl_store::{Anchor, Body, Entry, Journal, Metadata};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

const WEEK0: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../forecasts/wk0");

fn load(path: &str) -> Vec<u8> {
    fs::read(Path::new(WEEK0).join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn json(bytes: &[u8]) -> JsonValue {
    JsonValue::parse(std::str::from_utf8(bytes).unwrap()).unwrap()
}

fn digest(value: &JsonValue, name: &str) -> String {
    let text = value.get(name).and_then(JsonValue::as_str).unwrap();
    text.strip_prefix("blake3:").unwrap().to_owned()
}

fn scratch(label: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let name = format!(
        "bd-049-{label}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    );
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::create_dir_all(&path).unwrap();
    path
}

fn now() -> UtcInstant {
    UtcInstant::parse("2026-12-30T23:00:00Z").unwrap()
}

/// The ids in the order in which the ledger has them.
fn ids() -> Vec<String> {
    let lines = String::from_utf8(load("ledger.jsonl")).unwrap();
    let id = |line: &str| digest(&json(line.as_bytes()), "id");
    lines.lines().map(id).collect()
}

#[derive(Clone)]
struct Real {
    body: String,
    envelope: String,
    tokens: Vec<(String, Vec<u8>)>,
    format: Digest32,
    rights: RightsLabel,
    recorded: UtcInstant,
}

impl Real {
    fn load(id: &str) -> Self {
        let text = |path: String| String::from_utf8(load(&path)).unwrap();
        let body = text(format!("registrations/{id}.json"));
        let resolution = json(body.as_bytes());
        let resolution = resolution.get("resolution").unwrap();
        let source = resolution.get("source_id").and_then(JsonValue::as_str);
        let token = |name: &str| {
            let bytes = load(&format!("receipts/{id}/{name}.tsr"));
            (name.to_owned(), bytes)
        };
        Self {
            envelope: text(format!("admissions/{id}.json")),
            tokens: vec![token("freetsa"), token("digicert")],
            format: Digest32::of_content(&load("format.json")),
            rights: rights(source.unwrap()),
            recorded: now(),
            body,
        }
    }

    /// Other words in the body, and an envelope that speaks of them. No token can be made for them, so nothing shows when it was
    /// there but its own word.
    fn say(&mut self, from: &str, to: &str) {
        assert_eq!(self.body.matches(from).count(), 1, "{from}");
        let old = self.id();
        self.body = self.body.replace(from, to);
        assert!(self.envelope.contains(&old));
        self.envelope = self.envelope.replace(&old, &self.id());
    }

    /// The id by the rule of `format.json`, without the crate.
    fn id(&self) -> String {
        let bytes = ["forl.forecast.commitment.v1", &self.body].concat();
        Digest32::of_content(bytes.as_bytes()).to_string()
    }
}

fn rights(source: &str) -> RightsLabel {
    RightsLabel {
        sources: BTreeSet::from([SourceId::parse(source).unwrap()]),
        ..RightsLabel::default()
    }
}

struct Kept {
    root: PathBuf,
    journal: Journal,
    ledger: ForecastLedger,
}

impl Kept {
    /// A journal with the ledger's format and all question sets, and with the first registrations.
    fn new(label: &str, first: &[String]) -> Self {
        let mut kept = Self::empty(label);
        kept.keep("format.json");
        for set in fs::read_dir(Path::new(WEEK0).join("question_sets")).unwrap() {
            let name = set.unwrap().file_name().into_string().unwrap();
            kept.keep(&format!("question_sets/{name}"));
        }
        for id in first {
            kept.register(&Real::load(id))
                .unwrap_or_else(|error| panic!("{id}: {error}"));
        }
        kept
    }

    fn empty(label: &str) -> Self {
        let root = scratch(label);
        let mut journal = Journal::create(&root).unwrap();
        let head = journal.head();
        let ledger = ForecastLedger::rebuild(&mut journal, head).unwrap();
        Self {
            root,
            journal,
            ledger,
        }
    }

    fn keep(&mut self, path: &str) {
        let (head, bytes) = (self.journal.head(), load(path));
        let kept = self
            .ledger
            .keep_document(&mut self.journal, head, &bytes, rights("SRC:EIA-03"), now())
            .unwrap();
        assert_eq!(kept, Digest32::of_content(&bytes));
    }

    fn register(&mut self, real: &Real) -> Result<(), IngestError> {
        self.register_at(self.journal.head(), real)
    }

    fn register_at(&mut self, head: Anchor, real: &Real) -> Result<(), IngestError> {
        let tokens = real.tokens.iter();
        let tokens: Vec<_> = tokens.map(|(n, t)| (n.as_str(), t.as_slice())).collect();
        let files = Wk0Files {
            body: real.body.as_bytes(),
            envelope: real.envelope.as_bytes(),
            tokens: &tokens,
            format: real.format,
        };
        let (rights, recorded) = (real.rights.clone(), real.recorded);
        self.ledger
            .register(&mut self.journal, head, files, rights, recorded)
            .map(|_| ())
    }

    /// The registration is refused, and neither the journal nor the ledger has changed.
    fn refuses(&mut self, real: &Real, code: u16, rule: &str) {
        let (head, before) = (self.journal.head(), self.ledger.clone());
        refused(self.register(real), code, rule);
        assert_eq!(self.journal.head(), head, "{rule}");
        assert_eq!(self.ledger, before, "{rule}");
    }

    fn rebuild(&mut self) -> Result<ForecastLedger, IngestError> {
        let head = self.journal.head();
        ForecastLedger::rebuild(&mut self.journal, head)
    }

    fn data(&mut self, seq: u64) -> (Metadata, Body) {
        let record = self.journal.read(seq).unwrap().unwrap();
        let Entry::Data { meta, body } = record.entry else {
            panic!("record {seq} is no data");
        };
        (meta, body)
    }
}

/// Who made the sixth registration, as its body says it.
const AUTHOR: &str = r#""id":"forl-wk0-seasonal-rw:v1""#;

fn refused<T>(result: Result<T, IngestError>, code: u16, rule: &str) {
    let Err(error) = result else {
        panic!("taken, and it should be refused: {rule}");
    };
    let refusal = error.to_refusal().unwrap().unwrap();
    let said = error.to_string();
    assert_eq!(refusal.code().value(), code, "{rule}: {said}");
    assert!(said.contains(rule), "{rule}: {said}");
}

#[test]
fn week_0_comes_back_from_the_journal_as_it_went_in() {
    let ids = ids();
    let mut kept = Kept::new("all", &ids);
    let documents = kept.journal.head().seq - ids.len() as u64;

    // A second migration writes nothing.
    let head = kept.journal.head();
    kept.keep("format.json");
    for id in &ids {
        kept.register(&Real::load(id)).unwrap();
    }
    assert_eq!(kept.journal.head(), head);

    // Whoever opens the journal, or a backup of it, finds the same forecasts.
    let copy = scratch("copy");
    assert_eq!(kept.journal.backup_to(&copy).unwrap(), head);
    // A journal has one writer, so this one is closed first.
    let Kept {
        root,
        journal,
        ledger,
    } = kept;
    drop(journal);
    let third = ledger.forecasts()[2].anchor;
    for root in [&root, &copy] {
        let mut journal = Journal::open(root).unwrap();
        assert_eq!(ForecastLedger::rebuild(&mut journal, head).unwrap(), ledger);
        // An earlier moment of the journal has the forecasts of that moment.
        let then = ForecastLedger::rebuild(&mut journal, third).unwrap();
        assert_eq!(then.forecasts(), &ledger.forecasts()[..3]);
    }
    assert_eq!(ledger.watermark(), head);
    assert_eq!(ledger.forecasts().len(), ids.len());
    let mut counted = 0;
    for (n, (id, forecast)) in ids.iter().zip(ledger.forecasts()).enumerate() {
        let real = Real::load(id);
        assert_eq!(forecast.anchor.seq, documents + n as u64 + 1);
        assert_eq!(forecast.id().0.to_string(), *id);
        assert_eq!(forecast.stored.body, real.body.as_bytes());
        assert_eq!(forecast.stored.envelope, real.envelope.as_bytes());
        for token in &forecast.stored.tokens {
            assert!(real.tokens.contains(token), "{id}");
        }
        assert_eq!(forecast.stored.tokens.len(), 2);
        assert_eq!(ledger.get(forecast.id()), Some(forecast));
        let theirs = json(real.envelope.as_bytes()).get("counted") == Some(&JsonValue::Bool(true));
        assert_eq!(forecast.counts(), theirs, "{id}");
        counted += u32::from(theirs);
    }
    assert!(counted >= 10, "{counted} count");
}

#[test]
fn a_registration_has_to_fit_what_is_there() {
    let ids = ids();
    let mut kept = Kept::new("fits", &ids[..5]);
    // The sixth is a forecast, with the fourth and the fifth as its baselines.
    let real = Real::load(&ids[5]);
    let changed = |change: &dyn Fn(&mut Real)| {
        let mut other = real.clone();
        change(&mut other);
        other
    };

    // Its files.
    let nobody = changed(&|r| r.format = Digest32::of_content(b"another format"));
    kept.refuses(&nobody, 506, "the ledger's format");
    let not_verified = "not the tokens that were verified";
    let tokens: [&dyn Fn(&mut Real); 5] = [
        &|r| r.tokens[0].1[100] ^= 1,
        &|r| drop(r.tokens.pop()),
        &|r| r.tokens.clear(),
        &|r| r.tokens[0].0 = "somebody".into(),
        &|r| {
            let twice = r.tokens[1].1.clone();
            r.tokens[0].1 = twice;
        },
    ];
    for change in tokens {
        kept.refuses(&changed(change), 902, not_verified);
    }
    let envelope = Real::load(&ids[6]).envelope;
    let others = changed(&|r| r.envelope.clone_from(&envelope));
    kept.refuses(&others, 902, "envelope is of another registration");

    // Its place.
    kept.refuses(&Real::load(&ids[6]), 902, "does not follow");
    let mut first = Kept::new("first", &[]);
    first.refuses(&real, 902, "does not follow");
    let (kind, there) = (r#""Persistence":"blake3:"#, &ids[4]);
    for beside in [&ids[3], &ids[1], &"0".repeat(64)] {
        let other = changed(&|r| r.say(&format!("{kind}{there}"), &format!("{kind}{beside}")));
        kept.refuses(&other, 902, "no baseline Persistence");
    }

    let end = r#""visibility":"Public"}"#;
    let replacing = |prior: &str| {
        let more = format!(r#""visibility":"Public","replaces":"blake3:{prior}"}}"#);
        changed(&|r| r.say(end, &more))
    };
    let foreign = "replaces no forecast of its author on this question";
    // One that is not there, the same author's on the question before, and somebody else's on this one.
    for prior in [&"0".repeat(64), &ids[2], &ids[4]] {
        kept.refuses(&replacing(prior), 902, foreign);
    }
    // The author's own on this question is replaced. So `say` alone makes no forecast that is refused.
    let mut corrected = Kept::new("corrected", &ids[..6]);
    let link = |id: &str| format!(r#""chain_prev":"blake3:{id}""#);
    let mut second = replacing(&ids[5]);
    second.say(&link(&ids[4]), &link(&ids[5]));
    let mut stranger = second.clone();
    stranger.say(AUTHOR, r#""id":"somebody-else:v1""#);
    corrected.refuses(&stranger, 902, foreign);
    // Nor is the author's forecast a baseline for anybody, though it names the kind of its own.
    let naive = |id: &str| format!(r#""SeasonalNaive":"blake3:{id}""#);
    let mut leaning = real.clone();
    leaning.say(&link(&ids[4]), &link(&ids[5]));
    leaning.say(&naive(&ids[3]), &naive(&ids[5]));
    corrected.refuses(&leaning, 902, "no baseline SeasonalNaive");
    corrected.register(&second).unwrap();
    let last = corrected.ledger.forecasts().last().unwrap();
    let prior = last.commitment().replaces.unwrap();
    assert_eq!(prior.0.to_string(), ids[5]);
    // It stands there, and it does not count: its tokens are over other bytes, whatever its envelope says.
    assert!(matches!(&last.standing, Standing::Admitted(known) if !known.counts()));

    // Its record.
    let early = changed(&|r| r.recorded = UtcInstant::parse("2026-11-30T10:00:00Z").unwrap());
    kept.refuses(&early, 902, "recorded before");
    let elsewhere = changed(&|r| r.rights = rights("SRC:EIA-01"));
    kept.refuses(&elsewhere, 902, "rights label");
    let before = kept.ledger.clone();
    let old = before.forecasts()[3].anchor;
    refused(kept.register_at(old, &real), 502, "");
    assert_eq!(kept.ledger, before);

    // As it is, it fits. With other files it is not the one that is there.
    kept.register(&real).unwrap();
    let again = changed(&|r| r.envelope.push('\n'));
    kept.refuses(&again, 902, "registered with other files");

    // Without its questions nobody can say what it answers.
    let mut bare = Kept::empty("bare");
    bare.keep("format.json");
    bare.refuses(&Real::load(&ids[0]), 506, "the question set");
}

/// The Python ledger keeps a late one in its chain, and the next one names it. So the journal keeps it too, and it never counts.
#[test]
fn a_late_or_hidden_forecast_keeps_its_place_and_does_not_count() {
    let ids = ids();
    let mut kept = Kept::new("hidden", &ids[..5]);
    // Nobody can look this one up, because its commit is not public. Its two tokens are as good as before.
    let mut hidden = Real::load(&ids[5]);
    let commit = json(hidden.envelope.as_bytes());
    let commit = commit.get("commit_hash").and_then(JsonValue::as_str);
    let commit = format!("\"commit_hash\":\"{}\"", commit.unwrap());
    assert_eq!(hidden.envelope.matches(&commit).count(), 1);
    hidden.envelope = hidden.envelope.replace(&commit, "\"commit_hash\":null");
    kept.register(&hidden).unwrap();
    for honest in &ids[6..8] {
        kept.register(&Real::load(honest)).unwrap();
    }

    // The ninth is a forecast. This one was made after the time that it is about.
    let mut late = Real::load(&ids[8]);
    let made = json(late.body.as_bytes());
    let made = made.get("recorded").and_then(JsonValue::as_str).unwrap();
    let made = format!("\"recorded\":\"{made}\"");
    late.say(&made, "\"recorded\":\"2027-11-30T10:00:00Z\"");
    late.recorded = UtcInstant::parse("2027-12-30T00:00:00Z").unwrap();
    kept.register(&late).unwrap();
    let mut next = Real::load(&ids[9]);
    kept.refuses(&next, 902, "does not follow");
    next.say(&ids[8], &late.id());
    kept.register(&next).unwrap();

    assert_eq!(kept.rebuild().unwrap(), kept.ledger);
    let [.., hidden, honest, _, late, _] = kept.ledger.forecasts() else {
        panic!("ten forecasts");
    };
    let Standing::Refused { why, proven, .. } = &late.standing else {
        panic!("admitted");
    };
    assert_eq!(why.refusal().unwrap().code().value(), 510);
    assert!(*proven > late.commitment().release_due && !late.counts());
    let Standing::Admitted(known) = &hidden.standing else {
        panic!("refused");
    };
    assert!(known.counts() && !hidden.counts());
    assert!(honest.counts());
    assert_eq!(kept.ledger.forecasts().len(), 10);
}

type Forge = fn(&mut Metadata, &mut StoredForecast);

fn dated(meta: &mut Metadata, valid: (i64, i64), available: i64, recorded: UtcInstant) {
    let AxisStamp::Utc(when) = &meta.stamp else {
        panic!("not on the public axis");
    };
    let valid = (
        UtcInstant(when.valid().0.0 + valid.0),
        UtcInstant(when.valid().1.0 + valid.1),
    );
    let available = UtcInstant(when.available().0 + available);
    let stamp = QuadTemporalStamp::new(TimeAxis::Utc, valid, None, available, recorded, None);
    meta.stamp = AxisStamp::Utc(stamp.unwrap());
}

/// Whoever writes past the ledger gets no forecast into it.
#[test]
fn a_forged_record_is_refused_when_the_journal_is_read() {
    let ids = ids();
    let mut honest = Kept::new("honest", &ids[..1]);
    let before = honest.ledger.forecasts()[0].anchor.seq - 1;
    let (meta, body) = honest.data(before + 1);
    let Body::Cas(blob) = body else {
        panic!("a registration with its tokens is larger than a record");
    };
    let bytes = honest.journal.blobs().read(blob).unwrap();
    let ForecastEntry::Registration(stored) = ForecastEntry::decode(&bytes).unwrap() else {
        panic!("a document");
    };
    let typed = Wk0Forecast::read(&stored.body).unwrap();
    assert_eq!(stored.typed, typed.commitment.id().0);

    let otherwise = "dates this forecast otherwise";
    let cases: [(u16, &str, Forge); 12] = [
        (902, "corrects another", |m, _| m.corrects = Some(1)),
        (902, otherwise, |m, _| dated(m, (-1, 0), 0, now())),
        (902, otherwise, |m, _| dated(m, (0, 1), 0, now())),
        (902, otherwise, |m, _| dated(m, (0, 0), -1, now())),
        (902, "recorded before", |m, _| {
            dated(m, (0, 0), 0, UtcInstant(0));
        }),
        (902, "rights label", |m, _| {
            m.rights = RightsLabel::default();
        }),
        (902, "read by forl.forecast.v1@2", |_, s| {
            s.reader = "forl.forecast.v1@2".into();
        }),
        (505, "", |_, s| s.typed = Digest32::of_content(b"typed")),
        (902, "", |_, s| s.body.truncate(s.body.len() - 1)),
        (902, "not the tokens", |_, s| drop(s.tokens.pop())),
        (902, "InvalidValue in forl.forecast.ledger.v1", |_, s| {
            s.tokens.reverse();
        }),
        (902, "dates a token otherwise", |_, s| {
            let envelope = String::from_utf8(s.envelope.clone()).unwrap();
            let sooner =
                envelope.replace("\"gen_time\":\"2026-11-30T", "\"gen_time\":\"2026-11-29T");
            assert_ne!(sooner, envelope);
            s.envelope = sooner.into_bytes();
        }),
    ];
    for (code, rule, forge) in cases {
        let mut kept = Kept::new("forged", &[]);
        let (mut meta, mut stored) = (meta.clone(), stored.clone());
        forge(&mut meta, &mut stored);
        let (head, entry) = (kept.journal.head(), ForecastEntry::Registration(stored));
        assert_eq!(head.seq, before);
        kept.journal.append(head, meta, &entry.encode()).unwrap();
        refused(kept.rebuild(), code, rule);
        // The ledger that was there before stays usable up to its own end, and refuses to go on.
        assert_eq!(kept.ledger.watermark(), head);
        refused(kept.register(&Real::load(&ids[0])), code, rule);
    }

    // The same record once more, a later version of the format, and somebody else's record.
    let head = honest.journal.head();
    honest.journal.append(head, meta.clone(), &bytes).unwrap();
    refused(honest.rebuild(), 902, "does not follow");
    let mut kept = Kept::new("versions", &ids[..1]);
    let mut other = meta;
    other.schema = SchemaId::parse("forl.somebody.else.v1").unwrap();
    let head = kept.journal.head();
    let head = kept
        .journal
        .append(head, other.clone(), b"not ours")
        .unwrap();
    let read = kept.rebuild().unwrap();
    assert_eq!(read.forecasts(), kept.ledger.forecasts());
    assert_eq!(read.watermark(), head);
    // A writer that has not seen that record is told so, even if there is nothing to write.
    let seen = kept.ledger.watermark();
    refused(kept.register_at(seen, &Real::load(&ids[0])), 502, "");
    other.schema = SchemaId::parse(&FORECAST_LEDGER_SCHEMA.replace(".v1", ".v2")).unwrap();
    kept.journal.append(head, other, &bytes).unwrap();
    refused(kept.rebuild(), 902, "an entry of forl.forecast.ledger.v2");
}

/// The bytes of a registration and its tokens lie in one blob. Damaged or gone, it is not read as if nothing had happened.
#[test]
fn a_damaged_or_missing_blob_is_refused() {
    let mut kept = Kept::new("damage", &ids()[..2]);
    let first = kept.ledger.forecasts()[0].anchor;
    let (_, body) = kept.data(first.seq);
    let Body::Cas(blob) = body else {
        panic!("a registration with its tokens is larger than a record");
    };
    let path = kept.root.join("cas").join(blob.digest.to_string());
    let held = kept.root.join("held");
    fs::rename(&path, &held).unwrap();
    refused(kept.rebuild(), 506, "");
    let honest = fs::read(&held).unwrap();
    for at in [0, honest.len() / 2, honest.len() - 1] {
        let mut bytes = honest.clone();
        bytes[at] ^= 1;
        fs::write(&path, bytes).unwrap();
        refused(kept.rebuild(), 505, "");
    }
    fs::write(&path, &honest[..honest.len() - 1]).unwrap();
    refused(kept.rebuild(), 505, "");
    fs::write(&path, honest).unwrap();
    assert_eq!(kept.rebuild().unwrap(), kept.ledger);
}
