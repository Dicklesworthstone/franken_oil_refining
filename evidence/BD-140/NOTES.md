# BD-140 evidence

`aarch64-apple-darwin/` is `scripts/e2e/bd_140_gym_contract.sh` run on the dsr host mmax (aarch64) in a fresh clone of
9ce0a1e with no patch (`git status` clean before the run); every `e2e.jsonl` line names that revision.

All four steps pass. Step 1: `xtask lint deps` exits 0 on the live workspace and forl-gym-contract's normal edges are
exactly forl-claim, forl-qty and forl-types (`lint_deps_live.jsonl`); the planted forl-gym-contract -> forl-truth edge
(`tests/fixtures/bd_140/planted_truth_edge`) exits 8 with an L-1 finding (`lint_deps_planted.jsonl`). Step 2: `cargo
test -p forl-gym-contract --test bd_140` passes 18 tests and the doctests 1, the compile_fail check that a `BatteryId`
never derives a block key (`test_bd_140.txt`, `test_doc.txt`). Step 3: `m0.toml` and `m0_reseed.toml` share the
`DesignId` and differ in `BatteryId` (`ids.txt`). Step 4: the workspace scan finds each of 48 gym types defined once,
in this crate, with one named exemption, forl-registry's workforce `Role` row (`scan.json`). `digests.txt` holds the
BLAKE3 of every log, the fixtures and Cargo.lock.

The final tree of 9ce0a1e also passed fmt, clippy -D warnings on forl-gym-contract and its 19 tests (bd_140 and the
doctest) on mmax; the workspace check (`--all-targets --locked`) and `xtask lint all --gate G-WS-01` passed one round
earlier, before a doc-comment edit and a test type alias. `xtask loc` exits 8 only on the existing forl-registry, xtask
and ceremony-share findings; forl-gym-contract counts 1740 of 6500 planned lines.

Self-run by the implementing agent; no independent verifier yet. x86-64: see BD-140's comments.
