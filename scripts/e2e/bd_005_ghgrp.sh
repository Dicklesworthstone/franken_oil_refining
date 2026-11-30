#!/usr/bin/env bash
# BD-005 end to end: capture GHGRP Subparts Y, C, P and MM for RY2010-RY2023, the EPA-14 files and the EIP FOIA
# RY2024 set as snapshot WK0-02, then run the archive manifest evidence check. Real bytes from data.epa.gov, epa.gov,
# environmentalintegrity.org and Google Drive; no mocks.
#
# Required environment:
#   FORL_ARCHIVE_INTAKE      operator-owned, non-scratch intake for the EPA parts
#   FORL_QUARANTINE_INTAKE   operator-owned, non-scratch quarantine store (mode 0700) for the FOIA part only
#   FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN   the declared job budget (absent: 919, exit 2)
# Exit: 0 Captured | 2 refused before work | 5 Partial | 8 a changed replay or a digest mismatch.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2
: "${FORL_ARCHIVE_INTAKE:?set FORL_ARCHIVE_INTAKE to an operator-owned, non-scratch intake directory}"
: "${FORL_QUARANTINE_INTAKE:?set FORL_QUARANTINE_INTAKE to the operator-owned quarantine store}"

python3 scripts/archive/ghgrp_capture.py --intake "$FORL_ARCHIVE_INTAKE" --quarantine-intake "$FORL_QUARANTINE_INTAKE" \
  --registry registries/archive_snapshots.toml --evidence evidence/BD-005
cap=$?

python3 scripts/archive/forl_archive.py check --snapshot-id WK0-02 --intake "$FORL_ARCHIVE_INTAKE" \
  --registry registries/archive_snapshots.toml --committed evidence/BD-005/manifest.blake3 \
  --output evidence/BD-005/check_output.json
chk=$?

echo "capture_exit=$cap check_exit=$chk"
if [ "$cap" -ne 0 ]; then exit "$cap"; fi
exit "$chk"
