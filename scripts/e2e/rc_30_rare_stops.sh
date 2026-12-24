#!/usr/bin/env bash
# RC-30 end to end: how likely are three rare stops of the made-up plant, and is a rare planted fault found?
#
#   rc_30_rare_stops.sh OUT [COPIES] [REPEATS] [WORKERS]
#
# First the known case: 40 estimates for a tank whose chance of running empty is computed exactly. Then for each event a pilot with COPIES
# (100) copies chooses the levels, and they are written down before anything counts. REPEATS (20) fresh runs with these levels give the
# estimate. An event may cost 50 million steps. A pilot that asks for more ends it there, and a repeat that is cut short takes the estimate
# away. The planted fault is also looked for in as many steps of plain seasons, and so are the three events.
#   For each event that was reached, the first copy that got there is cut down to a short list of steps, in OUT/<triple>/cases/.
# WORKERS (all processors) runs go on at once. Each writes a file in OUT/<triple>/rows/, so a run that was interrupted goes on where it
# stopped. Rows of another program, or of other COPIES or REPEATS, are refused. Writes chain.csv, plans.tsv, repeats.tsv and events.csv, which do not depend on the machine.
#
# Passes if the known chance is met within three standard errors, the planted fault is found, every event has an estimate or a verdict that
# says why not, and nothing broke that nobody planted. Exit 0 if so, 8 if not, 9 if it was called wrongly.
set -euo pipefail
cd "$(dirname "$0")/../.."
[ $# -ge 1 ] || { echo "usage: rc_30_rare_stops.sh OUT [COPIES] [REPEATS] [WORKERS]" >&2; exit 9; }
triple=$(rustc -vV | sed -n 's/^host: //p')
exec python3 -I - "$1/$triple" "${2:-100}" "${3:-20}" "${4:-0}" <<'EOF'
import concurrent.futures, csv, hashlib, json, os, pathlib, subprocess, sys, time

out, copies, repeats, workers = pathlib.Path(sys.argv[1]), int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]) or os.cpu_count()
CAP = 50_000_000
SEASON = 24 * 30
EVENTS = ("empty-feed", "full-product", "hydrogen-to-carbon", "planted-fault")
rows, cases = out / "rows", out / "cases"
for folder in (rows, cases):
    folder.mkdir(parents=True, exist_ok=True)

command = ["cargo", "build", "--release", "--locked", "-q", "-p", "forl-world", "--message-format=json", "--example=provisional_splitting", "--example=provisional_endurance"]
lines = subprocess.run(command, stdout=subprocess.PIPE, text=True, check=True).stdout.splitlines()
programs = {pathlib.Path(item["executable"]).name: item["executable"] for item in map(json.loads, lines) if item.get("executable")}
SPLIT, PLAIN = programs["provisional_splitting"], programs["provisional_endurance"]
mark = out / "program.txt"
mine = f"{hashlib.sha256(pathlib.Path(SPLIT).read_bytes()).hexdigest()}\n{copies} copies, {repeats} repeats\n"
if mark.exists() and mark.read_text() != mine:
    sys.exit(print(f"{out} holds rows of another program or of other sizes. Give another folder.", file=sys.stderr) or 9)
mark.write_text(mine)


