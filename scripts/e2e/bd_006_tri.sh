#!/usr/bin/env bash
# BD-006 end to end: archive EPA's TRI Basic Data Files and Basic Plus files, RY1987 through RY2024 (SRC:EPA-15), as
# snapshot WK0-03. Real bytes from epa.gov and data.epa.gov; no mocks.
#
# Steps (bead BD-006, "End-to-end scripts"):
#   1  the declared budget is checked (absent: 919, exit 2)
#   2  fetch the Basic Data Files page, the Basic Plus page and the EPA terms page; enumerate the years each lists
#      through RY2024; log
#   3  fetch each year's national Basic Data File and its Basic Plus zip, and the documentation the pages link;
#      probe 2025_US and log its status (the end of the panel, never counted)
#   4  content-addressed files and the manifest; the refinery NAICS query object (PRIMARY NAICS = 324110) and its
#      digest, with the row count and subset digest it yields per year; never applied to the archived bytes
#   5  row WK0-03 with parts EPA-15:BasicData and EPA-15:BasicPlus; every object re-hashed (mismatch: exit 8)
#   6  each part's count equals its page list (else exit 5, naming the missing years or Basic Plus files, with the
#      row recorded Partial), and the terms snapshot and rights link exist (else exit 5). The named check,
#      "archive manifest evidence check", also recounts every archived file's rows against the served count and
#      re-applies the NAICS query to the archived bytes
#
# Required environment:
#   FORL_ARCHIVE_INTAKE   operator-owned, non-scratch intake (refused under $BIG_SCRATCH, $BUILD_SSD or a temp dir)
#   FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN   the declared job budget
# Outputs: row WK0-03 in registries/archive_snapshots.toml; evidence/BD-006/{capture.jsonl, naics_query.json,
# manifest.blake3, check_output.json}.
# Exit: 0 Captured and the check passed; 2 refused before work; 5 Partial / SourceGone; 8 a changed replay or a
# digest mismatch.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2
: "${FORL_ARCHIVE_INTAKE:?set FORL_ARCHIVE_INTAKE to the operator-owned intake}"
# FORL_REGISTRY: a side registry, for a run beside another capture (merge after: forl_archive.py merge)
REG=${FORL_REGISTRY:-registries/archive_snapshots.toml}
EV=evidence/BD-006

python3 scripts/archive/tri_capture.py capture --intake "$FORL_ARCHIVE_INTAKE" --registry "$REG" --evidence "$EV"
cap=$?
if [ "$cap" -eq 2 ]; then exit 2; fi

python3 scripts/archive/tri_capture.py check --intake "$FORL_ARCHIVE_INTAKE" --registry "$REG" --evidence "$EV" \
  --output "$EV/check_output.json"
chk=$?

echo "capture_exit=$cap check_exit=$chk"
for c in "$cap" "$chk"; do if [ "$c" -ne 0 ]; then exit "$c"; fi; done
exit 0
