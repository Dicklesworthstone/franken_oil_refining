#!/usr/bin/env bash
# BD-024 end to end: milestone closure (`xtask lint milestone`), the workspace-lint roster (`xtask lint --list`) and the
# G-WS-01 every-merge run (`xtask lint all --gate G-WS-01`), on the live workspace and on every fixture under
# tests/fixtures/bd_024/. No mocks: the real xtask binary over real `cargo metadata` and `cargo build` runs.
#
# Steps (bead BD-024, "End-to-end scripts"):
#   1  build xtask once
#   2  `xtask lint deps` (BD-023) on the live workspace -> exit 0
#   3  `xtask lint milestone --build` on the live workspace -> exit 0; the WK0 isolated build compiles exactly the six
#      WK0 crates; its receipt is recorded
#   4  every honest milestone fixture -> exit 0
#   5  every planted milestone fixture -> its expected exit and exactly its expected (rule, milestone, from, to,
#      feature) findings (cases.json); a planted manifest is a named edit of the live milestones.toml
#   6  `xtask lint --list` -> one owner per lint id, every §60.5 id, no roster finding; `xtask lint all --gate G-WS-01`
#      on the live workspace -> exit 0; the online lint ids are recorded
#   7  every G-WS-01 fixture: the honest stub fails no row; each planted defect fails its row (a banned crate -> 8 naming
#      L-5, an unreadable crates.toml -> 5, ...)
#   8  the GateRunRef, the reports and the gate-profile JSONL go to evidence/BD-024/ (or $FORL_BD024_OUT)
#
# Declared budget (§72.2 rule 8): FORL_JOB_CORES (default 2), FORL_JOB_MEM_GB (default 4), FORL_JOB_WALL_MIN (default
# 30). Build outputs go to $CARGO_TARGET_DIR when set, else to `xtask target-dir` (under $BUILD_SSD) when BUILD_SSD is
# set. FORL_REVISION, when set, is the commit the GateRunRef records (a worker copy has no .git).
# Exits: 0 pass; otherwise the number of the failed step (1-8), with the step named on stderr.
# No absolute path enters the evidence: fixture copies live in a work directory that is never named in the log.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

BEAD=BD-024
OUT=${FORL_BD024_OUT:-evidence/BD-024}
CORES=${FORL_JOB_CORES:-2}
MEM=${FORL_JOB_MEM_GB:-4}
WALL=${FORL_JOB_WALL_MIN:-30}
FIX=tests/fixtures/bd_024
# The tracker export the roster reads owner status from. rch never sends .beads/ to a worker: copy the export to
# .forl-rch-inputs/issues.jsonl (gitignored) and point FORL_BD024_ISSUES there, as BD-022's e2e does.
ISSUES=${FORL_BD024_ISSUES:-.beads/issues.jsonl}
HOST_TRIPLE=$(rustc -vV 2>/dev/null | sed -n 's/^host: //p')
HOST_TRIPLE=${HOST_TRIPLE:-unknown}

utc() { date -u +%Y-%m-%dT%H:%M:%SZ; }
jstr() { printf '%s' "$1" | sed -e 's/\\/\\\\/g' -e 's/"/\\"/g' | tr '\n\t' '  '; }

mkdir -p "$OUT" || exit 8
W=$(mktemp -d "${BUILD_SSD:-${TMPDIR:-/tmp}}/forl-bd024-e2e.XXXXXX") || exit 2
GATE="$W/gate.jsonl"
: > "$GATE"

# gate STEP NAME EXIT DETAIL-JSON: one gate-profile line (§72.3).
gate() {
  printf '{"bead": "%s", "detail": %s, "exit": %s, "gate": {"id": "G-WS-01", "arm": null}, "host": {"scope": "native", "triple": "%s"}, "log_profile": "gate", "name": "%s", "record_path": "%s", "step": %s, "test": "scripts/e2e/bd_024_milestone_closure.sh", "ts_utc": "%s", "verifier": {"id": "xtask lint milestone; xtask lint all --gate G-WS-01", "trust_root": "registries/milestones.toml, registries/crates.toml, the xtask roster"}}\n' \
    "$BEAD" "$4" "$3" "$HOST_TRIPLE" "$2" "$OUT/gate_run_ref.json" "$1" "$(utc)" | tee -a "$GATE" >&2
}
fail() { # fail STEP NAME DETAIL
  gate "$1" "$2" "$1" "{\"error\": \"$(jstr "$3")\"}"
  cp "$GATE" "$OUT/gate-fail-step$1.jsonl" 2>/dev/null
  echo "bd_024_milestone_closure: step $1 ($2) failed: $3" >&2
  exit "$1"
}
no_forl_ref() { ! grep -q 'FORL-REF' "$@"; }

