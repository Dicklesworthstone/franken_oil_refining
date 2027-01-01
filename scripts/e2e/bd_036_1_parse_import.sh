#!/usr/bin/env bash
# BD-036.1 end to end: the plan's beads go into a new tracker, written by the real `br`. No mocks: the plan is the committed one, the trackers are
# databases in a scratch folder, and the import is the program as built. bd_036_1_parse_import.py drives steps 3 to 8 and says what each expects.
#
# Steps (bead BD-036.1, "End-to-end scripts"):
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN; absent -> exit 2), `br` is there, and xtask builds
#   2  `cargo test -p xtask --test bd_036_1` passes with the feature vv, and ran more than no tests
#   3  the plan reads: 52 packages, 377 beads, and its day-one list is the set of beads that wait for nothing
#   4  a plan with an edge to a bead that is not there is exit 8, and the tracker stays empty
#   5  one import, without a break, makes every issue and edge, and `br ready` offers exactly §72.6's beads; a second one meanwhile is refused
#   6  the same import again writes nothing, and the tracker's file keeps its bytes
#   7  an import that is killed twice goes on where it stopped: no issue is lost, doubled or made anew, and the edges are those of step 5
#   8  a lost edge comes back; a closed issue, a description that somebody wrote and an edge beyond the plan stay; a held bead is not offered
# Output: $FORL_BD036_1_OUT/<host triple>/ (default evidence/BD-036.1/<triple>/): the journals, each answer, e2e.jsonl.
# Exit 0 only if every step passes; otherwise the number of the first failed step.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  if [ -z "${!v:-}" ]; then
    echo "bd_036_1: step 1: the job budget is undeclared ($v unset); refusing (§72.2 rule 8)" >&2
    exit 2
  fi
done
command -v br > /dev/null || { echo "bd_036_1: step 1: no br on this host" >&2; exit 2; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
[ -n "$TRIPLE" ] || { echo "bd_036_1: step 1: rustc -vV gave no host triple" >&2; exit 2; }
OUT=${FORL_BD036_1_OUT:-evidence/BD-036.1}/$TRIPLE
mkdir -p "$OUT" || exit 2
TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target}
REVISION=${FORL_SOURCE_COMMIT:-$(git rev-parse HEAD 2>/dev/null || echo unknown)}
HERE=$PWD
SCRATCH=$(mktemp -d "${FORL_SCRATCH:-${TMPDIR:-/tmp}}/bd_036_1.XXXXXX") || exit 2
: > "$OUT/e2e.jsonl"

scrub() { sed -e "s|$TARGET_DIR|\$CARGO_TARGET_DIR|g" -e "s|$SCRATCH|\$SCRATCH|g" -e "s|$HERE|.|g"; }
# row STEP WHAT EXIT FILE SECONDS: one line of e2e.jsonl.
row() {
  local verdict=pass
  [ "$3" -eq 0 ] || verdict=fail
  printf '{"ts_utc":"%s","bead":"BD-036.1","test":"bd_036_1_parse_import","step":%s,"what":"%s","exit":%s,"verdict":"%s","output":"%s","seconds":%s,"host":"%s","revision":"%s"}\n' \
    "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$1" "$2" "$3" "$verdict" "$4" "$5" "$TRIPLE" "$REVISION" >> "$OUT/e2e.jsonl"
}

at=$SECONDS
cargo build --locked -j "$FORL_JOB_CORES" -p xtask --features vv 2>&1 < /dev/null | scrub > "$OUT/build.txt"
code=${PIPESTATUS[0]}
row 1 "xtask builds with the feature vv, beside $(br --version)" "$code" build.txt "$((SECONDS - at))"
[ "$code" -eq 0 ] || { echo "bd_036_1: step 1: xtask does not build (see $OUT/build.txt)" >&2; exit 1; }
cp "$TARGET_DIR/debug/xtask" "$SCRATCH/xtask" || exit 1

at=$SECONDS
cargo test --locked -j "$FORL_JOB_CORES" -p xtask --features vv --test bd_036_1 2>&1 < /dev/null | scrub > "$OUT/test_bd_036_1.txt"
code=${PIPESTATUS[0]}
grep -q '^test result: ok\. [1-9]' "$OUT/test_bd_036_1.txt" || code=101
row 2 "the tests of the import pass" "$code" test_bd_036_1.txt "$((SECONDS - at))"
[ "$code" -eq 0 ] || { echo "bd_036_1: step 2: see $OUT/test_bd_036_1.txt" >&2; exit 2; }

python3 -I -B scripts/e2e/bd_036_1_parse_import.py "$SCRATCH/xtask" "$SCRATCH" "$OUT" "$TRIPLE" "$REVISION"
code=$?
if [ "$code" -ne 0 ]; then
  echo "bd_036_1: failed at step $code on $TRIPLE; evidence in $OUT, trackers in $SCRATCH" >&2
  exit "$code"
fi
echo "bd_036_1: all eight steps pass on $TRIPLE; evidence in $OUT"
