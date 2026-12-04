#!/usr/bin/env bash
# BD-030 end to end: forl-types' exact times, stamps and clock declarations (ADR-024) on the native host (no mocks).
#
# Steps (bead BD-030, "End-to-end scripts"):
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN); absent -> exit 2
#   2  `cargo test -p forl-types --test bd_030` exits 0; the generated-case counts are recorded and each law ran on
#      10^4 cases (the stamp laws with collected optional and present, the full-width i64 arithmetic)
#   3  the compile-fail suite (`cargo test -p forl-types --doc`): every time.rs compile-fail case passes, i.e. fails
#      to compile with its pinned rustc error code
#   4  the golden stamp set: bd_030's pinned vectors pass and their digest goes to golden_stamp_digest.txt; given
#      FORL_BD030_OTHER_DIGEST (the other ISA's file), the two must be byte-identical
#   5  the planted overflow, 1/3 s period and mismatched-tag inputs through the public API: 109 with exit 3 for the
#      first two, a typed rejection for the tag; every TimeRefusal is its registered 109 row
#   6  the `Tick` tombstone scan (xtask's bd_030_tombstone): zero `Tick` identifiers outside the alias record
# Output: $OUT/<host triple>/ (default evidence/BD-030/<triple>/), one log per step plus digests.txt. Each test log
# starts with `# command: cargo test -p <crate> --test <target>` (or `--doc`). Absolute paths are written as
# $CARGO_TARGET_DIR and `.`. Exit 0 only if every step passes; otherwise the failed step's number, named on stderr.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  if [ -z "${!v:-}" ]; then
    echo "bd_030_types_time: step 1: the job budget is undeclared ($v unset); refusing (§72.2 rule 8)" >&2
    exit 2
  fi
done
JOBS=${FORL_JOB_CORES}
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
[ -n "$TRIPLE" ] || { echo "bd_030_types_time: step 1: rustc -vV gave no host triple" >&2; exit 2; }
OUT=${FORL_BD030_OUT:-evidence/BD-030}/$TRIPLE
mkdir -p "$OUT" || exit 2
TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target}
HERE=$PWD
# rch workers receive no .git: the dispatcher passes the commit (AGENTS.md); a git checkout reads it itself.
REVISION=${FORL_SOURCE_COMMIT:-$(git rev-parse HEAD 2>/dev/null || echo unknown)}

scrub() { sed -e "s|$TARGET_DIR|\$CARGO_TARGET_DIR|g" -e "s|$HERE|.|g"; }

# run STEP LOG COMMAND-LABEL ARGS...: one cargo test run, its log at $OUT/LOG headed by its command line.
run() {
  local step=$1 log="$OUT/$2" label=$3
  shift 3
  {
    echo "# command: $label"
    echo "# argv: cargo $* (budget: $FORL_JOB_CORES cores, $FORL_JOB_MEM_GB GB, $FORL_JOB_WALL_MIN min)"
    echo "# revision: $REVISION; host: $TRIPLE"
    cargo "$@" 2>&1
  } | scrub > "$log"
  local rc=${PIPESTATUS[0]}
  if [ "$rc" -ne 0 ] || ! grep -q '^test result: ok\.' "$log" || grep -q '^test result: FAILED' "$log"; then
    echo "bd_030_types_time: step $step: $label failed (see $log)" >&2
    return 1
  fi
  local n
  n=$(grep -E '^test result: ok\.' "$log" | awk '{s+=$4} END {print s+0}')
  if [ "$n" -eq 0 ]; then
    echo "bd_030_types_time: step $step: $label ran zero tests" >&2
    return 1
  fi
  echo "step $step: $label passed $n test(s)"
}

run 2 test_bd_030.txt "cargo test -p forl-types --test bd_030" \
  test -p forl-types --test bd_030 --locked -j "$JOBS" -- --nocapture || exit 2
for law in "stamp laws (collected optional): 10000 cases per axis" "stamp laws (collected present): 10000 cases per axis" \
  "full-width i64 laws: 10000 draws"; do
  grep -qF "$law" "$OUT/test_bd_030.txt" || { echo "bd_030_types_time: step 2: missing case count: $law" >&2; exit 2; }
