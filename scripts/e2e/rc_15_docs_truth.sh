#!/usr/bin/env bash
# RC-15 end to end: README's status block, the paths that the three documents name, and the plan's regeneration steps as AGENTS.md writes them.
#
#   rc_15_docs_truth.sh OUT
#
# Needs a clean clone of the repository with `planning/`. Makes the status block again, which must change nothing, and once more from a tracker
# in which one more item is closed, which must change it. Three planted twins of the documents must each be found: a count that somebody
# changed by hand, a path that is not there, and the block that the changed tracker leaves behind. Then it runs steps 2 to 5 of AGENTS.md's list
# for the plan, word for word, and nothing in the clone may have changed. Step 1 runs too, into OUT; its output is only for a person to copy
# rows from. Step 6 compares the plan with the live tracker's database, which a clone does not have, so it is only looked for.
# Writes OUT/docs.txt.
#
# Exit 0 if all of that holds, 8 if not, 5 if xtask cannot be built, 9 if it was called wrongly or the clone is not clean.
set -euo pipefail
cd "$(dirname "$0")/../.."
[ $# -eq 1 ] || { echo "usage: rc_15_docs_truth.sh OUT" >&2; exit 9; }
mkdir -p "$1"
out=$(cd "$1" && pwd)
[ -z "$(git status --porcelain)" ] || { echo "rc_15: the clone is not clean" >&2; exit 9; }
[ ! -e "$out/planted" ] || { echo "rc_15: $out/planted is there already; give a new folder" >&2; exit 9; }
xtask=$(cargo build --locked -p xtask --message-format=json | sed -n 's/.*"executable":"\([^"]*\/xtask\)".*/\1/p' | tail -n 1)
[ -x "$xtask" ] || { echo "rc_15: xtask was not built" >&2; exit 5; }
: > "$out/docs.txt"
say() { echo "$*" | tee -a "$out/docs.txt"; }
fail() { say "FAILED: $*"; exit 8; }

"$xtask" lint docs > "$out/lint.jsonl" || fail "the documents have findings: $(head -n 3 "$out/lint.jsonl")"
"$xtask" lint docs --write > /dev/null
git diff --quiet || fail "making the block again changed README"
say "the block is fresh, and making it again changes nothing"

# docs NAME: a folder with copies of the three documents.
docs() { mkdir -p "$out/planted/$1"; cp README.md CHANGELOG.md AGENTS.md "$out/planted/$1/"; echo "$out/planted/$1"; }
# found NAME LINT ARGS...: the lint must end with 8 and say LINT, and nothing else.
found() {
    local name=$1 lint=$2 said code=0
    shift 2
    said=$("$xtask" lint docs "$@" 2>&1 > /dev/null) || code=$?
    [ "$code" -eq 8 ] && [ "$(grep -c 'xtask: lint docs: docs/' <<<"$said")" -eq 1 ] && grep -q "$lint: " <<<"$said" || fail "$name: exit $code: $said"
    say "planted: $name: ${said#xtask: lint docs: }"
}
awk '!done && /"external_ref":"BD-/ && /"status":"open"/ { sub(/"status":"open"/, "\"status\":\"closed\""); done = 1 } { print }' .beads/issues.jsonl > "$out/closed.jsonl"
cmp -s .beads/issues.jsonl "$out/closed.jsonl" && fail "no open item to close"
found "one more item is closed" docs/stale-block --docs "$(docs stale)" --issues "$out/closed.jsonl"
"$xtask" lint docs --docs "$out/planted/stale" --issues "$out/closed.jsonl" --write > /dev/null || fail "the block of the changed tracker is not fresh"
cmp -s README.md "$out/planted/stale/README.md" && fail "closing an item does not change the block"
say "closing an item changes the block"

twin=$(docs edited)
awk '/^\| Plan, all phases / { sub(/[0-9]+/, "999") } { print }' README.md > "$twin/README.md"
found "a count changed by hand" docs/edited-block --docs "$twin"
twin=$(docs path)
sed 's/registries\/crates\.toml/registries\/crate.toml/' AGENTS.md > "$twin/AGENTS.md"
found "a path that is not there" docs/missing-path --docs "$twin"
for file in README.md CHANGELOG.md; do
    twin=$(docs "path-$file")
    printf '\n`registries/crate.toml`\n' >> "$twin/$file"
    found "the same in $file" docs/missing-path --docs "$twin"
done

# The command between backticks in a numbered step of AGENTS.md.
step() { grep "^  $1\. " AGENTS.md | grep -oE '`[^`]+`' | tr -d '`' | grep -E '^(python3|\(cd) ' | head -n 1 || true; }
for number in 2 3 4 5; do
    command=$(step "$number")
    [ -n "$command" ] || fail "AGENTS.md has no step $number"
    bash -c "$command" > "$out/step-$number.txt" 2>&1 || fail "step $number, $command: $(tail -n 3 "$out/step-$number.txt")"
    say "step $number: $command"
done
[ -z "$(git status --porcelain)" ] || fail "the steps changed the clone: $(git status --porcelain | head -n 5)"
first=$(step 1)
[ -n "$first" ] || fail "AGENTS.md has no step 1"
bash -c "${first/ OUT/ \"$out/step-1.md\"}" > "$out/step-1.txt" 2>&1 || fail "step 1: $(tail -n 3 "$out/step-1.txt")"
say "step 1: $first"
last=$(step 6)
[ -f "${last#python3 }" ] || fail "step 6, $last, is not there"
say "step 6: $last is there and was not run"
say "nothing in the clone has changed"
