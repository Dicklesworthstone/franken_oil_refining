"""Runs the tests that carry a bead's criteria, each by its name, and writes down what they said.

Usage: python3 -I scripts/e2e/named_tests.py BEAD SCRIPT OUT < TABLE, from the root of the repository, with b3sum.

Each line of TABLE is "CRATE TEST NAME...": the test program TEST of CRATE has these tests, among others, and all of the program pass. TEST may be
"--doc", and CRATE may be "CRATE/FEATURE". A name that is not there any more is a failure too.

Exit 2 and refusal 919 without the job budget (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN). Exit 1 if a git checkout is not the commit that
FORL_SOURCE_COMMIT names, or differs from it. Else 0, or 3 if a test program failed.

OUT/<triple>/ receives tests.txt, e2e.jsonl with one line for each program, and manifest.txt. A test that prints "case {...}" hands its values to that
line, so digests can be compared between machines."""
import datetime
import json
import os
import pathlib
import subprocess
import sys
import time

BUDGET = ("FORL_JOB_CORES", "FORL_JOB_MEM_GB", "FORL_JOB_WALL_MIN")


def run(*args):
    return subprocess.run([str(arg) for arg in args], stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, check=False)


def b3(data):
    return subprocess.run(["b3sum", "--no-names"], input=data, capture_output=True, check=True).stdout.decode().strip()


def commit(out):
    """The commit of this tree, which is a checkout of it or was unpacked from it."""
    named, head = os.environ.get("FORL_SOURCE_COMMIT", ""), run("git", "rev-parse", "HEAD")
    if head.returncode:
        return named
    head = head.stdout.decode().strip()
    status = run("git", "status", "--porcelain", "--untracked-files=all").stdout.decode().splitlines()
    changed = [line for line in status if not line[3:].startswith(str(out))]
    if named not in ("", head) or changed:
        print(f"this is not {named or head}: HEAD is {head}, and {len(changed)} files differ", file=sys.stderr)
        sys.exit(1)
    return head


def program(cores, crate, test, names):
    """What cargo said, what is wrong with it, how many tests passed, and what they printed for us."""
    target = [test] if test == "--doc" else ["--test", test]
    crate, _, feature = crate.partition("/")
    package = ["-p", crate, *(["--features", feature] if feature else [])]
    done = run("cargo", "test", "--locked", "-j", cores, *package, *target, "--", "--nocapture", "--test-threads", 1)
    text = done.stdout.decode()
    lines = text.splitlines()
    # With --nocapture the line of a test may go on with what the test prints.
    there = {word for line in lines if line.startswith("test ") for word in line.split(" ... ")[0].split()}
    good = [int(line.split()[3]) for line in lines if line.startswith("test result: ok.")]
    findings = [f"{name} is not there" for name in names if name not in there]
    # Doc tests come in two groups, those that run and those that must not compile, and each group has a result of its own.
    if done.returncode or not good or (len(good) != 1 and test != "--doc"):
        findings.append(f"exit {done.returncode}")
    cases = [json.loads(line[line.index("case {") + 5:]) for line in lines if "case {" in line]
    return f"# command: cargo test {' '.join(package + target)}\n{text}", findings, sum(good), cases


def main():
    bead, script, out = sys.argv[1], sys.argv[2], pathlib.Path(sys.argv[3])
    for name in BUDGET:
        if not os.environ.get(name):
            print(f"FORL-REF-919 job_budget_undeclared: {name} is unset", file=sys.stderr)
            return 2
    cores, memory, minutes = (os.environ[name] for name in BUDGET)
    budget = {"cores": int(cores), "mem_gb": float(memory), "wall_min": float(minutes)}
    table = [line.split() for line in sys.stdin.read().splitlines() if line.strip()]
    revision = commit(out)
    triple = next(line[6:] for line in run("rustc", "-vV").stdout.decode().splitlines() if line.startswith("host: "))
    mine = out / triple
    mine.mkdir(parents=True, exist_ok=True)
    said, log, failed = f"# revision: {revision}; host: {triple}\n", "", False
    for crate, test, *names in table:
        began = time.monotonic()
        text, findings, passed, cases = program(budget["cores"], crate, test, names)
        for path, name in ((os.environ.get("CARGO_TARGET_DIR"), "$CARGO_TARGET_DIR"), (os.getcwd(), ".")):
            text = text.replace(path, name) if path else text
        said += text
        failed |= bool(findings)
        log += json.dumps({
            "profile": "e2e", "ts_utc": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"), "bead": bead, "test": script,
            "step": f"{crate}/{test}", "revision": revision, "output": b3(text.encode()), "exit": 3 if findings else 0, "findings": findings,
            "passed": passed, "cases": cases, "duration_ms": round(1000 * (time.monotonic() - began)), "host": triple, "scope": "OneHost",
            "job_budget": budget}) + "\n"
        print(f"{crate}/{test}: {'; '.join(findings) or 'ok'}, {passed} passed", *cases, flush=True)
    (mine / "tests.txt").write_text(said)
    (mine / "e2e.jsonl").write_text(log)
    (mine / "manifest.txt").write_text("".join(f"{b3((mine / name).read_bytes())}  {name}\n" for name in ("e2e.jsonl", "tests.txt")))
    return 3 if failed or not table else 0


sys.exit(main())
