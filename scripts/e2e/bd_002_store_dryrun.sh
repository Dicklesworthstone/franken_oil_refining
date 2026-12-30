#!/usr/bin/env bash
# BD-002 end to end: the designation of the live register and the dry run on the two real stores. No mocks.
#
#   bd_002_store_dryrun.sh FILE [OUT]      FILE is one small file; OUT (evidence/BD-002) gets stores_check.json and dryrun.json
#
# Both stores have to be mounted at the paths that registries/archive_snapshots.toml names, and each has to hold its marker
# `.forl-store-sentinel`. The job declares its budget in FORL_JOB_CORES, FORL_JOB_MEM_GB and FORL_JOB_WALL_MIN (919 without).
#
# Exits: 0 both copies read back equal; 2 no budget or a wrong call; 5 a store is missing, unproved or not enough; 8 a copy or a marker differs.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2
[ $# -ge 1 ] || { echo "usage: $0 FILE [OUT]" >&2; exit 2; }
file=$1 out=${2:-evidence/BD-002}
for need in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  [ -n "${!need:-}" ] || { echo "919 job_budget_undeclared: set $need" >&2; exit 2; }
done
mkdir -p "$out" || exit 5
python3 -B scripts/archive/forl_archive.py stores --registry registries/archive_snapshots.toml --output "$out/stores_check.json" || exit
python3 -B scripts/archive/forl_archive.py dryrun --registry registries/archive_snapshots.toml --file "$file" --output "$out/dryrun.json" \
  --cores "$FORL_JOB_CORES" --mem-gb "$FORL_JOB_MEM_GB" --wall-min "$FORL_JOB_WALL_MIN"
