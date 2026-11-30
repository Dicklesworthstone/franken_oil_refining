#!/usr/bin/env bash
# BD-009 end to end: crawl the CSB completed-investigation corpus (SRC:FED-14) as snapshot WK0-06, then run the
# archive manifest evidence check. Real bytes from csb.gov; no mocks.
#
# Required environment:
#   FORL_ARCHIVE_INTAKE   operator-owned, non-scratch intake directory (refused under $BIG_SCRATCH, $BUILD_SSD or a temp dir)
#   FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN   the declared job budget (absent: 919, exit 2)
#   FORL_VIDEO_BYTE_BUDGET   video bytes to keep, declared before capture (0 keeps video metadata only)
# Exit: 0 Captured | 2 refused before work | 5 Partial or SourceGone | 8 a changed replay or a digest mismatch.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2
: "${FORL_ARCHIVE_INTAKE:?set FORL_ARCHIVE_INTAKE to an operator-owned, non-scratch intake directory}"
: "${FORL_VIDEO_BYTE_BUDGET:?declare FORL_VIDEO_BYTE_BUDGET before capture (0 keeps video metadata only)}"

python3 scripts/archive/csb_crawl.py --intake "$FORL_ARCHIVE_INTAKE" --registry registries/archive_snapshots.toml \
  --evidence evidence/BD-009 --video-byte-budget "$FORL_VIDEO_BYTE_BUDGET"
cap=$?

python3 scripts/archive/forl_archive.py check --snapshot-id WK0-06 --intake "$FORL_ARCHIVE_INTAKE" \
  --registry registries/archive_snapshots.toml --committed evidence/BD-009/manifest.blake3 \
  --output evidence/BD-009/check_output.json
chk=$?

echo "capture_exit=$cap check_exit=$chk"
if [ "$cap" -ne 0 ]; then exit "$cap"; fi
exit "$chk"
