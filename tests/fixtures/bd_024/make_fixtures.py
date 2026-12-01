#!/usr/bin/env python3
"""Write BD-024's fixture workspaces and their expected verdicts (`cases.json`).

Two families, each a small Cargo workspace whose members carry real FORL crate names (§60.3), so the lints read the
live `registries/crates.toml` and `registries/milestones.toml`:

- `milestone/<case>/`: inputs to `xtask lint milestone`. A case may name edits to the live `milestones.toml` (applied
  at run time by the test, each `old` string occurring exactly once), so a planted manifest is always a small change
  to the committed one. `build` cases also run the WK0 isolated build (`--build`).
  Each expected finding is (rule, milestone, from, to, feature). A case's set must match exactly: a missing finding
  and an extra one both fail.
- `gate/<case>/`: inputs to `xtask lint all --gate G-WS-01`. The test copies the live `registries/crates.toml`,
  `registries/milestones.toml`, `deny.toml` and `registries/deps_allowlist.toml` into the work copy, so every case
  checks the committed registries. Exactly the `fail_rows` fail and exactly the `error_rows` report an input error;
  the honest case fails none.

Crates a member depends on that are not FORL crates (a banned `tokio`, two `asupersync` versions) are stand-ins under
`stubs/`, excluded from the workspace, so they resolve as non-member packages exactly as a registry crate would.

`xtask/tests/bd_024.rs` and `scripts/e2e/bd_024_milestone_closure.sh` read `cases.json`. Each copies a fixture to a
fresh work directory first, because cargo writes a `Cargo.lock` and a build directory; the committed tree is never
modified. The script only writes files under its own directory and never deletes anything. Rerunning it rewrites the
same bytes.
Usage: python3 -I tests/fixtures/bd_024/make_fixtures.py
"""

import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
LIB = "//! BD-024 fixture crate.\n#![forbid(unsafe_code)]\n"


def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)


def q(s):
    return json.dumps(s)


class Ws:
    """One fixture workspace."""

    def __init__(self):
        self.members = {}  # name -> dict(deps, dev, features, lib)
        self.stubs = {}  # dir -> dict(name, version)

    def member(self, name, deps=(), dev=(), features=None, lib=LIB):
        self.members[name] = {"deps": list(deps), "dev": list(dev), "features": features or {}, "lib": lib}
        return self

    def stub(self, d, name, version):
        self.stubs[d] = {"name": name, "version": version}
        return self

    def dep_line(self, dep, member_dir):
        """`dep` is a name or (name, opts); opts: optional, features, stub (a stub dir), rename."""
        name, opts = (dep, {}) if isinstance(dep, str) else dep
        if "stub" in opts:
            target = os.path.join("stubs", opts["stub"])
            pkg = self.stubs[opts["stub"]]["name"]
        else:
            target = os.path.join("crates", name)
            pkg = name
        rel = os.path.relpath(target, member_dir)
        key = opts.get("rename", name)
        parts = []
        if key != pkg:
            parts.append(f"package = {q(pkg)}")
        parts.append(f"path = {q(rel)}")
        if opts.get("optional"):
            parts.append("optional = true")
        if opts.get("features"):
            parts.append("features = " + json.dumps(opts["features"]))
        return f"{key} = {{ {', '.join(parts)} }}\n"

    def write(self, root, title):
        members = sorted(self.members)
        text = (f"# BD-024 fixture workspace: {title}.\n[workspace]\nresolver = \"3\"\nmembers = [\n"
                + "".join(f"    {q('crates/' + m)},\n" for m in members)
                + "]\nexclude = [\"stubs\"]\n\n[workspace.package]\nversion = \"0.0.0\"\nedition = \"2024\"\n"
                "publish = false\n")
        write(os.path.join(root, "Cargo.toml"), text)
        for m in members:
            spec = self.members[m]
            d = os.path.join("crates", m)
            t = (f"[package]\nname = {q(m)}\nversion.workspace = true\nedition.workspace = true\n"
                 "publish.workspace = true\n")
            if spec["features"]:
                t += "\n[features]\n" + "".join(f"{q(k)} = {json.dumps(v)}\n" for k, v in spec["features"].items())
            if spec["deps"]:
                t += "\n[dependencies]\n" + "".join(self.dep_line(x, d) for x in spec["deps"])
            if spec["dev"]:
                t += "\n[dev-dependencies]\n" + "".join(self.dep_line(x, d) for x in spec["dev"])
            write(os.path.join(root, d, "Cargo.toml"), t)
            write(os.path.join(root, d, "src", "lib.rs"), spec["lib"])
        for sd, s in sorted(self.stubs.items()):
            write(os.path.join(root, "stubs", sd, "Cargo.toml"),
                  f"[package]\nname = {q(s['name'])}\nversion = {q(s['version'])}\nedition = \"2024\"\n"
                  "publish = false\n")
            write(os.path.join(root, "stubs", sd, "src", "lib.rs"), "//! BD-024 stand-in crate.\n")


