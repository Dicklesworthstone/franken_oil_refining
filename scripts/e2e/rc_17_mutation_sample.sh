#!/usr/bin/env bash
# RC-17 end to end: would the tests notice an error in the exact accounting?
#
#   rc_17_mutation_sample.sh OUT [--each 100] [--seed 20261223] [--workers 6] [--read TABLE] [--only ID,ID] [--at FILE:LINE:COLUMN,...]
#                            [--tests-of CRATE] [--limit SECONDS]
#
# Draws 100 places in the sources of forl-balance, forl-stream and forl-tankage each, changes one token at one place at a time, and runs the
# crate's own tests, then those of the crates that use it, until a test fails that passed before. The draw is written to OUT/draw.json and
# OUT/order.csv before anything runs. Then the unchanged tree is tested, and its own failures are listed. A change that does not compile is no
# fault, and the next one of the draw takes its place.
#
# With --at there is no draw: the faults are at these places. With --tests-of only that crate's tests run. A stage of tests that takes longer
# than --limit (1,200 s) is stopped with all that it started, and counts as caught.
#
# Files are changed only in clones below OUT, never in this checkout. Each clone has a build folder of its own, below CARGO_TARGET_DIR if that
# is set. An interrupted run goes on where it stopped. Writes OUT/mutants.csv and prints the share that survived, with an exact 95% bound.
# TABLE says what a reader made of the survivors: `equivalent` ones are left out of the share, all others count as survived.
#
# Exit 0 if every survivor has been read, 8 if not, 1 if it cannot run.
set -euo pipefail
exec python3 -I "$(dirname "$0")/rc_17_mutation_sample.py" "$@"
