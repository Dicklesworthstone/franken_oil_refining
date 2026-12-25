//! One fixed value of every frame, and frames with one planted fault each. `tests/bd_045.rs` and `examples/wire.rs` share
//! them, so what the end-to-end script feeds to a program is what the tests judge.

use forl_types::{
    Decoder, DependencyRef, DeterminismClaim, DeterminismClass, Digest32, Encoder, JsonValue,
    LaneTag, ReferenceKind, UtcInstant, WorkUnits, WorkerInvariance,
};
use forl_wire::*;
use std::collections::{BTreeMap, BTreeSet};

/// A decoder that gives back the bytes of what it read.
pub type Reread = fn(&[u8]) -> Result<Vec<u8>, WireError>;

pub struct Golden {
    pub name: &'static str,
    pub schema: &'static str,
    pub bytes: Vec<u8>,
    pub digest: Digest32,
    pub reread: Reread,
}

pub struct Planted {
    pub name: String,
    pub schema: &'static str,
    pub bytes: Vec<u8>,
    pub code: u16,
    /// The frame and the field that the refusal must name.
    pub at: (&'static str, &'static str),
}

pub const OUTPUT_TAG: &str = "forl.wire.test-output.v1";
pub const OUTPUT: &[u8] = b"42 barrels";

pub fn d(label: &str) -> Digest32 {
    Digest32::of("forl.wire.test.v1", label.as_bytes())
}

fn commit() -> GitRev {
    GitRev::parse("508bd303f53031d2f56257f38aefec0b2c59b7b0").expect("a commit")
}

pub fn budget() -> JobBudgetDecl {
    JobBudgetDecl {
        cores: 2,
        mem_bytes: 512 * 1024 * 1024,
        wall_ns: 600_000_000_000,
        work: WorkUnits(10_000),
        poll_quota: 500,
        priority: 128,
        retries: RetryPolicyDecl { max_attempts: 3 },
        scratch: ScratchQuotaDecl {
            build_ssd_bytes: 1024 * 1024,
            big_scratch_bytes: 4 * 1024 * 1024,
        },
    }
}

pub fn request() -> WorkRequest {
    WorkRequest {
        worker_generation: 7,
        stack_lock: d("lock"),
        catalogue: d("catalogue"),
        budget: budget(),
        operation: "fcc_l1_step".into(),
        body: d("body"),
        inputs: BTreeMap::from([("feed".into(), d("feed")), ("unit card".into(), d("card"))]),
    }
}

/// Every optional field absent, every list empty.
pub fn receipt() -> ReproducibilityReceipt {
    ReproducibilityReceipt {
        lane: None,
        gate_eligible: BTreeSet::new(),
        target_triple: "x86_64-unknown-linux-gnu".into(),
        rustc_version: "rustc 1.100.0-nightly (2026-08-30)".into(),
        profile: BuildProfile::Test,
        stack_lock: d("lock"),
        catalogue: d("catalogue"),
        calendars: declared_none("calendars"),
        battery_or_case: d("case"),
        transcript_or_input_root: d("inputs"),
        determinism: DeterminismClaim {
            class: DeterminismClass::C0ExactCrossIsa,
            host: HostScope::CrossIsa,
            workers: WorkerInvariance::new(vec![1, 2, 4, 8], true, false, false)
                .expect("worker counts"),
            weakest: DependencyRef {
                kind: ReferenceKind::parse("kernel").expect("a kind"),
                digest: d("kernel"),
            },
            denominator: 12,
        },
        scope: None,
        verified_by: VerificationOrigin::LocalSelfVerified,
        output: Digest32::of(OUTPUT_TAG, OUTPUT),
        fa_bundle: None,
        run: RunnerNeutralRun {
            source_commit: commit(),
            job_manifest: d("manifest"),
            dependency_closure: d("closure"),
            toolchain: d("nightly-2026-08-31"),
            host: HostScope::SameIsa,
            result: RunResult::Pass,
            artifacts: BTreeMap::from([
                ("bd_045.log".into(), d("log")),
                ("goldens".into(), d("goldens")),
            ]),
            job_budget: budget(),
        },
        gate_runs: BTreeSet::new(),
    }
}

pub fn eligibility(claim_kind: &str) -> EligibilityDto {
    EligibilityDto {
        claim_kind: claim_kind.into(),
        provenance: LaneTag::SyntheticTruth,
        destination: "internal".into(),
        verifier_scope: "known_answer".into(),
    }
}

