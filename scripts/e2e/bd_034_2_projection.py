"""The steps of scripts/e2e/bd_034_2_projection.sh: PROGRAM SCRATCH OUT REGISTRIES EXPECTED.

PROGRAM is the built example `projection_db` of forl-store, and every call is a process of its own. Python's own SQLite reads
the same database files, so what they hold is not only the program's word. Writes OUT/e2e.jsonl, one line per step, and
OUT/refusal.jsonl; exits with the number of the first step that failed, or 0.
"""
import json
import pathlib
import shutil
import signal
import sqlite3
import subprocess
import sys
import time

PROGRAM, SCRATCH, OUT, REGISTRIES, EXPECTED = sys.argv[1], *map(pathlib.Path, sys.argv[2:6])
DATABASE = pathlib.Path("projection.provisional") / "index.fsqlite"
RECORDS = 10_000
steps, refusals, live = [], [], {}


class Wrong(Exception):
    pass


def need(holds, what):
    if not holds:
        raise Wrong(what)


def call(*words):
    """Exit code and the lines of JSON that the program wrote."""
    done = subprocess.run([PROGRAM, *map(str, words)], capture_output=True, text=True, stdin=subprocess.DEVNULL)
    return done.returncode, [json.loads(line) for line in done.stdout.splitlines()], done.stderr


def good(*words):
    code, lines, said = call(*words)
    need(code == 0, f"{words[0]} ended with {code}: {said.strip()[-300:]}")
    return lines


def refused(trigger, code, exit_code, subcase, *words):
    got, lines, _ = call(*words)
    said = lines[-1] if lines else {}
    refusals.append({"bead": "BD-034.2", "step": 6, "trigger": trigger, **said})
    need((got, said.get("refused"), said.get("exit"), said.get("subcase")) == (exit_code, code, exit_code, subcase),
         f"{trigger}: exit {got}, said {said}; wanted {code}, exit {exit_code}, subcase {subcase!r}")
    return said["why"]


def copy(name):
    shutil.copytree(SCRATCH / "store", SCRATCH / name)
    return SCRATCH / name


def by_hand(database, sql):
    """A statement of Python's SQLite on the file; its rows."""
    db = sqlite3.connect(database)
    try:
        with db:
            return db.execute(sql).fetchall()
    finally:
        db.close()


