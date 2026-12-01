#!/usr/bin/env bash
# BD-025 end to end: `xtask check-deps` (L-5 bans, L-10 one package id, FE-17 allow-list) on the live workspace and on
# every fixture under tests/fixtures/bd_025/. No mocks: the real xtask binary over a real `cargo metadata` each time.
#
# Steps (bead BD-025, "End-to-end scripts"):
#   1  build xtask once
#   2  `xtask check-deps` on the live workspace -> exit 0, zero findings; report and closure-summary digests recorded
#   3  every planted fixture (tests/fixtures/bd_025/planted/) -> its expected exit, and for exit 8 exactly its expected
#      (rule id, crate) findings (cases.json)
#   4  every honest fixture (allow-listed pin, allow-listed transitive chrono, separate island, dev-only, ...) -> exit 0
#   5  exits: a malformed deny.toml -> 2; an unreadable Cargo.lock -> 5; a missing allow-list -> 5; no output anywhere
#      carries a FORL-REF code
#   6  the gate-profile JSONL and the live report go to evidence/BD-025/ (or $FORL_BD025_OUT)
#
# Declared budget (§72.2 rule 8): FORL_JOB_CORES (default 2), FORL_JOB_MEM_GB (default 4), FORL_JOB_WALL_MIN (default 20).
# The script runs `cargo build -p xtask` once (offloaded by rch on a dispatcher); everything after that is the built
# binary plus `cargo metadata`, which resolves from the committed lock file (live) or offline (fixtures).
# Exits: 0 pass; otherwise the number of the failed step (1-6), with the step named on stderr.
# No absolute path enters the evidence: fixture copies live in a work directory that is never named in the log.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

BEAD=BD-025
OUT=${FORL_BD025_OUT:-evidence/BD-025}
CORES=${FORL_JOB_CORES:-2}
MEM=${FORL_JOB_MEM_GB:-4}
WALL=${FORL_JOB_WALL_MIN:-20}
FIX=tests/fixtures/bd_025
HOST_TRIPLE=$(rustc -vV 2>/dev/null | sed -n 's/^host: //p')
HOST_TRIPLE=${HOST_TRIPLE:-unknown}

utc() { date -u +%Y-%m-%dT%H:%M:%SZ; }
jstr() { printf '%s' "$1" | sed -e 's/\\/\\\\/g' -e 's/"/\\"/g' | tr '\n\t' '  '; }

mkdir -p "$OUT" || exit 6
W=$(mktemp -d "${BUILD_SSD:-${TMPDIR:-/tmp}}/forl-bd025-e2e.XXXXXX") || exit 2
GATE="$W/gate.jsonl"
: > "$GATE"

# gate STEP NAME EXIT DETAIL-JSON: one gate-profile line (§72.3). The arms this check feeds: the one-id input of
# INT-AS-001 / G-SUB-RESOLVE (BD-039, BD-281) and INV-WAR-5 (BD-080, BD-084).
gate() {
  printf '{"bead": "%s", "detail": %s, "exit": %s, "gate": {"id": "G-WS-01", "arms": ["L-5", "L-10", "FE-17", "INV-WAR-5", "INT-AS-001 one-id input"]}, "host": {"scope": "native", "triple": "%s"}, "log_profile": "gate", "name": "%s", "record_path": "%s", "step": %s, "test": "scripts/e2e/bd_025_check_deps.sh", "ts_utc": "%s", "verifier": {"id": "xtask check-deps", "trust_root": "deny.toml, registries/deps_allowlist.toml, registries/crates.toml"}}\n' \
    "$BEAD" "$4" "$3" "$HOST_TRIPLE" "$2" "$OUT/gate.jsonl" "$1" "$(utc)" | tee -a "$GATE" >&2
}
fail() { # fail STEP NAME DETAIL
  gate "$1" "$2" "$1" "{\"error\": \"$(jstr "$3")\"}"
  cp "$GATE" "$OUT/gate-fail-step$1.jsonl" 2>/dev/null
  echo "bd_025_check_deps: step $1 ($2) failed: $3" >&2
  exit "$1"
}

gate 0 budget 0 "{\"cores\": $CORES, \"mem_gb\": $MEM, \"wall_min\": $WALL}"

# --- step 1: build the binary once
if ! cargo build -p xtask --locked -j "$CORES" > "$W/build.log" 2>&1; then
  tail -n 40 "$W/build.log" >&2
  fail 1 build "cargo build -p xtask failed"
