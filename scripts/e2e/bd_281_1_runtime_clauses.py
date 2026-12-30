"""Steps 2 to 4 of scripts/e2e/bd_281_1_runtime_clauses.sh, which describes them.

bd_281_1_runtime_clauses.py XTASK RUNNER WORK OUT TRIPLE MODE LOCK_SET_FOLDER REVISION ADMITTED     (run at the repository's root)

ADMITTED is BD-039's receipt for the candidate, or empty in the committed mode.

Exit 0, or the number of the first step that does not hold, or 9 if this script itself fails.
"""

import json
import os
import pathlib
import subprocess
import sys
import time
import traceback

XTASK, RUNNER, WORK, OUT, TRIPLE, MODE, EXPECTED, REVISION, ADMITTED = sys.argv[1:10]
WORK, OUT, ROOT = pathlib.Path(WORK), pathlib.Path(OUT), pathlib.Path()
PRESENT = WORK / "franken-stack.lock"
ROOTS = [(str(WORK), "$SCRATCH"), (str(pathlib.Path.cwd()), "."), (str(pathlib.Path.home()), "$HOME")]
STEPS = (OUT / "e2e.jsonl").open("w")
CLAUSES = {"lost_response", "drain", "cancel_kinds", "race", "rest_for_one", "publication", "lost_response_for_real"}
FAULTS = {"deadline_free_waiter", "skipped_finalizer", "unpublished_cancel_batch", "forgotten_obligation", "deaf_child",
          "publisher_past_the_fence"}
WALL_S = 60 * int(os.environ["FORL_JOB_WALL_MIN"])


def scrub(text):
    for path, name in ROOTS:
        text = text.replace(path, name)
    return text


def say(step, name, ok, control="honest", **detail):
    """One line of the record. `control` is `planted` where the step wants a refusal."""
    line = {
        "bead": "BD-281.1", "log_profile": "e2e", "step": step, "name": name, "control": control, "holds": ok, "mode": MODE,
        "gate": {"arm": "G-SUB-RESOLVE runtime clauses"}, "host": {"scope": "native", "triple": TRIPLE}, "detail": detail,
        "test": "scripts/e2e/bd_281_1_runtime_clauses.sh", "ts_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
    }
    STEPS.write(scrub(json.dumps(line, sort_keys=True)) + "\n")
    STEPS.flush()
    print(f"step {step}: {name}: {'holds' if ok else 'DOES NOT HOLD ' + json.dumps(detail)[:600]}")
    if not ok:
        sys.exit(step)


def run(*args, env=None):
    """The exit, the output and the errors. A program that outlives the job's wall limit is stopped and has exit 124."""
    try:
        done = subprocess.run([str(a) for a in args], capture_output=True, text=True, stdin=subprocess.DEVNULL, env=env, timeout=WALL_S)
    except subprocess.TimeoutExpired as late:
        said = late.stdout or b""
        said = said if isinstance(said, str) else said.decode(errors="replace")
        # What was still being written is no line.
        return 124, said.rpartition("\n")[0], f"still running after {WALL_S} s"
    return done.returncode, done.stdout, done.stderr


def locks(folder, **others):
    """The lock set in a folder, as the runner takes it: each lock's path and file."""
    files = {"Cargo.lock": folder / "Cargo.lock", "franken-stack.lock": folder / "franken-stack.lock"}
    for island in ("annex", "surfaces", "workers"):
        files |= {str(file.relative_to(folder)): file for file in folder.glob(f"{island}/*/Cargo.lock")}
    return [f"{path}={file}" for path, file in (files | others).items()]


def of_tree(**others):
    """The locks of the tree that runs."""
    return locks(ROOT, **{"franken-stack.lock": PRESENT}, **others)


def digests(lock_set):
    code, out, err = run(RUNNER, "digests", *lock_set)
    if code != 0:
        raise RuntimeError(err)
    return out.split()


def present_lock():
    """Step 2: the lock of the tree that runs, in the state that the mode is about."""
    code, out, err = run(XTASK, "check-deps", "--write-lock", PRESENT)
    found = {line["rule"] for line in map(json.loads, out.splitlines()) if line["kind"] == "finding"}
    # A tree that differs from the lock at its root is refused here too. The runner says so itself in step 3. No other finding passes.
    ok = code == 0 or code == 8 and found == {"L-11:admission_tuple"}
    say(2, "xtask writes the lock of the live tree", ok and PRESENT.is_file(), exit=code, rules=sorted(found), stderr=err[-400:])
    text = PRESENT.read_text()
    say(2, "it is a candidate", text.count('state = "candidate"\n') == 1)
    PRESENT.write_text(text.replace('state = "candidate"\n', f'state = "{MODE}"\n'))


