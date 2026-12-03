#!/usr/bin/env bash
# BD-022 end to end: `xtask lint close-reasons` over every fixture under tests/fixtures/bd_022/ and over this repository's
# live `br` export. No mocks: the real xtask binary over real git repositories built from the fixture trees.
#
# Steps (bead BD-022, "End-to-end scripts"):
#   1  build xtask
#   2  every honest fixture (tests/fixtures/bd_022/honest/) -> exit 0, no findings, its expected diagnostics
#   3  every planted fixture (tests/fixtures/bd_022/planted/) -> exit 8 and exactly its expected findings, each naming the
#      fixture's bead and rule key (cases.json holds them)
#   4  the live export ($FORL_BD022_ISSUES, default .beads/issues.jsonl; rch never sends .beads/ to a worker, so copy it
#      to .forl-rch-inputs/issues.jsonl, which is gitignored, and point FORL_BD022_ISSUES there; the report's header
#      records the copy's BLAKE3, which must equal the committed export's) with the live policy and the pre-lint
#      re-verification rows -> exit 0 and zero findings: on this repository a finding is a real defect, which fails the
#      merge check and leads to a reopen. The report is written either way. A post-epoch close needs a git work tree to
#      resolve its close commit; where there is none the lint reports `evidence_unresolved`, never a pass.
#   5  refusals: an unreadable export -> 5, a malformed one -> 2, an ambiguous one -> 6; no FORL-REF code anywhere
#   6  the gate-profile JSONL, the live report and its digest go to evidence/BD-022/ (or $FORL_BD022_OUT)
#
# Declared budget (§72.2 rule 8): FORL_JOB_CORES (default 2), FORL_JOB_MEM_GB (default 4), FORL_JOB_WALL_MIN (default 20).
# The script runs `cargo build -p xtask` once (offloaded by rch on a dispatcher; set XTASK to use a built binary).
# Exits: 0 pass; otherwise the number of the failed step (1-6), with the step named on stderr.
# No absolute path enters the evidence: fixture repositories live in a work directory that is never named in the log.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

BEAD=BD-022
OUT=${FORL_BD022_OUT:-evidence/BD-022}
ISSUES=${FORL_BD022_ISSUES:-.beads/issues.jsonl}
CORES=${FORL_JOB_CORES:-2}
MEM=${FORL_JOB_MEM_GB:-4}
WALL=${FORL_JOB_WALL_MIN:-20}
FIX=tests/fixtures/bd_022
T0=$(date +%s)
HOST_TRIPLE=$(rustc -vV 2>/dev/null | sed -n 's/^host: //p')
HOST_TRIPLE=${HOST_TRIPLE:-unknown}

utc() { date -u +%Y-%m-%dT%H:%M:%SZ; }
jstr() { printf '%s' "$1" | sed -e 's/\\/\\\\/g' -e 's/"/\\"/g' | tr '\n\t' '  '; }

mkdir -p "$OUT" || exit 6
W=$(mktemp -d "${BUILD_SSD:-${TMPDIR:-/tmp}}/forl-bd022-e2e.XXXXXX") || exit 2
GATE="$W/gate.jsonl"
: > "$GATE"

# gate STEP NAME EXIT DETAIL-JSON: one gate-profile line (§72.3)
gate() {
  printf '{"bead": "%s", "detail": %s, "exit": %s, "gate": {"id": "G-VV-RGR-08", "arm": "close-reason"}, "host": {"scope": "native", "triple": "%s"}, "log_profile": "gate", "name": "%s", "record_path": "%s", "step": %s, "test": "scripts/e2e/bd_022_close_reasons.sh", "ts_utc": "%s", "verifier": {"id": "xtask lint close-reasons", "trust_root": "registries/close_policy.toml"}}\n' \
    "$BEAD" "$4" "$3" "$HOST_TRIPLE" "$2" "$OUT/gate.jsonl" "$1" "$(utc)" | tee -a "$GATE" >&2
}
fail() { # fail STEP NAME DETAIL
  gate "$1" "$2" "$1" "{\"error\": \"$(jstr "$3")\"}"
  cp "$GATE" "$OUT/gate-fail-step$1.jsonl" 2>/dev/null
  echo "bd_022_close_reasons: step $1 ($2) failed: $3" >&2
  exit "$1"
}

gate 0 budget 0 "{\"cores\": $CORES, \"mem_gb\": $MEM, \"wall_min\": $WALL}"

