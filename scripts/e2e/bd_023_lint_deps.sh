#!/usr/bin/env bash
# BD-023 end to end: `registries/crates.toml` and `xtask lint deps` (L-1, L-2, L-4) on the live workspace and on every
# fixture under tests/fixtures/bd_023/. No mocks: the real xtask binary over a real `cargo metadata` each time.
#
# Steps (bead BD-023, "End-to-end scripts"):
#   1  `xtask lint deps` on the live workspace -> exit 0; edge count and report digest recorded
#   2  every planted fixture (tests/fixtures/bd_023/planted/) -> exit 8, naming its lint id and edge or file
#      (cases.json holds each one's expected findings)
#   3  the registry has 75 rows (the §60.3 crate count) and every workspace member has a row
#   4  `--only L-2` on the live S0 crates -> exit 0; each planted L-2 fixture -> exit 8 naming L-2 and the file and line
#      or the edge
#   5  the declared-deps and dev-edge fixtures: planted -> exit 8 naming the subcase, honest -> exit 0; the registry
#      against the pinned mechanical §60.3 transcription -> no difference; the live report's dev_edges section lists every
#      dev edge of the live workspace (checked against `cargo metadata`)
#   6  a malformed crates.toml -> exit 2, an unreadable one -> exit 5
#   7  the gate-profile JSONL and the live report go to evidence/BD-023/ (or $FORL_BD023_OUT)
#
# Declared budget (§72.2 rule 8): FORL_JOB_CORES (default 2), FORL_JOB_MEM_GB (default 4), FORL_JOB_WALL_MIN (default 20).
# The script runs `cargo build -p xtask` once (offloaded by rch on a dispatcher); everything after that is the built
# binary plus `cargo metadata`, which resolves locally and offline from the committed lock files.
# Exits: 0 pass; otherwise the number of the failed step (1-7), with the step named on stderr.
# No absolute path enters the evidence: fixture copies live in a work directory that is never named in the log.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

BEAD=BD-023
OUT=${FORL_BD023_OUT:-evidence/BD-023}
CORES=${FORL_JOB_CORES:-2}
MEM=${FORL_JOB_MEM_GB:-4}
WALL=${FORL_JOB_WALL_MIN:-20}
FIX=tests/fixtures/bd_023
T0=$(date +%s)
HOST_TRIPLE=$(rustc -vV 2>/dev/null | sed -n 's/^host: //p')
HOST_TRIPLE=${HOST_TRIPLE:-unknown}

utc() { date -u +%Y-%m-%dT%H:%M:%SZ; }
jstr() { printf '%s' "$1" | sed -e 's/\\/\\\\/g' -e 's/"/\\"/g' | tr '\n\t' '  '; }

mkdir -p "$OUT" || exit 7
W=$(mktemp -d "${BUILD_SSD:-${TMPDIR:-/tmp}}/forl-bd023-e2e.XXXXXX") || exit 2
GATE="$W/gate.jsonl"
: > "$GATE"

# gate STEP NAME EXIT DETAIL-JSON: one gate-profile line (§72.3)
gate() {
  printf '{"bead": "%s", "detail": %s, "exit": %s, "gate": {"id": "G-WS-01", "arm": "L-1"}, "host": {"scope": "native", "triple": "%s"}, "log_profile": "gate", "name": "%s", "record_path": "%s", "step": %s, "test": "scripts/e2e/bd_023_lint_deps.sh", "ts_utc": "%s", "verifier": {"id": "xtask lint deps", "trust_root": "registries/crates.toml"}}\n' \
    "$BEAD" "$4" "$3" "$HOST_TRIPLE" "$2" "$OUT/gate.jsonl" "$1" "$(utc)" | tee -a "$GATE" >&2
}
fail() { # fail STEP NAME DETAIL
  gate "$1" "$2" "$1" "{\"error\": \"$(jstr "$3")\"}"
  cp "$GATE" "$OUT/gate-fail-step$1.jsonl" 2>/dev/null
  echo "bd_023_lint_deps: step $1 ($2) failed: $3" >&2
  exit "$1"
}

gate 0 budget 0 "{\"cores\": $CORES, \"mem_gb\": $MEM, \"wall_min\": $WALL}"

# --- build the binary once
if ! cargo build -p xtask --locked -j "$CORES" > "$W/build.log" 2>&1; then
  tail -n 40 "$W/build.log" >&2
  fail 1 build "cargo build -p xtask failed"
