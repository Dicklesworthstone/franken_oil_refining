# `forl-wire` contract

Layer S0 (substrate and formats), codename Flange. In the workspace since M0 (§56, §60.3, §62.6; BD-045).

## Charter

The one byte-level contract at every FORL process and island boundary (INV-OWN-09): the request, the receipt that answers it, the outcome its caller holds, the comparison of locks that comes before any work, and `forl.receipt.v1`, the receipt of a run.

## API

Every frame implements `forl_types::CanonicalRecord` (`encode`, `decode`, `SCHEMA`); `Verified::<T>::from_wire(id, bytes)` also checks the id that came with the bytes.

- `budget`: `JobBudgetDecl` with `RetryPolicyDecl` and `ScratchQuotaDecl`, field for field `forl-runtime`'s job budget (§58.5). `xtask check-budget-parity` compares the declarations; neither crate depends on the other. A budget without cores, memory, time or an attempt is refused.
- `frame`: `WorkRequest`, `CheckedReceipt`, `OutcomeSummary`, `QualifiedOutcome`, `CancelKindDto` with §58.6's table, `PreflightVerdict` and `stack_lock_preflight` (X2 #126: 901, 915).
- `receipt`: `ReproducibilityReceipt` (`forl.receipt.v1`, §62.6), `RunnerNeutralRun` (EDR C12), `GitRev`, `BuildProfile`, `RunResult`, `VerificationOrigin`, `EligibilityDto`, `GateRunRefDto`, `declared_none`, `no_determinism_claim`.
- `wk0`: `read_wk0_receipt` for the JSON receipts written before this crate.
- `error`: `WireError`, which names the frame and the field. `Refusal::try_from` gives the registered refusal. `forl-types`' codec refuses another version, a field too many and bytes that are no fields, and its refusal is relayed: 902 `canonical_decode_rejected` (exit 5). That is so for a record of `forl-types` inside a frame too (lane, host, determinism). A value that reads and cannot be right is this crate's own 902 `input_schema_unsupported` (exit 5). A digest that is not the digest of what came with it is 505 `derived_id_mismatch` (exit 8).

`crates/forl-signer/examples/wire.rs` reads and writes the frames on standard input and output, for `scripts/e2e/bd_045_wire_golden.sh`. It stands there because an S0 crate does no IO, its examples included.

`CheckedReceipt::answers(&request)` is the check that a caller needs before it uses a reply: a valid receipt of another job, or one under other locks or another budget, is not the answer. Of a refusal it asks only that it names the request.

## Bytes

A frame is a list of fields in their declared order, each its length (LEB128) and then its bytes (`forl_types::Encoder`). The first field is the schema tag, and the tag ends in the version. Integers are little-endian and of fixed width.

- A list or a set is one field that holds its members in the same way, in strictly ascending order. An empty list is an empty field.
- A frame inside a frame is one field with its own tag.
- An absent digest, time or frame is an empty field. An absent text is the byte 0; a present one is the byte 1 and a field with the text.
- One value has one spelling. A decoder refuses another version, a field it does not know, anything after the last field, a member out of order and a digest of zeros.

The fields after the tag, in their order. A `?` means that the value can be absent.

| Frame | Fields |
|---|---|
| `forl.wire.job-budget.v1` | `cores` u16, `mem_bytes` u64, `wall_ns` u64, `work` u64, `poll_quota` u32, `priority` u8, `retries.max_attempts` u32, `scratch.build_ssd_bytes` u64, `scratch.big_scratch_bytes` u64 |
| `forl.wire.work-request.v1` | `worker_generation` u64, `stack_lock` digest, `catalogue` digest, `budget` frame, `operation` text, `body` digest, `inputs` list |
| `forl.wire.eligibility.v1` | `claim_kind` text, `provenance` frame, `destination` text, `verifier_scope` text |
| `forl.wire.gate-run-ref.v1` | `gate` text, `predicate` digest, `arm` text?, `scope` digest, `configuration` digest, `inputs` list, `started` i64, `finished` i64?, `revision` commit |
| `forl.runner-neutral-run.v1` | `source_commit` commit, `job_manifest` digest, `dependency_closure` digest, `toolchain` digest, `host` frame, `result` text, `artifacts` list, `job_budget` frame |
| `forl.receipt.v1` | `lane` frame?, `gate_eligible` list, `target_triple` text, `rustc_version` text, `profile` text, `stack_lock` digest, `catalogue` digest, `calendars` digest, `battery_or_case` digest, `transcript_or_input_root` digest, `determinism` frame, `scope` digest?, `verified_by` origin, `output` digest, `fa_bundle` digest?, `run` frame, `gate_runs` list |
| `forl.wire.outcome-summary.v1` `Completed` | `outcome` text, `output_digest` digest |
| `forl.wire.outcome-summary.v1` `Cancelled` | `outcome` text, `resumable_checkpoint` digest? |
| `forl.wire.outcome-summary.v1` `Refused` | `outcome` text, `code` u16, `subcase` text? |
| `forl.wire.outcome-summary.v1` `Indeterminate` | `outcome` text, `query` text |
| `forl.wire.checked-receipt.v1` | `request_id` digest, `worker_generation` u64, `outcome` frame, `receipt` frame |
| `forl.wire.qualified-outcome.v1` `Completed` | `outcome` frame, `receipt` frame |
| `forl.wire.qualified-outcome.v1` `Cancelled` | `outcome` frame |
| `forl.wire.qualified-outcome.v1` `Refused` | `outcome` frame, `detail` text |
| `forl.wire.qualified-outcome.v1` `Indeterminate` | `outcome` frame |

