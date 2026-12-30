#!/usr/bin/env bash
# on_host.sh FOLDER BASE COMMIT: the build host's half of prepush.sh. It builds the gate from BASE, which is origin/main, and asks it about COMMIT.
# Where BASE has no gate yet, COMMIT's own is taken, and it says so.
set -uo pipefail
folder=$1 base=$2 commit=$3
say() { echo "prepush: $*" >&2; }
cd "$folder/clone" || exit 5
[ ! -f "$folder/env" ] || . "$folder/env"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$folder/target}" CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_DEV_OVERFLOW_CHECKS=true CARGO_PROFILE_DEV_DEBUG_ASSERTIONS=true
# One caller at a time. The lock belongs to descriptor 9, which this shell and what it leaves behind keep open.
exec 9>> "$folder/lock"
perl -MFcntl=:flock -e 'open(F, ">>&=9") && flock(F, LOCK_EX) or die "lock: $!\n"' || exit 5

for sent in $(git for-each-ref --format='%(refname)' 'refs/notes/forl-gate-*'); do
  git -c user.name=forl-gate -c user.email=gate@localhost notes --ref=forl-gate merge -q -s theirs "$sent" && git update-ref -d "$sent"
done

# In a copied build folder the tests that start a program still start the one of the old folder: its path is compiled into them, and cargo does not
# see that. A new date on their sources has them built again.
if [ "$(cat "$CARGO_TARGET_DIR/forl-gate.at" 2>/dev/null)" != "$CARGO_TARGET_DIR" ]; then
  git grep -lz CARGO_BIN_EXE -- '*.rs' | xargs -0 touch && mkdir -p "$CARGO_TARGET_DIR" && echo "$CARGO_TARGET_DIR" > "$CARGO_TARGET_DIR/forl-gate.at" || exit 5
fi

from=$base
git cat-file -e "$base:xtask/src/prepush.rs" 2>/dev/null || { from=$commit; say "$base has no gate, so $commit judges itself"; }
if [ "$(cat "$folder/gate.of" 2>/dev/null)" != "$from" ]; then
  [ -z "$(git status --porcelain)" ] || { say "the gate's clone is not clean"; exit 5; }
  git checkout -q --detach "$from" && cargo build -q --locked -p xtask && cp "$CARGO_TARGET_DIR/debug/xtask" "$folder/gate.new" \
    && mv "$folder/gate.new" "$folder/gate" && echo "$from" > "$folder/gate.of" || exit 5
fi
# The gate is the job `push` of lanes.toml: it runs within a declared budget and leaves a receipt in $folder/lane. The runner is BASE's too.
if git cat-file -e "$base:scripts/gate/lane.py" 2>/dev/null; then
  mkdir -p "$folder/lane" && git archive "$base" scripts/gate/lane.py scripts/gate/lanes.toml | tar -x -C "$folder/lane" || exit 5
  python3 -B "$folder/lane/scripts/gate/lane.py" run push "$folder/lane" --xtask "$folder/gate" --commit "$commit" --base "$base" --runner "${FORL_RUNNER:-dsr}"
else
  "$folder/gate" prepush "$commit" --base "$base" --root .
fi
code=$?
# What may end later goes on without the caller, who may push. A red end shows in the receipt and in the nightly run.
if [ $code = 0 ] && git notes --ref=forl-gate show "$commit" | grep -q '"verdict":"open"'; then
  nohup "$folder/gate" prepush "$commit" --root . --finish >> "$folder/finish.log" 2>&1 < /dev/null &
fi
exit $code
