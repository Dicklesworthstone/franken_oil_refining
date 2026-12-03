# BD-022: the close-reason lint

Bead `forl-beadpol-gug`. The bead is implemented and its evidence is below. It is **not closed**: its own rule 5
forbids a close while a blocker is open, and BD-021 (`forl-ws-u4g`) still lacks its aarch64 week-1 receipt.

## What was built

| Piece | File | What it does |
|---|---|---|
| Policy | `registries/close_policy.toml` | The reason rule, evidence triple, registered checks, target overrides, refusal list and pre-lint rows |
| Lint | `xtask/src/close_lint.rs`, `xtask lint close-reasons` | Checks every closed bead in the `br` export; writes a sorted JSONL report |
| Close-time receipt | `scripts/beads/close_receipt.py` | Records every blocker's status at the instant of a close; hash-chained ledger `evidence/close_receipts.jsonl` |
| Pre-lint re-verification | `scripts/beads/reverify_pre_lint.py` | Re-runs each earlier close's registered check in a `git archive` tree of its record commit |
| Merge check | `.github/workflows/close-reasons.yml` | Runs the lint on pushes to `main` and on pull requests |

The rules and their finding keys:

| Rule | Finding key(s) |
|---|---|
| 1: not generic, at least 20 characters, a reference matching `\b(test\|record\|ci\|decision\|commit):\S+` | `generic_reason` |
| 2: the evidence triple (a record under `evidence/<bead>/`, a test or registered check, a digest) | `evidence_missing` |
| 3: resolvable at the close commit | `evidence_unresolved`, `digest_mismatch`, `digest_wrong_command`, `test_not_passing`, `test_target_missing`, `check_not_passing` |
| 4: the default `bd_nnn` test target, unless an override or an exempt route applies | `default_target_missing` |
| 5: no open blocker, judged from the close-time receipt | `open_blocker`, `ledger_chain_broken` |
| 6: a non-Rust route's check is registered and its record passes | `route_unverified` |
| 7: a refusal closes only a bead whose specified behaviour is that refusal | `refusal_as_capability` |
| 10: people appear by role | `person_named` |
| Pre-lint closes | `pre_lint_unregistered`, `pre_lint_unverified`, `pre_lint_digest_drift` |

The `[reason]` table is the same rule that forl-vv's RGR lane applies for G-VV-RGR-08 and refusal 601
`close_reason_malformed` (BD-325.2). `bd_022`'s `shared_rules_with_rgr` checks it against the plan's own rule rows by
digest. A close is never treated as a gate pass (FE-41): gate-bearing closes are listed apart, as
`gate_bearing_close` rows.

## The run

| Field | Value |
|---|---|
| Source | commit `b1e5b07280fb6b301cb95dc3cdd833fd9e571e9f` |
| Host | rch worker `ovh-b`, `x86_64-unknown-linux-gnu`, toolchain `nightly-2026-08-31` |
| Budget | 2 cores, 4 GB, 20 min declared |
| Gates in the same job | `cargo fmt --all -- --check` 0; `cargo clippy --workspace --all-targets -- -D warnings` 0; `cargo test -p xtask` 0 (22 + 11 + 47 + 45 tests) |
| `test_output.txt` | `cargo test -p xtask --test bd_022`: 47 passed, 0 failed. BLAKE3 `6dfe2cbc9d8a186793481fb083c1ad762efd54dad4ca12edd272a037215c0a40` |
| `gate.jsonl` | `scripts/e2e/bd_022_close_reasons.sh`, steps 0–6, all exit 0. BLAKE3 `52dc808b131e949de37d0a1df8d4ec6f1451179247071c734af38e4bc9f4e024` |
| `live-report.jsonl` | The live export: 10 closes, all pre-lint, 0 findings, 5 diagnostics, exit 0. BLAKE3 `d448601fbc4271ec179a55702febebdb23790d5bc877f793eb7219bb40df40b8` |
| Export linted | `.beads/issues.jsonl`, BLAKE3 `efc969679467f7d5f338cee80beb164c2ebf7bf18e80c914f5f7730c5cdf4522` |

The worker gets no `.git`. Before the job, every tracked and untracked source file outside `evidence/`, the README,
the CHANGELOG and `.beads/` was digested (1,454 files). After the job the working tree was unchanged. That manifest
equals a `git archive` of `b1e5b07` byte for byte, so the run tested exactly that commit.

rch never transfers `.beads/`, so the e2e read a copy of the export at `.forl-rch-inputs/issues.jsonl` (gitignored).
Its BLAKE3 is in the report header, and it equals the export above.

What the tests cover:

- 38 fixture cases (`tests/fixtures/bd_022/`, written by `make_fixtures.py`): 9 honest closes pass; 29 planted closes
  each fail with exactly their expected findings. Every one of the 17 finding keys is planted at least once.
- Every §69.7 exit: 0 clean, 8 a finding, 5 an unreadable export or policy, 2 a malformed export, issue, policy or
  re-verification file, 6 an ambiguous bead or issue id.
- The shared rule: the plan's RGR-08 rows are extracted by digest, and the lint's verdicts equal Python `re` verdicts
  over the fixture reasons and 21 edge reasons. Five planted drifts in the policy are each caught: length 19, a
  generic word dropped, a prefix dropped, a filler word added, a filler word dropped.
