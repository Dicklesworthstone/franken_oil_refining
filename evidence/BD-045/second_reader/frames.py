"""The 26 golden frames of BD-045 written a second time, from CONTRACT.md's rules and the sample values, without forl-wire.

What the contract does not spell (the frames of forl-types inside a determinism claim, a lane, a host) is taken apart and printed instead.
Usage: frames.py GOLDENS.tsv
"""
import pathlib
import subprocess
import sys


def b3(data):
    done = subprocess.run(["b3sum", "--no-names", "--raw"], input=data, capture_output=True, check=True)
    return done.stdout


def field(data):
    size, out = len(data), b""
    while True:
        byte = size & 127
        size >>= 7
        out += bytes([byte | (128 if size else 0)])
        if not size:
            return out + data


def frame(*parts):
    return b"".join(field(part) for part in parts)


def of(tag, data):
    return b3(field(tag.encode()) + data)


def d(label):
    return of("forl.wire.test.v1", label.encode())


def none(name):
    return of("forl.wire.declared-none.v1", name.encode())


def u(value, width):
    return value.to_bytes(width, "little")


def text(value):
    """An absent text is the byte 0; a present one is the byte 1 and a field with the text."""
    return [b"\0"] if value is None else [b"\x01", value.encode()]


commit = b"508bd303f53031d2f56257f38aefec0b2c59b7b0"
budget = frame(b"forl.wire.job-budget.v1", u(2, 2), u(512 << 20, 8), u(600 * 10**9, 8), u(10_000, 8), u(500, 4), u(128, 1), u(3, 4),
               u(1 << 20, 8), u(4 << 20, 8))
inputs = {"feed": d("feed"), "unit card": d("card")}


def named(table):
    return frame(*[part for key in sorted(table, key=str.encode) for part in (key.encode(), table[key])])


def request(inputs):
    return frame(b"forl.wire.work-request.v1", u(7, 8), d("lock"), d("catalogue"), budget, b"fcc_l1_step", d("body"), named(inputs))


HOST = b"forl.host-scope.v1"
CROSS, ISA, ONE = (frame(HOST, bytes([n])) for n in (2, 1, 0))
LANE = b"?"


def run(result):
    return frame(b"forl.runner-neutral-run.v1", commit, d("manifest"), d("closure"), d("nightly-2026-08-31"), ISA, result,
                 named({"bd_045.log": d("log"), "goldens": d("goldens")}), budget)


OUT = of("forl.wire.test-output.v1", b"42 barrels")


def receipt(claim, lane=b"", eligible=(), scope=b"", by=(b"\x01",), output=OUT, bundle=b"", result=b"pass", gates=()):
    return frame(b"forl.receipt.v1", lane, frame(*eligible), b"x86_64-unknown-linux-gnu", b"rustc 1.100.0-nightly (2026-08-30)", b"test",
                 d("lock"), d("catalogue"), none("calendars"), d("case"), d("inputs"), claim, scope, *by, output, bundle, run(result),
                 frame(*gates))


def eligibility(kind, lane):
    return frame(b"forl.wire.eligibility.v1", kind, lane, b"internal", b"known_answer")


def gate(arm, finished):
    return frame(b"forl.wire.gate-run-ref.v1", b"G-SUB-REPLAY", d("predicate"), *text(arm), d("scope"), d("configuration"),
                 frame(*sorted([d("receipt-1"), d("receipt-2")])), u(1_766_000_000 * 10**9, 8), finished, commit)


def fields(data):
    out, at = [], 0
    while at < len(data):
        size = shift = 0
        while True:
            byte = data[at]
            at += 1
            size |= (byte & 127) << shift
            shift += 7
            if byte < 128:
                break
        out.append(data[at:at + size])
        at += size
    return out


table = [line.split("\t") for line in pathlib.Path(sys.argv[1]).read_text().splitlines()]
bytes_of = {name: bytes.fromhex(data) for name, _, _, data in table}
SUM, CHK, QUA = b"forl.wire.outcome-summary.v1", b"forl.wire.checked-receipt.v1", b"forl.wire.qualified-outcome.v1"
schemas = {name.split("/")[0]: schema for name, schema, _, _ in table}
print("schemas:", schemas)

