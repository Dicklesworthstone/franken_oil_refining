#!/usr/bin/env bash
# BD-014 end to end: the WK0 forecast-ledger skeleton against the two real TSAs (OPEN-RET-04 default: DigiCert and
# FreeTSA, the pair mining's forecasts/fy2026/ used). No mocks.
#
# Steps (bead BD-014, "End-to-end scripts"):
#   1   the declared budget is checked (absent: 919, exit 2); publishing must be authorized (FORL_PUBLISH=1)
#   1a  the WK0 ledger's format (forecasts/wk0/format.json) is declared, if absent, before any registration; the
#       sample ledger (evidence/BD-014/sample_ledger) declares its own format and genesis
#   2   write the sample commitment body in canonical form (no lead, timestamp_policy or receipts); record its
#       domain-separated BLAKE3 id and its SHA-256 (the imprint)
#   3   request a token from TSA 1 (digicert) and TSA 2 (freetsa) and store both, with the chain at issuance
#   4   verify each token against its archived trust anchor and the file digest, with both verifiers (exit 8 on failure)
#   5   commit the body and tokens to the public repository, push, and append the commit-hash index line
#   6   admit: counting rule and envelope; assert counted, TwoIndependentTsa, and the body still hashing to its id
#   7   steps 2-6 again with one token withheld: assert SingleTsaPlusGit and counted = false
#   8   flip one byte in a copy of the first body and verify against it: assert failure with both verifiers
#   9   the chain end to end: the `forecast skeleton receipt verifier` (evidence/BD-014/check_output.json)
#   10  evidence/BD-014/forecast.jsonl; the real tokens and planted variants become tests/fixtures/bd_014/real/
#
# Required environment:
#   FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN   the declared job budget
#   FORL_PUBLISH=1      step 5 commits and pushes to the public repository; without it nothing is done (exit 2)
#   FORL_OPENSSL        optional: the pinned openssl (default `openssl` on PATH; its version is pinned in format.json)
# Exit: 0 pass | 2 refused before work | 3 an admission refusal | 5 input | 8 a verification failure or disagreement.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2
FF=(python3 scripts/forecast/forl_forecast.py)
EV=evidence/BD-014
LED=$EV/sample_ledger
REAL=forecasts/wk0
DRAFT=tests/fixtures/bd_014/sample_draft.json
REMOTE=${FORL_PUBLIC_REMOTE:-origin}
BRANCH=${FORL_PUBLIC_BRANCH:-main}
WORK=tests/.work/bd014-e2e-$(date -u +%Y%m%dT%H%M%SZ)-$$
log() { printf '{"step": "%s", "utc": "%s"%s}\n' "$1" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "${2:+, $2}"; }
die() { log "$1" "\"exit\": $2"; exit "$2"; }

for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  [ -n "${!v:-}" ] || { echo '{"refused": true, "code": 919, "name": "job_budget_undeclared", "missing": "'"$v"'"}'; exit 2; }
done
[ "${FORL_PUBLISH:-}" = "1" ] || {
  echo '{"refused": true, "name": "publish_not_authorized", "hint": "step 5 commits and pushes to the public repository; set FORL_PUBLISH=1"}'; exit 2; }
[ ! -e "$LED/format.json" ] || {
  echo '{"refused": true, "name": "sample_ledger_exists", "hint": "the sample ledger is evidence and is never rewritten"}'; exit 2; }
git diff --cached --quiet || {
  echo '{"refused": true, "name": "index_not_clean", "hint": "the e2e commits only its own paths; commit or unstage other work first"}'; exit 2; }
mkdir -p "$WORK"

publish() {  # publish MESSAGE PATH... -> prints the pushed commit hash
  local msg=$1; shift
  git add -- "$@" || return 1
  git commit -q -m "$msg" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>" -- "$@" || return 1
  git push -q "$REMOTE" "HEAD:$BRANCH" || return 1
  git rev-parse HEAD
}
field() { python3 -c 'import json,sys; print(json.loads(sys.stdin.read().strip().splitlines()[-1])[sys.argv[1]])' "$1"; }

log 1a
if [ ! -e "$REAL/format.json" ]; then
  "${FF[@]}" --ledger "$REAL" init --ledger-name forecasts/wk0 || die 1a $?
fi
"${FF[@]}" --ledger "$LED" init --ledger-name evidence/BD-014/sample_ledger || die 1a $?

