#!/usr/bin/env python3
"""The lanes of BD-026: runs a job within its declared budget, measures it, and writes the runner-neutral receipt (§62.6, `forl.receipt.v1`).

  lane.py run JOB FOLDER --xtask FILE --commit SHA [--base SHA] [--runner NAME] [--lanes FILE] [--root CLONE]
  lane.py night FILE... [--lanes FILE]     the core-hours of each night over all hosts, and what KILL-VV-COST's record reads
  lane.py same RECEIPT RECEIPT             whether two runs claim the same thing, whichever runner made them
  lane.py check [--lanes FILE]             the table alone

`run` keeps in FOLDER: `receipts.jsonl`; `runs.jsonl` with elapsed time, used cores, memory and artifacts of each run; and the job's output. It gives
the job's own exit. A job without a budget is refused with 919, exit 2, before anything runs. A job never sees a credential that could publish. A job whose
verdict is still open gets no receipt: a receipt can only say pass or fail.
Exits of the others: 0 yes; 8 a finding; 2 a table or call that is wrong; 5 something could not be read.
"""
import argparse
import datetime
import json
import os
import pathlib
import platform
import re
import resource
import subprocess
import sys
import time
import tomllib

BUDGET = ("cores", "mem_gb", "wall_min")
ALWAYS = {"RG0", "RGR"}
# What cargo, GitHub, npm and a signer read to publish something. A build or a test is no permission to release.
PUBLISHES = ("CARGO_REGISTRY_TOKEN", "CARGO_REGISTRIES_CRATES_IO_TOKEN", "GH_TOKEN", "GITHUB_TOKEN", "NPM_TOKEN", "MINISIGN_PASSWORD", "COSIGN_PASSWORD")
INPUTS = ("Cargo.lock", "Cargo.toml", "rust-toolchain.toml")
# What a receipt claims. Who ran it, when, how long and on which machine is not among it.
CLAIM = ("source_commit", "job_manifest", "dependency_closure", "toolchain", "host", "result", "artifacts", "job_budget")


class Stop(Exception):
    def __init__(self, code, text):
        super().__init__(text)
        self.code = code


def table(path):
    """The lanes, with every rule about them checked."""
    try:
        lanes = tomllib.loads(path.read_text(encoding="utf-8"))
    except OSError as error:
        raise Stop(5, str(error)) from error
    except tomllib.TOMLDecodeError as error:
        raise Stop(2, f"{path.name}: {error}") from error
    if lanes.get("schema") != "forl.lanes.v1" or not lanes.get("job") or not lanes.get("cap_core_hours", 0) > 0:
        raise Stop(2, f"{path.name}: needs the schema forl.lanes.v1, a cap above zero and at least one job")
    for arm in ("usual", "fallback"):
        if ALWAYS - set(lanes.get("every_commit", {}).get(arm, [])):
            raise Stop(2, f"{path.name}: RG0 and RGR never leave the lane of every commit, and `{arm}` lacks one")
    for job in lanes["job"]:
        lacks = [key for key in BUDGET if isinstance(job.get(key), bool) or not isinstance(job.get(key), (int, float)) or job[key] <= 0]
        if lacks or not isinstance(job["cores"], int):
            raise Stop(2, f"919 job_budget_undeclared: job `{job.get('name')}` lacks positive {', '.join(lacks) or 'whole cores'}")
        if job.get("lane") not in ("every-commit", "nightly") or not job.get("command"):
            raise Stop(2, f"{path.name}: job `{job['name']}` needs a lane and a command")
    every = {tier for job in lanes["job"] if job["lane"] == "every-commit" for tier in job["tiers"]}
    if set(lanes["every_commit"]["usual"]) - every:
        raise Stop(2, f"{path.name}: no job of every commit runs {', '.join(sorted(set(lanes['every_commit']['usual']) - every))}")
    return lanes


def manifest(job):
    """What the job is, without where it runs: the same bytes under every runner."""
    return json.dumps({"schema": "forl.job.v1", **{key: job[key] for key in ("name", "lane", "tiers", "command", *BUDGET)}}, sort_keys=True) + "\n"


def verdict(job, folder, code):
    """The job's end without its times, so that two hosts with the same findings write the same bytes."""
    said = (folder / f"{job['name']}.log").read_text(encoding="utf-8", errors="replace")
    found = {step: f"{count} findings" for step, count in re.findall(r"^(\w+): (\d+) findings", said, re.M)}
    if job.get("verdict"):
        kept = folder / job["verdict"]
        results = json.loads(kept.read_text(encoding="utf-8")).get("results", {}) if kept.exists() else {}
        found |= {unit: result for unit, result in results.items() if not unit.startswith("receipt ")}
    return json.dumps({"exit": code, "results": found}, sort_keys=True, indent=1) + "\n"


