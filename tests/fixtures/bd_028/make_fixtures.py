#!/usr/bin/env python3
"""Generate the BD-028 fixtures: cargo test logs, honest leaf manifests and planted manifests.

The verdicts here are computed by this script from the BD-028 rules, independently of xtask/src/fsleaf.rs. The Rust
tests (xtask/tests/bd_028.rs) require the Rust verifier to accept every honest manifest and to refuse every planted
one with the key and exit named in cases.json, so the two implementations check each other.

Run from the repository root:  python3 tests/fixtures/bd_028/make_fixtures.py
The output is deterministic; re-running rewrites the same bytes.
"""
import copy
import hashlib
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
CHANNEL = "nightly-2026-08-31"
ARMS = [
    ("core_hash_leaf", ["fs-blake3"]),
    ("direct", ["fs-blake3", "fs-math", "fs-ivl"]),
    ("transitive_core", ["fs-qty", "fs-evidence", "fs-matdb", "fs-thermochem"]),
    ("runtime_pin", ["fs-eproc"]),
    ("dev_pins", ["fs-casebook", "fs-detaudit", "fs-mms", "fs-vvreg", "fs-voi"]),
]
CRATES = sorted({c for _, cs in ARMS for c in cs})
# Synthetic 40-hex revisions: these fixtures exercise the verifier, they name no real FrankenSim commit.
REV_A = "f2cc89fb85" + "0" * 30
REV_B = "b" * 40
FORL = "c" * 40
CONSTELLATION = {"asupersync": "1" * 40, "frankensqlite": "2" * 40}


def h64(text):
    """A stand-in 64-hex digest (SHA-256): the verifier checks the shape and equality of these, not their preimage."""
    return hashlib.sha256(text.encode()).hexdigest()


def budget(cores=4, mem_gb=14.0, wall_min=110.0, scratch_gb=40.0):
    gib = 1024 ** 3
    return {
        "cores": cores, "mem_gb": mem_gb, "wall_min": wall_min,
        "mem_bytes": round(mem_gb * gib), "wall_ns": round(wall_min * 60e9),
        "work": len(CRATES), "poll_quota": 0, "priority": 0,
        "retries": {"max_attempts": 1},
        "scratch": {"build_ssd_bytes": round(scratch_gb * gib), "big_scratch_bytes": 0},
    }


def row(crate, triple, rev=REV_A, exit_code=0, passed=7, failed=0, ignored=1, binaries=3, vectors=None):
    if vectors is None:
        vectors = 2 if crate == "fs-blake3" else 0
    return {
        "schema": "forl.fsleaf.run.v1", "bead": "BD-028", "crate": crate, "fs_commit": rev, "triple": triple,
        "command": f"cargo +{CHANNEL} test -p {crate} --locked", "exit": exit_code,
        "passed": passed, "failed": failed, "ignored": ignored, "test_binaries": binaries,
        "vector_tests_passed": vectors, "duration_s": 30,
        "log_blake3": h64(f"log {crate} {triple} {rev} {exit_code}"),
        "rustc_vv_blake3": h64(f"rustc {triple}"), "fs_lock_blake3": h64(f"lock {rev}"),
    }


def passes(r):
    return r.get("exit") == 0 and r.get("failed") == 0 and (r.get("test_binaries") or 0) >= 1


def verdicts(rows):
    """The BD-028 rules, restated: arm verdicts and the failing list (crates sorted; arms in plan order)."""
    by = {r["crate"]: r for r in rows}
    v = {a: "pass" for a, _ in ARMS}
    failing = []
    for c in CRATES:
        r = by.get(c)
        crate_ok = r is not None and passes(r)
        leaf_ok = c != "fs-blake3" or (crate_ok and r.get("vector_tests_passed", 0) >= 1)
        if crate_ok and leaf_ok:
            continue
        arms = [a for a, cs in ARMS if c in cs and (not crate_ok or a == "core_hash_leaf")]
        for a in arms:
            v[a] = "fail"
        failing.append({"crate": c, "arms": arms,
                        "exit": None if r is None else r["exit"], "failed": None if r is None else r["failed"]})
    return v, failing


