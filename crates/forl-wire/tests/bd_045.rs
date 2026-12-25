//! BD-045: the frames of every process boundary and `forl.receipt.v1`.
//!
//! - Goldens: every frame's bytes and digest stand in `tests/fixtures/bd_045/goldens.tsv`. The same test on aarch64 and on
//!   x86-64 therefore shows that both spell them alike.
//! - Planted faults: a frame of another version, with an undeclared field, without its budget or without one digest is
//!   refused under its registered code, and the refusal names the frame and the field.
//! - Fuzzers: one per decoder. They change valid bytes at random from a fixed seed; no decoder may panic, and what one
//!   accepts must be the only spelling of its value. They are not guided by coverage.
//! - The receipts of WK0, written before this crate, each against the receipt that supersedes it.

#[path = "support/random.rs"]
mod random;
#[path = "support/samples.rs"]
mod samples;

use forl_types::{Digest32, EnvelopeError, Refusal, refusal_catalogue};
use forl_wire::*;
use random::Rng;
use samples::*;
use std::collections::{BTreeMap, BTreeSet};

const GOLDENS: &str = include_str!("../../../tests/fixtures/bd_045/goldens.tsv");

/// The code, the subcase (or else the key), the exit and the raiser of an error.
type Registered = (u16, String, u8, String);

fn registered(error: &WireError) -> Registered {
    let refusal = Refusal::try_from(error).expect("a registered refusal");
    (
        refusal.code().value(),
        refusal.subcase().unwrap_or(refusal.key()).to_owned(),
        refusal.exit().value(),
        refusal.raised_by().to_owned(),
    )
}

/// This crate's own refusal of a value.
fn unsupported() -> Registered {
    let key = "input_schema_unsupported".into();
    (902, key, 5, RAISED_BY.into())
}

/// The canonical codec's refusal, relayed.
fn undecodable() -> Registered {
    let subcase = "canonical_decode_rejected".into();
    (902, subcase, 5, "forl-types".into())
}

fn mismatch() -> Registered {
    let subcase = "derived_id_mismatch".into();
    (505, subcase, 8, "forl-types".into())
}

// ---- goldens

/// The goldens of these schemas against the fixture: the bytes, the digest, and the way back.
fn golden_roundtrip(prefix: &str) -> usize {
    let table: BTreeMap<&str, &str> = GOLDENS
        .lines()
        .map(|line| (line.split('\t').next().expect("a name"), line))
        .collect();
    let mine: Vec<Golden> = goldens()
        .into_iter()
        .filter(|golden| golden.name.split('/').next() == Some(prefix))
        .collect();
    for golden in &mine {
        assert_eq!(
            table.get(golden.name),
            Some(&&*golden_line(golden)),
            "{}",
            golden.name
        );
        assert_eq!((golden.reread)(&golden.bytes).as_ref(), Ok(&golden.bytes));
    }
    mine.len()
}

#[test]
fn golden_work_request_roundtrip() {
    assert_eq!(golden_roundtrip("work-request"), 2);
    assert_eq!(golden_roundtrip("job-budget"), 1);
}

#[test]
fn golden_checked_receipt_roundtrip() {
    assert_eq!(golden_roundtrip("checked-receipt"), 4);
    assert_eq!(golden_roundtrip("outcome-summary"), 5);
}

#[test]
fn golden_qualified_outcome_variants_roundtrip() {
    assert_eq!(golden_roundtrip("qualified-outcome"), 6);
}

/// With and without a scope manifest and an FA bundle.
#[test]
fn golden_receipt_v1_roundtrip() {
    assert_eq!(golden_roundtrip("receipt"), 4);
    assert_eq!(golden_roundtrip("runner-neutral-run"), 1);
    assert_eq!(golden_roundtrip("gate-run-ref"), 2);
    assert_eq!(golden_roundtrip("eligibility"), 1);
}

#[test]
fn the_fixture_holds_the_goldens_and_nothing_else() {
    let names: Vec<&str> = goldens().iter().map(|golden| golden.name).collect();
    let in_file: Vec<&str> = GOLDENS
        .lines()
        .map(|line| line.split('\t').next().expect("a name"))
        .collect();
    assert_eq!(in_file, names);
}

/// The budget's bytes written out by hand from CONTRACT.md: each field is its length and its little-endian value.
#[test]
fn a_frame_is_spelled_as_the_contract_says() {
    let by_hand: [&[u8]; 10] = [
        b"\x17forl.wire.job-budget.v1",
        b"\x02\x02\x00",
        b"\x08\x00\x00\x00\x20\x00\x00\x00\x00",
        b"\x08\x00\x70\xc9\xb2\x8b\x00\x00\x00",
        b"\x08\x10\x27\x00\x00\x00\x00\x00\x00",
        b"\x04\xf4\x01\x00\x00",
        b"\x01\x80",
        b"\x04\x03\x00\x00\x00",
        b"\x08\x00\x00\x10\x00\x00\x00\x00\x00",
        b"\x08\x00\x00\x40\x00\x00\x00\x00\x00",
    ];
    assert_eq!(hex(&budget().encode()), hex(&by_hand.concat()));
}

