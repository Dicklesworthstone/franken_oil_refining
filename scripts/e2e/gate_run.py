"""Writes down what a run of a gate's arm found, and shows that the register of gate runs takes it.

Usage: python3 -I scripts/e2e/gate_run.py GATE ARM OUT STEP, from the root of the repository, after named_tests.py has written OUT.

STEP is the program that runs the gate, as named_tests.py names it: "CRATE/FEATURE/TEST". For each clause of the gate it prints
case {"clause": NAME, "holds": true or false}, and for each wrong thing that it found case {"planted": NAME, "fails": [CLAUSE, ...]}.

OUT/<triple>/ receives run_<gate>_<arm>.json. Its verdict is Pass if every clause holds, otherwise Fail. registries/gate_runs.toml itself does not change:
the record goes into a copy of it, in which the runs on file stay as they are.

Exit 0 if the register takes the record, whatever its verdict. 5 if it does not, and 3 if STEP left no clauses or nothing planted."""
import datetime
import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile

REGISTER = pathlib.Path("registries/gate_runs.toml")


def b3(path):
    return subprocess.run(["b3sum", "--no-names", str(path)], capture_output=True, check=True, text=True).stdout.strip()


def utc(time):
    return time.strftime("%Y-%m-%dT%H:%M:%SZ")


def record(path, gate, arm, clauses, features, inputs, revision, triple, began):
    """Writes the record to `path`, and gives back why the register does not take it, or nothing."""
    predicate = re.search(rf'id = "{gate}"\n(?:[^\[\n].*\n)*?predicate_digest = "([0-9a-f]{{64}})"', pathlib.Path("registries/gates.toml").read_text())
    channel = re.search(r'^channel = "(.*)"$', pathlib.Path("rust-toolchain.toml").read_text(), re.M)
    path.write_text(json.dumps({
        "schema": "forl.gate_run_ref.v1", "kind": "gate_run_ref", "gate": gate, "arm": arm, "predicate_digest": predicate[1],
        "verdict": "Pass" if clauses and all(clauses.values()) else "Fail", "clauses": clauses,
        "revision": revision, "scope": {"workspace_manifest": b3("Cargo.toml"), "lockfile": b3("Cargo.lock")},
        "configuration": {"features": features, "host": triple, "toolchain": channel[1]}, "inputs": inputs,
        "window": {"started_utc": began, "finished_utc": utc(datetime.datetime.now(datetime.timezone.utc))}}, sort_keys=True) + "\n")
    with tempfile.TemporaryDirectory(dir=os.environ.get("CARGO_TARGET_DIR", "target")) as scratch:
        before, runs = REGISTER.read_text(), pathlib.Path(scratch) / REGISTER.name
        runs.write_text(before)
        taken = subprocess.run(["cargo", "run", "-q", "--locked", "-j", os.environ["FORL_JOB_CORES"], "-p", "xtask", "--features", "vv", "--",
                                "check-forl-claims", "--runs", str(runs), "--import", f"{path}={b3(path)}"],
                               stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, check=False)
        after = runs.read_text()
    if taken.returncode or not after.startswith(before) or after == before:
        path.unlink()
        return taken.stdout or "it stays as it was"
    return None


def main():
    gate, arm, out, step = sys.argv[1:]
    triple = re.search(r"^host: (.*)$", subprocess.run(["rustc", "-vV"], capture_output=True, check=True, text=True).stdout, re.M)[1]
    mine = pathlib.Path(out) / triple
    rows = [json.loads(line) for line in (mine / "e2e.jsonl").read_text().splitlines()]
    row = next((row for row in rows if row["step"] == step), {"cases": []})
    clauses = {case["clause"]: case["holds"] for case in row["cases"] if "clause" in case}
    planted = {case["planted"]: case["fails"] for case in row["cases"] if "planted" in case}
    if not clauses or not planted or not all(planted.values()):
        print(f"{step} says too little: clauses {clauses}, planted {planted}", file=sys.stderr)
        return 3
    ended = datetime.datetime.strptime(row["ts_utc"], "%Y-%m-%dT%H:%M:%SZ")
    began = utc(ended - datetime.timedelta(milliseconds=row["duration_ms"]))
    path = mine / f"run_{gate}_{arm}.json".lower().replace("-", "_")
    inputs = {f"{row['bead']}/{triple}/manifest.txt": b3(mine / "manifest.txt")}
    features = [step.rpartition("/")[0]]
    refused = record(path, gate, arm, clauses, features, inputs, row["revision"], triple, began)
    if refused:
        print(f"the register does not take the record: {refused}", file=sys.stderr)
        return 5
    print(f"{gate}:{arm} reads {json.loads(path.read_text())['verdict']} on {triple}: {sum(clauses.values())} of {len(clauses)} clauses hold, "
          f"{len(planted)} planted defects were found, and the register takes the record")
    return 0


if __name__ == "__main__":
    sys.exit(main())