fi
TD=$(cargo metadata --format-version 1 --no-deps --locked 2>/dev/null | python3 -I -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')
XTASK=${XTASK:-$TD/debug/xtask}
[ -x "$XTASK" ] || fail 1 build "no xtask binary at the target directory"

b3() { "$XTASK" digest "$1" | cut -d' ' -f1; }

# lint_case DIR REGISTRY ARGS... -> writes $W/case.out, $W/case.err, sets RC
lint_case() {
  local dir=$1 reg=$2; shift 2
  local ws="$W/ws-$(basename "$dir")-$RANDOM"
  cp -R "$FIX/$dir" "$ws"
  "$XTASK" lint deps --root "$ws" --registry "$reg" "$@" > "$W/case.out" 2> "$W/case.err"
  RC=$?
}

# --- step 1: the live workspace
s=$(date +%s)
"$XTASK" lint deps > "$W/live.jsonl" 2> "$W/live.err"
RC=$?
[ "$RC" -eq 0 ] || { cat "$W/live.err" >&2; fail 1 live_graph "the live workspace exits $RC"; }
EDGES=$(grep -c '"kind": *"edge"' "$W/live.jsonl" || true)
DEVS=$(grep -c '"kind": *"dev_edge"' "$W/live.jsonl" || true)
LIVE_D=$(b3 "$W/live.jsonl")
gate 1 live_graph 0 "{\"edges\": $EDGES, \"dev_edges\": $DEVS, \"report_blake3\": \"$LIVE_D\", \"duration_s\": $(( $(date +%s) - s ))}"

# --- steps 2, 4, 5: every fixture case from cases.json
python3 -I - "$FIX/cases.json" > "$W/cases.tsv" <<'PY' || fail 2 cases "cases.json unreadable"
import json, sys
for c in json.load(open(sys.argv[1]))["cases"]:
    want = ";".join(f'{f["lint"]}|{f["subcase"]}|{f["crate"]}|{f.get("edge_to", "")}|{f.get("file", "")}' for f in c["findings"])
    print("\t".join([c["case"], c["kind"], c["dir"], c["registry"] or "-", str(c["exit"]), want]))
PY

check_case() { # check_case STEP CASE KIND DIR REG EXIT WANT
  local step=$1 case=$2 dir=$4 reg=$5 want_exit=$6 want=$7
  if [ "$reg" = "-" ]; then reg=registries/crates.toml; else reg="$FIX/$reg"; fi
  lint_case "$dir" "$reg"
  [ "$RC" -eq "$want_exit" ] || { head -c 2000 "$W/case.err" >&2; fail "$step" "$case" "exit $RC, expected $want_exit"; }
  local f got=""
  IFS=';' read -r -a wants <<< "$want"
  for f in "${wants[@]}"; do
    [ -n "$f" ] || continue
    if ! python3 -I - "$W/case.out" "$f" <<'PY'
import json, sys
lint, sub, crate, edge, path = sys.argv[2].split("|")
for line in open(sys.argv[1]):
    v = json.loads(line)
    if v.get("kind") != "finding":
        continue
    if (v["lint"], v["subcase"], v["crate"]) == (lint, sub, crate) and (not edge or v.get("edge_to") == edge) \
            and (not path or v.get("file") == path):
        sys.exit(0)
sys.exit(1)
PY
    then fail "$step" "$case" "expected finding $f not reported"; fi
    got="$got\"$(jstr "$f")\", "
  done
  if [ "$want_exit" -eq 0 ] && grep -q '"kind": *"finding"' "$W/case.out"; then
    fail "$step" "$case" "an honest control produced a finding"
  fi
  gate "$step" "$case" "$RC" "{\"fixture\": \"$dir\", \"verdict\": \"$( [ "$want_exit" -eq 0 ] && echo pass || echo fail-as-planted)\", \"findings\": [${got%, }], \"report_blake3\": \"$(b3 "$W/case.out")\"}"
}

step_of() { # which e2e step a case belongs to
  case "$1" in
    l2_*|source_only_*|s0_honest|codec_impl_honest) echo 4 ;;
    edge_not_in_crate_table*|surface_to_gym*|dev_edge*|late_edge*) echo 5 ;;
    *) echo 2 ;;
  esac
}

