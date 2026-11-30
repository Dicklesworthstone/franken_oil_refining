#!/usr/bin/env bash
# BD-012 end to end: archive four terminated or frozen sources as snapshot WK0-09 (one row, a part per source).
# Real bytes from spr.doe.gov, open.canada.ca / data-donnees.ec.gc.ca, data.openei.org / netl.doe.gov and
# www150.statcan.gc.ca; no mocks.
#
# Steps (bead BD-012, "End-to-end scripts"):
#   1   the declared budget is checked (absent: 919, exit 2)
#   2   for ASY-12, CA-26, ASY-15, CA-03 in turn: fetch the terms page, fetch every route object, write the
#       sub-manifest, record the part status (ASY-12 bytes go to the quarantine store only: terms unverified)
#   3   write the ASY-12 and ASY-15 FE-23 licence rows (evidence/BD-012/licence_rows.json)
#   4   build the union manifest and re-hash every object
#   5   write the WK0-09 row and parse it back; then the named check, "WK0-09 per-source manifest and licence-row
#       evidence check"
#
# Required environment:
#   FORL_ARCHIVE_INTAKE       operator-owned, non-scratch intake (refused under $BIG_SCRATCH, $BUILD_SSD or a temp dir)
#   FORL_QUARANTINE_INTAKE    the rights-review store for tu bytes (created 0700; must differ from the intake)
#   FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN   the declared job budget
# Exit (§72.2 rule 4: each source's status recorded is an outcome): 0 when the check finds no problem beyond the
# recorded statuses; 2 refused before work; 8 a digest mismatch.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2
: "${FORL_ARCHIVE_INTAKE:?set FORL_ARCHIVE_INTAKE to the operator-owned intake}"
: "${FORL_QUARANTINE_INTAKE:?set FORL_QUARANTINE_INTAKE to the rights-review store}"
# FORL_REGISTRY: a side registry, for a run beside another capture (merge after: forl_archive.py merge)
REG=${FORL_REGISTRY:-registries/archive_snapshots.toml}
EV=evidence/BD-012

python3 scripts/archive/ca_assay_capture.py capture --intake "$FORL_ARCHIVE_INTAKE" \
  --quarantine-intake "$FORL_QUARANTINE_INTAKE" --registry "$REG" --evidence "$EV"
cap=$?
if [ "$cap" -eq 2 ]; then exit 2; fi

python3 scripts/archive/ca_assay_capture.py check --intake "$FORL_ARCHIVE_INTAKE" --registry "$REG" --evidence "$EV" \
  --output "$EV/check_output.json" >/dev/null
chk=$?

python3 - "$EV/check_output.json" "$cap" "$chk" <<'PY'
import json, sys
out, cap, chk = json.load(open(sys.argv[1])), int(sys.argv[2]), int(sys.argv[3])
other = [p for p in out["problems"] if not p.startswith("status ")]
print(json.dumps({"row_status": out["row_status"], "part_status": out["part_status"], "capture_exit": cap,
                  "check_exit": chk, "problems_beyond_status": other}, sort_keys=True))
sys.exit(8 if cap == 8 or chk == 8 else (5 if other else 0))
PY
