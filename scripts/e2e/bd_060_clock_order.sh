#!/usr/bin/env bash
# BD-060 end to end: the calendars and the priority order that ship, from their files to the order in which one
# instant's events happen. No mocks: the real registries, xtask's loader (which reads the files through forl-store) and
# the test programs of forl-clock and forl-types.
#
# Steps (bead BD-060, "End-to-end scripts"):
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN; absent -> exit 2); both
#      registries load at M0, and their digests are recorded
#   2  `cargo test -p forl-clock --test bd_060` passes, and ran more than no tests
#   3  the premise-7 morning and its twin one nanosecond later happened in the plan's order
#   4  the four planted refusals came with their code, subcase, exit and raiser: 944, 109 twice from forl-types, 109
#      from forl-clock
#   5  1, 2, 4 and 8 threads gave one order
#   6  `cargo test -p forl-types --test bd_060_types` passes (its golden bytes are the same on every host), and
#      `cargo metadata` names forl-types and forl-runtime at most as what forl-clock needs outside its tests
#   7  a copy of calendars.toml with a 23-hour day at the site is refused with 902 registry_load_rejected, exit 5, by
#      forl-registry, naming the file, the row and the lint
#   8  `xtask check-caps` finds no wall time in forl-clock, and no runtime in what the kernels reach
# Output: $FORL_BD060_OUT/<host triple>/ (default evidence/BD-060/<triple>/): one log per step, e2e.jsonl,
# refusal.jsonl, order_digests.txt and digests.txt. Exit 0 only if every step passes; otherwise the number of the first
# failed step.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  if [ -z "${!v:-}" ]; then
    echo "bd_060: step 1: the job budget is undeclared ($v unset); refusing (§72.2 rule 8)" >&2
    exit 2
  fi
done
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
[ -n "$TRIPLE" ] || { echo "bd_060: step 1: rustc -vV gave no host triple" >&2; exit 2; }
OUT=${FORL_BD060_OUT:-evidence/BD-060}/$TRIPLE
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
    echo "bd_060: step $1: $2: exit $3 (see $OUT/$4)" >&2
  else
    echo "step $1: $2"
  fi
  printf '{"ts_utc":"%s","bead":"BD-060","step":%s,"what":"%s","exit":%s,"verdict":"%s","log":"%s","seconds":%s,"host":"%s","revision":"%s"}\n' \
    "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$1" "$2" "$3" "$verdict" "$4" "$((SECONDS - $5))" "$TRIPLE" "$REVISION" >> "$OUT/e2e.jsonl"
}
xtask() { cargo run -q --locked -j "$FORL_JOB_CORES" -p xtask -- "$@"; }
said() { python3 -I scripts/e2e/bd_060_clock_order.py "$@"; }

at=$SECONDS
run load.txt xtask lint registries --installed M0 \
  --file calendars=registries/calendars.toml --file priority=registries/priority.toml
code=$?
[ "$code" -ne 0 ] || { said loaded "$OUT/load.txt"; code=$?; }
step 1 "both registries load at M0" "$code" load.txt "$at"

at=$SECONDS
run test_bd_060.txt cargo test -p forl-clock --test bd_060 --locked -j "$FORL_JOB_CORES" -- --nocapture --test-threads 1
code=$?
[ "$code" -ne 0 ] || { said ran "$OUT/test_bd_060.txt"; code=$?; }
step 2 "the tests of forl-clock pass" "$code" test_bd_060.txt "$at"
sed -n 's/^.*BD060-REFUSAL //p' "$OUT/test_bd_060.txt" | sort -u > "$OUT/refusal.jsonl"
sed -n 's/^.*BD060-ORDER //p' "$OUT/test_bd_060.txt" | sort -u > "$OUT/order_digests.txt"

at=$SECONDS
said morning "$OUT/order_digests.txt"
step 3 "the premise-7 morning and its twin have the plan's order" "$?" order_digests.txt "$at"
at=$SECONDS
said refusals "$OUT/refusal.jsonl"
step 4 "the planted refusals have their code, exit and raiser" "$?" refusal.jsonl "$at"
at=$SECONDS
said workers "$OUT/order_digests.txt"
step 5 "1, 2, 4 and 8 threads give one order" "$?" order_digests.txt "$at"

at=$SECONDS
run test_bd_060_types.txt cargo test -p forl-types --test bd_060_types --locked -j "$FORL_JOB_CORES"
code=$?
[ "$code" -ne 0 ] || { said ran "$OUT/test_bd_060_types.txt"; code=$?; }
[ "$code" -ne 0 ] || { cargo metadata --format-version 1 --no-deps --locked | said needs > "$OUT/needs.txt" 2>&1; code=$?; }
step 6 "the golden bytes hold and forl-clock needs no other crate" "$code" test_bd_060_types.txt "$at"

at=$SECONDS
said shorten registries/calendars.toml "$OUT/calendars_23_hours.toml" || exit 2
run dst_row.txt xtask lint registries --installed M0 --file "calendars=$OUT/calendars_23_hours.toml"
code=$?
if [ "$code" -eq 8 ]; then said rejected "$OUT/dst_row.txt"; code=$?; else code=1; fi
step 7 "a 23-hour day at the site is refused at load" "$code" dst_row.txt "$at"

at=$SECONDS
run check_caps.txt xtask check-caps
step 8 "no wall time in the clock" "$?" check_caps.txt "$at"

digests=$(xtask digest registries/calendars.toml registries/priority.toml Cargo.lock "$OUT"/*.txt "$OUT"/*.jsonl "$OUT"/*.toml 2>&1) \
  || { echo "bd_060: the evidence digests failed: $digests" >&2; exit 2; }
printf '%s\n' "$digests" | scrub > "$OUT/digests.txt"
if [ "$FAILED" -ne 0 ]; then
  echo "bd_060: failed at step $FAILED on $TRIPLE; evidence in $OUT" >&2
  exit "$FAILED"
fi
echo "bd_060: all eight steps pass on $TRIPLE; evidence in $OUT"
