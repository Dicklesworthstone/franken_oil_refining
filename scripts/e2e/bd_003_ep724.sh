#!/usr/bin/env bash
# BD-003 end to end: capture STB EP 724 (SRC:FED-25) as snapshot WK0-10, then run the archive manifest evidence check.
# Real bytes from the publisher; no mocks.
#
# Required environment:
#   FORL_ARCHIVE_INTAKE  operator-owned, non-scratch intake directory (refused under $BIG_SCRATCH, $BUILD_SSD or a temp dir)
#   FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN   the declared job budget (absent: 919 job_budget_undeclared, exit 2)
#
# A first run writes the WK0-10 row in registries/archive_snapshots.toml and evidence/BD-003/{capture.jsonl,manifest.blake3}.
# Pass --resume to verify a Partial row and retry only gaps in its archived index.
# A later run after completion is a replay: the Captured row is never rewritten; a supplementary manifest goes to evidence/BD-003/supplementary/.
# Exit: 0 pass | 2 refused before work | 5 incomplete (SourceGone, Partial, missing terms or rights) | 8 digest mismatch or a changed replay.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2
: "${FORL_ARCHIVE_INTAKE:?set FORL_ARCHIVE_INTAKE to an operator-owned, non-scratch intake directory}"

if [[ $# -eq 1 && "$1" == "--supplementary" ]]; then
  exec python3 scripts/archive/ep724_edition.py --intake "$FORL_ARCHIVE_INTAKE" \
    --registry registries/archive_snapshots.toml --evidence evidence/BD-003
fi
if [[ $# -gt 1 || ( $# -eq 1 && "$1" != "--resume" ) ]]; then
  echo "usage: $0 [--resume|--supplementary]" >&2
  exit 2
fi

python3 scripts/archive/forl_archive.py capture "$@" \
  --snapshot-id WK0-10 --source-id FED-25 \
  --index-url https://www.stb.gov/reports-data/rail-service-data/ \
  --terms-url https://www.stb.gov/policies-and-notices/ \
  --mirror-url https://opendata.stb.gov/ \
  --rights-link "Appendix I SRC:FED-25, D10-v2 Rights A/RA (TierA, RedistributableWithAttribution); sources.toml row pending BD-035/BD-375" \
  --intake "$FORL_ARCHIVE_INTAKE" --registry registries/archive_snapshots.toml --evidence evidence/BD-003
cap=$?

python3 scripts/archive/forl_archive.py check --snapshot-id WK0-10 --intake "$FORL_ARCHIVE_INTAKE" \
  --registry registries/archive_snapshots.toml --committed evidence/BD-003/manifest.blake3 \
  --escalate-on 2026-12-24 --output evidence/BD-003/check_output.json
chk=$?

echo "capture_exit=$cap check_exit=$chk"
if [ "$cap" -ne 0 ]; then exit "$cap"; fi
exit "$chk"
