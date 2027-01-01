"""Steps 2 to 4 of scripts/e2e/bd_046_claim_core.sh, which describes them.

bd_046_claim_core.py XTASK READ_CLAIM WORK OUT REVISION TRIPLE     (run at the repository's root)

Exit 0, or the number of the first step that does not hold, or 9 if this script itself fails.
"""
import csv
import json
import pathlib
import subprocess
import sys
import time
import traceback

XTASK, READ, WORK, OUT = sys.argv[1], sys.argv[2], pathlib.Path(sys.argv[3]), pathlib.Path(sys.argv[4])
REVISION, TRIPLE = sys.argv[5:7]
FIXTURES = pathlib.Path("tests/fixtures/bd_046")
GOLDEN = FIXTURES / "claims.tsv"
LOG = (OUT / "e2e.jsonl").open("w")


def run(*args):
    done = subprocess.run([str(a) for a in args], capture_output=True, text=True, stdin=subprocess.DEVNULL)
    return done.returncode, done.stdout, done.stderr


def digest(path):
    code, out, err = run(XTASK, "digest", path)
    if code != 0:
        raise RuntimeError(err)
    return out.split()[0]


def say(step, name, holds, **detail):
    line = {"bead": "BD-046", "log_profile": "e2e", "test": "bd_046_claim_core", "step": step, "case": name, "holds": holds, "detail": detail,
            "source_commit": REVISION, "host": {"scope": "native", "triple": TRIPLE}, "ts_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())}
    LOG.write(json.dumps(line, sort_keys=True).replace(str(WORK), "$SCRATCH") + "\n")
    LOG.flush()
    print(f"step {step}: {name}: {'holds' if holds else 'DOES NOT HOLD ' + json.dumps(detail)[:900]}", flush=True)
    if not holds:
        sys.exit(step)


def steps():
    for lint in ("deps", "milestone"):
        code, out, err = run(XTASK, "lint", lint)
        say(2, f"xtask lint {lint} finds nothing", code == 0, exit=code, said=(out + err)[-400:] if code else "")

    with GOLDEN.open(encoding="utf-8", newline="") as file:
        rows = list(csv.DictReader(file, delimiter="\t"))
    if len(rows) < 9:
        raise RuntimeError(f"{GOLDEN} has only {len(rows)} rows")
    for row in rows:
        path = FIXTURES / f"{row['file']}.wire"
        issued = ["--issued", row["issued"]] if row["issued"] else []
        start = time.monotonic()
        code, out, err = run(READ, path, *issued)
        answer = json.loads(out) if out else {"stderr": err}
        want = {"claim": row["claim"], "gate_eligible": row["gate_eligible"] == "yes"} if row["claim"] else {
            "code": int(row["code"]), "subcase": row["subcase"], "exit": int(row["exit"])}
        holds = code == int(row["exit"]) and all(answer.get(key) == value for key, value in want.items())
        say(3, row["file"] + (f", the store issued {row['issued'][:8]}" if issued else ""), holds, input_blake3=digest(path), exit=code, answer=answer, want=want,
            seconds=round(time.monotonic() - start, 3))

    fresh = WORK / "fixtures"
    fresh.mkdir()
    code, _, err = run(READ, "--write", fresh)
    there = {path.name: path.read_bytes() for path in FIXTURES.glob("*.wire")}
    here = {path.name: path.read_bytes() for path in fresh.glob("*.wire")}
    differ = sorted(name for name in there.keys() | here.keys() if there.get(name) != here.get(name))
    say(4, "this machine writes the same bytes as the committed files", code == 0 and here and not differ, exit=code, files=len(here), differ=differ,
        golden_blake3=digest(GOLDEN), stderr=err[-300:])


try:
    steps()
except Exception:  # noqa: BLE001 - whatever it is, it is this script's fault and no verdict
    traceback.print_exc()
    sys.exit(9)