fi
TD=$(cargo metadata --format-version 1 --no-deps --locked 2>/dev/null | python3 -I -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')
XTASK=${XTASK:-$TD/debug/xtask}
[ -x "$XTASK" ] || fail 1 build "no xtask binary at the target directory"
b3() { "$XTASK" digest "$1" | cut -d' ' -f1; }
gate 1 build 0 "{}"

no_forl_ref() { ! grep -q 'FORL-REF' "$@"; }

# --- step 2: the live workspace
s=$(date +%s)
"$XTASK" check-deps > "$W/live.jsonl" 2> "$W/live.err"
RC=$?
[ "$RC" -eq 0 ] || { cat "$W/live.err" >&2; fail 2 live "the live workspace exits $RC"; }
FINDINGS=$(grep -c '"kind": *"finding"' "$W/live.jsonl" || true)
[ "$FINDINGS" -eq 0 ] || fail 2 live "the live workspace has $FINDINGS findings"
no_forl_ref "$W/live.jsonl" "$W/live.err" || fail 2 live "FORL-REF in the live output"
grep '"kind": *"summary"' "$W/live.jsonl" > "$W/live_summary.json" || fail 2 live "no summary line"
LIVE_D=$(b3 "$W/live.jsonl")
SUM_D=$(b3 "$W/live_summary.json")
gate 2 live 0 "{\"findings\": 0, \"report_blake3\": \"$LIVE_D\", \"summary_blake3\": \"$SUM_D\", \"duration_s\": $(( $(date +%s) - s ))}"

# --- steps 3 and 4: every fixture case from cases.json
python3 -I - "$FIX/cases.json" > "$W/cases.tsv" <<'PY' || fail 3 cases "cases.json unreadable"
import json, sys
for c in json.load(open(sys.argv[1]))["cases"]:
    want = ";".join(f'{f["rule"]}|{f["crate"]}' for f in c["findings"])
    print("\t".join([c["case"], c["kind"], c["dir"], str(c["exit"]), want]))
PY

# check_case STEP CASE DIR EXIT WANT
check_case() {
  local step=$1 case=$2 dir=$3 want_exit=$4 want=$5
  local ws="$W/ws-$case"
  cp -R "$FIX/$dir" "$ws" || fail "$step" "$case" "cannot copy the fixture"
  "$XTASK" check-deps --root "$ws" --registry registries/crates.toml --policy deny.toml \
    --allowlist "$ws/deps_allowlist.toml" > "$W/case.out" 2> "$W/case.err"
  local rc=$?
  [ "$rc" -eq "$want_exit" ] || { head -c 2000 "$W/case.err" >&2; fail "$step" "$case" "exit $rc, expected $want_exit"; }
  no_forl_ref "$W/case.out" "$W/case.err" || fail "$step" "$case" "FORL-REF in the output"
  python3 -I - "$W/case.out" "$want" <<'PY' || fail "$step" "$case" "findings differ from cases.json"
import json, sys
got = {(v["rule"], v["crate"]) for v in map(json.loads, open(sys.argv[1])) if v.get("kind") == "finding"}
want = {tuple(x.split("|")) for x in sys.argv[2].split(";") if x}
if got != want:
    print(f"got {sorted(got)}, want {sorted(want)}", file=sys.stderr)
    sys.exit(1)
PY
  local detail
  detail=$(python3 -I -c 'import json,sys; print(json.dumps({"case": sys.argv[1], "verdict": "fail" if int(sys.argv[2]) else "pass", "exit": int(sys.argv[2]), "findings": [dict(zip(("rule","crate"), x.split("|"))) for x in sys.argv[3].split(";") if x]}))' "$case" "$rc" "$want")
  gate "$step" "$case" 0 "$detail"
}

PLANTED=0
HONEST=0
while IFS=$'\t' read -r case kind dir want_exit want; do
  if [ "$kind" = planted ]; then
    check_case 3 "$case" "$dir" "$want_exit" "$want"; PLANTED=$((PLANTED + 1))
  else
    [ "$want_exit" -eq 0 ] || fail 4 "$case" "an honest case must expect exit 0"
    check_case 4 "$case" "$dir" "$want_exit" "$want"; HONEST=$((HONEST + 1))
  fi
done < "$W/cases.tsv"
[ "$PLANTED" -ge 30 ] || fail 3 planted "only $PLANTED planted cases"
[ "$HONEST" -ge 8 ] || fail 4 honest "only $HONEST honest cases"

# --- step 5: exits for malformed and unreadable input
ws="$W/ws-exit-codes"
cp -R "$FIX/honest/honest_basic" "$ws" || fail 5 exits "cannot copy the fixture"
python3 -I - deny.toml "$W/deny-malformed.toml" <<'PY' || fail 5 exits "cannot write the malformed policy"
import sys
text = open(sys.argv[1], encoding="utf-8").read()
bad = text.replace('why = "L-5: async web stacks are banned"\n', "", 1)
assert bad != text
open(sys.argv[2], "w", encoding="utf-8").write(bad)
PY
"$XTASK" check-deps --root "$ws" --policy "$W/deny-malformed.toml" --registry registries/crates.toml \
  --allowlist "$ws/deps_allowlist.toml" > "$W/e.out" 2> "$W/e.err"
RC_POLICY=$?
"$XTASK" check-deps --root "$ws" --policy deny.toml --registry registries/crates.toml \
  --allowlist "$W/no-such-allowlist.toml" > "$W/e2.out" 2> "$W/e2.err"
RC_ALLOW=$?
mkdir "$ws/Cargo.lock" || fail 5 exits "cannot plant the unreadable lockfile"
"$XTASK" check-deps --root "$ws" --policy deny.toml --registry registries/crates.toml \
  --allowlist "$ws/deps_allowlist.toml" > "$W/e3.out" 2> "$W/e3.err"
RC_LOCK=$?
no_forl_ref "$W"/e*.out "$W"/e*.err || fail 5 exits "FORL-REF in a refusal"
[ "$RC_POLICY" -eq 2 ] && [ "$RC_ALLOW" -eq 5 ] && [ "$RC_LOCK" -eq 5 ] \
  || fail 5 exits "malformed policy $RC_POLICY (want 2), missing allow-list $RC_ALLOW (want 5), unreadable lock $RC_LOCK (want 5)"
gate 5 exits 0 "{\"malformed_policy\": $RC_POLICY, \"missing_allowlist\": $RC_ALLOW, \"unreadable_lockfile\": $RC_LOCK}"

# --- step 6: evidence
cp "$W/live.jsonl" "$OUT/live_report.jsonl" || fail 6 evidence "cannot write the live report"
gate 6 evidence 0 "{\"planted\": $PLANTED, \"honest\": $HONEST, \"live_report\": \"$OUT/live_report.jsonl\", \"live_report_blake3\": \"$LIVE_D\"}"
cp "$GATE" "$OUT/gate.jsonl" || exit 6
echo "bd_025_check_deps: pass ($PLANTED planted, $HONEST honest; live report blake3:$LIVE_D)" >&2
exit 0
