#!/usr/bin/env python3
"""Write BD-023's fixture workspaces and their expected verdicts (`cases.json`).

Each case is a small Cargo workspace under `tests/fixtures/bd_023/{planted,honest}/<case>/`:
- its crates are real FORL crate names, so the lint reads the real `registries/crates.toml`, unless the case carries a
  local `crates.toml`;
- upstream stand-ins (`asupersync`, `fs-qty`) live under `stubs/`, excluded from the workspace, so they resolve as
  non-member packages exactly as a registry crate would.

`cases.json` lists, per case:
- the expected exit;
- the findings that must appear, as (lint, subcase, crate, edge or file).

`xtask/tests/bd_023.rs` and `scripts/e2e/bd_023_lint_deps.sh` both read it. Each copies a fixture to a fresh work
directory before linting, because `cargo metadata` writes a `Cargo.lock`; the committed tree is never modified.

The script only writes files under its own directory and never deletes anything. Rerunning it rewrites the same bytes.
Usage: python3 -I tests/fixtures/bd_023/make_fixtures.py
"""

import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))

LIB = "//! BD-023 fixture crate.\n#![forbid(unsafe_code)]\n"


def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)


def dep_line(name, spec):
    return f'{name} = {{ {spec} }}\n'


def crate_manifest(name, c):
    out = [f'[package]\nname = "{name}"\nversion = "0.0.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "src/lib.rs"\n']
    sections = {"dependencies": [], "build-dependencies": [], "dev-dependencies": []}
    for kind, key in (("deps", "dependencies"), ("build", "build-dependencies"), ("dev", "dev-dependencies")):
        for d in c.get(kind, []):
            path = f"../../stubs/{d}" if d in STUBS else f"../{d}"
            opt = ", optional = true" if d in c.get("optional", {}) and kind == "deps" else ""
            asked = f", features = {json.dumps(c['asks'][d])}" if d in c.get("asks", {}) else ""
            sections[key].append(dep_line(d, f'path = "{path}"{opt}{asked}'))
    for key, lines in sections.items():
        if lines:
            out.append(f"\n[{key}]\n" + "".join(lines))
    feats = dict(c.get("features", {}))
    for d, f in c.get("optional", {}).items():
        feats.setdefault(f, []).append(f"dep:{d}")
    if feats:
        out.append("\n[features]\n" + "".join(f'{k} = {json.dumps(v)}\n' for k, v in sorted(feats.items())))
    return "".join(out)


STUBS = {"asupersync": "0.7.0", "fs-qty": "0.0.0"}

# Minimal local registry for the cycle case: the real registry is acyclic, so the planted cycle needs its own rows.
LOCAL_HEAD = """schema = "forl.crates.v1"
plan_sections = "§60.2"
upstream = []
[phases]
order = ["WK0", "M0", "M1", "M2", "M3", "M4", "M5", "M6"]
branches = { "M2-PILOT" = "M2", "M2-PUBLIC" = "M2" }
[layers]
S0 = ["S0"]
S1 = ["S0", "S1"]
K = ["S0", "K"]
E = ["S0", "S1", "K", "E"]
V = ["S0", "S1", "K", "E", "V"]
U = ["S0", "S1", "K", "E", "V", "U"]
T = ["S0", "S1", "K", "E", "V", "U", "T"]
[tiers]
order = ["K0", "K1", "K2", "K3", "K4"]
[formats]
digest_type = "Digest32"
digest_home = "forl-types"
codec_home = "forl-types"
codec_trait_patterns = ["Canonical*", "*Codec"]
receipt_schema_home = "forl-wire"
[policy]
[dev_rules]
planner_root = "forl-types"
rule = []
[[crate]]
name = "forl-types"
layer = "S0"
codename = "Planted"
first = "WK0"
kloc_m6 = "1-2"
deps = []
"""

CYCLE_REGISTRY = LOCAL_HEAD + """[[crate]]
name = "forl-ka"
layer = "K"
tier = "K1"
codename = "Planted"
first = "M0"
kloc_m6 = "1-2"
deps = ["forl-kb"]
same_layer = [{ to = "forl-kb", declared = "K1->K1" }]
[[crate]]
name = "forl-kb"
layer = "K"
tier = "K1"
codename = "Planted"
first = "M0"
kloc_m6 = "1-2"
deps = ["forl-ka"]
same_layer = [{ to = "forl-ka", declared = "K1->K1" }]
"""

F = lambda lint, sub, crate, to="": {"lint": lint, "subcase": sub, "crate": crate, "edge_to": to}
FF = lambda lint, sub, crate, file: {"lint": lint, "subcase": sub, "crate": crate, "file": file}

CLAIM = {"features": {"c0-exact": []}}
EXACT = LIB + "use forl_claim::ExactValue as Cents;\n\npub fn paid() -> Cents {\n    Cents::from_int(5_i64)\n}\n"

