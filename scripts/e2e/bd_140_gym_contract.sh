#!/usr/bin/env bash
# BD-140 end to end: forl-gym-contract's layering, its acceptance suite, and the DesignId/BatteryId pair of the m0
# manifest fixture and its re-seeded twin. No mocks: the real xtask lint over `cargo metadata`, the real test binary.
#
# Steps (bead BD-140, "End-to-end scripts"):
#   1  `xtask lint deps` on the live workspace exits 0 and forl-gym-contract's normal edges are exactly forl-types,
#      forl-qty and forl-claim (no E-layer edge); the planted scratch workspace tests/fixtures/bd_140/planted_truth_edge
#      (forl-gym-contract -> forl-truth) exits 8 with an L-1 finding naming that edge
#   2  `cargo test -p forl-gym-contract --test bd_140` under the declared budget exits 0 and runs at least one test,
#      and the crate's doctests (the compile_fail check that a BatteryId never derives a block key) pass
#   3  the BD140-IDS lines of step 2 give DesignId and BatteryId for m0 and m0_reseed: DesignId equal, BatteryId
#      different; written to ids.txt beside the fixtures' BLAKE3s
#   4  a workspace source scan of crates/*/src finds each gym inventory type defined once, in forl-gym-contract; a
#      same-named type that is a different concept is listed by crate and path as a named exemption, never skipped
# Output: $OUT/<host triple>/ (default evidence/BD-140/<triple>/): e2e.jsonl (one line per step: ts_utc, bead, test,
# step, input and output digests, exit, refusal, duration, host, scope), one log per step, ids.txt, scan.json and
# digests.txt. Absolute paths are written as $CARGO_TARGET_DIR and `.`. Exit 0 only if every step passes; otherwise the
# number of the first failed step, named on stderr.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  if [ -z "${!v:-}" ]; then
    echo "bd_140: the job budget is undeclared ($v unset); refusing (§72.2 rule 8)" >&2
    exit 2
  fi
done
JOBS=${FORL_JOB_CORES}
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
[ -n "$TRIPLE" ] || { echo "bd_140: rustc -vV gave no host triple" >&2; exit 2; }
OUT=${FORL_BD140_OUT:-evidence/BD-140}/$TRIPLE
mkdir -p "$OUT" || exit 2
TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target}
REVISION=${FORL_SOURCE_COMMIT:-$(git rev-parse HEAD 2>/dev/null || echo unknown)}
HERE=$PWD
FIX=tests/fixtures/bd_140
FAILED=0
: > "$OUT/e2e.jsonl"

scrub() { sed -e "s|$TARGET_DIR|\$CARGO_TARGET_DIR|g" -e "s|$HERE|.|g"; }
fail() {
  echo "bd_140: step $1: $2" >&2
  [ "$FAILED" -ne 0 ] || FAILED=$1
}
# run LOG CMD...: the command's output, scrubbed, to $OUT/LOG; returns the command's exit.
run() {
  local log="$OUT/$1"
  shift
  {
    echo "# command: $*"
    echo "# revision: $REVISION; host: $TRIPLE; budget: $FORL_JOB_CORES cores, $FORL_JOB_MEM_GB GB, $FORL_JOB_WALL_MIN min"
    "$@" 2>&1 < /dev/null
  } | scrub > "$log"
  return "${PIPESTATUS[0]}"
}

run build_xtask.txt cargo build -q --locked -j "$JOBS" -p xtask || { echo "bd_140: cargo build -p xtask failed" >&2; exit 2; }
XTASK=$TARGET_DIR/debug/xtask
[ -x "$XTASK" ] || { echo "bd_140: no xtask binary at \$CARGO_TARGET_DIR/debug/xtask" >&2; exit 2; }
b3() { "$XTASK" digest "$@" | cut -d' ' -f1 | paste -sd, -; }

