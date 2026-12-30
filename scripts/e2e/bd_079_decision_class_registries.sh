#!/usr/bin/env bash
# BD-079 end to end: registries/decision_classes.toml and registries/human_acts.toml load as typed rows, and every
# planted fixture refuses 902 `registry_load_rejected` (exit 5) under its declared lint id. No mocks: the real
# registries, the generated fixtures, xtask's S1 loader (`xtask lint registries`, which reads the files through
# forl-store) and the forl-registry test binary. It needs a full clone: step 1 compares the registries with the plan's text
# under planning/, which an rch worker does not receive.
#
# Steps (bead BD-079, "End-to-end scripts"):
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN); absent -> exit 2. The
#      toolchain and the Cargo.lock digest are recorded; the fixtures are what scripts/registry/plant_authority.py writes,
#      and both registries what scripts/registry/import_authority.py reads in the plan's tables
#   2  both shipped registries load at M0 through the loader, alone and as a pair: zero errors, epochs
#   3  every fixture the manifest declares `registry_load_refusal`, loaded beside the other shipped registry, is
#      rejected with refusal 902 subcase registry_load_rejected, exit 5, and the declared lint id and row; any load, or
#      any other code, exit or lint, fails the step
#   4  every `typed_parse_ok` fixture (the Band A verb fixtures, DC-PRA above A0 and the B4-unamended table, which BD-080's
#      INV-WAR-12 rejects, and the honest fixtures) loads
#   5  `cargo test -p forl-registry --test bd_079`: the plan-named tests, 10^4 mutations per registry (no panic, every
#      error a 902) and 10^4 round trips; its BD079-* lines become authority.jsonl, refusal.jsonl and the fuzz counts
# Output: $OUT/<host triple>/ (default evidence/BD-079/<triple>/): one log per step, authority.jsonl, refusal.jsonl,
# loader.jsonl (every loader record), summary.json and digests.txt. Absolute paths are written as $CARGO_TARGET_DIR and
# `.`. Exit 0 only if every step passes; otherwise the number of the first failed step, named on stderr.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  if [ -z "${!v:-}" ]; then
    echo "bd_079: step 1: the job budget is undeclared ($v unset); refusing (§72.2 rule 8)" >&2
    exit 2
  fi
done
JOBS=${FORL_JOB_CORES}
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
[ -n "$TRIPLE" ] || { echo "bd_079: step 1: rustc -vV gave no host triple" >&2; exit 2; }
OUT=${FORL_BD079_OUT:-evidence/BD-079}/$TRIPLE
mkdir -p "$OUT" || exit 2
TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target}
REVISION=${FORL_SOURCE_COMMIT:-$(git rev-parse HEAD 2>/dev/null || echo unknown)}
HERE=$PWD
FAILED=0
LOGS=()
FIX=tests/fixtures/bd_079

scrub() { sed -e "s|$TARGET_DIR|\$CARGO_TARGET_DIR|g" -e "s|$HERE|.|g"; }
fail() {
  echo "bd_079: step $1: $2" >&2
  [ "$FAILED" -ne 0 ] || FAILED=$1
}
run() {
  local log="$OUT/$2"
  shift 2
  LOGS+=("$log")
  {
    echo "# command: $*"
    echo "# revision: $REVISION; host: $TRIPLE; budget: $FORL_JOB_CORES cores, $FORL_JOB_MEM_GB GB, $FORL_JOB_WALL_MIN min"
    "$@" 2>&1 < /dev/null
  } | scrub > "$log"
  return "${PIPESTATUS[0]}"
}
xtask() { cargo run -q --locked -j "$JOBS" -p xtask -- "$@"; }

# 1: toolchain, lockfile, fixtures current.
run 1 toolchain.txt rustc -vV || fail 1 "rustc -vV failed"
if run 1 plant_check.txt python3 scripts/registry/plant_authority.py --check; then
  echo "step 1: the fixtures are what plant_authority.py writes"
else
  fail 1 "the fixtures drifted from the shipped registries (see $OUT/plant_check.txt)"
fi
if run 1 import_check.txt python3 scripts/registry/import_authority.py --check; then
  echo "step 1: both registries are what import_authority.py reads in the plan"
else
  fail 1 "a registry drifted from the plan's tables (see $OUT/import_check.txt)"
