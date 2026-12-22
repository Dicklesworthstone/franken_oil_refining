#!/usr/bin/env bash
# RC-05 end to end: capture and verify the releases that resolve forecast round 1.
#
#   rc_05_round1_capture.sh [--verify-only]
#
# FORL_FORECAST_INPUTS names the operator's content-addressed store (outside git).
#   1  (not with --verify-only) capture what the publishers serve now: the CER crude-run file and the current WPSR edition
#   2  every stored round-1 release is re-hashed and re-read; nothing due may be missing
#   3  the watchdog reports the scheduled WPSR weeks as arrived
#   4  the capture test suites, side by side
# --verify-only makes no request and leaves the ledger, the store and evidence/ unchanged.
# Exit: 0 all pass | the failing step's number. One JSON line per step on stdout; a capturing run also appends them to
# evidence/RC-05/e2e.jsonl.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 9
: "${FORL_FORECAST_INPUTS:?set it to the forecast input store}"
VERIFY=0
[ "${1:-}" = "--verify-only" ] && VERIFY=1
LEDGER=forecasts/wk0 EV=evidence/RC-05 BUDGET=(--cores 1 --mem-gb 1 --wall-min 5)
export PYTHONDONTWRITEBYTECODE=1
LOGS=$(mktemp -d) || exit 9
OUT=$EV
[ "$VERIFY" = 0 ] || OUT=$LOGS
step() {  # number, name, exit code, detail
  local line
  line=$(python3 -c 'import datetime,json,sys
n,name,code,detail,verify=sys.argv[1:6]
print(json.dumps({"bead":"RC-05","test":"scripts/e2e/rc_05_round1_capture.sh","log_profile":"ingest","step":int(n),
"name":name,"exit":int(code),"ok":code=="0","detail":detail,"verify_only":verify=="1",
"utc":datetime.datetime.now(datetime.UTC).strftime("%Y-%m-%dT%H:%M:%SZ")},sort_keys=True))' "$1" "$2" "$3" "$4" "$VERIFY")
  echo "$line"
  [ "$VERIFY" = 1 ] || echo "$line" >> "$EV/e2e.jsonl"
  [ "$3" = 0 ] || exit "$1"
}

if [ "$VERIFY" = 0 ]; then
  python3 -c 'import os, sys
sys.path.insert(0, "scripts/forecast")
import cer_runs
r = cer_runs.fetch_input("forecasts/wk0", os.environ["FORL_FORECAST_INPUTS"])
print(r["blake3"], r["utc"])' > "$LOGS/cer_fetch.txt" 2>&1
  step 1 cer_capture $? "$(tail -1 "$LOGS/cer_fetch.txt" | cut -c1-200)"
  python3 scripts/forecast/wpsr_release_host.py fetch --ledger "$LEDGER" --store "$FORL_FORECAST_INPUTS" "${BUDGET[@]}" \
    > "$LOGS/wpsr_fetch.txt" 2>&1
  CODE=$?
  step 1 wpsr_capture $CODE "$(tail -1 "$LEDGER/wpsr_releases.jsonl" | cut -c1-300)"
fi

python3 scripts/forecast/round1_captures.py --ledger "$LEDGER" --store "$FORL_FORECAST_INPUTS" \
  --questions "$LEDGER/questions.json" --output "$OUT/captures.json" > "$LOGS/captures.txt" 2>&1
step 2 round1_captures $? "$(tail -1 "$LOGS/captures.txt" | cut -c1-200)"

python3 scripts/forecast/wpsr_watchdog.py --schedule "$EV/watch_schedule.json" --ledger "$LEDGER" \
  --store "$FORL_FORECAST_INPUTS" --questions "$LEDGER/questions.json" --as-of "$(date -u +%Y-%m-%dT%H:%M:%SZ)" \
  --mode RecordedBySystem "${BUDGET[@]}" > "$OUT/watchdog.json" 2>&1
CODE=$?
DETAIL=$(python3 -c 'import json, sys
d = json.load(open(sys.argv[1]))
if d.get("refused"):
    sys.exit(json.dumps(d))
rows = [(r["target_week"], t["table"], t["status"]) for r in d["releases"] for t in r["tables"]]
print("; ".join(f"{w} table {t} {s}" for w, t, s in rows))
sys.exit(any(s in ("Overdue", "AvailabilityUncertain") for _, _, s in rows))' "$OUT/watchdog.json" 2>&1) || CODE=8
step 3 watchdog "$CODE" "$DETAIL"

cd scripts/forecast || exit 9
PIDS=()
SUITES=(test_round1_captures test_wpsr_release_host test_wpsr_backfill test_wpsr_watchdog test_cer_runs)
for s in "${SUITES[@]}"; do python3 "$s.py" > "$LOGS/$s.log" 2>&1 & PIDS+=($!); done
BAD=""
for i in "${!SUITES[@]}"; do wait "${PIDS[$i]}" || BAD="$BAD ${SUITES[$i]}"; done
cd ../.. || exit 9
CODE=0
[ -z "$BAD" ] || CODE=8
step 4 test_suites $CODE "${BAD:-$(cat "$LOGS"/test_*.log | awk '/^Ran /{n+=$2} END{print n" tests pass"}')}"