BASIS = {"src": LIB + "pub trait ExactApportioner {}\npub trait RealizabilityOracle {}\n"}
KERNEL = LIB + "use forl_basis::ExactApportioner as Kernel;\n\npub struct Own;\n\nimpl Kernel for Own {}\n"
ORACLE = "\npub struct Judge;\n\nimpl forl_basis::RealizabilityOracle for Judge {}\n"

# case name -> (kind, crates, expected exit, expected findings, extras)
CASES = {
    # --- L-1 planted
    "k_to_e_planted": ("planted", {"forl-balance": {"deps": ["forl-clock"]}, "forl-clock": {}}, 8,
                       [F("L-1", "layer_upward", "forl-balance", "forl-clock")], {}),
    "same_layer_cycle_planted": ("planted", {"forl-ka": {"deps": ["forl-kb"]}, "forl-kb": {}}, 8,
                                 [F("L-1", "same_layer_cycle", "forl-ka", "forl-kb")], {"registry": CYCLE_REGISTRY}),
    "undeclared_same_layer_planted": ("planted", {"forl-tankage": {"deps": ["forl-assay"]}, "forl-assay": {}}, 8,
                                      [F("L-1", "same_layer_undeclared", "forl-tankage", "forl-assay"),
                                       F("L-1", "edge_not_in_crate_table", "forl-tankage", "forl-assay")], {}),
    "m0_to_m1_without_feature_planted": ("planted", {"forl-matdb": {"deps": ["forl-assay"]}, "forl-assay": {}}, 8,
                                         [F("L-1", "late_edge_without_feature", "forl-matdb", "forl-assay"),
                                          F("L-1", "edge_not_in_crate_table", "forl-matdb", "forl-assay")], {}),
    "contract_to_lab_planted": ("planted", {"forl-contract": {"deps": ["forl-lab"]}, "forl-lab": {}}, 8,
                                [F("L-1", "tier_upward", "forl-contract", "forl-lab")], {}),
    "edge_not_in_crate_table_planted": ("planted", {"forl-surface": {"deps": ["forl-world"]}, "forl-world": {}}, 8,
                                        [F("L-1", "edge_not_in_crate_table", "forl-surface", "forl-world")], {}),
    "late_edge_without_feature_planted": ("planted", {"forl-calib": {"deps": ["forl-src"]}, "forl-src": {}}, 8,
                                          [F("L-1", "edge_not_in_crate_table", "forl-calib", "forl-src")], {}),
    "dev_edge_forbidden_planted": ("planted", {"forl-unitops": {"dev": ["forl-truth"]}, "forl-truth": {}}, 8,
                                   [F("L-1", "dev_edge_forbidden", "forl-unitops", "forl-truth")], {}),
    "dev_edge_cycle_planted": ("planted", {"forl-flowsheet": {"deps": ["forl-balance"]},
                                           "forl-balance": {"dev": ["forl-flowsheet"]}}, 8,
                               [F("L-1", "dev_edge_cycle", "forl-balance", "forl-flowsheet")], {}),
    "island_member_planted": ("planted", {"forl-mcp": {}}, 8,
                              [F("L-1", "island_in_main_workspace", "forl-mcp")], {}),
    # --- L-4 planted
    "confinement_planted": ("planted", {"forl-store": {"deps": ["asupersync"]}}, 8,
                            [F("L-4", "confinement", "forl-store", "asupersync")], {}),
    "fs_qty_confinement_planted": ("planted", {"forl-stream": {"deps": ["fs-qty"]}}, 8,
                                   [F("L-4", "confinement", "forl-stream", "fs-qty")], {}),
    "fs_qty_path_planted": ("planted", {"forl-stream": {
        "src": LIB + "pub fn kelvin(t: fs_qty::Temperature) -> f64 {\n    t.value()\n}\n"}}, 8,
        [FF("L-4", "confined_path", "forl-stream", "crates/forl-stream/src/lib.rs")], {}),
    "dev_only_asupersync_planted": ("planted", {"forl-stream": {"dev": ["asupersync"]}}, 8,
                                    [F("L-4", "confinement", "forl-stream", "asupersync")], {}),
    "dev_only_fs_qty_planted": ("planted", {"forl-stream": {"dev": ["fs-qty"]}}, 8,
                                [F("L-4", "confinement", "forl-stream", "fs-qty")], {}),
    "c0_exact_planted": ("planted", {"forl-ledger": {"deps": ["forl-claim"], "asks": {"forl-claim": ["c0-exact"]}, "src": EXACT},
                                     "forl-world": {"dev": ["forl-claim"], "asks": {"forl-claim": ["c0-exact"]}},
                                     "forl-plan": {"deps": ["forl-claim"], "features": {"exact": ["forl-claim/c0-exact"]}},
                                     "forl-recon": {"deps": ["forl-claim"], "src": EXACT},
                                     "forl-claim": {"features": {"c0-exact": [], "default": ["c0-exact"]}}}, 8,
                         [F("L-4", "c0_exact", "forl-world", "forl-claim"), F("L-4", "c0_exact", "forl-plan", "forl-claim"),
                          F("L-4", "c0_exact", "forl-claim", "forl-claim"),
                          FF("L-4", "c0_exact", "forl-recon", "crates/forl-recon/src/lib.rs")], {}),
    "sole_impl_planted": ("planted", {"forl-basis": BASIS, "forl-thermo-bridge": {"deps": ["forl-basis"], "src": KERNEL},
                                      "forl-assay": {"deps": ["forl-basis"], "src": LIB + ORACLE}}, 8,
                          [FF("L-4", "sole_impl", "forl-thermo-bridge", "crates/forl-thermo-bridge/src/lib.rs"),
                           FF("L-4", "sole_impl", "forl-assay", "crates/forl-assay/src/lib.rs")], {}),
    # --- L-2 planted
    "source_only_mutation_planted": ("planted", {"forl-types": {}, "forl-registry": {
        "deps": ["forl-types"], "src": LIB + "pub fn load() -> Vec<u8> {\n    std::fs::read(\"x\").unwrap_or_default()\n}\n"}}, 8,
        [FF("L-2", "source_io_path", "forl-registry", "crates/forl-registry/src/lib.rs")], {}),
    "l2_std_net_planted": ("planted", {"forl-types": {
        "src": LIB + "pub fn dial() -> bool {\n    std::net::TcpStream::connect(\"127.0.0.1:1\").is_ok()\n}\n"}}, 8,
        [FF("L-2", "source_io_path", "forl-types", "crates/forl-types/src/lib.rs")], {}),
    "l2_process_planted": ("planted", {"forl-types": {
        "src": LIB + "pub fn run() -> bool {\n    std::process::Command::new(\"true\").status().is_ok()\n}\n"}}, 8,
        [FF("L-2", "source_io_path", "forl-types", "crates/forl-types/src/lib.rs")], {}),
    "l2_env_var_planted": ("planted", {"forl-types": {
        "src": LIB + "pub fn home() -> Option<String> {\n    std::env::var(\"HOME\").ok()\n}\n"}}, 8,
        [FF("L-2", "source_io_path", "forl-types", "crates/forl-types/src/lib.rs")], {}),
    "l2_use_alias_planted": ("planted", {"forl-types": {
        "src": LIB + "use std::fs as f;\npub fn load() -> Vec<u8> {\n    f::read(\"x\").unwrap_or_default()\n}\n"}}, 8,
        [FF("L-2", "source_io_path", "forl-types", "crates/forl-types/src/lib.rs")], {}),
    "l2_closure_io_planted": ("planted", {"forl-types": {"deps": ["asupersync"]}}, 8,
                              [F("L-2", "closure_io_upstream", "forl-types", "asupersync"),
                               F("L-4", "confinement", "forl-types", "asupersync")], {}),
    "l2_second_digest32_planted": ("planted", {"forl-clock": {
        "src": LIB + "pub struct Digest32(pub [u8; 32]);\n"}}, 8,
        [FF("L-2", "format_declared_outside_s0", "forl-clock", "crates/forl-clock/src/lib.rs")], {}),
    "l2_second_codec_trait_planted": ("planted", {"forl-basis": {
        "src": LIB + "pub trait CanonicalEncode {\n    fn encode(&self) -> Vec<u8>;\n}\n"}}, 8,
        [FF("L-2", "format_declared_outside_s0", "forl-basis", "crates/forl-basis/src/lib.rs")], {}),
    # --- honest controls
    "m0_to_m1_with_feature_honest": ("honest", {"forl-matdb": {"deps": ["forl-assay"], "optional": {"forl-assay": "assay"}},
                                                "forl-assay": {}}, 0, [], {}),
    "confinement_honest": ("honest", {"forl-runtime": {"deps": ["asupersync"]}}, 0, [], {}),
    "c0_exact_honest": ("honest", {"forl-ledger": {"deps": ["forl-claim"], "asks": {"forl-claim": ["c0-exact"]}, "src": EXACT},
                                   "forl-recon": {"deps": ["forl-claim"], "src": LIB + "pub fn read(held: forl_claim::ExactValue) -> i128 {\n"
                                                                                  "    held.value()\n}\n"}, "forl-claim": CLAIM}, 0, [], {}),
    "sole_impl_honest": ("honest", {"forl-basis": BASIS, "forl-balance": {"deps": ["forl-basis"], "src": KERNEL + ORACLE},
                                    "forl-stream": {"deps": ["forl-basis"], "src": LIB + "pub fn share() {}\n\n#[cfg(test)]\nmod tests {\n"
                                                    "    struct Stub;\n    impl forl_basis::ExactApportioner for Stub {}\n}\n"}}, 0, [], {}),
    "fs_qty_confinement_honest": ("honest", {"forl-qty": {"deps": ["fs-qty"]}}, 0, [], {}),
    "surface_to_gym_contract_honest": ("honest", {"forl-surface": {"deps": ["forl-gym-contract"]},
                                                  "forl-gym-contract": {}}, 0, [], {}),
    "late_edge_with_feature_honest": ("honest", {"forl-calib": {"deps": ["forl-src"], "optional": {"forl-src": "data-fitness"}},
                                                 "forl-src": {}}, 0, [], {}),
    "dev_edge_allowed_honest": ("honest", {"forl-world": {"dev": ["forl-truth"]}, "forl-truth": {}}, 0, [], {}),
    "dev_edge_honest": ("honest", {"forl-tankage": {"dev": ["forl-balance", "forl-warrant"]},
                                   "forl-unitops": {"dev": ["forl-clock"]},
                                   "forl-balance": {}, "forl-warrant": {}, "forl-clock": {}}, 0, [], {}),
    "dev_edges_listed_separately": ("honest", {"forl-src": {"deps": ["forl-types"], "dev": ["forl-types", "forl-registry"]},
                                               "forl-types": {}, "forl-registry": {}}, 0, [], {}),
    "s0_honest": ("honest", {"forl-types": {}, "forl-registry": {"deps": ["forl-types"],
                  "src": LIB + "pub fn len(bytes: &[u8]) -> usize {\n    bytes.len()\n}\n"}}, 0, [], {}),
    "l2_include_bytes_honest": ("honest", {"forl-types": {
        "src": LIB + "pub fn f() -> u8 {\n    0\n}\n\n#[cfg(test)]\nmod tests {\n    const FIXTURE: &[u8] = include_bytes!(\"fixture.bin\");\n\n"
               "    #[test]\n    fn embedded() {\n        assert_eq!(FIXTURE.len(), 4);\n    }\n}\n",
        "files": {"src/fixture.bin": "abcd"}}}, 0, [], {}),
    "codec_impl_honest": ("honest", {"forl-types": {"src": LIB + "pub trait CanonicalEncode {\n    fn encode(&self) -> Vec<u8>;\n}\n"},
                                     "forl-basis": {"deps": ["forl-types"],
                                                    "src": LIB + "pub struct Rec(pub u8);\n\nimpl forl_types::CanonicalEncode for Rec {\n"
                                                           "    fn encode(&self) -> Vec<u8> {\n        vec![self.0]\n    }\n}\n"}}, 0, [], {}),
}


