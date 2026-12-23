#!/usr/bin/env bash
# RC-33.6: ninety days in which a catalyst ages, two exchangers foul, and two coke drums heat and cool. About two minutes with the build.
#
#   rc_33_slow_state.sh OUT
#
#   1  builds the example `plant_ninety_days` of forl-flowsheet in release mode
#   2  runs it in whole steps and in half steps. The example checks the balance of every step and stops at the first that fails
#   3  each unit has each of its states on every day, and no state differs between the two runs by more than its bound in BOUNDS
#   4  scripts/plant/slow_reference.py --check: the second solver, which needs NumPy and SciPy, still gives its table
#   5  writes OUT/<host triple>/{days.tsv,log.jsonl}. The log has a line per day, unit and state with ts, day, unit, state, value,
#      of (its unit of measure), halved (the value in half steps) and ok
#
# Exit 0 only if every step passes, otherwise the number of the failed step. PYTHON names an interpreter that has SciPy.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_slow_state.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'EOF'
import datetime, json, os, pathlib, subprocess, sys
from concurrent.futures import ThreadPoolExecutor

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
DAYS = 90
# How far a state may move when every step is halved, in its own unit of measure.
BOUNDS = {
    "PREHEAT": {"deposit": 0.003, "duty": 0.003, "lost_duty": 0.003, "crude_out": 0.02},
    "COKE-DRUM": {"wall_lowest": 1.0, "wall_highest": 0.5, "fastest_cooling": 1.2, "heat_to_air": 0.02, "coke_heat_to_quench": 0.02},
    "HYDROTREATER": {"activity": 1e-6, "inlet": 1e-3, "bed_average": 1e-3, "sulfur_left": 0.01},
}
UNITS = {"PREHEAT-E05": "PREHEAT", "PREHEAT-E02": "PREHEAT", "COKE-DRUM-A": "COKE-DRUM", "COKE-DRUM-B": "COKE-DRUM", "HYDROTREATER": "HYDROTREATER"}


def fail(step, why):
    print(f"rc_33_slow_state: step {step}: {why}", file=sys.stderr)
    sys.exit(step)


build = ["cargo", "build", "--release", "--locked", "-p", "forl-flowsheet", "--example", "plant_ninety_days"]
if subprocess.run(build).returncode:
    fail(1, "the example does not build")
example = os.path.join(os.environ.get("CARGO_TARGET_DIR", "target"), "release/examples/plant_ninety_days")

with ThreadPoolExecutor(2) as pool:
    runs = list(pool.map(lambda parts: subprocess.run([example, parts], capture_output=True, text=True), ("1", "2")))
for run in runs:
    if run.returncode:
        fail(2, run.stderr[-2000:])
(out / "days.tsv").write_text(runs[0].stdout)


def table(text):
    rows = [line.split("\t") for line in text.splitlines()[1:]]
    return {(int(day), unit, state): (float(value), of) for day, unit, state, value, of in rows}


whole, half = (table(run.stdout) for run in runs)
site = (DAYS, "SITE", "balances_closed")
closed = [int(t.pop(site)[0]) for t in (whole, half)]
# A drum's day ends at midnight, so its first line is that of day 1.
wanted = {
    (day, unit, state)
    for unit, kind in UNITS.items()
    for state in BOUNDS[kind]
    for day in range(kind == "COKE-DRUM", DAYS + 1)
}
if whole.keys() != wanted or half.keys() != wanted:
    fail(3, f"rows missing or too many: {sorted(whole.keys() ^ wanted)[:5]} {sorted(half.keys() ^ wanted)[:5]}")

now = datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
log, far = [], {}
for (day, unit, state), (value, of) in whole.items():
    other = half[day, unit, state][0]
    bound = BOUNDS[UNITS[unit]][state]
    log.append({"ts": now, "day": day, "unit": unit, "state": state, "value": value, "of": of, "halved": other, "ok": abs(value - other) <= bound})
    far[unit, state] = max(far.get((unit, state), 0.0), abs(value - other))
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
for (unit, state), apart in far.items():
    values = [row["value"] for row in log if (row["unit"], row["state"]) == (unit, state)]
    of = next(row["of"] for row in log if (row["unit"], row["state"]) == (unit, state))
    print(f"{unit:<14}{state:<21}first {values[0]:>10.4f}  last {values[-1]:>10.4f}  lowest {min(values):>10.4f}  highest {max(values):>10.4f} {of:<8} halved {apart:.6f}")
print(f"{len(log)} lines; balances closed: {closed[0]} in whole steps, {closed[1]} in half steps")
if bad := [row for row in log if not row["ok"]]:
    fail(3, bad[:3])

second = subprocess.run([sys.executable, "scripts/plant/slow_reference.py", "--check"], capture_output=True, text=True)
print(second.stdout, end="")
if second.returncode:
    fail(4, second.stderr[-2000:] or "the second solver's table changed")
EOF
