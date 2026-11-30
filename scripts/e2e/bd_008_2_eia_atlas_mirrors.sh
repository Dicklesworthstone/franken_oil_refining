#!/usr/bin/env bash
# BD-008.2 end to end: EIA-25 Energy Atlas petroleum layers. Probe the withdrawn FeatureServer, discover ArcGIS Online
# mirrors under a logged search plan, judge each candidate, freeze the eligible mirrors, and hand BD-008 a child
# manifest for its WK0-05 row. Real answers from services7.arcgis.com, www.arcgis.com and www.eia.gov; no mocks.
#
# Steps (bead BD-008.2, "End-to-end scripts"):
#   1   the declared budget is checked (absent: 919, exit 2)
#   2   probe the FeatureServer/22 route; store each answer's status and body
#   3   write and digest the search plan (scope, queries, cutoff, predicate digest); run the queries; store each page;
#       digest the search log before any selection
#   4   judge each candidate against the cutoff and the four criteria; write eligibility rows (freeze or exclusion)
#   5   freeze each eligible mirror: item, terms, schema, every feature by object id, reconciled with the count
#   6   write the handoff bundle: held manifests per layer kind, a SOURCE_GONE receipt naming the attempted mirrors
#       for every kind without one; then the named check, "mirror eligibility evidence check"
#
# Required environment:
#   FORL_QUARANTINE_INTAKE    the rights-review store (EIA-25 is A/RA {at,tu}: quarantine only, created 0700)
#   FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN   the declared job budget
# Exit: 0 when the check finds no problem (a SOURCE_GONE kind is a recorded outcome, not a failure); 2 refused before
# work; 5 a check problem; 8 a digest mismatch.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2
: "${FORL_QUARANTINE_INTAKE:?set FORL_QUARANTINE_INTAKE to the rights-review store}"
EV=evidence/BD-008.2

python3 scripts/archive/eia_atlas_capture.py capture --quarantine-intake "$FORL_QUARANTINE_INTAKE" --evidence "$EV"
cap=$?
if [ "$cap" -eq 2 ]; then exit 2; fi

python3 scripts/archive/eia_atlas_capture.py check --quarantine-intake "$FORL_QUARANTINE_INTAKE" --evidence "$EV" \
  --output "$EV/check_output.json" >/dev/null
chk=$?

python3 - "$EV/check_output.json" "$EV/handoff.json" "$cap" "$chk" <<'PY'
import json, sys
out, h, cap, chk = json.load(open(sys.argv[1])), json.load(open(sys.argv[2])), int(sys.argv[3]), int(sys.argv[4])
fams = h["families"]
assert set(fams) == {"refinery", "pol_terminal", "pipeline"}, "a family is missing from the handoff"
for k, v in h["kinds"].items():  # X2 #9: each kind has held mirrors or a receipt
    assert v["status"] == "held" and v["mirrors"] or v["status"] == "SOURCE_GONE" and v["receipt"], k
print(json.dumps({"child_status": h["child_status"], "kinds": out["kinds"], "candidates": out["candidates"],
                  "eligible": out["eligible"], "frozen": out["frozen"], "capture_exit": cap, "check_exit": chk,
                  "problems": out["problems"]}, sort_keys=True))
sys.exit(8 if cap == 8 or chk == 8 else (5 if chk or cap else 0))
PY