/// CONTRACT.md lists the fields of every frame, so that somebody can write a reader without looking into this crate. Every
/// golden has the fields of its row and no others, and the planted faults go by the same names.
#[test]
fn the_contract_lists_the_fields_of_every_frame() {
    let rows: BTreeMap<String, Vec<(&str, &str)>> = include_str!("../CONTRACT.md")
        .lines()
        .filter_map(|line| line.strip_prefix("| `forl.")?.strip_suffix(" |"))
        .map(|row| {
            let (frame, listed) = row.split_once(" | ").expect("two columns");
            let listed = listed.split(", ").map(|field| {
                let (name, kind) = field.split_once("` ").expect("a name and a kind");
                (name.trim_start_matches('`'), kind)
            });
            (format!("forl.{}", frame.replace('`', "")), listed.collect())
        })
        .collect();
    let row_of = |schema: &str, bytes: &[u8]| {
        let said = match schema {
            OUTCOME_SUMMARY_SCHEMA => fields(bytes)[1].clone(),
            QUALIFIED_OUTCOME_SCHEMA => fields(&fields(bytes)[1])[1].clone(),
            _ => return schema.to_owned(),
        };
        format!("{schema} {}", String::from_utf8(said).expect("a variant"))
    };
    let is_frame = |part: &[u8]| !part.is_empty() && fields(part)[0].starts_with(b"forl.");

    let mut used = BTreeSet::new();
    for golden in goldens() {
        let row = row_of(golden.schema, &golden.bytes);
        let parts = fields(&golden.bytes);
        let mut rest = parts[1..].iter().map(Vec::as_slice);
        for (field, kind) in &rows[&row] {
            let part = rest.next().expect(field);
            let fits = match *kind {
                "u8" => part.len() == 1,
                "u16" => part.len() == 2,
                "u32" => part.len() == 4,
                "u64" | "i64" => part.len() == 8,
                "i64?" => matches!(part.len(), 0 | 8),
                "digest" => part.len() == 32,
                "digest?" => matches!(part.len(), 0 | 32),
                "commit" => part.len() == 40,
                "text" => std::str::from_utf8(part).is_ok_and(|text| !text.is_empty()),
                "text?" => part == [0] || part == [1] && rest.next().is_some(),
                "origin" => match part {
                    [0] => rest.next().is_some() && rest.next().is_some_and(|sha| sha.len() == 40),
                    _ => part == [1] || part == [2],
                },
                "frame" => is_frame(part),
                "frame?" => part.is_empty() || is_frame(part),
                "list" => true,
                other => panic!("{row}: {field} is a {other}"),
            };
            assert!(fits, "{}: {field} is no {kind}", golden.name);
        }
        assert_eq!(rest.next(), None, "{}: a field too many", golden.name);
        used.insert(row);
    }
    assert!(used.iter().eq(rows.keys()), "a row that no golden has");

    for (name, planted) in FIELDS {
        let all = goldens();
        let golden = all.iter().find(|golden| golden.name == name);
        let golden = golden.expect("a golden");
        let row = &rows[&row_of(golden.schema, &golden.bytes)];
        let mut planted: Vec<&str> = planted
            .iter()
            .map(|field| field.trim_start_matches('?'))
            .collect();
        planted.dedup();
        assert!(row.iter().map(|(field, _)| *field).eq(planted), "{name}");
    }
}

/// The name is on the wire. Another one is another schema version.
#[test]
fn qualified_outcome_success_variant_name_frozen_by_golden() {
    let summary = fields(&success().summary().encode());
    assert_eq!(summary[1], b"Completed");
    let line = GOLDENS
        .lines()
        .find(|line| line.starts_with("qualified-outcome/completed\t"))
        .expect("the golden");
    assert!(line.contains(&hex(b"\x09Completed\x20")));
}

/// A success carries its output's digest and its checked receipt, and the receipt tells of the success without holding it
/// again.
#[test]
fn golden_complete_success_roundtrip() {
    let bytes = success().encode();
    let QualifiedOutcome::Completed {
        output_digest,
        receipt,
    } = QualifiedOutcome::decode(&bytes).expect("a success")
    else {
        panic!("another variant")
    };
    assert_eq!(output_digest, Digest32::of(OUTPUT_TAG, OUTPUT));
    assert_eq!(receipt.receipt.output, output_digest);
    assert_eq!(receipt.outcome, OutcomeSummary::Completed { output_digest });
    receipt
        .answers(&request())
        .expect("the answer to the request");
    assert_eq!(
        QualifiedOutcome::completed(*receipt)
            .expect("a success")
            .encode(),
        bytes
    );
}

// ---- refusals

/// The planted table tries this many records of `forl-types` inside a frame.
const RECORDS_WITHIN: usize = 4;