def run(*args, fails=False):
    done = subprocess.run([SPLIT, *map(str, args)], stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    if done.returncode and not fails:
        raise SystemExit(f"{' '.join(map(str, args))[:200]}: {done.stderr[-400:]}")
    return done


def kept(name, *args):
    """The rows of one run, from its file if it is there. The file appears whole or not at all."""
    path = rows / f"{name}.tsv"
    if not path.exists():
        part = path.with_suffix(".part")
        part.write_text(run(*args).stdout)
        part.rename(path)
    return path.read_text()


begin = time.monotonic()
say = lambda words: print(f"{time.monotonic() - begin:6.0f} s  {words}", flush=True)
chain = run("chain", 40).stdout
(out / "chain.csv").write_text(chain)
known = next(csv.DictReader(chain.splitlines()))
say(f"known chain: {known['mean']} for {known['exact']}, {known['errors_apart']} standard errors apart, {known['gain']} times cheaper than plain runs")

with concurrent.futures.ThreadPoolExecutor(workers) as pool:
    pilots = list(pool.map(lambda event: kept(f"{event}-pilot", "pilot", event, copies, repeats), EVENTS))
    (out / "plans.tsv").write_text("".join(pilots))
    plans, jobs = {}, []
    for event, text in zip(EVENTS, pilots):
        words = next((line.split("\t") for line in text.splitlines() if line.startswith("plan\t")), None)
        if words is None:
            say(f"{event}: the pilot did not get there")
            continue
        levels, asked = words[4], int(words[6]) + repeats * int(words[5])
        plans[event] = levels
        say(f"{event}: {levels.count(',') + 1} levels, asks for {asked} steps")
        if asked <= CAP:
            most = (CAP - int(words[6])) // repeats
            jobs += [(f"{event}-{n:03}", "repeat", event, n, n, copies, levels, most) for n in range(1, repeats + 1)]
    texts = list(pool.map(lambda job: kept(*job), jobs))
    (out / "repeats.tsv").write_text("".join(texts))
    say(f"{len(jobs)} repeats")

    steps = {event: 0 for event in EVENTS}
    for line in "".join(pilots + texts).splitlines():
        words = line.split("\t")
        steps[words[1]] += int({"plan": words[-1], "stuck": words[-1], "repeat": words[5:6] and words[5], "cut": words[3:4] and words[3]}.get(words[0]) or 0)
    # As many steps again without splitting. The three events come out of the same seasons, as many as the dearest of them took.
    plain = {"planted-fault": steps["planted-fault"], "empty-feed": max(steps[event] for event in EVENTS[:3])}
    jobs = []
    for event, wanted in plain.items():
        seasons = wanted // SEASON + 1
        jobs += [(f"plain-{event}-{first:06}", "plain", event, first, min(first + 99, seasons)) for first in range(1, seasons + 1, 100)]
    plains = list(pool.map(lambda job: kept(*job), jobs))
    say(f"{sum(plain.values())} steps of plain seasons")

everything = out / "rows.tsv"
everything.write_text("".join(pilots + texts + plains))
done = run("sum", everything, fails=True)
table = done.stdout
(out / "events.csv").write_text(table)
print(table, end="")

results = {row["event"]: row for row in csv.DictReader(line for line in table.splitlines() if not line.startswith("#"))}
problems = [] if done.returncode == 0 else ["something broke, or the rows cannot be read: " + done.stderr.strip()]
if abs(float(known["errors_apart"])) >= 3:
    problems.append("the known chance is missed")
for event in EVENTS:
    verdict = results.get(event, {}).get("verdict", "none")
    if verdict == "none":
        problems.append(f"{event} has no verdict")
    arrived = next((line.split("\t") for line in "".join(texts).splitlines() if line.startswith(f"repeat\t{event}\t") and not line.endswith("\t-")), None)
    if arrived is None:
        if event == "planted-fault":
            problems.append("the planted fault is not found")
        continue
    case = cases / f"{event}.case"
    if not case.exists():
        case.write_text(run("case", event, arrived[2], arrived[6], copies, plans[event], workers).stdout)
    again = subprocess.run([PLAIN, "replay", str(case)], stdout=subprocess.PIPE, text=True, check=True).stdout
    say(f"{event}, {sum(1 for _ in open(case))} lines, played without the plant's faults: {'; '.join(again.splitlines())}")
    # Nothing stops the plant as it is. The three events are refusals that it has to give.
    if not again.endswith("no stop\n") or "NOT JUDGED" in again:
        problems.append(f"the case of {event} stops the plant as it is")
say("problems: " + ("; ".join(problems) or "none"))
sys.exit(8 if problems else 0)
EOF