def inputs(root, folder, commit):
    """The files that fix the build, as they are in the commit: the clone may stand on another one, or have no files at all."""
    if subprocess.run(["git", "cat-file", "-e", commit + "^{commit}"], cwd=root, capture_output=True, check=False).returncode != 0:
        return {name: root / name for name in INPUTS}
    for name in INPUTS:
        (folder / name).write_bytes(subprocess.run(["git", "show", f"{commit}:{name}"], cwd=root, capture_output=True, check=True).stdout)
    return {name: folder / name for name in INPUTS}


def run(args):
    lanes = table(args.lanes)
    job = next((job for job in lanes["job"] if job["name"] == args.job), None)
    if job is None:
        raise Stop(2, f"no job `{args.job}`")
    root, folder = args.root.resolve(), args.folder.resolve()
    folder.mkdir(parents=True, exist_ok=True)
    words = {"xtask": str(args.xtask.resolve()), "folder": str(folder), "commit": args.commit, "base": args.base or args.commit}
    command = [word.format(**words) for word in job["command"]]
    env = {key: value for key, value in os.environ.items() if key not in PUBLISHES}
    env |= {"FORL_JOB_CORES": str(job["cores"]), "FORL_JOB_MEM_GB": str(job["mem_gb"]), "FORL_JOB_WALL_MIN": str(job["wall_min"])}
    began, before = time.monotonic(), resource.getrusage(resource.RUSAGE_CHILDREN)
    # What the job says goes on as it comes, so that whoever waits sees how far it is.
    log = open(folder / f"{job['name']}.log", "wb")
    with log, subprocess.Popen(command, cwd=root, env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT) as child:
        for line in child.stdout:
            log.write(line)
            sys.stderr.buffer.write(line)
            sys.stderr.buffer.flush()
    code = child.returncode
    wall, after = time.monotonic() - began, resource.getrusage(resource.RUSAGE_CHILDREN)
    used = after.ru_utime + after.ru_stime - before.ru_utime - before.ru_stime
    # Linux counts the largest process in KiB, macOS in bytes.
    largest = after.ru_maxrss / (2**30 if platform.system() == "Darwin" else 2**20)
    names = {"job_manifest": folder / f"{job['name']}.job.json", "verdict": folder / f"{job['name']}.verdict.json"}
    names["job_manifest"].write_text(manifest(job), encoding="utf-8")
    names["verdict"].write_text(verdict(job, folder, code), encoding="utf-8")
    now = datetime.datetime.now(datetime.timezone.utc)
    for tool, name in ((["rustc", "-Vv"], "rustc.txt"), (["cargo", "-V"], "cargo.txt")):
        (folder / name).write_text(subprocess.run(tool, cwd=root, capture_output=True, text=True, check=True).stdout, encoding="utf-8")
    fixed = inputs(root, folder, args.commit)
    channel = tomllib.loads(fixed["rust-toolchain.toml"].read_text(encoding="utf-8"))["toolchain"]["channel"]
    host = f"{platform.machine()}-{platform.system().lower()}"
    call = [words["xtask"], "receipt", "write", "--out", folder / "receipts.jsonl", "--root", root, "--bead", "BD-026", "--ts-utc", now.strftime("%Y-%m-%dT%H:%M:%SZ"),
            "--rustc-vv", folder / "rustc.txt", "--cargo-v", folder / "cargo.txt", "--channel", channel, "--profile", "test", "--source-commit", args.commit,
            "--job-manifest", names["job_manifest"], "--host-scope", "OneHost", "--host-label", host, "--result", "pass" if code == 0 else "fail",
            "--verified-by", "LocalSelfVerified", "--note", f"runner: {args.runner}", "--note", "a run of builds and tests; it permits no release"]
    call += [] if code == 0 else ["--failed-step", job["name"]]
    call += [word for name in INPUTS for word in ("--input", f"{name}={fixed[name]}")]
    call += [word for name, path in names.items() for word in ("--artifact", f"{name}={path}")]
    unfinished = code == 0 and re.search(r'"verdict": ?"open"', (folder / f"{job['name']}.log").read_text(encoding="utf-8", errors="replace")) is not None
    wrote = None if unfinished else subprocess.run([str(word) for word in call], cwd=root, env=env, capture_output=True, text=True, check=False)
    row = {"schema": "forl.lane_run.v1", "utc": now.strftime("%Y-%m-%dT%H:%M:%SZ"), "night": (now - datetime.timedelta(hours=12)).strftime("%Y-%m-%d"),
           "job": job["name"], "lane": job["lane"], "commit": args.commit, "host": host, "runner": args.runner, "exit": code, "wall_s": round(wall, 1),
           "core_hours": round(used / 3600, 3), "cores_used": round(used / wall, 2), "largest_process_gb": round(largest, 2),
           "over": [what for what, over in (("wall_min", wall > 60 * job["wall_min"]), ("cores", used / wall > 1.1 * job["cores"]), ("mem_gb", largest > job["mem_gb"])) if over],
           "artifacts": {name: path.name for name, path in names.items()} | {"output": f"{job['name']}.log"}, "open": unfinished, "receipt": wrote is not None and wrote.returncode == 0}
    with open(folder / "runs.jsonl", "a", encoding="utf-8") as out:
        out.write(json.dumps(row) + "\n")
    print(json.dumps(row))
    if wrote is not None and wrote.returncode != 0:
        raise Stop(5, f"no receipt: {wrote.stderr.strip()}")
    return code