def manifest(triple, rows, label="A", rev=REV_A, prefix="f2cc89fb85", reason="the plan's FD-06 pin, resolved"):
    v, failing = verdicts(rows)
    return {
        "schema": "forl.fsleaf.manifest.v1", "bead": "BD-028", "channel": CHANNEL,
        "candidate": {"label": label, "fs_commit": rev, "pin_prefix": prefix, "reason": reason},
        "checkout": {"commit": rev, "tree_clean": True, "sources_readonly": True},
        "constellation": {lib: {"pinned": head, "checkout": {"commit": head, "tree_clean": True,
                                                             "sources_readonly": True}}
                          for lib, head in CONSTELLATION.items()},
        "host": {"triple": triple, "scope": "native", "label": f"fixture-{triple.split('-')[0]}"},
        "forl_commit": FORL, "job_budget": budget(), "scratch_used_bytes": 9 * 1024 ** 3,
        "arms": {a: cs for a, cs in ARMS},
        "rows": sorted(rows, key=lambda r: (r["crate"], json.dumps(r, sort_keys=True))),
        "arm_verdicts": v, "verdict": "pass" if all(x == "pass" for x in v.values()) else "fail",
        "failing": failing,
    }


ARM64 = "aarch64-unknown-linux-gnu"
X86 = "x86_64-unknown-linux-gnu"


def all_rows(triple, rev=REV_A):
    return [row(c, triple, rev) for c in CRATES]


def write(rel, obj):
    path = os.path.join(HERE, rel)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        f.write(json.dumps(obj, sort_keys=True, separators=(",", ":")) + "\n")


def write_text(rel, text):
    path = os.path.join(HERE, rel)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        f.write(text)


def logs():
    unit = ("running 3 tests\n"
            "test tests::derive_key_domain_matches_official_vectors ... ok\n"
            "test tests::empty_input ... ok\n"
            "test tests::slow_stream ... ignored\n\n"
            "test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.01s\n\n")
    integ = ("     Running tests/identity.rs (target/debug/deps/identity-0123456789abcdef)\n\n"
             "running 2 tests\n"
             "test official_and_independent_blake3_vectors_remain_foundational ... ok\n"
             "test promotion_is_monotone ... ok\n\n"
             "test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.20s\n\n")
    doc = ("   Doc-tests fs_blake3\n\nrunning 1 test\n"
           "test crates/fs-blake3/src/lib.rs - hash (line 12) ... ok\n\n"
           "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.30s\n")
    write_text("logs/pass_blake3.log",
               "   Compiling fs-blake3 v0.1.0 (crates/fs-blake3)\n    Finished `test` profile [unoptimized + "
               "debuginfo] target(s) in 41.20s\n     Running unittests src/lib.rs (target/debug/deps/fs_blake3-"
               "fedcba9876543210)\n\n" + unit + integ + doc)
    write_text("logs/fail_thermochem.log",
               "     Running unittests src/lib.rs (target/debug/deps/fs_thermochem-0011223344556677)\n\n"
               "running 5 tests\ntest flash::rachford_rice ... ok\ntest flash::gdem_tpd ... FAILED\n"
               "test flash::newton ... ok\ntest flash::stability ... ok\ntest flash::k_values ... ok\n\n"
               "failures:\n    flash::gdem_tpd\n\n"
               "test result: FAILED. 4 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.10s\n\n"
               "error: test failed, to rerun pass `-p fs-thermochem --lib`\n")
    write_text("logs/compile_error.log",
               "   Compiling fs-qty v0.1.0 (crates/fs-qty)\nerror[E0658]: use of unstable library feature\n"
               "error: could not compile `fs-qty` (lib) due to 1 previous error\n")
    write_text("logs/cargo_check.log",
               "    Checking fs-qty v0.1.0 (crates/fs-qty)\n    Finished `dev` profile [unoptimized + debuginfo] "
               "target(s) in 3.02s\n")
    write_text("logs/absent_crate.log",
               "error: package ID specification `fs-voi` did not match any packages\n")


