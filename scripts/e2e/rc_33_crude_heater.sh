#!/usr/bin/env bash
# RC-33.26: the fuel of a refinery's crude heater, against two measured days, and calculated a second time. A few seconds after the build.
#
#   rc_33_crude_heater.sh OUT
#
#   1  builds the example `crude_heater` of forl-unitops in release mode
#   2  runs it twice; what the two print must be the same bytes
#   3  scripts/plant/crude_heater_reference.py --check: the second calculation, which needs NumPy and SciPy, still gives its numbers
#   4  both agree: within 1 in 10 million, and within 2 in 10,000 where the heats of the gases enter (FrankenSim's here, NASA's there)
#   5  the verdict that the documents state still stands: the first day lies more than 10% too low, so the heater stays at level 0
#   6  writes OUT/<host triple>/{heater.jsonl,log.jsonl}. The log has a line for each day and quantity, and one for each verdict, with
#      ts, case, quantity, plant, law, habit, nameplate, second (what the second calculation gives) and ok
#
# `ok` says that two calculations agree, not that the law hits the plant: `plant` beside `law` shows how far it is off.
# Exit 0 only if every step passes, otherwise the number of the failed step. PYTHON names an interpreter that has SciPy.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_crude_heater.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'PY'
import csv, datetime, json, os, pathlib, subprocess, sys

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)


def fail(step, why):
    print(f"rc_33_crude_heater: step {step}: {why}", file=sys.stderr)
    sys.exit(step)


build = ["cargo", "build", "--release", "--locked", "-p", "forl-unitops", "--example", "crude_heater"]
if subprocess.run(build).returncode:
    fail(1, "the example does not build")
example = os.path.join(os.environ.get("CARGO_TARGET_DIR", "target"), "release/examples/crude_heater")

runs = [subprocess.run([example], capture_output=True, text=True) for _ in range(2)]
for run in runs:
    if run.returncode:
        fail(2, run.stderr[-2000:])
if runs[0].stdout != runs[1].stdout:
    fail(2, "two runs differ")
(out / "heater.jsonl").write_text(runs[0].stdout)
rows = {(r["day"], r["quantity"]): r for r in map(json.loads, runs[0].stdout.splitlines())}

again = subprocess.run([sys.executable, "scripts/plant/crude_heater_reference.py", "--check"], capture_output=True, text=True)
print(again.stdout, end="")
if again.returncode:
    fail(3, again.stderr[-2000:] or "the numbers changed")

with open("tests/fixtures/plant/crude_heater_reference.tsv", newline="") as f:
    second = {(int(r["day"]), r["quantity"]): float(r["value"]) for r in csv.DictReader(f, delimiter="\t")}
if set(second) != set(rows):
    fail(4, f"other rows: {set(second) ^ set(rows)}")
now = datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
log, worst = [], [0.0, 0.0]
for (day, quantity), theirs in second.items():
    ours = rows[day, quantity]
    gas = quantity == "efficiency" or quantity.startswith("foretold")
    gap = abs(ours["value"] / theirs - 1)
    worst[gas] = max(worst[gas], gap)
    heat = quantity.startswith("foretold")
    log.append({"ts": now, "case": f"day_{day}", "quantity": quantity, "plant": rows[day, "measured"]["value"] if heat else ours.get("plant"), "law": ours["value"],
                "habit": rows[day, "habit"]["value"] if heat else None, "nameplate": rows[day, "nameplate"]["value"] if heat else None, "second": theirs,
                "ok": gap < (2e-4 if gas else 1e-7)})
miss = {name: [rows[day, name]["value"] / rows[day, "measured"]["value"] - 1 for day in (1, 2)] for name in ("foretold", "habit", "nameplate")}
theirs = {name: [second[day, name] / second[day, "measured"] - 1 for day in (1, 2)] for name in miss}
for i, day in enumerate((1, 2)):
    log.append({"ts": now, "case": f"day_{day}", "quantity": "miss", "plant": 0.0, "law": miss["foretold"][i], "habit": miss["habit"][i],
                "nameplate": miss["nameplate"][i], "second": theirs["foretold"][i], "ok": abs(miss["foretold"][i] - theirs["foretold"][i]) < 2e-4})
    megawatt = {name: rows[day, name]["value"] / 3.6e9 for name in ("measured", *miss)}
    print(f"day {day}  measured {megawatt['measured']:5.2f} MW" + "".join(f"  {name} {megawatt[name]:5.2f} ({100 * miss[name][i]:+.1f}%)" for name in miss))
    print("       " + "  ".join(f"{gas} {rows[day, gas]['value']:.2f}% (plant {rows[day, gas]['plant']:.2f})" for gas in ("co2", "water")))
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
if not all(row["ok"] for row in log):
    fail(4, f"the calculations differ by {worst[0]:.1e}, and by {worst[1]:.1e} with the heats of the gases")
law = [abs(m) for m in miss["foretold"]]
if not (law[0] > 0.10 >= law[1]):
    fail(5, f"the documents say that only the first day is out of the rule, but the misses are {law}")
print(f"{len(log)} lines calculated twice: within {worst[0]:.1e}, and within {worst[1]:.1e} where the heats of the gases enter")
PY
