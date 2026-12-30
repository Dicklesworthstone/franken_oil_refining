#!/usr/bin/env bash
# BD-281.1 end to end: the runtime clauses of G-SUB-RESOLVE on a native host, bound to a lock set. No mocks: the built
# xtask makes the lock of the live tree, and asupersync's own servers, finalizers, cancellations and supervisors run.
#
# Usage: scripts/e2e/bd_281_1_runtime_clauses.sh [--mode candidate|committed] [--lock-set FOLDER]
#   FOLDER holds the locks that the run is bound to: Cargo.lock, franken-stack.lock and those of the islands. The default is
#   BD-039's evidence for this host in the candidate mode, and the root of the repository, where BD-281 commits its stack
#   lock, in the committed mode. In the candidate mode BD-039's receipt for this host has to lie beside FOLDER, in ../receipts.
#
# Steps:
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN; absent: exit 2, 919), and rustc is the
#      one of rust-toolchain.toml; `cargo test -p forl-runtime --test bd_281_1` passes, and xtask and the runner are built
#   2  `xtask check-deps` writes the stack lock of the tree that runs. A candidate is admitted only by BD-039's receipt: it
#      validates, says pass and names the same lock set. A failed run of BD-039 leaves a candidate behind too
#   3  the runner compares the tree's locks with the expected ones and runs every clause: 1,000 fixed seeds, every seed that ever
#      failed, and 200 that the commit chooses; every planted fault is found
#   4  the refusals: another lock set in both modes (901, exit 8) and no declared budget (919, exit 2), each before any clause
#   5  a receipt, which names the same lock set as the run and says pass, or fail and the step, and what the environment set for
#      the build (CARGO_PROFILE_*, RUSTFLAGS), which no lock knows; the digests of everything written. A run that does not come
#      to its end leaves no receipt, also none of an earlier run
# Output below $FORL_BD2811_OUT (default evidence/BD-281.1), in <host triple>/<mode>/: runtime_clauses.json (the receipt),
# clauses.jsonl, e2e.jsonl, test_bd_281_1.txt and digests.txt.
# Exit 0 only if every step holds, otherwise the number of the first one that does not (9: the script itself failed).
# This is one input of G-SUB-RESOLVE. BD-281 decides the gate, and nothing here says that it is passed.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

MODE=candidate
SET=
while [ $# -gt 0 ]; do
  case "$1" in
    --mode) MODE=${2:-}; shift 2 || exit 2 ;;
    --lock-set) SET=${2:-}; shift 2 || exit 2 ;;
    *) echo "bd_281_1: unknown argument $1" >&2; exit 2 ;;
  esac
done
case "$MODE" in candidate | committed) ;; *) echo "bd_281_1: the mode is candidate or committed" >&2; exit 2 ;; esac
for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  if [ -z "${!v:-}" ]; then
    echo "{\"refused\": true, \"code\": 919, \"name\": \"job_budget_undeclared\", \"missing\": \"$v\"}"
    exit 2
  fi
done
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
[ -n "$TRIPLE" ] || { echo "bd_281_1: rustc -vV gave no host triple" >&2; exit 2; }
# The lock names the toolchain of the file, and RUSTUP_TOOLCHAIN or another rustc on the path would run something else.
CHANNEL=$(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml)
[ "$(rustc -vV)" = "$(rustup run "$CHANNEL" rustc -vV)" ] || { echo "bd_281_1: rustc is not that of $CHANNEL" >&2; exit 2; }
if [ -z "$SET" ]; then
  if [ "$MODE" = candidate ]; then SET=evidence/BD-039/$TRIPLE; else SET=.; fi
fi
for lock in Cargo.lock franken-stack.lock; do
  [ -s "$SET/$lock" ] || { echo "bd_281_1: there is no $lock in $SET" >&2; exit 2; }
done
ADMITTED=
if [ "$MODE" = candidate ]; then
  ADMITTED=$SET/../receipts/$TRIPLE-production.json
  [ -s "$ADMITTED" ] || { echo "bd_281_1: no receipt of BD-039 admits the candidate in $SET (${ADMITTED#"$SET"/})" >&2; exit 2; }
fi
OUT=${FORL_BD2811_OUT:-evidence/BD-281.1}/$TRIPLE/$MODE
mkdir -p "$OUT" || exit 2
rm -f "$OUT"/{runtime_clauses.json,clauses.jsonl,e2e.jsonl,digests.txt}
TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target}
REVISION=${FORL_SOURCE_COMMIT:-$(git rev-parse HEAD 2>/dev/null || echo unknown)}
WORK=$(mktemp -d "${FORL_SCRATCH:-${TMPDIR:-/tmp}}/forl-bd2811.XXXXXX") || exit 2
trap 'rm -r -- "$WORK"' EXIT
scrub() { sed -e "s|$TARGET_DIR|\$CARGO_TARGET_DIR|g" -e "s|$PWD|.|g" -e "s|$WORK|\$SCRATCH|g"; }
SET_FOR_BUILD=$(env | sed -nE '/^(CARGO_PROFILE_[A-Z0-9_]+|(CARGO_ENCODED_)?RUSTFLAGS)=/p' | sort | paste -s -d ' ' - | scrub)

