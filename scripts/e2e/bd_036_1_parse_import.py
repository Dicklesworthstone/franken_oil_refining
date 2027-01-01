"""bd_036_1_parse_import.py XTASK SCRATCH OUT TRIPLE REVISION: steps 3 to 8 of bd_036_1_parse_import.sh, with trackers in new folders below SCRATCH.

It reads the plan's tables with a few lines of its own, so that the counts do not come from the program under test. Each step adds a line to
OUT/e2e.jsonl. The exit is the number of the first step that fails."""
import datetime
import hashlib
import json
import os
import pathlib
import re
import signal
import subprocess
import sys
import time

xtask, scratch, out = (pathlib.Path(a).resolve() for a in sys.argv[1:4])
triple, revision = sys.argv[4:6]
PLAN = pathlib.Path("COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md").resolve()
# A tracker below SCRATCH is found from its own folder, and RUST_LOG keeps br's logging out of its JSON.
ENV = {name: value for name, value in os.environ.items() if not name.startswith(("BEADS_", "BD_", "BR_"))} | {"RUST_LOG": "error"}


def br(folder, *args):
    done = subprocess.run(["br", *args], cwd=folder, env=ENV, capture_output=True, text=True, stdin=subprocess.DEVNULL)
    if done.returncode:
        raise AssertionError(f"br {' '.join(args[:2])}: {done.returncode}: {done.stderr.strip()[-300:]}")
    return done.stdout


def offered_by(folder):
    """The references of what `br ready` offers. It prints no reference itself, so they come from the tracker's file."""
    with open(pathlib.Path(folder) / ".beads/issues.jsonl", encoding="utf-8") as lines:
        issues = [json.loads(line) for line in lines if line.strip()]
    names = {row["id"]: row.get("external_ref") for row in issues}
    return {names[row["id"]] for row in json.loads(br(folder, "ready", "--json", "--limit", "0"))}


def tracker(name):
    folder = scratch / name
    folder.mkdir()
    br(folder, "init", "--prefix", "try")
    return folder


def command(folder, journal, plan=PLAN):
    return [str(xtask), "beads", "import", "--plan", str(plan), "--tracker", str(folder), "--journal", str(journal)]


def run(folder, name, plan=PLAN):
    """One import to its end: its exit, and its lines of JSON. Both are kept."""
    done = subprocess.run(command(folder, out / f"{name}.journal.jsonl", plan), env=ENV, capture_output=True, text=True, stdin=subprocess.DEVNULL)
    said = (done.stdout + done.stderr).replace(str(scratch), "$SCRATCH").replace(str(pathlib.Path.cwd()), ".")
    (out / f"{name}.jsonl").write_text(said, encoding="utf-8")
    lines = [json.loads(line) for line in said.splitlines() if line.startswith("{")]
    return done.returncode, lines


def writes(name):
    journal = out / f"{name}.journal.jsonl"
    return [json.loads(line) for line in journal.read_text(encoding="utf-8").splitlines()] if journal.exists() else []


def issues(folder):
    """Every issue of the tracker by its reference."""
    br(folder, "sync", "--flush-only")
    rows = [json.loads(line) for line in (folder / ".beads/issues.jsonl").read_text(encoding="utf-8").splitlines()]
    named = {row["external_ref"]: row for row in rows}
    assert len(named) == len(rows), "two issues with one reference"
    return named


def edges(rows):
    """Every edge between two references."""
    names = {row["id"]: reference for reference, row in rows.items()}
    return {(reference, d["type"], names[d["depends_on_id"]]) for reference, row in rows.items() for d in row.get("dependencies", [])}


HELD = set()


def plan_says():
    """Beads with what they wait for, the packages, and the day-one list."""
    text = PLAN.read_text(encoding="utf-8")

    def section(number):
        start = text.index(f"\n### {number} ") + len("\n### ")
        end = re.search(r"^#{1,3} ", text[start:], re.M)
        return text[start:start + end.start()] if end else text[start:]

    beads = {}
    for line in section("72.7").splitlines():
        if re.match(r"\| BD-\d{3} \|", line):
            cells = [c.strip() for c in re.split(r"(?<!\\)\|", line)[1:-1]]
            beads[cells[0]] = set(re.findall(r"BD-\d{3}", cells[3]))
    for line in section("72.2").splitlines():
        if re.match(r"\| BD-\d{3} \|", line):
            cells = [c.strip() for c in line.split("|")[1:-1]]
            held = set(re.findall(r"BD-\d{3}", cells[2]))
            beads[cells[0]] |= held
            HELD.add(cells[0])
    packages = re.findall(r"^#### (WP-\S+) ", section("72.7"), re.M)
    day_one = {m for line in section("72.6").splitlines() for m in re.findall(r"^\| (BD-\d{3}) \|", line)}
    return beads, packages, day_one