# Taken apart, because their inner frames belong to forl-types.
claim = fields(bytes_of["receipt"])[11]
print("claim:", [part[:60] for part in fields(claim)])
for part in fields(claim)[1:]:
    try:
        print("   ", fields(part))
    except Exception as error:
        print("   ", part, error)
lane = fields(bytes_of["eligibility"])[2]
print("lane:", lane, "the receipt's:", fields(bytes_of["receipt/everything"])[1])
print("run's host:", fields(fields(bytes_of["receipt"])[16])[5], "claim's:", CROSS in claim)

end = u(1_766_000_060 * 10**9, 8)
eligible = sorted([eligibility(b"known_answer", lane), eligibility(b"conservation", lane)])
gates = sorted([gate("M1", end), gate(None, b"")])
mine = {
    "job-budget": budget,
    "work-request": request(inputs),
    "work-request/no-inputs": request({}),
    "eligibility": eligibility(b"known_answer", lane),
    "gate-run-ref": gate("M1", end),
    "gate-run-ref/under-way": gate(None, b""),
    "runner-neutral-run": run(b"pass"),
    "receipt": receipt(claim),
    "receipt/scope": receipt(claim, scope=d("scope manifest")),
    "receipt/fa-bundle": receipt(claim, bundle=d("bundle"), by=(b"\x02",)),
    "receipt/everything": receipt(claim, lane=lane, eligible=eligible, scope=d("scope manifest"), by=(b"\x00", b"rch-1", commit),
                                  bundle=d("bundle"), gates=gates),
}
summaries = {
    "completed": frame(schemas["outcome-summary"].encode(), b"Completed", OUT),
    "cancelled": frame(schemas["outcome-summary"].encode(), b"Cancelled", b""),
    "checkpoint": frame(schemas["outcome-summary"].encode(), b"Cancelled", d("checkpoint")),
    "refused": frame(schemas["outcome-summary"].encode(), b"Refused", u(903, 2), b"\0"),
    "indeterminate": frame(schemas["outcome-summary"].encode(), b"Indeterminate", b"query_commit_anchor"),
}
for name, summary in summaries.items():
    mine[f"outcome-summary/{name}"] = summary
request_id = of(schemas["work-request"], request(inputs))
for name in ("completed", "cancelled", "refused", "indeterminate"):
    done = receipt(claim) if name == "completed" else receipt(claim, output=none("output"), result=b"fail")
    mine[f"checked-receipt/{name}"] = frame(schemas["checked-receipt"].encode(), request_id, u(7, 8), summaries[name], done)
detail = b"the work budget is used up"
Q = schemas["qualified-outcome"].encode()
mine["qualified-outcome/completed"] = frame(Q, summaries["completed"], mine["checked-receipt/completed"])
for name in ("cancelled", "checkpoint", "indeterminate"):
    mine[f"qualified-outcome/{name}"] = frame(Q, summaries[name])
mine["qualified-outcome/refused"] = frame(Q, summaries["refused"], detail)
of_505 = frame(schemas["outcome-summary"].encode(), b"Refused", u(505, 2), b"\x01", b"derived_id_mismatch")
mine["qualified-outcome/refused-subcase"] = frame(Q, of_505, detail)

equal = 0
for name, schema, digest, _ in table:
    theirs = bytes_of[name]
    if of(schema, theirs).hex() != digest:
        print("DIGEST", name)
    if mine.get(name) == theirs:
        equal += 1
        continue
    print("OTHER BYTES", name)
    a, b = fields(theirs), fields(mine.get(name, b""))
    print("   fields", len(a), len(b))
    for n, (x, y) in enumerate(zip(a, b)):
        if x != y:
            print("   ", n, x[:90], "|", y[:90])
            break
print(f"{equal} of {len(table)} frames equal")
