#!/usr/bin/env python3
"""Write BD-025's fixture workspaces and their expected verdicts (`cases.json`).

Each case is a small Cargo workspace under `tests/fixtures/bd_025/{planted,honest}/<case>/`:
- its members are real FORL crate names (`forl-src` and `forl-store`, layer S1, so production; `xtask`, layer T), so
  `xtask check-deps` reads the live `registries/crates.toml` and the live `deny.toml`. Every planted case therefore
  checks the committed ban list itself;
- the crates a member depends on are stand-ins under `stubs/`, excluded from the workspace, so they resolve as
  non-member packages exactly as a registry crate would. A stand-in carries the real crate's name (and, where it
  matters, its features), because every check matches on package names, versions, sources and features;
- each case has its own `deps_allowlist.toml` (often empty);
- the island case adds a separate workspace at `workers/search-worker/`, the path the registry gives that island.

`cases.json` lists, per case, the expected exit and the exact set of (rule, crate) findings; the public-API case also
names the file and line. A case's set must match exactly: a missing finding and an extra one both fail.

`xtask/tests/bd_025.rs` and `scripts/e2e/bd_025_check_deps.sh` both read it. Each copies a fixture to a fresh work
directory before checking, because `cargo metadata` writes a `Cargo.lock`; the committed tree is never modified.

The script only writes files under its own directory and never deletes anything. Rerunning it rewrites the same bytes.
Usage: python3 -I tests/fixtures/bd_025/make_fixtures.py
"""

import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
LIB = "//! BD-025 fixture crate.\n"
ALLOW_HEAD = "# BD-025 fixture allow-list.\n"


def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)


def toml_str(s):
    return json.dumps(s)


class Case:
    """One fixture workspace: members, stand-in crates, the allow-list and the expected verdict."""

    def __init__(self, name, kind, why):
        self.name, self.kind, self.why = name, kind, why
        self.members = {}  # name -> {"deps": [...], "dev": [...], "lib": str}
        self.stubs = {}  # dir -> {"name", "version", "features": [...], "deps": [...], "lib": str}
        self.allow = []  # TOML rows
        self.islands = {}  # dir -> Case (a nested workspace)
        self.exit = 0
        self.findings = []  # (rule, crate[, file, line])

    def stub(self, d, name=None, version="0.1.0", features=(), deps=(), lib=LIB):
        self.stubs[d] = {"name": name or d.split("/")[-1], "version": version, "features": list(features),
                         "deps": list(deps), "lib": lib}
        return self

    def member(self, name, deps=(), dev=(), lib=LIB):
        self.members[name] = {"deps": list(deps), "dev": list(dev), "lib": lib}
        return self

    def expect(self, exit_code, *findings):
        self.exit, self.findings = exit_code, list(findings)
        return self


def dep_spec(dep, from_dir, stubs):
    """A dependency line: `dep` is (stub dir, options) or a stub dir. Options: rename, features."""
    d, opts = (dep, {}) if isinstance(dep, str) else dep
    s = stubs[d]
    rel = os.path.relpath(os.path.join("stubs", d), from_dir)
    key = opts.get("rename", s["name"])
    parts = [f"path = {toml_str(rel)}"]
    if "rename" in opts:
        parts.insert(0, f"package = {toml_str(s['name'])}")
    if opts.get("features"):
        parts.append("features = " + json.dumps(opts["features"]))
    return f"{key} = {{ {', '.join(parts)} }}\n"


def manifest(name, version, deps, dev, features, from_dir, stubs, workspace=None):
    out = [f'[package]\nname = "{name}"\nversion = "{version}"\nedition = "2024"\npublish = false\n']
    if workspace is not None:
        out.append(workspace)
    if deps:
        out.append("\n[dependencies]\n" + "".join(dep_spec(d, from_dir, stubs) for d in deps))
    if dev:
        out.append("\n[dev-dependencies]\n" + "".join(dep_spec(d, from_dir, stubs) for d in dev))
    if features:
        out.append("\n[features]\n" + "".join(f"{f} = []\n" for f in features))
    return "".join(out)


