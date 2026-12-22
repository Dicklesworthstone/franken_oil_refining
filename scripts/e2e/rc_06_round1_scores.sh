#!/usr/bin/env bash
# RC-06 end to end: score forecast round 1 by the preregistered rules and write the results page.
#
#   rc_06_round1_scores.sh [--verify-only]
#
# FORL_FORECAST_INPUTS names the operator's content-addressed store (outside git).
# FORL_OPENSSL names the pinned OpenSSL build when the one on PATH is another version.
#   1  the registration chain and every timestamp verify from the archived bytes (a failure stops the run)
#   2  the scorecard; with --verify-only it is recomputed at the stored cutoff and must equal the stored one byte for byte
#   3  (not with --verify-only) the scores are appended to the write-once score history
#   4  the results page; with --verify-only the page on disk must be what the scorecard gives
#   5  no registration, token or preregistration byte changed
#   6  the scoring test suites, side by side
# Exit: 0 all pass | the failing step's number. One JSON line per step on stdout; a scoring run also appends them to
# evidence/RC-06/e2e.jsonl.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 9
: "${FORL_FORECAST_INPUTS:?set it to the forecast input store}"
VERIFY=0
[ "${1:-}" = "--verify-only" ] && VERIFY=1
LEDGER=forecasts/wk0 EV=evidence/RC-06 PAGE=docs/forecast/round_1_results.md BUDGET=(--cores 1 --mem-gb 1 --wall-min 20)
export PYTHONDONTWRITEBYTECODE=1
LOGS=$(mktemp -d) || exit 9
mkdir -p "$EV"
step() {  # number, name, exit code, detail
  local line
  line=$(python3 -c 'import datetime,json,sys
n,name,code,detail,verify=sys.argv[1:6]
print(json.dumps({"bead":"RC-06","test":"scripts/e2e/rc_06_round1_scores.sh","log_profile":"study","step":int(n),
"name":name,"exit":int(code),"ok":code=="0","detail":detail,"verify_only":verify=="1",
"utc":datetime.datetime.now(datetime.UTC).strftime("%Y-%m-%dT%H:%M:%SZ")},sort_keys=True))' "$1" "$2" "$3" "$4" "$VERIFY")
  echo "$line"
  [ "$VERIFY" = 1 ] || echo "$line" >> "$EV/e2e.jsonl"
  [ "$3" = 0 ] || exit "$1"
}
frozen() {  # one digest over every file that must never change
  find "$LEDGER/registrations" "$LEDGER/receipts" "$LEDGER/preregistration" "$LEDGER/tsa" -type f | LC_ALL=C sort \
    | xargs b3sum | b3sum --no-names
}
BEFORE=$(frozen)

python3 scripts/forecast/forl_forecast.py --ledger "$LEDGER" "${BUDGET[@]}" check > "$LOGS/check.json" 2> "$LOGS/check.err"
CODE=$?
[ "$CODE" = 0 ] || tail -c 600 "$LOGS/check.json" >> "$LOGS/check.err"
step 1 chain_and_timestamps "$CODE" "$(tail -c 600 "$LOGS/check.err" | tr '\n' ' ')"

if [ "$VERIFY" = 1 ]; then
  AS_OF=$(python3 -c 'import json; print(json.load(open("evidence/RC-06/scorecard.json"))["as_of"])') || exit 2
else
  AS_OF=$(date -u +%Y-%m-%dT%H:%M:%SZ)
fi
SCORE=(--ledger "$LEDGER" --store "$FORL_FORECAST_INPUTS" --questions "$LEDGER/questions.json" --as-of "$AS_OF"
  --release-mode PubliclyAvailableAtTime "${BUDGET[@]}")
python3 scripts/forecast/wk0_registrations.py scorecard-observed "${SCORE[@]}" > "$LOGS/scorecard.json" 2> "$LOGS/score.err"
CODE=$?
if [ "$CODE" = 0 ] && [ "$VERIFY" = 1 ]; then
  cmp -s "$LOGS/scorecard.json" "$EV/scorecard.json" || CODE=8
elif [ "$CODE" = 0 ]; then
  cp "$LOGS/scorecard.json" "$EV/scorecard.json"
fi
step 2 scorecard "$CODE" "as of $AS_OF; blake3 $(b3sum --no-names "$LOGS/scorecard.json")"

if [ "$VERIFY" = 0 ]; then
  python3 scripts/forecast/wk0_registrations.py record-observed "${SCORE[@]}" > "$LOGS/record.json" 2> "$LOGS/record.err"
  CODE=$?
  step 3 score_history $CODE "$(python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); print("appended", d["appended"], "head", d["head"])' \
    "$LOGS/record.json" 2>&1 | tail -1)"
  python3 scripts/forecast/round1_scores.py --scorecard "$EV/scorecard.json" --ledger "$LEDGER" --output "$PAGE"
  step 4 results_page $? "$PAGE"
else
  python3 scripts/forecast/round1_scores.py --scorecard "$LOGS/scorecard.json" --ledger "$LEDGER" --check "$PAGE" > "$LOGS/page.txt" 2>&1
  step 4 results_page $? "$(tail -1 "$LOGS/page.txt")"
fi

AFTER=$(frozen)
CODE=0
[ "$BEFORE" = "$AFTER" ] || CODE=8
step 5 frozen_bytes_unchanged $CODE "$AFTER"

cd scripts/forecast || exit 9
PIDS=()
SUITES=(test_round1_scores test_observed_score_history test_wk0_release_resolution test_wk0_submissions)
for s in "${SUITES[@]}"; do python3 "$s.py" > "$LOGS/$s.log" 2>&1 & PIDS+=($!); done
BAD=""
for i in "${!SUITES[@]}"; do wait "${PIDS[$i]}" || BAD="$BAD ${SUITES[$i]}"; done
cd ../.. || exit 9
CODE=0
[ -z "$BAD" ] || CODE=8
step 6 test_suites $CODE "${BAD:-$(cat "$LOGS"/test_*.log | awk '/^Ran /{n+=$2} END{print n" tests pass"}')}"