- 2,000 generated generic reasons all fail, as do 25 of them through the binary.
- Permuting the export's rows never changes a verdict (at least 30 permuted runs).
- The report is byte-identical on rerun.

## The ten earlier closes

Ten beads closed before the lint epoch (`2026-11-30T18:15:00Z`). Each is re-verified by re-running its registered
check in a `git archive` tree of its record commit (`evidence/BD-022/pre_lint_reverify.jsonl`, BLAKE3
`46397f314d22647a10726245ae55e8e3768b1f2fce1f9f62ee6a727daef1e023`). This ran on the archive host, because the
archive checks read the archive intake roots, which never leave that host.

| Bead | Record commit | Result |
|---|---|---|
| BD-001 | `4ba6b56` | reproduced |
| BD-005 | `91b6e58` | reproduced |
| BD-006 | `130186c` | reproduced |
| BD-008.2 | `a91ebae` | reproduced |
| BD-010 | `a91ebae` | reproduced |
| BD-011 | `1c8d45d` | reproduced |
| BD-014 | `7c884c1` | reproduced, with 5 certificate files from `90d1d1e` |
| BD-015 | `e7e9251` | reproduced, with 82 certificate files from `90d1d1e` |
| BD-019 | `2ee8d08` | reproduced |
| BD-020 | `f861797` | reproduced |

The five diagnostics in the live report are informational, not findings. Three reasons cite no prefix of their
record's digest (BD-008.2, BD-015, BD-020), so the re-run decides. Two closes predate close-time receipts, but their
blockers are closed now (BD-015 on BD-014, BD-020 on BD-001).

## The defect the re-verification found

BD-014 and BD-015 at first failed re-verification from a clean tree. The repository's `*.pem` ignore rule had kept
91 public TSA certificates out of git. These are the trust anchors and the receipt chains. So the forecast receipts
verified only on the machine that made them, and a clone could not check a single token.

The fix is `90d1d1e`:

- the certificates are committed;
- `.gitignore` re-admits certificates only, by path;
- `scripts/forecast/test_bd_015.py` gains `CleanCheckout`. It checks the ledger from a `git archive` of HEAD (0
  problems, at least 39 registrations), and it fails on any tracked PEM that holds a key. Both tests failed before the
  fix and pass after it.

The two pre-lint rows name `90d1d1e` as an `overlay` for the certificate paths their record commits lacked. Nothing
else in those trees is replaced.

`6d54176` also came out of this work. Run in one process, `test_bd_014` and `test_bd_015` collided on case
directories. They now pass together (59 tests).

## 2026-12-03 cross-ISA verification & close (`aarch64-apple-darwin`)

- **Blocker cleared:** `BD-021` (`forl-ws-u4g`) closed at `25f1337` with its native `aarch64-apple-darwin` receipt and live close-time receipt (`evidence/close_receipts.jsonl` row 0).
- **macOS APFS defect found and fixed:** Running `cargo test -p xtask --test bd_022` on native `aarch64-apple-darwin` (`mac-mini-max`) uncovered a real platform bug in `stale_digest_planted`: `tree/evidence/BD-928/test_output.txt` and `later/evidence/BD-928/test_output.txt` share identical size (360 bytes) and mtime (`2026-11-30 19:49:41`), and macOS `std::fs::copy` (`fcopyfile`) preserved mtime on overwrite into the same inode so `git add -A` skipped staging the second commit. Fixed in `xtask/tests/bd_022.rs` (`std::fs::read`/`write` + `git rm -r --cached -q .` before commit 2) and `scripts/e2e/bd_022_close_reasons.sh`.
- **Fresh native `aarch64-apple-darwin` verification (`dsr`, `mac-mini-max`):**
  - `evidence/BD-022/test_output.txt` (`cargo test -p xtask --test bd_022 --locked -q`): 47 passed, 0 failed. BLAKE3 `cd03f5334addca74b203cfcbf71686f62950f845242cfc6943773a30c11a8ebc`.
  - `evidence/BD-022/gate.jsonl` (`scripts/e2e/bd_022_close_reasons.sh`, steps 0–6, all exit 0; 9 honest + 29 planted + live export + refusals 2/5/6, zero absolute paths). BLAKE3 `3c25af25a172838194f1ed511bb5e054a983276edb87292cd6e583e5e71080db`.
  - `evidence/BD-022/live-report.jsonl`: 11 closes (10 pre-lint + 1 post-epoch `BD-021` verified via live `close_receipt.py` chain), 0 findings, 5 diagnostics, exit 0. BLAKE3 `383406cb9c943854ed8c0a48c01339f9ae69b373221e49212f8333f994d268b0`.
- **Notes on remaining environment items:**
  - `.github/workflows/` was disabled on 2026-12-01 per §59.6 / `AGENTS.md` §2; merge-check verification runs via `rch`/`dsr` (`xtask lint close-reasons` and `xtask lint all --gate G-WS-01`).
  - Closing `BD-022` records implementation completion only; it does not assert a current G-VV-RGR-08 qualification (that is `BD-325`'s `GateRunRef`).
