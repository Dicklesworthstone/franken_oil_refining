#!/usr/bin/env bash
# RC-01 end to end: does a clean clone of one commit compile, and does every test pass?
#
#   rc_01_main_builds.sh --work DIR [--commit SHA] [--from REPOSITORY] [--jobs N] [--parallel N] [--out DIR]
#
# Runs on a dsr build host or an rch worker, with that host's cargo environment already set. DIR must not hold a clone
# yet; the script deletes nothing.
#   1  a clean clone at the commit
#   2  cargo check --workspace --all-targets --locked
#   3  every test binary and doc test, compared with rc_01_known_failures.json (the failures that RC-02 owns)
#   4  the linefill_dispatch example runs
#   5  the tracked files are unchanged by the run
# Exit: 0 all pass | the failing step's number. Each step prints a JSON line, also kept in OUT/e2e.jsonl; step 3 writes
# one row per binary to OUT/tests.jsonl.
set -uo pipefail
HERE=$(cd "$(dirname "$0")/../.." && pwd) || exit 9
FROM=$HERE COMMIT="" WORK="" JOBS=4 PARALLEL=4 OUT=$HERE/evidence/RC-01
while [ $# -gt 0 ]; do
  case "$1" in
    --work) WORK=$2 ;; --commit) COMMIT=$2 ;; --from) FROM=$2 ;; --jobs) JOBS=$2 ;; --parallel) PARALLEL=$2 ;;
    --out) OUT=$2 ;;
    *) echo "unknown argument $1" >&2; exit 9 ;;
  esac
  shift 2
done
[ -n "$WORK" ] || { echo "--work is required" >&2; exit 9; }
[ -n "$COMMIT" ] || COMMIT=$(git -C "$FROM" rev-parse HEAD) || exit 9
CLONE=$WORK/clone
[ ! -e "$CLONE" ] || { echo "$CLONE exists" >&2; exit 9; }
mkdir -p "$WORK/logs" "$OUT" || exit 9
START=$(date +%s)
step() {  # number, name, exit code, detail
  python3 - "$@" "$COMMIT" "$(( $(date +%s) - START ))" <<'PY' | tee -a "$OUT/e2e.jsonl"
import datetime, json, sys
n, name, code, detail, commit, seconds = sys.argv[1:7]
print(json.dumps({"bead": "RC-01", "test": "scripts/e2e/rc_01_main_builds.sh", "step": int(n), "name": name, "exit": int(code),
                  "ok": code == "0", "detail": detail, "commit": commit, "elapsed_s": int(seconds),
                  "utc": datetime.datetime.now(datetime.UTC).strftime("%Y-%m-%dT%H:%M:%SZ")}, sort_keys=True))
PY
  [ "$3" = 0 ] || exit "$1"
}

git clone -q --no-hardlinks "$FROM" "$CLONE" && git -C "$CLONE" checkout -q --detach "$COMMIT"
step 1 clean_clone $? "$(git -C "$CLONE" rev-parse HEAD 2>/dev/null)"
cd "$CLONE" || exit 1
export FORL_SOURCE_COMMIT=$COMMIT

cargo check --workspace --all-targets --locked -j "$JOBS" > "$WORK/logs/check.log" 2>&1
step 2 cargo_check $? "$(tail -1 "$WORK/logs/check.log" | tr -s ' ' | cut -c1-120)"

python3 scripts/delivery/workspace_tests.py --commit "$COMMIT" --known scripts/e2e/rc_01_known_failures.json \
  --output "$OUT/tests.jsonl" --logs "$WORK/logs/tests" --jobs "$JOBS" --parallel "$PARALLEL" > "$OUT/tally.txt" 2>&1
step 3 workspace_tests $? "$(tail -1 "$OUT/tally.txt")"

cargo run --locked -q -p forl-world --example linefill_dispatch > "$OUT/linefill_dispatch.txt" 2> "$WORK/logs/example.err"
step 4 linefill_dispatch $? "$(wc -l < "$OUT/linefill_dispatch.txt" | tr -d ' ') lines of output"

CHANGED=$(git status --porcelain --untracked-files=no | cut -c4- | tr '\n' ' ')
[ -z "$CHANGED" ]
step 5 tracked_files_unchanged $? "${CHANGED:-none changed}"