def main():
    logs()
    honest = {
        "pass-A-aarch64": manifest(ARM64, all_rows(ARM64)),
        "pass-A-x86_64": manifest(X86, all_rows(X86)),
        "pass-B-aarch64": manifest(ARM64, all_rows(ARM64, REV_B), label="B", rev=REV_B, prefix=None,
                                   reason="FrankenSim HEAD at execution"),
        "pass-B-x86_64": manifest(X86, all_rows(X86, REV_B), label="B", rev=REV_B, prefix=None,
                                  reason="FrankenSim HEAD at execution"),
    }
    fail_rows = all_rows(X86)
    fail_rows = [row("fs-thermochem", X86, exit_code=101, passed=4, failed=1, ignored=0, binaries=1)
                 if r["crate"] == "fs-thermochem" else r for r in fail_rows]
    honest["fail-A-x86_64-thermochem"] = manifest(X86, fail_rows)
    absent = [r for r in all_rows(ARM64) if r["crate"] != "fs-voi"]
    absent.append(row("fs-voi", ARM64, exit_code=101, passed=0, failed=0, ignored=0, binaries=0))
    honest["fail-A-aarch64-voi-absent"] = manifest(ARM64, absent)
    leaf = [row("fs-blake3", ARM64, vectors=0) if r["crate"] == "fs-blake3" else r for r in all_rows(ARM64)]
    honest["fail-A-aarch64-no-vectors"] = manifest(ARM64, leaf)
    for name, m in honest.items():
        write(f"honest/{name}.json", m)

    base = honest["pass-A-x86_64"]
    cases = []

    def plant(name, key, exit_code, mutate):
        m = copy.deepcopy(base)
        mutate(m)
        write(f"planted/{name}.json", m)
        cases.append({"name": name, "key": key, "exit": exit_code})

    def set_rev(m, rev):
        m["candidate"]["fs_commit"] = rev
        m["checkout"]["commit"] = rev
        for r in m["rows"]:
            r["fs_commit"] = rev

    def row_of(m, crate):
        return next(r for r in m["rows"] if r["crate"] == crate)

    plant("rev-10-hex", "revision_not_40_hex", 8, lambda m: set_rev(m, REV_A[:10]))
    plant("missing-fs-voi", "crate_missing", 8, lambda m: m.update(rows=[r for r in m["rows"] if r["crate"] != "fs-voi"]))
    plant("pass-with-nonzero-exit", "verdict_mismatch", 8, lambda m: row_of(m, "fs-matdb").update(exit=101))
    plant("pass-with-failed-test", "verdict_mismatch", 8, lambda m: row_of(m, "fs-mms").update(failed=1))

    def from_check(m):
        for r in m["rows"]:
            r["command"] = f"cargo +{CHANNEL} check -p {r['crate']}"
            for k in ("passed", "failed", "ignored", "test_binaries", "vector_tests_passed"):
                del r[k]
    plant("pass-from-cargo-check", "not_a_test_run", 8, from_check)
    plant("arms-merged", "arms_not_split", 8, lambda m: m.update(arms={"all": CRATES}))
    plant("no-core-hash-leaf-arm", "core_hash_leaf_missing", 8,
          lambda m: m["arms"].pop("core_hash_leaf"))
    plant("hash-leaf-fail-overall-pass", "verdict_mismatch", 8,
          lambda m: row_of(m, "fs-blake3").update(vector_tests_passed=0))
    plant("tree-dirty", "tree_dirty", 8, lambda m: m["checkout"].update(tree_clean=False))
    plant("sources-writable", "sources_writable", 8, lambda m: m["checkout"].update(sources_readonly=False))
    plant("sibling-writable", "sources_writable", 8,
          lambda m: m["constellation"]["asupersync"]["checkout"].update(sources_readonly=False))
    plant("sibling-off-pin", "revision_mismatch", 8,
          lambda m: m["constellation"]["frankensqlite"]["checkout"].update(commit="3" * 40))
    plant("budget-no-wall", "job_budget_undeclared", 2,
          lambda m: [m["job_budget"].pop(k) for k in ("wall_min", "wall_ns")])
    plant("budget-no-cores", "job_budget_undeclared", 2, lambda m: m["job_budget"].pop("cores"))
    plant("budget-no-memory", "job_budget_undeclared", 2,
          lambda m: [m["job_budget"].pop(k) for k in ("mem_gb", "mem_bytes")])
    plant("budget-partial-decl", "job_budget_undeclared", 2, lambda m: m["job_budget"].pop("poll_quota"))
    plant("budget-retries", "retries_declared", 8, lambda m: m["job_budget"].update(retries={"max_attempts": 2}))
    plant("prefix-mismatch", "revision_prefix_mismatch", 8, lambda m: set_rev(m, "e" * 40))
    plant("row-other-revision", "row_inconsistent", 8, lambda m: row_of(m, "fs-ivl").update(fs_commit=REV_B))
    plant("flaky-retry", "not_reproducible", 8,
          lambda m: m["rows"].append(row("fs-mms", X86, exit_code=101, passed=6, failed=1, binaries=3)))
    plant("substitute-crate", "crate_extra", 8,
          lambda m: m["rows"].append(row("fs-obs", X86)))
    plant("scratch-over-quota", "scratch_quota_exceeded", 8,
          lambda m: m.update(scratch_used_bytes=m["job_budget"]["scratch"]["build_ssd_bytes"] + 1))
    plant("host-emulated", "host_not_native", 8, lambda m: m["host"].update(scope="emulated"))
    plant("two-lockfiles", "row_inconsistent", 8, lambda m: row_of(m, "fs-qty").update(fs_lock_blake3=h64("other")))
    plant("wrong-channel", "channel_mismatch", 8, lambda m: m.update(channel="nightly-2026-07-06"))
    write("planted/cases.json", cases)
    print(f"bd_028 fixtures: {len(honest)} honest manifests, {len(cases)} planted, 5 logs")


if __name__ == "__main__":
    main()