pub fn gate_run(arm: Option<&str>, finished: Option<i64>) -> GateRunRefDto {
    GateRunRefDto {
        gate: "G-SUB-REPLAY".into(),
        predicate: d("predicate"),
        arm: arm.map(str::to_owned),
        scope: d("scope"),
        configuration: d("configuration"),
        inputs: BTreeSet::from([d("receipt-1"), d("receipt-2")]),
        started: UtcInstant(1_766_000_000_000_000_000),
        finished: finished.map(UtcInstant),
        revision: commit(),
    }
}

/// Every optional field present, every list with two members.
fn full_receipt() -> ReproducibilityReceipt {
    ReproducibilityReceipt {
        lane: Some(LaneTag::SyntheticTruth),
        gate_eligible: BTreeSet::from([eligibility("known_answer"), eligibility("conservation")]),
        scope: Some(d("scope manifest")),
        verified_by: VerificationOrigin::CiRun {
            id: "rch-1".into(),
            sha: commit(),
        },
        fa_bundle: Some(d("bundle")),
        gate_runs: BTreeSet::from([
            gate_run(Some("M1"), Some(1_766_000_060_000_000_000)),
            gate_run(None, None),
        ]),
        ..receipt()
    }
}

/// The reply to [`request`], with a run that failed unless the job completed.
pub fn checked(outcome: OutcomeSummary) -> CheckedReceipt {
    let mut receipt = receipt();
    if !matches!(outcome, OutcomeSummary::Completed { .. }) {
        receipt.run.result = RunResult::Fail;
        receipt.output = declared_none("output");
    }
    CheckedReceipt {
        request_id: request().request_id(),
        worker_generation: 7,
        outcome,
        receipt,
    }
}

pub fn success() -> QualifiedOutcome {
    QualifiedOutcome::completed(checked(OutcomeSummary::Completed {
        output_digest: Digest32::of(OUTPUT_TAG, OUTPUT),
    }))
    .expect("a success")
}

fn reread<T: CanonicalRecord<Error = WireError>>(bytes: &[u8]) -> Result<Vec<u8>, WireError> {
    T::decode(bytes).map(|value| value.encode())
}

fn golden<T: CanonicalRecord<Error = WireError>>(name: &'static str, value: &T) -> Golden {
    let bytes = value.encode();
    Golden {
        name,
        schema: T::SCHEMA,
        digest: Digest32::of(T::SCHEMA, &bytes),
        bytes,
        reread: reread::<T>,
    }
}

pub fn goldens() -> Vec<Golden> {
    let stopped = |checkpoint: Option<Digest32>| QualifiedOutcome::Cancelled {
        resumable_checkpoint: checkpoint,
    };
    let refused = |code, subcase: Option<&str>| QualifiedOutcome::Refused {
        code,
        subcase: subcase.map(str::to_owned),
        detail: "the work budget is used up".into(),
    };
    let asking = QualifiedOutcome::Indeterminate {
        query: "query_commit_anchor".into(),
    };
    vec![
        golden("job-budget", &budget()),
        golden("work-request", &request()),
        golden(
            "work-request/no-inputs",
            &WorkRequest {
                inputs: BTreeMap::new(),
                ..request()
            },
        ),
        golden("eligibility", &eligibility("known_answer")),
        golden(
            "gate-run-ref",
            &gate_run(Some("M1"), Some(1_766_000_060_000_000_000)),
        ),
        golden("gate-run-ref/under-way", &gate_run(None, None)),
        golden("runner-neutral-run", &receipt().run),
        golden("receipt", &receipt()),
        golden(
            "receipt/scope",
            &ReproducibilityReceipt {
                scope: Some(d("scope manifest")),
                ..receipt()
            },
        ),
        golden(
            "receipt/fa-bundle",
            &ReproducibilityReceipt {
                fa_bundle: Some(d("bundle")),
                verified_by: VerificationOrigin::IndependentAuditor,
                ..receipt()
            },
        ),
        golden("receipt/everything", &full_receipt()),
        golden("outcome-summary/completed", &success().summary()),
        golden("outcome-summary/cancelled", &stopped(None).summary()),
        golden(
            "outcome-summary/checkpoint",
            &stopped(Some(d("checkpoint"))).summary(),
        ),
        golden("outcome-summary/refused", &refused(903, None).summary()),
        golden("outcome-summary/indeterminate", &asking.summary()),
        golden("checked-receipt/completed", &checked(success().summary())),
        golden(
            "checked-receipt/cancelled",
            &checked(stopped(None).summary()),
        ),
        golden(
            "checked-receipt/refused",
            &checked(refused(903, None).summary()),
        ),
        golden("checked-receipt/indeterminate", &checked(asking.summary())),
        golden("qualified-outcome/completed", &success()),
        golden("qualified-outcome/cancelled", &stopped(None)),
        golden(
            "qualified-outcome/checkpoint",
            &stopped(Some(d("checkpoint"))),
        ),
        golden("qualified-outcome/refused", &refused(903, None)),
        golden(
            "qualified-outcome/refused-subcase",
            &refused(505, Some("derived_id_mismatch")),
        ),
        golden("qualified-outcome/indeterminate", &asking),
    ]
}