def wk0_stub():
    """The six WK0 crates with the live §60.3 edges among them."""
    return (Ws()
            .member("forl-types")
            .member("forl-registry", deps=["forl-types"])
            .member("forl-runtime", deps=["forl-types"])
            .member("forl-store", deps=["forl-types", "forl-registry", "forl-runtime"])
            .member("forl-src", deps=["forl-types", "forl-store"])
            .member("xtask"))


MILESTONE = {}
GATE = {}


def mcase(name, kind, why, ws, exit_code, findings, edits=(), build=False):
    MILESTONE[name] = {"kind": kind, "why": why, "exit": exit_code, "build": build,
                       "milestones_edits": [list(e) for e in edits],
                       "findings": sorted([list(f) for f in findings])}
    ws.write(os.path.join(HERE, "milestone", name), name)


def gcase(name, kind, why, ws, exit_code, fail_rows=(), error_rows=(), crates_toml="live", crates_toml_edits=()):
    # crates_toml: "live" copies registries/crates.toml, then applies crates_toml_edits ([old, new] pairs, each old
    # occurring exactly once); "directory" plants a directory in its place.
    GATE[name] = {"kind": kind, "why": why, "exit": exit_code, "fail_rows": sorted(fail_rows),
                  "error_rows": sorted(error_rows), "crates_toml": crates_toml,
                  "crates_toml_edits": [list(e) for e in crates_toml_edits]}
    ws.write(os.path.join(HERE, "gate", name), name)


CE, FE = "milestone/closure-edge", "milestone/feature-edge"

# ---- FE-02's first broken edge: matdb -> assay --------------------------------------------------------------------
mcase("matdb_assay_without_feature_planted", "planted",
      "forl-matdb (M0) depends on forl-assay (M1) unconditionally",
      Ws().member("forl-matdb", deps=["forl-assay"]).member("forl-assay"),
      8, [(CE, "M0", "forl-matdb", "forl-assay", "assay")])
mcase("matdb_assay_with_feature_honest", "honest",
      "the edge sits behind matdb's `assay` feature, enabled at M1",
      Ws().member("forl-matdb", deps=[("forl-assay", {"optional": True})],
                  features={"assay": ["dep:forl-assay"]}).member("forl-assay"),
      0, [])
mcase("matdb_assay_default_planted", "planted",
      "the edge sits behind `assay`, but matdb's default set turns `assay` on at M0",
      Ws().member("forl-matdb", deps=[("forl-assay", {"optional": True})],
                  features={"default": ["assay"], "assay": ["dep:forl-assay"]}).member("forl-assay"),
      8, [(FE, "M0", "forl-matdb", "forl-matdb", "assay"), (CE, "M0", "forl-matdb", "forl-assay", "assay")])

# ---- FE-02's other four: warrantd -> the M5 adapters ----------------------------------------------------------------
ADAPTERS = ["etrm-file", "nomination-file", "lims-req", "cmms-req"]
for a in ADAPTERS:
    to = f"forl-dispatch-{a}"
    mcase(f"warrantd_m5_adapter_planted_{a.replace('-', '_')}", "planted",
          f"forl-warrantd (M2) depends on {to} (M5) unconditionally",
          Ws().member("forl-warrantd", deps=[to]).member(to),
          8, [(CE, m, "forl-warrantd", to, a) for m in ["M2-PILOT", "M2-PUBLIC", "M3", "M4"]])
ws = Ws().member("forl-warrantd", deps=[(f"forl-dispatch-{a}", {"optional": True}) for a in ADAPTERS],
                 features={a: [f"dep:forl-dispatch-{a}"] for a in ADAPTERS})
for a in ADAPTERS:
    ws.member(f"forl-dispatch-{a}")
mcase("warrantd_m5_feature_honest", "honest", "each adapter edge sits behind its M5 feature", ws, 0, [])

# ---- vv-mN dev feature sets ------------------------------------------------------------------------------------------
VV = {"vv-m0": [], "vv-m1": []}
mcase("vv_m1_in_m0_planted", "planted", "forl-qty (M0) dev-depends on forl-vv with `vv-m1` (M1)",
      Ws().member("forl-qty", dev=[("forl-vv", {"features": ["vv-m1"]})]).member("forl-vv", features=VV),
      8, [(FE, "M0", "forl-qty", "forl-vv", "vv-m1")])
