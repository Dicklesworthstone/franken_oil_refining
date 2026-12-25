#!/usr/bin/env bash
# BD-045 end to end: the frames of every process boundary, written and read by a real program on this host (no mocks).
#
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN), and `cargo test -p forl-wire
#      --test bd_045` passes
#   2  the program `wire` prints the golden frames as `tests/fixtures/bd_045/goldens.tsv` has them, and reads each back to
#      the same digest
#   3  it refuses every frame with a planted fault under the code, the exit and the field that belong to the fault
#   4  every `forl.receipt.v1` line that git holds under evidence/ stands in `evidence/BD-045/superseding_receipts.jsonl`,
#      and the program writes the same superseding receipt again
#   5  the golden digests of this host are those of every other architecture in `goldens/`; none there is a failure
#
# Usage: scripts/e2e/bd_045_wire_golden.sh [OUT], in a git checkout, with b3sum. OUT (default evidence/BD-045) receives
# goldens/<triple>.json and <triple>/{test_bd_045.txt,e2e.jsonl,refusals.jsonl}. The exit code is the failed step's
# number, 0 if none failed.
set -euo pipefail
cd "$(dirname "$0")/../.."
for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  if [ -z "${!v:-}" ]; then
    echo "bd_045_wire_golden: step 1: the job budget is undeclared ($v unset)" >&2
    exit 1
  fi
done
exec python3 -I - "${1:-evidence/BD-045}" <<'PY'
import datetime
import json
import os
import pathlib
import subprocess
import sys
import time

out = pathlib.Path(sys.argv[1])
fixture = pathlib.Path("tests/fixtures/bd_045/goldens.tsv")
ledger = pathlib.Path("evidence/BD-045/superseding_receipts.jsonl")
budget = {"cores": int(os.environ["FORL_JOB_CORES"]), "mem_gb": float(os.environ["FORL_JOB_MEM_GB"]),
          "wall_min": float(os.environ["FORL_JOB_WALL_MIN"])}
steps, refusals = [], []
cargo = ["cargo"]
wide = ["--locked", "-j", str(budget["cores"])]


def run(*args, given=None):
    return subprocess.run(args, input=given, capture_output=True)


def text(*args):
    done = run(*args)
    if done.returncode:
        print(f"bd_045_wire_golden: {' '.join(args)}: {done.stderr.decode()}", file=sys.stderr)
        raise SystemExit(len(steps) + 1)
    return done.stdout.decode()


def b3(data):
    return subprocess.run(["b3sum", "--no-names"], input=data, capture_output=True, check=True).stdout.decode().strip()


triple = next(line[6:] for line in text("rustc", "-vV").splitlines() if line.startswith("host: "))
revision = os.environ.get("FORL_SOURCE_COMMIT") or text("git", "rev-parse", "HEAD").strip()
mine = out / triple
mine.mkdir(parents=True, exist_ok=True)
(out / "goldens").mkdir(exist_ok=True)
began = time.monotonic()


def step(number, name, inputs, output, findings, **more):
    """One line of the e2e log. The first step that found something ends the script with its number."""
    global began
    now = time.monotonic()
    steps.append({"profile": "e2e", "ts_utc": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
                  "bead": "BD-045", "test": "bd_045_wire_golden", "step": f"{number} {name}", "revision": revision,
                  "inputs": inputs, "output": output, "exit": number if findings else 0, "findings": findings,
                  "duration_ms": round(1000 * (now - began)), "host": triple, "scope": "OneHost", "job_budget": budget, **more})
    began = now
    (mine / "e2e.jsonl").write_text("".join(json.dumps(line) + "\n" for line in steps))
    (mine / "refusals.jsonl").write_text("".join(json.dumps(line, ensure_ascii=False) + "\n" for line in refusals))
    print(f"step {number}, {name}: {'; '.join(findings[:5]) or 'ok'}", more or "", flush=True)
    if findings:
        raise SystemExit(number)


