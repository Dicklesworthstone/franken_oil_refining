#!/usr/bin/env bash
# BD-004 end to end: archive the 2011 Petroleum Refinery ICR, Components 1-4 (SRC:EPA-21, SRC:EPA-22), as snapshot
# WK0-01. Then extract every Access table to canonical CSV, qualified only where extractor A (mdb-reader) and
# extractor B (Jackcess) agree cell for cell. Real bytes from epa.gov and regulations.gov; no mocks.
#
# Steps (bead BD-004, "End-to-end scripts"):
#   1    the declared budget is checked by every command (absent: 919, exit 2)
#   2-4  capture: page index, terms page, every listed component file; content-addressed files and manifest; the
#        per-component counts; row WK0-01 and evidence/BD-004/raw_capture.json, written before any extractor runs;
#        the raw files are re-hashed against the manifest
#   5-6  extract: A and B, each in its own process under its budget; diff cell for cell; the disagreement list; only
#        qualified CSVs are appended, each under its source's part; everything is re-hashed
#   6a   crash path on the same real bytes: B's wall time is set to 0 so the budget guard stops it. This runs against a
#        copy of the registry taken right after step 4. It asserts the raw capture receipt and that copy's row are
#        unchanged, and that no CSV is listed or marked verified
#   7    the named check, "archive manifest and extraction evidence check" (terms snapshot, rights link, counts)
#
# Required environment:
#   FORL_ARCHIVE_INTAKE   operator-owned, non-scratch intake (refused under $BIG_SCRATCH, $BUILD_SSD or a temp dir)
#   FORL_MDBREADER_DIR    tools dir with mdb-reader installed by `npm ci --ignore-scripts` from
#                         scripts/archive/mdbreader_extract/package-lock.json (extractor A)
#   FORL_JACKCESS_JAR     jackcess-5.0.4.jar, sha256 19a7494a…bdfbc, from Maven Central (extractor B)
#   FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN   the declared job budget
# Optional: FORL_REGULATIONS_API_KEY (a free api.data.gov key; the public DEMO_KEY allows 10 calls a day),
#           FORL_ICR_RESUME=1 (reuse objects an earlier capture archived, re-hashed first).
# Exit: 0 only when the capture is Captured, every table is qualified or listed, the crash path held and the check
# passed; 2 refused before work; 5 Partial / SourceGone / an incomplete extraction; 8 a changed replay or a mismatch.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2
: "${FORL_ARCHIVE_INTAKE:?set FORL_ARCHIVE_INTAKE to the operator-owned intake}"
: "${FORL_MDBREADER_DIR:?set FORL_MDBREADER_DIR to the extractor A tools dir}"
: "${FORL_JACKCESS_JAR:?set FORL_JACKCESS_JAR to jackcess-5.0.4.jar}"
# FORL_REGISTRY: a side registry, for a run beside another capture (merge after: forl_archive.py merge)
REG=${FORL_REGISTRY:-registries/archive_snapshots.toml}
EV=evidence/BD-004
STAMP=$(date -u +%Y%m%dT%H%M%SZ)
CRASH="tests/.work/bd_004/e2e-crash-$STAMP"

python3 scripts/archive/icr_capture.py capture --intake "$FORL_ARCHIVE_INTAKE" --registry "$REG" --evidence "$EV" \
  ${FORL_ICR_RESUME:+--resume}
cap=$?
if [ "$cap" -eq 2 ]; then exit 2; fi
mkdir -p "$CRASH/evidence" || exit 2
cp "$REG" "$CRASH/registry.toml" && cp "$REG" "$CRASH/registry.before.toml" && cp "$EV/raw_capture.json" "$CRASH/evidence/raw_capture.json" || exit 2

python3 scripts/archive/icr_capture.py extract --intake "$FORL_ARCHIVE_INTAKE" --registry "$REG" --evidence "$EV"
ext=$?

python3 scripts/archive/icr_capture.py extract --intake "$FORL_ARCHIVE_INTAKE" --registry "$CRASH/registry.toml" \
  --evidence "$CRASH/evidence" --b-wall-sec 0 --no-mdbtools-crosscheck
crash_exit=$?
python3 - "$CRASH" "$REG" "$EV" "$crash_exit" <<'PY'
import hashlib, json, os, sys
sys.path.insert(0, "scripts/archive")
import forl_archive as fa
crash, reg, ev, code = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4])
row = next(r for r in fa.load_registry(os.path.join(crash, "registry.toml")) if r["snapshot_id"] == "WK0-01")
same = lambda a, b: open(a, "rb").read() == open(b, "rb").read()
checks = {
    "crash exit 5": code == 5,
    "registry copy unchanged": same(os.path.join(crash, "registry.toml"), os.path.join(crash, "registry.before.toml")),
    "receipt unchanged": same(os.path.join(crash, "evidence", "raw_capture.json"), os.path.join(ev, "raw_capture.json")),
    "row raw-only": row.get("generated_count", 0) == 0 or bool(row.get("extraction")),
    "no new CSV": not any(f["path"].startswith("forl-extract/") for f in row["files"]) or bool(row.get("extraction")),
    "attempt recorded": os.path.isdir(os.path.join(crash, "evidence", "attempts")),
}
print(json.dumps({"crash_path": checks}, sort_keys=True))
sys.exit(0 if all(checks.values()) else 5)
PY
crash=$?

python3 scripts/archive/icr_capture.py check --intake "$FORL_ARCHIVE_INTAKE" --registry "$REG" --evidence "$EV" \
  --output "$EV/check_output.json"
chk=$?

echo "capture_exit=$cap extract_exit=$ext crash_path_exit=$crash check_exit=$chk"
for c in "$cap" "$ext" "$crash" "$chk"; do if [ "$c" -ne 0 ]; then exit "$c"; fi; done
exit 0
