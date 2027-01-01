//! Reads one claim from a file as `Claim::from_wire` does, prints what became of it, and exits as the refusal says (BD-046).
//!
//!     cargo run --locked -p forl-claim --example read_claim -- tests/fixtures/bd_046/wrong_id.wire
//!
//! - `--issued ID` names a claim that the reader's own store built. Without it only an unreviewed assertion is taken.
//! - `--write FOLDER` writes the files of `tests/fixtures/bd_046` into a folder that exists: honest claims and planted ones.
//!
//! Exit 0: a claim. 2: used wrongly. 3, 5 or 8: the exit of the refusal that is printed.

use forl_claim::{
    Claim, ClaimBody, ClaimError, ClaimId, ClaimKind, ClaimOrigin, ClaimWire, EpistemicTag,
    EvidenceLane, IntervalKind, LaneSet, Nobody, Representation, Statement, SubjectWorld, Vouch,
};
use forl_qty::Additivity;
use forl_types::{
    AxisStamp, C1Float, Digest32, Encoder, QuadTemporalStamp, RightsLabel, TimeAxis, UtcInstant,
};
use std::path::Path;
use std::process::ExitCode;

/// What these claims are about is a real number, held in any of the ways of §7.2.
type Value = Representation<C1Float>;

/// The reader's own store, as far as the command line names it.
struct Store {
    issued: Vec<String>,
    record: Option<Digest32>,
}

impl Vouch for Store {
    fn has_record(&self, record: Digest32, _subject: &str) -> bool {
        self.record == Some(record)
    }

    fn issued(&self, claim: ClaimId) -> bool {
        self.issued.contains(&claim.0.to_string())
    }
}

fn statement() -> Statement<Value> {
    let at = UtcInstant;
    let day = (at(1_798_502_400_000_000_000), at(1_798_588_800_000_000_000));
    let known = at(1_798_617_600_000_000_000);
    Statement {
        subject: "SITE-000001/FCC-1".into(),
        prop_key: "feed_rate".into(),
        support: "day".into(),
        additivity: Additivity::Refuse,
        value: Representation::Interval {
            lo: C1Float::new(699.5),
            hi: C1Float::new(700.5),
            kind: IntervalKind::Enclosure,
        },
        epistemic: EpistemicTag::Known,
        validity_box: "none".into(),
        rights: RightsLabel::default(),
        authority: "tests/fixtures/bd_046".into(),
        time: AxisStamp::Utc(
            QuadTemporalStamp::new(TimeAxis::Utc, day, None, known, known, None)
                .expect("a day before the instant at which it is known"),
        ),
        supersedes: None,
    }
}

/// The body with the digest that belongs to it. Anyone can do this.
fn sent(body: Vec<u8>) -> ClaimWire {
    ClaimWire {
        id: ClaimId(Digest32::of("forl.claim.v1", &body)),
        evidence_class: None,
        body,
    }
}

/// Every file by name. The first two are honest.
fn files() -> Result<Vec<(&'static str, Vec<u8>)>, ClaimError> {
    let site = || SubjectWorld::Real("SITE-000001".into());
    let lanes = LaneSet::singleton(EvidenceLane::PublicObserved);
    let imported = ClaimOrigin::UnreviewedAssertion {
        subject: site(),
        lanes,
        kind: ClaimKind::Observation,
        pilot_tenant: None,
    };
    let import = Claim::from_origin(imported, statement(), None, &Nobody)?;
    let record = Digest32::of("forl.test.record.v1", b"a laboratory's sheet");
    let store = Store {
        issued: Vec::new(),
        record: Some(record),
    };
    let instrument = ClaimOrigin::InstrumentOrLabQa {
        record,
        lane: EvidenceLane::PublicObserved,
        subject: site(),
        observation_class: None,
        pilot_tenant: None,
    };
    let measured = Claim::from_origin(instrument, statement(), None, &store)?;

    let body = import.body().canonical_bytes();
    let changed = |change: fn(&mut ClaimBody<Value>)| {
        let mut body = import.body().clone();
        change(&mut body);
        body.canonical_bytes()
    };
    let louder = changed(|body| body.value = Representation::Category("800".into()));
    let world = changed(|body| body.lanes = LaneSet::singleton(EvidenceLane::SyntheticTruth));
    let mut unknown = body.clone();
    unknown.extend_from_slice(b"\x07unknown");
    let mut other_schema = Encoder::new();
    other_schema.field(b"forl.claim_wire.v2");
    other_schema.field(&body);
    Ok(vec![
        ("import", import.to_wire().encode()),
        ("measured", measured.to_wire().encode()),
        (
            "wrong_id",
            ClaimWire {
                id: import.id(),
                ..sent(louder)
            }
            .encode(),
        ),
        (
            "named_class",
            ClaimWire {
                evidence_class: Some("Measured".into()),
                ..import.to_wire()
            }
            .encode(),
        ),
        ("unknown_field", sent(unknown).encode()),
        ("other_schema", other_schema.into_bytes()),
        ("no_lanes", sent(without_lanes(&body)).encode()),
        ("world_as_real", sent(world).encode()),
    ])
}

/// The same body with an empty set of lanes, which no `LaneSet` can hold.
fn without_lanes(body: &[u8]) -> Vec<u8> {
    let field = b"\x0bObservation\x01";
    let at = body.windows(field.len()).position(|part| part == field);
    let mut body = body.to_vec();
    if let Some(at) = at {
        body[at + field.len()] = 0;
    }
    body
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let (mut file, mut issued) = (None, Vec::new());
    while let Some(arg) = args.next() {
        match (arg.as_str(), args.len()) {
            ("--issued", 1..) => issued.extend(args.next()),
            ("--write", 1) => {
                let folder = args.next().unwrap_or_default();
                return write(Path::new(&folder));
            }
            (name, _) if !name.starts_with("--") && file.is_none() => file = Some(arg),
            _ => return misused("read_claim FILE [--issued ID]... | read_claim --write FOLDER"),
        }
    }
    let Some(bytes) = file.and_then(|file| std::fs::read(file).ok()) else {
        return misused("name a file that can be read");
    };
    let store = Store {
        issued,
        record: None,
    };
    let read = ClaimWire::decode(&bytes).and_then(|wire| Claim::<Value>::from_wire(&wire, &store));
    match read {
        Ok(claim) => {
            let classes = claim.body().evidence.members();
            println!(
                "{{\"claim\": \"{}\", \"evidence\": \"{classes:?}\", \"gate_eligible\": {}}}",
                claim.id().0,
                claim.gate_eligible_for_site_claim()
            );
            ExitCode::SUCCESS
        }
        Err(error) => match error.refusal() {
            Ok(refusal) => {
                println!(
                    "{{\"code\": {}, \"key\": \"{}\", \"subcase\": \"{}\", \"exit\": {}, \"what\": {:?}}}",
                    refusal.code().value(),
                    refusal.key(),
                    refusal.subcase().unwrap_or(""),
                    refusal.exit().value(),
                    refusal.what()
                );
                ExitCode::from(refusal.exit().value())
            }
            Err(error) => misused(&error.to_string()),
        },
    }
}

fn write(folder: &Path) -> ExitCode {
    let files = match files() {
        Ok(files) => files,
        Err(error) => return misused(&error.to_string()),
    };
    for (name, bytes) in files {
        if let Err(error) = std::fs::write(folder.join(format!("{name}.wire")), bytes) {
            return misused(&error.to_string());
        }
    }
    ExitCode::SUCCESS
}

fn misused(what: &str) -> ExitCode {
    eprintln!("read_claim: {what}");
    ExitCode::from(2)
}
