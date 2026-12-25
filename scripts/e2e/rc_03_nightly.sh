#!/usr/bin/env bash
# RC-03.2 end to end: what the nightly run says about commits that reached main without a receipt, and about what the owner's records gained.
#
#   rc_03_nightly.sh CLONE FOLDER
#
# CLONE is a clean clone of this repository that nothing else uses, on a commit that has the push gate. FOLDER must not exist yet. Two commits are
# made on that one, off any branch: one that nobody judged, and one that adds an owner's ruling, a slow program and a replaced test. The nightly run
# is asked about them with the clone's real `xtask`, first without receipts, then with one that has waited for 30 hours, and then with two good ones.
#
# Exit 0 if every answer is right, 8 if not, 5 if something cannot be built, 9 if it was called wrongly.
set -uo pipefail
[ $# = 2 ] || { echo "usage: rc_03_nightly.sh CLONE FOLDER" >&2; exit 9; }
cd "$1" || exit 9
[ ! -e "$2" ] || { echo "rc_03: $2 exists" >&2; exit 9; }
mkdir -p "$2" || exit 9
folder=$(cd "$2" && pwd)
[ -z "$(git status --porcelain)" ] || { echo "rc_03: the clone is not clean" >&2; exit 9; }
head=$(git rev-parse HEAD)
who=(-c user.name=rc-03 -c user.email=rc-03@localhost)
wrong=0

expect() {
  local code=$1 what=$2 said got
  shift 2
  said=$(python3 -B scripts/gate/nightly.py "$folder" --only receipts 2>&1)
  got=$?
  [ $got = "$code" ] || { echo "WRONG: $what: exit $got, not $code"; wrong=$((wrong + 1)); }
  for text in "$@"; do
    if grep -qF -- "$text" <<< "$said"; then
      echo "ok: $what: \"$text\""
    else
      echo "WRONG: $what: nothing says \"$text\""
      tail -n 12 <<< "$said"
      wrong=$((wrong + 1))
    fi
  done
}

receipt() {
  git "${who[@]}" notes --ref=forl-gate add -f -m "{\"verdict\":\"$2\",\"host\":\"e2e\",\"at\":$(($(date +%s) - $3 * 3600))}" "$1" 2> /dev/null || exit 5
}

git checkout -q --detach "$head"
git "${who[@]}" commit -q --allow-empty -m "no-bead: nobody judged this one" || exit 5
first=$(git rev-parse HEAD)
printf '\n# push-gate: forl-warrant/bd_082\n[[planted]]\nid = "ADR-PLANTED"\n' >> registries/owner_rulings.toml
python3 -I -B -c '
import pathlib
path = pathlib.Path("xtask/push_gate.toml")
text = path.read_text()
assert text.count("[slow]\n") == 1
path.write_text(text.replace("[slow]\n", "[slow]\n\"forl-warrant/bd_082\" = \"planted\"\n"))' || exit 5
git "${who[@]}" commit -q -a -m "no-bead: what the owner and the gate gained

replaces-test: forl-warrant/bd_082::old => forl-warrant/bd_082::new" || exit 5
second=$(git rev-parse HEAD)
echo "{\"tip\": \"$head\", \"at\": $(($(date +%s) - 50 * 3600)), \"results\": {}}" > "$folder/last.json"

expect 8 "without receipts" "receipt ${first:0:12}: no receipt" "receipt ${second:0:12}: no receipt" "no night ran for 50 hours" \
  'registries/owner_rulings.toml: id = "ADR-PLANTED"' 'xtask/push_gate.toml: "forl-warrant/bd_082" = "planted"' \
  "replaces-test: forl-warrant/bd_082::old => forl-warrant/bd_082::new"
receipt "$first" pass 2
receipt "$second" open 30
expect 8 "one that waits for 30 hours" "1 red of 2" "receipt ${second:0:12}: open for 30 hours"
receipt "$second" open 3
expect 0 "one that waits for 3 hours" "0 red of 2"

git checkout -q --detach "$head"
echo "wrong answers: $wrong"
[ $wrong = 0 ] || exit 8