# record STEP NAME EXIT T0 INPUTS OUTPUTS REFUSAL: one e2e-profile line (§72.3); REFUSAL `-` when none.
record() {
  python3 -I - "$OUT/e2e.jsonl" "$TRIPLE" "$REVISION" "$@" <<'PY'
import datetime, json, sys, time
path, triple, rev, step, name, code, t0, inputs, outputs, refusal = sys.argv[1:11]
line = {
    "ts_utc": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "bead": "BD-140", "test": "scripts/e2e/bd_140_gym_contract.sh", "step": int(step), "name": name,
    "exit": int(code), "refusal": None if refusal == "-" else refusal, "duration_s": int(time.time()) - int(t0),
    "inputs": json.loads(inputs), "outputs": json.loads(outputs),
    "host": {"triple": triple, "scope": "native"}, "revision": rev, "log_profile": "e2e",
}
with open(path, "a", encoding="utf-8") as f:
    f.write(json.dumps(line, sort_keys=True) + "\n")
PY
}

# 1: layering, live and planted.
T=$(date +%s)
run lint_deps_live.jsonl "$XTASK" lint deps
RC=$?
[ "$RC" -eq 0 ] || fail 1 "xtask lint deps on the live workspace exits $RC (see $OUT/lint_deps_live.jsonl)"
EDGES=$(python3 -I - "$OUT/lint_deps_live.jsonl" <<'PY'
import json, sys
edges = sorted(v["to"] for v in map(json.loads, (l for l in open(sys.argv[1]) if l.startswith("{")))
               if v.get("kind") == "edge" and v.get("from") == "forl-gym-contract")
print(",".join(edges))
PY
)
[ "$EDGES" = "forl-claim,forl-qty,forl-types" ] || fail 1 "forl-gym-contract's normal edges are [$EDGES], not forl-claim,forl-qty,forl-types"
W=$(mktemp -d "${BUILD_SSD:-${TMPDIR:-/tmp}}/forl-bd140-e2e.XXXXXX") || exit 2
cp -R "$FIX/planted_truth_edge" "$W/ws"
"$XTASK" lint deps --root "$W/ws" --registry registries/crates.toml > "$OUT/lint_deps_planted.jsonl" 2> "$W/planted.err"
PRC=$?
PLANTED=$(python3 -I - "$OUT/lint_deps_planted.jsonl" <<'PY'
import json, sys
hits = [v for v in map(json.loads, (l for l in open(sys.argv[1]) if l.startswith("{")))
        if v.get("kind") == "finding" and v.get("lint") == "L-1" and v.get("crate") == "forl-gym-contract"
        and v.get("edge_to") == "forl-truth"]
print(hits[0]["subcase"] if hits else "")
PY
)
if [ "$PRC" -ne 8 ] || [ -z "$PLANTED" ]; then
  head -c 2000 "$W/planted.err" >&2
  fail 1 "the planted forl-truth edge exits $PRC with L-1 finding '${PLANTED}' (expected exit 8 and an L-1 finding)"
fi
echo "step 1: live lint exit $RC, forl-gym-contract edges [$EDGES]; planted forl-truth edge exit $PRC (L-1 $PLANTED)"
record 1 lint_deps "$([ "$FAILED" -eq 1 ] && echo 1 || echo 0)" "$T" \
  "{\"registry\": \"$(b3 registries/crates.toml)\", \"planted\": \"$(b3 "$FIX"/planted_truth_edge/Cargo.toml "$FIX"/planted_truth_edge/crates/*/Cargo.toml)\"}" \
  "{\"live_report\": \"$(b3 "$OUT/lint_deps_live.jsonl")\", \"edges\": \"$EDGES\", \"planted_exit\": $PRC, \"planted_finding\": \"L-1 $PLANTED forl-gym-contract->forl-truth\"}" -