# --- step 1: build the binary once
if [ -z "${XTASK:-}" ]; then
  if ! cargo build -p xtask --locked -j "$CORES" > "$W/build.log" 2>&1; then
    tail -n 40 "$W/build.log" >&2
    fail 1 build "cargo build -p xtask failed"
  fi
  TD=$(cargo metadata --format-version 1 --no-deps --locked 2>/dev/null | python3 -I -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')
  XTASK=$TD/debug/xtask
fi
[ -x "$XTASK" ] || fail 1 build "no xtask binary"
command -v git > /dev/null || fail 1 build "git is required to build the fixture repositories"
gate 1 build 0 "{\"xtask\": \"built\"}"
b3() { "$XTASK" digest "$1" | cut -d' ' -f1; }

# fgit DIR DATE ARGS...: git with a fixed identity and date, isolated from user and system configuration
fgit() {
  local dir=$1 date=$2; shift 2
  GIT_AUTHOR_DATE=$date GIT_COMMITTER_DATE=$date GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null \
    env -u GIT_DIR -u GIT_WORK_TREE git -C "$dir" -c "user.name=BD-022 fixture" -c user.email=fixture@invalid \
    -c commit.gpgsign=false -c core.hooksPath=/dev/null "$@" > /dev/null 2>> "$W/git.err"
}

# run_case NAME DIR BEAD LATER -> lints the case's repository; writes $W/case.out and $W/case.err, sets RC
run_case() {
  local name=$1 dir=$2 bead=$3 later=$4 repo="$W/repo-$1"
  mkdir -p "$repo" && cp -R "$FIX/$dir/tree/." "$repo/" || return 1
  fgit "$repo" 2026-06-30T12:00:00Z init -q -b main && fgit "$repo" 2026-06-30T12:00:00Z add -A &&
    fgit "$repo" 2026-06-30T12:00:00Z commit -q -m "fixture: tree" || return 1
  if [ "$later" = True ]; then
    cp -R "$FIX/$dir/later/." "$repo/" && fgit "$repo" 2026-07-01T08:59:00Z rm -r --cached -q . &&
      fgit "$repo" 2026-07-01T08:59:00Z add -A &&
      fgit "$repo" 2026-07-01T08:59:00Z commit -q -m "fixture: later" || return 1
  fi
  env -u GIT_DIR -u GIT_WORK_TREE "$XTASK" lint close-reasons --root "$repo" --issues "$FIX/$dir/issues.jsonl" \
    --policy "$FIX/policy.toml" --reverify "$FIX/$dir/reverify.jsonl" --bead "$bead" > "$W/case.out" 2> "$W/case.err"
  RC=$?
}

# compare REPORT CASE-JSON -> prints a JSON verdict line; exit 0 when the report matches the case's expectations
compare() {
  python3 -I - "$1" "$2" <<'EOF'
import json, sys
rows = [json.loads(l) for l in open(sys.argv[1]) if l.strip()]
c = json.loads(sys.argv[2])
f = sorted([r["rule"], r["subcase"]] for r in rows if r["kind"] == "finding")
d = sorted(r["key"] for r in rows if r["kind"] == "diagnostic")
g = sum(r["kind"] == "gate_bearing_close" for r in rows)
names = all(r["bead"] in (c["bead"], "-") for r in rows if r["kind"] == "finding")
ok = (f == sorted(c["findings"]) and d == sorted(c["diagnostics"]) and g == c["gate_bearing"] and names
      and rows[-1]["kind"] == "summary" and rows[-1]["exit"] == c["expect_exit"])
print(json.dumps({"case": c["case"], "bead": c["bead"], "findings": f, "diagnostics": d, "gate_bearing": g,
                  "verdict": "pass" if ok else "mismatch", "expected": c["findings"]}))
sys.exit(0 if ok else 1)
EOF
}

python3 -I -c 'import json,sys; [print(c["kind"], c["case"], c["dir"], c["bead"], c["expect_exit"], c["later"], json.dumps(c)) for c in json.load(open(sys.argv[1]))["cases"]]' \
  "$FIX/cases.json" > "$W/cases.txt" || fail 2 cases "cases.json unreadable"

# --- steps 2 and 3: honest, then planted
for kind in honest planted; do
  step=$([ $kind = honest ] && echo 2 || echo 3)
  n=0
  : > "$W/$kind.jsonl"
  while read -r k name dir bead want later json; do
    [ "$k" = "$kind" ] || continue
    run_case "$name" "$dir" "$bead" "$later" || fail $step "$name" "could not build the fixture repository: $(tail -n 3 "$W/git.err")"
    [ "$RC" -eq "$want" ] || fail $step "$name" "exit $RC, expected $want: $(head -n 3 "$W/case.err")"
    grep -q FORL-REF "$W/case.out" "$W/case.err" && fail $step "$name" "a FORL-REF code was printed"
    compare "$W/case.out" "$json" >> "$W/$kind.jsonl" || fail $step "$name" "$(tail -n 1 "$W/$kind.jsonl")"
    n=$((n + 1))
  done < "$W/cases.txt"
  [ "$n" -gt 0 ] || fail $step $kind "no $kind fixture ran"
  gate $step $kind 0 "{\"cases\": $n, \"results\": [$(paste -sd, "$W/$kind.jsonl")]}"
done

# --- step 4: the live export
[ -r "$ISSUES" ] || fail 4 live "the live export $ISSUES is unreadable (set FORL_BD022_ISSUES)"
"$XTASK" lint close-reasons --root . --issues "$ISSUES" > "$W/live.jsonl" 2> "$W/live.err"
RC=$?
LIVE_D=$(b3 "$W/live.jsonl")
SUMMARY=$(python3 -I -c 'import json,sys; rows=[json.loads(l) for l in open(sys.argv[1]) if l.strip()]; h=rows[0]; s=rows[-1]; f=[{k: r[k] for k in ("bead","rule","subcase","field","detail")} for r in rows if r["kind"]=="finding"]; print(json.dumps({"closes": s["closes"], "pre_lint_closes": h["pre_lint_closes"], "findings": f, "diagnostics": s["diagnostics"], "issues_blake3": h["inputs"]["issues_blake3"], "reverify_blake3": h["inputs"]["reverify_blake3"]}))' "$W/live.jsonl") ||
  fail 4 live "the live report is not a well-formed report (exit $RC): $(head -n 3 "$W/live.err")"
cp "$W/live.jsonl" "$OUT/live-report.jsonl" || fail 6 evidence "copy live report"
[ "$RC" -eq 0 ] || fail 4 live "exit $RC: $SUMMARY"
gate 4 live 0 "{\"report\": \"$OUT/live-report.jsonl\", \"report_blake3\": \"$LIVE_D\", \"summary\": $SUMMARY}"

# --- step 5: refusals
printf '{"id": "fx-1", "status": "closed"}\nnot json\n' > "$W/malformed.jsonl"
"$XTASK" lint close-reasons --root . --issues "$W/malformed.jsonl" > "$W/r2.out" 2> "$W/r2.err"; R2=$?
"$XTASK" lint close-reasons --root . --issues "$W/absent.jsonl" > "$W/r5.out" 2> "$W/r5.err"; R5=$?
python3 -I -c 'import json,sys; r=json.loads(open(sys.argv[1]).readline()); t=dict(r, id="fx-twin"); print(json.dumps(r)); print(json.dumps(t))' \
  "$FIX/honest/honest_close/issues.jsonl" > "$W/ambiguous.jsonl"
"$XTASK" lint close-reasons --root . --issues "$W/ambiguous.jsonl" > "$W/r6.out" 2> "$W/r6.err"; R6=$?
[ "$R2" -eq 2 ] || fail 5 malformed "a malformed export exits $R2, expected 2"
[ "$R5" -eq 5 ] || fail 5 unreadable "an unreadable export exits $R5, expected 5"
[ "$R6" -eq 6 ] || fail 5 ambiguous "an ambiguous export exits $R6, expected 6"
grep -q FORL-REF "$W"/r?.out "$W"/r?.err "$W/live.jsonl" "$W/live.err" && fail 5 no_forl_ref "a FORL-REF code was printed"
gate 5 refusals 0 "{\"malformed\": $R2, \"unreadable\": $R5, \"ambiguous\": $R6}"

# --- step 6: evidence
gate 6 evidence 0 "{\"live_report\": \"$OUT/live-report.jsonl\", \"live_report_blake3\": \"$LIVE_D\", \"wall_s\": $(( $(date +%s) - T0 ))}"
cp "$GATE" "$OUT/gate.jsonl" || exit 6
if grep -qE '/Users/|/Volumes/|/data/tmp|/home/' "$OUT/gate.jsonl" "$OUT/live-report.jsonl"; then
  fail 6 evidence "an absolute path entered the evidence"
fi
echo "bd_022_close_reasons: pass; gate log $OUT/gate.jsonl ($(b3 "$OUT/gate.jsonl")); live report $LIVE_D" >&2
exit 0
