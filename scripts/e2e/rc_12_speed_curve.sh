#!/usr/bin/env bash
# RC-12.1 and RC-12.2: what one settled hour costs at three plant sizes and over a grid of generated plants, on this host. Takes two to five
# minutes after the build.
#
#   rc_12_speed_curve.sh OUT [BEFORE]
#
#   1  builds the examples `plant_scaling` and `plant_grid` in release mode
#   2  counts the digests of an hour twice; the two runs must be identical
#   3  the digest list must equal the one on record (crates/forl-world/tests/rc_12_scaling/digest_list.txt)
#   4  times an hour twice, and gives the distance between the two runs
#   5  writes OUT/<host triple>/{counts.jsonl,tags.txt,times.jsonl,table.md}. With BEFORE, an earlier OUT, the table also
#      gives the gain, and the final states of the two must be identical
#   6  times 30 designed, 16 random and 5 larger plants, fits two cost models and checks them on the larger plants: grid.jsonl. A model that
#      misses a larger plant is a finding and no failure of the script
#   7  at least 90% of the time of a larger plant's hour must have a named cause. Writes model.md
#
# Exit 0 only if every step passes, otherwise the number of the failed step.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -ge 1 ] || { echo "usage: rc_12_speed_curve.sh OUT [BEFORE]" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec python3 -I - "$1/$TRIPLE" "${2:+$2/$TRIPLE}" "$TRIPLE" <<'EOF'
import json, os, pathlib, subprocess, sys, time

out, before, triple = pathlib.Path(sys.argv[1]), sys.argv[2], sys.argv[3]
out.mkdir(parents=True, exist_ok=True)


def fail(step, why):
    print(f"rc_12_speed_curve: step {step}: {why}", file=sys.stderr)
    sys.exit(step)


def run(*args):
    done = subprocess.run([target, *args], capture_output=True, text=True)
    if done.returncode:
        fail(2, done.stderr[-2000:])
    return done.stdout, done.stderr


def rows(text):
    return [json.loads(line) for line in text.splitlines()]


build = ["cargo", "build", "--release", "--locked", "-p", "forl-world", "--example", "plant_scaling", "--example", "plant_grid"]
if subprocess.run(build).returncode:
    fail(1, "the examples do not build")
target = os.path.join(os.environ.get("CARGO_TARGET_DIR", "target"), "release/examples/plant_scaling")

counted, again = run("count"), run("count")
if counted != again:
    fail(2, "two counting runs differ")
(out / "counts.jsonl").write_text(counted[0])
(out / "tags.txt").write_text(counted[1])

record = pathlib.Path("crates/forl-world/tests/rc_12_scaling/digest_list.txt").read_text()
if run("list")[0] != record:
    fail(3, "the digest list differs from the one on record")

load = os.getloadavg()[0]
first, second = run("time")[0], run("time")[0]
(out / "times.jsonl").write_text(first + second)

commit = os.environ.get("FORL_SOURCE_COMMIT") or subprocess.run(
    ["git", "rev-parse", "HEAD"], capture_output=True, text=True).stdout.strip() or "unknown"
earlier = {}
if before:
    for row in rows((pathlib.Path(before) / "times.jsonl").read_text()):
        earlier.setdefault((row["size"], row["releases"]), row)
counts = {(row["size"], row["releases"]): row for row in rows(counted[0])}
lines = [
    "# digests and receipts only: upper bound for G-SP-03a",
    "",
    f"Commit `{commit}`, {triple}, release build, one core, load average {load:.1f}. Missing from the time: the content store,",
    "checkpoints, forks, claim expansion, and three of the six units. Month 12 starts with 365 product releases on record.",
    "",
    "| Plant | Month | Median, µs per hour | 95th percentile | Second run | Hashing | Refinery-years per core-hour "
    + ("| Before, µs | Gain " if before else "") + "| Digests | Of them repeats | Bytes hashed | Stream digests |",
    "|---|---|---|---|---|---|---|" + ("---|---|" if before else "") + "---|---|---|---|",
]
for one, two in zip(rows(first), rows(second)):
    key = (one["size"], one["releases"])
    count = counts[key]
    gain = ""
    if before:
        old = earlier[key]
        if old["final_state"] != one["final_state"]:
            fail(5, f"{key}: the final state differs from the earlier run's")
        gain = f"| {old['median_us']:,.0f} | {old['median_us'] / one['median_us']:.1f}× "
    lines.append(
        f"| {one['size']} | {12 if one['releases'] else 1} | {one['median_us']:,.0f} | {one['p95_us']:,.0f} "
        f"| {100 * (two['median_us'] / one['median_us'] - 1):+.1f}% | {one['hashing_pct']:.0f}% "
        f"| {one['refinery_years_per_core_hour']:,} {gain}| {count['digests_per_hour']:,.0f} "
        f"| {count['repeat_digests_pct']:.0f}% | {count['bytes_per_hour']:,} | {count['stream_inventories_per_hour']:.0f} |")
