#!/usr/bin/env bash
# BD-011 end to end: capture the CEC Weekly Fuels Watch workbook with its north/south Region split (SRC:ST-01) as
# snapshot WK0-08, then run the archive manifest evidence check and the Region check from the archived bytes.
# Real bytes from energy.ca.gov; no mocks.
#
# ST-01 has unknown terms (`tu`): this is a quarantine capture only {Fetch, Retain} (FE-37). The intake must be the
# quarantine store, readable by the rights-review role only (mode 0700), never an analysis tenant's intake.
#
# Required environment:
#   FORL_QUARANTINE_INTAKE   operator-owned, non-scratch quarantine directory (refused under $BIG_SCRATCH, $BUILD_SSD or a temp dir)
#   FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN   the declared job budget (absent: 919, exit 2)
# Exit: 0 Captured | 2 refused before work | 5 Partial or SourceGone | 8 a changed replay or a digest mismatch.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2
: "${FORL_QUARANTINE_INTAKE:?set FORL_QUARANTINE_INTAKE to the operator-owned quarantine intake}"
mkdir -p -m 700 "$FORL_QUARANTINE_INTAKE" || exit 2

python3 scripts/archive/cec_capture.py capture --intake "$FORL_QUARANTINE_INTAKE" \
  --registry registries/archive_snapshots.toml --evidence evidence/BD-011
cap=$?

python3 scripts/archive/forl_archive.py check --snapshot-id WK0-08 --intake "$FORL_QUARANTINE_INTAKE" \
  --registry registries/archive_snapshots.toml --committed evidence/BD-011/manifest.blake3 \
  --output evidence/BD-011/check_output.json
chk=$?

python3 scripts/archive/cec_capture.py region-check --intake "$FORL_QUARANTINE_INTAKE" \
  --registry registries/archive_snapshots.toml --output evidence/BD-011/region_check_output.json
reg=$?

echo "capture_exit=$cap check_exit=$chk region_check_exit=$reg"
for c in "$cap" "$chk" "$reg"; do if [ "$c" -ne 0 ]; then exit "$c"; fi; done
exit 0
