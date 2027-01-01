#!/usr/bin/env bash
# BD-052 end to end: maps between the two boiling grids keep every unit, and whatever would not is refused.
#
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN), and without one this script refuses
#      919, exit 2; in a git checkout HEAD is the commit that FORL_SOURCE_COMMIT names and no file differs from it
#   2  the tests of the maps pass: in forl-basis, in forl-stream, and in forl-balance with the real integer rule
#   3  every planted cut and split of tests/fixtures/bd_052/planted was refused, with 105 and 104, exit 3
#   4  every honest one of tests/fixtures/bd_052/honest was not
#   5  Python's fractions share out the honest splits like the fixtures say, and the four files are the ones that the tests read
#
# Usage: scripts/e2e/bd_052_basis_maps.sh [OUT], with b3sum. OUT (default evidence/BD-052) receives
# <triple>/{tests.txt,e2e.jsonl,refusal.jsonl,manifest.txt}. The exit code is the failed step's number, 0 if none failed.
set -euo pipefail
cd "$(dirname "$0")/../.."
for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  if [ -z "${!v:-}" ]; then
    echo "FORL-REF-919 job_budget_undeclared: $v is unset" >&2
    exit 2
  fi
done
if (unset FORL_JOB_CORES; exec bash scripts/e2e/bd_052_basis_maps.sh) 2>/dev/null; then
  echo "bd_052_basis_maps: step 1: a run without a budget was not refused" >&2
  exit 1
elif [ $? -ne 2 ]; then
  echo "bd_052_basis_maps: step 1: a run without a budget ended otherwise than with exit 2" >&2
  exit 1
fi
exec python3 -I - "${1:-evidence/BD-052}" <<'PY'
import datetime
import fractions
import json
import os
import pathlib
import subprocess
import sys
import time

budget = {"cores": int(os.environ["FORL_JOB_CORES"]), "mem_gb": float(os.environ["FORL_JOB_MEM_GB"]),
          "wall_min": float(os.environ["FORL_JOB_WALL_MIN"])}
fixtures = pathlib.Path("tests/fixtures/bd_052")
FILES = ["honest/cuts.tsv", "honest/splits.tsv", "planted/cuts.tsv", "planted/splits.tsv"]
steps = []


def run(*args):
    return subprocess.run([str(arg) for arg in args], stdout=subprocess.PIPE, stderr=subprocess.STDOUT)


def b3(data):
    return subprocess.run(["b3sum", "--no-names"], input=data, capture_output=True, check=True).stdout.decode().strip()


triple = next(line[6:] for line in run("rustc", "-vV").stdout.decode().splitlines() if line.startswith("host: "))
head = run("git", "rev-parse", "HEAD")
revision = os.environ.get("FORL_SOURCE_COMMIT", "")
if head.returncode == 0:
    head = head.stdout.decode().strip()
    revision = revision or head
    changed = [line for line in run("git", "status", "--porcelain", "--untracked-files=all").stdout.decode().splitlines()
               if not line[3:].startswith(str(pathlib.Path(sys.argv[1])))]
    if revision != head or changed:
        print(f"bd_052_basis_maps: step 1: this is not {revision}: HEAD is {head}, and {len(changed)} files differ", file=sys.stderr)
        raise SystemExit(1)
mine = pathlib.Path(sys.argv[1]) / triple
mine.mkdir(parents=True, exist_ok=True)
began = time.monotonic()


def step(number, name, inputs, output, findings, **more):
    """One line of the e2e log. The first step that found something ends the script with its number."""
    global began
    now = time.monotonic()
    steps.append({"profile": "e2e", "ts_utc": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
                  "bead": "BD-052", "test": "bd_052_basis_maps", "step": f"{number} {name}", "revision": revision,
                  "inputs": inputs, "output": output, "exit": number if findings else 0, "findings": findings,
                  "duration_ms": round(1000 * (now - began)), "host": triple, "scope": "OneHost", "job_budget": budget, **more})
    began = now
    (mine / "e2e.jsonl").write_text("".join(json.dumps(line) + "\n" for line in steps))
    print(f"step {number}, {name}: {'; '.join(findings[:5]) or 'ok'}", more or "", flush=True)
    if findings:
        raise SystemExit(number)


# 2 ---- the tests
findings, said, passed = [], "", 0
for package, tests in (("forl-basis", ["bd_052", "bd_052_curve"]), ("forl-stream", ["bd_052_census", "bd_052_tbp"]),
                       ("forl-balance", ["bd_052_maps", "bd_052_roundtrip"])):
    names = [word for test in tests for word in ("--test", test)]
    done = run("cargo", "test", "--locked", "-j", budget["cores"], "-p", package, *names, "--", "--nocapture", "--test-threads", 1)
    text = done.stdout.decode()
    good = [int(line.split()[3]) for line in text.splitlines() if line.startswith("test result: ok.")]
    passed += sum(good)
    if done.returncode or len(good) != len(tests) or 0 in good:
        findings.append(f"{package}: exit {done.returncode}, passed {good}")
    said += f"# command: cargo test -p {package} {' '.join(names)}\n{text}"