table = "\n".join(lines) + "\n"
(out / "table.md").write_text(table)
print(table)

began, load = time.monotonic(), os.getloadavg()[0]
grid = subprocess.run([target.replace("plant_scaling", "plant_grid"), "run"], capture_output=True, text=True)
if grid.returncode:
    fail(6, grid.stderr[-2000:])
minutes = (time.monotonic() - began) / 60
(out / "grid.jsonl").write_text(grid.stdout)
kinds = {}
for row in rows(grid.stdout):
    kinds.setdefault(row["kind"], []).append(row)
SIZES = ("components", "l0", "l1", "tanks", "month")
GATE = (180, 14, 6, 60)
plants = {role: [row for row in kinds["plant"] if row["role"] == role] for role in ("design", "calibration", "large", "one row")}
if [len(found) for found in plants.values()] != [30, 16, 5, 1]:
    fail(6, f"not 30, 16, 5 and 1 plants: { {role: len(found) for role, found in plants.items()} }")


def name(row):
    size = "{components} components, {l0} + {l1} units, {tanks} tanks, month {month}".format(**row)
    return size + (" (the gate's size)" if tuple(row[key] for key in SIZES[:4]) == GATE else "")


def years(microseconds):
    return 3600e6 / (microseconds * 8760)


# A checkpoint takes some 15 µs, so it needs one digit more than an hour does.
def amount(microseconds):
    return f"{microseconds:,.0f}" if microseconds >= 100 else f"{microseconds:.1f}"


FORMS = {
    "powers": "Product of powers: the logarithm of the cost over the logarithms of the five sizes and their products by pairs, 16 terms",
    "sums": "Sum of work: once an hour, for each unit, tank and component, and for each component of a unit or tank, 7 terms",
}
gate = next(row for row in plants["large"] if row["month"] == 1 and row["l0"] == GATE[1])
blends = next(row for row in plants["large"] if row["l0"] == 31)
wide = plants["one row"][0]
seed = kinds["model"][0]["seed"]
lines = [
    "# What an hour costs on generated plants, and two models of it", "",
    f"Commit `{commit}`, {triple}, release build, one core, load average {load:.1f}. {len(kinds['plant'])} plants took {minutes:.1f} minutes. Units are",
    "given as L0 + L1. Each cost is the mean of 240 hours, none left out.", "",
    "The rate of a plant with the 180 components, 60 tanks and 6 L1 units of G-SP-03a hangs on two things that the gate leaves open:", "",
    "| Units at L0 | Cuts that a unit behind the separator sees | Measured, µs per hour | Refinery-years per core-hour |",
    "|---|---|---|---|",
    *(f"| {units} | {cuts} | {row['mean_us']:,.0f} | **{row['refinery_years_per_core_hour']:.0f}** |" for row, units, cuts in (
        (gate, "14, an assumption", "a third"),
        (blends, "31, as in the composed hour of section 13.9 of the plan: 12 process units and 25 blends", "a third"),
        (wide, "14", "all"),
    )), "",
    "These are rates of synthetic plants. What they lack: recycles, reactors and columns at L1 (the L1 units are drums at a fixed temperature), a",
    "solver over the whole plant, utilities, observations, events, deliveries and liftings in the timed hours, the books of a period, forks, claims,",
    "and a store for the records. Each further unit has one inlet and two outlets, and one of the L0 units is a gas buffer that costs next to nothing.",
    "What makes them dearer than need be: every cut holds five elements, or seven and ash; each further unit fills a tank of its own every hour; and",
    "the units behind naphtha and diesel see about 60 cuts, where the loop basis has 30.", "",
    "The models are fitted to 30 designed plants with 30 to 120 components, 3 to 10 units at L0, 0 to 4 at L1, 15 to 45 tanks and months 1 to 12. The",
    f"intervals are 90%, from {len(plants['calibration'])} random plants of that region (seed {seed}) that no fit has seen. For a larger plant an interval is only a check.", "",
]
for of, title in (("hour", "An hour"), ("checkpoint", "A checkpoint, saved and brought back once")):
    lines += [f"## {title}", ""]
    rate = of == "hour"
    for model in (row for row in kinds["model"] if row["of"] == of):
        checks = [row for row in kinds["check"] if (row["of"], row["form"]) == (of, model["form"])]
        missed = sum(not row["inside"] for row in checks)
        lines += [
            f"**{FORMS[model['form']]}.** The fit misses its own plants by a factor of up to {model['largest_miss_in_the_fit']:.3f}. The interval is a "
            f"factor of {model['interval_factor']:.3f} either way.", "",
            "| Larger plant | Predicted, µs | Interval | Measured, µs | Inside |" + (" Refinery-years per core-hour, predicted | Measured |" if rate else ""),
            "|---|---|---|---|---|" + ("---|---|" if rate else ""),
        ]
        for row in checks:
            both = f" {years(row['most_us']):.0f} to {years(row['least_us']):.0f} | {years(row['measured_us']):.1f} |" if rate else ""
            lines.append(f"| {name(row)} | {amount(row['predicted_us'])} | {amount(row['least_us'])} to {amount(row['most_us'])} | {amount(row['measured_us'])} "
                         f"| {'yes' if row['inside'] else '**no**'} |{both}")
        lines += ["", f"**Rejected for plants larger than its region: {missed} of {len(checks)} lie outside.**" if missed else
                  f"All {len(checks)} larger plants lie inside.", ""]
