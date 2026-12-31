#!/usr/bin/env bash
# RC-25 end to end: score the forecast ledger again with the second scorer, from raw bytes, and compare it with the first.
#
#   rc_25_independent_scores.sh [--verify-only]
#
# FORL_FORECAST_INPUTS names the operator's content-addressed store (outside git). FORL_OPENSSL names another OpenSSL.
#   1  the second scorer's own tests: grids scored by hand, and a second formula on random grids
#   2  every id, digest and link of the ledger, from the genesis on
#   3  both time stamps of every registration, offline
#   4  every loss as an exact fraction, with the outcome from the bytes that the publisher served
#   5  the comparison with evidence/RC-06/scorecard.json, fraction by fraction
#   6  five copies: one unchanged, one changed outcome, one changed byte, one changed baseline, one forged ledger
# Exit: 0 all pass | the failing step's number. One JSON line per step on stdout. The results go to evidence/RC-25/. With
# --verify-only nothing is written there, and the scores and the comparison must equal the stored ones byte for byte.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 9
: "${FORL_FORECAST_INPUTS:?set it to the forecast input store}"
OPENSSL=${FORL_OPENSSL:-openssl}
LEDGER=forecasts/wk0 EV=evidence/RC-25 CARD=evidence/RC-06/scorecard.json
export PYTHONDONTWRITEBYTECODE=1
LOGS=$(mktemp -d) || exit 9
VERIFY=0 OUT=$EV
if [ "${1:-}" = "--verify-only" ]; then VERIFY=1 OUT=$LOGS; fi
mkdir -p "$OUT"
second() { python3 -I -B scripts/forecast/independent_scores.py "$@"; }
step() {  # number, name, exit code, detail
  local line
  line=$(python3 -I -c 'import datetime,json,sys
n,name,code,detail,verify=sys.argv[1:6]
print(json.dumps({"bead":"RC-25","test":"scripts/e2e/rc_25_independent_scores.sh","log_profile":"study","step":int(n),
"name":name,"exit":int(code),"ok":code=="0","detail":detail.strip(),"verify_only":verify=="1",
"utc":datetime.datetime.now(datetime.UTC).strftime("%Y-%m-%dT%H:%M:%SZ")},sort_keys=True))' "$1" "$2" "$3" "$4" "$VERIFY")
  echo "$line"
  [ "$VERIFY" = 1 ] || echo "$line" >> "$EV/e2e.jsonl"
  [ "$3" = 0 ] || exit "$1"
}
said() { tail -c 700 "$LOGS/$1" | tr '\n' ' '; }

python3 -I -B scripts/forecast/test_independent_scores.py > "$LOGS/tests" 2>&1
step 1 known_answers $? "$(grep '^Ran ' "$LOGS/tests")"

second chain --ledger "$LEDGER" > "$LOGS/chain" 2>&1
step 2 chain $? "$(said chain)"

second stamps --ledger "$LEDGER" --openssl "$OPENSSL" > "$LOGS/stamps" 2>&1
step 3 time_stamps $? "$(said stamps)"

second score --ledger "$LEDGER" --store "$FORL_FORECAST_INPUTS" > "$OUT/second_scores.jsonl" 2> "$LOGS/score"
CODE=$?
if [ "$CODE" = 0 ] && [ "$VERIFY" = 1 ]; then cmp "$OUT/second_scores.jsonl" "$EV/second_scores.jsonl" 2> "$LOGS/score" || CODE=8; fi
step 4 scores $CODE "$(said score) blake3 $(b3sum --no-names "$OUT/second_scores.jsonl")"

python3 scripts/forecast/compare_scores.py --scorecard "$CARD" --second "$OUT/second_scores.jsonl" --ledger "$LEDGER" \
  > "$OUT/comparison.jsonl" 2> "$LOGS/compare"
CODE=$?
if [ "$CODE" = 0 ] && [ "$VERIFY" = 1 ]; then cmp "$OUT/comparison.jsonl" "$EV/comparison.jsonl" 2> "$LOGS/compare" || CODE=8; fi
step 5 comparison $CODE "$(said compare) $(grep -c '"verdict": "equal"' "$OUT/comparison.jsonl") equal, $(grep -c DIFFERENT "$OUT/comparison.jsonl") different"

second tamper --ledger "$LEDGER" --store "$FORL_FORECAST_INPUTS" --openssl "$OPENSSL" > "$OUT/tampering.jsonl" 2> "$LOGS/tamper"
step 6 tampering $? "$(said tamper) $(grep -c '"case"' "$OUT/tampering.jsonl") copies judged"
