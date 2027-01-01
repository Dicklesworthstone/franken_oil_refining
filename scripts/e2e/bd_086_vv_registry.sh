#!/usr/bin/env bash
# BD-086 end to end: the claim rows, the gate register and the gate runs on record, as `xtask check-forl-claims` judges them.
# No mocks: the repository's own files, and copies of them with one planted fault each.
#
# Steps:
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN; absent: exit 2, 919), the tests of
#      `bd_086` pass in both crates, forl-vv builds with nothing but `vv-m0`, and the committed tree has no finding
#   2  a claim row for a crate of M3 is refused by its rule and key, and an M0 row is taken
#   3  a gate loses its producer's label: L-GATE names the gate
#   4  a bead copies a threshold with another number: L-PRED names the gate and the predicate's digest
#   5  a run is taken to the end of the file of runs, and the rows before it keep their bytes
#   6  week 0's records are imported byte for byte, and one flipped byte is 505, exit 8
#   7  the row of `INV-RT-03` is deleted: L-GATE names the key and its producer; a run of an arm that nobody registered is not
#      taken in (L-PRED names it), nor is a run of a statistical gate that names no study (715, exit 3)
# Output: $OUT/<host triple>/ (default evidence/BD-086/<triple>/): test_bd_086.txt, lints.jsonl with a line for every case,
# receipt.jsonl and digests.txt. FORL_SCRATCH names an existing folder for the copies (default: TMPDIR).
# Exit 0 only if every step holds, otherwise the number of the first one that does not.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  if [ -z "${!v:-}" ]; then
    echo "{\"refused\": true, \"code\": 919, \"name\": \"job_budget_undeclared\", \"missing\": \"$v\"}"
    exit 2
  fi
done
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
[ -n "$TRIPLE" ] || { echo "bd_086: rustc -vV gave no host triple" >&2; exit 2; }
OUT=${FORL_BD086_OUT:-evidence/BD-086}/$TRIPLE
mkdir -p "$OUT" || exit 2
TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target}
REVISION=${FORL_SOURCE_COMMIT:-$(git rev-parse HEAD 2>/dev/null || echo unknown)}
WORK=$(mktemp -d "${FORL_SCRATCH:-${TMPDIR:-/tmp}}/forl-bd086.XXXXXX") || exit 2
scrub() { sed -e "s|$TARGET_DIR|\$CARGO_TARGET_DIR|g" -e "s|$PWD|.|g" -e "s|$WORK|\$SCRATCH|g"; }
# `xtask lint close-reasons` takes a record whose first line names one target. More flags may follow in the later ones.
tested() {
  echo "# command: cargo test -p $1 --test $2${3:+ --features $3}"
  echo "# revision: $REVISION; host: $TRIPLE"
  cargo test --locked -j "$FORL_JOB_CORES" -p "$1" --test "$2" ${3:+--features "$3"} 2>&1 < /dev/null
}
{ tested forl-vv bd_086 && tested xtask bd_086 && tested xtask bd_086_lgate && tested xtask bd_086_claims vv; } \
  | scrub > "$OUT/test_bd_086.txt"
code=${PIPESTATUS[0]}
ran=$(grep -E '^test result: ok\.' "$OUT/test_bd_086.txt" | awk '{s += $4} END {print s + 0}')
[ "$code" -eq 0 ] && [ "$ran" -gt 0 ] || { echo "bd_086: step 1: a test failed or none ran (see $OUT/test_bd_086.txt)" >&2; exit 1; }
cargo build -q --locked -j "$FORL_JOB_CORES" -p forl-vv --no-default-features --features vv-m0 < /dev/null \
  || { echo "bd_086: step 1: forl-vv does not build with vv-m0 alone" >&2; exit 1; }
cargo build -q --locked -j "$FORL_JOB_CORES" -p xtask --features vv < /dev/null || exit 1
XTASK=$TARGET_DIR/debug/xtask
[ -x "$XTASK" ] || { echo "bd_086: step 1: xtask was not built" >&2; exit 1; }
echo "step 1: $ran tests pass and forl-vv builds with vv-m0 alone"

python3 -I -B scripts/e2e/bd_086_vv_registry.py "$XTASK" "$WORK" "$OUT" "$REVISION"
FAILED=$?

rustc -vV > "$WORK/rustc.txt"
cargo -V > "$WORK/cargo.txt"
printf '{"bead": "BD-086", "command": "scripts/e2e/bd_086_vv_registry.sh", "budget": {"cores": %s, "mem_gb": %s, "wall_min": %s}}\n' \
  "$FORL_JOB_CORES" "$FORL_JOB_MEM_GB" "$FORL_JOB_WALL_MIN" > "$WORK/job.json"
[ "$FAILED" -eq 0 ] && RESULT=(--result pass) || RESULT=(--result fail --failed-step "$FAILED")
rm -f "$OUT/receipt.jsonl"
"$XTASK" receipt write --out "$OUT/receipt.jsonl" --root . --bead BD-086 \
  --ts-utc "$(date -u +%Y-%m-%dT%H:%M:%SZ)" --rustc-vv "$WORK/rustc.txt" --cargo-v "$WORK/cargo.txt" \
  --channel "$(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml)" --profile dev --source-commit "$REVISION" \
  --job-manifest "$WORK/job.json" --host-scope native --host-label "$TRIPLE" "${RESULT[@]}" \
  --verified-by LocalSelfVerified --input Cargo.lock=Cargo.lock --input Cargo.toml=Cargo.toml --input rust-toolchain.toml=rust-toolchain.toml --input gates=registries/gates.toml \
  --input gate_runs=registries/gate_runs.toml --input claims=forl-claims.json \
  --artifact test_bd_086="$OUT/test_bd_086.txt" --artifact lints="$OUT/lints.jsonl" \
  > /dev/null < /dev/null || { echo "bd_086: the receipt was not written" >&2; exit 2; }
"$XTASK" digest "$OUT"/{test_bd_086.txt,lints.jsonl,receipt.jsonl} registries/gates.toml registries/gate_runs.toml \
  forl-claims.json Cargo.lock < /dev/null | scrub > "$OUT/digests.txt" || exit 2
[ "$FAILED" -eq 0 ] && echo "bd_086: every step holds on $TRIPLE; evidence in $OUT"
exit "$FAILED"