log 2
out=$("${FF[@]}" --ledger "$LED" register "$DRAFT") || { echo "$out"; die 2 5; }
echo "$out"
RID1=$(echo "$out" | field id)

log 3
for tsa in digicert freetsa; do
  "${FF[@]}" --ledger "$LED" timestamp "$RID1" --tsa "$tsa" || die 3 $?
done

log 4
"${FF[@]}" --ledger "$LED" verify "$RID1" || die 4 8

log 5
H1=$(publish "BD-014 e2e: sample registration 1 and its DigiCert and FreeTSA tokens" "$LED" "$REAL") || die 5 2
"${FF[@]}" --ledger "$LED" index "$RID1" "$H1" --remote "$REMOTE" --branch "$BRANCH" || die 5 $?

log 6
"${FF[@]}" --ledger "$LED" admit "$RID1" --remote "$REMOTE" --branch "$BRANCH" || die 6 $?
python3 - "$LED" "$RID1" <<'PY' || die 6 8
import json, sys
sys.path.insert(0, "scripts/forecast")
import forl_forecast as fl
L = fl.Ledger(sys.argv[1]); rid = sys.argv[2]
env = json.load(open(L.envelope_path(rid)))
body = open(L.body_path(rid), "rb").read()
ok = env["counted"] is True and env["timestamp_policy"] == "TwoIndependentTsa" and fl.commitment_id(body) == rid \
    and all(r["verified"] and r["agree"] for r in env["receipts"]) and len(env["receipts"]) == 2
print(json.dumps({"assert": "step 6", "ok": ok, "counted": env["counted"], "policy": env["timestamp_policy"],
                  "lead": env["lead"], "proven_commit_time": env["proven_commit_time"]}))
sys.exit(0 if ok else 8)
PY

log 7
out=$("${FF[@]}" --ledger "$LED" register "$DRAFT") || { echo "$out"; die 7 5; }
echo "$out"
RID2=$(echo "$out" | field id)
"${FF[@]}" --ledger "$LED" timestamp "$RID2" --tsa digicert || die 7 $?
"${FF[@]}" --ledger "$LED" verify "$RID2" || die 7 8
H2=$(publish "BD-014 e2e: sample registration 2 with one token withheld" "$LED") || die 7 2
"${FF[@]}" --ledger "$LED" index "$RID2" "$H2" --remote "$REMOTE" --branch "$BRANCH" || die 7 $?
"${FF[@]}" --ledger "$LED" admit "$RID2" --remote "$REMOTE" --branch "$BRANCH" || die 7 $?
python3 - "$LED" "$RID2" <<'PY' || die 7 8
import json, sys
sys.path.insert(0, "scripts/forecast")
import forl_forecast as fl
env = json.load(open(fl.Ledger(sys.argv[1]).envelope_path(sys.argv[2])))
ok = env["timestamp_policy"] == "SingleTsaPlusGit" and env["counted"] is False
print(json.dumps({"assert": "step 7", "ok": ok, "counted": env["counted"], "policy": env["timestamp_policy"]}))
sys.exit(0 if ok else 8)
PY

log 8
python3 - "$LED" "$RID1" "$WORK/flipped.json" <<'PY' || die 8 8
import sys
sys.path.insert(0, "scripts/forecast")
import forl_forecast as fl
b = bytearray(open(fl.Ledger(sys.argv[1]).body_path(sys.argv[2]), "rb").read())
b[len(b) // 2] ^= 0x01
open(sys.argv[3], "wb").write(bytes(b))
PY
"${FF[@]}" --ledger "$LED" verify "$RID1" --data "$WORK/flipped.json" --expect-fail || die 8 8

log 9
"${FF[@]}" --ledger "$LED" check --remote "$REMOTE" --branch "$BRANCH" --output "$EV/check_output.json" >/dev/null
chk=$?
[ "$chk" -eq 0 ] || die 9 "$chk"

log 10
"${FF[@]}" --ledger "$LED" report --output "$EV/forecast.jsonl" || die 10 $?
python3 tests/fixtures/bd_014/make_real_fixture.py "$LED" "$RID1" tests/fixtures/bd_014/real || die 10 $?
log done "\"rid1\": \"$RID1\", \"rid2\": \"$RID2\", \"commit1\": \"$H1\", \"commit2\": \"$H2\""