[ -r "$ISSUES" ] || fail 1 inputs "the tracker export $ISSUES is unreadable (set FORL_BD024_ISSUES)"
gate 0 budget 0 "{\"cores\": $CORES, \"mem_gb\": $MEM, \"wall_min\": $WALL}"

# --- step 1: build the binary once
if ! cargo build -p xtask --locked -j "$CORES" > "$W/build.log" 2>&1; then
  tail -n 40 "$W/build.log" >&2
  fail 1 build "cargo build -p xtask failed"
fi
TD=$(cargo metadata --format-version 1 --no-deps --locked 2>/dev/null | python3 -I -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')
XTASK=${XTASK:-$TD/debug/xtask}
[ -x "$XTASK" ] || fail 1 build "no xtask binary at the target directory"
cp "$XTASK" "$W/xtask" || fail 1 build "cannot copy the binary"
XTASK="$W/xtask" # the WK0 build below rebuilds xtask in place; run a stable copy
if [ -z "${CARGO_TARGET_DIR:-}" ] && [ -n "${BUILD_SSD:-}" ]; then
  CARGO_TARGET_DIR=$("$XTASK" target-dir) || fail 1 build "xtask target-dir refused"
  export CARGO_TARGET_DIR
fi
b3() { "$XTASK" digest "$1" | cut -d' ' -f1; }
gate 1 build 0 "{}"

# --- step 2: BD-023's lint deps on the live workspace
"$XTASK" lint deps > "$W/deps.jsonl" 2> "$W/deps.err"
RC=$?
[ "$RC" -eq 0 ] || { tail -n 20 "$W/deps.err" >&2; fail 2 lint-deps "the live workspace exits $RC"; }
gate 2 lint-deps 0 "{\"report_blake3\": \"$(b3 "$W/deps.jsonl")\"}"

# --- step 3: lint milestone with the WK0 isolated build on actual code
s=$(date +%s)
"$XTASK" lint milestone --build > "$W/milestone.jsonl" 2> "$W/milestone.err"
RC=$?
[ "$RC" -eq 0 ] || { tail -n 30 "$W/milestone.err" >&2; fail 3 wk0-build "lint milestone --build exits $RC"; }
no_forl_ref "$W/milestone.jsonl" "$W/milestone.err" || fail 3 wk0-build "FORL-REF in the output"
python3 -I - "$W/milestone.jsonl" > "$W/receipt.json" <<'PY' || fail 3 wk0-build "the WK0 build receipt is wrong"
import json, sys
lines = [json.loads(l) for l in open(sys.argv[1])]
b = [l for l in lines if l.get("kind") == "wk0_build"]
assert len(b) == 1, "one wk0_build receipt"
b = b[0]
want = {"forl-types", "forl-registry", "forl-runtime", "forl-store", "forl-src", "xtask"}
assert b["exit"] == 0, b
assert set(b["forl_crates_built"]) == want, b["forl_crates_built"]
assert not b["absent"], b["absent"]
assert not [l for l in lines if l.get("kind") == "finding"]
print(json.dumps(b, sort_keys=True))
PY
gate 3 wk0-build 0 "{\"receipt\": $(cat "$W/receipt.json"), \"report_blake3\": \"$(b3 "$W/milestone.jsonl")\", \"duration_s\": $(( $(date +%s) - s ))}"

# --- steps 4 and 5: every milestone fixture
python3 -I - "$FIX/cases.json" > "$W/mcases.tsv" <<'PY' || fail 4 cases "cases.json unreadable"
import json, sys
for name, c in sorted(json.load(open(sys.argv[1]))["milestone"].items()):
    print("\t".join([name, c["kind"], str(c["exit"]), "1" if c["build"] else "0"]))
PY

# mcase STEP CASE EXIT BUILD
mcase() {
  local step=$1 case=$2 want_exit=$3 build=$4
  local ws="$W/m-$case"
  cp -R "$FIX/milestone/$case" "$ws" || fail "$step" "$case" "cannot copy the fixture"
  python3 -I - "$FIX/cases.json" "$case" registries/milestones.toml "$W/ms-$case.toml" <<'PY' || fail "$step" "$case" "cannot apply the manifest edits"
import json, sys
c = json.load(open(sys.argv[1]))["milestone"][sys.argv[2]]
text = open(sys.argv[3], encoding="utf-8").read()
for old, new in c["milestones_edits"]:
    assert text.count(old) == 1, old
    text = text.replace(old, new, 1)
open(sys.argv[4], "w", encoding="utf-8").write(text)
PY
  local extra=()
  if [ "$build" = 1 ]; then
    cargo generate-lockfile --offline --manifest-path "$ws/Cargo.toml" > /dev/null 2>&1 || fail "$step" "$case" "cargo generate-lockfile"
    extra=(--build)
  fi
  CARGO_TARGET_DIR="$W/target-$case" "$XTASK" lint milestone --root "$ws" --registry registries/crates.toml \
    --milestones "$W/ms-$case.toml" "${extra[@]}" > "$W/case.out" 2> "$W/case.err"
  local rc=$?
  [ "$rc" -eq "$want_exit" ] || { head -c 2000 "$W/case.err" >&2; fail "$step" "$case" "exit $rc, expected $want_exit"; }
  no_forl_ref "$W/case.out" "$W/case.err" || fail "$step" "$case" "FORL-REF in the output"
  local detail
  python3 -I - "$FIX/cases.json" "$case" "$W/case.out" "$rc" > "$W/detail.json" <<'PY' || fail "$step" "$case" "findings differ from cases.json"
import json, sys
c = json.load(open(sys.argv[1]))["milestone"][sys.argv[2]]
lines = [json.loads(l) for l in open(sys.argv[3])]
key = lambda v: (v["rule"], v.get("milestone", ""), v.get("from", ""), v.get("to", ""), v.get("feature", ""))
got = sorted(key(v) for v in lines if v.get("kind") == "finding")
want = sorted(tuple(f) for f in c["findings"])
if got != want:
    print(f"got {got}, want {want}", file=sys.stderr)
    sys.exit(1)
rc = int(sys.argv[4])
print(json.dumps({"case": sys.argv[2], "verdict": "fail" if rc else "pass", "exit": rc,
                  "findings": [dict(zip(("rule", "milestone", "from", "to", "feature"), f)) for f in got]}))
PY
  detail=$(cat "$W/detail.json")
  gate "$step" "$case" 0 "$detail"
}

PLANTED=0
HONEST=0
while IFS=$'\t' read -r case kind want_exit build; do
  if [ "$kind" = planted ]; then
    mcase 5 "$case" "$want_exit" "$build"; PLANTED=$((PLANTED + 1))
  else
    [ "$want_exit" -eq 0 ] || fail 4 "$case" "an honest case must expect exit 0"
    mcase 4 "$case" "$want_exit" "$build"; HONEST=$((HONEST + 1))
  fi
done < "$W/mcases.tsv"
[ "$PLANTED" -ge 10 ] || fail 5 planted "only $PLANTED planted cases"
[ "$HONEST" -ge 6 ] || fail 4 honest "only $HONEST honest cases"

# --- step 6: the roster and the live G-WS-01 run
"$XTASK" lint --list --issues "$ISSUES" > "$W/roster.json" 2> "$W/roster.err"
RC=$?
[ "$RC" -eq 0 ] || { cat "$W/roster.err" >&2; fail 6 roster "lint --list exits $RC"; }
python3 -I - "$W/roster.json" <<'PY' || fail 6 roster "the roster is not one owner per lint id with every §60.5 id"
import json, sys
r = json.load(open(sys.argv[1]))
ids = [row["id"] for row in r["rows"]]
assert len(ids) == len(set(ids)), "one row per lint id"
for n in range(1, 12):
    assert any(i == f"L-{n}" or i.startswith(f"L-{n} ") for i in ids), f"L-{n}"
assert all(row["owner"].startswith("BD-") for row in r["rows"])
assert r["findings"] == []
PY
REV_ARGS=()
[ -n "${FORL_REVISION:-}" ] && REV_ARGS=(--revision "$FORL_REVISION")
s=$(date +%s)
"$XTASK" lint all --gate G-WS-01 --issues "$ISSUES" --ref-out "$W/gate_run_ref.json" "${REV_ARGS[@]}" > "$W/lint_all.jsonl" 2> "$W/lint_all.err"
RC=$?
[ "$RC" -eq 0 ] || { tail -n 30 "$W/lint_all.err" >&2; fail 6 g-ws-01 "lint all --gate G-WS-01 exits $RC"; }
no_forl_ref "$W/lint_all.jsonl" "$W/lint_all.err" || fail 6 g-ws-01 "FORL-REF in the output"
python3 -I - "$W/lint_all.jsonl" > "$W/online.json" <<'PY' || fail 6 g-ws-01 "the online set or a row verdict is wrong"
import json, sys
lines = [json.loads(l) for l in open(sys.argv[1])]
summary = [l for l in lines if l.get("kind") == "summary"][0]
want = ["L-1", "L-2", "L-4", "L-5", "L-10", "L-11 unsafe", "milestone"]
assert summary["online"] == want, summary["online"]
for row in (l for l in lines if l.get("kind") == "row"):
    assert row["verdict"] in ("pass", "pending"), row
    if row["verdict"] == "pass":
        assert row["owner_status"] == "closed", row
print(json.dumps(summary["online"]))
PY
ONLINE=$(cat "$W/online.json")
gate 6 g-ws-01 0 "{\"online\": $ONLINE, \"roster_blake3\": \"$(b3 "$W/roster.json")\", \"report_blake3\": \"$(b3 "$W/lint_all.jsonl")\", \"duration_s\": $(( $(date +%s) - s ))}"

# --- step 7: every G-WS-01 fixture
python3 -I - "$FIX/cases.json" > "$W/gcases.tsv" <<'PY' || fail 7 cases "cases.json unreadable"
import json, sys
for name, c in sorted(json.load(open(sys.argv[1]))["gate"].items()):
    print("\t".join([name, c["kind"], str(c["exit"]), c["crates_toml"]]))
PY
GPLANTED=0
while IFS=$'\t' read -r case kind want_exit crates; do
  ws="$W/g-$case"
  cp -R "$FIX/gate/$case" "$ws" || fail 7 "$case" "cannot copy the fixture"
  mkdir -p "$ws/registries"
  cp registries/milestones.toml registries/deps_allowlist.toml "$ws/registries/" && cp deny.toml "$ws/" \
    || fail 7 "$case" "cannot copy the live registries"
  if [ "$crates" = directory ]; then
    mkdir "$ws/registries/crates.toml"
  else
    # The live registry with the case's edits applied (each old string must occur exactly once).
    python3 -I - "$FIX/cases.json" "$case" registries/crates.toml "$ws/registries/crates.toml" <<'PY' \
      || fail 7 "$case" "cannot apply the case's crates.toml edits"
import json, sys
c = json.load(open(sys.argv[1]))["gate"][sys.argv[2]]
text = open(sys.argv[3]).read()
for old, new in c["crates_toml_edits"]:
    assert text.count(old) == 1, old
    text = text.replace(old, new)
open(sys.argv[4], "w").write(text)
PY
  fi
  cargo generate-lockfile --offline --manifest-path "$ws/Cargo.toml" > /dev/null 2>&1 || fail 7 "$case" "cargo generate-lockfile"
  CARGO_TARGET_DIR="$W/target-g-$case" "$XTASK" lint all --gate G-WS-01 --root "$ws" --issues "$ISSUES" \
    > "$W/case.out" 2> "$W/case.err"
  rc=$?
  [ "$rc" -eq "$want_exit" ] || { head -c 3000 "$W/case.err" >&2; fail 7 "$case" "exit $rc, expected $want_exit"; }
  python3 -I - "$FIX/cases.json" "$case" "$W/case.out" "$rc" > "$W/detail.json" <<'PY' || fail 7 "$case" "the failing rows differ from cases.json"
import json, sys
c = json.load(open(sys.argv[1]))["gate"][sys.argv[2]]
lines = [json.loads(l) for l in open(sys.argv[3])]
s = [l for l in lines if l.get("kind") == "summary"][0]
failed, errors = set(s["failed"]), set(s["errors"])
if c["kind"] == "honest":
    assert not failed and not errors, (failed, errors)
assert set(c["fail_rows"]) == failed, (c["fail_rows"], failed)
assert set(c["error_rows"]) == errors, (c["error_rows"], errors)
print(json.dumps({"case": sys.argv[2], "exit": int(sys.argv[4]), "failed": sorted(failed), "errors": sorted(errors)}))
PY
  detail=$(cat "$W/detail.json")
  gate 7 "$case" 0 "$detail"
  [ "$kind" = planted ] && GPLANTED=$((GPLANTED + 1))
done < "$W/gcases.tsv"
[ "$GPLANTED" -ge 7 ] || fail 7 planted "only $GPLANTED planted G-WS-01 cases"

# --- step 8: evidence
cp "$W/gate_run_ref.json" "$OUT/gate_run_ref.json" && cp "$W/lint_all.jsonl" "$OUT/lint_all.jsonl" \
  && cp "$W/milestone.jsonl" "$OUT/milestone_report.jsonl" && cp "$W/roster.json" "$OUT/roster.json" \
  || fail 8 evidence "cannot write the evidence"
REF_D=$(b3 "$OUT/gate_run_ref.json")
gate 8 evidence 0 "{\"planted\": $PLANTED, \"honest\": $HONEST, \"gate_planted\": $GPLANTED, \"gate_run_ref\": \"$OUT/gate_run_ref.json\", \"gate_run_ref_blake3\": \"$REF_D\", \"milestone_report_blake3\": \"$(b3 "$OUT/milestone_report.jsonl")\", \"lint_all_blake3\": \"$(b3 "$OUT/lint_all.jsonl")\", \"roster_blake3\": \"$(b3 "$OUT/roster.json")\"}"
cp "$GATE" "$OUT/gate.jsonl" || exit 8
echo "bd_024_milestone_closure: pass ($PLANTED planted, $HONEST honest milestone cases; $GPLANTED planted G-WS-01 cases; GateRunRef blake3:$REF_D)" >&2
exit 0