def night(args):
    """KILL-VV-COST binds from M1 on. Until then its record reads Pending without a measurement and NotFired with one, and an excess is written down."""
    cap, rows = table(args.lanes)["cap_core_hours"], []
    for path in args.files:
        rows += [json.loads(line) for line in path.read_text(encoding="utf-8").splitlines() if line.strip()]
    nights = {}
    for row in rows:
        if row["lane"] == "nightly":
            nights.setdefault(row["night"], []).append(row)
    out = [{"night": day, "core_hours": round(sum(row["core_hours"] for row in runs), 2), "wall_s": round(sum(row["wall_s"] for row in runs), 1),
            "largest_process_gb": max(row["largest_process_gb"] for row in runs), "hosts": sorted({row["host"] for row in runs}),
            "red": sorted({f"{row['job']} on {row['host']}" for row in runs if row["exit"] != 0})} for day, runs in sorted(nights.items())]
    over = [one["night"] for one in out if one["core_hours"] > cap]
    print(json.dumps({"schema": "forl.kill_record.v1", "kill": "KILL-VV-COST", "state": "NotFired" if out else "Pending", "binds_from": "M1", "cap_core_hours": cap,
                      "nights": out, "over_the_cap": over}, indent=1))
    return 8 if over else 0


def same(args):
    ends = []
    for path in args.files:
        lines = [line for line in path.read_text(encoding="utf-8").splitlines() if line.strip()]
        if not lines:
            raise Stop(5, f"{path} holds no receipt")
        ends.append(json.loads(lines[-1])["run"])
    if len(ends) != 2:
        raise Stop(2, "`same` compares two receipts")
    other = [key for key in CLAIM if ends[0].get(key) != ends[1].get(key)]
    print(json.dumps({"same_claim": not other, "differs_in": other}))
    return 8 if other else 0


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    here = pathlib.Path(__file__).resolve().parent / "lanes.toml"
    verbs = parser.add_subparsers(dest="verb", required=True)
    one = verbs.add_parser("run")
    one.add_argument("job")
    one.add_argument("folder", type=pathlib.Path)
    one.add_argument("--xtask", type=pathlib.Path, required=True)
    one.add_argument("--commit", required=True)
    one.add_argument("--base")
    one.add_argument("--runner", default="dsr")
    one.add_argument("--root", type=pathlib.Path, default=pathlib.Path.cwd())
    for verb in ("night", "same"):
        verbs.add_parser(verb).add_argument("files", type=pathlib.Path, nargs="+")
    verbs.add_parser("check")
    for verb in verbs.choices.values():
        verb.add_argument("--lanes", type=pathlib.Path, default=here)
    args = parser.parse_args(argv)
    try:
        if args.verb == "check":
            table(args.lanes)
            return 0
        return {"run": run, "night": night, "same": same}[args.verb](args)
    except Stop as stop:
        print(f"lane: {stop}", file=sys.stderr)
        return stop.code
    except (OSError, ValueError, KeyError) as error:
        print(f"lane: {error!r}", file=sys.stderr)
        return 5


if __name__ == "__main__":
    sys.exit(main())