fi
# Build xtask once, so later steps time the loads, not the build.
run 1 build_xtask.txt cargo build -q --locked -j "$JOBS" -p xtask || fail 1 "cargo build -p xtask failed (see $OUT/build_xtask.txt)"

: > "$OUT/loader.jsonl"
# load NAME LOG REGISTRY FILE: the pair through the loader at M0, FILE standing for REGISTRY; records to loader.jsonl.
load() {
  local log=$2 reg=$3 file=$4 other cf af
  if [ "$reg" = decision_classes ]; then other=human_acts; cf=$file; af=registries/human_acts.toml
  else other=decision_classes; cf=registries/decision_classes.toml; af=$file; fi
  run "$1" "$log" xtask lint registries --installed M0 --file "decision_classes=$cf" --file "human_acts=$af"
  local rc=$?
  grep '^{' "$OUT/$log" >> "$OUT/loader.jsonl"
  return $rc
}

# check LOG EXPECT RULE ROW: the loader's records in LOG against the expectation (python3 -I reads only LOG).
check() {
  python3 -I - "$OUT/$1" "$2" "$3" "$4" <<'PY'
import json, sys
log, expect, rule, row = sys.argv[1:5]
recs = [json.loads(l) for l in open(log, encoding="utf-8") if l.startswith("{")]
rejected = [r for r in recs if r.get("verdict") == "rejected"]
if expect == "loaded":
    pair = [r for r in recs if r.get("kind") == "registry_pair"]
    ok = not rejected and len(pair) == 1 and pair[0]["verdict"] == "loaded" and all(
        r.get("verdict") == "loaded" for r in recs if r.get("kind") == "registry")
    sys.exit(0 if ok else f"expected a load: {[r.get('verdict') for r in recs]}")
if len(rejected) != 1:
    sys.exit(f"expected one rejection, got {len(rejected)}: {[(r.get('lint_id'), r.get('row')) for r in rejected]}")
r = rejected[0]
ref = r.get("refusal") or {}
got = (r.get("lint_id"), r.get("row"), ref.get("code"), ref.get("subcase"), ref.get("exit"))
want = (rule, row, 902, "registry_load_rejected", 5)
sys.exit(0 if got == want else f"got {got}, want {want}")
PY
}

# 2: the shipped pair.
if load 2 shipped.txt decision_classes registries/decision_classes.toml && check shipped.txt loaded - -; then
  echo "step 2: both shipped registries load at M0, alone and as a pair"
else
  fail 2 "the shipped registries did not load (see $OUT/shipped.txt)"
fi

# 3 and 4: every fixture in the manifest.
MANIFEST_ROWS=$(python3 -I - "$FIX/manifest.toml" <<'PY'
import sys, tomllib
for f in tomllib.load(open(sys.argv[1], "rb"))["fixture"]:
    print(f["file"], f["registry"], f["expect"], f.get("rule", "-"), f["row"])
PY
) || { fail 3 "the manifest does not parse"; MANIFEST_ROWS=""; }
NREF=0
NOK=0
while read -r file reg expect rule row; do
  [ -n "$file" ] || continue
  log="fixture_$(basename "$file" .toml)_$(dirname "$file").txt"
  if [ "$expect" = registry_load_refusal ]; then
    load 3 "$log" "$reg" "$FIX/$file"
    rc=$?
    if [ "$rc" -eq 8 ] && msg=$(check "$log" refusal "$rule" "$row" 2>&1); then
      NREF=$((NREF + 1))
    else
      fail 3 "$file: loader exit $rc; ${msg:-} (see $OUT/$log)"
    fi
  else
    if load 4 "$log" "$reg" "$FIX/$file" && msg=$(check "$log" loaded - - 2>&1); then
      NOK=$((NOK + 1))
    else
      fail 4 "$file did not load: ${msg:-} (see $OUT/$log)"
    fi
  fi
done <<< "$MANIFEST_ROWS"
echo "step 3: $NREF planted fixtures refuse 902 registry_load_rejected with their declared lint id and row"
echo "step 4: $NOK typed_parse_ok fixtures load"
[ "$NREF" -gt 0 ] || fail 3 "no refusal fixture ran"
[ "$NOK" -gt 0 ] || fail 4 "no typed_parse_ok fixture ran"

