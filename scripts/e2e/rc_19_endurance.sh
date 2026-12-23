#!/usr/bin/env bash
# RC-19 end to end: years of a made-up plant under an operator who does whatever comes to mind, checked every hour.
#
#   rc_19_endurance.sh OUT [SEEDS] [DAYS] [WORKERS]
#
# Plays SEEDS (320) seasons of DAYS (365) days with the random operator, as many of the bare plant alone, and ten each that are idle, on a
# calendar, planned and held. WORKERS (all processors) seasons run at once. Each season is a file in OUT/<triple>/rows/, so a run that was
# interrupted goes on where it stopped; rows of another program are refused. A season that stops is cut down to its shortest list of moves
# in OUT/<triple>/stops/. Then it plants the faults: one grain stolen from each load, and every book too small. Last it says what an hour
# copies and digests in the first month and in the last one. Writes seasons.tsv (all rows), summary.txt and cost.csv.
#
# It passes if no season stops, every move of the season met the fate that the rules give it, every refusal of the bare plant has been judged,
# every season that was played again came back, the planted faults are found and named, and the stored cases no longer stop.
#
# Exit 0 if it passes, 8 if not, 9 if it was called wrongly.
set -euo pipefail
cd "$(dirname "$0")/../.."
[ $# -ge 1 ] || { echo "usage: rc_19_endurance.sh OUT [SEEDS] [DAYS] [WORKERS]" >&2; exit 9; }
triple=$(rustc -vV | sed -n 's/^host: //p')
exec python3 -I - "$1/$triple" "${2:-320}" "${3:-365}" "${4:-0}" <<'EOF'
import concurrent.futures, hashlib, json, os, pathlib, subprocess, sys, time

out, seeds, days, workers = pathlib.Path(sys.argv[1]), int(sys.argv[2]), sys.argv[3], int(sys.argv[4]) or os.cpu_count()
rows, stops = out / "rows", out / "stops"
for folder in (rows, stops):
    folder.mkdir(parents=True, exist_ok=True)

command = ["cargo", "build", "--release", "--locked", "-q", "-p", "forl-world", "--message-format=json", "--example=provisional_endurance"]
lines = subprocess.run(command, stdout=subprocess.PIPE, text=True, check=True).stdout.splitlines()
PROGRAM = next(item["executable"] for item in map(json.loads, lines) if item.get("executable"))
digest = hashlib.sha256(pathlib.Path(PROGRAM).read_bytes()).hexdigest()
mark = out / "program.sha256"
if mark.exists() and mark.read_text().strip() != digest:
    sys.exit(print(f"{out} holds seasons of another program. Give another folder.", file=sys.stderr) or 9)
mark.write_text(digest + "\n")


def run(*args):
    return subprocess.run([PROGRAM, *map(str, args)], stdout=subprocess.PIPE, text=True)


def play(job):
    """Play one season, unless its rows are there already. The file appears whole or not at all."""
    who, seed = job
    path = rows / f"{who}-{seed}-{days}.tsv"
    if path.exists():
        return False
    done = run("runs", who, seed, seed, days, 1)
    if done.returncode != 0:
        raise SystemExit(f"{who} {seed}: the program ended with {done.returncode}")
    part = path.with_suffix(".part")
    part.write_text(done.stdout)
    part.rename(path)
    return True


few = min(seeds, 10)
sizes = {"random": seeds, "bare": seeds, "scripted": few, "idle": few, "planner": few, "holder": few}
jobs = [(who, seed) for who, size in sizes.items() for seed in range(1, size + 1)]
begin = time.monotonic()
with concurrent.futures.ThreadPoolExecutor(workers) as pool:
    played = sum(pool.map(play, jobs))
print(f"{len(jobs)} seasons of {days} days, {played} of them played now on {workers} workers: {time.monotonic() - begin:.0f} s")

table = "".join((rows / f"{who}-{seed}-{days}.tsv").read_text() for who, seed in jobs)
(out / "seasons.tsv").write_text(table)
summary = run("sum", out / "seasons.tsv")
(out / "summary.txt").write_text(summary.stdout)
print(summary.stdout, end="")

seasons = [line.split("\t") for line in table.splitlines() if line.startswith("season\t")]
for row in [row for row in seasons if row[10]][:20]:
    case = run("shrink", row[1], row[2], days, workers).stdout
    path = stops / f"{row[1]}-{row[2]}.case"
    path.write_text(case)
    print(f"stopped: {row[1]} {row[2]} at minute {row[9]}, {row[10]}; shortest case {path.name}, sha256 {hashlib.sha256(case.encode()).hexdigest()}")

named = ["the_theft_of_one_grain_is_found", "a_low_cap_is_a_stop_at_that_cap_by_name", "the_stored_cases_do_not_stop"]
tests = subprocess.run(["cargo", "test", "--locked", "-p", "forl-world", "--test", "rc_19_fuzz", "--", *named], capture_output=True, text=True).stdout
for name in named:
    print(f"{name}: " + ("ok" if f"test {name} ... ok" in tests else "NOT ok"))

cost = run("cost", "random", 1, days).stdout
(out / "cost.csv").write_text(cost)
print(cost.split("\n\n")[0])
print("digests an hour and bytes digested an hour, first month and last: " + cost.splitlines()[-1])

checks = {
    "every season is there": sorted((row[1], int(row[2])) for row in seasons) == sorted(jobs),
    "every season went to its end": all(row[4] == str(24 * int(days)) and not row[10] for row in seasons),
    "every refusal is judged and every season played again came back": summary.returncode == 0,
    "the planted faults are found and named, and the stored cases do not stop": all(f"test {name} ... ok" in tests for name in named),
}
problems = [check for check, holds in checks.items() if not holds]
print("problems: " + ("none" if not problems else "; ".join(problems)))
sys.exit(8 if problems else 0)
EOF
