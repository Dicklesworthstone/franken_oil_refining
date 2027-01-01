"""Steps 2 to 5 of scripts/e2e/bd_093_oracle_registry.sh, which describes them.

bd_093_oracle_registry.py XTASK WORK OUT REVISION TRIPLE     (run at the repository's root)

Exit 0, or the number of the first step that does not hold, or 9 if this script itself fails.
"""
import collections
import json
import pathlib
import subprocess
import sys
import time
import tomllib
import traceback

XTASK, WORK, OUT, REVISION, TRIPLE = sys.argv[1], pathlib.Path(sys.argv[2]), pathlib.Path(sys.argv[3]), sys.argv[4], sys.argv[5]
ORACLES = pathlib.Path("registries/oracles.toml")
PLAN = pathlib.Path("planning/plan_parts/13_partX.md")
FIXTURES = pathlib.Path("tests/fixtures/bd_093")
M1 = '{ gate = "G-SUB-THERMO", arm = "M1", phase = "M1", scope = "SourceOnly" },'
LOG = (OUT / "oracle_registry.jsonl").open("w")


def say(step, name, holds, control="honest", oracle=None, gate=None, **detail):
    line = {"bead": "BD-093", "log_profile": "gate", "step": step, "case": name, "control": control, "holds": holds, "detail": detail,
            "gate": gate or {"id": "G-VV-RG2-01", "arm": None}, "oracle": oracle, "record": str(ORACLES),
            "verifier": f"xtask@{REVISION}", "trust_root": "LocalSelfVerified", "host": {"scope": "native", "triple": TRIPLE},
            "ts_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())}
    LOG.write(json.dumps(line, sort_keys=True).replace(str(WORK), "$SCRATCH") + "\n")
    LOG.flush()
    print(f"step {step}: {name}: {'holds' if holds else 'DOES NOT HOLD ' + json.dumps(detail)[:900]}", flush=True)
    if not holds:
        sys.exit(step)


def run(*args):
    done = subprocess.run([str(a) for a in args], capture_output=True, text=True, stdin=subprocess.DEVNULL)
    return done.returncode, done.stdout, done.stderr


def planted(name, *pairs):
    text = ORACLES.read_text(encoding="utf-8")
    for old, new in pairs:
        if text.count(old) != 1:
            raise RuntimeError(f"{ORACLES} holds {text.count(old)} times {old!r}")
        text = text.replace(old, new)
    path = WORK / name / ORACLES
    path.parent.mkdir(parents=True)
    path.write_text(text, encoding="utf-8")
    return path


def claims(*flags):
    code, out, err = run(XTASK, "check-forl-claims", *flags)
    lines = [json.loads(line) for line in out.splitlines()]
    return code, lines, err[-400:]


def steps():
    rows = tomllib.loads(ORACLES.read_text(encoding="utf-8"))["oracle"]
    count = lambda key: dict(sorted(collections.Counter(r[key] for r in rows).items()))
    code, out, err = run(XTASK, "lint", "registries", "--installed", "M0", "--file", f"oracles={ORACLES}")
    loaded = [r for r in map(json.loads, out.splitlines()) if r.get("registry") == "oracles"]
    say(2, "the register loads at M0", code == 0 and [r["rows"] for r in loaded] == [len(rows)], exit=code, buckets=count("bucket"),
        phases=count("phase"), statuses=count("status"), blake3=loaded[0].get("blake3") if loaded else None, stderr=err[-400:])
    code, out, _ = run("python3", "-I", "-B", FIXTURES / "recompute.py", "--check")
    say(2, "the answers follow from their inputs", code == 0, exit=code, said=out[-600:].strip())

    code, lines, err = claims()
    last = lines[-1] if lines else {}
    say(3, "the committed registers and the tracker agree", code == 0 and last.get("oracles") == len(rows) and last["schedules_judged"] > 0,
        exit=code, oracles=last.get("oracles"), schedules_judged=last.get("schedules_judged"),
        schedules_passed_over=last.get("schedules_passed_over"), findings=lines[:-1][:3], stderr=err)

    thermo = {"id": "G-SUB-THERMO", "arm": "M1"}
    both = planted("dual", (M1, f"{M1}\n  {M1.replace('SourceOnly', 'Executable')}"))
    code, lines, _ = claims("--oracles", both)
    first = lines[0] if lines else {}
    say(4, "two scopes at one arm are refused", (code, first.get("code"), first.get("subcase"), first.get("lint_id")) ==
        (5, 902, "registry_load_rejected", "oracles/dual-scope"), "planted", "ORC-18", thermo, exit=code, refusal=first)
    strange = planted("arm", (M1, M1.replace('arm = "M1"', 'arm = "M9"')))
    code, lines, _ = claims("--oracles", strange)
    found = [line["lint_id"] for line in lines if "lint_id" in line]
    say(4, "an arm that nobody registered is found", (code, found) == (8, ["lpred/unregistered-arm"]), "planted", "ORC-18", thermo,
        exit=code, found=found)
    changed = planted("answer", ('blend = "42.16 cSt"', 'blend = "42.18 cSt"'))
    script = WORK / "answer/tests/fixtures/bd_093/recompute.py"
    script.parent.mkdir(parents=True)
    script.write_bytes((FIXTURES / "recompute.py").read_bytes())
    code, out, _ = run("python3", "-I", "-B", script, "--check")
    say(4, "a changed answer is found", code == 8 and out.startswith("ORC-37 ") and len(out.splitlines()) == 1, "planted", "ORC-37",
        exit=code, said=out[-300:].strip(), file=str(changed))

    changed = planted("input", ('inputs = { viscosity = "10 380 cSt"', 'inputs = { viscosity = "10 390 cSt"'))
    script = WORK / "input/tests/fixtures/bd_093/recompute.py"
    script.parent.mkdir(parents=True)
    script.write_bytes((FIXTURES / "recompute.py").read_bytes())
    code, out, _ = run("python3", "-I", "-B", script, "--check")
    say(4, "a changed input is found", code == 8 and out.startswith("ORC-37 ") and len(out.splitlines()) == 1, "planted", "ORC-37",
        exit=code, said=out[-300:].strip(), file=str(changed))

    # ORC-18 as if its source had been checked, and two runs of G-SUB-THERMO on file: M1's checked the source, and M2's ran code.
    gates = tomllib.loads(pathlib.Path("registries/gates.toml").read_text(encoding="utf-8"))["gate"]
    predicate = next(g["predicate_digest"] for g in gates if g["id"] == "G-SUB-THERMO")
    runs, digests = WORK / "gate_runs.toml", {}
    register = run(XTASK, "digest", ORACLES)[1].split()[0]
    runs.write_bytes(pathlib.Path("registries/gate_runs.toml").read_bytes())
    for arm in ("M1", "M2"):
        record = WORK / f"run-{arm}.json"
        record.write_text(json.dumps({"gate": "G-SUB-THERMO", "arm": arm, "predicate_digest": predicate, "scope": "planted", "configuration": TRIPLE,
                                      "inputs": [{"path": "registries/oracles.toml", "digest": f"blake3:{register}"}], "window": {"started_utc": "2027-01-04T10:00:00Z", "finished_utc": "2027-01-04T10:05:00Z"},
                                      "revision": "a" * 40, "verdict": "pass"}) + "\n", encoding="utf-8")
        digests[arm] = run(XTASK, "digest", record)[1].split()[0]
        code, lines, err = claims("--runs", runs, "--import", f"{record}={digests[arm]}")
        if code != 0:
            raise RuntimeError(f"the planted run was not taken in: {lines} {err}")
    m2 = '{ gate = "G-SUB-THERMO", arm = "M2", phase = "M2", scope = "Executable" },\n]\n\n[[oracle]]\nid = "ORC-19"'
    for arm, control in (("M1", "planted"), ("M2", "honest")):
        receipt = f'receipt = {{ id = "run-{arm}", digest = "blake3:{digests[arm]}" }}, scope'
        checked = planted(f"receipt-{arm}", (m2, m2.replace("scope", receipt)), ('phase = "M0"\nstatus = "Estimated"', 'phase = "M0"\nstatus = "Executable"'),
                          ('checks = []\nopen = "Nobody has looked the NIST', 'checks = [{ how = "looked up", against = "one text", by = "one" }, '
                           '{ how = "looked up", against = "another", by = "two" }]\nnote = "Nobody has looked the NIST'),
                          ('\n\n[[oracle]]\nid = "ORC-19"', '\n[[oracle.case]]\nproperty = "planted"\n\n[[oracle]]\nid = "ORC-19"'))
        code, lines, _ = claims("--oracles", checked, "--runs", runs)
        found = [(line["lint_id"], line["row"]) for line in lines if "lint_id" in line]
        if control == "honest":
            say(4, "the run that compared code backs its receipt", (code, found) == (0, []), oracle="ORC-18", gate=thermo | {"arm": "M2"},
                exit=code, found=found)
        else:
            says = next((line["detail"] for line in lines if line.get("lint_id") == "oracles/unbacked-receipt"), "")
            say(4, "a run that only checked the source backs no comparison", code == 8 and found == [("oracles/unbacked-receipt", "ORC-18")]
                and "601/gate_run_scope_mismatch" in says, control, "ORC-18", thermo | {"arm": "M2"}, exit=code, found=found, says=says)

    plan = PLAN.read_text(encoding="utf-8").splitlines()
    table = (FIXTURES / "plan_64_7.md").read_text(encoding="utf-8").splitlines()
    start = [n for n, line in enumerate(plan) if line.startswith("| Bucket | Count | ORC ids |")]
    there = plan[start[0] + 2:start[0] + 2 + len(table) + 1] if len(start) == 1 else []
    say(5, "the plan's table is the one that the tests read", there == table + [""], rows=len(table), plan=str(PLAN))


try:
    steps()
except Exception:  # noqa: BLE001 - whatever it is, it is this script's fault and no verdict
    traceback.print_exc()
    sys.exit(9)
