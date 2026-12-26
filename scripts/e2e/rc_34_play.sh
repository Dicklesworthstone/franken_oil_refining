#!/usr/bin/env bash
# RC-34 end to end: a program that is no part of FORL runs the refinery from crude over pipes.
#
#   rc_34_play.sh OUT [MONTH] [DAYS]
#
# The player below knows only what `refinery_month help` prints. It plays month MONTH (1) for DAYS (10) three times: it asks what a few settings
# make, runs the one that is worth most each morning and sells what the jetty takes; it sends the same commands again; and it hangs up halfway.
# Writes the lines of all three months to OUT/<triple>/.
#   It passes if every month ends well and closes to the last atom and joule, the repeated one ends in the same digest, a setting that the
# refinery cannot run was refused in words, and the player did not lose to the manager that always runs as usual.
#
# Exit 0 if it passes, 8 if not.
set -euo pipefail
cd "$(dirname "$0")/../.."
[ $# -ge 1 ] || { echo "usage: rc_34_play.sh OUT [MONTH] [DAYS]" >&2; exit 9; }
triple=$(rustc -vV | sed -n 's/^host: //p')
exec python3 -I - "$1/$triple" "${2:-1}" "${3:-10}" <<'EOF'
import json, pathlib, subprocess, sys

out, month, days = pathlib.Path(sys.argv[1]), sys.argv[2], int(sys.argv[3])
out.mkdir(parents=True, exist_ok=True)
command = ["cargo", "build", "--release", "--locked", "-q", "-p", "forl-world", "--message-format=json", "--example=refinery_month"]
built = subprocess.run(command, stdout=subprocess.PIPE, text=True, check=True).stdout.splitlines()
PROGRAM = next(item["executable"] for item in map(json.loads, built) if item.get("executable"))
USUAL = "1000/1000/1000"
TRIED = [USUAL, "1100/1000/1000", "1000/950/1000", "1150/960/1000", "1000/800/1000"]


def play(name, answer, leave_at=None):
    """One month. `answer` gets a morning and a way to ask, and gives the day's commands. Gives back all lines, all commands and the exit code."""
    child = subprocess.Popen([PROGRAM, "play", month, str(days)], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
    lines, commands = [], []

    def hear():
        line = child.stdout.readline()
        if line.startswith("{"):
            lines.append(json.loads(line))
        return bool(line)

    def ask(line):
        commands.append(line)
        child.stdin.write(line + "\n")
        child.stdin.flush()
        if line != "done":
            hear()
            return lines[-1]

    # The first line and those at the end bring no morning.
    while hear():
        if "day" not in lines[-1] or child.stdin.closed:
            continue
        if lines[-1]["day"] == leave_at:
            child.stdin.close()
            continue
        for line in answer(lines[-1], ask):
            ask(line)
    child.stdin.close()
    (out / f"{name}.jsonl").write_text("".join(json.dumps(line) + "\n" for line in lines))
    return lines, commands, child.wait()


def plans():
    known = {}

    def answer(morning, ask):
        for setting in TRIED:
            if setting not in known:
                known[setting] = ask("try " + setting)
        price = morning["usd_a_ton"]
        makes = {setting: hour["tons_an_hour"] for setting, hour in known.items() if "refused" not in hour}
        best = max(makes, key=lambda setting: sum(tons * price[name] for name, tons in makes[setting].items()))
        yield "run " + best
        for name, tons in makes[USUAL].items():
            sells = int(min(morning["tank_tons"][name], 60 * tons))
            # In two lines, which add up.
            yield f"sell {name} {sells // 2}"
            yield f"sell {name} {sells - sells // 2}"
        yield "done"

    return answer


def repeats(commands):
    said = iter(commands)

    def answer(_, __):
        for line in said:
            yield line
            if line == "done":
                return

    return answer


first, commands, code = play("plans", plans())
codes = [code]
again, _, code = play("again", repeats(commands))
codes.append(code)
left, _, code = play("left", plans(), leave_at=days // 2)
codes.append(code)

ends = [{line["manager"]: line for line in lines if "manager" in line} for lines in (first, again, left)]
for name, end in zip(["plans", "the same commands", "hangs up"], ends):
    print(f"{name}: {end['you']['earned_usd']} dollars in {end['you']['hours']} hours, {end['you']['changes']} changes, world {end['you']['world'][:16]}")
print("the simple managers:", json.dumps({name: end["earned_usd"] for name, end in ends[0].items() if name != "you"}))
cannot = [line for line in first if line.get("setting") == "1000/800/1000"]
print("refused:", cannot[0].get("refused"))
checks = {
    "every program ended well": codes == [0] * 3,
    "no atom and no joule is missing": all(end["missing_nmol"] == end["missing_j"] == 0 for month in ends for end in month.values()),
    "the same commands play the same month": ends[0]["you"] == ends[1]["you"],
    "every morning came": all(sum("day" in line for line in lines) == days for lines in (first, again)),
    "the refinery says why it cannot": "refused" in cannot[0],
    "no command was refused or misunderstood": not any(line.get("refused") for line in first if "day" in line) and not any("error" in line for line in first),
    "the refinery ran on after the player had left": ends[2]["you"]["hours"] > 24 * (days // 2),
    "planning did not lose to doing as usual": ends[0]["you"]["earned_usd"] >= ends[0]["usual"]["earned_usd"],
}
problems = [check for check, holds in checks.items() if not holds]
print("problems: " + ("none" if not problems else "; ".join(problems)))
sys.exit(8 if problems else 0)
EOF
