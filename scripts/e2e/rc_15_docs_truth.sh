#!/usr/bin/env bash
# RC-15 end to end: do README.md and AGENTS.md say only what the repository shows?
#
#   rc_15_docs_truth.sh --statements [--output FILE]
#
# --statements is RC-15.1's part: the corrected statements and every repository path, without cargo. The commands in the
# documents are RC-15.2's part and are not run here.
# Exit: 0 every row passes | 8 a row fails | 5 an input is unreadable | 9 usage.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 9
[ "${1:-}" = "--statements" ] || { echo "usage: rc_15_docs_truth.sh --statements [--output FILE]" >&2; exit 9; }
python3 scripts/delivery/docs_truth.py "$@"
