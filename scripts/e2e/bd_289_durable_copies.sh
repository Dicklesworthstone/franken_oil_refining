#!/usr/bin/env bash
# BD-289 end to end: the ten WK0 captures copied from the intake into the two counted durable stores and re-hashed
# there, on the real register and the real stores. No mocks.
#
# Required environment:
#   FORL_MACHINE_ID_SOURCE  the copy machine's declared identity source: macos-platform-uuid | linux-machine-id |
#                           file:PATH (BD-038 compares its own identity digest with the one the receipts record)
#   FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN   the declared job budget (absent: 919 job_budget_undeclared, exit 2)
#
# Steps:
#   1. the budget and the machine identity (exit 2 without them);
#   2. the planted and honest controls (scripts/archive/test_bd_289.py, built fresh under tests/.work/): every planted
#      defect must be refused and the honest copy must pass, or the run stops with exit 8 (INC0);
#   3. `forl_archive.py copy` on registries/archive_snapshots.toml: one row per WK0 # (902 on a second row, before any
#      copy), BD-002's designation with every counted store mounted (506 `scratch_store_designated` or
#      `store_designation_insufficient`, exit 5, before any copy), the intake pre-check (505, exit 8, the row routed to
#      its capture bead), the staged no-replace copy in §49.7 capture order with `tu` parts in each store's owner-only
#      quarantine subtree, and the re-hash from each store (505 exit 8, or 506 exit 5, naming store, snapshot and
#      file). It appends evidence/BD-289/copies.jsonl, writes evidence/BD-289/receipt_<store>.json and appends the
#      counted store ids to each row's `stores`;
#   4. an independent check that only `stores` changed in the register;
#   5. the BLAKE3 of the log and the receipts appended to evidence/BD-289/digests.txt.
#
# Exit: 0 when all ten rows re-hash equal in both stores; otherwise the copy's refusal (2, 5 or 8). A refusal before
# any copy writes nothing; a refusal after copying keeps the log lines that name it and records only the stores that
# re-hashed equal.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2
for v in FORL_MACHINE_ID_SOURCE FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  if [ -z "${!v:-}" ]; then
    if [ "$v" = FORL_MACHINE_ID_SOURCE ]; then
      echo '{"refused": true, "name": "machine_identity_undeclared", "hint": "set FORL_MACHINE_ID_SOURCE (macos-platform-uuid | linux-machine-id | file:PATH)"}'
    else
      echo "{\"refused\": true, \"code\": 919, \"name\": \"job_budget_undeclared\", \"missing\": \"$v\"}"
    fi
    exit 2
  fi
done

stamp="$(date -u +%Y%m%dT%H%M%SZ)-$$"
work="tests/.work/bd_289"
mkdir -p "$work"
controls="$work/controls-$stamp.json"
FORL_BD289_CONTROLS="$controls" python3 scripts/archive/test_bd_289.py
t=$?
if [ "$t" -ne 0 ] || [ ! -s "$controls" ]; then
  echo "bd_289: the planted or honest controls did not behave (test exit $t); a planted defect that passes is INC0" >&2
  exit 8
fi

registry="registries/archive_snapshots.toml"
before="$work/registry-before-$stamp.toml"
cp -p "$registry" "$before" || exit 2
python3 scripts/archive/forl_archive.py copy --registry "$registry" --machine-id-source "$FORL_MACHINE_ID_SOURCE" \
  --log evidence/BD-289/copies.jsonl --receipts evidence/BD-289 --output "$work/copy-$stamp.json"
rc=$?

# only `stores` may change: every other field of every row, and the designation, parse back identical
python3 - "$before" "$registry" <<'PY'
import sys, tomllib
old, new = (tomllib.load(open(p, "rb")) for p in sys.argv[1:3])
strip = lambda t: {r["snapshot_id"]: {k: v for k, v in r.items() if k != "stores"} for r in t.get("snapshot", [])}
if strip(old) != strip(new) or old.get("designation") != new.get("designation"):
    print("bd_289: the register changed outside `stores`", file=sys.stderr)
    sys.exit(8)
grown = {r["snapshot_id"]: r.get("stores", []) for r in new.get("snapshot", [])}
print("stores after the run:", grown)
PY
d=$?
if [ "$d" -ne 0 ]; then
  exit 8
fi

if [ "$rc" -eq 0 ]; then
  { echo "# $stamp"; b3sum evidence/BD-289/copies.jsonl evidence/BD-289/receipt_*.json; } >> evidence/BD-289/digests.txt
fi
echo "controls=$controls copy=$work/copy-$stamp.json copy_exit=$rc"
exit "$rc"
