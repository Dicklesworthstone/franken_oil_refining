"""What did a step of RC-18 save, and which digests did it change? See rc_18_digest_cost.sh."""
import argparse, collections, csv, io, json, math, os, pathlib, shutil, statistics, subprocess, sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
SIZES = ("small", "middle", "large")
SEASON = "crates/forl-world/examples/provisional_endurance.rs"
# The tags under which a step may make a digest that the code before it did not make, and whether digests may be gone.
FREE = {
    "constants": (set(), False),
    "reuse": ({"forl.tankage.tank-state.provisional.v3", "forl.tankage.farm-state.provisional.v2"}, False),
    "encoder": (set(), False),
    # A farm's digest holds the releases, and all others here hold a farm's digest, directly or through each other.
    "history": ({
        "forl.tankage.quality-releases.provisional.v1", "forl.tankage.farm-state.provisional.v2", "forl.tankage.farm-state.provisional.v3",
        "forl.tankage.tank-state.provisional.v3", "forl.tankage.availability-history.provisional.v1", "forl.tankage.availability-transition.provisional.v1",
        "forl.tankage.modeled-quality-release.provisional.v1", "forl.tankage.movement.provisional.v1", "forl.world.modeled-quality-release.provisional.v1",
        "forl.world.operational-checkpoint.provisional.v1", "forl.world.settlement-genesis.provisional.v1", "forl.world.interval-settlement.provisional.v1",
        "forl.world.operating-transition.provisional.v1", "forl.world.tank-availability.provisional.v1", "forl.world.boundary-operation.provisional.v1",
        "forl.world.boundary-settlement.provisional.v1"}, True),
}


def fail(step, why):
    print(f"rc_18_digest_cost: step {step}: {why}", file=sys.stderr)
    sys.exit(step)


def run(*args, **more):
    done = subprocess.run([str(word) for word in args], capture_output=True, text=True, **more)
    if done.returncode:
        fail(1, f"{' '.join(map(str, args))}\n{(done.stdout + done.stderr)[-3000:]}")
    return done.stdout


def build(out, name, commit, examples, season=None, checks=False):
    """The programs of one commit, built in a clone of its own. `season` is the text of the season program that both commits run."""
    tree, target = out / name, pathlib.Path(os.environ.get("CARGO_TARGET_DIR", out / "target")) / name
    if not tree.exists():
        run("git", "clone", "-q", "--shared", "--no-checkout", ROOT, tree)
    run("git", "-C", tree, "checkout", "-q", "--force", "--detach", commit)
    if season:
        (tree / SEASON).write_text(season)
    env = dict(os.environ, CARGO_TARGET_DIR=str(target), CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS="true" if checks else "false")
    run("cargo", "build", "--release", "--locked", "-p", "forl-world", *(word for example in examples for word in ("--example", example)), cwd=tree, env=env)
    kept = out / "programs"
    kept.mkdir(exist_ok=True)
    for example in examples:
        shutil.copy2(target / "release/examples" / example, kept / f"{example}-{name}{'-checked' if checks else ''}")


def digests(out, step):
    """Every digest, tag and value, that the fixed run of the standing plant makes."""
    free, may_go = FREE[step]
    rows = []
    for size in SIZES:
        old, new = ({tuple(line.split()[-2:]) for line in run(out / f"programs/plant_scaling-{name}", "pairs", size).splitlines()} for name in ("before", "after"))
        gone, come = (collections.Counter(tag for tag, _ in some) for some in (old - new, new - old))
        rows += [(size, tag, gone[tag], come[tag]) for tag in sorted({*gone, *come})]
        print(f"{size}: {len(old)} digests before, {sum(gone.values())} of them gone, {sum(come.values())} new")
        if wrong := {*come, *gone} - free:
            fail(2, f"{size}: these digests moved: {sorted(wrong)}")
        if gone and not may_go:
            fail(2, f"{size}: digests are gone: {dict(gone)}")
    write(out / "digests.csv", ("size", "tag", "gone", "new"), rows)


def write(path, head, rows):
    with path.open("w", newline="") as file:
        csv.writer(file, lineterminator="\n").writerows([head, *rows])