/// Feeds the planted frames of one kind to their decoders. Returns how many there were.
fn refused(kind: &str) -> usize {
    let mine: Vec<Planted> = planted()
        .into_iter()
        .filter(|plant| plant.name.split('/').next() == Some(kind))
        .collect();
    for plant in &mine {
        let (_, reread) = reader(plant.schema).expect("a decoder");
        let error = reread(&plant.bytes).expect_err(&plant.name);
        assert_eq!(error.at(), plant.at, "{}: {error}", plant.name);
        let expected = match kind {
            _ if plant.code == 505 => mismatch(),
            "unknown-version" | "unknown-field" | "trailing-byte" | "whole-outcome" => {
                undecodable()
            }
            _ => unsupported(),
        };
        assert_eq!(registered(&error), expected, "{}", plant.name);
    }
    mine.len()
}

#[test]
fn unknown_schema_version_refuses_902_exit5() {
    assert_eq!(refused("unknown-version"), goldens().len() + RECORDS_WITHIN);
    let later = with_field(&receipt().encode(), 0, b"forl.receipt.v2");
    let error = ReproducibilityReceipt::decode(&later).expect_err("another version");
    assert!(
        error.to_string().contains("found \"forl.receipt.v2\""),
        "{error}"
    );
}

#[test]
fn unknown_field_refuses_902() {
    assert_eq!(refused("unknown-field"), goldens().len() + RECORDS_WITHIN);
}

/// A record of `forl-types` inside a frame that reads and says nothing known is this crate's own refusal.
#[test]
fn a_record_within_a_frame_with_no_such_value_refuses_902() {
    assert_eq!(refused("no-such-value"), RECORDS_WITHIN);
}

#[test]
fn trailing_bytes_refuse_902() {
    assert_eq!(refused("trailing-byte"), goldens().len());
}

/// Whether each of these faults is among the planted ones.
fn planted_are(names: &[&str]) {
    let all: BTreeSet<String> = planted().into_iter().map(|plant| plant.name).collect();
    for name in names {
        assert!(all.contains(*name), "{name}");
    }
}

#[test]
fn receipt_without_job_budget_fails_validation() {
    planted_are(&[
        "missing/runner-neutral-run.job_budget.8",
        "run-without/receipt.job_budget",
        "zero/job-budget.cores.1",
    ]);
    assert_eq!(refused("run-without"), 2);
    let mut idle = receipt();
    idle.run.job_budget.cores = 0;
    let error = idle.validate().expect_err("no cores");
    assert_eq!(error.at(), (BUDGET_DECL_SCHEMA, "cores"));
}

/// One case per digest: left out, and all zeros.
#[test]
fn receipt_without_input_digests_fails_validation() {
    planted_are(&[
        "missing/receipt/everything.stack_lock.6",
        "zero/receipt/everything.stack_lock.6",
        "missing/receipt/everything.catalogue.7",
        "zero/receipt/everything.catalogue.7",
        "missing/receipt/everything.calendars.8",
        "zero/receipt/everything.calendars.8",
        "missing/receipt/everything.battery_or_case.9",
        "zero/receipt/everything.battery_or_case.9",
        "missing/receipt/everything.transcript_or_input_root.10",
        "zero/receipt/everything.transcript_or_input_root.10",
        "missing/receipt/everything.output.16",
        "zero/receipt/everything.output.16",
    ]);
    let required = FIELDS.iter().flat_map(|(_, names)| names.iter());
    let required = required.filter(|name| !name.starts_with('?')).count();
    assert_eq!(refused("missing"), required);
    assert!(refused("zero") > 20);
    assert_eq!(refused("null"), 1);
}

/// `validate` looks into every part, so that a sender finds the fault that the receiver would refuse.
#[test]
fn a_frame_is_checked_in_all_its_parts_before_it_is_sent() {
    type Fault = fn(&mut CheckedReceipt);
    let faults: [(&str, &str, Fault); 7] = [
        (OUTCOME_SUMMARY_SCHEMA, "query", |r| {
            r.outcome = OutcomeSummary::Indeterminate {
                query: String::new(),
            };
        }),
        (RECEIPT_SCHEMA, "target_triple", |r| {
            r.receipt.target_triple.clear()
        }),
        (BUDGET_DECL_SCHEMA, "wall_ns", |r| {
            r.receipt.run.job_budget.wall_ns = 0
        }),
        (RUNNER_NEUTRAL_DOMAIN, "artifacts", |r| {
            r.receipt.run.artifacts.insert(" ".into(), d("nameless"));
        }),
        (ELIGIBILITY_SCHEMA, "destination", |r| {
            let mut nowhere = eligibility("known_answer");
            nowhere.destination.clear();
            r.receipt.lane = Some(nowhere.provenance);
            r.receipt.gate_eligible.insert(nowhere);
        }),
        (GATE_RUN_REF_SCHEMA, "gate", |r| {
            let mut unnamed = gate_run(None, None);
            unnamed.gate.clear();
            r.receipt.gate_runs.insert(unnamed);
        }),
        (RECEIPT_SCHEMA, "gate_eligible", |r| {
            r.receipt.gate_eligible.insert(eligibility("known_answer"));
        }),
    ];
    for (frame, field, plant) in faults {
        let mut reply = checked(success().summary());
        plant(&mut reply);
        assert_eq!(reply.validate().expect_err(field).at(), (frame, field));
        let outcome = QualifiedOutcome::Completed {
            output_digest: reply.receipt.output,
            receipt: Box::new(reply),
        };
        assert_eq!(outcome.validate().expect_err(field).at(), (frame, field));
    }
    let mut request = request();
    request.budget.mem_bytes = 0;
    let error = request.validate().expect_err("no memory");
    assert_eq!(error.at(), (BUDGET_DECL_SCHEMA, "mem_bytes"));
}

