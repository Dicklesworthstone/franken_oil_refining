"""The bytes and digests of three obligation records, worked out without forl-warrant (BD-158.3).

Usage: python3 -I tests/fixtures/bd_158_3/records.py > tests/fixtures/bd_158_3/records.tsv
Needs `b3sum`. Each row: the record's name, its bytes and the BLAKE3 of its tag and bytes, both in hexadecimal."""
import subprocess


def field(value):
    """A field is its length in base 128, lowest group first, and then its bytes."""
    if isinstance(value, str):
        value = value.encode()
    if isinstance(value, int):
        value = value.to_bytes(8, "little", signed=True)
    length, prefix = len(value), bytearray()
    while True:
        length, low = length >> 7, length & 127
        prefix.append(low | (128 if length else 0))
        if not length:
            return bytes(prefix) + value


def digest(record):
    bound = field("forl.warrant.obligation-record.v1") + record
    done = subprocess.run(["b3sum", "--no-names"], input=bound, capture_output=True, check=True)
    return done.stdout.decode().strip()


def record(*fields):
    return b"".join(map(field, fields))


due = record(
    "utc", "admitted", "DUE-2027-Q1", "obligation_due", "40 CFR 63.655(g)", "site", "SITE-000412",
    "role", "EnvManager", 1_785_542_399_000_000_000, "forl obligation show DUE-2027-Q1",
    "role", "ShiftSupervisor", 2, "DC-OPS", "DC-SCHED",
)
fallback = record(
    "sim", "admitted", "FB-1", "order_fallback_fired", "infeasible", "company", "",
    "seat", "blending", -1, "forl obligation show FB-1 \u2192 blend 7", "seat", "operations", 0,
)
answer = record(
    "utc", "acknowledged", "DUE-2027-Q1", bytes.fromhex(digest(due)), "role", "ShiftSupervisor", "deadline",
    1_785_542_400_000_000_000,
)
for name, one in [("due", due), ("fallback", fallback), ("answer", answer)]:
    print(name, one.hex(), digest(one), sep="\t")
