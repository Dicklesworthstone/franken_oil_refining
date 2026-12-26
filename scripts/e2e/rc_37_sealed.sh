#!/usr/bin/env bash
# RC-37 end to end: a program that is no part of FORL finds out over pipes how active a sealed catalyst is.
#
#   rc_37_sealed.sh OUT [MONTH] [DAYS]
#
# The player below knows only what `refinery_month help` prints. It plays month MONTH (1) for DAYS (10) with a catalyst that nobody knows before the
# end. It asks the book two questions, reads the lab's sulfur each morning, and shifts the hydrotreater's inlet by its own arithmetic. Writes the lines
# of the month to OUT/<triple>/sealed.jsonl.
#   It passes if the commitment came first and the truth at the end belongs to it, the diesel was good enough from the fourth morning on, every month
# closes to the last atom and joule, and nobody passed the ceiling.
#
# Exit 0 if it passes, 8 if not.
set -euo pipefail
cd "$(dirname "$0")/../.."
[ $# -ge 1 ] || { echo "usage: rc_37_sealed.sh OUT [MONTH] [DAYS]" >&2; exit 9; }
triple=$(rustc -vV | sed -n 's/^host: //p')
exec python3 -I - "$1/$triple" "${2:-1}" "${3:-10}" <<'EOF'
import json, math, pathlib, subprocess, sys

out, month, days = pathlib.Path(sys.argv[1]), sys.argv[2], int(sys.argv[3])
out.mkdir(parents=True, exist_ok=True)
command = ["cargo", "build", "--release", "--locked", "-q", "-p", "forl-world", "--message-format=json", "--example=refinery_month"]
built = subprocess.run(command, stdout=subprocess.PIPE, text=True, check=True).stdout.splitlines()
PROGRAM = next(item["executable"] for item in map(json.loads, built) if item.get("executable"))
FLOWS = "1000/1000/1000"
child = subprocess.Popen([PROGRAM, "sealed", "play", month, str(days)], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
lines = []


def hear():
    line = child.stdout.readline()
    if line.startswith("{"):
        lines.append(json.loads(line))
    return bool(line)


def ask(line):
    child.stdin.write(line + "\n")
    child.stdin.flush()
    if line != "done":
        hear()
        return lines[-1]


def heat(setting):
    """The kelvins at the end of a setting."""
    place = max(setting.rfind("+"), setting.rfind("-"))
    return int(setting[place:]) if place > 0 else 0


book = {}
while hear():
    seen = lines[-1]
    if "day" not in seen:
        continue
    if not book:
        # Two questions to the book: what the usual catalyst leaves, and how much less with each kelvin.
        usual, colder = (ask(f"try {FLOWS}{k}")["diesel_sulfur_ppm"] for k in ("", "-7"))
        book = {"usual": usual, "each": math.log(colder / usual) / 7}
    if seen["diesel_sulfur_ppm"] is not None:
        now = heat(seen["set"])
        inlet = round(now + math.log(seen["diesel_sulfur_ppm"] / book["usual"]) / book["each"])
        ask(f"run {FLOWS}{max(-11, min(11, inlet)):+d}")
    for name, tons in seen["tank_tons"].items():
        if name != "crude":
            jetty = next(line for line in lines if "jetty_tons_a_day" in line)["jetty_tons_a_day"][name]
            ask(f"sell {name} {int(min(tons, jetty))}")
    ask("done")
child.stdin.close()
code = child.wait()
(out / "sealed.jsonl").write_text("".join(json.dumps(line) + "\n" for line in lines))

mornings = [line for line in lines if "day" in line]
told = next(line for line in lines if "secret" in line)
ends = {line["manager"]: line for line in lines if "manager" in line}
again = subprocess.run([PROGRAM, "sealed", "check", told["secret"]], stdout=subprocess.PIPE, text=True, check=True).stdout
again = json.loads(again.splitlines()[0])
readings = [(line["set"], line["diesel_sulfur_ppm"]) for line in mornings]
print(f"catalyst {told['catalyst']} times as active as the book's; sulfur by morning: {readings}")
print("earned:", json.dumps({name: end["earned_usd"] for name, end in ends.items()}))
late = [ppm for _, ppm in readings[3:] if ppm is not None]
checks = {
    "the program ended well": code == 0,
    "the commitment came before everything else": list(lines[0]) == ["commitment"],
    "the truth at the end belongs to it": told["commitment"] == lines[0]["commitment"],
    "the secret brings the same catalyst and commitment again": (again["catalyst"], again["commitment"]) == (told["catalyst"], told["commitment"]),
    "the catalyst was told once, at the end": sum("catalyst" in line for line in lines) == 1 and lines.index(told) > lines.index(mornings[-1]),
    "no atom and no joule is missing": all(end["missing_nmol"] == end["missing_j"] == 0 for end in ends.values()),
    "from the fourth morning on the diesel is good enough": bool(late) and max(late) <= 2000,
    "every planner had a plan every morning": all(end["unplanned"] == 0 for end in ends.values()),
    "nobody passed the ceiling": all(end["earned_usd"] <= end["most_usd"] for end in ends.values()),
}
problems = [check for check, holds in checks.items() if not holds]
print("problems: " + ("none" if not problems else "; ".join(problems)))
sys.exit(8 if problems else 0)
EOF
