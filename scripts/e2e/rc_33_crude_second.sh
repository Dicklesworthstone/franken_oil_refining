#!/usr/bin/env bash
# RC-33.25: the crude tower at a second refinery, against its plant, and solved a second time. About a minute after the build.
#
#   rc_33_crude_second.sh OUT
#
#   1  builds the example `crude_second` of forl-unitops in release mode
#   2  runs it twice; what the two print must be the same bytes
#   3  scripts/plant/crude_second_reference.py --check: the second solver, which needs NumPy and SciPy, still gives its towers
#   4  every stage, the four trays and all nine variants agree with the second solver, within 0.01 K and 1 in 100,000 of the crude
#   5  the bead's rule: the tower misses the four trays by at most 15 K and by less than the guess and the copy
#   6  writes OUT/<host triple>/{tower.jsonl,log.jsonl}. The log has a line for each tray and each verdict with
#      ts, case, quantity, plant, tower, guess, copy, second (what the second solver gives) and ok
#
# `ok` says that two solvers agree, not that the tower hits the plant: `plant` beside `tower` shows how far it is off.
# Exit 0 only if every step passes, otherwise the number of the failed step. PYTHON names an interpreter that has SciPy.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_crude_second.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec "${PYTHON:-python3}" - "$1/$TRIPLE" <<'PY'
import csv, datetime, json, os, pathlib, subprocess, sys

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)


def fail(step, why):
    print(f"rc_33_crude_second: step {step}: {why}", file=sys.stderr)
    sys.exit(step)


build = ["cargo", "build", "--release", "--locked", "-p", "forl-unitops", "--example", "crude_second"]
if subprocess.run(build).returncode:
    fail(1, "the example does not build")
example = os.path.join(os.environ.get("CARGO_TARGET_DIR", "target"), "release/examples/crude_second")

runs = [subprocess.run([example], capture_output=True, text=True) for _ in range(2)]
for run in runs:
    if run.returncode:
        fail(2, run.stderr[-2000:])
if runs[0].stdout != runs[1].stdout:
    fail(2, "two runs differ")
(out / "tower.jsonl").write_text(runs[0].stdout)
rows = [json.loads(line) for line in runs[0].stdout.splitlines()]

again = subprocess.run([sys.executable, "scripts/plant/crude_second_reference.py", "--check"], capture_output=True, text=True)
print(again.stdout, end="")
if again.returncode:
    fail(3, again.stderr[-2000:] or "the towers changed")

with open("tests/fixtures/plant/crude_second_reference.tsv", newline="") as f:
    second = {(r["case"], r["quantity"], r["stage"]): float(r["value"]) for r in csv.DictReader(f, delimiter="\t")}
now = datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
trays = [r for r in rows if "tray" in r]
verdicts = {(r["verdict"], r["by"]): r for r in rows if "verdict" in r}
rms = lambda celsius: (sum((a - r["plant"]) ** 2 for a, r in zip(celsius, trays)) / len(trays)) ** 0.5
log, kelvin, share = [], 0.0, 0.0
for r in trays:
    theirs = second["as_printed", "kelvin", str(r["tray"])] - 273.15
    kelvin = max(kelvin, abs(r["tower"] - theirs))
    log.append({"ts": now, "case": "as_printed", "quantity": f"tray_{r['tray']}_degC", "plant": r["plant"], "tower": r["tower"], "guess": r["guess"],
                "copy": r["copy"], "second": theirs, "ok": abs(r["tower"] - theirs) <= 0.01})
for (case, by), r in verdicts.items():
    if by != "tower":
        continue
    place = [second["as_printed", "kelvin", str(t["tray"])] - 273.15 if case == "as_printed" else second[case, "celsius", str(t["tray"])] for t in trays]
    kelvin = max([kelvin] + [abs(a - b) for a, b in zip(r["celsius"], place)])
    log.append({"ts": now, "case": case, "quantity": "miss_k", "plant": 0.0, "tower": r["miss_k"], "guess": verdicts["as_printed", "guess"]["miss_k"],
                "copy": verdicts["as_printed", "copy"]["miss_k"], "second": rms(place), "ok": abs(r["miss_k"] - rms(place)) <= 0.01})
stages = [r for r in rows if "stage" in r]
crude = sum(r["value"] for r in rows if r.get("flow") in ("light_kg_h", "kerosene_kg_h", "gas_oil_kg_h", "residue_kg_h"))
for r in stages:
    at = str(r["stage"])
    kelvin = max(kelvin, abs(r["kelvin"] - second["as_printed", "kelvin", at]))
    share = max([share] + [abs(r[flow] - second["as_printed", flow, at]) / crude for flow in ("liquid_kg_h", "vapor_kg_h")])
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
for r in trays:
    print(f"tray {r['tray']:>2}  plant {r['plant']:6.1f}  tower {r['tower']:6.1f}  guess {r['guess']:6.1f}  copy {r['copy']:6.1f}  authors {r['authors']:6.1f}")
for (case, by), r in verdicts.items():
    print(f"{case:<32}{by:<9}miss {r['miss_k']:5.1f} K")
if len(verdicts) != 13 or kelvin > 0.01 or share > 1e-5 or not all(row["ok"] for row in log):
    fail(4, f"{len(verdicts)} verdicts; the solvers differ by {kelvin} K and {share} of the crude")
tower, guess, copy = [verdicts["as_printed", by]["miss_k"] for by in ("tower", "guess", "copy")]
if tower > 15 or tower >= guess or tower >= copy:
    fail(5, "the tower does not hold at the second refinery")
print(f"{len(log)} lines and {len(stages)} stages solved twice: within {kelvin:.1e} K and {share:.1e} of the crude")
PY
