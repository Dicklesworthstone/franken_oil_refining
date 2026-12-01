#!/usr/bin/env bash
# BD-032 end to end: forl-registry's bytes-in parsers, the compiled Day-1 owner-ruling lint, phase hydration, the 902
# payload and the fuzz count. No mocks: the real registry files, BD-001's fixtures and the real xtask and test binaries.
#
# Steps (bead BD-032, "End-to-end scripts"):
#   0  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN); absent -> exit 2
#   1  build xtask; run `cargo test -p xtask --test bd_032` with FORL_BD032_OUT, keeping its output
#   2  the S1/V side loads every registry's bytes and passes them to the parser (`xtask lint registries`): every
#      installed registry loads, with its row count and input digest
#   3  the fuzz harness: every registry got >= 10^4 inputs with zero panics (fuzz.jsonl, counts by lint id)
#   4  the Day-1 replay: the compiled lint reproduced the standalone checker on every recorded fixture; through the CI
#      entry, the honest registry is accepted and BD-001's planted Ruled row is refused with the rule and detail
#      evidence/BD-001/checker.jsonl recorded
#   5  a not-installed registry (tenants, M2-PILOT, at WK0) is NotInstalled, never rows
#   6  `xtask lint deps` (BD-023, the L-2 owner) exits 0; `cargo tree -p forl-registry` has no forl-market and no crate
#      above S0
#   7  one check, two entry points: each planted 902 fixture gets the same lint id from `xtask lint registries` as from
#      the typed parse in the test (load_902.jsonl)
#   8  evidence to evidence/BD-032/ (or $FORL_BD032_OUT_DIR): the test's JSONL records, the registry report, e2e.jsonl
#
# The Day-1 replay reads the plan, the bead map and the plan files OPEN-SEC-02's evidence links name, all in planning/.
# rch workers do not get planning/ (.rchignore drops every directory of that name): copy those files into a directory
# that stands in for it, at the same paths below planning/ (gitignored .forl-rch-inputs/bd032-planning), and set
# FORL_BD032_INPUTS. Exits: 0 pass; 2 no budget; otherwise the number of the failed step (a failed assertion in a
# check step is that step's number; 8 also covers the evidence write).
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

BEAD=BD-032
OUT=${FORL_BD032_OUT_DIR:-evidence/BD-032}
# The stand-in for planning/, absolute (the test binary runs in crates/forl-registry, not here).
INPUTS=$(cd "${FORL_BD032_INPUTS:-planning}" && pwd) || exit 2
HOST_TRIPLE=$(rustc -vV 2>/dev/null | sed -n 's/^host: //p')
HOST_TRIPLE=${HOST_TRIPLE:-unknown}

utc() { date -u +%Y-%m-%dT%H:%M:%SZ; }
jstr() { printf '%s' "$1" | sed -e 's/\\/\\\\/g' -e 's/"/\\"/g' | tr '\n\t' '  '; }

# --- step 0: the declared budget (§72.2 rule 8)
if [ -z "${FORL_JOB_CORES:-}" ] || [ -z "${FORL_JOB_MEM_GB:-}" ] || [ -z "${FORL_JOB_WALL_MIN:-}" ]; then
  echo "bd_032_registry: 919 job_budget_undeclared: set FORL_JOB_CORES, FORL_JOB_MEM_GB and FORL_JOB_WALL_MIN" >&2
  exit 2
fi
CORES=$FORL_JOB_CORES

mkdir -p "$OUT" || exit 8
W=$(mktemp -d "${BUILD_SSD:-${TMPDIR:-/tmp}}/forl-bd032-e2e.XXXXXX") || exit 2
GATE="$W/gate.jsonl"
: > "$GATE"
T0=$(date +%s)

# log STEP NAME EXIT DETAIL-JSON: one e2e-profile line (§72.3).
log() {
  printf '{"bead": "%s", "detail": %s, "duration_s": %s, "exit": %s, "host": {"scope": "native", "triple": "%s"}, "log_profile": "e2e", "name": "%s", "step": %s, "test": "scripts/e2e/bd_032_registry.sh", "ts_utc": "%s"}\n' \
    "$BEAD" "$4" "$(($(date +%s) - T0))" "$3" "$HOST_TRIPLE" "$2" "$1" "$(utc)" | tee -a "$GATE" >&2
}
fail() { # fail STEP NAME DETAIL
  log "$1" "$2" "$1" "{\"error\": \"$(jstr "$3")\"}"
  cp "$GATE" "$OUT/gate-fail-step$1.jsonl" 2>/dev/null
  echo "bd_032_registry: step $1 ($2) failed: $3" >&2
  exit "$1"
}
log 0 budget 0 "{\"cores\": $FORL_JOB_CORES, \"mem_gb\": $FORL_JOB_MEM_GB, \"wall_min\": $FORL_JOB_WALL_MIN}"

