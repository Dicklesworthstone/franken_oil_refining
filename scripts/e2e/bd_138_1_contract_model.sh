#!/usr/bin/env bash
# BD-138.1 end to end: contracts read, refused, priced and valued from outside through `contract_terms`. No mocks: the contracts under
# crates/forl-contract/tests/fixtures/bd_138/ are made up, and the program reads them from their file. bd_138_1_contract_model.py works every number out
# again in fractions of its own.
#
# Steps (bead BD-138.1, "End-to-end scripts"):
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN; absent -> exit 2), and the program builds
#   2  `cargo test -p forl-contract --test bd_138_1` passes, and ran more than no tests
#   3  every family's contract is read: a fixed-price sale, a cash swap, an option, a letter of credit, an exchange of two legs, and seven more
#   4  a contract without one of its terms and a swap with a title are refused: 821, and 821 contract_family_field_inapplicable, exit 3
#   5  FX-EDR-01: the differential is -10 and the invoice 90; with the old sign it is 110, and does not fit
#   6  the lower of two windows is worth 2.82 $/bbl to who has seen both, and nothing to who has seen neither
#   7  a cargo of crude is priced to the cent from an index, a differential, its gravity and an option
# Output: $FORL_BD138_1_OUT/<host triple>/ (default evidence/BD-138.1/<triple>/): one file per answer, e2e.jsonl, refusal.jsonl and digests.txt.
# Exit 0 only if every step passes; otherwise the number of the first failed step.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  if [ -z "${!v:-}" ]; then
    echo "bd_138_1: step 1: the job budget is undeclared ($v unset); refusing (§72.2 rule 8)" >&2
    exit 2
  fi
done
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
[ -n "$TRIPLE" ] || { echo "bd_138_1: step 1: rustc -vV gave no host triple" >&2; exit 2; }
OUT=${FORL_BD138_1_OUT:-evidence/BD-138.1}/$TRIPLE
mkdir -p "$OUT" || exit 2
TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target}
REVISION=${FORL_SOURCE_COMMIT:-$(git rev-parse HEAD 2>/dev/null || echo unknown)}
HERE=$PWD
FAILED=0
CONTRACTS=crates/forl-contract/tests/fixtures/bd_138/contracts.json
WORK=$(mktemp -d "${TMPDIR:-/tmp}/bd_138_1.XXXXXX") || exit 2
trap 'rm -f "$WORK"/worlds_*.txt; rmdir "$WORK"' EXIT
: > "$OUT/e2e.jsonl"
: > "$OUT/refusal.jsonl"

scrub() { sed -e "s|$TARGET_DIR|\$CARGO_TARGET_DIR|g" -e "s|$HERE|.|g"; }
digest() { said digests "$1" | cut -c1-64; }
# step NUMBER WHAT CODE FILE START [INPUT [REFUSED]]: one line of e2e.jsonl; the first failure is remembered. REFUSED is the code that the program had to give.
step() {
  local verdict=pass input=${6:-$CONTRACTS}
  if [ "$3" -ne 0 ]; then
    verdict=fail
    [ "$FAILED" -ne 0 ] || FAILED=$1
    echo "bd_138_1: step $1: $2: exit $3 (see $OUT/$4)" >&2
  else
    echo "step $1: $2"
  fi
  printf '{"ts_utc":"%s","bead":"BD-138.1","test":"bd_138_1_contract_model","step":%s,"what":"%s","exit":%s,"verdict":"%s","input":"%s","input_sha256":"%s","output":"%s","output_sha256":"%s","refused":%s,"seconds":%s,"host":"%s","revision":"%s","scope":"fixture"}\n' \
    "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$1" "$2" "$3" "$verdict" "$(basename "$input")" "$(digest "$input")" "$4" "$(digest "$OUT/$4")" "${7:-null}" \
    "$((SECONDS - $5))" "$TRIPLE" "$REVISION" >> "$OUT/e2e.jsonl"
}
said() { python3 -I -B scripts/e2e/bd_138_1_contract_model.py "$@"; }
# ask FILE WANTED_EXIT ARGUMENTS...: the program's answer in FILE; 0 only if it ended with WANTED_EXIT.
ask() {
  local file="$OUT/$1" wanted=$2 code
  shift 2
  "$TERMS" "$@" > "$file" 2>&1 < /dev/null
  code=$?
  [ "$code" -eq "$wanted" ] || { echo "bd_138_1: exit $code, not $wanted: contract_terms $*" >&2; return 1; }
}

