#!/usr/bin/env bash
# RC-13.1 end to end: which commits name no bead.
#
#   rc_13_commit_links.sh OUT
#
# Needs a clone with its history. It replays the 209 commits that the reality check of 2026-12-22 counted, of which 192 name no BD- bead, and
# writes OUT/replay.jsonl and OUT/replay.txt. Then it makes a copy of the clone in OUT/planted, adds a commit with a bead, one with a reason,
# one with neither and one with an id that does not exist, and sees that exactly the last two are found.
#
# Exit 0 if so, 8 if not, 5 if something cannot be built or read, 9 if it was called wrongly.
set -euo pipefail
cd "$(dirname "$0")/../.."
[ $# -eq 1 ] || { echo "usage: rc_13_commit_links.sh OUT" >&2; exit 9; }
mkdir -p "$1"
out=$(cd "$1" && pwd)
[ ! -e "$out/planted" ] || { echo "rc_13: $out/planted is there already; give a new folder" >&2; exit 9; }
xtask=$(cargo build --locked -p xtask --message-format=json | sed -n 's/.*"executable":"\([^"]*\/xtask\)".*/\1/p' | tail -n 1)
[ -x "$xtask" ] || { echo "rc_13: xtask was not built" >&2; exit 5; }

wrong() { echo "rc_13: $*" >&2; exit 8; }
# The commits since 2026-12-04T06:20-05:00 up to the one that was measured.
exit=0
"$xtask" lint commits 3274025ed45e7fdf04372c52e3cc2d6c69afc060..63608f2 > "$out/replay.jsonl" 2> "$out/replay.txt" || exit=$?
[ "$exit" -eq 8 ] || { tail -n 3 "$out/replay.txt" >&2; wrong "the replay ends with $exit, not with 8"; }
summary=$(tail -n 1 "$out/replay.jsonl")
echo "$summary"
grep -q '"commits":209,' <<<"$summary" || wrong "the replay does not read 209 commits"
grep -q '"without_bd":192[,}]' <<<"$summary" || wrong "the replay does not find 192 commits without a BD- bead"
grep -q 'diagnostic, not allocation' <<<"$summary" || wrong "the lines changed are not marked as a diagnostic"

git clone -q --shared . "$out/planted"
begin=$(git rev-parse HEAD)
save() {
    git -C "$out/planted" -c user.name=Test -c user.email=test@example.invalid -c commit.gpgsign=false commit -q --no-verify --allow-empty -m "$1"
}
planted() {
    "$xtask" lint commits "$begin..HEAD" --root "$out/planted" > "$out/planted.jsonl" 2> "$out/planted.txt"
}
save "A commit for RC-13.1"
save $'A commit for no bead\n\nno-bead: planted by the end-to-end script'
planted || wrong "two good commits are refused: $(cat "$out/planted.txt")"
save "A commit that says nothing"
save "A commit for RC-99999"
if planted; then wrong "two bad commits are let through"; fi
[ "$(grep -c -v 'warning: ' "$out/planted.txt")" -eq 2 ] || wrong "not two findings: $(cat "$out/planted.txt")"
grep -q '"A commit that says nothing" names no bead' "$out/planted.txt" || wrong "the commit without a bead is not named"
grep -q '"A commit for RC-99999" names RC-99999, which the tracker does not know' "$out/planted.txt" || wrong "the unknown id is not named"
echo "planted: two good commits pass, two bad ones are named"