#[test]
fn a_list_has_one_spelling() {
    assert_eq!(refused("twice"), 5);
    assert_eq!(refused("out-of-order"), 5);
    assert_eq!(refused("nameless"), 2);
}

#[test]
fn a_gate_run_does_not_end_before_it_starts() {
    assert_eq!(refused("ends-before-it-starts"), 1);
    let start = gate_run(None, None).started.0;
    let at_once = gate_run(None, Some(start));
    assert_eq!(GateRunRefDto::decode(&at_once.encode()), Ok(at_once));
}

/// A receipt may say that its job had no calendars, and a reader can tell. It cannot leave them out.
#[test]
fn an_input_declared_none_is_told_from_one_left_out() {
    assert_eq!(receipt().inputs_declared_none(), ["calendars"]);
    let mut other = receipt();
    other.catalogue = declared_none("calendars");
    assert_eq!(other.inputs_declared_none(), ["calendars"]);
}

#[test]
fn a_receipt_without_a_lane_is_eligible_for_nothing() {
    assert_eq!(refused("no-lane"), 1);
}

#[test]
fn checked_receipt_embedding_outcome_envelope_rejected() {
    assert_eq!(refused("whole-outcome"), 1);
}

#[test]
fn an_outcome_and_its_receipt_tell_of_one_job() {
    assert_eq!(refused("refused-but-passed"), 1);
    assert_eq!(refused("receipt-of-a-refusal"), 1);
    let error = QualifiedOutcome::completed(checked(OutcomeSummary::Cancelled {
        resumable_checkpoint: None,
    }));
    assert!(error.is_err());
}

#[test]
fn output_digest_mismatch_refuses_505() {
    assert_eq!(refused("another-output"), 1);
    let reply = checked(success().summary());
    reply.verify_output(OUTPUT_TAG, OUTPUT).expect("the output");
    let error = reply
        .verify_output(OUTPUT_TAG, b"43 barrels")
        .expect_err("another output");
    assert_eq!(registered(&error), mismatch());
}

#[test]
fn asserted_id_mismatch_refuses_505() {
    let reply = checked(success().summary());
    let bytes = reply.encode();
    let held = Verified::<CheckedReceipt>::from_wire(reply.receipt_id(), &bytes).expect("verified");
    assert_eq!(held.id(), reply.receipt_id());
    let error = Verified::<CheckedReceipt>::from_wire(d("another id"), &bytes).expect_err("no");
    assert!(matches!(error, EnvelopeError::Identity(_)));
    let refusal = Refusal::try_from(&error).expect("a registered refusal");
    assert_eq!((refusal.code().value(), refusal.exit().value()), (505, 8));
}

/// A valid receipt of another job is not the answer.
#[test]
fn a_receipt_answers_only_its_own_request() {
    let reply = checked(success().summary());
    reply.answers(&request()).expect("the answer");
    let mut other = request();
    other.body = d("another body");
    let error = reply.answers(&other).expect_err("another request");
    assert_eq!(registered(&error), mismatch());

    type Change = fn(&mut CheckedReceipt);
    let changes: [(&str, Change); 4] = [
        ("worker_generation", |r| r.worker_generation += 1),
        ("stack_lock", |r| r.receipt.stack_lock = d("another lock")),
        ("catalogue", |r| {
            r.receipt.catalogue = d("another catalogue")
        }),
        ("job_budget", |r| r.receipt.run.job_budget.cores += 1),
    ];
    for (field, change) in changes {
        let mut changed = reply.clone();
        change(&mut changed);
        let error = changed.answers(&request()).expect_err(field);
        assert_eq!(error.at(), (CHECKED_RECEIPT_SCHEMA, field));
        assert_eq!(registered(&error), unsupported());

        // Work that was begun was begun under the request's terms, however it ended.
        for ended in [
            OutcomeSummary::Cancelled {
                resumable_checkpoint: Some(d("checkpoint")),
            },
            OutcomeSummary::Indeterminate {
                query: "query_commit_anchor".into(),
            },
        ] {
            let mut stopped = checked(ended);
            stopped.answers(&request()).expect("the answer");
            change(&mut stopped);
            let error = stopped.answers(&request()).expect_err(field);
            assert_eq!(error.at(), (CHECKED_RECEIPT_SCHEMA, field));
        }
    }
}