def times(out, rounds):
    """The builds take turns, so that the load of the computer falls on both alike."""
    found = collections.defaultdict(list)
    for turn in range(rounds):
        for name in ("before", "after") if turn % 2 else ("after", "before"):
            for line in run(out / f"programs/plant_scaling-{name}", "time").splitlines():
                row = json.loads(line)
                found[row["size"], row["releases"], name].append(next(value for key, value in row.items() if "median" in key))
    rows = []
    for size, releases in dict.fromkeys((key[0], key[1]) for key in found):
        before, after = (statistics.median(found[size, releases, name]) for name in ("before", "after"))
        rows.append((size, releases, f"{before:.0f}", f"{after:.0f}", f"{before / after:.2f}"))
    head = ("size", "releases", "microseconds_before", "microseconds_after", "times_as_fast")
    write(out / "times.csv", head, rows)
    print(f"\nan hour of the standing plant, median of {rounds} rounds; load average {os.getloadavg()[0]:.0f}")
    for row in (head, *rows):
        print(" | ".join(map(str, row)))


def months(out, days):
    """What an hour of a season costs in each month, before and after."""
    counter = out / "allocated.so"
    run("cc", "-O2", "-shared", "-fPIC", "-o", counter, ROOT / "scripts/e2e/rc_18_allocated.c")
    names = ["before", "after", "after-checked"]
    ask = lambda name: subprocess.Popen([out / f"programs/provisional_endurance-{name}", "months", "random", "1", str(days)], stdout=subprocess.PIPE,
                                        stderr=subprocess.PIPE, text=True, env=dict(os.environ, LD_PRELOAD=str(counter)))
    tables = {}
    for name, job in [(name, ask(name)) for name in names]:
        said, wrong = job.communicate()
        if job.returncode:
            fail(4, f"{name}: {wrong[-2000:]}")
        tables[name] = list(csv.DictReader(io.StringIO(said)))
        (out / f"months-{name}.csv").write_text(said)
        print(f"\n{name}\n{said}", end="")
    after, checked = tables["after"], tables["after-checked"]
    # Debug assertions make many digests a second time, so only the states can be compared and not the numbers of digests.
    if any(row["state"] != again["state"] or again["full_check"] != "agrees" for row, again in zip(after, checked, strict=True)):
        fail(4, "the run with the full checks comes to another state")
    first, last = after[0], after[-1]
    for key in ("digests_an_hour", "hashed_bytes_an_hour"):
        if float(last[key]) > 1.05 * float(first[key]):
            fail(4, f"{key} grows from {first[key]} to {last[key]}")
    # As the logarithm of a history that gets an entry an hour.
    grows, may = float(last["allocated_bytes_an_hour"]) / float(first["allocated_bytes_an_hour"]), math.log(24 * days) / math.log(24 * 30)
    print(f"\nallocated bytes an hour, last month to first: {grows:.2f}; the logarithm of the hours: {may:.2f}")
    if grows > may:
        fail(4, "the allocated bytes grow faster than the logarithm of the history")


def main():
    asked = argparse.ArgumentParser()
    asked.add_argument("out")
    asked.add_argument("--step", choices=FREE, required=True)
    asked.add_argument("--before", required=True)
    asked.add_argument("--after", default="HEAD")
    asked.add_argument("--rounds", type=int, default=5)
    asked.add_argument("--days", type=int, default=360)
    args = asked.parse_args()
    out = pathlib.Path(args.out).resolve()
    out.mkdir(parents=True, exist_ok=True)
    before, after = (run("git", "-C", ROOT, "rev-parse", f"{commit}^{{commit}}").strip() for commit in (args.before, args.after))
    print(f"{args.step}: {before} to {after}")
    history = args.step == "history"
    season = run("git", "-C", ROOT, "show", f"{after}:{SEASON}") if history else None
    examples = ["plant_scaling", *(["provisional_endurance"] if history else [])]
    build(out, "before", before, examples, season)
    build(out, "after", after, examples)
    digests(out, args.step)
    times(out, args.rounds)
    if history:
        build(out, "after", after, ["provisional_endurance"], checks=True)
        months(out, args.days)


main()
