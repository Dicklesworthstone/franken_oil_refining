"""The steps of scripts/e2e/bd_034_store.sh: LOG_CORE PROJECTION_DB SCRATCH OUT.

The two programs are forl-store's examples, one for each half of the crate, and here they work on the same store: what
`log_core` appended, `projection_db` projects. Every call is a process of its own, and SCRATCH is a new folder on a real
disk. Writes OUT/e2e.jsonl, one line per step, and OUT/refusal.jsonl, one line per refusal; exits with the number of the
first step that failed, or 0.
"""
import json
import pathlib
import shutil
import subprocess
import sys
import time

LOG, SQL, SCRATCH, OUT = *sys.argv[1:3], *map(pathlib.Path, sys.argv[3:5])
SEGMENT = "journal.provisional"
RECORDS = 10_000
steps, refusals, live = [], [], {}


class Wrong(Exception):
    pass


def need(holds, what):
    if not holds:
        raise Wrong(what)


def call(program, *words):
    """Exit code and the lines of JSON that the program wrote."""
    done = subprocess.run([program, *map(str, words)], capture_output=True, text=True, stdin=subprocess.DEVNULL)
    return done.returncode, [json.loads(line) for line in done.stdout.splitlines()], done.stderr


def good(program, *words):
    code, lines, said = call(program, *words)
    need(code == 0, f"{words[0]} ended with {code}: {said.strip()[-300:]}")
    return lines


def refused(trigger, code, exit_code, subcase, program, *words):
    got, lines, _ = call(program, *words)
    said = lines[-1] if lines else {}
    refusals.append({"bead": "BD-034", "step": 3, "trigger": trigger, "asked": words[0], **said})
    need((got, said.get("refused"), said.get("exit"), said.get("subcase")) == (exit_code, code, exit_code, subcase),
         f"{trigger}, {words[0]}: exit {got}, said {said}; wanted {code}, exit {exit_code}, subcase {subcase!r}")
    return said["why"]


def copy(name):
    shutil.copytree(SCRATCH / "store", SCRATCH / name)
    return SCRATCH / name


def assembled():
    store = SCRATCH / "store"
    store.mkdir()
    acks = good(LOG, "fill", store, RECORDS, 4096)
    need([a["ack"] for a in acks] == list(range(1, RECORDS + 1)), "an acknowledgement is missing or out of order")
    seen = good(LOG, "check", store)[-1]
    projected = good(SQL, "publish", store)[-1]
    for program, held in (("log_core", seen), ("projection_db", projected)):
        need((held["records"], held["seq"], held["head"]) == (RECORDS, RECORDS, acks[-1]["head"]),
             f"{program} does not find the store that was acknowledged: {held}")
    need(good(LOG, "check", store)[-1] == seen, "the projection changed the log")
    live.update(projected)
    return {**seen, "projection": projected["digest"], "before_last": acks[-2]["head"]}


def damaged():
    log = copy("flipped-record")
    held = bytearray((log / SEGMENT).read_bytes())
    held[len(held) // 2] ^= 1
    (log / SEGMENT).write_bytes(held)
    # The database lies there whole, but it is not served from while its log is damaged.
    for program, words in ((LOG, ["check"]), (SQL, ["check"]), (SQL, ["publish"]), (SQL, ["serve"])):
        refused("one bit of a record", 505, 8, "mid_log_corruption", program, *words, log)
    need((log / SEGMENT).read_bytes() == held, "a refusal changed the damaged log")

    gone = copy("missing-blob")
    victim = sorted(p for p in (gone / "cas").iterdir() if p.is_file() and not p.name.startswith("."))[0]
    victim.unlink()
    why = refused("a blob taken away", 506, 5, "", LOG, "check", gone)
    need(victim.name in why, f"the refusal does not name the blob: {why}")

    moved = copy("moved-anchor")
    good(LOG, "append", moved, RECORDS, live["head"])
    why = refused("an append on a head that has moved", 502, 6, "", LOG, "append", moved, RECORDS, live["head"])
    need(live["head"] in why, f"the refusal does not name the head: {why}")
    after = good(SQL, "publish", moved)[-1]
    need((after["seq"], after["rewritten"]) == (RECORDS + 1, None), f"the projection did not go on from its place: {after}")
    return {"damaged_copies": 3, "refusals": len(refusals)}


def projected_again():
    whole = good(SQL, "rebuild", SCRATCH / "store", SCRATCH / "again", RECORDS)[-1]
    need(whole["digest"] == live["digest"], f"rebuilt {whole['digest']}, live {live['digest']}")
    # The database has seen the record whose tail is torn off here, so it is ahead of the log and is written again.
    torn = copy("torn-tail")
    with open(torn / SEGMENT, "r+b") as file:
        file.truncate((torn / SEGMENT).stat().st_size - 7)
    seen = good(LOG, "check", torn)[-1]
    need((seen["records"], len(seen["recovered"])) == (RECORDS - 1, 1), f"no recovery of the torn record: {seen}")
    after = good(SQL, "publish", torn)[-1]
    need((after["head"], after["records"], after["recovered"]) == (seen["head"], RECORDS - 1, 1),
         f"the projection is not the recovered log's: {after}")
    need(after["rewritten"] == "it is not of this log", f"a database ahead of its log was used: {after}")
    fresh = good(SQL, "rebuild", torn, SCRATCH / "torn-again", RECORDS)[-1]
    need(fresh["digest"] == after["digest"], f"rebuilt {fresh['digest']}, live {after['digest']}")
    return {"digest": whole["digest"], "after_a_torn_tail": fresh["digest"]}


failed = 0
for number, step in ((2, assembled), (3, damaged), (4, projected_again)):
    began = time.time()
    row = {"bead": "BD-034", "test": "bd_034_store", "step": number, "name": step.__name__,
           "ts_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(began))}
    try:
        row |= {"exit": 0, "result": step()}
    except (Wrong, OSError, ValueError, KeyError, IndexError) as error:
        row |= {"exit": 8, "wrong": f"{type(error).__name__}: {error}"}
        failed = failed or number
        print(f"bd_034: step {number}: {error}", file=sys.stderr)
    row["seconds"] = round(time.time() - began, 2)
    steps.append(row)
    print(f"step {number}, {step.__name__}: {'wrong' if row['exit'] else 'holds'}, {row['seconds']} s", flush=True)
    if number == 2 and failed:
        break
for name, rows in (("e2e.jsonl", steps), ("refusal.jsonl", refusals)):
    (OUT / name).write_text("".join(json.dumps(row).replace(str(SCRATCH), "$SCRATCH") + "\n" for row in rows), encoding="utf-8")
sys.exit(failed)