# 2: the acceptance suite and the doctests.
T=$(date +%s)
S2=0
if run test_bd_140.txt cargo test -p forl-gym-contract --test bd_140 --locked -j "$JOBS" -- --nocapture --test-threads 1; then
  N=$(grep -E '^test result: ok\.' "$OUT/test_bd_140.txt" | awk '{s+=$4} END {print s+0}')
  [ "$N" -gt 0 ] || { fail 2 "bd_140 ran zero tests"; S2=2; }
else
  N=0; S2=2; fail 2 "cargo test -p forl-gym-contract --test bd_140 failed (see $OUT/test_bd_140.txt)"
fi
if run test_doc.txt cargo test -p forl-gym-contract --doc --locked -j "$JOBS"; then
  D=$(grep -E '^test result: ok\.' "$OUT/test_doc.txt" | awk '{s+=$4} END {print s+0}')
  [ "$D" -gt 0 ] || { fail 2 "the doctests ran zero tests"; S2=2; }
else
  D=0; S2=2; fail 2 "cargo test -p forl-gym-contract --doc failed (see $OUT/test_doc.txt)"
fi
echo "step 2: bd_140 passed $N test(s), doctests $D"
BIN=$(ls -t "$TARGET_DIR"/debug/deps/bd_140-* 2>/dev/null | grep -v '\.d$' | head -1)
record 2 acceptance_suite "$S2" "$T" \
  "{\"fixtures\": \"$(b3 "$FIX"/m0.toml "$FIX"/m0_reseed.toml)\"}" \
  "{\"tests\": $N, \"doctests\": $D, \"output\": \"$(b3 "$OUT/test_bd_140.txt")\", \"test_binary\": \"$( [ -n "$BIN" ] && b3 "$BIN")\"}" -

# 3: the identity pair. libtest prints `test NAME ... ` before a test's first output line: match the marker anywhere.
T=$(date +%s)
sed -n 's/^.*BD140-IDS //p' "$OUT/test_bd_140.txt" | sort -u > "$OUT/ids.jsonl"
IDS=$(python3 -I - "$OUT/ids.jsonl" <<'PY'
import json, sys
rows = {r["manifest"]: r for r in map(json.loads, open(sys.argv[1]))}
a, b = rows.get("m0"), rows.get("m0_reseed")
if not a or not b:
    sys.exit("missing BD140-IDS lines")
if a["design_id"] != b["design_id"]:
    sys.exit("DesignId moved with the seeds")
if a["battery_id"] == b["battery_id"]:
    sys.exit("BatteryId did not move with the seeds")
print(f'design_id {a["design_id"]}; battery_id m0 {a["battery_id"]}, m0_reseed {b["battery_id"]}')
PY
)
S3=$?
[ "$S3" -eq 0 ] || fail 3 "the identity pair: $IDS"
{
  echo "# BD-140 DesignId/BatteryId for the manifest fixtures (revision $REVISION, $TRIPLE)"
  "$XTASK" digest "$FIX"/m0.toml "$FIX"/m0_reseed.toml
  cat "$OUT/ids.jsonl"
} > "$OUT/ids.txt"
echo "step 3: $IDS"
record 3 identity_pair "$([ "$S3" -eq 0 ] && echo 0 || echo 3)" "$T" \
  "{\"m0\": \"$(b3 "$FIX"/m0.toml)\", \"m0_reseed\": \"$(b3 "$FIX"/m0_reseed.toml)\"}" \
  "{\"ids\": \"$(b3 "$OUT/ids.txt")\"}" -

