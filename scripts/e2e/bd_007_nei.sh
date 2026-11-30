#!/usr/bin/env bash
# BD-007 end to end: archive the 2023 National Emissions Inventory point-source files (SRC:EPA-17) as snapshot WK0-04.
# Real bytes from epa.gov and gaftp.epa.gov; no mocks.
#
# Steps (bead BD-007, "End-to-end scripts"):
#   1  the declared budget is checked, a wall-time bound included (absent: 919, exit 2)
#   2  fetch the 2023 NEI supporting-data page and the EPA terms page; derive the scoped list; log
#   3  fetch the facility-process by-region zip, the SMOKE point flat file and the TSD book on gaftp; log every
#      object; read each zip's central directory and CRCs (a truncated transfer is refetched, never recorded)
#   4  content-addressed files and the manifest; row WK0-04 (one part, EPA-17); evidence/BD-007/scoped_list.jsonl
#   5  every object re-hashed (mismatch: exit 8)
#   6  both required point files present and the manifest equal to the scoped list, modulo documented-missing
#      conditional objects (a required object documented missing: Partial, exit 5 with the gap list), and the terms
#      snapshot and rights link present (else exit 5): the named check, "archive manifest evidence check"
#
# Required environment:
#   FORL_ARCHIVE_INTAKE   operator-owned, non-scratch intake (refused under $BIG_SCRATCH, $BUILD_SSD or a temp dir)
#   FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN   the declared job budget
# Outputs: row WK0-04 in registries/archive_snapshots.toml; evidence/BD-007/{capture.jsonl, scoped_list.jsonl,
# manifest.blake3, check_output.json}.
# Exit: 0 Captured and the check passed; 2 refused before work; 5 Partial / SourceGone; 8 a changed replay or a
# digest mismatch.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2
: "${FORL_ARCHIVE_INTAKE:?set FORL_ARCHIVE_INTAKE to the operator-owned intake}"
# FORL_REGISTRY: a side registry, for a run beside another capture (merge after: forl_archive.py merge)
REG=${FORL_REGISTRY:-registries/archive_snapshots.toml}
EV=evidence/BD-007

python3 scripts/archive/nei_capture.py capture --intake "$FORL_ARCHIVE_INTAKE" --registry "$REG" --evidence "$EV"
cap=$?
if [ "$cap" -eq 2 ]; then exit 2; fi

python3 scripts/archive/nei_capture.py check --intake "$FORL_ARCHIVE_INTAKE" --registry "$REG" --evidence "$EV" \
  --output "$EV/check_output.json"
chk=$?

echo "capture_exit=$cap check_exit=$chk"
for c in "$cap" "$chk"; do if [ "$c" -ne 0 ]; then exit "$c"; fi; done
exit 0
