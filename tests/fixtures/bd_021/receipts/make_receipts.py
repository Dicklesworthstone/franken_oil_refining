#!/usr/bin/env python3
"""Write the BD-021 receipt fixtures (`receipt_schema` in xtask/tests/bd_021.rs).

- honest.jsonl: one forl.receipt.v1 record that `xtask receipt validate` accepts.
- missing_lockfile_digest.jsonl: the same record without `lockfile_blake3` (planted; validation must fail).

The derived digests follow the rules in xtask/src/receipt.rs and are computed here with `b3sum`, so the Rust validator
is checked against an independent writer. The script refuses to overwrite an existing fixture.
"""
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))


def b3(data: bytes) -> str:
    out = subprocess.run(["b3sum", "--no-names"], input=data, capture_output=True, check=True).stdout
    return out.decode().strip()


RUSTC = (
    "rustc 1.93.0-nightly (0123456789 2026-08-30)\nbinary: rustc\ncommit-hash: 0123456789abcdef0123456789abcdef01234567\n"
    "commit-date: 2026-08-30\nhost: x86_64-unknown-linux-gnu\nrelease: 1.93.0-nightly\nLLVM version: 21.1.0\n"
)
LOCK = 'version = 4\n\n[[package]]\nname = "fixture"\nversion = "0.0.0"\n'


def field(key: str) -> str:
    for line in RUSTC.splitlines():
        if line.startswith(key + ": "):
            return line[len(key) + 2:].strip()
    raise KeyError(key)


def main() -> int:
    lock = b3(LOCK.encode())
    parts = {"Cargo.lock": lock}
    stack = b3(("forl.stack_lock.v1\n" + "".join(f"{k} {v}\n" for k, v in sorted(parts.items()))).encode())
    toolchain = b3(("forl.toolchain.v1\n" + "".join(f"{k}: {field(k)}\n" for k in
                                                     ["release", "commit-hash", "LLVM version"])).encode())
    outputs = {"e2e_log": b3(b"fixture e2e log"), "metadata": b3(b"fixture metadata")}
    output = b3(("forl.receipt.output.v1\n" + "".join(f"{k} {v}\n" for k, v in sorted(outputs.items()))).encode())
    budget = {"cores": 1, "mem_gb": 4.0, "wall_min": 30.0}
    host = {"label": "fixture", "scope": "native", "triple": "x86_64-unknown-linux-gnu"}
    rec = {
        "schema": "forl.receipt.v1", "log_profile": "receipt", "bead": "BD-021", "ts_utc": "2026-11-30T10:00:00Z",
        "lane": None, "gate_eligible": None, "target_triple": host["triple"], "rustc_version": RUSTC,
        "profile": "dev", "stack_lock": stack, "stack_lock_parts": parts, "catalogue": None, "calendars": None,
        "battery_or_case": None, "transcript_or_input_root": b3(b"fixture source tree"),
        "determinism": {"class": None, "host_scope": host, "worker_invariance": None}, "scope": None,
        "verified_by": "LocalSelfVerified", "output": output, "fa_bundle": None, "gate_runs": [],
        "run": {"source_commit": "0" * 40, "job_manifest": b3(b"fixture job manifest"),
                "dependency_closure": b3(b"fixture closure"), "toolchain": toolchain, "host": host,
                "result": {"status": "pass"}, "artifacts": [[k, v] for k, v in sorted(outputs.items())],
                "job_budget": budget},
        "tool_versions": {"rustc_vv": RUSTC, "cargo_v": "cargo 1.93.0-nightly (0123456 2026-08-29)"},
        "toolchain": {"channel": "nightly-2026-08-31", "digest": toolchain}, "lockfile_blake3": lock,
        "job_budget": budget,
        "inputs": {"Cargo.lock": lock, "Cargo.toml": b3(b"fixture Cargo.toml"),
                   "rust-toolchain.toml": b3(b"fixture rust-toolchain.toml")},
        "outputs": outputs, "notes": ["fixture written by tests/fixtures/bd_021/receipts/make_receipts.py"],
    }
    planted = dict(rec)
    del planted["lockfile_blake3"]
    planted["notes"] = ["planted: lockfile_blake3 removed; validation must fail"]
    for name, r in [("honest.jsonl", rec), ("missing_lockfile_digest.jsonl", planted)]:
        path = os.path.join(HERE, name)
        if os.path.exists(path):
            print(f"refusing to overwrite {name}", file=sys.stderr)
            return 2
        with open(path, "x") as fh:
            fh.write(json.dumps(r, sort_keys=True, separators=(",", ":"), ensure_ascii=False) + "\n")
        print(name, b3(open(path, "rb").read()))
    return 0


if __name__ == "__main__":
    sys.exit(main())
