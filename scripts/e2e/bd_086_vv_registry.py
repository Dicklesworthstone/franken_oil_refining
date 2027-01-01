"""The steps of scripts/e2e/bd_086_vv_registry.sh: XTASK SCRATCH OUT REVISION.

Every case works on its own copy of the files that `xtask check-forl-claims` reads, below SCRATCH. Writes OUT/lints.jsonl, one
line per case with what the command was asked, what it found and what was wanted; exits with the number of the first step that
failed, or 0.
"""
import json
import pathlib
import shutil
import subprocess
import sys
import time
import tomllib

XTASK, SCRATCH, OUT, REVISION = sys.argv[1], pathlib.Path(sys.argv[2]), pathlib.Path(sys.argv[3]), sys.argv[4]
CLAIMS, GATES, RUNS, ISSUES = "forl-claims.json", "registries/gates.toml", "registries/gate_runs.toml", ".beads/issues.jsonl"
FILES = [CLAIMS, GATES, RUNS, ISSUES, "registries/crates.toml", "registries/milestones.toml", "registries/oracles.toml"]
FIXTURES = pathlib.Path("tests/fixtures/bd_086")
cases, failed = [], 0


def copy(name):
    root = SCRATCH / name
    for file in FILES + [r["source"] for r in tomllib.loads(pathlib.Path(RUNS).read_text(encoding="utf-8"))["run"]]:
        (root / file).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(file, root / file)
    return root


def edit(root, file, old, new):
    text = (root / file).read_text(encoding="utf-8")
    assert text.count(old) == 1, f"{file} holds {text.count(old)} times {old[:60]!r}"
    (root / file).write_text(text.replace(old, new), encoding="utf-8")


def digest(path):
    done = subprocess.run([XTASK, "digest", str(path)], capture_output=True, text=True, check=True)
    return done.stdout.split()[0].removeprefix("blake3:")