/// Every request ends in a checked receipt (section 62.6), one for another lock too. The receiver writes down what it has.
#[test]
fn a_refusal_answers_with_what_the_receiver_has() {
    let own = d("the receiver's own");
    let request = request();
    let refusal_of = |verdict: PreflightVerdict| {
        let refusal = verdict.into_refusal().expect("registered").expect("no");
        refusal.code().value()
    };
    let lock = refusal_of(stack_lock_preflight(
        own,
        request.stack_lock,
        request.catalogue,
        request.catalogue,
    ));
    let catalogue = refusal_of(stack_lock_preflight(
        request.stack_lock,
        request.stack_lock,
        own,
        request.catalogue,
    ));
    assert_eq!((lock, catalogue), (901, 915));
    type Change = fn(&mut CheckedReceipt);
    let cases: [(u16, Change); 3] = [
        (lock, |r| r.receipt.stack_lock = d("the receiver's own")),
        (catalogue, |r| r.receipt.catalogue = d("the receiver's own")),
        (904, |r| r.worker_generation += 1),
    ];
    for (code, change) in cases {
        let mut reply = checked(OutcomeSummary::Refused {
            code,
            subcase: None,
        });
        change(&mut reply);
        let read = CheckedReceipt::decode(&reply.encode()).expect("an honest refusal");
        assert_eq!(read, reply);
        read.answers(&request).expect("the answer");
        // It still has to be the answer to this request.
        let mut other = request.clone();
        other.body = d("another body");
        let error = read.answers(&other).expect_err("another request");
        assert_eq!(registered(&error), mismatch());
    }
}

/// A code passes exactly if somebody can raise a refusal under it, and a subcase only under its own code.
#[test]
fn a_refusal_carries_a_code_that_can_be_raised() {
    let refused = |code, subcase: Option<&str>| {
        OutcomeSummary::Refused {
            code,
            subcase: subcase.map(str::to_owned),
        }
        .validate()
    };
    let catalogue = refusal_catalogue().expect("the catalogue");
    let mut can = 0;
    for code in 0..=u16::MAX {
        let raised = catalogue.row(code).is_some_and(|row| {
            row.raised_by
                .iter()
                .any(|raiser| Refusal::new(code, None, raiser, "a trial".into()).is_ok())
        });
        assert_eq!(refused(code, None).is_ok(), raised, "{code}");
        can += usize::from(raised);
    }
    assert!(can > 100, "{can} codes");
    let mut subcases = 0;
    for row in catalogue
        .rows()
        .filter(|row| refused(row.code, None).is_ok())
    {
        for known in &row.subcases {
            assert_eq!(refused(row.code, Some(known.key)), Ok(()));
            subcases += 1;
            let elsewhere = if row.code == 903 { 905 } else { 903 };
            let error = refused(elsewhere, Some(known.key)).expect_err(known.key);
            assert_eq!(error.at(), (OUTCOME_SUMMARY_SCHEMA, "subcase"));
        }
    }
    assert!(subcases > 100, "{subcases} subcases");
}

#[test]
fn stack_lock_preflight_distinguishes_901_and_915_before_allocation() {
    let lock_a = d("lock-a");
    let lock_b = d("lock-b");
    let cat_a = d("cat-a");
    let cat_b = d("cat-b");

    assert_eq!(
        stack_lock_preflight(lock_a, lock_a, cat_a, cat_a),
        PreflightVerdict::Admitted
    );
    assert!(
        stack_lock_preflight(lock_a, lock_a, cat_a, cat_a)
            .into_refusal()
            .unwrap()
            .is_none()
    );

    let v901 = stack_lock_preflight(lock_a, lock_b, cat_a, cat_a);
    assert_eq!(
        v901,
        PreflightVerdict::StackLockMismatch {
            admitted: lock_a,
            presented: lock_b,
        }
    );
    let r901 = v901.into_refusal().unwrap().unwrap();
    assert_eq!(r901.code().value(), 901);
    assert_eq!(r901.key(), "stack_lock_mismatch");
    assert_eq!(r901.exit().value(), 8);
    assert_eq!(r901.raised_by(), "forl-wire");

    let v915 = stack_lock_preflight(lock_a, lock_a, cat_a, cat_b);
    assert_eq!(
        v915,
        PreflightVerdict::CatalogueChanged {
            admitted: cat_a,
            presented: cat_b,
        }
    );
    let r915 = v915.into_refusal().unwrap().unwrap();
    assert_eq!(r915.code().value(), 915);
    assert_eq!(r915.key(), "forl_catalogue_changed");
    assert_eq!(r915.exit().value(), 6);
    assert_eq!(r915.raised_by(), "forl-wire");

    // R2-14 single-home guarantee: forl_wire::HostScope is identical to forl_types::HostScope.
    let s: forl_types::HostScope = HostScope::CrossIsa;
    assert!(forl_types::HostScope::OneHost < s);
}

