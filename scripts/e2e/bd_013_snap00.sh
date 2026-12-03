#!/usr/bin/env bash
# BD-013 end to end: the G-DATA-SNAP-00 arm 00a record over the real register and the real intake. No mocks.
#
# Required environment:
#   FORL_ARCHIVE_INTAKE  the operator-owned, non-scratch intake (a row that names its own intake, such as WK0-08's FE-37
#                        quarantine intake, is read there)
#   FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN   the declared job budget (absent: 919 job_budget_undeclared, exit 2)
#
# Steps:
#   1. the budget;
#   2. the planted controls and the honest control (scripts/archive/test_bd_013.py, built fresh under tests/.work/):
#      every planted defect must be refused and the honest set must pass, or the run stops with exit 8 (INC0);
#   3. the record on registries/archive_snapshots.toml with those results: all ten ids (5 when one is missing), each
#      row's conditions (8 on a count or digest mismatch, 5 on a missing terms snapshot or rights link), at least two
#      counted copies per row under a designation that passes BD-002 (8 on a single copy), no archived byte in a file
#      git tracks (8); then it appends evidence/BD-013/gate_run_00a.toml, archive.jsonl and gate.jsonl, appends their
#      BLAKE3 to evidence/BD-013/digests.txt and regenerates docs/delivery/gates/G-DATA-SNAP-00.md.
# BD-038 appends its 00b receipt to evidence/BD-013/links_00b.jsonl (`xtask archive verify --append-to`); the record
# links it and never writes a 00b verdict itself.
#
# Exit: 0 when the record is written (Pass or the scoped disposition "SOURCE_GONE plus mirror; never fabricate");
# otherwise the record's refusal (2, 5 or 8), and nothing is written.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2
for v in FORL_ARCHIVE_INTAKE FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  if [ -z "${!v:-}" ]; then
    if [ "$v" = FORL_ARCHIVE_INTAKE ]; then
      echo '{"refused": true, "code": 506, "name": "intake_missing", "hint": "set FORL_ARCHIVE_INTAKE to the operator-owned, non-scratch intake"}'
    else
      echo "{\"refused\": true, \"code\": 919, \"name\": \"job_budget_undeclared\", \"missing\": \"$v\"}"
    fi
    exit 2
  fi
done

stamp="$(date -u +%Y%m%dT%H%M%SZ)-$$"
mkdir -p tests/.work/bd_013
controls="tests/.work/bd_013/controls-$stamp.json"
FORL_BD013_CONTROLS="$controls" python3 scripts/archive/test_bd_013.py
t=$?
if [ "$t" -ne 0 ] || [ ! -s "$controls" ]; then
  echo "bd_013: the planted or honest controls did not behave (test exit $t); a planted defect that passes is INC0" >&2
  exit 8
fi

python3 scripts/archive/forl_archive.py record --registry registries/archive_snapshots.toml \
  --intake "$FORL_ARCHIVE_INTAKE" --root . --revision "$(git rev-parse HEAD)" --controls "$controls" \
  --links evidence/BD-013/links_00b.jsonl --out-run evidence/BD-013/gate_run_00a.toml \
  --archive-log evidence/BD-013/archive.jsonl --gate-log evidence/BD-013/gate.jsonl \
  --view docs/delivery/gates/G-DATA-SNAP-00.md --output "tests/.work/bd_013/record-$stamp.json"
rc=$?
if [ "$rc" -eq 0 ]; then
  { echo "# $stamp"; b3sum evidence/BD-013/gate_run_00a.toml evidence/BD-013/archive.jsonl evidence/BD-013/gate.jsonl \
      docs/delivery/gates/G-DATA-SNAP-00.md; } >> evidence/BD-013/digests.txt
fi
echo "controls=$controls record=tests/.work/bd_013/record-$stamp.json record_exit=$rc"
exit "$rc"