def case(step, name, root, want, words, *flags):
    """Run the command over `root`; `want` is the exit code and the rules, and every one of `words` has to be said."""
    global failed
    done = subprocess.run([XTASK, "check-forl-claims", "--root", str(root), *flags], capture_output=True, text=True,
                          stdin=subprocess.DEVNULL)
    lines = [json.loads(line) for line in done.stdout.splitlines()]
    rules = sorted({line["lint_id"] for line in lines if "lint_id" in line} | {str(line["code"]) for line in lines if "code" in line})
    silent = [w for w in words if w not in done.stdout]
    holds = (done.returncode, rules) == (want[0], sorted(want[1])) and not silent
    cases.append({"bead": "BD-086", "test": "bd_086_vv_registry", "step": step, "case": name, "exit": done.returncode, "rules": rules,
                  "wanted": {"exit": want[0], "rules": sorted(want[1]), "said": words}, "holds": holds,
                  "verifier": f"xtask check-forl-claims@{REVISION}", "host_scope": "one-host",
                  "digests": {file: digest(root / file) for file in (CLAIMS, GATES, RUNS)},
                  "ts_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())})
    print(f"step {step}, {name}: {'holds' if holds else 'wrong'}", flush=True)
    if not holds:
        failed = failed or step
        print(f"bd_086: step {step}, {name}: exit {done.returncode}, {rules}, not said: {silent}\n{done.stdout[-1500:]}"
              f"{done.stderr[-500:]}", file=sys.stderr)
    return lines


def with_row(name, fixture):
    root = copy(name)
    claims = json.loads((root / CLAIMS).read_text(encoding="utf-8"))
    claims["rows"] += json.loads((FIXTURES / fixture).read_text(encoding="utf-8"))["rows"]
    (root / CLAIMS).write_text(json.dumps(claims, ensure_ascii=False), encoding="utf-8")
    return root


def gate_of(key):
    text = pathlib.Path(GATES).read_text(encoding="utf-8")
    return text[text.index(f'[[gate]]\nid = "{key}"\n'):].split("\n[[gate]]", 1)[0]


CLEAN = (0, [])
rows = case(1, "the committed tree", copy("live"), CLEAN, ["G-STORE-01", "forl-store"], "--json")
expected = len(json.loads(pathlib.Path(CLAIMS).read_text(encoding="utf-8"))["rows"])
if sum(line["kind"] == "row" for line in rows) != expected:
    failed = failed or 1
    print(f"bd_086: step 1: --json does not list the {expected} rows", file=sys.stderr)

case(2, "a row for an M0 crate", with_row("honest-row", "honest_m0_row.json"), CLEAN, [])
case(2, "a row for an M3 crate", with_row("m3-row", "planted_m3_row.json"), (8, ["claims/early-row"]),
     ["treasury.fixture", "forl-treasury arrives with M3"])

lone = copy("no-producer")
edit(lone, ISSUES, '"gate:G-WS-01"', '"no-gate"')  # due in week 0; no later gate is due yet
case(3, "a gate without a producer", lone, (8, ["gate/no-producer", "gate/producer-label"]), ["G-WS-01", "BD-024"])

drift = copy("drift")
lines = (drift / ISSUES).read_text(encoding="utf-8").splitlines(keepends=True)
own = [n for n, line in enumerate(lines) if '"gate:G-STORE-01"' in line]
assert len(own) == 1 and "10⁶-record chain" in lines[own[0]], own
lines[own[0]] = lines[own[0]].replace("10⁶-record chain", "10⁵-record chain")
(drift / ISSUES).write_text("".join(lines), encoding="utf-8")
case(4, "a threshold copied wrong", drift, (8, ["lpred/other-numbers"]),
     ["G-STORE-01", tomllib.loads(gate_of("G-STORE-01"))["gate"][0]["predicate_digest"]])

# A run of today, written as its producer would. Step 7 gives it an arm that G-WS-01 does not have.
gate = tomllib.loads(gate_of("G-WS-01"))["gate"][0]
record = {"gate": "G-WS-01", "arm": None, "predicate_digest": gate["predicate_digest"], "scope": "a synthetic run",
          "configuration": "bd_086_vv_registry", "inputs": [digest(GATES)], "revision": "a" * 40, "verdict": "pending",
          "window": {"started_utc": "2026-12-30T00:00:00Z", "finished_utc": "2026-12-30T00:01:00Z"}}


def taken(name, **changes):
    root = copy(name)
    (root / "run.json").write_text(json.dumps(record | changes) + "\n", encoding="utf-8")
    return root, f"run.json={digest(root / 'run.json')}"


grown, named = taken("a-run")
before = (grown / RUNS).read_bytes()
case(5, "a run is taken in", grown, CLEAN, [], "--import", named)
after = (grown / RUNS).read_bytes()
if not (after.startswith(before) and len(after) > len(before)):
    failed = failed or 5
    print("bd_086: step 5: the earlier rows did not keep their bytes", file=sys.stderr)
case(5, "with every earlier run in its place", grown, CLEAN, [], "--before", RUNS)

week_0 = tomllib.loads(pathlib.Path(RUNS).read_text(encoding="utf-8"))["run"]
fresh = copy("week-0")
(fresh / RUNS).write_text("schema_version = 1\n", encoding="utf-8")
flags = [w for r in week_0 for w in ("--import", f"{r['source']}={r['digest'].removeprefix('blake3:')}")]
case(6, "week 0's records", fresh, CLEAN, [f'"runs_after":{len(week_0)}'], *flags)
again = tomllib.loads((fresh / RUNS).read_text(encoding="utf-8"))["run"]
if [r["record"].encode() for r in again] != [pathlib.Path(r["source"]).read_bytes() for r in week_0]:
    failed = failed or 6
    print("bd_086: step 6: an imported record differs from its evidence", file=sys.stderr)
flipped = fresh / week_0[-1]["source"]
data = bytearray(flipped.read_bytes())
data[len(data) // 2] ^= 1
flipped.write_bytes(data)
case(6, "one flipped byte", fresh, (8, ["505"]), ["digest_mismatch"], *flags)

keyless = copy("no-key")
edit(keyless, GATES, gate_of("INV-RT-03") + "\n", "")
count = len(tomllib.loads(pathlib.Path(GATES).read_text(encoding="utf-8"))["gate"])
edit(keyless, GATES, f"gate_count = {count}\n", f"gate_count = {count - 1}\n")
case(7, "the row of INV-RT-03 is gone", keyless, (8, ["gate/unresolved-label"]), ["INV-RT-03", "BD-042"])
strange, named = taken("strange-arm", arm="aarch64")
case(7, "a run of an arm nobody registered is not taken in", strange, (8, ["lpred/unregistered-arm"]), ["aarch64", "G-WS-01"],
     "--import", named)
chance = tomllib.loads(gate_of("G-M0-FIDELITY"))["gate"][0]["predicate_digest"]
unsaid, named = taken("no-chances", gate="G-M0-FIDELITY", predicate_digest=chance)
case(7, "a statistical run that names no study", unsaid, (3, ["715"]), ["operating_characteristic_undeclared"], "--import", named)
if any((root / RUNS).read_bytes() != before for root in (strange, unsaid)):
    failed = failed or 7
    print("bd_086: step 7: a refused run was written down", file=sys.stderr)
study, named = taken("chances", gate="G-M0-FIDELITY", predicate_digest=chance, study_decl="5" * 64)
case(7, "one that names its study", study, CLEAN, [], "--import", named)

(OUT / "lints.jsonl").write_text("".join(json.dumps(c, ensure_ascii=False) + "\n" for c in cases), encoding="utf-8")
sys.exit(failed)
