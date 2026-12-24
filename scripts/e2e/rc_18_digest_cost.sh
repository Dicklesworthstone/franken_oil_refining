#!/usr/bin/env bash
# RC-18 end to end: what a step saved, and which digests it changed.
#
#   rc_18_digest_cost.sh OUT --step constants|reuse|encoder|history --before COMMIT [--after COMMIT] [--rounds 5] [--days 360]
#
#   1  builds the standing plant of RC-12.1 at both commits, each in a clone below OUT
#   2  compares every digest, tag and value, that a fixed run makes at three plant sizes, from the building of the plant on. A commit from before
#      RC-18.3 begins its list later; the script changes these lines in its clone of it. A step may only add or change digests under the tags
#      that it is known to touch (`FREE` in the .py file)
#   3  times an hour, the two builds in turn
#   4  `history` only: both builds run the later commit's season program. Plays a year with an operator who tries anything, one with a calendar
#      and one who does nothing, and prints for each month the digests, the hashed bytes and the allocated bytes of an hour. Hashed bytes may not
#      grow, and allocated bytes at most like the logarithm of the hours. Digests may not grow with the two who do the same every month. With the
#      first one they do, in the old build as well: its moves differ from month to month. Its year runs again with debug assertions, which make
#      each history's digest again from its entries. For Linux with glibc and a C compiler.
#
# OUT gets digests.csv, times.csv and months-*.csv. The build folders go below CARGO_TARGET_DIR if that is set. Times are of this computer.
# Exit 0 only if every step passes, otherwise the number of the failed step.
set -euo pipefail
exec python3 -I "$(dirname "$0")/rc_18_digest_cost.py" "$@"
