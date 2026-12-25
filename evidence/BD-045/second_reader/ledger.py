"""BD-045's superseding receipts, read by a decoder written from CONTRACT.md alone and held against the nine originals.

Usage: ledger.py REPO_FILES, a folder with evidence/... as git holds it. No code of forl-wire is used.
"""
import json
import pathlib
import subprocess
import sys

root = pathlib.Path(sys.argv[1])


def b3(data, *more):
    done = subprocess.run(["b3sum", "--no-names", *more], input=data, capture_output=True, check=True)
    return done.stdout.decode().strip()


def leb(data, at):
    value = shift = 0
    while True:
        byte = data[at]
        at += 1
        value |= (byte & 127) << shift
        shift += 7
        if byte < 128:
            return value, at


def fields(data):
    out, at = [], 0
    while at < len(data):
        size, at = leb(data, at)
        assert at + size <= len(data), "a field runs over the end"
        out.append(data[at:at + size])
        at += size
    return out


def number(data):
    return int.from_bytes(data, "little")


def field(data):
    size, out = len(data), b""
    while True:
        byte = size & 127
        size >>= 7
        out += bytes([byte | (128 if size else 0)])
        if not size:
            return out + data


def of(tag, canonical):
    """`Digest32::of`: what crates/forl-types/src/digest.rs does."""
    return MODE(tag, canonical)


def try_modes(line, raw):
    """Which way of hashing gives the ledger's own receipt digest."""
    tag = "forl.receipt.v1"
    want = line["receipt_digest"]
    ways = {
        "derive_key(tag)": lambda t, c: b3(c, "--derive-key", t),
        "field(tag)+bytes": lambda t, c: b3(field(t.encode()) + c),
        "field(tag)+field(bytes)": lambda t, c: b3(field(t.encode()) + field(c)),
        "tag+0+bytes": lambda t, c: b3(t.encode() + b"\0" + c),
    }
    for name, way in ways.items():
        if way(tag, raw) == want:
            return name, way
    return None, None


MODE = None
bad = 0


def same(what, seen, wanted):
    global bad
    if seen != wanted:
        bad += 1
        print(f"  DIFFERS {what}: {str(seen)[:110]} | {str(wanted)[:110]}")


ledger = root / "evidence/BD-045/superseding_receipts.jsonl"
lines = [json.loads(text) for text in ledger.read_text().splitlines()]
for index, line in enumerate(lines):
    original = (root / line["original"]).read_bytes()
    j = json.loads(original)
    raw = bytes.fromhex(line["receipt"])
    print(line["original"].replace("evidence/", ""), "result", j["run"]["result"])
    same("original_blake3", line["original_blake3"], b3(original))
    if MODE is None:
        name, MODE = try_modes(line, raw)
        print("  digest by", name)
        if MODE is None:
            MODE = lambda t, c: ""
    same("receipt_digest", line["receipt_digest"], of("forl.receipt.v1", raw))
    f = fields(raw)
    same("fields", len(f), 18)
    if index > 98:
        for n, part in enumerate(f):
            print("   ", n, len(part), part[:60])
    names = ["schema", "lane", "gate_eligible", "target_triple", "rustc_version", "profile", "stack_lock", "catalogue", "calendars",
             "battery_or_case", "transcript_or_input_root", "determinism", "scope", "verified_by", "?", "?", "output", "?", "?", "?"]
    same("schema", f[0].decode(), j["schema"])
    same("lane", f[1], b"")
    same("gate_eligible", f[2], b"")
    same("target_triple", f[3].decode(), j["target_triple"])
    same("rustc_version", f[4].decode(), j["rustc_version"])
    same("profile", f[5].decode(), j["profile"])
    same("stack_lock", f[6].hex(), j["stack_lock"].removeprefix("b3:"))
    for at, key in ((7, "catalogue"), (8, "calendars"), (9, "battery_or_case")):
        same(key + " in the original", j[key], None)
        same(key, f[at].hex(), of("forl.wire.declared-none.v1", key.encode()))
    same("transcript", f[10].hex(), j["transcript_or_input_root"].removeprefix("b3:"))
    text = [part for part in f]
    outputs = [n for n, part in enumerate(text) if part.hex() == j["output"].removeprefix("b3:")]
    print("  output stands in field", outputs)
    runs = [part for part in text if part.startswith(field(b"forl.runner-neutral-run.v1"))]
    same("one run", len(runs), 1)
    r = fields(runs[0])
    run = j["run"]
    if index > 98:
        for n, part in enumerate(r):
            print("     run", n, len(part), part[:48])
    same("source_commit", r[1].decode(), run["source_commit"])
    for at, key in ((2, "job_manifest"), (3, "dependency_closure"), (4, "toolchain")):
        same(key, r[at].hex(), run[key].removeprefix("b3:"))
    same("result", r[6].decode(), run["result"]["status"])
    flat = fields(r[7])
    seen = {flat[n].decode(): flat[n + 1].hex() for n in range(0, len(flat), 2)}
    wanted = {name: digest.removeprefix("b3:") for name, digest in run["artifacts"]}
    wanted["superseded:forl.receipt.v1"] = b3(original)
    same("artifacts", seen, wanted)
    same("order of artifacts", list(seen), sorted(seen, key=str.encode))
    b = fields(r[8])
    had = j["job_budget"]
    same("the original's two budgets", had, run["job_budget"])
    same("cores", number(b[1]), had["cores"])
    same("mem_bytes", number(b[2]), round(had["mem_gb"] * 2**30))
    same("mem_bytes in the original", had.get("mem_bytes", number(b[2])), number(b[2]))
    same("wall_ns", number(b[3]), round(had["wall_min"] * 60e9))
    same("wall_ns in the original", had.get("wall_ns", number(b[3])), number(b[3]))
    same("work", number(b[4]), had.get("work", 0))
    same("poll_quota", number(b[5]), had.get("poll_quota", 0))
    same("priority", number(b[6]), had.get("priority", 0))
    same("attempts", number(b[7]), (had.get("retries") or {"max_attempts": 1})["max_attempts"])
    scratch = had.get("scratch") or {}
    same("build_ssd", number(b[8]), scratch.get("build_ssd_bytes", 0))
    same("big_scratch", number(b[9]), scratch.get("big_scratch_bytes", 0))
    # What the ledger says is lacking must be what the original lacks.
    lacks = {"determinism.class", "determinism.worker_invariance", "catalogue", "calendars", "battery_or_case"}
    for key, named in (("mem_bytes", "job_budget.mem_bytes"), ("wall_ns", "job_budget.wall_ns"), ("work", "job_budget.work"),
                       ("poll_quota", "job_budget.poll_quota"), ("priority", "job_budget.priority"), ("retries", "job_budget.retries")):
        if key not in had:
            lacks.add(named)
    for key, named in (("build_ssd_bytes", "job_budget.scratch.build_ssd"), ("big_scratch_bytes", "job_budget.scratch.big_scratch")):
        if key not in scratch:
            lacks.add(named)
    same("lacking", set(line["lacking"]), lacks)
    same("again the same bytes", b"".join(field(part) for part in f), raw)
    same("verified_by", j["verified_by"], "LocalSelfVerified")
    print("  original's own keys not in the receipt:", sorted(set(j) - {"schema", "lane", "gate_eligible", "target_triple", "rustc_version",
          "profile", "stack_lock", "catalogue", "calendars", "battery_or_case", "transcript_or_input_root", "determinism", "scope",
          "verified_by", "output", "fa_bundle", "run", "gate_runs", "job_budget"}))
print(len(lines), "lines,", bad, "differences")