def admitted(lock_set):
    """Step 2: BD-039 passed this candidate on this host."""
    code, _, err = run(XTASK, "receipt", "validate", ADMITTED)
    receipt = json.loads(pathlib.Path(ADMITTED).read_text()) if code == 0 else {}
    says = {"bead": receipt.get("bead"), "triple": receipt.get("target_triple"), "stack_lock": receipt.get("stack_lock"),
            "status": receipt.get("run", {}).get("result", {}).get("status")}
    want = {"bead": "BD-039", "triple": TRIPLE, "stack_lock": lock_set, "status": "pass"}
    say(2, "BD-039's receipt says pass for this lock set on this host", says == want, exit=code, says=says, want=want, stderr=err[-300:])


def clauses(expected):
    """Step 3: every clause on the expected locks."""
    code, out, err = run(RUNNER, MODE, *expected, REVISION, *of_tree())
    (OUT / "clauses.jsonl").write_text(out)
    lines = [json.loads(line) for line in out.splitlines()]
    say(3, "the locks of the tree are the expected ones", bool(lines) and lines[0]["kind"] == "preflight" and lines[0]["mode"] == MODE,
        exit=code, first=lines[:1], stderr=err[-400:])
    honest = {c["scenario"]: c for c in lines if c["kind"] == "clause" and c["control"] == "honest"}
    planted = {c["fault"]: c for c in lines if c["kind"] == "clause" and c["control"] == "planted"}
    say(3, "every clause holds", code == 0 and set(honest) == CLAUSES and all(c["holds"] for c in honest.values()),
        exit=code, broken=[c for c in honest.values() if not c["holds"]], stderr=err[-400:])
    swept = {name: c["coverage"] for name, c in honest.items() if "coverage" in c}
    # Each seed is run once, and then the DPOR explorer goes on from there for as many runs again, or until it meets nothing new.
    say(3, "each on 1,000 fixed seeds and 200 of the commit's, with no finding of an oracle",
        len(swept) == len(CLAUSES) - 1 and all(c["fixed_runs"] > 1000 and 200 < c["rotating_runs"] <= 400 and c["oracle_violations"] == 0
                                               for c in swept.values()),
        runs={name: [c["fixed_runs"], c["rotating_runs"]] for name, c in swept.items()},
        classes={name: [c["fixed_unique_classes"], c["rotating_unique_classes"]] for name, c in swept.items()})
    say(3, "every planted fault is found", set(planted) == FAULTS and all(c["holds"] and c["caught"] > 0 for c in planted.values()),
        control="planted", caught={name: [c["caught"], c["seeds"]] for name, c in planted.items()})


def refusals(expected):
    """Step 4: what is refused before any clause runs."""
    lock_set, stack = expected
    other, tree, changed = "1" * 64, of_tree(), WORK / "changed.lock"
    changed.write_text((ROOT / "Cargo.lock").read_text() + "\n")
    for mode in ("candidate", "committed"):
        for what, args, present in [
            ("lock set", (other, stack), tree),
            ("stack lock", (lock_set, other), tree),
            ("Cargo.lock, by one empty line,", (lock_set, stack), of_tree(**{"Cargo.lock": changed})),
        ]:
            code, out, _ = run(RUNNER, mode, *args, REVISION, *present)
            lines = [json.loads(line) for line in out.splitlines()]
            ok = code == 8 and len(lines) == 1 and (lines[0]["kind"], lines[0]["code"], lines[0]["mode"]) == ("refusal", 901, mode)
            say(4, f"another {what} is refused 901, exit 8, in the {mode} mode, and no clause runs", ok, control="planted", exit=code, lines=lines[:2])
    bare = {name: value for name, value in os.environ.items() if name != "FORL_JOB_WALL_MIN"}
    code, out, _ = run(RUNNER, MODE, lock_set, stack, REVISION, *tree, env=bare)
    lines = [json.loads(line) for line in out.splitlines()]
    say(4, "a job without a declared budget is refused 919, exit 2, and no clause runs",
        code == 2 and len(lines) == 1 and lines[0].get("code") == 919, control="planted", exit=code, lines=lines[:2])


def main():
    present_lock()
    expected = digests(locks(pathlib.Path(EXPECTED)))
    if MODE == "candidate":
        admitted(expected[0])
    clauses(expected)
    refusals(expected)


try:
    main()
except Exception:
    traceback.print_exc()
    sys.exit(9)
