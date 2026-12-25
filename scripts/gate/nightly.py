#!/usr/bin/env python3
"""Everything once a night (RC-03.2): the push gate runs what a commit touches, and this runs the rest too.

  nightly.py FOLDER [--root CLONE] [--jobs N] [--core-hours H] [--plain] [--only PART,...]

CLONE (the current folder) is a clean clone that nothing else uses, checked out at the commit to judge. FOLDER keeps what a night needs of the one
before: `last.json`, and `DAY.json` with the whole tally. Parts, in this order:

  receipts  every commit since last night has a receipt of the push gate, and none has been open for more than a day
  gate      the gate's own steps without the tests: rules, format, clippy, all lints
  rust      every test program and doc test, the slowest of last night first
  python    every Python suite, with a temporary folder of its own
  plant     the checks of scripts/plant: each reference table is worked out again in Python and compared, the labels are read, and a day of the refinery
            from crude is played and checked. `check_figures.py` needs the papers, so it does not run here, and the summary says so
  readme    every example command of README and every number of its prose
  speed     an hour of the three standard plants, new and after a year of releases, takes at most a tenth longer than the best on this host since the
            table of what an hour digests last changed (`rc_12_scaling/hour_cost.txt`; the test beside it holds the digests themselves)
  stall     whether work goes on (`xtask lint wip --stall`)

`--plain` runs only `rust`, without optimisation, and names each program whose result differs from the last optimised night. The push gate never sees
that build, so this belongs into every week. A part that would begin after H core-hours (default 24) does not run, and is a finding.

The plant's checks need NumPy and SciPy. The Python suites need `b3sum`, `openpyxl`, `xlrd`, the OpenSSL that the forecast ledger pins (`FORL_OPENSSL`) and, on Linux, a folder on a second filesystem
(`FORL_BD289_SECOND_FS`). Where one is missing, its suites are red.

It prints what changed since last night and the commits in between, what the owner's records gained, and what is red. It sends nothing anywhere.
Exits: 0 nothing red; 8 something is; 5 it could not run; 9 it was called wrongly.
"""
import argparse
import concurrent.futures
import datetime
import hashlib
import importlib.util
import json
import os
import pathlib
import re
import resource
import shutil
import subprocess
import sys
import time

PARTS = ("receipts", "gate", "rust", "python", "plant", "readme", "speed", "stall")
GATE = "xtask/push_gate.toml"
HOUR_COST = "crates/forl-world/tests/rc_12_scaling/hour_cost.txt"
OWNER = ("registries/owner_rulings.toml", "registries/loc_budget.toml", GATE)
TOOLS = ("git", "cargo", "b3sum")
MODULES = {"python": ("openpyxl", "xlrd"), "plant": ("numpy", "scipy")}
OPTIMISED = {"CARGO_PROFILE_DEV_OPT_LEVEL": "1", "CARGO_PROFILE_DEV_OVERFLOW_CHECKS": "true", "CARGO_PROFILE_DEV_DEBUG_ASSERTIONS": "true"}


def good(result):
    """A suite may skip tests, such as those that need the operator's archive. They are counted, and named in the summary."""
    return re.fullmatch(r"ok(, \d+ skipped)?", result) is not None


def missing(tools, modules):
    """What this host lacks. Suites that need it would fail for that reason alone."""
    return [name for name in tools if not shutil.which(name)] + [name for name in modules if not importlib.util.find_spec(name)]


def changes(before, now):
    """What has another result than last night: (unit, before, now). What is new and good is no news; what is gone always is."""
    other = [(unit, before.get(unit, "new"), result) for unit, result in now.items() if before.get(unit) != result and (unit in before or not good(result))]
    return sorted(other + [(unit, result, "gone") for unit, result in before.items() if unit not in now])


def news(diff, messages):
    """The lines that the owner's records gained, and the tests that a commit says it replaced."""
    path, found = "", []
    for line in diff.splitlines():
        if line.startswith("+++ "):
            path = line[6:]
        elif line.startswith("+") and line[1:].strip() and not line[1:].lstrip().startswith("#"):
            found.append(f"{path}: {line[1:].strip()}")
    return found + [line.strip() for line in messages.splitlines() if line.strip().startswith("replaces-test:")]


def unportable(texts):
    """The suites that name a folder which only Linux has: {path: text} -> findings."""
    return sorted(path for path, text in texts.items() if re.search(r"""["']/dev/shm""", text))


def verdict_of_suite(code, text):
    """What a Python suite's exit and last words mean. One that runs no test has shown nothing."""
    if code != 0:
        return f"exit {code}"
    ran, left = re.findall(r"^Ran (\d+) tests?", text, re.M), re.findall(r"^OK \(skipped=(\d+)\)", text, re.M)
    if not ran or int(ran[-1]) == 0:
        return "no tests"
    return f"ok, {left[-1]} skipped" if left else "ok"


