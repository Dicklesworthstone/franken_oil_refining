# BD-030: `SimTimeNs`, `TimeAxis`, `QuadTemporalStamp` and `ClockDecl` (ADR-024)

Bead `forl-types-time-w6l`. The time types were written by the parallel implementation stream, outside the tracker.
An independent verifier, which did not write them, checked this bead's acceptance twice:

- **At `7960045`: NOT CLOSABLE.** `bd_030` passed 13/13 on both ISAs, but these were missing:
  - a full-width property test for the ±292.27-year range (the generator drew from [-128, 127]);
  - any `Tick` retired-alias record or tombstone scan;
  - compile-fail checks for bare instants;
  - 10^4 cases for the collected-ordering laws;
  - the e2e script and the closing evidence.
- **Fixes in `491cda4`:**
  - `full_width_i64_arithmetic_is_checked_and_round_trips` and `the_range_is_plus_or_minus_292_27_years`;
  - `forl_types::RETIRED_TIME_ALIASES` with xtask's `bd_030_tombstone` scan;
  - compile-fail doctests in both bare-instant directions and the reverse stamp direction, with error codes pinned;
  - a second 10^4-case run with `collected` present;
  - `every_time_refusal_is_its_registered_109_row` and the planted-inputs test;
  - 29 pinned golden stamp vectors with a digest;
  - `scripts/e2e/bd_030_types_time.sh`.
- **At `491cda4`: every implementation criterion is met on both ISAs.** The verifier planted ten regressions in
  throwaway clones. Nine were caught: a wrapping add, a `Tick` identifier, a wrong pinned code, each of the two
  collected-law checks removed, swapped encode fields, a swapped subcase, an as-of mismatch accepted, and the tag
  check removed. The tenth, a negative period accepted by `ClockPeriod::fixed`, survived because `ClockDecl::new`
  re-checks it. The verifier also recomputed all 29 golden vectors and their digest independently.
- **At `9898121`: CLOSABLE (delta check).** The verifier read `491cda4..76d7056`: in `forl-types`, only the `AsOf`
  doc fence changed outside the tests. It re-planted each follow-up on `mmax` from a fresh clone:
  - `fixed()` accepting negatives fails `bd_030.rs:99`;
  - a broken `AsOf` import fails the doctest with "expected error codes were not found: E0308";
  - `sim_time_overflow` registered as `RaiseWorkBudget` fails `bd_030.rs:397`;
  - an unpinned fence makes the e2e exit 3.

  Its honest runs: `bd_030` 19/19, doctests 10/10, the same golden digest and case counts, and the e2e passes. It
  checked each `digests.txt` and the `sources.sha256` claim below against git.

## Evidence

| Path | What |
|---|---|
| `verify-491cda4/<triple>/` | the verifier's `bd_030` and doctest runs at `491cda4` on both ISAs (aarch64 on `mmax` from a clean clone, x86-64 on rch `vmi1264463`), plus its tombstone run. These are redacted copies, with the raw BLAKE3 in each header |
| `e2e-491cda4/aarch64-apple-darwin/` | `scripts/e2e/bd_030_types_time.sh` at `491cda4` on `mmax`, from a clean clone: all six steps pass, and the run without a budget exits 2. The verifier checked these files against their `digests.txt`. That file names the files at the run's original path, `evidence/BD-030/aarch64-apple-darwin/`; the directory was moved here afterwards, unchanged |
| `e2e-76d7056/aarch64-apple-darwin/` | the e2e at `76d7056`, which carries the three follow-ups below, on `mmax` from a clean clone: all six steps pass, and the run without a budget exits 2 |
| `e2e-76d7056/x86_64-unknown-linux-gnu/` | the same script on rch worker `ts1` (x86-64), with `FORL_SOURCE_COMMIT=76d7056`: all six steps pass, and step 4 found its golden stamp digest identical to the aarch64 file at the same commit. Before the e2e, the job wrote `sources.sha256` over `crates/forl-types`, `xtask/src`, the tombstone test, the manifests, `Cargo.lock` and the script. The job ran from the canonical checkout, and another session committed `572d8e8` (BD-053) while it was queued. 58 of the 59 hashed files are byte-identical to `76d7056`. The other is `refusal_catalogue_generated.rs`, which matches `572d8e8`: three added rows (911, 914, 916) and a new source hash in its header, with no 109 row changed. Files are committed as the job wrote them. They name the worker's checkout and target directories, because the script's path scrub used the job's `$PWD`, which did not match the worker's paths |

The golden stamp digest is `7d1fdc3b2afc1a7146ae16f845433742ebb223facf8c3e0646a3e8b45dd01e3e` over 29 rows on every
run, and it was computed independently when the set was pinned. The stamp laws ran 10^4 cases per axis each:
- collected optional: 3,191 accepted;
- collected present: 1,249 accepted, 1,688 with collected before valid start, 2,054 with available before collected.

The full-width i64 laws ran 10^4 draws: 5,636 fit and 4,364 overflowed.

## Caveats

- The verifier found three non-blocking flaws, fixed in `76d7056` (tests, one doc fence and the e2e script; no
  library code changed):
  - The `AsOf` compile-fail doctest pinned no error code, so the e2e's message about "8 … with their pinned error
    codes" overstated: only 7 were pinned. It is now `compile_fail,E0308`, and step 3 requires all 8 fences to pin
    a code.
  - `ClockPeriod::fixed(-1)` had no direct test. `ClockPeriod::fixed(n)` is now asserted to refuse 0, -1 and
    `i64::MIN`.
  - The refusal-row test's doc comment claimed a catalogue `fix()` comparison that the test did not make. The test
    now compares each 109 subcase's registered `FixKind`.
  - A plant of each was caught, first in my run on `mmax` and then in the verifier's delta check above. Neither
    run's logs are committed. The same is true of the e2e runs without a job budget, which exit 2. Both observations
    rest on those runs, not on files here.
- `e2e-76d7056/x86_64-unknown-linux-gnu/sources.sha256` was written by the job wrapper, not by the e2e, so that
  directory's `digests.txt` does not list it. Its BLAKE3 is
  `5b896e1cc62e7618dcef62d2b0164ba98d34d71cdea7ec64efb9d0c733e0a7f2`.
- `verify-491cda4/aarch64-apple-darwin/test_bd_030.txt` also shortens the `mmax` host name in its `uname` line. Its
  header now declares this, after the verifier noticed the substitution had been undeclared.
- On x86, `sources.sha256` does not cover the other workspace crates that xtask links (`forl-registry`, `forl-runtime`,
  `forl-store`, `forl-src`, …). The tombstone step lexes whatever tree was synced: `572d8e8`, possibly with the other
  session's uncommitted edits. Both ISAs' `forl-types` results bind to `76d7056`, apart from the catalogue difference
  above. The aarch64 run, from a clean clone at `76d7056`, has no such mixing.
- The bead's JSONL logging profiles are not produced; the refusal rows are a passing-test log, as in BD-029. That is
  an owner call.
- No current qualification is asserted; G-TIME-01 is BD-291's.
