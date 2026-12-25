# BD-045: the frames of every process boundary, and `forl.receipt.v1`

Code: `c9e589ce`. An independent reader read it in two rounds (last section). Nothing here claims a current qualification of a gate.

| Criterion | Where it is shown |
|---|---|
| Golden round trip on both architectures | "Goldens" below; `goldens/`; step 5 in each host's `e2e.jsonl` |
| An unknown schema version and an unknown field refuse 902, exit 5 | `unknown_schema_version_refuses_902_exit5`, `unknown_field_refuses_902`; "Planted faults" below |
| A receipt without its job budget fails | `receipt_without_job_budget_fails_validation` |
| A receipt without its inputs' digests fails | `receipt_without_input_digests_fails_validation`; the table `FIELDS` in `crates/forl-wire/tests/support/samples.rs` names every field of every frame |
| The budget has exactly the fields of §58.5's `JobBudget`, and planted drift fails | `parity.txt`: the test `xtask/bd_045_parity` and `xtask check-budget-parity`. `xtask lint all` runs the check from phase M0 on |
| Every committed WK0 receipt decodes, or is reported and superseded | "Older receipts" below; `superseding_receipts.jsonl` |
| The success variant is distinct and its name is frozen by the goldens | `Completed` in `tests/fixtures/bd_045/goldens.tsv`; `qualified_outcome_success_variant_name_frozen_by_golden` |
| Each decoder has a fuzz target | "Fuzzers" below; `every_decoder_has_a_fuzzer` |

Records: `x86_64-unknown-linux-gnu/` and `aarch64-apple-darwin/`, each written by `scripts/e2e/bd_045_wire_golden.sh` on a host of that architecture: the test output (48 tests), the
five steps, and every refusal.

## Goldens

26 frames of nine schemas. Both hosts write the same bytes and digests. The program itself wrote the fixture, so the fixture alone shows that nothing changes from here on and between
hosts, not that the first bytes were right. For that, the reader wrote all 26 a second time in Python, and they came out equal; `second_reader/NOTES.md` says what it took from the goldens
and what from the tests. One frame, the job budget, is also written out by hand in `a_frame_is_spelled_as_the_contract_says`. `the_contract_lists_the_fields_of_every_frame` holds the
table in `CONTRACT.md` against all of them.

## Planted faults

202 frames with one fault each: a digest or a text left out, a member out of order or twice, another version, a field or a byte more, an output that is not the receipt's or that no
finished job made, a refusal that nobody can raise. The program
`crates/forl-signer/examples/wire.rs` reads each in a process of its own, and the script compares code, exit and field with what belongs to the fault. The codes are 902 (exit 5) and 505
(exit 8).

And the other way round: does a test fail when the code is wrong? `faults.txt` lists 117 changes of one place in `crates/forl-wire/src`, each a check left out or a comparison turned.
The tests notice all 117. In the first round they missed 51 of 123. The table `FIELDS`, the test on the sender's side and the planted WK0 lines came out of that. The changes are of a dozen
simple kinds, each on one line of code; this says nothing about faults of another kind.

## Fuzzers

Each of the nine frame decoders gets 20,000 damaged frames from a fixed seed, and the reader of the WK0 lines 2,000. None may panic, and what is still accepted has to be the only spelling
of its value. This is no `cargo fuzz` target: coverage does not guide it. It runs with every test.

## Older receipts

The nine receipts of week 0 (`evidence/BD-021`, `evidence/BD-028`) are JSON lines, and none validates as `forl.receipt.v1`: a compile job wrote `null` for its catalogue, its calendars and
its case, and claimed no class of determinism. `superseding_receipts.jsonl` has one line for each: the digest of the original, the fields that it lacks, what the new receipt says there, and
the new receipt's bytes. The three of BD-021 also give their budget only in cores, gigabytes and minutes. No original was changed. Four of them failed, and the name of the step that failed
stays in the original, because the plan's receipt has no place for it.

## Not covered

- Nothing outside these tests sends a `WorkRequest` yet. Its receivers are BD-099 (the FrankenSim worker) and BD-254 (the search worker). The refusals 901 and 915 are built here and
  raised there.
- `forl-signer` is the only program that writes `forl.receipt.v1` through this crate. `xtask receipt write` still writes JSON.
- ADR-017 holds: these goldens freeze no durable schema.

## What the independent reader found

Another Claude session read `e263654d` without having written any of it. All three points were right, and the tests had missed them:

1. `CheckedReceipt::answers` demanded the request's lock, catalogue and worker generation of every reply. A receiver refuses with 901, 915 or 904 because its own are different, so an
   honest refusal was no answer, and only a false one passed. Of a refusal it asks only the request's id now: `a_refusal_answers_with_what_the_receiver_has`.
2. A reply whose job did not complete could name an output. It has to say that there is none: the planted frames `output-of-a-*-job`.
3. A refusal could carry any number as its code. The code has to be one that can be raised, and the subcase one of its own: `a_refusal_carries_a_code_that_can_be_raised` compares all
   65,536 numbers with what `forl-types` lets somebody raise.

The one-place changes of `faults.txt` could not have found the first: they show that the tests hold the code to what it does, not that this is what it should do.

It read the mend and the tests in `c601c53d` next, wrote the frames and the ledger's receipts a second time, and found no defect and three small points:

1. A lane, a host or a determinism claim of another version inside a frame refused under this crate's own 902 and not as the codec's refusal, unlike every other frame. Twelve more planted
   frames cover it.
2. An absent lane departs from §62.6, which writes `lane: LaneTag`. `CONTRACT.md` says so now.
3. The host's name of the older receipts has no place in the plan's receipt and stays in the original only. `CONTRACT.md` says that too.

It read the change that answers these points, and not the table of fields and its test, which came after. It ran no test.
