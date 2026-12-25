#!/usr/bin/env bash
# RC-28 end to end: the same seasons on two hosts of different architecture, compared byte by byte.
#
#   rc_28_two_hosts.sh OUT           play them on this host
#   rc_28_two_hosts.sh OUT OTHER     the same, then compare with OTHER, the folder that the other host wrote
#
# It plays the made-up month by a script and by the planner, returns to 24 saved points of it and plays on, makes two season cards of twenty months
# with all five casts, and plays sixteen random and four planned seasons of 120 days. The outputs hold amounts, money and digests, so two hosts at
# the same commit must write the same bytes. Only the lines `month` of the long seasons hold milliseconds. They are left out.
#
# Writes OUT/<host triple>/: one file for each season or card, `commit`, and `sums.b3` with the BLAKE3 sum of each file. OTHER is such a folder.
#
# Exit 0 if every program ends well and nothing differs, 8 if something differs or fails, 9 for wrong arguments.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 9
[ $# -eq 1 ] || [ $# -eq 2 ] || { echo "usage: rc_28_two_hosts.sh OUT [OTHER]" >&2; exit 9; }
out=$1/$(rustc -vV | sed -n 's/^host: //p')
other=${2:-}
[ -z "$other" ] || [ -f "$other/sums.b3" ] || { echo "rc_28_two_hosts: $other has no sums.b3" >&2; exit 9; }
mkdir -p "$out" || exit 9
commit=${FORL_SOURCE_COMMIT:-$(git rev-parse HEAD)} || exit 9
echo "$commit" > "$out/commit"

programs=(provisional_season provisional_planner provisional_card provisional_endurance)
cargo build -q --release --locked -p forl-world "${programs[@]/#/--example=}" || exit 8
bin=${CARGO_TARGET_DIR:-target}/release/examples
failed=0
keep=cat
play() {
  local name=$1 program=$2
  shift 2
  if "$bin/$program" "$@" | "$keep" > "$out/$name.txt"; then
    echo "$name: $(wc -l < "$out/$name.txt" | tr -d ' ') lines"
  else
    echo "$name: exit $?"
    failed=8
  fi
}
play month provisional_season run
play restored provisional_season restore 24
play planner provisional_planner run 30 500
play card provisional_card all 20 30 8
play weekly-card provisional_card all 20 30 8 weekly
# Eight workers print their seasons in the order in which they end.
steady() { grep -v '^month' | LC_ALL=C sort; }
keep=steady
play random-seasons provisional_endurance runs random 1 16 120 8
play planned-seasons provisional_endurance runs planner 1 4 120 4
(cd "$out" && b3sum -- *.txt) > "$out/sums.b3" || failed=8

if [ -n "$other" ]; then
  [ "$commit" = "$(cat "$other/commit")" ] || { echo "the other host played $(cat "$other/commit"), this one $commit"; failed=8; }
  if diff "$other/sums.b3" "$out/sums.b3"; then
    echo "all $(wc -l < "$out/sums.b3" | tr -d ' ') files are the same as in $other"
  else
    failed=8
  fi
fi
exit "$failed"