def write_case(base, c):
    root = os.path.join(base, c.name)
    names = sorted(c.members)
    excl = ["stubs"] + sorted({d.split("/")[0] for d in c.islands})
    write(os.path.join(root, "Cargo.toml"),
          f"# BD-025 fixture {c.name}: {c.why}\n[workspace]\nresolver = \"3\"\n"
          f"members = {json.dumps(['crates/' + n for n in names])}\nexclude = {json.dumps(excl)}\n")
    for n in names:
        m = c.members[n]
        d = os.path.join("crates", n)
        write(os.path.join(root, d, "Cargo.toml"), manifest(n, "0.0.0", m["deps"], m["dev"], [], d, c.stubs))
        write(os.path.join(root, d, "src/lib.rs"), m["lib"])
    for d, s in sorted(c.stubs.items()):
        sd = os.path.join("stubs", d)
        write(os.path.join(root, sd, "Cargo.toml"),
              manifest(s["name"], s["version"], s["deps"], [], s["features"], sd, c.stubs))
        write(os.path.join(root, sd, "src/lib.rs"), s["lib"])
    write(os.path.join(root, "deps_allowlist.toml"), ALLOW_HEAD + "".join(c.allow))
    for d, isl in sorted(c.islands.items()):
        # An island is one package that is also its own workspace root, with its stand-ins beside it.
        (n, m), = isl.members.items()
        iroot = os.path.join(root, d)
        write(os.path.join(iroot, "Cargo.toml"),
              manifest(n, "0.0.0", m["deps"], m["dev"], [], ".", isl.stubs,
                       workspace='\n[workspace]\nexclude = ["stubs"]\n'))
        write(os.path.join(iroot, "src/lib.rs"), m["lib"])
        for sdir, s in sorted(isl.stubs.items()):
            sd = os.path.join("stubs", sdir)
            write(os.path.join(iroot, sd, "Cargo.toml"),
                  manifest(s["name"], s["version"], s["deps"], [], s["features"], sd, isl.stubs))
            write(os.path.join(iroot, sd, "src/lib.rs"), s["lib"])


def allow_row(name, pin, reason, ruling=None):
    row = f"\n[[allow]]\nname = {toml_str(name)}\npin = {toml_str(pin)}\nreason = {toml_str(reason)}\n"
    if ruling:
        row += f"ruling = {toml_str(ruling)}\n"
    return row


def time_row(krate, via, reason):
    return f"\n[[time_foundation]]\ncrate = {toml_str(krate)}\nvia = {toml_str(via)}\nreason = {toml_str(reason)}\n"


CLARABEL_ROW = allow_row("clarabel", "=0.11.1", "fixture: an OPEN-OWN-17 admission as the owner would record it",
                         "OPEN-OWN-17 (fixture)")

# Each banned crate is planted one level below a suite stand-in (fs-blake3), so the only finding is the ban itself and
# its inverted path shows the importer.
BANNED = [
    ("tokio", "L-5/tokio"), ("hyper", "L-5/hyper"), ("reqwest", "L-5/reqwest"), ("axum", "L-5/axum"),
    ("rusqlite", "L-5/rusqlite"), ("sqlx", "L-5/sqlx"), ("arrow", "L-5/arrow"), ("parquet", "L-5/parquet"),
    ("polars", "L-5/polars"), ("petgraph", "L-5/petgraph"), ("ort", "L-5/ort"), ("fastembed", "L-5/fastembed"),
    ("highs", "L-5/c-solver"), ("opcua", "INV-WAR-5/ot-write-client"),
    ("tokio-modbus", "INV-WAR-5/ot-write-client"),
]