for path, name in ((os.environ.get("CARGO_TARGET_DIR"), "$CARGO_TARGET_DIR"), (os.getcwd(), ".")):
    said = said.replace(path, name) if path else said
said = f"# revision: {revision}; host: {triple}\n{said}"
(mine / "tests.txt").write_text(said)
step(2, "tests", {}, b3(said.encode()), findings, passed=passed)

# 3, 4 ---- what became of every fixture
cases = {}
for line in said.splitlines():
    # A test that prints while the harness does shares the line with it.
    if "case {" in line:
        case = json.loads(line[line.index("case {") + 5:])
        cases[case["fixture"], case["case"]] = case
digests = {name: b3((fixtures / name).read_bytes()) for name in FILES}
rows = {name: [line.split("\t") for line in (fixtures / name).read_text().splitlines() if not line.startswith("#")] for name in FILES}
refused = [case for (name, _), case in cases.items() if name.startswith("planted/")]
(mine / "refusal.jsonl").write_text("".join(
    json.dumps({"profile": "refusal", "bead": "BD-052", "fixture_blake3": digests[case["fixture"]], **case}) + "\n" for case in refused))
for number, folder, codes in ((3, "planted", {"cuts": 105, "splits": 104}), (4, "honest", {"cuts": None, "splits": None})):
    findings, seen = [], 0
    for kind, code in codes.items():
        name = f"{folder}/{kind}.tsv"
        for row in rows[name]:
            case = cases.get((name, row[0]), {})
            seen += 1
            if case.get("input") != b3("\t".join(row).encode()) or case.get("output") != b3(row[-1].encode()):
                findings.append(f"{name}: the tests did not judge {row[0]} as it stands here")
            elif case.get("code") != code or case.get("exit") != (code and 3):
                findings.append(f"{name}: {row[0]} ended with {case.get('code')}, exit {case.get('exit')}")
    step(number, folder, {name: digests[name] for name in FILES if name.startswith(folder)}, None, findings, cases=seen)
if len(cases) != sum(map(len, rows.values())):
    step(4, "honest", {}, None, [f"{len(cases)} cases in the log, {sum(map(len, rows.values()))} in the files"])

# 5 ---- the same rule once more, in fractions
PARTS = [("Sulfur", ["RefractorySulfur"], 1), ("Nitrogen", ["BasicNitrogen"], 1), ("Oxygen", ["Acid"], 2),
         ("Carbon", ["AromaticCarbon", "OlefinicCarbon", "NaphthenicCarbon", "ParaffinicCarbon"], 1)]
PG = {"Carbon": 12_010_700, "Hydrogen": 1_007_940, "Sulfur": 32_060_000, "Nitrogen": 14_006_700, "Oxygen": 15_999_400,
      "Nickel": 58_693_400, "Vanadium": 50_941_500, "Ash": 1_000_000}


def share(total, shares):
    quotas = [fractions.Fraction(total * weight, sum(shares) or 1) for weight in shares]
    whole = [int(quota) for quota in quotas]
    for i in sorted(range(len(shares)), key=lambda i: (whole[i] - quotas[i], i))[:total - sum(whole)]:
        whole[i] += 1
    return whole


def children(cut, shares):
    out = [dict() for _ in shares]

    def give(account, amounts):
        for child, amount in zip(out, amounts):
            child[account] = child.get(account, 0) + amount

    for whole, parts, each in PARTS:
        taken = each * sum(cut.get(part, 0) for part in parts)
        each = each if taken <= cut.get(whole, 0) else 0
        for part in parts:
            split = share(cut.get(part, 0), shares)
            give(part, split)
            give(whole, [each * amount for amount in split])
        give(whole, share(cut.get(whole, 0) - (taken if each else 0), shares))
    for account in ("Hydrogen", "Nickel", "Vanadium", "Ash"):
        give(account, share(cut.get(account, 0), shares))
    for account in ("ConradsonCarbon", "Asphaltenes"):
        room = [sum(PG[a] * n for a, n in child.items() if a in PG) // 1_000_000 for child in out]
        given, open_shares = [0] * len(shares), list(shares)
        while True:
            left = cut.get(account, 0) - sum(given)
            split = share(left, open_shares)
            full = [i for i, amount in enumerate(split) if open_shares[i] and amount >= room[i]]
            if all(split[i] <= room[i] for i in full):
                break
            for i in full:
                given[i], open_shares[i] = room[i], 0
        give(account, [a + b for a, b in zip(given, split)])
    return [{account: amount for account, amount in child.items() if amount} for child in out]


def read(text):
    return {name: int(amount) for name, amount in (pair.split("=") for pair in text.split())}


findings = []
for name, shares, _, amounts, expected in rows["honest/splits.tsv"]:
    found = children(read(amounts), [int(weight) for weight in shares.split(",")])
    if found != [read(child) for child in expected.split("|")]:
        findings.append(f"{name}: {found}")
step(5, "in fractions", {"honest/splits.tsv": digests["honest/splits.tsv"]}, None, findings, splits=len(rows["honest/splits.tsv"]))
(mine / "manifest.txt").write_text("".join(
    f"{b3((mine / name).read_bytes())}  {name}\n" for name in ("e2e.jsonl", "refusal.jsonl", "tests.txt")))
PY
