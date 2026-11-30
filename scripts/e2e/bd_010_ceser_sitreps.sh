#!/usr/bin/env bash
# BD-010 end to end: archive DOE CESER's hurricane situation reports (SRC:FED-31) as snapshot WK0-07. Real bytes from
# energy.gov and, for the 2005 range, the Internet Archive (labelled mirror copies); no mocks.
#
# Steps (bead BD-010, "End-to-end scripts"):
#   1   the declared budget is checked (absent: 919, exit 2)
#   2   fetch the hurricane-response index and the energy.gov web policies page (terms)
#   3   fetch each per-event page and its PDFs, following and logging every redirect hop
#   4   read each SitRep's printed issue timestamp from the PDF (pdftotext) into `published`; no inference beyond the
#       printed text (a date alone is a date interval)
#   4a  pre-2017 coverage over the required event ranges (HC-02 Katrina and Rita 2005, HC-10 Harvey 2017): the
#       publisher's archived routes, then the mirror; evidence/BD-010/coverage.json with the HC-02 flag
#   5   evidence/BD-010/sitreps.jsonl (its BLAKE3 enters the manifest) and the manifest; every object re-hashed
#   6   row WK0-07 written and parsed back; then the named check, "CESER SitRep manifest and published-stamp evidence
#       check", which re-reads every stamp from the archived PDFs
#
# Required environment:
#   FORL_ARCHIVE_INTAKE   operator-owned, non-scratch intake (refused under $BIG_SCRATCH, $BUILD_SSD or a temp dir)
#   FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN   the declared job budget
#   pdftotext (poppler) on PATH
# Exit (§72.2 rule 4: a specified status passes): 0 when Captured, Partial or SourceGone is recorded and the check
# finds no problem beyond that status; 2 refused before work; 8 a digest mismatch or a stamp that does not re-read.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2
: "${FORL_ARCHIVE_INTAKE:?set FORL_ARCHIVE_INTAKE to the operator-owned intake}"
command -v pdftotext >/dev/null || { echo "pdftotext (poppler) is required" >&2; exit 2; }
# FORL_REGISTRY: a side registry, for a run beside another capture (merge after: forl_archive.py merge)
REG=${FORL_REGISTRY:-registries/archive_snapshots.toml}
EV=evidence/BD-010

python3 scripts/archive/ceser_capture.py capture --intake "$FORL_ARCHIVE_INTAKE" --registry "$REG" --evidence "$EV"
cap=$?
if [ "$cap" -eq 2 ]; then exit 2; fi

python3 scripts/archive/ceser_capture.py check --intake "$FORL_ARCHIVE_INTAKE" --registry "$REG" --evidence "$EV" \
  --output "$EV/check_output.json" >/dev/null
chk=$?

python3 - "$EV/check_output.json" "$cap" "$chk" <<'PY'
import json, sys
out, cap, chk = json.load(open(sys.argv[1])), int(sys.argv[2]), int(sys.argv[3])
other = [p for p in out["problems"] if not p.startswith("status ")]
print(json.dumps({"row_status": out["row_status"], "capture_exit": cap, "check_exit": chk, "stamps": out["stamps"],
                  "problems_beyond_status": other}, sort_keys=True))
sys.exit(8 if cap == 8 or chk == 8 else (5 if other else 0))
PY