done
grep -E '^(stamp laws|full-width i64 laws)' "$OUT/test_bd_030.txt" > "$OUT/case_counts.txt"

run 3 test_doc.txt "cargo test -p forl-types --doc" test -p forl-types --doc --locked -j "$JOBS" || exit 3
cf=$(grep -cE 'src/time\.rs - .* - compile fail \.\.\. ok$' "$OUT/test_doc.txt")
[ "$cf" -eq 8 ] || { echo "bd_030_types_time: step 3: $cf time.rs compile-fail cases passed, want 8" >&2; exit 3; }
fences=$(grep -c '^//[/!] ```compile_fail' crates/forl-types/src/time.rs)
pinned=$(grep -c '^//[/!] ```compile_fail,E[0-9]\{4\}$' crates/forl-types/src/time.rs)
[ "$fences" -eq 8 ] && [ "$pinned" -eq 8 ] || {
  echo "bd_030_types_time: step 3: $pinned of $fences time.rs compile-fail cases pin an error code, want 8 of 8" >&2
  exit 3
}
echo "step 3: $cf time.rs compile-fail cases fail to compile with their pinned error codes"

run 4 test_bd_030_golden_stamps.txt "cargo test -p forl-types --test bd_030" \
  test -p forl-types --test bd_030 --locked -j "$JOBS" golden_stamp_vectors_are_pinned -- --exact --nocapture || exit 4
digest=$(sed -n 's/^golden stamp digest \([0-9a-f]\{64\}\) over \([0-9]*\) rows$/\1 \2/p' "$OUT/test_bd_030_golden_stamps.txt")
[ -n "$digest" ] || { echo "bd_030_types_time: step 4: no golden stamp digest in the log" >&2; exit 4; }
printf 'golden stamp digest %s rows\n' "$digest" > "$OUT/golden_stamp_digest.txt"
if [ -n "${FORL_BD030_OTHER_DIGEST:-}" ]; then
  cmp -s "$OUT/golden_stamp_digest.txt" "$FORL_BD030_OTHER_DIGEST" || {
    echo "bd_030_types_time: step 4: golden stamp digest differs from $FORL_BD030_OTHER_DIGEST" >&2
    exit 4
  }
  echo "step 4: golden stamp digest identical to the other ISA's"
fi

run 5 test_bd_030_planted.txt "cargo test -p forl-types --test bd_030" \
  test -p forl-types --test bd_030 --locked -j "$JOBS" planted_overflow_third_second_and_mismatched_tag_refuse -- --exact || exit 5
run 5 test_bd_030_refusal_rows.txt "cargo test -p forl-types --test bd_030" \
  test -p forl-types --test bd_030 --locked -j "$JOBS" every_time_refusal_is_its_registered_109_row -- --exact || exit 5

run 6 test_bd_030_tombstone.txt "cargo test -p xtask --test bd_030_tombstone" \
  test -p xtask --test bd_030_tombstone --locked -j "$JOBS" -- --nocapture || exit 6
grep -qE 'tombstone scan: [0-9]+ Rust files, 0 `Tick` identifier\(s\)' "$OUT/test_bd_030_tombstone.txt" || {
  echo "bd_030_types_time: step 6: the tombstone scan did not report zero hits" >&2
  exit 6
}

# The digest list names its files explicitly, so it never digests itself while it is being written.
files=(test_bd_030.txt case_counts.txt test_doc.txt test_bd_030_golden_stamps.txt golden_stamp_digest.txt
  test_bd_030_planted.txt test_bd_030_refusal_rows.txt test_bd_030_tombstone.txt)
digests=$(cargo run -q --locked -j "$JOBS" -p xtask -- digest "${files[@]/#/$OUT/}" 2>&1) ||
  { echo "bd_030_types_time: the evidence digests failed: $digests" >&2; exit 2; }
printf '%s\n' "$digests" | scrub > "$OUT/digests.txt"
echo "bd_030_types_time: all six steps pass on $TRIPLE; evidence in $OUT"