/// §58.6's table, row by row.
#[test]
fn cancel_kind_to_outcome_table_matches_58_6() {
    use CancelKindDto::*;
    let kept = Some(d("checkpoint"));
    let cancelled = |resumable_checkpoint| OutcomeSummary::Cancelled {
        resumable_checkpoint,
    };
    let refused = |code| OutcomeSummary::Refused {
        code,
        subcase: None,
    };
    let table = [
        (User, cancelled(kept), cancelled(kept)),
        (Shutdown, cancelled(kept), cancelled(kept)),
        (ParentCancelled, cancelled(kept), cancelled(kept)),
        (LinkedExit, cancelled(kept), cancelled(kept)),
        (Timeout, cancelled(None), cancelled(None)),
        (Deadline, cancelled(None), cancelled(None)),
        (PollQuota, refused(903), refused(903)),
        (CostBudget, refused(903), refused(903)),
        (RaceLost, cancelled(None), cancelled(None)),
        (FailFast, cancelled(None), cancelled(None)),
        (ResourceUnavailable, refused(903), refused(905)),
    ];
    for (kind, before, after) in table {
        assert_eq!(kind.outcome(EffectState::None, kept).summary(), before);
        assert_eq!(kind.outcome(EffectState::Possible, kept).summary(), after);
        assert!(matches!(
            kind.outcome(EffectState::Committing, kept),
            QualifiedOutcome::Indeterminate { .. }
        ));
    }
}

// ---- the older tests' own points

/// The end of a job is on the wire as its caller will hold it, whatever it is.
#[test]
fn work_request_and_checked_receipt_round_trip_and_reject_tamper() {
    let request = request();
    let sent = request.encode();
    assert_eq!(WorkRequest::decode(&sent).expect("the request"), request);
    let mut other = request.clone();
    other.operation = " ".into();
    assert_eq!(
        WorkRequest::decode(&other.encode())
            .expect_err("no operation")
            .at(),
        (WORK_REQUEST_SCHEMA, "operation")
    );
    let blank = QualifiedOutcome::Refused {
        code: 903,
        subcase: Some(String::new()),
        detail: "an empty subcase is not none".into(),
    };
    assert_eq!(
        QualifiedOutcome::decode(&blank.encode())
            .expect_err("blank")
            .at(),
        (OUTCOME_SUMMARY_SCHEMA, "subcase")
    );
}

/// The same job under another runner is the same run (EDR C12), in another receipt.
#[test]
fn reproducibility_receipt_validates_budget_and_preserves_runner_neutrality() {
    let local = receipt();
    let mut audited = local.clone();
    audited.verified_by = VerificationOrigin::IndependentAuditor;
    assert_eq!(local.run.semantic_digest(), audited.run.semantic_digest());
    assert_ne!(local.digest(), audited.digest());
    for text in [
        "508BD303F53031D2F56257F38AEFEC0B2C59B7B0",
        "508bd303",
        "0000000000000000000000000000000000000000",
    ] {
        assert_eq!(GitRev::parse(text), None);
    }
}

#[test]
fn receipt_records_scratch_quotas() {
    let read = ReproducibilityReceipt::decode(&receipt().encode()).expect("the receipt");
    assert_eq!(read.run.job_budget.scratch.build_ssd_bytes, 1024 * 1024);
    assert_eq!(
        read.run.job_budget.scratch.big_scratch_bytes,
        4 * 1024 * 1024
    );
}

// ---- properties

#[test]
fn prop_encode_decode_identity() {
    let mut rng = Rng(45);
    for _ in 0..2_000 {
        let request = rng.request();
        assert_eq!(WorkRequest::decode(&request.encode()), Ok(request));
        let receipt = rng.receipt();
        assert_eq!(
            ReproducibilityReceipt::decode(&receipt.encode()),
            Ok(receipt)
        );
        let outcome = rng.outcome();
        assert_eq!(QualifiedOutcome::decode(&outcome.encode()), Ok(outcome));
    }
}

/// Neither the order in which members were put into a set nor the order in bytes is free.
#[test]
fn prop_sets_sorted_in_encoding() {
    let mut rng = Rng(46);
    let mut turned = 0;
    for _ in 0..2_000 {
        let mut receipt = rng.receipt();
        let bytes = receipt.encode();
        receipt.gate_eligible = receipt.gate_eligible.into_iter().rev().collect();
        receipt.gate_runs = receipt.gate_runs.into_iter().rev().collect();
        receipt.run.artifacts = receipt.run.artifacts.into_iter().rev().collect();
        assert_eq!(receipt.encode(), bytes);
        for (index, field) in [(2, "gate_eligible"), (17, "gate_runs")] {
            let mut members = fields(&fields(&bytes)[index]);
            if members.len() < 2 {
                continue;
            }
            members.reverse();
            let error = ReproducibilityReceipt::decode(&with_field(&bytes, index, &join(&members)))
                .expect_err("out of order");
            assert_eq!(error.at().1, field);
            turned += 1;
        }
    }
    assert!(turned > 500, "{turned} sets of two or more");
}

// ---- fuzzers, one per decoder

const DAMAGED: usize = 20_000;

