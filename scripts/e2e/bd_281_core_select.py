"""Steps 2 to 6 of scripts/e2e/bd_281_core_select.sh, which describes them.

bd_281_core_select.py XTASK WORK ALL TRIPLE REVISION CORES     (run at the repository's root)

Exit 0, or the number of the first step that does not hold, or 9 if this script itself fails.
"""

import json
import os
import pathlib
import shutil
import subprocess
import sys
import time
import tomllib
import traceback

XTASK, WORK, ALL, TRIPLE, REVISION, CORES = sys.argv[1:7]
WORK, ALL = pathlib.Path(WORK), pathlib.Path(ALL)
OUT = ALL / TRIPLE
LOCK = pathlib.Path("franken-stack.lock")
ROOTS = [(str(WORK), "$SCRATCH"), (str(pathlib.Path.cwd()), "."), (str(pathlib.Path.home()), "$HOME")]
GATE = (OUT / "gate.jsonl").open("w")


def scrub(text):
    for path, name in ROOTS:
        text = text.replace(path, name)
    return text


def write(line):
    line["ts_utc"] = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
    GATE.write(scrub(json.dumps(line, sort_keys=True)) + "\n")
    GATE.flush()


def say(step, name, ok, control="honest", clause=None, **detail):
    """One line of the gate's record. `clause` is the clause of G-SUB-RESOLVE that it is about, under forl-vv's name for it."""
    line = {"bead": "BD-281", "log_profile": "gate", "step": step, "name": name, "control": control, "holds": ok, "detail": detail,
            "gate": {"arm": "G-SUB-RESOLVE"}, "host": {"scope": "native", "triple": TRIPLE}, "test": "scripts/e2e/bd_281_core_select.sh"}
    if clause:
        line["clause"] = clause
    write(line)
    print(f"step {step}: {name}: {'holds' if ok else 'DOES NOT HOLD ' + json.dumps(detail)[:600]}")
    if not ok:
        sys.exit(step)


def run(*args, **more):
    done = subprocess.run([str(a) for a in args], capture_output=True, text=True, stdin=subprocess.DEVNULL, env={**os.environ, **more})
    return done.returncode, done.stdout, done.stderr


def lines(text):
    return [json.loads(line) for line in text.splitlines()]


def preflight():
    """Step 2: the first line binds the run to the committed lock, and another lock is refused through the command."""
    code, out, err = run(XTASK, "digest", LOCK)
    if code != 0:
        raise RuntimeError(err)
    write({"kind": "preflight", "mode": "committed", "stack": out.split()[0], "revision": REVISION, "host": TRIPLE})
    text = LOCK.read_text()
    say(2, "the lock at the root is a committed one", text.count('state = "committed"\n') == 1)
    code, out, err = run(XTASK, "check-deps", "--lock", LOCK)
    refused = [r for r in lines(out) if r["kind"] == "refusal"]
    say(2, "the committed lock proceeds", code == 0 and not refused, exit=code, stderr=err[-400:])
    sums = [p["identity"] for p in tomllib.loads(text)["package"] if p["name"] == "asupersync"]
    changed = WORK / "changed.lock"
    changed.write_text(text.replace(sums[0], "sha256:" + "0" * 64))
    code, out, _ = run(XTASK, "check-deps", "--lock", changed)
    refused = [r["refusal"] for r in lines(out) if r["kind"] == "refusal"]
    say(2, "a changed lock is refused 901, exit 8", code == 8 and len(sums) == 1 and [r.get("code") for r in refused] == [901],
        control="planted", exit=code, refused=refused)