def verdict_of_program(row):
    """What one row of scripts/delivery/workspace_tests.py means."""
    if row["failures"]:
        return "fails: " + ", ".join(row["failures"])
    return "ok" if row["exit"] == 0 else f"exit {row['exit']}"


def differ(plain, optimised):
    """The programs whose tests end otherwise without optimisation: the count of each kind counts, and so does each name."""
    end = {(r["crate"], r["kind"], r["target"]): (r["passed"], r["ignored"], r["failures"]) for r in optimised}
    mine = {(r["crate"], r["kind"], r["target"]): (r["passed"], r["ignored"], r["failures"]) for r in plain}
    return [f"{'/'.join(key)}: {mine.get(key)} without optimisation, {end.get(key)} with it" for key in sorted(end.keys() | mine.keys()) if end.get(key) != mine.get(key)]


def slower(best, now):
    """The hours that take more than a tenth longer than the best: {name: microseconds} twice -> {name: how much longer}."""
    return {name: f"{100 * (us / best[name] - 1):.0f}% over the best, {us:.0f} us" for name, us in now.items() if us > 1.1 * best.get(name, us)}


class Night:
    def __init__(self, root, folder, jobs, last):
        self.root, self.folder, self.jobs, self.last = root, folder, jobs, last
        self.tip = self.git("rev-parse", "HEAD").strip()
        # Before the first night there is the commit that brought the gate; older commits have no receipt.
        self.since = last.get("tip") or self.git("log", "--diff-filter=A", "--format=%H", "-n", "1", "--", GATE).strip()
        self.results, self.notes = {}, []

    def git(self, *args):
        return subprocess.run(["git", "-C", str(self.root), *args], capture_output=True, text=True, check=True).stdout

    def run(self, args, log, **more):
        """Runs it in the clone, keeps what it says, and gives (exit, output)."""
        done = subprocess.run([str(a) for a in args], cwd=self.root, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                              text=True, errors="replace", **more)
        (self.folder / log).write_text(done.stdout + done.stderr, encoding="utf-8")
        return done.returncode, done.stdout

    def xtask(self, *args, log):
        return self.run(["cargo", "run", "-q", "--locked", "-p", "xtask", "--", *args], log)

    def receipts(self):
        _, out = self.xtask("prepush", self.tip, "--base", self.since, "--receipts", log="receipts.txt")
        rows = [json.loads(line) for line in out.splitlines() if line.startswith("{")]
        if len(rows) != int(self.git("rev-list", "--count", f"{self.since}..{self.tip}")):
            self.results["receipts"] = "not every commit was looked up"
        for row in rows:
            word = {"none": "no receipt", "open": f"open for {row['hours']} hours"}.get(row["verdict"], row["verdict"])
            self.results[f"receipt {row['commit'][:12]}"] = word if row["finding"] else "ok"

    def gate(self):
        # Held against itself, so that only what stands is judged. Who raised a count, and with what ruling, was judged at each push.
        for step in ("rules", "format", "clippy", "lints"):
            code, _ = self.xtask("prepush", self.tip, "--base", self.tip, "--only", step, "--jobs", str(self.jobs), log=f"gate-{step}.txt")
            self.results[f"gate {step}"] = "ok" if code == 0 else f"exit {code}"
        # The gate lets a stale status block pass, so that no push waits for one. Here it shows.
        code, _ = self.xtask("lint", "docs", log="docs.txt")
        self.results["lint docs"] = "ok" if code == 0 else f"exit {code}"

    def rust(self, rows="rust.jsonl"):
        known = self.folder / "none-known.json"
        known.write_text('{"known": []}\n')
        before = self.folder / "before.jsonl"
        if (self.folder / "rust.jsonl").exists():
            shutil.copyfile(self.folder / "rust.jsonl", before)
        (self.folder / rows).unlink(missing_ok=True)
        args = ["--commit", self.tip, "--known", known, "--output", self.folder / rows, "--logs", self.folder / "logs", "--jobs", self.jobs,
                "--parallel", self.jobs, "--before", before, "--root", self.root]
        self.run([sys.executable, "-B", "scripts/delivery/workspace_tests.py", *args], "rust.txt")
        if not (self.folder / rows).exists():
            self.results["rust"] = "did not run"
            return []
        found = [json.loads(line) for line in (self.folder / rows).read_text().splitlines()]
        self.results.update((f"rust {r['crate']}/{r['kind']}/{r['target']}", verdict_of_program(r)) for r in found)
        return found

    def python(self):
        names = [name for name in self.git("ls-files", "scripts", "planning").split() if re.search(r"(^|/)test_[^/]*\.py$", name)]
        texts = {name: (self.root / name).read_text(encoding="utf-8") for name in names}
        self.results.update((f"portable {name}", "names /dev/shm") for name in unportable(texts))
        # The archive suites refuse an intake in a temporary folder. The clone may lie in the system's, but never in this one.
        temp = self.folder / "tmp"
        temp.mkdir(exist_ok=True)
        env = {key: value for key, value in os.environ.items() if key not in ("BIG_SCRATCH", "BUILD_SSD")} | {"TMPDIR": str(temp)}
        calls = [(f"python {name}", (self.root / name).parent, [pathlib.Path(name).name]) for name in names]
        self.results.update((unit, verdict_of_suite(code, text)) for unit, code, text in self.beside(calls, env))

    def beside(self, calls, env):
        """Runs Python scripts side by side, each call as (unit, folder, arguments). Gives (unit, exit, output)."""

        def play(call):
            unit, folder, args = call
            try:
                done = subprocess.run([sys.executable, "-B", *args], cwd=folder, env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                                      stderr=subprocess.STDOUT, text=True, errors="replace", timeout=1800)
                code, text = done.returncode, done.stdout
            except subprocess.TimeoutExpired:
                code, text = "after 1800 s", ""
            (self.folder / "logs" / (re.sub(r"[^\w.-]+", "-", unit) + ".log")).write_text(text, encoding="utf-8")
            return unit, code, text

        (self.folder / "logs").mkdir(exist_ok=True)
        with concurrent.futures.ThreadPoolExecutor(self.jobs) as pool:
            return list(pool.map(play, calls))

    def plant(self):
        # Without `--check` some of these scripts would write their table anew, so one that does not know the option is left alone.
        names = [name for name in self.git("ls-files", "scripts/plant").split() if name.endswith("_reference.py")]
        calls = [[name, "--check"] for name in names if '"--check"' in (self.root / name).read_text(encoding="utf-8")]
        calls += [["scripts/plant/check_labels.py"], ["scripts/plant/check_labels.py", "--self-test"]]
        # One thread each, since they run side by side already.
        env = os.environ | {"OMP_NUM_THREADS": "1", "OPENBLAS_NUM_THREADS": "1"}
        ends = self.beside([("plant " + " ".join([pathlib.Path(call[0]).name, *call[1:]]), self.root, call) for call in calls], env)
        self.results.update((unit, "ok" if code == 0 else f"exit {code}") for unit, code, _ in ends)
        code, _ = self.run(["bash", "scripts/e2e/rc_33_crude_day.sh", self.folder / "crude-day"], "crude-day.txt")
        self.results["plant a day from crude"] = "ok" if code == 0 else f"exit {code}"
        self.notes.append("check_figures.py did not run: it compares the fixtures with papers that are not in the repository")

    def readme(self):
        code, _ = self.run(["bash", "scripts/e2e/rc_04_readme_examples.sh", self.folder / "readme", self.jobs], "readme.txt")
        self.results["readme commands and numbers"] = "ok" if code == 0 else f"exit {code}"

    def speed(self, few=5, many=20):
        """The lowest median of a few rounds. A busy host makes a round slow and never fast, so an hour that seems slow gets more rounds."""
        record = hashlib.sha256((self.root / HOUR_COST).read_bytes()).hexdigest()
        kept = self.folder / "best-hour.json"
        known = json.loads(kept.read_text()) if kept.exists() else {}
        best, now, done = known.get("us", {}) if known.get("hour_cost") == record else {}, {}, 0
        while done < few or (done < many and slower(best, now)):
            code, out = self.run(["cargo", "run", "-q", "--release", "--locked", "-p", "forl-world", "--example", "plant_scaling", "time"], "speed.txt")
            rows = [json.loads(line) for line in out.splitlines() if line.startswith("{")]
            if code or len(rows) != 6:
                self.results["speed"] = f"exit {code}, {len(rows)} of 6 hours timed"
                return
            for row in rows:
                name = f"{row['size']} after {row['releases']} releases"
                now[name] = min(now.get(name, row["median_us"]), row["median_us"])
            done += 1
        over = slower(best, now)
        self.results.update((f"speed {name}", over.get(name, "ok")) for name in now)
        kept.write_text(json.dumps({"hour_cost": record, "us": {name: min(us, best.get(name, us)) for name, us in now.items()}}) + "\n")
        self.notes.append(f"an hour, the best of {done} rounds: " + ", ".join(f"{name} {us:.0f} us" for name, us in now.items()))

    def stall(self):
        code, _ = self.xtask("lint", "wip", "--stall", log="stall.txt")
        self.results["stall"] = "ok" if code == 0 else f"exit {code}"