mcase("vv_m1_default_planted", "planted", "forl-vv's default set turns `vv-m1` on in the M0 closure",
      Ws().member("forl-vv", features={"default": ["vv-m1"], **VV}),
      8, [(FE, "M0", "forl-vv", "forl-vv", "vv-m1")])
mcase("vv_implied_m1_planted", "planted",
      "forl-qty requests forl-vv/all, and forl-vv's `all` turns on `vv-m1` (M1) in the M0 closure",
      Ws().member("forl-qty", dev=[("forl-vv", {"features": ["all"]})])
          .member("forl-vv", features={"all": ["vv-m1"], **VV}),
      8, [(FE, "M0", "forl-qty", "forl-vv", "vv-m1")])
mcase("vv_m0_honest", "honest", "forl-qty dev-depends on forl-vv with `vv-m0` only",
      Ws().member("forl-qty", dev=[("forl-vv", {"features": ["vv-m0"]})]).member("forl-vv", features=VV),
      0, [])

# ---- registry cross-check --------------------------------------------------------------------------------------------
mcase("registry_crosscheck_planted", "planted",
      "milestones.toml creates forl-qty at M1; crates.toml gives first phase M0",
      Ws().member("forl-qty"),
      8, [("milestone/crate-phase", "M1", "", "forl-qty", "")],
      edits=[('"forl-qty", "forl-wire"', '"forl-wire"'),
             ('"forl-assay", "forl-thermo-bridge"', '"forl-qty", "forl-assay", "forl-thermo-bridge"')])

# ---- the two M2 branches ---------------------------------------------------------------------------------------------
RCN = {"rcn0-parity": []}
mcase("m2_public_requests_pilot_feature_planted", "planted",
      "forl-whatif (both M2 branches) requests forl-recon/rcn0-parity, an M2-PILOT-only feature",
      Ws().member("forl-whatif", deps=[("forl-recon", {"features": ["rcn0-parity"]})])
          .member("forl-recon", features=RCN),
      8, [(FE, "M2-PUBLIC", "forl-whatif", "forl-recon", "rcn0-parity")])
mcase("m2_branches_honest", "honest",
      "forl-whatif depends on forl-recon without the pilot feature; rcn0-parity stays in M2-PILOT's closure",
      Ws().member("forl-whatif", deps=["forl-recon"]).member("forl-recon", features=RCN),
      0, [])
mcase("m2_public_manifest_planted", "planted",
      "milestones.toml also enables forl-recon/rcn0-parity at M2-PUBLIC",
      Ws().member("forl-recon", features=RCN),
      8, [("milestone/feature-phase", "M2-PILOT, M2-PUBLIC", "", "forl-recon", "rcn0-parity")],
      edits=[('"forl-unitops/oracle-only", "forl-vv/vv-m2",\n]',
              '"forl-unitops/oracle-only", "forl-vv/vv-m2", "forl-recon/rcn0-parity",\n]')])

# ---- the M5 coupling (X2 #26) ----------------------------------------------------------------------------------------
MKT = Ws().member("forl-world", features={"regional-market": [], "multi-site": []}) \
          .member("forl-market", features={"regional-market": []})
mcase("m5_market_regional_missing_planted", "planted",
      "M5 enables forl-world/regional-market without forl-market/regional-market",
      MKT, 8,
      [("milestone/feature-missing", "M5", "", "forl-market", "regional-market"),
       ("milestone/coupling", "M5", "", "forl-market", "regional-market"),
       ("milestone/coupling", "M6", "", "forl-market", "regional-market")],
      edits=[('"forl-world/regional-market", "forl-market/regional-market", ', '"forl-world/regional-market", ')])
mcase("m5_market_regional_honest", "honest", "M5 enables both regional-market features", MKT, 0, [])

# ---- WK0 isolated build ----------------------------------------------------------------------------------------------
mcase("wk0_isolated_build_stub_honest", "honest",
      "the six WK0 crates build alone; forl-qty (M0) is a member but is not compiled",
      wk0_stub().member("forl-qty", deps=["forl-types"]), 0, [], build=True)
mcase("wk0_edge_to_m0_planted", "planted",
      "forl-types (WK0) depends on forl-qty (M0): the WK0 build compiles an M0 crate",
      Ws().member("forl-types", deps=["forl-qty"]).member("forl-qty"),
      8, [(CE, "WK0", "forl-types", "forl-qty", ""), ("milestone/wk0-build-closure", "WK0", "", "forl-qty", "")],
      build=True)
