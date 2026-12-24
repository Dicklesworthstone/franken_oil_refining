#!/usr/bin/env bash
# RC-14 end to end: the goal register against the plan, the tracker and the gate register, and each planted twin of it.
#
#   rc_14_goal_register.sh OUT
#
# Writes OUT/rows.jsonl (one line for each goal: beads, gates, state, verdict), OUT/table.md (the status table, the same bytes on every host)
# and OUT/planted.txt (what was said about each twin). The twins are copies in OUT/planted.
#
# Exit 0 if the live register is clean and each twin is found and named, 8 if not, 5 if xtask cannot be built, 9 if it was called wrongly.
set -euo pipefail
cd "$(dirname "$0")/../.."
[ $# -eq 1 ] || { echo "usage: rc_14_goal_register.sh OUT" >&2; exit 9; }
mkdir -p "$1"
out=$(cd "$1" && pwd)
[ ! -e "$out/planted" ] || { echo "rc_14: $out/planted is there already; give a new folder" >&2; exit 9; }
mkdir "$out/planted"
xtask=$(cargo build --locked -p xtask --message-format=json | sed -n 's/.*"executable":"\([^"]*\/xtask\)".*/\1/p' | tail -n 1)
[ -x "$xtask" ] || { echo "rc_14: xtask was not built" >&2; exit 5; }

"$xtask" lint goals > "$out/rows.jsonl" || { echo "rc_14: the live register has findings" >&2; exit 8; }
tail -n 1 "$out/rows.jsonl"
"$xtask" lint goals --table > "$out/table.md"
tail -n 1 "$out/table.md"

goals=registries/goals.toml gates=registries/gates.toml issues=.beads/issues.jsonl
wrong=0
: > "$out/planted.txt"
# planted NAME LINT ROW ARGS...: with ARGS the lint must end with 8 and name ROW under LINT.
planted() {
    local name=$1 lint=$2 row=$3 said code=0
    shift 3
    said=$("$xtask" lint goals "$@" 2>&1 > /dev/null) || code=$?
    printf '%s (exit %s)\n%s\n' "$name" "$code" "$said" >> "$out/planted.txt"
    if [ "$code" -eq 8 ] && grep -F "$lint: " <<<"$said" | grep -qw -- "$row"; then
        echo "planted: $name: $lint for $row"
    else
        echo "planted: $name: NOT FOUND (exit $code)" >&2
        wrong=1
    fi
}
# twin FILE NAME COMMAND...: FILE as COMMAND changes it, and it must differ.
twin() {
    local from=$1 to=$out/planted/$2
    shift 2
    "$@" < "$from" > "$to"
    ! cmp -s "$from" "$to" || { echo "rc_14: the twin $to is the original" >&2; exit 8; }
    echo "$to"
}
# Without its row, GOAL-01 is missing although ANTIGOAL-01 is still there.
planted "GOAL-01 has no row" goals/missing-row GOAL-01 --goals "$(twin $goals missing_goal.toml awk '
    /^\[\[goal\]\]$/ { held = 1; next }
    held { held = 0; drop = /"GOAL-01"/; if (!drop) print "[[goal]]" }
    !drop { print }')"
planted "BD-061 left the tracker" goals/unknown-bead GOAL-02 --issues "$(twin $issues no_bead.jsonl grep -v '"external_ref":"BD-061"')"
planted "G-SP-05 left the gate register" goals/unknown-gate GOAL-03 --gates "$(twin $gates no_gate.toml sed 's/"G-SP-05"/"G-SP-95"/')"
planted "BD-151 lost its gate label" goals/gate-without-bead GOAL-03 --issues "$(twin $issues no_label.jsonl sed 's/"gate:G-SP-05"/"gate-was:G-SP-05"/')"
planted "GOAL-02 claims to be scored" goals/overclaimed GOAL-02 \
    --goals "$(twin $goals scored.toml awk '/^id = / { here = /"GOAL-02"/ } here && /^state = / { print "state = \"scored\""; next } { print }')"
planted "the plan has a new goal" goals/missing-row GOAL-14 \
    --plan "$(twin COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md new_goal.md sed 's/^| GOAL-13 |.*/&\n| **GOAL-14** (new) | something else |/')"
[ "$wrong" -eq 0 ] || exit 8
echo "rc_14: the live register is clean, and each of six twins is found and named"
