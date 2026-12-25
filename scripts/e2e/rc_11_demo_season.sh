#!/usr/bin/env bash
# RC-11 end to end: one month, five casts, the same luck.
#
#   rc_11_demo_season.sh OUT [SEEDS] [DAYS] [weekly]         (RC-11.2, and with `weekly` RC-11.4's month)
#   rc_11_demo_season.sh --part casts OUT [SEEDS] [DAYS]     (RC-11.1)
#
# Without --part it makes the season card from SEEDS (200) months of DAYS (30) days, all five casts. SEEDS can also say from which month to
# which, as in 401-800. It writes to OUT/<triple>/: card.txt,
# seasons.csv (a row for each season) and card.json. Then the planner plays eight of the months again as if it were a sixth cast, and every
# other cast one. It passes if no season was left out, each repeated season ends in the digest that its row gives, which makes the
# difference between two identical casts exactly zero, the rows add up to the card, and the holder does not beat the planner.
#
# casts plays SEEDS (10) months of DAYS (30) days once with each cast, first on one worker and then on eight. Writes to OUT/<triple>/:
# casts.csv (one row for each season: seed, cast, days closed, a digest of the cargoes, outages and prices, a digest of the whole season,
# and what the cast earned) and outside.csv (the prices, outages and cargoes of each seed).
#   It passes if the casts of a seed met byte-identical events from outside, every season ended after DAYS, no two casts of a seed
# ended alike, no two seeds are the same month, and one worker and eight print the same bytes.
#
# Exit 0 if it passes, 8 if not.
set -euo pipefail
cd "$(dirname "$0")/../.."
usage() { echo "usage: rc_11_demo_season.sh OUT [SEEDS] [DAYS] [weekly] | --part casts OUT [SEEDS] [DAYS]" >&2; exit 9; }
triple=$(rustc -vV | sed -n 's/^host: //p')
if [ $# -ge 1 ] && [ "$1" != --part ]; then
  case ${4:-} in '' | weekly) ;; *) usage ;; esac
  exec python3 -I - "$1/$triple" "${2:-200}" "${3:-30}" ${4:+"$4"} <<'EOF'
import csv, json, pathlib, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor

out, months, days, month = pathlib.Path(sys.argv[1]), sys.argv[2], sys.argv[3], sys.argv[4:]
first, last = map(int, months.split("-") if "-" in months else (1, months))
seeds = range(first, last + 1)
out.mkdir(parents=True, exist_ok=True)


def built(*examples):
    """Build the examples and say where the programs are. `cargo run` puts a new copy in place each time, and on a Mac a second run that
    starts during that copy can be killed."""
    command = ["cargo", "build", "--release", "--locked", "-q", "-p", "forl-world", "--message-format=json", *(f"--example={name}" for name in examples)]
    lines = subprocess.run(command, stdout=subprocess.PIPE, text=True, check=True).stdout.splitlines()
    programs = {item["target"]["name"]: item["executable"] for item in map(json.loads, lines) if item.get("executable")}
    return [programs[name] for name in examples]


CARD, = built("provisional_card")


def program(*args):
    return subprocess.run([CARD, *args, *month], stdout=subprocess.PIPE, text=True, check=True).stdout


begin = time.monotonic()
found = {}
for line in program("all", months, days).splitlines():
    if line.startswith("# file "):
        lines = found.setdefault(line.removeprefix("# file "), [])
    else:
        lines.append(line)
took = time.monotonic() - begin
for name, lines in found.items():
    (out / name).write_text("\n".join(lines) + "\n")
print("\n".join(found["card.txt"]))
print(f"{len(seeds)} {'weekly ' if month else ''}months of {days} days, five casts: {took:.0f} s")