def smoke():
    """Step 3: the locked graph builds here, and what stands on the foundations runs."""
    code, _, err = run("cargo", "build", "--locked", "--workspace", "-j", CORES)
    say(3, "the workspace builds from the locked graph", code == 0, clause="locked_smoke", exit=code, tail=err[-600:])
    crates = ["forl-qty", "forl-runtime", "forl-store", "forl-thermo-bridge", "forl-types"]
    for crate in crates:
        code, out, err = run("cargo", "test", "--locked", "-j", CORES, "-p", crate)
        results = [line for line in out.splitlines() if line.startswith("test result: ")]
        passed = sum(int(line.split()[3]) for line in results)
        say(3, f"the tests of {crate}, which names a foundation, pass", code == 0 and passed > 0, clause="locked_smoke",
            exit=code, passed=passed, tail=(out + err)[-600:] if code else "")


def candidate():
    """Step 4: BD-039's run on this tree. Its lines about a clause of the gate are taken over as they are."""
    out = WORK / "bd_039"
    code, said, err = run("bash", "scripts/e2e/bd_039_resolve_candidate.sh", FORL_BD039_OUT=out)
    record = out / TRIPLE / "gate.jsonl"
    of_clauses = [line for line in lines(record.read_text()) if "clause" in line] if record.is_file() else []
    for line in of_clauses:
        GATE.write(json.dumps(line, sort_keys=True) + "\n")
    say(4, "BD-039's run holds on this tree", code == 0 and bool(of_clauses), exit=code, tail=(said + err)[-600:] if code else "")
    shutil.copyfile(out / "receipts" / f"{TRIPLE}-production.json", OUT / "bd_039.json")
    made = (out / TRIPLE / "franken-stack.lock").read_text()
    say(4, "its candidate is the committed lock in everything but the state",
        made.replace('state = "candidate"\n', 'state = "committed"\n') == LOCK.read_text())


def runtime():
    """Step 5: BD-281.1's run, bound to the committed lock."""
    out = WORK / "bd_281_1"
    code, said, err = run("bash", "scripts/e2e/bd_281_1_runtime_clauses.sh", "--mode", "committed", FORL_BD2811_OUT=out)
    made = out / TRIPLE / "committed"
    for name in ["clauses.jsonl", "runtime_clauses.json"]:
        if (made / name).is_file():
            shutil.copyfile(made / name, OUT / name)
    say(5, "every runtime clause holds under the committed lock, and another lock is refused", code == 0, exit=code,
        tail=(said + err)[-600:] if code else "")


def complete():
    """The last line of the record, written only after every step held. It names the host's other record as it is now."""
    code, out, err = run(XTASK, "digest", OUT / "clauses.jsonl")
    if code != 0:
        raise RuntimeError(err)
    write({"kind": "complete", "records": {"clauses.jsonl": out.split()[0]}})


def decision(failed):
    """Step 6: the verdict over both hosts, made after a failed step too, so that no older one stays in its place."""
    GATE.close()
    code, out, err = run(XTASK, "select-closure", "--evidence", ALL)
    last = (lines(out) or [{}])[-1]
    print(f"step 6: G-SUB-RESOLVE reads {last.get('verdict')} on the path {last.get('path')} (exit {code})")
    if failed:
        sys.exit(failed)
    other = [d for d in ALL.iterdir() if d.is_dir() and d.name != TRIPLE and (d / "gate.jsonl").is_file()]
    want = (0, "Pass") if other else (6, "Pending")
    if last.get("path") == "f-tool":
        # The leaf crates failed, so the gate fails whatever else holds. What counts then is the fallback, once both hosts are there.
        kill = json.loads((ALL / "kill_flg_01.jsonl").read_text()) if (ALL / "kill_flg_01.jsonl").is_file() else {}
        want = (8, "Fail") if kill.get("fallback_passed") or not other else None
    if (code, last.get("verdict")) != want:
        print(out[-600:] + err[-600:], file=sys.stderr)
        sys.exit(6)


def main():
    failed = 0
    try:
        preflight()
        smoke()
        candidate()
        runtime()
        complete()
    except SystemExit as stop:
        failed = stop.code
    decision(failed)


try:
    main()
except Exception:
    traceback.print_exc()
    sys.exit(9)
