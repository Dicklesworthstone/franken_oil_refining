#!/usr/bin/env bash
# RC-12.1: what one settled hour costs at three plant sizes, on this host. Takes about a minute after the build.
#
#   rc_12_speed_curve.sh OUT [BEFORE]
#
#   1  builds the example `plant_scaling` in release mode
#   2  counts the digests of an hour twice; the two runs must be identical
#   3  the digest list must equal the one on record (crates/forl-world/tests/rc_12_scaling/digest_list.txt)
#   4  times an hour twice, and gives the distance between the two runs
#   5  writes OUT/<host triple>/{counts.jsonl,tags.txt,times.jsonl,table.md}. With BEFORE, an earlier OUT, the table also
#      gives the gain, and the final states of the two must be identical
#
# Exit 0 only if every step passes, otherwise the number of the failed step.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 1
[ $# -ge 1 ] || { echo "usage: rc_12_speed_curve.sh OUT [BEFORE]" >&2; exit 1; }
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
exec python3 -I - "$1/$TRIPLE" "${2:+$2/$TRIPLE}" "$TRIPLE" <<'EOF'
import json, os, pathlib, subprocess, sys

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


build = ["cargo", "build", "--release", "--locked", "-p", "forl-world", "--example", "plant_scaling"]
if subprocess.run(build).returncode:
    fail(1, "the example does not build")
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
EOF
