#!/usr/bin/env bash
# BD-043.1 end to end: the units that FORL measures in, from the one table to the files, the loader, the blends and the
# lint. No mocks: the real registry, xtask's loader and lint, and the test program of forl-qty.
#
# Steps (bead BD-043.1):
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN; absent -> 919, exit 2);
#      registries/units.toml loads at M0
#   2  `cargo test -p forl-qty --test bd_043_1` passes, and ran more than no tests; its digests are those of every
#      other host whose evidence lies beside this one's
#   3  the refusals came with their code, exit and raiser: 105 and 113 from forl-qty, 511 and 902 from forl-types
#   4  the registry and the table in CONTRACT.md are what the definition gives
#   5  a copy of both files with one factor edited by hand is found out (exit 8), and only the edited file is named
#   6  `xtask lint deps` passes on the tree; it refuses a second crate that depends on fs-qty, a dev-dependency on it and
#      a path into it (exit 8, L-4), and passes the honest control
# Output: $FORL_BD0431_OUT/<host triple>/ (default evidence/BD-043.1/<triple>/): one log per step, e2e.jsonl,
# refusal.jsonl, golden_digests.txt (the same on every host) and digests.txt. Exit 0 only if every step passes; otherwise
# the number of the first failed step.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  if [ -z "${!v:-}" ]; then
    echo "bd_043_1: step 1: 919: the job budget is undeclared ($v unset); refusing (§72.2 rule 8)" >&2
    exit 2
  fi
done
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
[ -n "$TRIPLE" ] || { echo "bd_043_1: step 1: rustc -vV gave no host triple" >&2; exit 2; }
OUT=${FORL_BD0431_OUT:-evidence/BD-043.1}/$TRIPLE
mkdir -p "$OUT" || exit 2
TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target}
REVISION=${FORL_SOURCE_COMMIT:-$(git rev-parse HEAD 2>/dev/null || echo unknown)}
HERE=$PWD
FAILED=0
: > "$OUT/e2e.jsonl"

scrub() { sed -e "s|$TARGET_DIR|\$CARGO_TARGET_DIR|g" -e "s|$HERE|.|g"; }
# run LOG COMMAND...: the command's output with its command line on top; its exit code comes back.
run() {
  local log="$OUT/$1"
  shift
  {
    echo "# command: $*"
    echo "# revision: $REVISION; host: $TRIPLE; budget: $FORL_JOB_CORES cores, $FORL_JOB_MEM_GB GB, $FORL_JOB_WALL_MIN min"
    "$@" 2>&1 < /dev/null
  } | scrub > "$log"
  return "${PIPESTATUS[0]}"
}
# step NUMBER WHAT CODE LOG START: one line of e2e.jsonl; the first failure is remembered.
step() {
  local verdict=pass
  if [ "$3" -ne 0 ]; then
    verdict=fail
    [ "$FAILED" -ne 0 ] || FAILED=$1
    echo "bd_043_1: step $1: $2: exit $3 (see $OUT/$4)" >&2
  else
    echo "step $1: $2"
  fi
  printf '{"ts_utc":"%s","bead":"BD-043.1","step":%s,"what":"%s","exit":%s,"verdict":"%s","log":"%s","seconds":%s,"host":"%s","revision":"%s"}\n' \
    "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$1" "$2" "$3" "$verdict" "$4" "$((SECONDS - $5))" "$TRIPLE" "$REVISION" >> "$OUT/e2e.jsonl"
}
xtask() { cargo run -q --locked -j "$FORL_JOB_CORES" -p xtask -- "$@"; }
units() { cargo run -q --locked -j "$FORL_JOB_CORES" -p xtask --example units -- "$@"; }
said() { python3 -I scripts/e2e/bd_043_1_qty_core.py "$@"; }

at=$SECONDS
run budget.txt env -u FORL_JOB_CORES bash "scripts/e2e/${0##*/}"
code=$?
[ "$code" -eq 2 ] && grep -q "919: the job budget is undeclared" "$OUT/budget.txt"
step 1 "a run without a job budget is refused" "$?" budget.txt "$at"

at=$SECONDS
run load.txt xtask lint registries --installed M0 --file units=registries/units.toml
code=$?
[ "$code" -ne 0 ] || { said loaded "$OUT/load.txt"; code=$?; }
step 1 "the registry of units loads at M0" "$code" load.txt "$at"

at=$SECONDS
run test_bd_043_1.txt cargo test -p forl-qty --test bd_043_1 --locked -j "$FORL_JOB_CORES" -- --nocapture --test-threads 1
code=$?
[ "$code" -ne 0 ] || { said ran "$OUT/test_bd_043_1.txt"; code=$?; }
sed -n 's/^.*BD0431-REFUSAL //p' "$OUT/test_bd_043_1.txt" | sort -u > "$OUT/refusal.jsonl"
sed -n 's/^.*BD0431-DIGEST //p' "$OUT/test_bd_043_1.txt" | sort -u > "$OUT/golden_digests.txt"
[ -s "$OUT/golden_digests.txt" ] || code=1
others=0
for other in "$OUT"/../*/golden_digests.txt; do
  [ "$other" -ef "$OUT/golden_digests.txt" ] && continue
  others=$((others + 1))
  cmp -s "$other" "$OUT/golden_digests.txt" || { echo "bd_043_1: other digests: $other" >&2; code=1; }
done
step 2 "the tests of forl-qty pass, with the digests of $others other hosts" "$code" test_bd_043_1.txt "$at"

at=$SECONDS
said refusals "$OUT/refusal.jsonl"
step 3 "the refusals have their code, exit and raiser" "$?" refusal.jsonl "$at"

at=$SECONDS
run rendered.txt units --check
step 4 "the registry and the contract show the definition" "$?" rendered.txt "$at"

at=$SECONDS
said edit "$OUT/edited" || exit 2
run edited.txt units --check --root "$OUT/edited"
code=$?
if [ "$code" -eq 8 ]; then said found "$OUT/edited.txt"; code=$?; else code=1; fi
step 5 "a factor edited by hand is found out" "$code" edited.txt "$at"

at=$SECONDS
run lint_deps.txt xtask lint deps
code=$?
for planted in fs_qty_confinement dev_only_fs_qty fs_qty_path; do
  run "lint_$planted.txt" xtask lint deps --root "tests/fixtures/bd_023/planted/${planted}_planted" \
    --registry registries/crates.toml
  if [ "$?" -eq 8 ]; then said confined "$OUT/lint_$planted.txt" || code=1; else code=1; fi
done
run lint_honest.txt xtask lint deps --root tests/fixtures/bd_023/honest/fs_qty_confinement_honest \
  --registry registries/crates.toml || code=1
step 6 "only forl-qty depends on fs-qty or names a path into it" "$code" lint_deps.txt "$at"

rm -f "$OUT/digests.txt"
digests=$(xtask digest registries/units.toml Cargo.lock "$OUT"/*.txt "$OUT"/*.jsonl 2>&1) \
  || { echo "bd_043_1: the evidence digests failed: $digests" >&2; exit 2; }
printf '%s\n' "$digests" | scrub > "$OUT/digests.txt"
if [ "$FAILED" -ne 0 ]; then
  echo "bd_043_1: failed at step $FAILED on $TRIPLE; evidence in $OUT" >&2
  exit "$FAILED"
fi
echo "bd_043_1: all six steps pass on $TRIPLE, with the digests of $others other hosts; evidence in $OUT"
