#!/usr/bin/env bash
# BD-028: fetch FrankenSim at one candidate revision, and each sibling its constellation.lock names at the pinned
# head, into DEST (DEST/frankensim, DEST/<lib>, ...); then clear every write bit outside .git (ADR-022: consume,
# never fork). FrankenSim's workspace path-depends on those siblings, so a leaf crate cannot resolve without them.
#
#   scripts/e2e/bd_028_fetch.sh REV40 DEST       exit 0 fetched; 2 bad arguments; 5 a fetch failed
#   scripts/e2e/bd_028_fetch.sh --writable DEST  restore owner write bits (so a scratch cleaner can remove DEST)
#
# Each repository is fetched at exactly one commit (`git fetch --depth 1 <remote> <sha>`); no branch is followed.
set -euo pipefail

if [ "${1:-}" = --writable ]; then
  [ -d "${2:-}" ] || { echo "bd_028_fetch: no such directory: ${2:-}" >&2; exit 2; }
  chmod -R u+w "$2"
  exit 0
fi
REV=${1:-}
DEST=${2:-}
if ! [[ "$REV" =~ ^[0-9a-f]{40}$ ]] || [ -z "$DEST" ]; then
  echo "usage: bd_028_fetch.sh REV40 DEST | --writable DEST" >&2
  exit 2
fi
mkdir -p "$DEST"

fetch() { # fetch NAME REMOTE SHA
  if [ -e "$DEST/$1" ]; then echo "bd_028_fetch: $DEST/$1 exists; use a fresh DEST" >&2; exit 2; fi
  git init -q "$DEST/$1"
  if ! git -C "$DEST/$1" fetch -q --depth 1 "$2" "$3"; then
    echo "bd_028_fetch: cannot fetch $1 at $3 from $2" >&2
    exit 5
  fi
  git -C "$DEST/$1" -c advice.detachedHead=false checkout -q FETCH_HEAD
  echo "bd_028_fetch: $1 $(git -C "$DEST/$1" rev-parse HEAD)" >&2
}

fetch frankensim https://github.com/Dicklesworthstone/frankensim.git "$REV"
LOCK="$DEST/frankensim/constellation.lock"
[ -r "$LOCK" ] || { echo "bd_028_fetch: FrankenSim at $REV has no constellation.lock" >&2; exit 5; }
# One "lib remote git_head" line per sibling, without jq: the lock writes one library object per line.
sed -n 's/.*"lib": *"\([^"]*\)".*"git_head": *"\([0-9a-f]*\)".*"remote": *"\([^"]*\)".*/\1 \3 \2/p' "$LOCK" > "$DEST/.libs"
[ -s "$DEST/.libs" ] || { echo "bd_028_fetch: no library rows in constellation.lock" >&2; exit 5; }
while read -r lib remote head; do
  case "$remote" in https://github.com/*) ;; *) echo "bd_028_fetch: $lib remote is not a GitHub https URL" >&2; exit 5 ;; esac
  fetch "$lib" "$remote" "$head"
done < "$DEST/.libs"
for d in "$DEST"/*/; do
  find "${d%/}" -path "${d%/}/.git" -prune -o -exec chmod a-w {} +
done
echo "bd_028_fetch: $(wc -l < "$DEST/.libs") siblings fetched; sources read-only" >&2
