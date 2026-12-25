#!/usr/bin/env bash
# RC-13.4 end to end: a program that is no part of FORL plays the made-up month over pipes.
#
#   rc_13_play.sh OUT [SEED] [DAYS]
#
# The player below knows only the lines that provisional_play writes. It plays month SEED (7) for DAYS (10) four times: it sells what the
# gauges show; it sends the commands of the replay line; from the fourth fifth of the month on it says nothing any more, with a limit of one
# second for each round; and it hangs up in the middle. Writes the lines of all four seasons to OUT/<triple>/.
#   It passes if every season reaches its last day, the replayed one ends in the same digest and earns the same, no command was refused, each
# silent round took about its second, and no season earned more than the ceiling of its month.
#
# Exit 0 if it passes, 8 if not.
set -euo pipefail
cd "$(dirname "$0")/../.."
[ $# -ge 1 ] || { echo "usage: rc_13_play.sh OUT [SEED] [DAYS]" >&2; exit 9; }
triple=$(rustc -vV | sed -n 's/^host: //p')
exec python3 -I - "$1/$triple" "${2:-7}" "${3:-10}" <<'EOF'
import json, pathlib, subprocess, sys, time

out, seed, days = pathlib.Path(sys.argv[1]), sys.argv[2], int(sys.argv[3])
out.mkdir(parents=True, exist_ok=True)
command = ["cargo", "build", "--release", "--locked", "-q", "-p", "forl-world", "--message-format=json", "--example=provisional_play"]
built = subprocess.run(command, stdout=subprocess.PIPE, text=True, check=True).stdout.splitlines()
PROGRAM = next(item["executable"] for item in map(json.loads, built) if item.get("executable"))


def play(name, seconds, answer, quiet_from=None, leave_at=None):
    """One season. `answer` turns a wake into commands. Gives back every line, how long each silent round took, and the exit code."""
    child = subprocess.Popen([PROGRAM, seed, str(days), str(seconds)], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)
    lines, waits = [], []

    def hear():
        line = child.stdout.readline()
        if line:
            lines.append(json.loads(line))
        return bool(line)

    hear()
    since = None
    while hear():
        now = time.monotonic()
        if since is not None:
            waits.append(now - since)
            since = None
        if lines[-1]["t"] != "round":
            continue
        hour = lines[-1]["wakes"][0]["hour"]
        if leave_at is not None and hour >= leave_at:
            if not child.stdin.closed:
                child.stdin.close()
            continue
        if quiet_from is not None and hour >= quiet_from:
            since = now
            continue
        for wake in lines[-1]["wakes"]:
            for line in answer(wake):
                child.stdin.write(line + "\n")
                child.stdin.flush()
                hear()
    if not child.stdin.closed:
        child.stdin.close()
    (out / f"{name}.jsonl").write_text("".join(json.dumps(line) + "\n" for line in lines))
    return lines, waits, child.wait()


def sells(wake):
    """The full rate from the first hour on, and three quarters of whatever the gauges show."""
    to = wake["to"]
    if to == "planner-1@0":
        yield f"{to} set-rate 120000"
    if to.startswith("scheduler-1"):
        for tank in (3, 4):
            seen = wake["readings"].get(f"tank-{tank}-mass")
            if seen and seen["mg"]:
                yield f"{to} ship {tank} 3 cite={seen['cite']}"
    yield f"{to} done"


def last(lines, kind):
    return [line for line in lines if line["t"] == kind][-1]


first, _, code = play("sells", 60, sells)
codes = [code]
commands = last(first, "replay")["commands"]
again, _, code = play("again", 60, lambda wake: [line for line in commands if line.split()[0] == wake["to"]])
codes.append(code)
quiet, waits, code = play("quiet", 1, sells, quiet_from=days * 24 * 4 // 5)
codes.append(code)
left, _, code = play("left", 60, sells, leave_at=days * 12)
codes.append(code)

ends = [last(lines, "end") for lines in (first, again, quiet, left)]
for name, end in zip(["sells", "the same commands", "falls silent", "hangs up"], ends):
    print(f"{name}: {end['earned_cents']:.2f} cents, ceiling {end['ceiling_cents']}, season {end['season_digest'][:16]}")
print("the casts:", json.dumps(ends[0]["the_casts_cents"]))
print(f"silent rounds: {len(waits)}, {min(waits):.2f} to {max(waits):.2f} s")
silent = [line for line in last(quiet, "replay")["commands"] if line.endswith(" silent")]
checks = {
    "every program ended well": codes == [0] * 4,
    "every season reached its last day": all(end["days"] == days for end in ends),
    "the same commands play the same season": ends[0]["season_digest"] == ends[1]["season_digest"] and ends[0]["earned_cents"] == ends[1]["earned_cents"],
    "no command was refused": not any(line["t"] in ("refused", "unknown") for lines in (first, again, quiet, left) for line in lines),
    "a silent round takes its second": len(waits) >= 2 and all(0.9 < wait < 3 for wait in waits),
    "silence stands in the record": len(silent) >= len(waits),
    "nobody beats the ceiling": all(end["ceiling_cents"] is not None and end["earned_cents"] < end["ceiling_cents"] for end in ends),
}
problems = [check for check, holds in checks.items() if not holds]
print("problems: " + ("none" if not problems else "; ".join(problems)))
sys.exit(8 if problems else 0)
EOF