def published():
    (SCRATCH / "store").mkdir()
    head = good("fill", SCRATCH / "store", RECORDS)[-1]
    first = good("publish", SCRATCH / "store")[-1]
    need((first["seq"], first["head"], first["records"]) == (RECORDS, head["head"], RECORDS), f"not the log's head: {first}")
    need(first["rewritten"] is not None, "a database that was not there was used")
    again = good("publish", SCRATCH / "store")[-1]
    need(again == {**first, "rewritten": None}, f"the second opening wrote it again: {again}")
    # The other reader, on a copy, so that it leaves nothing beside the original.
    seen = copy("read-by-sqlite") / DATABASE
    need(by_hand(seen, "PRAGMA integrity_check") == [("ok",)], "SQLite finds the file damaged")
    counts = by_hand(seen, "SELECT COUNT(*), COUNT(DISTINCT schema), COUNT(corrects), COUNT(blob), MAX(seq) FROM record")
    need(counts == [(RECORDS, 3, RECORDS // 17, RECORDS // 250, RECORDS)], f"SQLite counts {counts}")
    mark = by_hand(seen, "SELECT seq, lower(hex(head)) FROM watermark")
    need(mark == [(RECORDS, head["head"])], f"SQLite reads the watermark {mark}")
    live.update(first)
    return {**first, "sqlite": sqlite3.sqlite_version}


def rebuilt():
    dest = SCRATCH / "second"
    part = good("rebuild", SCRATCH / "store", dest, 4000)[-1]
    need((part["seq"], part["rewritten"]) == (4000, "stopped by its budget"), f"the budget did not stop it: {part}")
    whole = good("rebuild", SCRATCH / "store", dest, RECORDS)[-1]
    need(whole["digest"] == live["digest"], f"live {live['digest']}, rebuilt {whole['digest']}")
    # One field, changed by SQLite behind the program's back.
    bad = copy("changed-by-hand")
    by_hand(bad / DATABASE, "UPDATE record SET body = x'00' WHERE seq = 4242")
    code, lines, _ = call("check", bad)
    need((code, lines) == (8, [{"differs": "records 4242"}]), f"the changed row: exit {code}, said {lines}")
    mended = good("publish", bad)[-1]
    need(mended["rewritten"] is not None and mended["digest"] == live["digest"], f"not written again: {mended}")
    need(good("check", bad)[-1]["digest"] == live["digest"], "what was written again is not the log's either")
    return {"digest": whole["digest"], "stopped_at": part["seq"], "named": "records 4242"}


def without_sql():
    said = good("serve", SCRATCH / "store")[-1]
    need(said["digest"] == live["digest"], f"live {live['digest']}, the index {said['digest']}")
    return said


def as_of():
    want = json.loads(EXPECTED.read_text(encoding="utf-8"))
    rows = good("as-of", SCRATCH / "store", *want)
    got = {str(row["seq"]): [row["through"], row["recorded"]] for row in rows}
    for row in rows:
        need(row["records"] == [row["seq"], row["seq"]], f"another number of records: {row}")
    need(got == want, f"replayed {json.dumps(got)}, expected {json.dumps(want)}")
    return {"digests": got}


def locked():
    store = SCRATCH / "lock"
    store.mkdir()
    good("fill", store, 1)
    need(good("declare", store, "v1")[-1] == {"version": 1, "versions": 1, "frozen": False}, "not provisional")
    why = refused("a freeze under the live rulings", 304, 7, "freeze_without_ruling", "freeze", store, REGISTRIES)
    need("OPEN-OWN-18" in why and "OPEN-R1-04" in why, f"the pending rulings are not named: {why}")
    good("fill", store, 1)
    need(good("freeze", store, REGISTRIES, "ruled")[-1]["frozen"], "a fixture ruling did not freeze it")
    refused("a new layout without a migration record", 502, 6, "schema_change_without_migration", "declare", store, "v2")
    after = good("declare", store, "v2", "how v1 becomes v2")[-1]
    need(after == {"version": 2, "versions": 2, "frozen": True}, f"the migrated layout: {after}")
    return after


def killed():
    """Killed with SIGKILL while it publishes: the file is used again as it is, and has everything it said it had."""
    store, said = SCRATCH / "killed", 0
    store.mkdir()
    good("fill", store, 1)
    good("publish", store)
    for turn in range(8):
        written = SCRATCH / f"killed-{turn}.jsonl"
        with open(written, "wb") as out:
            writer = subprocess.Popen([PROGRAM, "follow", str(store), "1000000"], stdout=out, stdin=subprocess.DEVNULL)
            end = time.monotonic() + 60
            while written.read_bytes().count(b"\n") < 15 + 11 * turn:
                need(writer.poll() is None and time.monotonic() < end, "the writer ended or stood still by itself")
                time.sleep(0.001)
            writer.send_signal(signal.SIGKILL)
            need(writer.wait() == -signal.SIGKILL, "the writer did not die of the signal")
        said = json.loads(written.read_bytes().split(b"\n")[-2])["published"]
        # Before anybody mends anything: the database as the dead process left it.
        left = good("check", store)[-1]
        need(left["seq"] >= said, f"turn {turn}: {said} was published, the file ends at {left['seq']}")
        after = good("publish", store)[-1]
        need(after["rewritten"] is None, f"turn {turn}: written again, because {after['rewritten']}")
    good("serve", store)
    return {**after, "kills": 8, "last_published": said}


def encrypted():
    key = bytes(range(101, 133))
    (SCRATCH / "key").write_bytes(key)
    store = copy("encrypted")
    plain = b"the body of record 4242"
    held = lambda: [p for p in (store / DATABASE.parent).rglob("*") if p.is_file() and plain in p.read_bytes()]
    need(held(), "the plain file does not show the body either, so this step would prove nothing")
    said = good("publish", store, SCRATCH / "key")[-1]
    need(said["rewritten"] is not None and said["digest"] == live["digest"], f"another content under the key: {said}")
    need(good("publish", store, SCRATCH / "key")[-1]["rewritten"] is None, "the key did not open its own file")
    need(not held(), "a body stands in the encrypted file")
    code, lines, words = call("publish", store)
    need(code == 1 and not lines and "no key was given" in words, f"a forgotten key: exit {code}, said {lines} {words}")
    need(not held(), "a forgotten key wrote the bodies in plain")
    for path in store.rglob("*"):
        content = path.read_bytes() if path.is_file() else b""
        need(key not in content and key.hex().encode() not in content, f"the key stands in {path.name}")
    try:
        need(not by_hand(store / DATABASE, "SELECT COUNT(*) FROM record"), "SQLite reads the encrypted file")
    except sqlite3.DatabaseError as error:
        refusal = str(error)
    return {"digest": said["digest"], "sqlite_says": refusal}


failed = 0
for number, step in ((2, published), (3, rebuilt), (4, without_sql), (5, as_of), (6, locked), (7, killed), (8, encrypted)):
    began = time.time()
    row = {"bead": "BD-034.2", "test": "bd_034_2_projection", "step": number, "name": step.__name__,
           "ts_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(began))}
    try:
        row |= {"exit": 0, "result": step()}
    except (Wrong, OSError, ValueError, KeyError, IndexError, sqlite3.Error) as error:
        row |= {"exit": 8, "wrong": f"{type(error).__name__}: {error}"}
        failed = failed or number
        print(f"bd_034_2: step {number}: {error}", file=sys.stderr)
    row["seconds"] = round(time.time() - began, 2)
    steps.append(row)
    print(f"step {number}, {step.__name__}: {'wrong' if row['exit'] else 'holds'}, {row['seconds']} s", flush=True)
    if number == 2 and failed:
        break
for name, rows in (("e2e.jsonl", steps), ("refusal.jsonl", refusals)):
    (OUT / name).write_text("".join(json.dumps(row).replace(str(SCRATCH), "$SCRATCH") + "\n" for row in rows), encoding="utf-8")
sys.exit(failed)
