//! BD-049: the real registrations in `forecasts/wk0`, read into the typed record and admitted. Each has to come out as the
//! Python ledger admitted it. The changed ones are made from a real one.

use forl_claim::{
    Admission, BaselineId, ForecastRegistration, ForecastRegistrationId, LeadClass, NotVerified,
    PredictiveDist, TimeReceipt, TimestampPolicy,
};
use forl_ingest::{IngestError, Wk0Admission, Wk0Files, Wk0Forecast, frozen_cutoff};
use forl_src::{Digest32, JsonValue, UtcInstant};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const GASOLINE: &str = "02eb491b78a7843b46e7fdc149dbdf33cd69c9a9bf9b31af455e44d467719005";

fn ledger() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../forecasts/wk0")
}

fn load(path: &str) -> Vec<u8> {
    fs::read(ledger().join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn text(path: &str) -> String {
    String::from_utf8(load(path)).unwrap()
}

/// The files that show when a registration was there. The changed ones are made from real ones.
#[derive(Clone)]
struct Files {
    format: String,
    body: String,
    envelope: String,
    tokens: [(&'static str, Vec<u8>); 2],
}

impl Files {
    fn load(id: &str) -> Self {
        let token = |name| (name, load(&format!("receipts/{id}/{name}.tsr")));
        Self {
            format: text("format.json"),
            body: text(&format!("registrations/{id}.json")),
            envelope: text(&format!("admissions/{id}.json")),
            tokens: [token("digicert"), token("freetsa")],
        }
    }

    fn read(&self) -> Result<Wk0Admission, IngestError> {
        let tokens = [0, 1].map(|n| (self.tokens[n].0, self.tokens[n].1.as_slice()));
        let files = Wk0Files {
            body: self.body.as_bytes(),
            envelope: self.envelope.as_bytes(),
            tokens: &tokens,
            format: Digest32::of_content(self.format.as_bytes()),
        };
        Wk0Admission::read(self.format.as_bytes(), files)
    }

    /// The same files with one text changed where it stands first.
    fn envelope(&self, from: &str, to: &str) -> Self {
        assert!(self.envelope.contains(from), "{from}");
        let mut other = self.clone();
        other.envelope = self.envelope.replacen(from, to, 1);
        other
    }
}

fn questions(set: Digest32) -> Vec<u8> {
    load(&format!("question_sets/{set}.json"))
}

fn json(text: &str) -> JsonValue {
    JsonValue::parse(text).unwrap()
}

fn field<'a>(value: &'a JsonValue, name: &str) -> &'a str {
    value.get(name).and_then(JsonValue::as_str).unwrap()
}

fn code(error: &IngestError) -> (u16, Option<String>) {
    let refusal = error.to_refusal().unwrap().unwrap();
    (refusal.code().value(), refusal.subcase().map(str::to_owned))
}

fn read(body: &str) -> Result<Wk0Forecast, (u16, Option<String>)> {
    Wk0Forecast::read(body.as_bytes()).map_err(|error| code(&error))
}

fn set_of(forecast: &Wk0Forecast) -> Digest32 {
    match &forecast.commitment.question {
        forl_claim::QuestionRef::Public { frozen, .. } => *frozen,
        forl_claim::QuestionRef::Slot(slot) => panic!("a slot: {slot}"),
    }
}

/// One change of a real document. What is changed has to be there exactly once.
fn change(document: &str, from: &str, to: &str) -> String {
    assert_eq!(document.matches(from).count(), 1, "{from}");
    document.replace(from, to)
}

/// `2026-11-30T10:25:57Z` or with a fraction, by a reader that shares nothing with the crate's.
fn seconds(text: &str) -> f64 {
    let (day, clock) = text.trim_end_matches('Z').split_once('T').unwrap();
    let day: days::Day = day.parse().unwrap();
    let mut parts = clock.split(':').map(|part| part.parse::<f64>().unwrap());
    let mut next = || parts.next().unwrap();
    day.0 * 86_400.0 + next() * 3_600.0 + next() * 60.0 + next()
}

mod days {
    /// Days since 1 January 1970, counted one year and one month after the other.
    pub struct Day(pub f64);

    impl std::str::FromStr for Day {
        type Err = std::num::ParseIntError;

        fn from_str(text: &str) -> Result<Self, Self::Err> {
            let mut parts = text.split('-').map(str::parse::<u32>);
            let mut next = || parts.next().expect("year, month and day");
            let (year, month, day) = (next()?, next()?, next()?);
            let leap =
                |y: u32| y.is_multiple_of(4) && (!y.is_multiple_of(100) || y.is_multiple_of(400));
            let years: u32 = (1970..year).map(|y| 365 + u32::from(leap(y))).sum();
            let lengths = [
                31,
                28 + u32::from(leap(year)),
                31,
                30,
                31,
                30,
                31,
                31,
                30,
                31,
                30,
            ];
            let months: u32 = lengths.iter().take(month as usize - 1).sum();
            Ok(Self(f64::from(years + months + day - 1)))
        }
    }
}

#[test]
fn every_real_registration_is_admitted_as_the_ledger_admitted_it() {
    let genesis = json(&text("format.json"));
    let mut before: Digest32 = field(&genesis, "genesis")
        .strip_prefix("blake3:")
        .unwrap()
        .parse()
        .unwrap();
    let mut all: BTreeMap<ForecastRegistrationId, Wk0Forecast> = BTreeMap::new();
    let mut counted = 0;
    for line in text("ledger.jsonl").lines() {
        let entry = json(line);
        let hex = field(&entry, "id").strip_prefix("blake3:").unwrap();
        let bytes = load(&format!("registrations/{hex}.json"));
        let forecast = Wk0Forecast::read(&bytes).unwrap_or_else(|error| panic!("{hex}: {error}"));
        assert_eq!(forecast.id.0.to_string(), hex);
        // Each names the one before it, from the first to the last.
        assert_eq!(forecast.commitment.chain_prev, before, "{hex}");
        before = forecast.id.0;

        let files = Files::load(hex);
        let Wk0Admission {
            receipts,
            published,
        } = files
            .read()
            .unwrap_or_else(|error| panic!("{hex}: {error}"));
        assert!(receipts.iter().all(|receipt| receipt.verified.is_ok()));
        let envelope = json(&files.envelope);
        let known = Admission {
            cutoff: frozen_cutoff(&questions(set_of(&forecast)), &forecast.commitment).unwrap(),
            first_available: forecast.first_available,
            published,
        };
        let commitment = forecast.commitment.clone();
        let done = ForecastRegistration::admit_projected(forecast.id, commitment, receipts, &known)
            .unwrap_or_else(|error| panic!("{hex}: {error}"));
        let lead = match done.lead() {
            LeadClass::Forecast => "Forecast",
            LeadClass::Nowcast => "Nowcast",
        };
        assert_eq!(lead, field(&envelope, "lead"), "{hex}");
        let policy = format!("{:?}", done.policy());
        assert_eq!(policy, field(&envelope, "timestamp_policy"), "{hex}");
        let same = |ours: UtcInstant, theirs: &str| {
            (ours.0 as f64 / 1e9 - seconds(field(&envelope, theirs))).abs() < 1e-5
        };
        assert!(same(done.proven(), "proven_commit_time"), "{hex}");
        assert!(same(known.cutoff, "cutoff"), "{hex}");
        let theirs = envelope.get("counted") == Some(&JsonValue::Bool(true));
        assert_eq!(done.counts(), theirs, "{hex}");
        counted += u32::from(done.counts());
        all.insert(forecast.id, forecast);
    }
    let files = fs::read_dir(ledger().join("registrations"))
        .unwrap()
        .count();
    assert_eq!(all.len(), files);
    assert!(
        counted >= 10,
        "G-M0-FORECAST wants ten, and {counted} count"
    );

    // A baseline beside a forecast is a registration of its own, about the same thing.
    let mut with_baselines = 0;
    for forecast in all.values() {
        for (kind, id) in &forecast.commitment.beside {
            let beside = &all[id].commitment;
            assert_eq!(beside.baseline, *kind);
            assert_eq!(beside.observable, forecast.commitment.observable);
            assert_eq!(beside.horizon, forecast.commitment.horizon);
            assert_eq!(beside.contract, forecast.commitment.contract);
        }
        with_baselines += u32::from(!forecast.commitment.beside.is_empty());
    }
    assert!(with_baselines >= 10, "{with_baselines} have baselines");
}

/// What one real body says, read by eye.
#[test]
fn the_typed_record_says_what_the_bytes_say() {
    let forecast = read(&text(&format!("registrations/{GASOLINE}.json"))).unwrap();
    let said = &forecast.commitment;
    assert_eq!(said.observable.series, "PET.WGTSTP21.W");
    assert_eq!(said.observable.unit, "thousand barrels");
    let PredictiveDist::Quantiles(values) = &said.dist else {
        panic!("{:?}", said.dist);
    };
    assert_eq!(values.len(), 19);
    let number = |text| forl_claim::Decimal::parse(text).unwrap();
    assert_eq!((values[0], values[9]), (number("46470"), number("50288")));
    let utc = |text| UtcInstant::parse(text).unwrap();
    let week = (utc("2026-12-05T05:00:00Z"), utc("2026-12-12T05:00:00Z"));
    assert_eq!(said.horizon, week);
    assert_eq!(said.release_due, utc("2026-12-16T15:30:00Z"));
    let second = utc("2026-11-30T10:24:56Z").0;
    assert_eq!(said.recorded, UtcInstant(second + 220_921_000));
    assert_eq!(said.baseline, BaselineId::SeasonalNaive);
    assert_eq!(said.beside.len(), 2);
    assert_eq!(forecast.first_available, None);
}

/// Every field at every depth, also those that no rule looks at. Only what a segment says of the model may be missing, and one of two baselines.
#[test]
fn a_registration_without_one_of_its_fields_is_refused() {
    fn fields(value: &JsonValue, at: &str, found: &mut Vec<String>) {
        if let JsonValue::Object(members) = value {
            for (name, value) in members {
                let path = format!("{at}/{name}");
                fields(value, &path, found);
                found.push(path);
            }
        }
    }
    fn without(value: &JsonValue, at: &str, path: &str) -> JsonValue {
        let JsonValue::Object(members) = value else {
            return value.clone();
        };
        let kept = members.iter().filter_map(|(name, value)| {
            let here = format!("{at}/{name}");
            (here != path).then(|| (name.clone(), without(value, &here, path)))
        });
        JsonValue::Object(kept.collect())
    }
    let body = json(&text(&format!("registrations/{GASOLINE}.json")));
    let mut all = Vec::new();
    fields(&body, "", &mut all);
    let count = all.len();
    all.retain(|path| read(&without(&body, "", path).render()).is_ok());
    let (told, spare): (Vec<_>, Vec<_>) =
        all.iter().partition(|path| path.starts_with("/segment/"));
    let baselines = [
        "/baseline/primary",
        "/baseline/registrations/Persistence",
        "/baseline/registrations/SeasonalNaive",
    ];
    assert_eq!(spare, baselines, "of {count}");
    for needed in ["family", "question", "questions"] {
        assert!(!told.contains(&&format!("/segment/{needed}")), "{needed}");
    }
}

#[test]
fn a_changed_body_is_refused_or_is_another_registration() {
    let body = text(&format!("registrations/{GASOLINE}.json"));
    let schema = Err((902, None));
    let malformed = Err((213, Some("predictive_representation_malformed".to_owned())));
    let no_contract = Err((213, Some("scoring_contract_missing".to_owned())));
    let known = |body: &str| read(body).map(|_| ());

    // What nobody may say about their own forecast, and what no reader knows.
    let end = r#""visibility":"Public"}"#;
    for claim in [
        r#""timestamp_policy":"TwoIndependentTsa""#,
        r#""lead":"Forecast""#,
        r#""counted":true"#,
        r#""note":"""#,
    ] {
        let more = format!(r#""visibility":"Public",{claim}}}"#);
        assert_eq!(known(&change(&body, end, &more)), schema, "{claim}");
    }
    let cases = [
        (
            r#""calibration":"uncalibrated""#,
            r#""calibration":"calibrated""#,
        ),
        (r#""axis":"Utc""#, r#""axis":"Sim""#),
        (
            r#""schema":"forl.forecast.v1""#,
            r#""schema":"forl.forecast.v2""#,
        ),
        (r#""imprint_alg":"sha256""#, r#""imprint_alg":"sha1""#),
        (r#"{"kind":"Unconditional"}"#, r#"{"kind":"OwnPolicy"}"#),
        (r#"{"kind":"FirstRelease"}"#, r#"{"kind":"Kindest"}"#),
        (
            r#"{"kind":"FirstRelease"}"#,
            r#"{"at":"x","kind":"FirstRelease"}"#,
        ),
        (
            r#"{"kind":"FirstRelease"}"#,
            r#"{"at":"soon","kind":"VintageAt"}"#,
        ),
        (r#""kind":"ModelVersion""#, r#""kind":"Person""#),
        (r#""name":"CRPS""#, r#""name":"Brier""#),
        (r#""support":"[0, inf)""#, r#""support":"(0, inf)""#),
        (r#""weights":"uniform""#, r#""weights":"mine""#),
        ("2026-12-16T15:30:00Z", "2026-12-16 15:30"),
        ("2026-11-30T10:24:56.220921Z", "2026-11-30T10:24:56.Z"),
        ("as point masses at q05 and q95", "as I like"),
        (r#""visibility":"Public""#, r#""visibility":"Secret""#),
    ];
    for (from, to) in cases {
        assert_eq!(known(&change(&body, from, to)), schema, "{to}");
    }
    assert_eq!(known(&body[..body.len() - 1]), schema);
    assert_eq!(known("[]"), schema);

    // Either it is a baseline or it names those beside it.
    let naive = "c39bd72bbb7566d98bbd0e82a842124e9892738553e03a726c0306ddba50588f";
    let naive = text(&format!("registrations/{naive}.json"));
    assert_eq!(known(&naive), Ok(()));
    let (primary, role) = (r#""primary":"SeasonalNaive""#, r#""role":"companion""#);
    for changed in [
        change(&naive, &format!(",{role}"), ""),
        change(&naive, role, r#""role":"judge""#),
        change(&body, primary, &format!("{primary},{role}")),
    ] {
        assert_eq!(known(&changed), schema);
    }

    // Without its contract, or without a part of it, a forecast cannot be scored.
    let without = |name: &str| {
        let JsonValue::Object(mut members) = json(&body) else {
            panic!("no object");
        };
        for (field, value) in &mut members {
            if let (true, JsonValue::Object(inner)) = (field == "contract", value) {
                inner.retain(|(field, _)| field != name);
            }
        }
        members.retain(|(field, _)| field != name);
        JsonValue::Object(members).render()
    };
    for part in ["contract", "grid", "tails", "support", "score_version"] {
        assert_eq!(known(&without(part)), no_contract, "{part}");
    }
    assert_eq!(known(&without("dist")), schema);

    for (from, to) in [
        (r#""46470""#, "46470"),
        (r#""46470""#, r#""4.647E4""#),
        (r#""46470""#, r#""many""#),
    ] {
        assert_eq!(known(&change(&body, from, to)), malformed, "{to}");
    }
    let levels = r#""levels":["0.05","0.10""#;
    let other = r#""levels":["0.05","0.11""#;
    assert_eq!(known(&change(&body, levels, other)), malformed);

    // A change that can be read has another id, and the old time stamps are not its own.
    let mut files = Files::load(GASOLINE);
    files.body = change(&body, r#""46470""#, r#""46471""#);
    assert_ne!(read(&files.body).unwrap().id.0.to_string(), GASOLINE);
    let error = files.read().unwrap_err();
    assert_eq!(code(&error), (902, None));

    // The values cross. The body can still be read, and admission refuses it.
    let crossing = read(&change(&body, r#""46470""#, r#""47370""#)).unwrap();
    let known = Admission {
        cutoff: crossing.commitment.release_due,
        first_available: None,
        published: true,
    };
    let result = ForecastRegistration::admit(crossing.commitment, Vec::new(), &known);
    assert_eq!(
        Err(code(&IngestError::Claim(result.unwrap_err()))),
        malformed.map(|()| 0)
    );
}

#[test]
fn a_forecast_answers_the_question_that_was_frozen() {
    let body = text(&format!("registrations/{GASOLINE}.json"));
    let forecast = read(&body).unwrap();
    let set = questions(set_of(&forecast));
    let cutoff = frozen_cutoff(&set, &forecast.commitment).unwrap();
    assert_eq!(cutoff, forecast.commitment.release_due);

    let refuses = |questions: &[u8], forecast: &Wk0Forecast| {
        let error = frozen_cutoff(questions, &forecast.commitment).unwrap_err();
        assert_eq!(code(&error), (902, None));
    };
    // One byte more is another set.
    refuses(&[set.as_slice(), b" "].concat(), &forecast);
    for (from, to) in [
        ("PET.WGTSTP21.W", "PET.WGTSTP31.W"),
        (
            r#""propkey":"gasoline_stocks_kbbl""#,
            r#""propkey":"stocks""#,
        ),
        ("PADD 2, end of one report week", "PADD 2"),
        (r#""unit":"thousand barrels""#, r#""unit":"barrels""#),
        ("2026-12-12T05:00:00Z", "2026-12-13T05:00:00Z"),
        ("2026-12-05T05:00:00Z", "2026-12-04T05:00:00Z"),
        ("F2-PADD2-gasoline-stocks-2026-12-11", "F2-PADD9"),
    ] {
        refuses(&set, &read(&change(&body, from, to)).unwrap());
    }
    // A later cutoff than that of the question is refused at admission.
    let later = change(&body, "2026-12-16T15:30:00Z", "2026-12-23T15:30:00Z");
    let later = read(&later).unwrap();
    let known = Admission {
        cutoff: frozen_cutoff(&set, &later.commitment).unwrap(),
        first_available: None,
        published: true,
    };
    let result = ForecastRegistration::admit(later.commitment, Vec::new(), &known);
    let late = code(&IngestError::Claim(result.unwrap_err()));
    assert_eq!(late, (510, Some("registration".to_owned())));
}

#[test]
fn a_token_counts_only_if_every_verifier_accepts_it() {
    let honest = Files::load(GASOLINE);
    let forecast = read(&honest.body).unwrap();
    // The first receipt is DigiCert's, the second FreeTSA's.
    let receipts = honest.read().unwrap().receipts;
    let by_whom = receipts[0].verified.as_ref().unwrap();
    for name in ["tsp_verify.py", "OpenSSL", "forl-ingest rfc3161 1"] {
        assert!(by_whom.contains(name), "{by_whom}");
    }

    let policy = |receipts: Vec<TimeReceipt>| {
        let known = Admission {
            cutoff: forecast.commitment.release_due,
            first_available: None,
            published: true,
        };
        let (id, commitment) = (forecast.id, forecast.commitment.clone());
        let done = ForecastRegistration::admit_projected(id, commitment, receipts, &known);
        done.unwrap().policy()
    };
    let first = |files: &Files| {
        let changed = files.read().unwrap().receipts;
        assert_eq!(changed[1], receipts[1]);
        let verdict = changed[0].verified.clone();
        assert_eq!(policy(changed), TimestampPolicy::SingleTsaPlusGit);
        verdict.unwrap_err()
    };
    let root = "59df317bfa9f4f0ab7ca514d7772296aa2c765b87664d08b96e57399e364729c";
    let nobody = "0".repeat(64);
    let elsewhere = honest.envelope(root, &nobody);
    assert_eq!(first(&elsewhere), NotVerified::CertificateUnknown);

    // Whoever says no, the one that says yes is not believed.
    let disagree = NotVerified::PortReferenceDisagree;
    let line = |name: &str, value: bool| {
        // The ledger writes its envelopes with or without a space after the colon.
        let spaced = format!("\"{name}\": {value}");
        if honest.envelope.contains(&spaced) {
            spaced
        } else {
            format!("\"{name}\":{value}")
        }
    };
    let no = |name: &str| line(name, true).replace("true", "false");
    let mut none = honest.clone();
    for name in ["oracle", "verifier", "verified"] {
        let one = honest.envelope(&line(name, true), &no(name));
        assert_eq!(first(&one), disagree, "{name}");
        none = none.envelope(&line(name, true), &no(name));
    }
    assert_eq!(first(&none), disagree);
    // A format with another root, and an envelope to match. This verifier follows the certificates itself.
    let mut other_root = elsewhere.clone();
    other_root.format = change(&honest.format, root, &nobody);
    assert_eq!(first(&other_root), disagree);

    // An envelope that calls tokens good for a forecast that they do not cover.
    let body = change(&honest.body, r#""46470""#, r#""46471""#);
    let id = read(&body).unwrap().id.0.to_string();
    let mut forged = honest.envelope(GASOLINE, &id);
    forged.body = body;
    let found = forged.read().unwrap().receipts;
    for receipt in &found {
        assert_eq!(receipt.verified, Err(disagree));
    }
    assert_eq!(policy(found), TimestampPolicy::Insufficient);
    // One that says why they do not count is believed, and here is the reason.
    for name in ["oracle", "verifier", "verified"] {
        forged = forged.envelope(&line(name, true), &no(name));
    }
    let found = forged.read().unwrap().receipts;
    assert_eq!(found[0].verified, Err(NotVerified::ImprintMismatch));

    // The time and the accuracy are those of the token, not those that somebody writes beside it.
    let envelope = json(&honest.envelope);
    let Some(JsonValue::Array(written)) = envelope.get("receipts") else {
        panic!("no receipts");
    };
    let issued = field(&written[0], "gen_time");
    let sooner = honest.envelope(issued, "2026-11-29T10:00:00Z");
    assert_eq!(code(&sooner.read().unwrap_err()), (902, None));
    let mut closer = honest.envelope("\"accuracy_used_s\":\"60\"", "\"accuracy_used_s\":\"1\"");
    assert_eq!(code(&closer.read().unwrap_err()), (902, None));
    closer.envelope.clone_from(&honest.envelope);
    closer.tokens.swap(0, 1);
    assert_eq!(code(&closer.read().unwrap_err()), (902, None));

    // Without a public commit the two tokens still stand, and nobody can look the forecast up.
    let commit = "\"commit_hash\":\"3e0dc3584017a23aafe7bc33a01cbc917eab20b7\"";
    let hidden = honest.envelope(commit, "\"commit_hash\":null");
    assert!(honest.read().unwrap().published && !hidden.read().unwrap().published);

    let unknown = honest.envelope("\"digicert\"", "\"nobody\"");
    assert_eq!(code(&unknown.read().unwrap_err()), (902, None));
}