BEADS, PACKAGES, DAY_ONE = plan_says()


def step3():
    done = subprocess.run([str(xtask), "beads", "import", "--plan", str(PLAN), "--dry-run"], capture_output=True, text=True, env=ENV)
    (out / "plan.json").write_text(done.stdout, encoding="utf-8")
    said = json.loads(done.stdout)
    assert done.returncode == 0 and said["exit"] == 0, done.stderr
    assert (said["beads"], said["packages"], len(said["ready"])) == (377, 52, 18), said
    assert (len(BEADS), len(PACKAGES), len(HELD)) == (377, 52, 16) and set(said["ready"]) == DAY_ONE, "the two readings of the plan differ"
    OUTPUT[3] = {"records": said["records"]}
    return "the plan reads: 52 packages, 377 beads, 18 of them ready on day one"


def step4():
    folder = tracker("fault")
    text = PLAN.read_text(encoding="utf-8")
    row = next(line for line in text.splitlines() if line.startswith("| BD-021 |") and line.count("|") >= 7)
    cells = row.split("|")
    cells[4] = " BD-999 "
    planted = scratch / "plan_with_a_fault.md"
    planted.write_text(text.replace(row, "|".join(cells)), encoding="utf-8")
    code, said = run(folder, "fault", planted)
    found = [(line["lint_id"], line["row"]) for line in said if line.get("kind") == "finding"]
    assert code == 8 and ("beads/unknown", "BD-021") in found, (code, found)
    assert not writes("fault") and not issues(folder), "something was written"
    return "an edge to a bead that is not there is exit 8 and writes nothing"


WHOLE, OUTPUT = {}, {}


def step5():
    folder, decoy, journal = tracker("whole"), tracker("decoy"), out / "whole.journal.jsonl"
    # A variable that names another tracker must not lead there. While this import is at work, a second one is refused and names it.
    with open(out / "whole.jsonl", "w", encoding="utf-8") as file:
        first = subprocess.Popen(command(folder, journal), env=ENV | {"BEADS_DIR": str(decoy / ".beads")}, stdout=file, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL)
    while first.poll() is None and not writes_so_far(journal):
        time.sleep(0.05)
    second = subprocess.run(command(folder, out / "second.journal.jsonl"), env=ENV, capture_output=True, text=True, stdin=subprocess.DEVNULL)
    assert first.poll() is None, "the first import ended before the second one was refused"
    assert second.returncode == 5 and f"another import is at work: process {first.pid} since" in second.stderr, second.stderr[-300:]
    assert not writes("second"), "the second import wrote"
    code = first.wait()
    said = [json.loads(line) for line in (out / "whole.jsonl").read_text(encoding="utf-8").splitlines() if line.startswith("{")]
    assert code == 0, said[-1:]
    assert not issues(decoy), "the import went to the other tracker"
    OUTPUT[5] = said[-1]["tracker"]
    rows = issues(folder)
    WHOLE["edges"], WHOLE["said"] = edges(rows), said[-1]
    phases = {row["external_ref"] for row in rows.values() if row["external_ref"].startswith("PHASE-")}
    assert set(rows) == set(BEADS) | set(PACKAGES) | phases | {"PLAN-FORL"}, "other issues than the plan's"
    blocks = {(a, b) for a, kind, b in WHOLE["edges"] if kind == "blocks"}
    assert blocks == {(bead, dep) for bead, deps in BEADS.items() for dep in deps}, "other edges than the plan's"
    assert said[-1]["created"] == len(rows) and not said[-1]["updated"] + said[-1]["connected"] + said[-1]["drift"], said[-1]
    ready = offered_by(folder)
    beads = {r for r in ready if r.startswith("BD-")}
    assert beads == DAY_ONE, sorted(beads ^ DAY_ONE)
    (out / "ready.json").write_text(json.dumps(sorted(beads)) + "\n", encoding="utf-8")
    return f"one import makes {len(rows)} issues and {len(WHOLE['edges'])} edges, and br ready offers the 18 beads of day one; a second import at the same time is refused"


def step6():
    folder = scratch / "whole"
    before = (folder / ".beads/issues.jsonl").read_bytes()
    code, said = run(folder, "again")
    last = said[-1]
    assert code == 0 and not writes("again"), (code, len(writes("again")))
    assert [last[k] for k in ("created", "updated", "connected", "drift")] == [0, 0, 0, 0], last
    assert last["tracker"] == WHOLE["said"]["tracker"] and (folder / ".beads/issues.jsonl").read_bytes() == before
    OUTPUT[6] = last["tracker"]
    return "the same import again writes nothing"


