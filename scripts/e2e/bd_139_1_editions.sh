#!/usr/bin/env bash
# BD-139.1 end to end: which published rule binds a refinery, asked from outside through `rule_at`. No mocks: the pack that ships
# (crates/forl-rulebook/packs/us-2026.json), a made-up site, and the program that reads both from their files.
#
# Steps (bead BD-139.1, "End-to-end scripts"):
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN; absent -> exit 2), and the program builds
#   2  `cargo test -p forl-rulebook --test bd_139_1` passes, and ran more than no tests
#   3  every parameter that the site needs has one edition, and every answer names its publication and its paragraph
#   4  everything that binds the site on 4 July 2026 comes out, the waiver of 29 June among it
#   5  without one edition the parameter is refused: 812 rule_parameter_missing, exit 3
#   6  that same waiver, read the day before it was written, is refused: 510 rule_edition, exit 3
#   7  the same question gives the same bytes twice, and with the pack's rows backwards
# Output: $FORL_BD139_1_OUT/<host triple>/ (default evidence/BD-139.1/<triple>/): one file per answer, e2e.jsonl, refusal.jsonl and digests.txt.
# Exit 0 only if every step passes; otherwise the number of the first failed step.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  if [ -z "${!v:-}" ]; then
    echo "bd_139_1: step 1: the job budget is undeclared ($v unset); refusing (§72.2 rule 8)" >&2
    exit 2
  fi
done
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
[ -n "$TRIPLE" ] || { echo "bd_139_1: step 1: rustc -vV gave no host triple" >&2; exit 2; }
OUT=${FORL_BD139_1_OUT:-evidence/BD-139.1}/$TRIPLE
mkdir -p "$OUT" || exit 2
TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target}
REVISION=${FORL_SOURCE_COMMIT:-$(git rev-parse HEAD 2>/dev/null || echo unknown)}
HERE=$PWD
FAILED=0
PACK=crates/forl-rulebook/packs/us-2026.json
SITE=crates/forl-rulebook/tests/fixtures/bd_139_1/site_4_july.json
EARLY=crates/forl-rulebook/tests/fixtures/bd_139_1/site_28_june.json
WAIVER=RED-RVP-US-20260630-2
NEEDS="RVP/US/summer-rvp FERC_INDEX/US/multiplier JONES_ACT/US/coastwise-vessel"
: > "$OUT/e2e.jsonl"
: > "$OUT/refusal.jsonl"

scrub() { sed -e "s|$TARGET_DIR|\$CARGO_TARGET_DIR|g" -e "s|$HERE|.|g"; }
# step NUMBER WHAT CODE FILE START: one line of e2e.jsonl; the first failure is remembered.
step() {
  local verdict=pass
  if [ "$3" -ne 0 ]; then
    verdict=fail
    [ "$FAILED" -ne 0 ] || FAILED=$1
    echo "bd_139_1: step $1: $2: exit $3 (see $OUT/$4)" >&2
  else
    echo "step $1: $2"
  fi
  printf '{"ts_utc":"%s","bead":"BD-139.1","test":"bd_139_1_editions","step":%s,"what":"%s","exit":%s,"verdict":"%s","output":"%s","seconds":%s,"host":"%s","revision":"%s"}\n' \
    "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$1" "$2" "$3" "$verdict" "$4" "$((SECONDS - $5))" "$TRIPLE" "$REVISION" >> "$OUT/e2e.jsonl"
}
said() { python3 -I -B scripts/e2e/bd_139_1_editions.py "$@"; }
# ask FILE WANTED_EXIT ARGUMENTS...: the program's answer in FILE; 0 only if it ended with WANTED_EXIT.
ask() {
  local file="$OUT/$1" wanted=$2 code
  shift 2
  "$RULE_AT" "$@" > "$file" 2>&1 < /dev/null
  code=$?
  [ "$code" -eq "$wanted" ] || { echo "bd_139_1: exit $code, not $wanted: rule_at $*" >&2; return 1; }
}

at=$SECONDS
cargo build --locked -j "$FORL_JOB_CORES" -p forl-rulebook --example rule_at 2>&1 < /dev/null | scrub > "$OUT/build.txt"
code=${PIPESTATUS[0]}
step 1 "the program builds" "$code" build.txt "$at"
[ "$code" -eq 0 ] || exit 1
RULE_AT=$TARGET_DIR/debug/examples/rule_at

at=$SECONDS
cargo test --locked -j "$FORL_JOB_CORES" -p forl-rulebook --test bd_139_1 2>&1 < /dev/null | scrub > "$OUT/test_bd_139_1.txt"
code=${PIPESTATUS[0]}
[ "$code" -ne 0 ] || { said ran "$OUT/test_bd_139_1.txt"; code=$?; }
step 2 "the tests of the editions pass" "$code" test_bd_139_1.txt "$at"

at=$SECONDS
# shellcheck disable=SC2086 # each parameter is a word of its own
ask governs.jsonl 0 "$PACK" "$SITE" governs $NEEDS && said governs "$OUT/governs.jsonl" $NEEDS
step 3 "every parameter that the site needs has one edition" "$?" governs.jsonl "$at"

at=$SECONDS
ask binds.jsonl 0 "$PACK" "$SITE" binds && said binds "$OUT/binds.jsonl" "$WAIVER"
step 4 "everything that binds the site comes out" "$?" binds.jsonl "$at"

at=$SECONDS
said without "$PACK" FERC_INDEX "$OUT/pack_without_index.json" || exit 2
ask missing.jsonl 3 "$OUT/pack_without_index.json" "$SITE" governs FERC_INDEX/US/multiplier &&
  said refused "$OUT/missing.jsonl" 812 rule_parameter_missing "" "$OUT/refusal.jsonl"
step 5 "a parameter without an edition is refused with 812" "$?" missing.jsonl "$at"

at=$SECONDS
ask read.jsonl 0 "$PACK" "$SITE" read "$WAIVER" &&
  ask early.jsonl 3 "$PACK" "$EARLY" read "$WAIVER" &&
  said refused "$OUT/early.jsonl" 510 lookahead_violation rule_edition "$OUT/refusal.jsonl"
step 6 "a waiver is not read before it was written" "$?" early.jsonl "$at"

at=$SECONDS
said backwards "$PACK" "$OUT/pack_backwards.json" || exit 2
ask binds_again.jsonl 0 "$PACK" "$SITE" binds &&
  ask binds_backwards.jsonl 0 "$OUT/pack_backwards.json" "$SITE" binds &&
  said same "$OUT/binds.jsonl" "$OUT/binds_again.jsonl" "$OUT/binds_backwards.jsonl"
step 7 "the order of the rows changes nothing" "$?" binds_backwards.jsonl "$at"

said digests "$PACK" "$SITE" "$EARLY" "$OUT"/*.jsonl "$OUT"/*.json | scrub > "$OUT/digests.txt" || exit 2
if [ "$FAILED" -ne 0 ]; then
  echo "bd_139_1: failed at step $FAILED on $TRIPLE; evidence in $OUT" >&2
  exit "$FAILED"
fi
echo "bd_139_1: all seven steps pass on $TRIPLE; evidence in $OUT"