/// A schema's own tag and its decoder.
pub fn reader(schema: &str) -> Option<(&'static str, Reread)> {
    goldens()
        .into_iter()
        .find(|golden| golden.schema == schema)
        .map(|golden| (golden.schema, golden.reread))
}

pub fn fields(bytes: &[u8]) -> Vec<Vec<u8>> {
    let mut reader = Decoder::new("a frame of the test's own", bytes);
    let mut fields = Vec::new();
    while !reader.is_empty() {
        fields.push(reader.field().expect("a field").to_vec());
    }
    fields
}

pub fn join(fields: &[Vec<u8>]) -> Vec<u8> {
    let mut out = Encoder::new();
    for field in fields {
        out.field(field);
    }
    out.into_bytes()
}

/// The frame with another value in one of its fields.
pub fn with_field(bytes: &[u8], index: usize, value: &[u8]) -> Vec<u8> {
    let mut all = fields(bytes);
    all[index] = value.to_vec();
    join(&all)
}

/// Every field of every frame after its tag, by the golden that shows it. A name with `?` in front may be empty.
pub const FIELDS: [(&str, &[&str]); 10] = [
    (
        "job-budget",
        &[
            "cores",
            "mem_bytes",
            "wall_ns",
            "work",
            "poll_quota",
            "priority",
            "retries.max_attempts",
            "scratch.build_ssd_bytes",
            "scratch.big_scratch_bytes",
        ],
    ),
    (
        "work-request",
        &[
            "worker_generation",
            "stack_lock",
            "catalogue",
            "budget",
            "operation",
            "body",
            "?inputs",
        ],
    ),
    (
        "eligibility",
        &["claim_kind", "provenance", "destination", "verifier_scope"],
    ),
    (
        "gate-run-ref",
        &[
            "gate",
            "predicate",
            "arm",
            "arm",
            "scope",
            "configuration",
            "?inputs",
            "started",
            "?finished",
            "revision",
        ],
    ),
    (
        "runner-neutral-run",
        &[
            "source_commit",
            "job_manifest",
            "dependency_closure",
            "toolchain",
            "host",
            "result",
            "?artifacts",
            "job_budget",
        ],
    ),
    (
        "receipt/everything",
        &[
            "?lane",
            "?gate_eligible",
            "target_triple",
            "rustc_version",
            "profile",
            "stack_lock",
            "catalogue",
            "calendars",
            "battery_or_case",
            "transcript_or_input_root",
            "determinism",
            "?scope",
            "verified_by",
            "verified_by",
            "verified_by",
            "output",
            "?fa_bundle",
            "run",
            "?gate_runs",
        ],
    ),
    (
        "outcome-summary/checkpoint",
        &["outcome", "?resumable_checkpoint"],
    ),
    ("outcome-summary/indeterminate", &["outcome", "query"]),
    (
        "checked-receipt/completed",
        &["request_id", "worker_generation", "outcome", "receipt"],
    ),
    ("qualified-outcome/completed", &["outcome", "receipt"]),
];
/// The numbers that may not be zero. No digest may be, either.
const POSITIVE: [&str; 4] = ["cores", "mem_bytes", "wall_ns", "retries.max_attempts"];
/// The lists, with the number of fields that one member takes.
const LISTS: [(&str, &str, usize); 5] = [
    ("work-request", "?inputs", 2),
    ("runner-neutral-run", "?artifacts", 2),
    ("gate-run-ref", "?inputs", 1),
    ("receipt/everything", "?gate_eligible", 1),
    ("receipt/everything", "?gate_runs", 1),
];

fn golden_bytes(name: &str) -> (&'static str, Vec<u8>) {
    let golden = goldens().into_iter().find(|golden| golden.name == name);
    let golden = golden.expect("a golden");
    (golden.schema, golden.bytes)
}