fn fuzz(schema: &str, seed: u64) {
    let seeds: Vec<Golden> = goldens()
        .into_iter()
        .filter(|golden| golden.schema == schema)
        .collect();
    let mut rng = Rng(seed);
    let (mut accepted, mut said) = (0, BTreeSet::new());
    for _ in 0..DAMAGED {
        let golden = &seeds[rng.below(seeds.len())];
        let bytes = rng.damage(&golden.bytes);
        match (golden.reread)(&bytes) {
            Ok(again) => {
                assert_eq!(
                    hex(&again),
                    hex(&bytes),
                    "{schema}: a second spelling of one value"
                );
                accepted += 1;
            }
            Err(error) => {
                registered(&error);
                said.insert(error.at());
            }
        }
    }
    println!(
        "{schema}: {DAMAGED} damaged frames, {accepted} accepted, refused at {} places",
        said.len()
    );
    assert!(
        accepted > 0 && said.len() > 1,
        "{schema}: the damage reached nothing"
    );
}

macro_rules! fuzzers {
    ($($name:ident: $schema:expr, $seed:literal;)+) => {
        $(#[test]
        fn $name() {
            fuzz($schema, $seed);
        })+

        /// A schema without a fuzzer would go unnoticed otherwise.
        #[test]
        fn every_decoder_has_a_fuzzer() {
            let fuzzed = BTreeSet::from([$($schema),+]);
            let all: BTreeSet<&str> = goldens().iter().map(|golden| golden.schema).collect();
            assert_eq!(fuzzed, all);
        }
    };
}

fuzzers! {
    fuzz_job_budget: BUDGET_DECL_SCHEMA, 1;
    fuzz_work_request: WORK_REQUEST_SCHEMA, 2;
    fuzz_eligibility: ELIGIBILITY_SCHEMA, 3;
    fuzz_gate_run_ref: GATE_RUN_REF_SCHEMA, 4;
    fuzz_runner_neutral_run: RUNNER_NEUTRAL_DOMAIN, 5;
    fuzz_receipt: RECEIPT_SCHEMA, 6;
    fuzz_outcome_summary: OUTCOME_SUMMARY_SCHEMA, 7;
    fuzz_checked_receipt: CHECKED_RECEIPT_SCHEMA, 8;
    fuzz_qualified_outcome: QUALIFIED_OUTCOME_SCHEMA, 9;
}

// ---- the receipts of WK0

macro_rules! committed {
    ($($path:literal),+ $(,)?) => {
        [$(($path, include_bytes!(concat!("../../../", $path)).as_slice())),+]
    };
}

/// Every `forl.receipt.v1` line under `evidence/` that was written before this crate. `scripts/e2e/bd_045_wire_golden.sh`
/// asks git for the list and compares.
const WK0: [(&str, &[u8]); 9] = committed![
    "evidence/BD-021/aarch64-a43fe50/receipt-aarch64-apple-darwin.jsonl",
    "evidence/BD-021/receipt-x86_64-unknown-linux-gnu.jsonl",
    "evidence/BD-021/x86_64-69f8f7a/receipt-x86_64-unknown-linux-gnu.jsonl",
    "evidence/BD-028/dsr-aarch64/B-fe92bd766a/receipt-B-aarch64-apple-darwin.jsonl",
    "evidence/BD-028/dsr-aarch64/C-3a08c11013/receipt-C-aarch64-apple-darwin.jsonl",
    "evidence/BD-028/dsr-aarch64/P-9864034548/receipt-P-aarch64-apple-darwin.jsonl",
    "evidence/BD-028/rch-x86_64/B-fe92bd766a/receipt-B-x86_64-unknown-linux-gnu.jsonl",
    "evidence/BD-028/rch-x86_64/C-3a08c11013/receipt-C-x86_64-unknown-linux-gnu.jsonl",
    "evidence/BD-028/rch-x86_64/P-9864034548/receipt-P-x86_64-unknown-linux-gnu.jsonl",
];
const LEDGER: &str = include_str!("../../../evidence/BD-045/superseding_receipts.jsonl");

/// None of the nine validates as it stands: a compile job has no catalogue, and `null` is not a digest. Each has a
/// superseding receipt in the ledger that cites it.
#[test]
fn wk0_receipts_decode_as_receipt_v1() {
    assert_eq!(LEDGER.lines().count(), WK0.len());
    for ((path, file), line) in WK0.iter().zip(LEDGER.lines()) {
        let reading = read_wk0_receipt(file).unwrap_or_else(|e| panic!("{path}: {e}"));
        assert_eq!(superseding_line(path, &reading), line);
        let receipt = &reading.receipt;
        assert_eq!(
            ReproducibilityReceipt::decode(&receipt.encode()).as_ref(),
            Ok(receipt)
        );
        assert_eq!(
            receipt.run.artifacts[SUPERSEDED],
            Digest32::of_content(file)
        );
        let lacking: Vec<&str> = reading.lacking.iter().map(|lack| lack.field).collect();
        let inputs = ["catalogue", "calendars", "battery_or_case"];
        assert!(
            inputs.iter().all(|input| lacking.contains(input)),
            "{path}: {lacking:?}"
        );
        assert_eq!(receipt.inputs_declared_none(), inputs);
        assert_eq!(
            lacking.contains(&"job_budget.work"),
            path.contains("BD-021")
        );
        assert!(receipt.gate_eligible.is_empty());
    }
}

