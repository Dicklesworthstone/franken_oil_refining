"""The steps of bd_291_time_gate.sh: TARGET_DIR OUT TRIPLE REVISION, from the repository's folder."""
import datetime
import json
import os
import pathlib
import re
import subprocess
import sys
import tomllib

TARGET, OUT, TRIPLE, REVISION = sys.argv[1], pathlib.Path(sys.argv[2]), sys.argv[3], sys.argv[4]
XTASK, CALENDARS, EXPECTED = f"{TARGET}/debug/xtask", pathlib.Path("registries/calendars.toml"), pathlib.Path("tests/fixtures/bd_291/expected.txt")
PERIODS = {"utc": 4800, "site-local:refinery-month": 4800, "rfs": 300}
SPAN = ["1877-01-01", "2177-01-01"]
failed = 0
(OUT / "e2e.jsonl").write_text("", encoding="utf-8")


def now():
    return datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def step(number, what, holds, **told):
    global failed
    failed = failed or (0 if holds else number)
    line = {"ts_utc": now(), "bead": "BD-291", "test": "bd_291_time_gate", "step": number, "what": what, "verdict": "pass" if holds else "fail", "host": TRIPLE,
            "revision": REVISION, **told}
    with open(OUT / "e2e.jsonl", "a", encoding="utf-8") as log:
        log.write(json.dumps(line, ensure_ascii=False) + "\n")
    print(f"step {number}: {what}: {'holds' if holds else 'FAILED ' + json.dumps(told)[:600]}", flush=True)


def run(*command):
    done = subprocess.run(command, capture_output=True, text=True, stdin=subprocess.DEVNULL, check=False)
    return done.returncode, done.stdout + done.stderr


def digest(path):
    code, said = run(XTASK, "digest", str(path))
    assert code == 0, said
    return said.split()[0].removeprefix("blake3:")


def told(log, mark):
    """The JSON that the test program wrote behind this mark, once each."""
    found = (line.split(mark + " ", 1)[1] for line in log.splitlines() if mark + " " in line)
    return [json.loads(text) for text in sorted(set(found))]


def write(name, lines):
    (OUT / name).write_text("".join(json.dumps(line, ensure_ascii=False, sort_keys=True) + "\n" for line in lines), encoding="utf-8")


began = now()
code, said = run(XTASK, "lint", "registries", "--installed", "M0", "--file", f"calendars={CALENDARS}")
step(1, "the calendars that ship load", code == 0, exit=code, calendars=digest(CALENDARS))

command = ["cargo", "test", "-p", "forl-clock", "--test", "bd_291"]
code, log = run(*command, "--locked", "-j", os.environ["FORL_JOB_CORES"], "--", "--nocapture", "--test-threads", "1")
log = log.replace(TARGET, "$CARGO_TARGET_DIR").replace(str(pathlib.Path.cwd()), ".")
(OUT / "test_bd_291.txt").write_text(f"# command: {' '.join(command)}\n# revision: {REVISION}; host: {TRIPLE}; --locked, --nocapture\n{log}", encoding="utf-8")
ran = re.findall(r"(?m)^test result: ok\. (\d+) passed; 0 failed", log)
gate, refusals = told(log, "BD291-GATE"), told(log, "BD291-REFUSAL")
honest = {line["name"]: line for line in gate if line["control"] == "honest"}
planted = [line for line in gate if line["control"] == "planted"]
judged = all(honest.get(name, {}).get("holds") and honest[name]["told"] == f"{n} periods from {SPAN[0]} to {SPAN[1]}" for name, n in PERIODS.items())
step(2, "300 years of every calendar go to their boundaries and back", code == 0 and len(ran) == 1 and int(ran[0]) > 0 and judged and honest.keys() == PERIODS.keys() | {"seasons"},
     exit=code, tests=ran, honest={name: line["told"] for name, line in honest.items()})
step(3, "every planted boundary is caught", len(planted) == 10 and all(line["holds"] and line["told"] for line in planted), planted={line["name"]: line["holds"] for line in planted})

