#!/usr/bin/env bash
# RC-07 end to end: the standing weekly round as it lies in the ledger, verified without a request to anyone.
#
#   rc_07_standing_round.sh [--verify-only]
#
# FORL_FORECAST_INPUTS names the operator's content-addressed store (outside git), PYTHON an interpreter with xlrd (default
# python3), FORL_OPENSSL the pinned OpenSSL build when the one on PATH is another version.
#   1  every registration, token and chain of the ledger verifies from its bytes (a failure stops the run)
#   2  the claim rule: two stamps, and the code is still the one that it describes; refused with 213 before it is stamped
#   3  (with a stamped rule) the status: weeks resolved, pending and missed, and the wealth of every account
#   4  every registered forecast of every round comes out of the archive again, digit for digit
#   5  no registration, token, rule or question changed
#   6  the test suites, side by side
# Exit: 0 all pass | the failing step's number. One JSON line per step on stdout; without --verify-only they are also appended
# to evidence/RC-07/e2e.jsonl.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 9
: "${FORL_FORECAST_INPUTS:?set it to the forecast input store}"
PYTHON=${PYTHON:-python3}
VERIFY=0
[ "${1:-}" = "--verify-only" ] && VERIFY=1
LEDGER=forecasts/wk0 EV=evidence/RC-07 BUDGET=(--cores 1 --mem-gb 1 --wall-min 20)
export PYTHONDONTWRITEBYTECODE=1
LOGS=$(mktemp -d) || exit 9
mkdir -p "$EV"
step() {  # number, name, exit code, detail
  local line
  line=$("$PYTHON" -c 'import datetime,json,sys
n,name,code,detail,verify=sys.argv[1:6]
print(json.dumps({"bead":"RC-07","test":"scripts/e2e/rc_07_standing_round.sh","log_profile":"study","step":int(n),
"name":name,"exit":int(code),"ok":code=="0","detail":detail,"verify_only":verify=="1",
"utc":datetime.datetime.now(datetime.UTC).strftime("%Y-%m-%dT%H:%M:%SZ")},sort_keys=True))' "$1" "$2" "$3" "$4" "$VERIFY")
  echo "$line"
  [ "$VERIFY" = 1 ] || echo "$line" >> "$EV/e2e.jsonl"
  [ "$3" = 0 ] || exit "$1"
}
frozen() {  # one digest over every file that must never change
  find "$LEDGER/registrations" "$LEDGER/receipts" "$LEDGER/preregistration" "$LEDGER/tsa" "$LEDGER/question_sets" "$LEDGER/standing" \
    -type f | LC_ALL=C sort | xargs b3sum | b3sum --no-names
}
said() {  # one line of a JSON answer
  "$PYTHON" -c "import json,sys; d=json.load(open(sys.argv[1])); print($2)" "$1" 2>&1 | tail -1
}
BEFORE=$(frozen)

"$PYTHON" scripts/forecast/forl_forecast.py --ledger "$LEDGER" "${BUDGET[@]}" check > "$LOGS/check.json" 2> "$LOGS/check.err"
CODE=$?
[ "$CODE" = 0 ] || tail -c 600 "$LOGS/check.json" >> "$LOGS/check.err"
step 1 chain_and_timestamps "$CODE" "$(tail -c 600 "$LOGS/check.err" | tr '\n' ' ')"

STANDING=(--ledger "$LEDGER" --store "$FORL_FORECAST_INPUTS" "${BUDGET[@]}")
"$PYTHON" scripts/forecast/standing_round.py status "${STANDING[@]}" > "$LOGS/status.json" 2> "$LOGS/status.err"
CODE=$?
if [ ! -e "$LEDGER/standing/proof.json" ]; then
  # Without a stamped rule nothing may be counted: the tool has to refuse, and with this code.
  WHY=$(said "$LOGS/status.json" 'd["code"]')
  [ "$CODE" = 3 ] && [ "$WHY" = 213 ] && CODE=0 || CODE=8
  step 2 no_rule_no_count "$CODE" "refused with ${WHY:-nothing}"
else
  step 2 rule "$CODE" "$(said "$LOGS/status.json" '"proven", d["rule"]["proven_utc"], d["rule"]["blake3"]') $(tail -c 300 "$LOGS/status.err" | tr '\n' ' ')"
  step 3 status 0 "$(said "$LOGS/status.json" 'json.dumps({"counts": d["counts"], "against": d["against"]}, sort_keys=True)')"
fi

"$PYTHON" scripts/forecast/wk0_registrations.py replay --questions "$LEDGER/questions.json" "${STANDING[@]}" > "$LOGS/replay.json" 2> "$LOGS/replay.err"
CODE=$?
step 4 every_round_from_the_archive "$CODE" "$(said "$LOGS/replay.json" 'd["replayed"], "distributions of", d["questions"], "questions"') $(tail -c 300 "$LOGS/replay.err" | tr '\n' ' ')"

AFTER=$(frozen)
CODE=0
[ "$BEFORE" = "$AFTER" ] || CODE=8
step 5 frozen_bytes_unchanged $CODE "$AFTER"

cd scripts/forecast || exit 9
PIDS=()
SUITES=(test_weekly_change test_monthly_change test_rc_07_round test_rc_07_wealth test_wpsr_history_workbook)
for s in "${SUITES[@]}"; do "$PYTHON" "$s.py" > "$LOGS/$s.log" 2>&1 & PIDS+=($!); done
BAD=""
for i in "${!SUITES[@]}"; do wait "${PIDS[$i]}" || BAD="$BAD ${SUITES[$i]}"; done
cd ../.. || exit 9
CODE=0
[ -z "$BAD" ] || CODE=8
step 6 test_suites $CODE "${BAD:-$(cat "$LOGS"/test_*.log | awk '/^Ran /{n+=$2} END{print n" tests pass"}')}"