at=$SECONDS
cargo build --locked -j "$FORL_JOB_CORES" -p forl-contract --example contract_terms 2>&1 < /dev/null | scrub > "$OUT/build.txt"
code=${PIPESTATUS[0]}
step 1 "the program builds" "$code" build.txt "$at"
[ "$code" -eq 0 ] || exit 1
TERMS=$TARGET_DIR/debug/examples/contract_terms

at=$SECONDS
cargo test --locked -j "$FORL_JOB_CORES" -p forl-contract --test bd_138_1 2>&1 < /dev/null | scrub > "$OUT/test_bd_138_1.txt"
code=${PIPESTATUS[0]}
[ "$code" -ne 0 ] || { said ran "$OUT/test_bd_138_1.txt"; code=$?; }
step 2 "the tests of the contracts pass" "$code" test_bd_138_1.txt "$at"

at=$SECONDS
ask read.jsonl 0 read "$CONTRACTS" && said read "$CONTRACTS" "$OUT/read.jsonl"
step 3 "every family has a contract without a field that it does not need" "$?" read.jsonl "$at"

at=$SECONDS
said spoil "$CONTRACTS" "$OUT/spoiled.json" || exit 2
ask refused.jsonl 3 read "$OUT/spoiled.json" && said refused "$OUT/refused.jsonl" "$OUT/spoiled.json" "$OUT/refusal.jsonl"
step 4 "a term too few and a term too many are refused" "$?" refused.jsonl "$at" "$OUT/spoiled.json" 821

at=$SECONDS
ask sign.jsonl 0 parity 90 100 0 -10 && ask sign_old.jsonl 0 parity 90 100 0 10 && ask sign_level.jsonl 0 parity 100 100 0 0 &&
  said sign "$OUT/sign.jsonl" "$OUT/sign_old.jsonl" "$OUT/sign_level.jsonl"
step 5 "the differential closes the gap" "$?" sign.jsonl "$at"

at=$SECONDS
said worlds "$WORK/worlds_after.txt" "$WORK/worlds_before.txt" || exit 2
ask worth_after.jsonl 0 worth buyer "$WORK/worlds_after.txt" && ask worth_before.jsonl 0 worth buyer "$WORK/worlds_before.txt" &&
  said worth "$WORK/worlds_after.txt" "$OUT/worth_after.jsonl" "$OUT/worth_before.jsonl"
step 6 "a choice is worth what it is worth" "$?" worth_after.jsonl "$at"

at=$SECONDS
said quotes "$OUT/quotes.json" || exit 2
ask priced.jsonl 0 price "$CONTRACTS" crude_offer "$OUT/quotes.json" && said priced "$CONTRACTS" "$OUT/quotes.json" "$OUT/priced.jsonl"
step 7 "a cargo is priced to the cent" "$?" priced.jsonl "$at" "$OUT/quotes.json"

said digests "$CONTRACTS" "$OUT"/*.jsonl "$OUT"/*.json | scrub > "$OUT/digests.txt" || exit 2
if [ "$FAILED" -ne 0 ]; then
  echo "bd_138_1: failed at step $FAILED on $TRIPLE; evidence in $OUT" >&2
  exit "$FAILED"
fi
echo "bd_138_1: all seven steps pass on $TRIPLE; evidence in $OUT"