pub fn planted() -> Vec<Planted> {
    let mut all = Vec::new();
    let mut plant =
        |name: String, schema: &'static str, bytes: Vec<u8>, at: (&'static str, &'static str)| {
            all.push(Planted {
                name,
                schema,
                bytes,
                code: 902,
                at,
            });
        };
    for golden in goldens() {
        let Golden {
            name,
            schema,
            bytes,
            ..
        } = golden;
        let later = format!("{}v2", schema.trim_end_matches("v1"));
        let after = (schema, "after the last field");
        plant(
            format!("unknown-version/{name}"),
            schema,
            with_field(&bytes, 0, later.as_bytes()),
            (schema, "schema"),
        );
        let mut extra = fields(&bytes);
        extra.push(b"a later schema's field".to_vec());
        plant(format!("unknown-field/{name}"), schema, join(&extra), after);
        let mut trailing = bytes;
        trailing.push(0x01);
        plant(format!("trailing-byte/{name}"), schema, trailing, after);
    }
    // The same inside the records of `forl-types` that a frame holds, and a value there that means nothing.
    for (name, field, index) in [
        ("eligibility", "provenance", 2),
        ("runner-neutral-run", "host", 5),
        ("receipt/everything", "lane", 1),
        ("receipt/everything", "determinism", 11),
    ] {
        let (schema, bytes) = golden_bytes(name);
        let record = fields(&bytes)[index].clone();
        let mut later = fields(&record)[0].clone();
        *later.last_mut().expect("a version") = b'2';
        let mut extra = fields(&record);
        extra.push(b"a later schema's field".to_vec());
        // The class of a determinism claim is a record of its own.
        let value = &fields(&record)[1];
        let nonsense = match value.len() {
            1 => vec![9],
            _ => with_field(value, 1, &[9]),
        };
        for (kind, inside) in [
            ("unknown-version", with_field(&record, 0, &later)),
            ("unknown-field", join(&extra)),
            ("no-such-value", with_field(&record, 1, &nonsense)),
        ] {
            let bytes = with_field(&bytes, index, &inside);
            plant(
                format!("{kind}/{name}.{field}"),
                schema,
                bytes,
                (schema, field),
            );
        }
    }

    for (name, names) in FIELDS {
        let (schema, bytes) = golden_bytes(name);
        let values = fields(&bytes);
        assert_eq!(
            values.len(),
            names.len() + 1,
            "{name}: a field without a name"
        );
        for (index, field) in (1..).zip(names) {
            let (field, required) = field
                .strip_prefix('?')
                .map_or((*field, true), |f| (f, false));
            let at = (schema, field);
            let id = format!("{name}.{field}.{index}");
            if required {
                plant(
                    format!("missing/{id}"),
                    schema,
                    with_field(&bytes, index, &[]),
                    at,
                );
            }
            let size = values[index].len();
            if size == 32 || POSITIVE.contains(&field) {
                let zeros = with_field(&bytes, index, &vec![0; size]);
                plant(format!("zero/{id}"), schema, zeros, at);
            }
        }
    }
    for (name, field, width) in LISTS {
        let (schema, bytes) = golden_bytes(name);
        let (_, names) = FIELDS
            .iter()
            .find(|(of, _)| *of == name)
            .expect("its fields");
        let index = 1 + names.iter().position(|of| *of == field).expect("the list");
        let at = (schema, &field[1..]);
        let list = fields(&fields(&bytes)[index]);
        let first = &list[..width];
        let twice = with_field(&bytes, index, &join(&[first, first].concat()));
        plant(format!("twice/{name}.{}", at.1), schema, twice, at);
        let turned = with_field(&bytes, index, &join(&[&list[width..], first].concat()));
        plant(format!("out-of-order/{name}.{}", at.1), schema, turned, at);
        if width == 2 {
            let nameless = with_field(&bytes, index, &join(&[Vec::new(), list[1].clone()]));
            plant(format!("nameless/{name}.{}", at.1), schema, nameless, at);
        }
        if list[width - 1].len() == 32 {
            let mut unset = first.to_vec();
            unset[width - 1] = vec![0; 32];
            let unset = with_field(&bytes, index, &join(&unset));
            plant(format!("zero/{name}.{}", at.1), schema, unset, at);
        }
    }
    let null = with_field(&receipt().run.encode(), 1, &[b'0'; 40]);
    let at = (RUNNER_NEUTRAL_DOMAIN, "source_commit");
    plant(
        "null/runner-neutral-run.source_commit".into(),
        at.0,
        null,
        at,
    );
    let ended = with_field(&golden_bytes("gate-run-ref").1, 9, &0i64.to_le_bytes());
    let at = (GATE_RUN_REF_SCHEMA, "finished");
    plant("ends-before-it-starts/gate-run-ref".into(), at.0, ended, at);
    // A receipt is no better than the run in it.
    let whole = receipt().encode();
    for (index, field) in [(8, "job_budget"), (2, "job_manifest")] {
        let run = with_field(&receipt().run.encode(), index, &[]);
        plant(
            format!("run-without/receipt.{field}"),
            RECEIPT_SCHEMA,
            with_field(&whole, 16, &run),
            (RUNNER_NEUTRAL_DOMAIN, field),
        );
    }
    plant(
        "no-lane/gate_eligible".into(),
        RECEIPT_SCHEMA,
        with_field(&full_receipt().encode(), 1, &[]),
        (RECEIPT_SCHEMA, "gate_eligible"),
    );

    let reply = checked(success().summary()).encode();
    plant(
        "whole-outcome/checked-receipt".into(),
        CHECKED_RECEIPT_SCHEMA,
        with_field(&reply, 3, &success().encode()),
        (OUTCOME_SUMMARY_SCHEMA, "schema"),
    );
    let refused = OutcomeSummary::Refused {
        code: 903,
        subcase: None,
    };
    plant(
        "refused-but-passed/checked-receipt".into(),
        CHECKED_RECEIPT_SCHEMA,
        with_field(&reply, 3, &refused.encode()),
        (CHECKED_RECEIPT_SCHEMA, "receipt"),
    );
    // A code that nobody can raise: out of every family, never registered, and the retired 507.
    for code in [0u16, 799, 507, u16::MAX] {
        let unknown = OutcomeSummary::Refused {
            code,
            subcase: None,
        };
        plant(
            format!("unregistered-{code}/outcome-summary"),
            OUTCOME_SUMMARY_SCHEMA,
            unknown.encode(),
            (OUTCOME_SUMMARY_SCHEMA, "code"),
        );
    }
    let of_another_code = OutcomeSummary::Refused {
        code: 903,
        subcase: Some("derived_id_mismatch".into()),
    };
    plant(
        "subcase-of-505/outcome-summary".into(),
        OUTCOME_SUMMARY_SCHEMA,
        of_another_code.encode(),
        (OUTCOME_SUMMARY_SCHEMA, "subcase"),
    );
    // What a job that did not complete has not made.
    for (name, outcome) in [
        (
            "cancelled",
            OutcomeSummary::Cancelled {
                resumable_checkpoint: None,
            },
        ),
        ("refused", refused.clone()),
        (
            "indeterminate",
            OutcomeSummary::Indeterminate {
                query: "query_commit_anchor".into(),
            },
        ),
    ] {
        let mut with_output = checked(outcome);
        with_output.receipt.output = receipt().output;
        plant(
            format!("output-of-a-{name}-job/checked-receipt"),
            CHECKED_RECEIPT_SCHEMA,
            with_output.encode(),
            (CHECKED_RECEIPT_SCHEMA, "output"),
        );
    }
    plant(
        "receipt-of-a-refusal/qualified-outcome".into(),
        QUALIFIED_OUTCOME_SCHEMA,
        with_field(&success().encode(), 2, &checked(refused).encode()),
        (QUALIFIED_OUTCOME_SCHEMA, "receipt"),
    );
    let elsewhere = OutcomeSummary::Completed {
        output_digest: d("another output"),
    };
    all.push(Planted {
        name: "another-output/checked-receipt".into(),
        schema: CHECKED_RECEIPT_SCHEMA,
        bytes: with_field(&reply, 3, &elsewhere.encode()),
        code: 505,
        at: (CHECKED_RECEIPT_SCHEMA, "digest"),
    });
    all
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// One line of the goldens' table: name, schema, digest, bytes.
pub fn golden_line(golden: &Golden) -> String {
    format!(
        "{}\t{}\t{}\t{}",
        golden.name,
        golden.schema,
        golden.digest,
        hex(&golden.bytes)
    )
}

/// One line of the ledger of superseding receipts.
pub fn superseding_line(path: &str, reading: &Wk0Reading) -> String {
    let text = |text: String| JsonValue::String(text);
    JsonValue::Object(vec![
        ("original".into(), text(path.into())),
        ("original_blake3".into(), text(reading.original.to_string())),
        (
            "lacking".into(),
            JsonValue::Object(
                reading
                    .lacking
                    .iter()
                    .map(|lack| (lack.field.into(), text(lack.written.into())))
                    .collect(),
            ),
        ),
        (
            "receipt_digest".into(),
            text(reading.receipt.digest().to_string()),
        ),
        ("receipt".into(), text(hex(&reading.receipt.encode()))),
    ])
    .render()
}