- `outcome` as a text is the variant's name. As a frame it is the outcome summary, and the `receipt` after it in a qualified outcome is the checked receipt.
- A `commit` is its 40 hexadecimal digits as text. An `origin` is the byte 1 (`LocalSelfVerified`), the byte 2 (`IndependentAuditor`), or the byte 0 (`CiRun`) and two more fields: the run's id as text, and its commit.
- `inputs` of a request and `artifacts` of a run hold a name and a digest for each member, in the order of the names' bytes. `inputs` of a gate run holds digests. `gate_eligible` and `gate_runs` hold frames.
- `lane` and `provenance` (`forl.lane-tag.v1`), `host` (`forl.host-scope.v1`) and `determinism` (`forl.determinism-claim.v1`) are frames of `forl-types`.
- The digest of a frame is `Digest32::of(tag, frame)`: the BLAKE3 of the tag as a field, followed by the frame.

`tests/fixtures/bd_045/goldens.tsv` holds the bytes and the digest of 26 frames. They fix the names on the wire too: the success is called `Completed` (P1 ruling S1 G02-46). ADR-017 still stands: nothing here freezes a durable schema.

## What a receipt says

- **Inputs.** `stack_lock`, `catalogue`, `calendars`, `battery_or_case`, `transcript_or_input_root` and `output` must be there. A job that had no calendars says so with `declared_none("calendars")`, and `inputs_declared_none` finds it again; leaving the field out is refused.
- **Lane.** §62.6 gives every receipt the lane of the world that supplied its evidence. A build or a key ceremony has no such world: its lane is absent, and it may then name no use in `gate_eligible`. This departs from §62.6, which writes `lane: LaneTag`: no lane would be true there, and a made-up one could be cited.
- **Eligibility and gate runs** are plain data here (P1 ruling S1 G02-45). This crate checks that they are well formed and in order; `forl-vv` checks whether they are deserved. An empty `gate_runs`, an absent `fa_bundle` and a receipt that verified itself are all valid here.
- **Outcome.** A `CheckedReceipt` holds the summary of the outcome, never an outcome with a receipt in it. The summary and the receipt must tell of one job. A job that did not complete has no output, and its reply says so with `declared_none("output")`; what a cancelled job leaves behind is its checkpoint or an artifact.
- **Refusal.** A receiver that refuses writes its own worker generation, stack lock and catalogue into the reply, not the ones it was sent. For 901, 904 and 915 they differ from the request's, and that is how the caller learns what the receiver has. The code and the subcase must be ones that `forl-types` registers and that can be raised. A peer with a newer registry has another stack lock, so it answers with 901, which every version knows.

## Older receipts

`xtask receipt write` and BD-028's script wrote receipts as JSON lines in week 0. None of the nine committed ones validates as it stands, because a compile job has `null` for catalogue, calendars and case. `evidence/BD-045/superseding_receipts.jsonl` holds one new receipt for each. It cites the original's BLAKE3 in `run.artifacts["superseded:forl.receipt.v1"]`, and the ledger lists every field that the original lacks beside what the new receipt says there: "declared none", an exact conversion (gigabytes to bytes, minutes to nanoseconds), or the weakest claim there is. `failed_step`, the name of the host (`label`) and the log profile's own fields stay in the original only. A line without cores, memory or time is refused, never filled in.

The first form of `forl.receipt.v1` in this crate (until December 2026) had other fields under the same tag. No committed file holds one, and this decoder refuses it.

## Invariants

- `#![forbid(unsafe_code)]` at the crate root (L-11).
- S0 does no IO (L-2): bytes in, values out; no `Cx`, no files, no network, no clock.
- The only FORL dependency is `forl-types` (§60.3).
- No decoder panics on any bytes. `tests/bd_045.rs` damages the goldens at random from a fixed seed, 20,000 times per decoder, and checks that what is still accepted is the one spelling of its value. That is no proof and is not guided by coverage.

## Determinism

C0 across architectures: integers, text and BLAKE3 only.

## Budget

2–4 kLOC at M6 (§60.3).

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "error", paths = ["src/error.rs"], forbid_imports = ["codec", "budget", "receipt", "frame", "wk0"] },
  { name = "codec", paths = ["src/codec.rs"], forbid_imports = ["budget", "receipt", "frame", "wk0"] },
  { name = "budget", paths = ["src/budget.rs"], forbid_imports = ["receipt", "frame", "wk0"] },
  { name = "receipt", paths = ["src/receipt.rs"], forbid_imports = ["frame", "wk0"] },
  { name = "frame", paths = ["src/frame.rs"], forbid_imports = ["wk0"] },
  { name = "wk0", paths = ["src/wk0.rs"], forbid_imports = ["frame"] },
]
```