ARMS = {"non_integral_clockdecl": (109, "non_integral_period", 3, "forl-types"), "overflow": (109, "sim_time_overflow", 3, "forl-types"),
        "missing_row": (506, "", 5, "forl-clock"), "dst_row": (902, "registry_load_rejected", 5, "forl-registry")}
got = {arm: {(r["code"], r["subcase"], r["exit"], r["raised_by"]) for r in refusals if r["arm"] == arm} for arm in ARMS}
step(4, "the refusals have their code, subcase, exit and raiser", got == {arm: {want} for arm, want in ARMS.items()}, got={arm: sorted(said) for arm, said in got.items()})

shorter = OUT / "calendars_23_hours.toml"
before, mark, after = CALENDARS.read_text(encoding="utf-8").partition('id = "site-local:')
assert "day_s = 86400" in after
shorter.write_text(before + mark + after.replace("day_s = 86400", "day_s = 82800", 1), encoding="utf-8")
code, said = run(XTASK, "lint", "registries", "--installed", "M0", "--file", f"calendars={shorter}")
rejected = [r for r in (json.loads(line) for line in said.splitlines() if line.startswith("{")) if r.get("verdict") == "rejected"]
why = rejected[0].get("refusal") or {} if rejected else {}
step(5, "the loader refuses a day of 23 hours", code == 8 and len(rejected) == 1 and rejected[0]["lint_id"] == "calendars/dst-dependent-day"
     and (why.get("code"), why.get("subcase"), why.get("exit"), why.get("raised_by")) == ARMS["dst_row"], exit=code, refusal=why)

tables = [line.split(" ")[1:] for line in EXPECTED.read_text(encoding="utf-8").splitlines() if line.startswith("table ")]
(OUT / "boundary_table.digest").write_text("".join(f"{hex_}  {name} {n}\n" for name, n, hex_ in tables), encoding="utf-8")
common = {"bead": "BD-291", "test": "bd_291", "ts_utc": began, "verifier": f"cargo test -p forl-clock --test bd_291@{REVISION}", "trust_root": REVISION,
          "host_scope": TRIPLE, "record": "registries/gates.toml#G-TIME-01", "inputs": {str(p): digest(p) for p in (CALENDARS, EXPECTED)},
          "output_digest": digest(OUT / "test_bd_291.txt")}
write("gate.jsonl", [line | common for line in gate])
write("refusal.jsonl", [line | {"bead": "BD-291", "test": "bd_291", "ts_utc": began} for line in refusals + ([{"arm": "loader", "input": shorter.name} | why] if why else [])])

row = re.search(r'\[\[gate\]\]\nid = "G-TIME-01"\n(?:[^\[\n].*\n)*?predicate_digest = "([0-9a-f]{64})"', pathlib.Path("registries/gates.toml").read_text(encoding="utf-8"))
toolchain = tomllib.loads(pathlib.Path("rust-toolchain.toml").read_text(encoding="utf-8"))["toolchain"]["channel"]
record = {
    "schema": "forl.gate_run_ref.v1", "kind": "gate_run_ref", "gate": "G-TIME-01", "arm": None, "predicate_digest": row[1], "verdict": "fail" if failed else "pass",
    "revision": REVISION, "window": {"started_utc": began, "finished_utc": now()},
    "scope": {"calendars": {name: {"periods": int(n), "table": hex_} for name, n, hex_ in tables}, "span": SPAN},
    "configuration": {"toolchain": toolchain, "target": TRIPLE, "features": "default", "calendars": digest(CALENDARS), "lock": digest("Cargo.lock")},
    "inputs": [{"path": str(p), "blake3": digest(p)} for p in (CALENDARS, EXPECTED)] + [{"path": name, "blake3": digest(OUT / name)} for name in ("test_bd_291.txt", "gate.jsonl", "refusal.jsonl")],
}
(OUT / "gate_run_ref.json").write_text(json.dumps(record, indent=2, sort_keys=True) + "\n", encoding="utf-8")
step(6, f"the record says {record['verdict']}", True, record=digest(OUT / "gate_run_ref.json"))
sys.exit(failed)
