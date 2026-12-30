#!/usr/bin/env bash
# BD-039 end to end: the candidate stack lock of the live tree, on a native host. No mocks: the real manifests, the
# real registry package and FrankenSim at its pinned commit, cargo, cargo-deny and the built xtask.
#
# Steps:
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN; absent: exit 2, 919), and rustc is the
#      one of rust-toolchain.toml; `cargo test -p xtask --test bd_039` passes, and xtask is built
#   2  cargo-deny judges the ban list of deny.toml by itself: no banned crate, one asupersync, no unknown source; the
#      same check refuses a crate that is linked
#   3  git tracks Cargo.lock, and it is the revision's. `xtask check-deps` writes the candidate and finds nothing: INT-AS-001
#      has one id at every target, FrankenSim's
#      revision is the one that BD-028 tested, the inventory has every row, and the ways to fs-qty lead through the same
#      crates as `cargo tree -i fs-qty`, in the production and in the dev set. The FrankenSim crates that BD-028 tested
#      and FORL does not link yet resolve at that revision too, beside one asupersync
#   4  written again the candidate has the same bytes, and the same as the other host's, if FORL_BD039_OTHER names its file.
#      The receipt says whether it did
#   5  the preflight through the command: the admitted lock proceeds; a changed checksum is refused 901, exit 8; a
#      stored PASS that the tree does not bear out is a finding
#   6  a receipt for each feature set, which says pass, or fail and the step, and the digests of everything written. The
#      receipt binds the lock set of the candidate: its `stack_lock` is what scripts/e2e/bd_281_1_runtime_clauses.sh asks for.
#      A run that does not come to its end leaves no receipt, also none of an earlier run
# Output below $FORL_BD039_OUT (default evidence/BD-039): receipts/<host triple>-<set>.json, vectors/preflight.json, and in
# <host triple>/ franken-stack.lock, fs_qty_paths.jsonl, check_deps_inventory.jsonl, int_as_001.json, cargo_deny.txt,
# test_bd_039.txt, gate.jsonl, digests.txt and the Cargo.lock of the tree and of each island. The locks together are the
# lock set to which scripts/e2e/bd_281_1_runtime_clauses.sh binds its run.
# Exit 0 only if every step holds, otherwise the number of the first one that does not (9: the script itself failed).
# This is a candidate: BD-281 commits the lock, and nothing here says that G-SUB-RESOLVE is passed.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  if [ -z "${!v:-}" ]; then
    echo "{\"refused\": true, \"code\": 919, \"name\": \"job_budget_undeclared\", \"missing\": \"$v\"}"
    exit 2
  fi
done
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
[ -n "$TRIPLE" ] || { echo "bd_039: rustc -vV gave no host triple" >&2; exit 2; }
DENY=$(command -v cargo-deny || true)
[ -x "$DENY" ] || { echo "bd_039: cargo-deny is not on the path" >&2; exit 2; }
# The lock names the toolchain of the file, and RUSTUP_TOOLCHAIN or another rustc on the path would run something else.
CHANNEL=$(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml)
[ "$(rustc -vV)" = "$(rustup run "$CHANNEL" rustc -vV)" ] || { echo "bd_039: rustc is not that of $CHANNEL" >&2; exit 2; }
ALL=${FORL_BD039_OUT:-evidence/BD-039}
OUT=$ALL/$TRIPLE
mkdir -p "$OUT" "$ALL/receipts" "$ALL/vectors" || exit 2
cp tests/fixtures/bd_039/preflight.json "$ALL/vectors/preflight.json" || exit 2
RECEIPTS=("$ALL/receipts/$TRIPLE"-{production,dev}.json)
rm -f "$OUT"/{franken-stack.lock,fs_qty_paths.jsonl,check_deps_inventory.jsonl,int_as_001.json,cargo_deny.txt,gate.jsonl} "${RECEIPTS[@]}"
TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target}
REVISION=${FORL_SOURCE_COMMIT:-$(git rev-parse HEAD 2>/dev/null || echo unknown)}
WORK=$(mktemp -d "${FORL_SCRATCH:-${TMPDIR:-/tmp}}/forl-bd039.XXXXXX") || exit 2
trap 'rm -r -- "$WORK"' EXIT
scrub() { sed -e "s|$TARGET_DIR|\$CARGO_TARGET_DIR|g" -e "s|$PWD|.|g" -e "s|$WORK|\$SCRATCH|g"; }