# --- step 1: build xtask; run the BD-032 test binary, which writes its JSONL records into $W/test
if ! cargo build -p xtask --locked -j "$CORES" > "$W/build.log" 2>&1; then
  tail -n 40 "$W/build.log" >&2
  fail 1 build "cargo build -p xtask failed"
fi
TD=$(cargo metadata --format-version 1 --no-deps --locked 2>/dev/null | python3 -I -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')
XTASK="$TD/debug/xtask"
[ -x "$XTASK" ] || fail 1 build "no xtask binary at the target directory"
b3() { "$XTASK" digest "$1" | cut -d' ' -f1; }
mkdir -p "$W/test"
{ echo "# command: cargo test -p xtask --test bd_032"
  # The inputs directory as given, relative to the repository: on an rch worker `pwd` reports the dispatcher's path.
  echo "# flags: --locked -j $CORES ($HOST_TRIPLE); FORL_BD032_INPUTS=${FORL_BD032_INPUTS:-planning}"
  FORL_BD032_OUT="$W/test" FORL_BD032_INPUTS="$INPUTS" cargo test -p xtask --test bd_032 --locked -j "$CORES" 2>&1
} > "$W/test_output.txt"
rc=$?
grep -E "^test result" "$W/test_output.txt" >&2
[ "$rc" -eq 0 ] || { grep -E "panicked|FAILED" "$W/test_output.txt" | head -20 >&2; fail 1 test "cargo test -p xtask --test bd_032 exited $rc"; }
log 1 build_and_test 0 "{\"test_output_blake3\": \"$(b3 "$W/test_output.txt")\"}"

# --- step 2: load every registry through the CI entry (S1/V side: this script reads the files)
"$XTASK" lint registries --inputs "$INPUTS" > "$W/registries.jsonl" 2> "$W/registries.err"
rc=$?
[ "$rc" -eq 0 ] || { cat "$W/registries.err" >&2; fail 2 load "xtask lint registries exited $rc"; }
detail=$(python3 -I - "$W/registries.jsonl" <<'PY'
import json, sys
recs = [json.loads(l) for l in open(sys.argv[1])]
regs = {r["registry"]: r for r in recs if r["kind"] == "registry"}
loaded = {n: r for n, r in regs.items() if r["verdict"] == "loaded"}
assert len(loaded) >= 11, sorted(regs)
assert all(r["rows"] > 0 for r in loaded.values())
assert regs["owner_rulings"]["rows"] == 27, regs["owner_rulings"]
assert regs["tenants"]["verdict"] == "not_installed", regs["tenants"]
day1 = [r for r in recs if r["kind"] == "day1"]
assert len(day1) == 1 and day1[0]["exit"] == 0 and day1[0]["verdict"] == "accepted", day1
print(json.dumps({"loaded": {n: {"rows": r["rows"], "blake3": r["blake3"]} for n, r in sorted(loaded.items())},
                  "day1_honest_exit": day1[0]["exit"]}, sort_keys=True))
PY
) || fail 2 load "the registry report is not as expected"
log 2 load 0 "$detail"

# --- step 3: the fuzz count
detail=$(python3 -I - "$W/test/fuzz.jsonl" "$TD/.." <<'PY'
import json, sys
recs = [json.loads(l) for l in open(sys.argv[1])]
assert len(recs) >= 12, len(recs)
for r in recs:
    assert r["inputs"] >= 10_000 and r["panics"] == 0, r
print(json.dumps({"registries": len(recs), "inputs_each": min(r["inputs"] for r in recs),
                  "panics": sum(r["panics"] for r in recs)}))
PY
) || fail 3 fuzz "a registry has fewer than 10^4 inputs or a panic"
log 3 fuzz 0 "$detail"

# --- step 4: the Day-1 replay (the test's records) and the CI entry on BD-001's planted fixture
python3 -I - "$W/test/day1_replay.jsonl" <<'PY' || fail 4 day1 "the compiled lint and the standalone checker differ"
import json, sys
recs = [json.loads(l) for l in open(sys.argv[1])]
assert len(recs) >= 8 and all(r["matches_standalone"] for r in recs), recs
PY
"$XTASK" lint registries --inputs "$INPUTS" --file owner_rulings=tests/fixtures/bd_001/planted_ruled_without_adr.toml \
  > "$W/planted_adr.jsonl" 2> "$W/planted_adr.err"
rc=$?
[ "$rc" -eq 8 ] || fail 4 day1 "the planted Ruled row: xtask exited $rc, expected 8"
detail=$(python3 -I - "$W/planted_adr.jsonl" evidence/BD-001/checker.jsonl <<'PY'
import json, sys
day1 = [json.loads(l) for l in open(sys.argv[1]) if json.loads(l)["kind"] == "day1"][0]
recorded = [json.loads(l) for l in open(sys.argv[2])]
want = [r for r in recorded if r.get("registry") == "tests/fixtures/bd_001/planted_ruled_without_adr.toml"][0]
assert day1["exit"] == want["exit"] == 3, (day1["exit"], want["exit"])
assert day1["rejections"] == want["rejections"], (day1["rejections"], want["rejections"])
print(json.dumps({"fixture": "tests/fixtures/bd_001/planted_ruled_without_adr.toml", "exit": day1["exit"],
                  "rules": [r["rule"] for r in day1["rejections"]], "equals_evidence_bd001": True}))
PY
) || fail 4 day1 "the CI entry's verdict differs from evidence/BD-001/checker.jsonl"
log 4 day1 0 "$detail"

# --- step 5: a registry whose phase is not installed
"$XTASK" lint registries --installed WK0 --file tenants=tests/fixtures/bd_032/tenants_honest.toml > "$W/tenants.jsonl" 2>&1
rc=$?
grep -q '"verdict":"not_installed"' "$W/tenants.jsonl" && [ "$rc" -eq 0 ] || fail 5 hydration "tenants at WK0 is not NotInstalled (exit $rc)"
grep -q '"result":"rows"' "$W/test/hydration.jsonl" && grep -q '"result":"NotInstalled"' "$W/test/hydration.jsonl" \
  || fail 5 hydration "the hydration records are incomplete"
log 5 hydration 0 "{\"registry\": \"tenants\", \"phase\": \"M2-PILOT\", \"installed\": \"WK0\", \"result\": \"NotInstalled\"}"

# --- step 6: L-2 and the dependency tree
"$XTASK" lint deps > "$W/lint_deps.jsonl" 2> "$W/lint_deps.err"
rc=$?
[ "$rc" -eq 0 ] || { tail -n 20 "$W/lint_deps.err" >&2; fail 6 l2 "xtask lint deps exited $rc"; }
cargo tree -p forl-registry -e normal --prefix none --offline > "$W/tree.txt" 2>&1 || fail 6 tree "cargo tree failed"
! grep -q '^forl-market ' "$W/tree.txt" || fail 6 tree "forl-registry reaches forl-market"
grep -q '"forl_market":false' "$W/test/dependency_tree.jsonl" || fail 6 tree "the test's dependency-tree record is missing"
log 6 l2_and_tree 0 "{\"lint_deps_blake3\": \"$(b3 "$W/lint_deps.jsonl")\", \"tree_blake3\": \"$(b3 "$W/tree.txt")\", \"packages\": $(cut -d' ' -f1 "$W/tree.txt" | sort -u | wc -l | tr -d ' ')}"

# --- step 7: one check, two entry points
python3 -I - "$W/test/load_902.jsonl" > "$W/cases.tsv" <<'PY' || fail 7 entries "load_902.jsonl is unreadable"
import json, sys
for l in open(sys.argv[1]):
    r = json.loads(l)
    print(f'{r["registry"]}\t{r["fixture"]}\t{r["lint_id"]}\t{r["row"]}')
PY
N=0
while IFS=$'\t' read -r reg fix lint row; do
  "$XTASK" lint registries --installed M3 --file "$reg=$fix" > "$W/case.jsonl" 2> /dev/null
  rc=$?
  [ "$rc" -eq 8 ] || fail 7 "$reg" "$fix: xtask exited $rc, expected 8"
  python3 -I - "$W/case.jsonl" "$lint" "$row" <<'PY' || fail 7 "$reg" "$fix: the CI entry names a different lint id or row"
import json, sys
r = [json.loads(l) for l in open(sys.argv[1]) if json.loads(l)["kind"] == "registry"][0]
assert r["verdict"] == "rejected" and r["lint_id"] == sys.argv[2] and r["row"] == sys.argv[3], r
assert r["refusal"]["code"] == 902 and r["refusal"]["subcase"] == "registry_load_rejected" and r["refusal"]["exit"] == 5, r
PY
  N=$((N + 1))
done < "$W/cases.tsv"
[ "$N" -ge 3 ] || fail 7 entries "only $N planted 902 cases"
log 7 two_entry_points 0 "{\"cases\": $N}"

# --- step 8: evidence
for f in honest_parse fuzz day1_replay hydration load_902 dependency_tree; do
  cp "$W/test/$f.jsonl" "$OUT/$f.jsonl" || fail 8 evidence "cannot copy $f.jsonl"
done
cp "$W/registries.jsonl" "$OUT/registries.jsonl" && cp "$W/test_output.txt" "$OUT/test_output.txt" \
  || fail 8 evidence "cannot write the evidence"
digests=""
for f in "$OUT"/honest_parse.jsonl "$OUT"/fuzz.jsonl "$OUT"/day1_replay.jsonl "$OUT"/hydration.jsonl "$OUT"/load_902.jsonl \
         "$OUT"/dependency_tree.jsonl "$OUT"/registries.jsonl "$OUT"/test_output.txt; do
  digests="$digests\"$(basename "$f")\": \"$(b3 "$f")\", "
done
log 8 evidence 0 "{${digests%, }}"
cp "$GATE" "$OUT/e2e.jsonl" || exit 8
echo "bd_032_registry: pass (evidence in $OUT)" >&2
exit 0
