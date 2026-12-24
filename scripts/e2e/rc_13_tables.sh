#!/usr/bin/env bash
# RC-13.2 and RC-13.3 end to end: one table of acceptance criteria against the tracker, the tests, the commits and a test run.
#
#   rc_13_tables.sh TABLE CRATES LOG OUT
#
# CRATES is a list like world,opt; LOG is what `cargo test --workspace` said at the commit that the table describes, which has to be checked out.
# Writes OUT/check.json (the summary) and OUT/rows.jsonl (each row with the commit of each test). Then it plants four faults into copies of the
# table, and each must be found and nothing else: a test that is not in the source, a criterion without a row, a closed bead that the table calls
# open, and a verdict without a test. A fifth copy names a test that is in the source and that the run never passed.
#
# Exit 0 if all of that holds, 8 if not, 9 if it was called wrongly.
set -euo pipefail
[ $# -eq 4 ] && [ -f "$1" ] && [ -f "$3" ] || { echo "usage: rc_13_tables.sh TABLE CRATES LOG OUT" >&2; exit 9; }
root=$(cd "$(dirname "$0")/../.." && pwd)
table=$1 crates=$2 log=$3 out=$4
mkdir -p "$out"
check() { python3 -I "$root/scripts/beads/criterion_tables.py" "$1" "$2" --crates "$crates" --root "$root" --suite "$log"; }
fail() { echo "rc_13: $*" >&2; exit 8; }

check check "$table" > "$out/check.json" || fail "the table has findings"
check rows "$table" | grep '^{"bead"' > "$out/rows.jsonl"
[ "$(wc -l < "$out/rows.jsonl")" -eq "$(grep -vc '^#' "$table")" ] || fail "a row has no line in rows.jsonl"

# planted NAME WHAT AWK: in a copy that AWK makes of the table, the check must end with 8 and say WHAT, once.
planted() {
    local twin="$out/planted.tsv" said code=0
    awk -F'\t' -v OFS='\t' "$3" "$table" > "$twin"
    cmp -s "$table" "$twin" && fail "$1: nothing was planted"
    said=$(check check "$twin" 2>&1 > /dev/null) || code=$?
    [ "$code" -eq 8 ] && [ "$(wc -l <<<"$said")" -eq 1 ] && grep -q "$2" <<<"$said" || fail "$1: exit $code: $said"
    echo "planted: $1: ${said#criterion_tables: }"
}
planted "a test that is not there" "is not in the source" '$3 == "met" && !done { split($4, t, " "); $4 = t[1] "_not_there"; done = 1 } { print }'
planted "a criterion without a row" "no row" '$3 == "met" && !done { done = 1; next } { print }'
planted "a closed bead called open" "and the bead is closed" '$3 == "closed" && !done { $3 = "missing"; done = 1 } { print }'
planted "a verdict without a test" "names no test" '$3 == "met" && !done { $4 = ""; done = 1 } { print }'
gone=$(awk -F'\t' '$3 == "met" { split($4, t, " "); print t[1]; exit }' "$table")
grep -vF "test ${gone##*/*::} ... ok" "$log" > "$out/planted.txt" || true
said=$(python3 -I "$root/scripts/beads/criterion_tables.py" check "$table" --crates "$crates" --root "$root" --suite "$out/planted.txt" 2>&1 > /dev/null) && fail "a test that did not pass went unnoticed"
grep -q "${gone} did not pass in the run" <<<"$said" || fail "a test that did not pass: $said"
echo "planted: a test that did not pass: $gone"
echo "the table holds: $(cat "$out/check.json")"