def main():
    cases = []
    for name, (kind, crates, exit_code, findings, extra) in sorted(CASES.items()):
        base = os.path.join(HERE, kind, name)
        members = [f"crates/{c}" for c in sorted(crates)]
        ws = '[workspace]\nresolver = "3"\nmembers = [' + ", ".join(f'"{m}"' for m in members) + ']\nexclude = ["stubs"]\n'
        write(os.path.join(base, "Cargo.toml"), ws)
        stubs = set()
        for c, spec in crates.items():
            write(os.path.join(base, "crates", c, "Cargo.toml"), crate_manifest(c, spec))
            write(os.path.join(base, "crates", c, "src", "lib.rs"), spec.get("src", LIB))
            for rel, text in spec.get("files", {}).items():
                write(os.path.join(base, "crates", c, rel), text)
            for k in ("deps", "dev", "build"):
                stubs.update(d for d in spec.get(k, []) if d in STUBS)
        for s in sorted(stubs):
            write(os.path.join(base, "stubs", s, "Cargo.toml"),
                  f'[package]\nname = "{s}"\nversion = "{STUBS[s]}"\nedition = "2024"\npublish = false\n\n'
                  f'[lib]\npath = "src/lib.rs"\n\n[workspace]\n')
            write(os.path.join(base, "stubs", s, "src", "lib.rs"), f"//! Stand-in for the `{s}` upstream (BD-023 fixture).\n")
        reg = None
        if "registry" in extra:
            write(os.path.join(base, "crates.toml"), extra["registry"])
            reg = f"{kind}/{name}/crates.toml"
        cases.append({"case": name, "kind": kind, "dir": f"{kind}/{name}", "registry": reg, "exit": exit_code,
                      "findings": findings})
    write(os.path.join(HERE, "cases.json"), json.dumps({"bead": "BD-023", "cases": cases}, indent=1, sort_keys=True) + "\n")
    print(f"{len(cases)} cases written")


if __name__ == "__main__":
    main()
