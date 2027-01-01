//! BD-049: the time stamps of `forecasts/wk0`, checked by forl-ingest alone. `scripts/forecast/compare_time_stamp_verifiers.py`
//! holds the same verifier to `openssl ts` and to the Python one, over changed tokens too.

use forl_claim::NotVerified;
use forl_ingest::{NoTimeStamp, TimeStamp, check_time_stamp};
use forl_src::{Digest32, JsonValue, SimDurationNs, UtcInstant};
use std::fs;
use std::path::Path;

const DIGICERT: &str = "59df317bfa9f4f0ab7ca514d7772296aa2c765b87664d08b96e57399e364729c";
const FREETSA: &str = "52c54ba340885605314daa1857c8763b94087d05c636092938d4e2d1818e99b5";
const AUTHORITIES: [(&str, &str); 2] = [("digicert", DIGICERT), ("freetsa", FREETSA)];

fn load(path: &str) -> Vec<u8> {
    let week0 = concat!(env!("CARGO_MANIFEST_DIR"), "/../../forecasts/wk0");
    fs::read(Path::new(week0).join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn root(hex: &str) -> Digest32 {
    hex.parse().unwrap()
}

/// The ids of all registrations, the first one first.
fn ids() -> Vec<String> {
    let lines = String::from_utf8(load("ledger.jsonl")).unwrap();
    let id = |line: &str| {
        let line = JsonValue::parse(line).unwrap();
        let id = line.get("id").and_then(JsonValue::as_str).unwrap();
        id.strip_prefix("blake3:").unwrap().to_owned()
    };
    lines.lines().map(id).collect()
}

fn body(id: &str) -> Vec<u8> {
    load(&format!("registrations/{id}.json"))
}

fn token(id: &str, authority: &str) -> Vec<u8> {
    load(&format!("receipts/{id}/{authority}.tsr"))
}

fn why(result: Result<TimeStamp, NoTimeStamp>) -> NotVerified {
    result.unwrap_err().why
}

#[test]
fn every_archived_token_holds_for_its_body_and_its_root_alone() {
    let ids = ids();
    assert!(ids.len() >= 45);
    let format = String::from_utf8(load("format.json")).unwrap();
    let mut last = [UtcInstant(0); 2];
    for (n, id) in ids.iter().enumerate() {
        let (ours, other) = (body(id), body(&ids[(n + 1) % ids.len()]));
        for (at, (authority, key)) in AUTHORITIES.into_iter().enumerate() {
            assert!(format.contains(key));
            let token = token(id, authority);
            let stamp = check_time_stamp(&token, &ours, root(key))
                .unwrap_or_else(|error| panic!("{id} by {authority}: {error}"));
            // The registrations were stamped one after the other.
            assert!(stamp.issued >= last[at], "{id} by {authority}");
            last[at] = stamp.issued;
            let half = Some(SimDurationNs(500_000_000));
            assert!(stamp.accuracy.is_none() || authority == "freetsa" && stamp.accuracy == half);

            let elsewhere = check_time_stamp(&token, &other, root(key));
            assert_eq!(why(elsewhere), NotVerified::ImprintMismatch);
            let (_, others) = AUTHORITIES[1 - at];
            let under = check_time_stamp(&token, &ours, root(others));
            assert_eq!(why(under), NotVerified::CertificateUnknown);
        }
    }
}

/// As `openssl ts -reply -text` shows both.
#[test]
fn the_time_is_the_one_in_the_token() {
    let ids = ids();
    let last = "a0c0f12f4b86bacc25b0055ca077cd930dc2dfcdc8f34322aae0ab5320cf78fa";
    assert!(ids.iter().any(|id| id == last));
    let stamp = check_time_stamp(&token(last, "freetsa"), &body(last), root(FREETSA)).unwrap();
    let second = UtcInstant::parse("2026-12-29T03:38:36Z").unwrap();
    assert_eq!(stamp.issued.0, second.0 + 888_000_000);
    assert_eq!(stamp.accuracy, Some(SimDurationNs(500_000_000)));
    let stamp = check_time_stamp(&token(last, "digicert"), &body(last), root(DIGICERT)).unwrap();
    assert_eq!(
        stamp.issued,
        UtcInstant::parse("2026-12-29T03:38:35Z").unwrap()
    );
    assert_eq!(stamp.accuracy, None);
}

/// Nobody signs the name and the signature of a root's certificate, so a byte there may change. No change makes a token say
/// something else.
#[test]
fn no_changed_byte_makes_a_token_say_something_else() {
    let ids = ids();
    let last = ids.last().unwrap();
    // DigiCert signs with RSA. FreeTSA signs with ECDSA, which takes this build longer.
    for ((authority, key), step) in AUTHORITIES.into_iter().zip([7, 37]) {
        let (honest, ours) = (token(last, authority), body(last));
        let stamp = check_time_stamp(&honest, &ours, root(key)).unwrap();
        let (mut refused, mut taken) = (0, 0);
        for at in (0..honest.len()).step_by(step) {
            let mut changed = honest.clone();
            changed[at] ^= 1 << (at % 8);
            match check_time_stamp(&changed, &ours, root(key)) {
                Ok(other) => {
                    assert_eq!(other, stamp, "{authority}, byte {at}");
                    taken += 1;
                }
                Err(_) => refused += 1,
            }
        }
        assert!(refused > 2 * taken, "{authority}: {refused} and {taken}");
        for end in (0..honest.len()).step_by(97) {
            assert!(check_time_stamp(&honest[..end], &ours, root(key)).is_err());
        }
    }
}

/// The time stands in one part of the token and the signature over its digest in another. Putting an earlier time under a
/// signature made later is what a forger would want to do.
#[test]
fn a_time_from_another_token_is_not_the_signer_s() {
    let ids = ids();
    let (first, last) = (&ids[0], ids.last().unwrap());
    let (old, new) = (token(first, "digicert"), token(last, "digicert"));
    let ours = body(last);
    // The time is written `20261229033835Z`. DigiCert's tokens differ in nothing that would move it.
    let find = |bytes: &[u8], what: &[u8]| {
        let places: Vec<_> = (0..bytes.len() - what.len())
            .filter(|at| bytes[*at..].starts_with(what))
            .collect();
        assert_eq!(places.len(), 1);
        places[0]
    };
    let stamp = check_time_stamp(&old, &body(first), root(DIGICERT)).unwrap();
    assert!(stamp.issued < UtcInstant::parse("2026-12-01T00:00:00Z").unwrap());
    let at = find(&new, b"20261229033835Z");
    let earlier = b"20261130102557Z";
    let mut forged = new.clone();
    forged[at..at + earlier.len()].copy_from_slice(earlier);
    let result = check_time_stamp(&forged, &ours, root(DIGICERT)).unwrap_err();
    assert_eq!(result.why, NotVerified::SignatureInvalid);
    assert!(result.detail.contains("digest"), "{result}");
    // And the old token whole, under the new forecast.
    let borrowed = check_time_stamp(&old, &ours, root(DIGICERT));
    assert_eq!(why(borrowed), NotVerified::ImprintMismatch);
}

/// Time stamps by made-up authorities, almost all with one thing wrong. `scripts/forecast/make_time_stamp_cases.py` made them, and
/// saw that `openssl ts` accepts those that have to hold.
#[test]
fn one_thing_wrong_is_enough() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/time_stamps");
    let read = |name: &str| fs::read(folder.join(name)).unwrap();
    let body = read("body.txt");
    let cases = String::from_utf8(read("cases.tsv")).unwrap();
    let mut held = 0;
    for case in cases.lines() {
        let [name, key, verdict, why] = case.split('\t').collect::<Vec<_>>()[..] else {
            panic!("{case}");
        };
        match check_time_stamp(&read(&format!("{name}.tsr")), &body, root(key)) {
            Ok(stamp) => {
                assert_eq!(verdict, "holds", "{name}: {why}");
                let noon = UtcInstant::parse("2026-06-15T12:00:00Z").unwrap();
                let accuracy = (name == "accuracy").then_some(SimDurationNs(1_500_007_000));
                assert_eq!((stamp.issued, stamp.accuracy), (noon, accuracy), "{name}");
                held += 1;
            }
            Err(no) => assert_eq!(format!("{:?}", no.why), verdict, "{name}: {why}: {no}"),
        }
    }
    assert_eq!((held, cases.lines().count()), (12, 51));
}