mcase("member_unknown_planted", "planted", "a forl-* workspace member that no milestone creates",
      Ws().member("forl-types").member("forl-bogus"),
      8, [("milestone/member-unknown", "", "forl-bogus", "", "")])

# ---- G-WS-01 runs (`xtask lint all --gate G-WS-01`) -------------------------------------------------------------------
gcase("gate_honest_stub", "honest", "the six WK0 crates with their §60.3 edges", wk0_stub(), 0)
gcase("gate_l5_banned_crate_planted", "planted", "forl-src depends on a crate named tokio (L-5)",
      wk0_stub().stub("tokio", "tokio", "1.0.0")
      .member("forl-src", deps=["forl-types", "forl-store", ("tokio", {"stub": "tokio"})]),
      8, fail_rows=["L-5"])
gcase("gate_l10_two_asupersync_planted", "planted", "forl-runtime resolves two asupersync package ids (L-10)",
      wk0_stub().stub("asupersync-a", "asupersync", "0.1.0").stub("asupersync-b", "asupersync", "0.2.0")
      .member("forl-runtime", deps=["forl-types", ("asupersync", {"stub": "asupersync-a"}),
                                    ("asupersync2", {"stub": "asupersync-b", "rename": "asupersync2"})]),
      8, fail_rows=["L-10"])
gcase("gate_l2_s0_fs_call_planted", "planted", "forl-types (S0) calls std::fs (L-2)",
      wk0_stub().member("forl-types", lib=LIB + "\npub fn read() -> std::io::Result<Vec<u8>> {\n"
                                              "    std::fs::read(\"x\")\n}\n"),
      8, fail_rows=["L-2"])
gcase("gate_edge_not_in_table_planted", "planted", "forl-runtime -> forl-registry, an edge §60.3 does not list (L-1)",
      wk0_stub().member("forl-runtime", deps=["forl-types", "forl-registry"]),
      8, fail_rows=["L-1"])
gcase("gate_l11_no_forbid_planted", "planted", "forl-src's crate root lacks #![forbid(unsafe_code)] (L-11)",
      wk0_stub().member("forl-src", deps=["forl-types", "forl-store"], lib="//! BD-024 fixture crate.\n"),
      8, fail_rows=["L-11 unsafe"])
gcase("gate_m0_m1_edge_planted", "planted",
      "forl-matdb (M0) -> forl-assay (M1) without a named feature (L-1 late edge; milestone closure)",
      wk0_stub().member("forl-matdb", deps=["forl-types", "forl-assay"]).member("forl-assay", deps=["forl-types"]),
      8, fail_rows=["L-1", "milestone"])
gcase("gate_k_to_e_edge_planted", "planted", "forl-balance (layer K) -> forl-clock (layer E): BD-023's K->E edge (L-1)",
      wk0_stub().member("forl-balance", deps=["forl-clock"]).member("forl-clock"),
      8, fail_rows=["L-1"])
RULEBOOK_ROW = ('kloc_m6 = "8-12"\ndeps = ["forl-types", "forl-qty", "forl-claim"]\n'
                'same_layer = [{ to = "forl-claim", declared = "K1->K0" }]\n')
gcase("gate_same_layer_cycle_planted", "planted",
      "the registry declares forl-rulebook -> forl-contract (K1->K1) beside forl-contract -> forl-rulebook: BD-023's "
      "same-layer cycle (L-1)",
      wk0_stub(), 8, fail_rows=["L-1"],
      crates_toml_edits=[(RULEBOOK_ROW,
                          'kloc_m6 = "8-12"\ndeps = ["forl-types", "forl-qty", "forl-claim", "forl-contract"]\n'
                          'same_layer = [{ to = "forl-claim", declared = "K1->K0" }, '
                          '{ to = "forl-contract", declared = "K1->K1" }]\n')])
gcase("gate_unreadable_crates_toml", "planted", "registries/crates.toml is a directory: unreadable input",
      wk0_stub(), 5, error_rows=["L-1", "L-2", "L-4", "L-5", "L-10", "milestone"], crates_toml="directory")

write(os.path.join(HERE, "cases.json"),
      json.dumps({"bead": "BD-024", "milestone": MILESTONE, "gate": GATE}, indent=1, sort_keys=True) + "\n")
print(f"{len(MILESTONE)} milestone cases, {len(GATE)} gate cases")
