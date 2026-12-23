#!/usr/bin/env bash
# RC-11 end to end: one month, four casts, the same luck.
#
#   rc_11_demo_season.sh --part casts OUT [SEEDS] [DAYS]     (RC-11.1)
#
# casts plays SEEDS (10) months of DAYS (30) days once with each cast, first on one worker and then on eight. Writes to OUT/<triple>/:
# casts.csv (one row for each season: seed, cast, days closed, a digest of everything that came from outside, a digest of the whole season,
# and what the cast earned) and outside.csv (the prices, outages and cargoes of each seed).
#   It passes if the four casts of a seed met byte-identical events from outside, every season ended after DAYS, no two casts of a seed
# ended alike, no two seeds are the same month, and one worker and eight print the same bytes.
#
# Exit 0 if it passes, 8 if not.
set -euo pipefail
cd "$(dirname "$0")/../.."
usage() { echo "usage: rc_11_demo_season.sh --part casts OUT [SEEDS] [DAYS]" >&2; exit 9; }
[ $# -ge 3 ] && [ "$1" = --part ] && [ "$2" = casts ] || usage
triple=$(rustc -vV | sed -n 's/^host: //p')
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
casts = ["idle", "scripted", "planner", "holder"]
months = [rows[k : k + 4] for k in range(0, len(rows), 4)]
for month in months:
    # A hundred million units are a cent of made-up money.
    print(f"seed {month[0]['seed']}: " + ", ".join(f"{row['cast']} {int(row['earned']) / 1e8:+.2f}" for row in month) + " cents")
checks = {
    "a row for every seed and cast": [(row["seed"], row["cast"]) for row in rows] == [(str(seed), cast) for seed in range(1, seeds + 1) for cast in casts],
    "the same events from outside for the four casts": all(len({row["exogenous_digest"] for row in month}) == 1 for month in months),
    "another month for every seed": len({month[0]["exogenous_digest"] for month in months}) == seeds,
    "every cast ends elsewhere": all(len({row["season_digest"] for row in month}) == 4 for month in months),
    "every season is whole": all(row["days"] == days for row in rows),
    "one worker and eight print the same": one == eight,
}
problems = [check for check, holds in checks.items() if not holds]
print("problems: " + ("none" if not problems else "; ".join(problems)))
sys.exit(8 if problems else 0)
EOF