# step 3 runs before the fixture sweep only in numbering; its checks are independent
s=$(date +%s)
ROWS=$(grep -c '^\[\[crate\]\]' registries/crates.toml)
[ "$ROWS" -eq 75 ] || fail 3 row_count "registry has $ROWS rows, §60.3 has 75"
MISSING=$(cargo metadata --format-version 1 --no-deps --locked 2>/dev/null | python3 -I -c '
import json, re, sys
names = {p["name"] for p in json.load(sys.stdin)["packages"]}
rows = set(re.findall(r"^\[\[crate\]\]\nname = \"([^\"]+)\"", open("registries/crates.toml").read(), re.M))
print(" ".join(sorted(names - rows)))')
[ -z "$MISSING" ] || fail 3 members_have_rows "workspace members with no row: $MISSING"
gate 3 registry_rows 0 "{\"rows\": $ROWS, \"members_without_row\": [], \"duration_s\": $(( $(date +%s) - s ))}"

# step 4a: --only L-2 on the live S0 crates
for c in forl-types forl-registry; do
  "$XTASK" lint deps --only L-2 --crate "$c" > "$W/s0.out" 2> "$W/s0.err"
  RC=$?
  [ "$RC" -eq 0 ] || fail 4 "live_l2_$c" "exit $RC"
  gate 4 "live_l2_$c" 0 "{\"crate\": \"$c\", \"report_blake3\": \"$(b3 "$W/s0.out")\"}"
done

N_PLANTED=0
N_HONEST=0
while IFS=$'\t' read -r case kind dir reg exit_code want; do
  st=$(step_of "$case")
  check_case "$st" "$case" "$kind" "$dir" "$reg" "$exit_code" "$want"
  if [ "$kind" = planted ]; then N_PLANTED=$((N_PLANTED + 1)); else N_HONEST=$((N_HONEST + 1)); fi
done < "$W/cases.tsv"
PLANTED_DIRS=$(find "$FIX/planted" -mindepth 1 -maxdepth 1 -type d | wc -l | tr -d ' ')
[ "$PLANTED_DIRS" -eq "$N_PLANTED" ] || fail 2 planted_coverage "$PLANTED_DIRS planted dirs, $N_PLANTED in cases.json"
gate 2 planted_sweep 0 "{\"planted\": $N_PLANTED, \"honest\": $N_HONEST}"

# step 5b: transcription and the live dev_edges section
"$XTASK" lint deps-transcription > "$W/trans.out" 2> "$W/trans.err" || { cat "$W/trans.err" >&2; fail 5 transcription "the registry differs from §60.3"; }
WANT_DEV=$(cargo metadata --format-version 1 --no-deps --locked 2>/dev/null | python3 -I -c '
import json, sys
m = json.load(sys.stdin)
ws = {p["name"] for p in m["packages"]}
print(len({(p["name"], d["name"]) for p in m["packages"] for d in p["dependencies"] if d["kind"] == "dev" and d["name"] in ws}))')
[ "$DEVS" -eq "$WANT_DEV" ] || fail 5 live_dev_edges "report lists $DEVS dev edges, cargo metadata has $WANT_DEV"
gate 5 transcription_and_dev_edges 0 "{\"transcription\": \"no difference\", \"live_dev_edges\": $DEVS}"

# --- step 6: malformed and unreadable registries
printf '[[crate]\nname=\n' > "$W/bad.toml"
"$XTASK" lint deps --registry "$W/bad.toml" > /dev/null 2> "$W/bad.err"
RC=$?
[ "$RC" -eq 2 ] || fail 6 malformed "a malformed crates.toml exits $RC, expected 2"
"$XTASK" lint deps --registry "$W/absent.toml" > /dev/null 2> "$W/absent.err"
RC2=$?
[ "$RC2" -eq 5 ] || fail 6 unreadable "an unreadable crates.toml exits $RC2, expected 5"
grep -q FORL-REF "$W/bad.err" "$W/absent.err" && fail 6 no_forl_ref "a FORL-REF code was printed"
gate 6 exits 0 "{\"malformed\": $RC, \"unreadable\": $RC2}"

# --- step 7: evidence
cp "$W/live.jsonl" "$OUT/live-report.jsonl" || fail 7 evidence "copy live report"
gate 7 evidence 0 "{\"live_report\": \"$OUT/live-report.jsonl\", \"live_report_blake3\": \"$LIVE_D\", \"wall_s\": $(( $(date +%s) - T0 ))}"
cp "$GATE" "$OUT/gate.jsonl" || exit 7
if grep -qE '/Users/|/Volumes/|/data/tmp|/home/' "$OUT/gate.jsonl" "$OUT/live-report.jsonl"; then
  fail 7 evidence "an absolute path entered the evidence"
fi
echo "bd_023_lint_deps: pass; gate log $OUT/gate.jsonl ($(b3 "$OUT/gate.jsonl")); live report $LIVE_D" >&2
exit 0
