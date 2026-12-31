#!/usr/bin/env bash
# BD-043 end to end: the three parts of forl-qty together, and the arm `qty` of G-SUB-RESOLVE. No mocks: the parts' own
# scripts run again on this tree, on the core closure that BD-281 selected.
#
# Steps:
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN; absent -> 919, exit 2), the commit is
#      known in full, and BD-281 selected the direct path to FrankenSim for this tree's franken-stack.lock (otherwise exit 2)
#   2  bd_043_1_qty_core.sh, bd_043_2_volume_bases.sh and bd_043_3_amounts_money.sh hold, and leave their own evidence
#   3  each case that the bead names was run and holds, by the table in bd_043_qty.py
#   4  the arm: nothing but forl-qty reaches fs-qty, the crossing to its types and back holds, and both hosts have the same
#      digests. The rule is tried on planted hosts before anything runs. While the other host's folder is not here it says
#      Pending, and that is no failure of this run
#   5  `xtask check-forl-claims --import` takes the arm's records into a copy of registries/gate_runs.toml. Only then does
#      gate.jsonl get its last row, without which no host counts
# Output: $FORL_BD043_OUT/<host triple>/ (default evidence/BD-043/<triple>/): tests.txt, cases.jsonl, golden_digests.txt,
# gate.jsonl, run_g_sub_resolve_qty.json (made again when the other host's folder arrives) and digests.txt, which leaves
# that verdict out. Exit 0 only if every step holds, otherwise the number of the first one that does not (9: the script
# itself failed).
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  if [ -z "${!v:-}" ]; then
    echo "bd_043: step 1: 919: the job budget is undeclared ($v unset); refusing (§72.2 rule 8)" >&2
    exit 2
  fi
done
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
[ -n "$TRIPLE" ] || { echo "bd_043: step 1: rustc -vV gave no host triple" >&2; exit 2; }
REVISION=${FORL_SOURCE_COMMIT:-$(git rev-parse HEAD 2>/dev/null || echo unknown)}
[[ $REVISION =~ ^[0-9a-f]{40}$ ]] || { echo "bd_043: '$REVISION' is no commit; name it in FORL_SOURCE_COMMIT" >&2; exit 2; }
export FORL_SOURCE_COMMIT=$REVISION
exec python3 -I -B scripts/e2e/bd_043_qty.py "$TRIPLE" "$REVISION" "$FORL_JOB_CORES"