{
  echo "# command: cargo test -p forl-runtime --test bd_281_1"
  echo "# revision: $REVISION; host: $TRIPLE"
  cargo test --locked -j "$FORL_JOB_CORES" -p forl-runtime --test bd_281_1 2>&1 < /dev/null
} | scrub > "$OUT/test_bd_281_1.txt"
code=${PIPESTATUS[0]}
ran=$(grep -E '^test result: ok\.' "$OUT/test_bd_281_1.txt" | awk '{s += $4} END {print s + 0}')
[ "$code" -eq 0 ] && [ "$ran" -gt 0 ] || { echo "bd_281_1: step 1: the test failed or ran nothing (see $OUT/test_bd_281_1.txt)" >&2; exit 1; }
# The program that a build leaves under a target's name.
built() {
  local name=$1
  shift
  cargo build -q --locked -j "$FORL_JOB_CORES" "$@" --message-format json < /dev/null | python3 -I -c 'import json,sys
for line in sys.stdin:
    m = json.loads(line)
    if m.get("reason") == "compiler-artifact" and m["target"]["name"] == sys.argv[1] and m["executable"]: print(m["executable"])' "$name"
}
XTASK=$(built xtask -p xtask)
RUNNER=$(built bd_281_1 -p forl-runtime --example bd_281_1)
[ -x "$XTASK" ] && [ -x "$RUNNER" ] || { echo "bd_281_1: step 1: xtask or the runner was not built" >&2; exit 1; }
echo "step 1: $ran tests pass"

python3 -I -B scripts/e2e/bd_281_1_runtime_clauses.py "$XTASK" "$RUNNER" "$WORK" "$OUT" "$TRIPLE" "$MODE" "$SET" "$REVISION" "$ADMITTED"
FAILED=$?

[ "$FAILED" -ne 9 ] || { echo "bd_281_1: the script failed, which says nothing about the runtime; no receipt is written" >&2; exit 9; }
rustc -vV > "$WORK/rustc.txt"
cargo -V > "$WORK/cargo.txt"
printf '{"bead": "BD-281.1", "command": "scripts/e2e/bd_281_1_runtime_clauses.sh --mode %s", "budget": {"cores": %s, "mem_gb": %s, "wall_min": %s}}\n' \
  "$MODE" "$FORL_JOB_CORES" "$FORL_JOB_MEM_GB" "$FORL_JOB_WALL_MIN" > "$WORK/job.json"
RESULT=(--result pass)
[ "$FAILED" -eq 0 ] || RESULT=(--result fail --failed-step "$FAILED")
# The locks of the tree that ran, under the paths by which the runner knows them.
LOCKS=(--input Cargo.lock=Cargo.lock --input Cargo.toml=Cargo.toml --input rust-toolchain.toml=rust-toolchain.toml)
[ ! -s "$WORK/franken-stack.lock" ] || LOCKS+=(--input franken-stack.lock="$WORK/franken-stack.lock")
for lock in {annex,surfaces,workers}/*/Cargo.lock; do
  [ ! -f "$lock" ] || LOCKS+=(--input "$lock=$lock")
done
# Without its end a run has no receipt, whatever it wrote before.
unfinished() {
  rm -f "$OUT/runtime_clauses.json"
  echo "bd_281_1: step 5: $1" >&2
  exit 5
}
MADE=()
ARTIFACTS=()
for f in clauses.jsonl e2e.jsonl test_bd_281_1.txt; do
  [ -s "$OUT/$f" ] || continue
  MADE+=("$OUT/$f")
  ARTIFACTS+=(--artifact "${f%%.*}=$OUT/$f")
done
"$XTASK" receipt write --out "$OUT/runtime_clauses.json" --root . --bead BD-281.1 \
  --ts-utc "$(date -u +%Y-%m-%dT%H:%M:%SZ)" --rustc-vv "$WORK/rustc.txt" --cargo-v "$WORK/cargo.txt" \
  --channel "$CHANNEL" --profile dev --source-commit "$REVISION" \
  --job-manifest "$WORK/job.json" --host-scope native --host-label "$TRIPLE" "${RESULT[@]}" \
  --verified-by LocalSelfVerified "${LOCKS[@]}" \
  "${ARTIFACTS[@]}" --note "mode: $MODE; set for the build: ${SET_FOR_BUILD:-nothing}" > /dev/null < /dev/null \
  || unfinished "the receipt was not written"
"$XTASK" receipt validate "$OUT/runtime_clauses.json" > /dev/null || unfinished "the receipt does not validate"
[ "$FAILED" -ne 0 ] || python3 -I -c 'import json, sys
receipt, run = (json.loads(open(name).readline()) for name in sys.argv[1:])
sys.exit(receipt["stack_lock"] != run["lock_set"])' "$OUT/runtime_clauses.json" "$OUT/clauses.jsonl" \
  || unfinished "the receipt names other locks than the run"
"$XTASK" digest "${MADE[@]}" "$OUT/runtime_clauses.json" "$SET/franken-stack.lock" Cargo.lock < /dev/null | scrub > "$OUT/digests.txt" \
  || unfinished "the digests were not written"
if [ "$FAILED" -ne 0 ]; then
  echo "bd_281_1: step $FAILED does not hold (see $OUT/e2e.jsonl); the receipt says fail" >&2
  exit "$FAILED"
fi
echo "bd_281_1: every step holds on $TRIPLE in the $MODE mode; evidence in $OUT"