{
  echo "# command: cargo test -p xtask --test bd_039"
  echo "# revision: $REVISION; host: $TRIPLE"
  cargo test --locked -j "$FORL_JOB_CORES" -p xtask --test bd_039 2>&1 < /dev/null
} | scrub > "$OUT/test_bd_039.txt"
code=${PIPESTATUS[0]}
ran=$(grep -E '^test result: ok\.' "$OUT/test_bd_039.txt" | awk '{s += $4} END {print s + 0}')
[ "$code" -eq 0 ] && [ "$ran" -gt 0 ] || { echo "bd_039: step 1: the test failed or ran nothing (see $OUT/test_bd_039.txt)" >&2; exit 1; }
XTASK=$(cargo build -q --locked -j "$FORL_JOB_CORES" -p xtask --message-format json < /dev/null \
  | python3 -I -c 'import json,sys
for line in sys.stdin:
    m = json.loads(line)
    if m.get("reason") == "compiler-artifact" and m["target"]["name"] == "xtask" and m["executable"]: print(m["executable"])')
[ -x "$XTASK" ] || { echo "bd_039: step 1: xtask was not built" >&2; exit 1; }
echo "step 1: $ran tests pass"

python3 -I -B scripts/e2e/bd_039_resolve_candidate.py "$XTASK" "$DENY" "$WORK" "$OUT" "$TRIPLE" ${FORL_BD039_OTHER:+"$FORL_BD039_OTHER"}
FAILED=$?

rustc -vV > "$WORK/rustc.txt"
cargo -V > "$WORK/cargo.txt"
printf '{"bead": "BD-039", "command": "scripts/e2e/bd_039_resolve_candidate.sh", "budget": {"cores": %s, "mem_gb": %s, "wall_min": %s}}\n' \
  "$FORL_JOB_CORES" "$FORL_JOB_MEM_GB" "$FORL_JOB_WALL_MIN" > "$WORK/job.json"
[ "$FAILED" -ne 9 ] || { echo "bd_039: the script failed, which says nothing about the tree; no receipt is written" >&2; exit 9; }
LOCKS=(--input Cargo.toml=Cargo.toml --input rust-toolchain.toml=rust-toolchain.toml)
for lock in Cargo.lock {annex,surfaces,workers}/*/Cargo.lock; do
  [ -f "$lock" ] || continue
  mkdir -p "$OUT/$(dirname "$lock")" && cp "$lock" "$OUT/$lock" || exit 6
  LOCKS+=(--input "$lock=$lock")
done
[ ! -s "$OUT/franken-stack.lock" ] || LOCKS+=(--input "franken-stack.lock=$OUT/franken-stack.lock")
OTHER="not compared"
[ -z "${FORL_BD039_OTHER:-}" ] || OTHER=compared
# Without its end a run has no receipt, whatever it wrote before.
unfinished() {
  rm -f "${RECEIPTS[@]}"
  echo "bd_039: step 6: $1" >&2
  exit 6
}
RESULT=(--result pass)
[ "$FAILED" -eq 0 ] || RESULT=(--result fail --failed-step "$FAILED")
MADE=()
for f in franken-stack.lock fs_qty_paths.jsonl check_deps_inventory.jsonl int_as_001.json cargo_deny.txt test_bd_039.txt gate.jsonl; do
  [ -s "$OUT/$f" ] && MADE+=("$f")
done
for set in production dev; do
  ARTIFACTS=()
  for f in "${MADE[@]}"; do ARTIFACTS+=(--artifact "${f%%.*}=$OUT/$f"); done
  RECEIPT=$ALL/receipts/$TRIPLE-$set.json
  : > "$RECEIPT"
  "$XTASK" receipt write --out "$RECEIPT" --root . --bead BD-039 \
    --ts-utc "$(date -u +%Y-%m-%dT%H:%M:%SZ)" --rustc-vv "$WORK/rustc.txt" --cargo-v "$WORK/cargo.txt" \
    --channel "$CHANNEL" --profile dev --source-commit "$REVISION" \
    --job-manifest "$WORK/job.json" --host-scope native --host-label "$TRIPLE" "${RESULT[@]}" \
    --verified-by LocalSelfVerified "${LOCKS[@]}" --input crates=registries/crates.toml --input deny=deny.toml \
    "${ARTIFACTS[@]}" --note "feature set: $set; the other host's candidate: $OTHER" > /dev/null < /dev/null \
    || unfinished "the receipt of the $set set was not written"
  "$XTASK" receipt validate "$RECEIPT" > /dev/null || unfinished "the receipt of the $set set does not validate"
done
"$XTASK" digest "${MADE[@]/#/$OUT/}" "${RECEIPTS[@]}" "$ALL/vectors/preflight.json" Cargo.lock < /dev/null | scrub > "$OUT/digests.txt" \
  || unfinished "the digests were not written"
if [ "$FAILED" -ne 0 ]; then
  echo "bd_039: step $FAILED does not hold (see $OUT/gate.jsonl); the receipts say fail" >&2
  exit "$FAILED"
fi
echo "bd_039: every step holds on $TRIPLE, the other host's candidate was $OTHER; evidence in $OUT"