/// One of BD-028's, with one change to its text.
fn wk0_with(from: &str, to: &str) -> Result<Wk0Reading, WireError> {
    let text = std::str::from_utf8(WK0[3].1).expect("UTF-8");
    assert!(text.contains(from), "nothing to change: {from}");
    read_wk0_receipt(text.replace(from, to).as_bytes())
}

/// A malformed line is reported by its field, and nothing is invented for it.
#[test]
fn a_malformed_wk0_receipt_is_reported_and_never_filled_in() {
    let budget = r#""mem_bytes":17179869184,"mem_gb":16.0,"#;
    let older = wk0_with(budget, r#""mem_gb":16.0,"#).expect("the older unit");
    assert_eq!(older.receipt.run.job_budget.mem_bytes, 16 << 30);
    assert!(
        older
            .lacking
            .iter()
            .any(|lack| lack.field == "job_budget.mem_bytes")
    );

    for (from, to, field) in [
        (budget, "", "job_budget.mem_bytes"),
        (
            budget,
            r#""mem_bytes":17179869185,"mem_gb":16.0,"#,
            "job_budget.mem_bytes",
        ),
        (budget, r#""mem_gb":0.0000000001,"#, "mem_gb"),
        (r#""cores":6,"#, "", "job_budget.cores"),
        (r#""cores":6,"#, r#""cores":-6,"#, "cores"),
        (r#""calendars":null,"#, "", "calendars"),
        (
            r#""calendars":null,"#,
            r#""calendars":"none","#,
            "calendars",
        ),
        (r#""lane":null,"#, r#""lane":"PublicObserved","#, "lane"),
        (
            r#""scope":null,"#,
            r#""scope":null,"surprise":1,"#,
            "schema",
        ),
        ("forl.receipt.v1", "forl.receipt.v2", "schema"),
        (r#""scope":"native""#, r#""scope":"everywhere""#, "host"),
        (r#""status":"fail""#, r#""status":"mostly""#, "status"),
        (
            r#""status":"fail""#,
            r#""status":"fail","more":1"#,
            "result",
        ),
        (r#""lane":null,"#, r#""lane":null,"lane":null,"#, "schema"),
        (r#""gate_runs":[]"#, r#""gate_runs":[1]"#, "gate_runs"),
        (
            r#""class":null"#,
            r#""class":"C0ExactCrossIsa""#,
            "determinism",
        ),
        (r#""class":null"#, r#""class":null,"more":1"#, "determinism"),
        (
            r#""worker_invariance":null"#,
            r#""worker_invariance":[]"#,
            "determinism",
        ),
        (r#""work":13},"lane""#, r#""work":14},"lane""#, "job_budget"),
        (r#""work":13"#, r#""work":13,"more":1"#, "job_budget"),
        (r#""mem_gb":16.0"#, r#""mem_gb":"16""#, "mem_gb"),
        (r#""run":{"#, r#""run":{"more":1,"#, "run"),
        (r#"[["fsleaf_manifest""#, r#"[["fsleaf_runs""#, "artifacts"),
        (
            r#"[["fsleaf_manifest""#,
            r#"[["superseded:forl.receipt.v1""#,
            "artifacts",
        ),
        (r#"[["fsleaf_manifest","#, "[[", "artifacts"),
        (
            r#""scope":"native""#,
            r#""scope":"native","more":1"#,
            "host",
        ),
        (r#""profile":"test""#, r#""profile":"tests""#, "profile"),
        (r#""stack_lock":"b3"#, r#""stack_lock":"zz"#, "stack_lock"),
        ("LocalSelfVerified", "IndependentAuditor", "verified_by"),
    ] {
        let error = wk0_with(from, to).expect_err(to);
        assert_eq!(error.at(), (RECEIPT_SCHEMA, field), "{error}");
        assert_eq!(registered(&error), unsupported());
    }
}

/// The new receipt is as strict as any other.
#[test]
fn a_wk0_receipt_with_an_empty_budget_is_not_superseded() {
    let none = wk0_with(r#""max_attempts":1"#, r#""max_attempts":0"#).expect_err("no attempt");
    assert_eq!(none.at(), (BUDGET_DECL_SCHEMA, "retries.max_attempts"));
}

#[test]
fn fuzz_wk0_receipt() {
    let mut rng = Rng(10);
    let mut accepted = 0;
    for _ in 0..2_000 {
        let which = rng.below(WK0.len());
        let bytes = rng.damage(WK0[which].1);
        if let Ok(reading) = read_wk0_receipt(&bytes) {
            assert_eq!(reading.original, Digest32::of_content(&bytes));
            assert_eq!(
                ReproducibilityReceipt::decode(&reading.receipt.encode()),
                Ok(reading.receipt)
            );
            accepted += 1;
        }
    }
    assert!(accepted > 0);
}