def spent():
    used = resource.getrusage(resource.RUSAGE_CHILDREN)
    return (used.ru_utime + used.ru_stime) / 3600


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("folder", type=pathlib.Path)
    parser.add_argument("--root", type=pathlib.Path, default=pathlib.Path.cwd())
    parser.add_argument("--jobs", type=int, default=8)
    parser.add_argument("--core-hours", type=float, default=24)
    parser.add_argument("--plain", action="store_true")
    parser.add_argument("--only", type=lambda text: text.split(","), default=list(PARTS))
    try:
        args = parser.parse_args(argv)
    except SystemExit as stop:
        return 9 if stop.code else 0
    if set(args.only) - set(PARTS):
        print(f"nightly: no part {', '.join(sorted(set(args.only) - set(PARTS)))}", file=sys.stderr)
        return 9
    root, folder = args.root.resolve(), args.folder.resolve()
    folder.mkdir(parents=True, exist_ok=True)
    kept = folder / "last.json"
    last = json.loads(kept.read_text()) if kept.exists() else {}
    os.environ.update(OPTIMISED, CARGO_PROFILE_DEV_OPT_LEVEL="0" if args.plain else "1", CARGO_INCREMENTAL="0", CARGO_PROFILE_DEV_DEBUG="0")
    night = Night(root, folder, args.jobs, last)
    if night.git("status", "--porcelain"):
        print("nightly: the clone is not clean", file=sys.stderr)
        return 5
    if not night.since:
        print(f"nightly: this commit has no {GATE}", file=sys.stderr)
        return 5
    began = datetime.datetime.now(datetime.timezone.utc)
    if args.plain:
        optimised = folder / "rust.jsonl"
        if not optimised.exists() or json.loads(optimised.read_text().splitlines()[0])["commit"] != night.tip:
            print("nightly: --plain compares with an optimised night at the same commit; run that first", file=sys.stderr)
            return 5
        rows = night.rust("plain.jsonl")
        night.results |= {f"plain {line}": "differs" for line in differ(rows, [json.loads(line) for line in optimised.read_text().splitlines()])}
    else:
        needs = [name for part, names in MODULES.items() if part in args.only for name in names]
        lacks = missing(TOOLS, needs) if needs else []
        night.results |= {f"tool {name}": "missing" for name in lacks}
        hours = (began.timestamp() - last["at"]) / 3600 if last else 0
        if hours > 36:
            night.notes.append(f"no night ran for {hours:.0f} hours")
        for part in PARTS:
            if part not in args.only:
                continue
            begin = time.monotonic()
            if spent() > args.core_hours:
                night.results[part] = f"not run: {spent():.1f} core-hours are used"
                continue
            getattr(night, part)()
            print(f"{part}: {time.monotonic() - begin:.0f} s, {spent():.1f} core-hours so far", file=sys.stderr)

    red = {unit: result for unit, result in night.results.items() if not good(result)}
    turned = [] if args.plain else changes({u: r for u, r in last.get("results", {}).items() if not u.startswith("receipt ")}, night.results) if last else []
    moved = night.since != night.tip
    gained = news(night.git("diff", "-U0", night.since, night.tip, "--", *OWNER), night.git("log", "--format=%B", f"{night.since}..{night.tip}")) if moved else []
    kinds = {}
    for unit, result in night.results.items():
        fine, bad = kinds.get(unit.split()[0], (0, 0))
        kinds[unit.split()[0]] = (fine + good(result), bad + (not good(result)))
    out = {"schema": "forl.nightly.v0", "tip": night.tip, "since": night.since, "at": int(began.timestamp()), "day": began.strftime("%Y-%m-%d"),
           "plain": args.plain, "parts": ["rust"] if args.plain else args.only, "core_hours": round(spent(), 2), "budget": args.core_hours, "notes": night.notes,
           "news": gained, "changed": turned, "results": night.results}
    (folder / f"{out['day']}{'-plain' if args.plain else ''}.json").write_text(json.dumps(out, indent=1) + "\n")
    if not args.plain and args.only == list(PARTS):
        kept.write_text(json.dumps(out) + "\n")

    print(f"{out['day']} {night.tip[:12]}{' without optimisation' if args.plain else ''}: {len(red)} red of {len(night.results)}, {out['core_hours']} core-hours of {args.core_hours:g}")
    print("  " + ", ".join(f"{kind} {fine} good {bad} red" for kind, (fine, bad) in kinds.items()))
    for title, lines in (("note", night.notes), ("red", [f"{unit}: {result}" for unit, result in red.items()]),
                         ("skips", [f"{unit}: {result}" for unit, result in night.results.items() if result.endswith("skipped")]),
                         ("changed", [f"{unit}: {old} -> {new}" for unit, old, new in turned]), ("new in the owner's records", gained),
                         ("commit", night.git("log", "--format=%h %s", f"{night.since}..{night.tip}").splitlines() if turned and moved else [])):
        for line in lines:
            print(f"  {title}: {line[:300]}")
    return 8 if red else 0


if __name__ == "__main__":
    sys.exit(main())
