"""Steps 2 to 5 of bd_094_spike_a.sh.

Usage: python3 -I scripts/e2e/bd_094_spike_a.py PROGRAM WORK OUT TRIPLE DAYS [--optimized]
Exit 0, or the number of the first step that does not hold. Prints both numbers."""
import datetime
import json
import os
import pathlib
import subprocess
import sys
import time

PROGRAM, WORK, OUT, TRIPLE, DAYS, *OPTIMIZED = sys.argv[1:]
WORK, OUT = pathlib.Path(WORK), pathlib.Path(OUT)
STAGES = ("flash", "tears", "allocation", "observation", "logs")
BUDGET = ("FORL_JOB_CORES", "FORL_JOB_MEM_GB", "FORL_JOB_WALL_MIN")
ORIGIN = ("host", "cores", "memory_gb", "wall_min", "toolchain", "closure", "closure_id")


class Broken(Exception):
    """A step that does not hold."""


def b3(data):
    return subprocess.run(["b3sum", "--no-names"], input=data, capture_output=True, check=True).stdout.decode().strip()


def now():
    return datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%S.%fZ")


def add(name, record):
    with (OUT / name).open("a") as file:
        file.write(json.dumps(record) + "\n")


def ask(step, test, *args, budget=True, want=0):
    """Runs the program, writes down what it did, and gives its last record."""
    env = {name: value for name, value in os.environ.items() if budget or name not in BUDGET}
    began, clock = now(), time.monotonic()
    done = subprocess.run([PROGRAM, *args], stdin=subprocess.DEVNULL, capture_output=True, env=env, check=False)
    lines = done.stdout.decode().splitlines()
    record = json.loads(lines[-1]) if lines else {}
    asked = ["$SCRATCH" + arg.removeprefix(str(WORK)) if arg.startswith(str(WORK)) else arg for arg in args]
    add("e2e.jsonl", {
        "ts_utc": began, "bead": "BD-094", "test": test, "step": step, "input_digests": {"args": b3(json.dumps(asked).encode())}, "args": asked,
        "output_digest": b3(done.stdout), "exit_code": done.returncode, "refusal_code": record.get("code"),
        "duration_s": round(time.monotonic() - clock, 3), "host": {"triple": TRIPLE, "scope": "native"},
    })
    if done.returncode != want:
        raise Broken(f"{test}: exit {done.returncode} and not {want}: {done.stderr.decode()[-500:]}")
    return record


def journal(name):
    folder = WORK / name
    folder.mkdir()
    return str(folder)


def refusals():
    for test, code, want, budget, args in [
        ("no job budget", 919, 2, False, []),
        ("the work runs out", 903, 4, True, ["--work", "200"]),
    ]:
        record = ask(2, test, "rate", "2", journal(f"refused-{code}"), *args, budget=budget, want=want)
        if record.get("code") != code or any("refinery_years" in key for key in record):
            raise Broken(f"{test}: {record}")
        add("refusal.jsonl", {"ts_utc": now(), "bead": "BD-094", **record})
    print("step 2: 919 without a budget, 903 and no rate when the work runs out")


def stubs():
    for stage in STAGES:
        record = ask(3, f"without {stage}", "rate", "2", journal(f"without-{stage}"), "--without", stage)
        if record["refinery_years_per_core_hour"] is not None or record["invalid"] != f"without {stage}":
            raise Broken(f"without {stage}: {record}")
        add("perf.jsonl", record)
    print("step 3: without any one stage there is no rate")


def measured(step, test, *args):
    record = ask(step, test, *args)
    lacks = [key for key in ORIGIN if record.get(key) in (None, "")]
    if lacks:
        raise Broken(f"{test}: the record lacks {lacks}")
    add("perf.jsonl", record)
    return record


def rate():
    record = measured(4, "the rate", "rate", DAYS, journal("rate"), *OPTIMIZED)
    rate = record["refinery_years_per_core_hour"]
    print(f"step 4: G-SP-03a {rate} refinery-years per core-hour over {DAYS} days: {record['readout']}")


def forks():
    record = measured(5, "the forks", "forks", "30")
    reportable = record["cores_used"] >= 8
    if reportable == record["readout"].startswith("NotReportable"):
        raise Broken(f"the forks: {record}")
    print(f"step 5: G-SP-03b {record['wall_s']} s for 64 forks of 30 days on {record['cores_used']} cores: {record['readout']}")


for name in ("perf.jsonl", "refusal.jsonl", "e2e.jsonl"):
    (OUT / name).write_text("")
for number, step in enumerate((refusals, stubs, rate, forks), 2):
    try:
        step()
    except (Broken, KeyError, ValueError) as error:
        print(f"bd_094: step {number}: {error}", file=sys.stderr)
        sys.exit(number)