hours, checkpoints = ({name(row): row for row in kinds["check"] if (row["of"], row["form"]) == (of, "sums")} for of in ("hour", "checkpoint"))
lines += [
    "## Both together", "",
    "An hour after which one checkpoint is saved and brought back, from the two sums of work. The bounds are the sums of the two intervals' bounds.",
    *(["The checkpoint's sum is rejected above. At the checkpoint's share of the time that hardly matters."]
      if not all(row["inside"] for row in checkpoints.values()) else []), "",
    "| Larger plant | Predicted, µs | Interval | Measured, µs | Inside | Checkpoint's share | Refinery-years per core-hour, predicted | Measured |",
    "|---|---|---|---|---|---|---|---|",
]
for size, row in hours.items():
    both = {key: row[key] + checkpoints[size][key] for key in ("predicted_us", "least_us", "most_us", "measured_us")}
    share = 100 * checkpoints[size]["measured_us"] / both["measured_us"]
    inside = both["least_us"] <= both["measured_us"] <= both["most_us"]
    lines.append(f"| {size} | {amount(both['predicted_us'])} | {amount(both['least_us'])} to {amount(both['most_us'])} | {amount(both['measured_us'])} "
                 f"| {'yes' if inside else '**no**'} | {share:.2f}% | {years(both['most_us']):.0f} to {years(both['least_us']):.0f} | {years(both['measured_us']):.1f} |")
lines += ["", "## Where the time goes", "",
          "Mean of 24 hours. Each unit is timed inside the hour. The other parts are done once more on the same stocks and must give the same digests.", ""]
shares = {}
for whole in kinds["causes"]:
    causes = [row for row in kinds["cause"] if all(row[size] == whole[size] for size in SIZES)]
    of_plant = shares.setdefault(name(whole), {})
    for row in causes:
        # The units of one kind do the same work.
        cause = f"units {row['cause'][5:].rsplit('-', 1)[0]}" if row["cause"].startswith("unit ") else row["cause"]
        of_plant[cause] = of_plant.get(cause, 0) + 100 * row["us"] / whole["whole_us"]
    of_plant["without a name"] = 100 - whole["named_pct"]
first = next(iter(shares.values()))
lines += ["| Cause | " + " | ".join(shares) + " |", "|---|" + "---|" * len(shares)]
for cause in sorted(first, key=lambda cause: (cause == "without a name", -first[cause])):
    lines.append(f"| {cause} | " + " | ".join(f"{of_plant[cause]:.1f}%" for of_plant in shares.values()) + " |")
lines.append("| **named** | " + " | ".join(f"**{whole['named_pct']:.1f}%** of {whole['whole_us']:,.0f} µs" for whole in kinds["causes"]) + " |")
model = "\n".join(lines) + "\n"
(out / "model.md").write_text(model)
print(model)
for whole in kinds["causes"]:
    if not 90 <= whole["named_pct"] <= 100:
        fail(7, f"{name(whole)}: {whole['named_pct']}% of the time has a named cause")
EOF