rows = list(csv.DictReader(found["seasons.csv"]))
casts = ["idle", "scripted", "planner", "holder", "rule"]
given = {(row["seed"], row["cast"]): row["season_digest"] for row in rows}
again = [(str(seed), "planner") for seed in seeds[:8]] + [(str(first), cast) for cast in casts if cast != "planner"]
with ThreadPoolExecutor(4) as pool:
    digests = list(pool.map(lambda season: program("replay", *season, days).strip(), again))
data = json.loads("\n".join(found["card.json"]))["data"]


def adds_up(comparison):
    ours = [row for row in rows if row["cast"] == comparison["against"]]
    ahead, luck = (sum(float(row[name]) for row in ours) / len(ours) for name in ("planner_less_this_cents", "luck_in_that_cents"))
    return abs(ahead - comparison["difference_cents"]["value"]) < 1e-3 and abs(ahead - luck - comparison["adjusted_cents"]["value"]) < 1e-3


checks = {
    "a row for every seed and cast": [(row["seed"], row["cast"]) for row in rows] == [(str(seed), cast) for seed in seeds for cast in casts],
    "no season was left out": not any(row["left_out"] for row in rows),
    "a repeated season ends in the digest of its row": all(digest and digest == given[season] for season, digest in zip(again, digests)),
    "the rows add up to the card": len(data["comparisons"]) == 4 and all(map(adds_up, data["comparisons"])),
    "the holder does not beat the planner": all(c["adjusted_cents"]["low"] > 0 for c in data["comparisons"] if c["against"] == "holder"),
    "every line of the card says that it is no result": all(line.endswith("| gate_eligible=false") for line in found["card.txt"]),
}
problems = [check for check, holds in checks.items() if not holds]
print("problems: " + ("none" if not problems else "; ".join(problems)))
sys.exit(8 if problems else 0)
EOF
fi
[ $# -ge 3 ] && [ "$2" = casts ] || usage
out=$3/$triple
seeds=${4:-10}
days=${5:-30}
mkdir -p "$out"
for workers in 1 8; do
  cargo run --locked -q -p forl-world --example provisional_casts -- casts "$seeds" "$days" "$workers" > "$out/$workers.txt"
done
exec python3 -I - "$out" "$seeds" "$days" <<'EOF'
import csv, pathlib, sys

out, seeds, days = pathlib.Path(sys.argv[1]), int(sys.argv[2]), sys.argv[3]
one, eight = [(out / f"{workers}.txt").read_text() for workers in (1, 8)]
found = {}
for line in one.splitlines():
    if line.startswith("# file "):
        table = found.setdefault(line.removeprefix("# file "), [])
    else:
        table.append(line)
for name, lines in found.items():
    (out / name).write_text("\n".join(lines) + "\n")
for workers in (1, 8):
    (out / f"{workers}.txt").unlink()
rows = list(csv.DictReader(found["casts.csv"]))
casts = ["idle", "scripted", "planner", "holder", "rule"]
months = [rows[k : k + len(casts)] for k in range(0, len(rows), len(casts))]
for month in months:
    # A hundred million units are a cent of made-up money.
    print(f"seed {month[0]['seed']}: " + ", ".join(f"{row['cast']} {int(row['earned']) / 1e8:+.2f}" for row in month) + " cents")
checks = {
    "a row for every seed and cast": [(row["seed"], row["cast"]) for row in rows] == [(str(seed), cast) for seed in range(1, seeds + 1) for cast in casts],
    "the same events from outside for all casts": all(len({row["exogenous_digest"] for row in month}) == 1 for month in months),
    "another month for every seed": len({month[0]["exogenous_digest"] for month in months}) == seeds,
    "every cast ends elsewhere": all(len({row["season_digest"] for row in month}) == len(casts) for month in months),
    "every season is whole": all(row["days"] == days for row in rows),
    "one worker and eight print the same": one == eight,
}
problems = [check for check, holds in checks.items() if not holds]
print("problems: " + ("none" if not problems else "; ".join(problems)))
sys.exit(8 if problems else 0)
EOF
