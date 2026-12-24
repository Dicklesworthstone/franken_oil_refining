#!/usr/bin/env bash
# RC-16 end to end: does the stall check see the day on which BET-18's line was crossed?
#
#   rc_16_stall_guard.sh OUT
#
# Takes the tracker as it stood in git before each of three instants and asks `xtask lint wip --stall` about that instant: shortly before
# and shortly after the line fell on 2026-12-18 at 02:26:04Z, and before the owner's rulings ended the stall on 2026-12-22. A fourth row
# asks about now. Writes OUT/stall.csv, and the records to OUT/stall.jsonl.
#   It passes if the first is no stall and the next two are one, with the same last close.
#
# Needs a clone with history. Exit 0 if it passes, 8 if not.
set -euo pipefail
cd "$(dirname "$0")/../.."
[ $# = 1 ] || { echo "usage: rc_16_stall_guard.sh OUT" >&2; exit 9; }
cargo build --locked -q -p xtask
mkdir -p "$1"
exec python3 -I - "$1" "${CARGO_TARGET_DIR:-target}/debug/xtask" <<'EOF'
import csv, datetime, json, pathlib, subprocess, sys

out, xtask = pathlib.Path(sys.argv[1]), sys.argv[2]
now = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def git(*args):
    return subprocess.run(["git", *args], stdout=subprocess.PIPE, text=True, check=True).stdout


rows, records = [], []
for at in ["2026-12-18T02:00:00Z", "2026-12-18T03:00:00Z", "2026-12-22T14:00:00Z", now]:
    commit = git("rev-list", "-1", f"--before={at}", "HEAD", "--", ".beads/issues.jsonl").strip()
    assert commit, f"no tracker before {at}: this needs a clone with history"
    export = out / "issues.jsonl"
    export.write_text(git("show", f"{commit}:.beads/issues.jsonl"))
    done = subprocess.run([xtask, "lint", "wip", "--stall", "--issues", str(export), "--at", at], stdout=subprocess.PIPE, text=True, check=True)
    export.unlink()
    record = json.loads(done.stdout)
    records.append(record)
    closure = record["blocker_closure"]
    rows.append([at, commit[:12], record["state"], record["last_close"], record["days"], closure["beads"], closure["open"], len(record["closes"])])

(out / "stall.jsonl").write_text("".join(json.dumps(record) + "\n" for record in records))
with open(out / "stall.csv", "w", newline="") as file:
    writer = csv.writer(file, lineterminator="\n")
    writer.writerow(["at", "tracker_of_commit", "state", "last_close", "days", "closure", "open", "closes_in_14_days"])
    writer.writerows(rows)
print((out / "stall.csv").read_text(), end="")
states = [row[2] for row in rows[:3]]
passed = states == ["moving", "stalled", "stalled"] and {row[3] for row in rows[:3]} == {"2026-12-04T02:26:04Z"}
print("problems: " + ("none" if passed else f"{states}"))
sys.exit(0 if passed else 8)
EOF