# 1 ---- the tests
done = subprocess.run([*cargo, "test", *wide, "-p", "forl-wire", "--test", "bd_045"], stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
said = done.stdout.decode()
for path, name in ((os.environ.get("CARGO_TARGET_DIR"), "$CARGO_TARGET_DIR"), (os.getcwd(), ".")):
    said = said.replace(path, name) if path else said
passed = sum(int(line.split()[3]) for line in said.splitlines() if line.startswith("test result: ok."))
log = f"# command: cargo test -p forl-wire --test bd_045\n# revision: {revision}; host: {triple}\n{said}"
(mine / "test_bd_045.txt").write_text(log)
step(1, "tests", {}, b3(log.encode()), [] if done.returncode == 0 and passed else [f"exit {done.returncode}, {passed} passed"],
     passed=passed)

# 2 ---- the goldens, out of the program and back into it
built = run(*cargo, "build", *wide, "-p", "forl-signer", "--example", "wire", "--message-format", "json")
found = [json.loads(line).get("executable") for line in built.stdout.splitlines() if line.startswith(b"{")]
wire = next((path for path in found if path), None)
if built.returncode or not wire:
    step(2, "goldens", {}, None, [built.stderr.decode()[-400:]])
printed = run(wire, "goldens").stdout
findings = [] if printed == fixture.read_bytes() else [f"the program's goldens differ from {fixture}"]
digests = {}
for name, schema, digest, frame in (line.split("\t") for line in printed.decode().splitlines()):
    digests[name] = digest
    back = run(wire, "read", schema, given=frame.encode())
    if back.returncode or back.stdout.decode().split() != [schema, digest]:
        findings.append(f"{name} on {triple}: {digest} written, exit {back.returncode} and {back.stdout.decode().strip()} read")
if not digests:
    findings.append("no golden at all")
table = json.dumps({"bead": "BD-045", "host": triple, "goldens": digests}, indent=1) + "\n"
(out / "goldens" / f"{triple}.json").write_text(table)
step(2, "goldens", {str(fixture): b3(fixture.read_bytes())}, b3(printed), findings, frames=len(digests))

# 3 ---- the planted faults
exits = {"902": 5, "505": 8}
planted = run(wire, "planted").stdout
findings = []
for name, schema, code, field, frame in (line.split("\t") for line in planted.decode().splitlines()):
    done = run(wire, "read", schema, given=frame.encode())
    said = json.loads(done.stdout) if done.stdout.startswith(b"{") else {}
    refusals.append({"planted": name, "input_blake3": b3(bytes.fromhex(frame)), "host": triple, **said})
    expected = (int(code), field, exits[code], exits[code])
    if (said.get("code"), said.get("field"), said.get("exit"), done.returncode) != expected:
        findings.append(f"{name}: {expected} expected, exit {done.returncode} and {said or done.stdout.decode()[:200]} seen")
if len({line["planted"].split("/")[0] for line in refusals}) < 10:
    findings.append("fewer than ten kinds of fault")
step(3, "refusals", {"planted": b3(planted)}, b3(json.dumps([sorted(r.items()) for r in refusals]).encode()), findings,
     faults=len(refusals), refusal_codes=sorted({r.get("code") for r in refusals if r.get("code")}))

# 4 ---- the receipts from before this crate
held = text("git", "grep", "-lE", r'"schema": ?"forl\.receipt\.v1"', "--", "evidence").split()
lines = {json.loads(line)["original"]: line for line in ledger.read_text().splitlines()}
findings = [f"{path} is not superseded" for path in held if path not in lines]
findings += [f"{path} is superseded, but not there" for path in lines if path not in held]
for path in sorted(set(held) & set(lines)):
    original = pathlib.Path(path).read_bytes()
    done = run(wire, "supersede", path, given=original)
    if done.returncode or done.stdout.decode() != lines[path] + "\n":
        findings.append(f"{path}: exit {done.returncode}, another line than the ledger's")
    if json.loads(lines[path])["original_blake3"] != b3(original):
        findings.append(f"{path}: the ledger cites another file")
step(4, "older receipts", {path: b3(pathlib.Path(path).read_bytes()) for path in held}, b3(ledger.read_bytes()), findings,
     receipts=len(held))

# 5 ---- the other architecture
others, findings = {}, []
for file in sorted((out / "goldens").glob("*.json")):
    other = json.loads(file.read_text())
    if other["host"].split("-")[0] == triple.split("-")[0]:
        continue
    others[file.name] = b3(file.read_bytes())
    for name in sorted(set(digests) | set(other["goldens"])):
        if digests.get(name) != other["goldens"].get(name):
            findings.append(f"{name}: {triple} {digests.get(name)}, {other['host']} {other['goldens'].get(name)}")
if not others:
    findings.append(f"no other architecture's goldens in {out}/goldens: run this there first")
step(5, "both architectures", others, b3(table.encode()), findings)
PY