def cases():
    out = []
    for crate, rule in BANNED:
        c = Case(f"{crate.replace('-', '_')}_planted", "planted", f"{crate} below a suite crate: fails {rule}")
        c.stub(crate).stub("fs-blake3", deps=[crate]).member("forl-src", deps=["fs-blake3"])
        out.append(c.expect(8, (rule, crate)))

    c = Case("banned_deep_planted", "planted", "tokio three levels down: fails L-5/tokio with the full inverted path")
    c.stub("tokio").stub("mid-b", deps=["tokio"]).stub("mid-a", deps=["mid-b"]).stub("fs-math", deps=["mid-a"])
    c.member("forl-src", deps=["fs-math"])
    out.append(c.expect(8, ("L-5/tokio", "tokio")))

    c = Case("renamed_tokio_planted", "planted", "`rt = { package = \"tokio\" }`: still fails by package name")
    c.stub("tokio").member("forl-src", deps=[("tokio", {"rename": "rt"})])
    out.append(c.expect(8, ("L-5/tokio", "tokio"), ("FE-17/unadmitted", "tokio")))

    c = Case("banned_dev_only_honest", "honest", "tokio only as a dev-dependency (and xtask's): reported, not production")
    c.stub("tokio").member("forl-src", dev=["tokio"]).member("xtask", dev=["tokio"])
    out.append(c.expect(0))

    c = Case("asupersync_sqlite_feature_planted", "planted", "asupersync with `sqlite` enabled")
    c.stub("asupersync", version="0.7.0", features=["sqlite"])
    c.member("forl-src", deps=[("asupersync", {"features": ["sqlite"]})])
    out.append(c.expect(8, ("L-5/asupersync-sqlite", "asupersync")))

    c = Case("clarabel_sdp_planted", "planted", "an admitted Clarabel with `sdp-blas` enabled")
    c.stub("clarabel", version="0.11.1", features=["sdp", "sdp-blas"])
    c.member("forl-src", deps=[("clarabel", {"features": ["sdp-blas"]})])
    c.allow.append(CLARABEL_ROW)
    out.append(c.expect(8, ("L-5/clarabel-sdp", "clarabel")))

    c = Case("fnx_runtime_asupersync_integration_planted", "planted",
             "fnx turns on fnx-runtime's `asupersync-integration` (FD-08 requires it off)")
    c.stub("fnx-runtime", features=["asupersync-integration"])
    c.stub("fnx", deps=[("fnx-runtime", {"features": ["asupersync-integration"]})])
    c.member("forl-src", deps=["fnx"])
    out.append(c.expect(8, ("FD-08/fnx-runtime-asupersync-integration", "fnx-runtime")))

    # chrono and time.
    c = Case("chrono_direct_planted", "planted", "chrono named directly by a production manifest")
    c.stub("chrono").member("forl-src", deps=["chrono"])
    out.append(c.expect(8, ("L-5/chrono-time-direct", "chrono"), ("FE-17/unadmitted", "chrono")))

    def via_foundation(name, kind, why, row, member_lib, foundation_lib=LIB):
        c = Case(name, kind, why)
        c.stub("chrono").stub("fs-evidence", deps=["chrono"], lib=foundation_lib)
        c.member("forl-src", deps=["fs-evidence"], lib=member_lib)
        if row:
            c.allow.append(time_row("chrono", "fs-evidence", "fixture: the foundation's own timestamps"))
        return c

    out.append(via_foundation("chrono_transitive_allowlisted_honest", "honest",
                              "chrono through fs-evidence, which has a [[time_foundation]] row", True, LIB).expect(0))
    out.append(via_foundation("chrono_transitive_unlisted_planted", "planted",
                              "the same path with no [[time_foundation]] row", False, LIB)
               .expect(8, ("L-5/chrono-time-transitive", "chrono")))
    reexport = LIB + "pub use chrono::DateTime as Timestamp;\n"
    out.append(via_foundation(
        "chrono_public_signature_via_foundation_planted", "planted",
        "the allow-listed path, and a public fn returning the foundation's re-export of chrono::DateTime", True,
        LIB + "\npub fn f() -> fs_evidence::Timestamp {\n    unimplemented!()\n}\n", reexport)
        .expect(8, ("L-5/chrono-time-public-api", "forl-src", "src/lib.rs", 3)))
    out.append(via_foundation(
        "chrono_private_use_same_graph_honest", "honest",
        "the identical graph, with the re-exported type used only privately", True,
        LIB + "\nfn f() -> fs_evidence::Timestamp {\n    unimplemented!()\n}\n\npub fn g() {\n    let _ = f;\n}\n",
        reexport).expect(0))

    # L-10.
    c = Case("two_asupersync_ids_planted", "planted", "asupersync 0.7.0 and 0.6.2 in one closure")
    c.stub("asupersync-0.7", name="asupersync", version="0.7.0").stub("asupersync-0.6", name="asupersync",
                                                                       version="0.6.2")
    c.member("forl-src", deps=["asupersync-0.7"]).member("forl-store", deps=["asupersync-0.6"])
    out.append(c.expect(8, ("L-10/asupersync", "asupersync")))

    c = Case("two_fnx_classes_ids_planted", "planted", "fnx-classes 0.2.0 and 0.3.0 in one closure")
    c.stub("fnx-classes-a", name="fnx-classes", version="0.2.0").stub("fnx-classes-b", name="fnx-classes",
                                                                       version="0.3.0")
    c.member("forl-src", deps=["fnx-classes-a"]).member("forl-store", deps=["fnx-classes-b"])
    out.append(c.expect(8, ("L-10/fnx-classes", "fnx-classes")))

    c = Case("two_fs_qty_revs_planted", "planted", "fs-qty from two FrankenSim checkouts (two revisions)")
    c.stub("fs-rev-a/crates/fs-qty", version="0.1.0").stub("fs-rev-b/crates/fs-qty", version="0.2.0")
    c.member("forl-src", deps=["fs-rev-a/crates/fs-qty"]).member("forl-store", deps=["fs-rev-b/crates/fs-qty"])
    out.append(c.expect(8, ("L-10/fs-qty", "fs-qty"), ("L-10/fs-revision", "fs-qty")))

    c = Case("fs_mixed_revs_planted", "planted", "fs-math and fs-qty from two different FrankenSim checkouts")
    c.stub("fs-rev-a/crates/fs-math").stub("fs-rev-b/crates/fs-qty")
    c.member("forl-src", deps=["fs-rev-a/crates/fs-math", "fs-rev-b/crates/fs-qty"])
    out.append(c.expect(8, ("L-10/fs-revision", "fs-math")))

    c = Case("fs_one_rev_honest", "honest", "fs-math and fs-qty from one FrankenSim checkout")
    c.stub("fs-rev-a/crates/fs-math").stub("fs-rev-a/crates/fs-qty")
    c.member("forl-src", deps=["fs-rev-a/crates/fs-math"]).member("forl-store", deps=["fs-rev-a/crates/fs-qty"])
    out.append(c.expect(0))

    c = Case("island_separate_closure_honest", "honest",
             "main on asupersync 0.7.0, the search-worker island on 0.6.2: separate closures")
    c.stub("asupersync", version="0.7.0").member("forl-src", deps=["asupersync"])
    isl = Case("island", "honest", "")
    isl.stub("asupersync", version="0.6.2").member("forl-search-worker", deps=["asupersync"])
    c.islands["workers/search-worker"] = isl
    out.append(c.expect(0))

    # FE-17.
    c = Case("open_own_17_allowlisted_pin_honest", "honest", "Clarabel admitted by a row citing OPEN-OWN-17, exact pin")
    c.stub("clarabel", version="0.11.1").member("forl-src", deps=["clarabel"])
    c.allow.append(CLARABEL_ROW)
    out.append(c.expect(0))

    c = Case("unadmitted_non_suite_planted", "planted", "a non-suite crate with no allow-list row")
    c.stub("nalgebra", version="0.33.0").member("forl-src", deps=["nalgebra"])
    out.append(c.expect(8, ("FE-17/unadmitted", "nalgebra")))

    c = Case("clarabel_unadmitted_planted", "planted", "Clarabel in production while OPEN-OWN-17 is open (no row)")
    c.stub("clarabel", version="0.11.1").member("forl-src", deps=["clarabel"])
    out.append(c.expect(8, ("FE-17/unadmitted", "clarabel")))

    c = Case("pin_mismatch_planted", "planted", "the row pins Clarabel =0.11.0; 0.11.1 resolves")
    c.stub("clarabel", version="0.11.1").member("forl-src", deps=["clarabel"])
    c.allow.append(CLARABEL_ROW.replace("=0.11.1", "=0.11.0"))
    out.append(c.expect(8, ("FE-17/pin-mismatch", "clarabel")))

    c = Case("empty_reason_planted", "planted", "an allow-list row with an empty reason")
    c.stub("clarabel", version="0.11.1").member("forl-src", deps=["clarabel"])
    c.allow.append(allow_row("clarabel", "=0.11.1", "", "OPEN-OWN-17 (fixture)"))
    out.append(c.expect(8, ("FE-17/empty-reason", "clarabel")))

    c = Case("scratch_clarabel_honest", "honest",
             "Clarabel as forl-src's dev-dependency and in xtask (layer T): non-production, reported apart")
    c.stub("clarabel", version="0.11.1").member("forl-src", dev=["clarabel"]).member("xtask", deps=["clarabel"])
    out.append(c.expect(0))

    # Refusals: the allow-list itself is the problem.
    c = Case("ambiguous_allowlist_planted", "planted",
             "the row `nalgebra` matches nalgebra 0.32.0 and 0.33.0 in one closure: exit 6")
    c.stub("nalgebra-a", name="nalgebra", version="0.32.0").stub("nalgebra-b", name="nalgebra", version="0.33.0")
    c.member("forl-src", deps=["nalgebra-a"]).member("forl-store", deps=["nalgebra-b"])
    c.allow.append(allow_row("nalgebra", "=0.33.0", "fixture: linear algebra"))
    out.append(c.expect(6))

    c = Case("allowlist_missing_reason_planted", "planted", "an allow-list row with no `reason` key: malformed, exit 2")
    c.stub("clarabel", version="0.11.1").member("forl-src", deps=["clarabel"])
    c.allow.append('\n[[allow]]\nname = "clarabel"\npin = "=0.11.1"\nruling = "OPEN-OWN-17 (fixture)"\n')
    out.append(c.expect(2))

    c = Case("honest_basic", "honest", "suite crates and one admitted non-suite crate, nothing banned")
    c.stub("asupersync", version="0.7.0").stub("fs-blake3").stub("smallvec", version="1.16.6")
    c.member("forl-src", deps=["asupersync", "fs-blake3"]).member("forl-store", deps=["smallvec", "fs-blake3"])
    c.allow.append(allow_row("smallvec", "=1.16.6", "fixture: inline small vectors"))
    out.append(c.expect(0))
    return out


def main():
    all_cases = cases()
    rows = []
    for c in all_cases:
        write_case(os.path.join(HERE, c.kind), c)
        fs = []
        for f in c.findings:
            row = {"rule": f[0], "crate": f[1]}
            if len(f) > 2:
                row["file"], row["line"] = f[2], f[3]
            fs.append(row)
        rows.append({"case": c.name, "kind": c.kind, "dir": f"{c.kind}/{c.name}", "why": c.why, "exit": c.exit,
                     "findings": fs})
    names = [r["case"] for r in rows]
    assert len(names) == len(set(names)), "duplicate case names"
    write(os.path.join(HERE, "cases.json"), json.dumps({"bead": "BD-025", "cases": rows}, indent=1) + "\n")
    print(f"{len(rows)} cases")


if __name__ == "__main__":
    main()
