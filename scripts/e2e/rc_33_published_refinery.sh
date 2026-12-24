#!/usr/bin/env bash
# RC-33.12, RC-33.32, RC-33.46, RC-33.47: one hour of a refinery whose reactors, amine columns and hydrogen plant run on published models. Takes about a minute with the build.
#
#   rc_33_published_refinery.sh OUT
#
#   1  builds the example `published_refinery` of forl-flowsheet in release mode
#   2  runs it twice; what the two print must be the same bytes
#   3  all twelve published units must be there, at the level that docs/twin.md gives them
#   4  the printed feeds and products must weigh the same, added up here, and the energy residual must be zero
#   5  writes OUT/<host triple>/{refinery.jsonl,log.jsonl}. The log has a line for each unit and quantity with
#      ts, unit, model, level, quantity, value, seconds (of solving that unit once) and ok
#
# Exit 0 only if every step passes, otherwise the number of the failed step.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -eq 1 ] || { echo "usage: rc_33_published_refinery.sh OUT" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec python3 -I - "$1/$TRIPLE" <<'EOF'
import datetime, json, math, os, pathlib, re, subprocess, sys

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)


def fail(step, why):
    print(f"rc_33_published_refinery: step {step}: {why}", file=sys.stderr)
    sys.exit(step)


def rows(text):
    return [json.loads(line) for line in text.splitlines()]


build = ["cargo", "build", "--release", "--locked", "-p", "forl-flowsheet", "--example", "published_refinery"]
if subprocess.run(build).returncode:
    fail(1, "the example does not build")
example = os.path.join(os.environ.get("CARGO_TARGET_DIR", "target"), "release/examples/published_refinery")

runs = [subprocess.run([example], capture_output=True, text=True) for _ in range(2)]
for done in runs:
    if done.returncode:
        fail(2, done.stderr[-2000:])
if runs[0].stdout != runs[1].stdout:
    fail(2, "two runs differ")
(out / "refinery.jsonl").write_text(runs[0].stdout)
found, seconds = rows(runs[0].stdout), {row["unit"]: row["seconds"] for row in rows(runs[0].stderr)}

# The rows of docs/twin.md that speak for these units.
units = {
    "REFORMER": "Catalytic reformer",
    "REFSEP": "Drum and recontactor behind the reformer",
    "RECONTACT1": "Drum and recontactor behind the reformer",
    "RECONTACT2": "Drum and recontactor behind the reformer",
    "STABILIZER": "Column for light hydrocarbons",
    "SPLITTER": "Column for light hydrocarbons",
    "SMR": "Steam reformer, tubes",
    "SHIFT": "Shift beds",
    "FURNACE": "Stack of a hydrogen plant",
    "HYDROTREATER": "Hydrotreater, bed",
    "ABSORBER": "Amine absorber and its regenerator, MDEA",
    "REGENERATOR": "Amine absorber and its regenerator, MDEA",
}
levels = dict(re.findall(r"^\| ([^|]+) \| (\d) \|", pathlib.Path("docs/twin.md").read_text(), re.M))
quantities = [row for row in found if "quantity" in row]
if {row["unit"] for row in quantities} != set(units):
    fail(3, f"not the {len(units)} published units")
now = datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")
log = []
for row in quantities:
    known = str(row["level"]) == levels.get(units[row["unit"]])
    log.append({"ts": now, **row, "seconds": seconds[row["unit"]], "ok": known and math.isfinite(row["value"])})
(out / "log.jsonl").write_text("".join(json.dumps(row) + "\n" for row in log))
if not all(row["ok"] for row in log):
    fail(3, "a unit's level is not the one in docs/twin.md, or a value is not a number")

came, left = (math.fsum(row["t_h"] for row in found if side in row) for side in ("feed", "product"))
site = found[-1]
if abs(came / left - 1) > 1e-12 or site["energy_residual_j"] != 0:
    fail(4, f"{came} t/h came and {left} t/h left, {site['energy_residual_j']} J unaccounted for")

for row in log:
    print(f"{row['unit']:<13}{row['quantity']:<24}{row['value']:>14.6g}")
print(f"{came:.6f} t/h in and out, 0 J left over, {site['passes']} passes in {seconds['SITE']:.2f} s, receipt {site['receipt'][:16]}")
EOF
