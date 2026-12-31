#!/usr/bin/env bash
# BD-043.3 end to end: amounts that never wrap, money that is rounded only where a rule says so, and no money in a float.
# No mocks: the test program of forl-qty through its public API, and lint L-6 on this workspace.
#
# Steps (bead BD-043.3):
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN; absent -> 919, exit 2)
#   2  `cargo test -p forl-qty --test bd_043_3` passes, and ran more than no tests, and what must not compile ("probability
#      2", a rounding rule without its point) does not; the digests are those of every other host whose evidence lies beside
#      this one's
#   3  what overflows (102), mixes bases (105) or time axes (109), or is no canonical record (902) was refused with its code
#      and exit, and two half cents were nothing apart and one cent together
#   4  lint L-6 (`xtask check-claims --only L-6`) passes on this workspace, and finds a public f64 price and a public f64
#      count of barrels planted in a copy of it (exit 8); a manifest there that cannot be read gives exit 2
# Output: $FORL_BD0433_OUT/<host triple>/ (default evidence/BD-043.3/<triple>/): the log, e2e.jsonl, refusal.jsonl,
# l6_honest.jsonl, l6_planted.jsonl, golden_digests.txt (the same on every host) and digests.txt. Exit 0 only if every step
# passes; otherwise the number of the first failed step.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  if [ -z "${!v:-}" ]; then
    echo "bd_043_3: step 1: 919: the job budget is undeclared ($v unset); refusing (§72.2 rule 8)" >&2
    exit 2
  fi
done
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
[ -n "$TRIPLE" ] || { echo "bd_043_3: step 1: rustc -vV gave no host triple" >&2; exit 2; }
OUT=${FORL_BD0433_OUT:-evidence/BD-043.3}/$TRIPLE
mkdir -p "$OUT" || exit 2
TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target}
REVISION=${FORL_SOURCE_COMMIT:-$(git rev-parse HEAD 2>/dev/null || echo unknown)}
HERE=$PWD
FAILED=0
LOG=test_bd_043_3.txt
: > "$OUT/e2e.jsonl"

scrub() { sed -e "s|$TARGET_DIR|\$CARGO_TARGET_DIR|g" -e "s|$HERE|.|g"; }
# step NUMBER WHAT CODE LOG START: one line of e2e.jsonl; the first failure is remembered.
step() {
  local verdict=pass
  if [ "$3" -ne 0 ]; then
    verdict=fail
    [ "$FAILED" -ne 0 ] || FAILED=$1
    echo "bd_043_3: step $1: $2: exit $3 (see $OUT/$4)" >&2
  else
    echo "step $1: $2"
  fi
  printf '{"ts_utc":"%s","bead":"BD-043.3","step":%s,"what":"%s","exit":%s,"verdict":"%s","log":"%s","seconds":%s,"host":"%s","revision":"%s"}\n' \
    "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$1" "$2" "$3" "$verdict" "$4" "$((SECONDS - $5))" "$TRIPLE" "$REVISION" >> "$OUT/e2e.jsonl"
}
said() { python3 -I scripts/e2e/bd_043_3_amounts_money.py "$@"; }
at=$SECONDS
env -u FORL_JOB_CORES bash "scripts/e2e/${0##*/}" 2>&1 | scrub > "$OUT/budget.txt"
[ "${PIPESTATUS[0]}" -eq 2 ] && grep -q "919: the job budget is undeclared" "$OUT/budget.txt"
step 1 "a run without a job budget is refused" "$?" budget.txt "$at"

at=$SECONDS
{
  echo "# command: cargo test -p forl-qty --test bd_043_3 --locked -j $FORL_JOB_CORES -- --nocapture --test-threads 1"
  echo "# revision: $REVISION; host: $TRIPLE; budget: $FORL_JOB_CORES cores, $FORL_JOB_MEM_GB GB, $FORL_JOB_WALL_MIN min"
  cargo test -p forl-qty --test bd_043_3 --locked -j "$FORL_JOB_CORES" -- --nocapture --test-threads 1 2>&1 < /dev/null &&
    cargo test -p forl-qty --doc --locked -j "$FORL_JOB_CORES" 2>&1 < /dev/null
} | scrub > "$OUT/$LOG"
code=${PIPESTATUS[0]}
[ "$code" -ne 0 ] || { said ran "$OUT/$LOG"; code=$?; }
sed -n 's/^.*BD0433-REFUSAL //p' "$OUT/$LOG" | sort -u > "$OUT/refusal.jsonl"
sed -n 's/^.*BD0433-DIGEST //p' "$OUT/$LOG" | sort -u > "$OUT/golden_digests.txt"
[ -s "$OUT/golden_digests.txt" ] || code=1
others=0
for other in "$OUT"/../*/golden_digests.txt; do
  [ "$other" -ef "$OUT/golden_digests.txt" ] && continue
  others=$((others + 1))
  cmp -s "$other" "$OUT/golden_digests.txt" || {
    echo "bd_043_3: $TRIPLE differs from $other:" >&2
    diff "$other" "$OUT/golden_digests.txt" >&2
    code=1
  }
done
step 2 "the tests of forl-qty pass, with the digests of $others other hosts" "$code" "$LOG" "$at"

at=$SECONDS
said refusals "$OUT/refusal.jsonl"
code=$?
[ "$code" -ne 0 ] || { said rounding "$OUT/$LOG"; code=$?; }
step 3 "overflow and mixtures are refused, and rounding late keeps the cent" "$code" refusal.jsonl "$at"

at=$SECONDS
PLANTED=$(mktemp -d "$TARGET_DIR/bd_043_3.XXXXXX") || exit 2
trap 'rm -rf "$PLANTED"' EXIT
cp -R Cargo.toml crates registries "$PLANTED/" || exit 2
said plant "$PLANTED"
code=$?
lint() { cargo run -q --locked -j "$FORL_JOB_CORES" -p xtask -- check-claims --root "$1" --only L-6 < /dev/null; }
lint . 2> "$OUT/l6.txt" > "$OUT/l6_honest.jsonl" || code=1
lint "$PLANTED" 2>> "$OUT/l6.txt" > "$OUT/l6_planted.jsonl"
[ "$?" -eq 8 ] || code=1
said spoil "$PLANTED"
lint "$PLANTED" 2>> "$OUT/l6.txt" > /dev/null
[ "$?" -eq 2 ] || code=1
scrub < "$OUT/l6.txt" > "$OUT/l6.tmp" && mv "$OUT/l6.tmp" "$OUT/l6.txt"
[ "$code" -ne 0 ] || { said lint "$OUT/l6_honest.jsonl" "$OUT/l6_planted.jsonl"; code=$?; }
step 4 "lint L-6 finds the planted floats and none in the workspace" "$code" l6.txt "$at"

rm -f "$OUT/digests.txt"
digests=$(cargo run -q --locked -j "$FORL_JOB_CORES" -p xtask -- digest tests/fixtures/bd_043_3/records.tsv Cargo.lock \
  "$OUT"/*.txt "$OUT"/*.jsonl 2>&1) || { echo "bd_043_3: the evidence digests failed: $digests" >&2; exit 2; }
printf '%s\n' "$digests" | scrub > "$OUT/digests.txt"
if [ "$FAILED" -ne 0 ]; then
  echo "bd_043_3: failed at step $FAILED on $TRIPLE; evidence in $OUT" >&2
  exit "$FAILED"
fi
echo "bd_043_3: all four steps pass on $TRIPLE, with the digests of $others other hosts; evidence in $OUT"