# 4: the workspace single-home scan.
T=$(date +%s)
python3 -I - "$OUT/scan.json" > "$OUT/scan.txt" <<'PY'
import json, pathlib, re, sys
TYPES = """SeatSpec Role SeatRole Occupant AgentMove DecisionCardLite AuthorityClass AutonomyRank WakeTrigger WakePolicy
ObsDelta StandingOrder StandingOrderOp PolicyIr Guard GuardAction Comparison Band BoundedAction BoundedCounter IrCost
TypedHandoff HandoffKind HandoffTarget HandoffResponse HandoffState HandoffReplyKind FixedSlot SlotFill
StreamKey ForecastTrack DecisionServiceModel LatencyLaw ServiceClass CoordinationProtocol ChannelValue BatteryManifest BatteryId
BlockKey HorizonLaw HorizonEstimator AttributionDecl MoveBatch PeriodClose SeasonId WorldRunner ActorPort SeatAgent
HazardLawDecl LawKind IdentCert IdentVerdict IdentDesign EquivMethod EquivalenceClass EquivalenceClassReport ParamBox
DeterminedContrast QualifyingDesign""".split()
# Same-named types that are other concepts, by crate and path, with the reason. Never a gym type's second home.
EXEMPT = {("Role", "crates/forl-registry/src/schemas/data.rs"): "the workforce roles.toml row (§23), not the seat role"}
# Types this crate must never declare (they are forl-types' and forl-claim's).
FOREIGN = {"KnowledgeState": "forl-claim", "SeatId": "forl-types", "SeatScope": "forl-types", "AccessClass": "forl-types",
           "ClockDecl": "forl-types", "DesignId": "forl-types", "AttributionColumns": "forl-arena",
           "ActionCondition": "forl-claim", "TagId": "forl-types", "WorldIndex": "forl-types", "ForecastRegistrationId": "forl-claim"}
defn = re.compile(r"^\s*(?:pub(?:\([a-z:]+\))?\s+)?(?:struct|enum|type|trait)\s+([A-Z][A-Za-z0-9]*)\b", re.M)
homes = {}
for path in sorted(pathlib.Path("crates").glob("*/src/**/*.rs")):
    for name in defn.findall(path.read_text(encoding="utf-8")):
        homes.setdefault(name, []).append(str(path))
problems, exempted = [], []
for t in TYPES:
    found = homes.get(t, [])
    mine = [p for p in found if p.startswith("crates/forl-gym-contract/")]
    others = [p for p in found if not p.startswith("crates/forl-gym-contract/")]
    if len(mine) != 1:
        problems.append(f"{t}: {len(mine)} definitions in forl-gym-contract")
    for p in others:
        if (t, p) in EXEMPT:
            exempted.append({"type": t, "path": p, "reason": EXEMPT[(t, p)]})
        else:
            problems.append(f"{t}: second definition at {p}")
for t, home in FOREIGN.items():
    for p in homes.get(t, []):
        if p.startswith("crates/forl-gym-contract/"):
            problems.append(f"{t} (home {home}) re-declared at {p}")
result = {"types": len(TYPES), "exempted": exempted, "problems": problems}
json.dump(result, open(sys.argv[1], "w", encoding="utf-8"), indent=1, sort_keys=True)
print(json.dumps(result, sort_keys=True))
sys.exit(1 if problems else 0)
PY
S4=$?
[ "$S4" -eq 0 ] || fail 4 "the single-home scan: $(cat "$OUT/scan.txt")"
echo "step 4: $(cat "$OUT/scan.txt")"
record 4 single_home_scan "$([ "$S4" -eq 0 ] && echo 0 || echo 4)" "$T" \
  "{\"sources\": \"crates/*/src/**/*.rs\"}" "{\"scan\": \"$(b3 "$OUT/scan.json")\"}" -

"$XTASK" digest "$OUT"/e2e.jsonl "$OUT"/lint_deps_live.jsonl "$OUT"/lint_deps_planted.jsonl "$OUT"/test_bd_140.txt \
  "$OUT"/test_doc.txt "$OUT"/ids.txt "$OUT"/scan.json "$FIX"/m0.toml "$FIX"/m0_reseed.toml Cargo.lock 2>&1 | scrub > "$OUT/digests.txt"
if [ "$FAILED" -ne 0 ]; then
  echo "bd_140: failed at step $FAILED on $TRIPLE; evidence in $OUT" >&2
  exit "$FAILED"
fi
echo "bd_140: all four steps pass on $TRIPLE; evidence in $OUT"