def killed(folder, name, after):
    """Starts an import and kills it once its journal has more than `after` lines."""
    journal = out / f"{name}.journal.jsonl"
    going = subprocess.Popen(command(folder, journal), env=ENV, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, stdin=subprocess.DEVNULL, start_new_session=True)
    while going.poll() is None and len(writes_so_far(journal)) <= after:
        time.sleep(0.05)
    assert going.poll() is None, f"{name} ended before it was killed"
    os.killpg(going.pid, signal.SIGKILL)
    going.wait()


def writes_so_far(journal):
    return journal.read_bytes().split(b"\n")[:-1] if journal.exists() else []


def step7():
    folder = tracker("broken")
    made = {}
    for name, after in (("killed_1", 20), ("killed_2", 200)):
        killed(folder, name, after)
        now = {reference: row["id"] for reference, row in issues(folder).items()}
        assert len(now) > len(made) and all(now[r] == i for r, i in made.items()), "an issue was lost or made anew"
        made = now
    code, said = run(folder, "resumed")
    rows = issues(folder)
    assert code == 0 and all(rows[r]["id"] == i for r, i in made.items()), code
    assert edges(rows) == WHOLE["edges"] and said[-1]["tracker"]["edge_set"] == WHOLE["said"]["tracker"]["edge_set"], "other edges"
    assert said[-1]["created"] == len(rows) - len(made), said[-1]
    OUTPUT[7] = said[-1]["tracker"]
    return f"killed twice, at {len(made)} issues the second time, and then finished: nothing lost or doubled, the same edges"


def step8():
    folder = scratch / "whole"
    ids = {reference: row["id"] for reference, row in issues(folder).items()}
    free, other = sorted(DAY_ONE)[:2]
    waits = next(bead for bead, deps in BEADS.items() if len(deps) > 1 and not deps & DAY_ONE)
    lost = sorted(BEADS[waits])[0]
    br(folder, "dep", "remove", ids[waits], ids[lost])
    br(folder, "update", ids[other], "--description", "Somebody wrote this, and it is longer than the card of an import would be. " * 40)
    br(folder, "dep", "add", ids[waits], ids[other], "--type", "blocks")
    br(folder, "close", ids[free], "--reason", "done")
    code, said = run(folder, "mended")
    rows = issues(folder)
    about = {(line["lint_id"], line["row"]) for line in said if line.get("kind") == "finding"}
    assert code == 0 and len(writes("mended")) == said[-1]["connected"] == 1, (code, writes("mended"))
    assert edges(rows) == WHOLE["edges"] | {(waits, "blocks", other)}, "other edges"
    assert about == {("beads/beyond-the-plan", waits)}, about
    assert rows[free]["status"] == "closed" and rows[other]["description"].startswith("Somebody wrote this"), "somebody's work is gone"
    # A held bead is not offered, not even when it waits for nothing. Once somebody has opened it, it is, and the next import leaves it open.
    offered = lambda: offered_by(folder)
    held = min(HELD, key=lambda bead: (len(BEADS[bead]), bead))
    for dep in BEADS[held]:
        br(folder, "dep", "remove", ids[held], ids[dep])
    assert held not in offered(), f"{held} is offered before its trigger is decided"
    br(folder, "update", ids[held], "--status", "open")
    assert held in offered(), f"{held} is not offered once it is open"
    code, said = run(folder, "opened")
    assert code == 0 and said[-1]["updated"] == 0 and issues(folder)[held]["status"] == "open", said[-1]
    OUTPUT[8] = said[-1]["tracker"]
    return f"a lost edge comes back; a closed issue, somebody's description and an edge beyond the plan stay; {held} is offered only once somebody has opened it"


for number, step in enumerate((step3, step4, step5, step6, step7, step8), 3):
    began, what, verdict = time.monotonic(), "", "pass"
    try:
        what = step()
        print(f"step {number}: {what}", flush=True)
    except (AssertionError, KeyError, IndexError, StopIteration, ValueError) as error:
        what, verdict = f"{type(error).__name__}: {error}"[:600].replace(str(scratch), "$SCRATCH"), "fail"
        print(f"bd_036_1: step {number}: {what}", file=sys.stderr)
    now = datetime.datetime.now(datetime.UTC).strftime("%Y-%m-%dT%H:%M:%SZ")
    row = {"ts_utc": now, "bead": "BD-036.1", "test": "bd_036_1_parse_import", "step": number, "what": what, "verdict": verdict,
           "exit": 0 if verdict == "pass" else number, "refusal": None, "scope": "a scratch tracker", "input_sha256": {PLAN.name: hashlib.sha256(PLAN.read_bytes()).hexdigest()},
           "output": OUTPUT.get(number), "seconds": round(time.monotonic() - began), "host": triple, "revision": revision}
    with open(out / "e2e.jsonl", "a", encoding="utf-8") as file:
        file.write(json.dumps(row, ensure_ascii=False) + "\n")
    if verdict == "fail":
        sys.exit(number)
