#!/usr/bin/env bash
# RC-31 end to end: the most that any manager could have earned in each made-up month, and every played season checked against it.
#
#   rc_31_ceiling.sh OUT [SEEDS] [DAYS]
#
# Bounds SEEDS (200) months of DAYS (30) days, plays each with every cast and puts what every season moved into every row of the
# problem. Writes to OUT/<triple>/: ceiling.csv (a row for each season) and shares.csv. Then it plants the three faults: a yield limit that
# is too low, something sold twice, and an element that changed at equal mass. Last it prints the ceiling's lines on a card of the first
# eight months. It passes if every month has a ceiling, no season breaks a row or earns more than its ceiling, the shares follow from the
# rows, each planted fault is caught, and the card's ceilings are those of the rows.
#
# Exit 0 if it passes, 8 if not.
set -euo pipefail
cd "$(dirname "$0")/../.."
[ $# -ge 1 ] || { echo "usage: rc_31_ceiling.sh OUT [SEEDS] [DAYS]" >&2; exit 9; }
triple=$(rustc -vV | sed -n 's/^host: //p')
exec python3 -I - "$1/$triple" "${2:-200}" "${3:-30}" <<'EOF'
import csv, json, pathlib, subprocess, sys, time

out, seeds, days = pathlib.Path(sys.argv[1]), int(sys.argv[2]), sys.argv[3]
out.mkdir(parents=True, exist_ok=True)


def built(*examples):
    """Build the examples and say where the programs are. `cargo run` puts a new copy in place each time, and on a Mac a second run that
    starts during that copy can be killed."""
    command = ["cargo", "build", "--release", "--locked", "-q", "-p", "forl-world", "--message-format=json", *(f"--example={name}" for name in examples)]
    lines = subprocess.run(command, stdout=subprocess.PIPE, text=True, check=True).stdout.splitlines()
    programs = {item["target"]["name"]: item["executable"] for item in map(json.loads, lines) if item.get("executable")}
    return [programs[name] for name in examples]


CEILING, CARD = built("provisional_ceiling", "provisional_card")


def files(program, *args):
    found = {}
    for line in subprocess.run([program, *args], stdout=subprocess.PIPE, text=True, check=True).stdout.splitlines():
        if line.startswith("# file "):
            lines = found.setdefault(line.removeprefix("# file "), [])
        else:
            lines.append(line)
    return found


begin = time.monotonic()
found = files(CEILING, str(seeds), days)
print(f"{seeds} months of {days} days, bounded and played by five casts: {time.monotonic() - begin:.0f} s")
for name, lines in found.items():
    (out / name).write_text("\n".join(lines) + "\n")
rows = list(csv.DictReader(found["ceiling.csv"]))
casts = ["idle", "scripted", "planner", "holder", "rule"]
broken = [row for row in rows if row["first_violated_row"] != "none"]
for row in broken[:10]:
    print(f"month {row['seed']}, {row['cast']}: {row['first_violated_row']}")
bounded = [rows[k : k + len(casts)] for k in range(0, len(rows), len(casts)) if rows[k]["ceiling"] != "no ceiling"]
whole = [[int(month[0]["ceiling"])] + [int(row["contribution"]) for row in month] for month in bounded if all(row["contribution"] for row in month)]
left = sum(month[0] - month[1] for month in whole)
shares = {row["cast"]: float(row["share_of_what_idle_left_to_earn"]) for row in csv.DictReader(found["shares.csv"])}
print("shares of what idle left to earn: " + ", ".join(f"{cast} {share:.1%}" for cast, share in shares.items()))

faults = ["a_yield_limit_too_low_is_caught", "objective_equals_booked", "one_element_changed_at_equal_mass"]
tests = subprocess.run(["cargo", "test", "--locked", "-p", "forl-world", "--test", "rc_31_ceiling", "--", *faults], capture_output=True, text=True).stdout
for fault in faults:
    print(f"planted fault, {fault}: " + ("ok" if f"test {fault} ... ok" in tests else "NOT CAUGHT"))

few = min(seeds, 8)
card = files(CARD, "all", str(few), days)
lines = [line.split(" | ")[0].rstrip() for line in card["card.txt"]]
start = next((k for k, line in enumerate(lines) if "(unscored, synthetic)" in line), None)
print("\n".join(lines[start : start + 6]) if start is not None else "the card has no ceiling")
of_card = {(row["seed"], row["cast"]): (row["ceiling"], row["multipliers_digest"], row["earned"]) for row in csv.DictReader(card["seasons.csv"])}

checks = {
    "a row for every seed and cast": [(row["seed"], row["cast"]) for row in rows] == [(str(seed), cast) for seed in range(1, seeds + 1) for cast in casts],
    "every month has a ceiling": len(whole) == seeds,
    "every season satisfies every row, and its money is what was booked": not broken,
    "no season earns more than its ceiling": all(max(month[1:]) <= month[0] for month in whole),
    "the shares follow from the rows": left > 0
    and all(abs(shares.get(cast, 9) - sum(month[k + 1] - month[1] for month in whole) / left) < 1e-5 for k, cast in enumerate(casts)),
    "the planted faults are caught": all(f"test {fault} ... ok" in tests for fault in faults),
    "the card gives the ceiling": start is not None
    and len(of_card) == len(casts) * few
    and all(of_card[row["seed"], row["cast"]] == (row["ceiling"], row["multipliers_digest"], row["contribution"]) for row in rows[: len(casts) * few]),
}
problems = [check for check, holds in checks.items() if not holds]
print("problems: " + ("none" if not problems else "; ".join(problems)))
sys.exit(8 if problems else 0)
EOF