# 5: the forl-registry suite and its JSONL.
if run 5 test_forl_registry_bd_079.txt cargo test -p forl-registry --test bd_079 --locked -j "$JOBS" -- --nocapture --test-threads 1; then
  n=$(grep -E '^test result: ok\.' "$OUT/test_forl_registry_bd_079.txt" | awk '{s+=$4} END {print s+0}')
  if [ "$n" -gt 0 ]; then echo "step 5: forl-registry bd_079 passed $n test(s)"; else fail 5 "bd_079 ran zero tests"; fi
else
  fail 5 "cargo test -p forl-registry --test bd_079 failed (see $OUT/test_forl_registry_bd_079.txt)"
fi
# With one test thread libtest prints `test NAME ... ` before a test's output, so a test's first line carries that
# prefix: match the marker anywhere in the line.
sed -n 's/^.*BD079-AUTHORITY //p' "$OUT/test_forl_registry_bd_079.txt" | sort -u > "$OUT/authority.jsonl"
sed -n 's/^.*BD079-REFUSAL //p' "$OUT/test_forl_registry_bd_079.txt" | sort -u > "$OUT/refusal.jsonl"
sed -n 's/^.*BD079-FUZZ //p' "$OUT/test_forl_registry_bd_079.txt" > "$OUT/fuzz.jsonl"
LOGS+=("$OUT/authority.jsonl" "$OUT/refusal.jsonl" "$OUT/fuzz.jsonl" "$OUT/loader.jsonl")

python3 -I - "$OUT" "$TRIPLE" "$REVISION" "$NREF" "$NOK" "$FAILED" <<'PY' || fail 5 "the evidence lines are incomplete (see $OUT/summary.json)"
import json, sys
out, triple, rev, nref, nok, failed = sys.argv[1:7]
def ids(name, table):
    after_head = open(f"registries/{name}.toml", encoding="utf-8").read().split(f"\n[[{table}]]\nid = \"")[1:]
    return {part.split('"', 1)[0] for part in after_head}
shipped = ids("decision_classes", "class") | ids("human_acts", "act")
def lines(name):
    return [json.loads(l) for l in open(f"{out}/{name}", encoding="utf-8") if l.strip()]
pair = [r for r in lines("loader.jsonl") if r.get("kind") == "registry_pair" and r.get("verdict") == "loaded"]
summary = {
    "bead": "BD-079", "revision": rev, "host": triple, "exit_failed_step": int(failed),
    "registry_epochs": pair[0]["epochs"] if pair else None,
    "fixtures": {"registry_load_refusal": int(nref), "typed_parse_ok": int(nok)},
    "fuzz": lines("fuzz.jsonl"),
    "refusal_lines": len(lines("refusal.jsonl")), "authority_lines": len(lines("authority.jsonl")),
}
# Every planted refusal has its line, each shipped row its line, and both registries their fuzz counts.
refused = {r["fixture"] for r in lines("refusal.jsonl")}
rows = {r["row"] for r in lines("authority.jsonl") if "row" in r}
problems = []
if len(refused) != int(nref):
    problems.append(f"refusal.jsonl names {len(refused)} fixtures, the loader refused {nref}")
if not shipped or rows != shipped:
    problems.append(f"authority.jsonl and the {len(shipped)} rows of both registries differ in {sorted(rows ^ shipped)}")
if sorted(f["registry"] for f in summary["fuzz"]) != ["decision_classes", "human_acts"] or any(
        f["panics"] or sum(f["outcomes"].values()) != f["inputs"] for f in summary["fuzz"]):
    problems.append(f"fuzz.jsonl: {summary['fuzz']}")
summary["problems"] = problems
with open(f"{out}/summary.json", "w", encoding="utf-8") as f:
    json.dump(summary, f, indent=1, sort_keys=True)
    f.write("\n")
sys.exit("; ".join(problems) if problems else 0)
PY
LOGS+=("$OUT/summary.json")

digests=$(xtask digest "${LOGS[@]}" registries/decision_classes.toml registries/human_acts.toml Cargo.lock "$FIX"/manifest.toml "$FIX"/planted/*.toml "$FIX"/honest/*.toml 2>&1) \
  || { echo "bd_079: the evidence digests failed: $digests" >&2; exit 2; }
printf '%s\n' "$digests" | scrub > "$OUT/digests.txt"
if [ "$FAILED" -ne 0 ]; then
  echo "bd_079: failed at step $FAILED on $TRIPLE; evidence in $OUT" >&2
  exit "$FAILED"
fi
echo "bd_079: all five steps pass on $TRIPLE; evidence in $OUT"
