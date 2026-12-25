#!/usr/bin/env bash
# prepush.sh [COMMIT]: may this commit (HEAD) be pushed to main? Asks `xtask prepush`, built from origin/main, in a clone of its own on a build host.
#
# FORL_GATE_HOSTS, or else `git config --add forl.gateHost`, names the hosts and the gate's folder on each, such as "builder:/data/gate". The first
# one that answers is taken. The folder holds `clone`, a clone of this repository that nothing else uses, and may hold `env` with the host's own
# settings (PATH, CARGO_*). Its build folder is `target`, unless `env` names another.
#
# Exits: 0 it may be pushed; 8 it may not; 6 unverified, because no host could judge it; 2 bad usage. It never builds on this machine.
# A receipt stands as a git note under refs/notes/forl-gate, here and on the host: `git notes --ref=forl-gate show COMMIT`.
set -uo pipefail
say() { echo "prepush: $*" >&2; }
top=$(git rev-parse --show-toplevel) || exit 2
cd "$top" || exit 2
commit=$(git rev-parse --verify --quiet --end-of-options "${1:-HEAD}^{commit}") || { say "no commit ${1:-HEAD}"; exit 2; }
git fetch -q origin main || say "origin does not answer; the last known origin/main is taken"
base=$(git rev-parse --verify --quiet origin/main) || { say "unverified: no origin/main here"; exit 6; }
# One that is on main already is judged on its parent, as it would have been before its push.
if git merge-base --is-ancestor "$commit" "$base"; then
  base=$(git rev-parse --verify --quiet "$commit~1") || { say "unverified: $commit has no parent to stand on"; exit 6; }
  say "$commit is on main already; it is judged on its parent"
fi
[ -z "$(git status --porcelain)" ] || say "the working tree holds more than the commit; only $commit is judged"

ssh=(ssh -o BatchMode=yes -o ConnectTimeout=10)
hosts=${FORL_GATE_HOSTS-$(git config --get-all forl.gateHost)}
export GIT_SSH_COMMAND="${ssh[*]}"
half() { git show "$base:scripts/gate/on_host.sh" 2>/dev/null || git show "$commit:scripts/gate/on_host.sh"; }
for place in $hosts; do
  host=${place%%:*} folder=${place#*:}
  # The receipts travel with the commits, so that each host finds what another one wrote.
  refs=("$commit:refs/gate/$commit" "$base:refs/gate/$base")
  notes=$(git rev-parse --verify --quiet refs/notes/forl-gate) && refs+=("$notes:refs/notes/forl-gate-$notes")
  git push -q "$host:$folder/clone" "${refs[@]}" || { say "$host does not take the commit"; continue; }
  half | "${ssh[@]}" "$host" bash -s -- "$folder" "$base" "$commit"
  code=${PIPESTATUS[1]}
  case $code in
    0 | 8)
      # Another host may have written a receipt since this one was asked, so the two lists are merged.
      seen=refs/notes/forl-gate-on-$(tr -c 'A-Za-z0-9\n' - <<< "$host")
      git fetch -q "$host:$folder/clone" "+refs/notes/forl-gate:$seen" \
        && git -c user.name=forl-gate -c user.email=gate@localhost notes --ref=forl-gate merge -q -s theirs "$seen" \
        || say "the receipt stays on $host"
      exit "$code"
      ;;
    *) say "$host could not judge it (exit $code)" ;;
  esac
done
say "unverified: no host judged $commit (asked: ${hosts:-none is named}). Do not push it"
exit 6
