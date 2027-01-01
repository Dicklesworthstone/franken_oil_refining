#!/usr/bin/env bash
# BD-158 end to end: everything that the feature `full` of forl-warrant adds, as one, and the arm `M1` of gate G-WAR-01: nothing that a season makes
# turns into authority at the real site (INV-WAR-3).
#
# Steps:
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN; absent -> 919, exit 2), and the commit is known in full
#   2  the scripts of BD-081 and of the four parts run again on this tree and leave their own evidence, which the gate's record names by its digest
#   3  the tests that carry this bead's criteria pass, each by its name
#   4  three ways from a season to authority are planted, one after the other, in a copy of the tree: exactly the tests that look for it fail
#   5  the arm's record. `xtask check-forl-claims --import` takes it into a copy of registries/gate_runs.toml, in which the runs on file stay as
#      they are. The register itself changes only when the bead is closed
# Usage: scripts/e2e/bd_158_warrant_full.sh [OUT]. OUT is evidence/BD-158 if nothing is said, and BD-081 and the parts have their folders beside it.
# Output: OUT/<host triple>/: what named_tests.py writes, planted.jsonl with what the planted ways did, planted.txt with what cargo said of
# them, and run_g_war_01_m1.json. Exit 0 only if every step holds, otherwise the number of the first one that does not (9: the script failed).
set -euo pipefail
cd "$(dirname "$0")/../.."
exec python3 -I -B scripts/e2e/bd_158_warrant_full.py "${1:-evidence/BD-158}"
