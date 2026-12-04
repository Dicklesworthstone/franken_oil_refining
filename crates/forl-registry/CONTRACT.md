# `forl-registry` contract

Layer S0, codename Piperack. Created at WK0 by BD-021 as an empty skeleton (§60.4); BD-032 implements it.

## Charter

Parsers and lints, bytes in and typed values out, for `registries/*.toml`, including typed `(TenantId, RegionId)`
rows. BD-032 compiles the owner-ruling lint that BD-001's Day-1 checker anticipates. (plan §60.3)

## API

- `RegistrySchema`: one per registry (`NAME`, `SCHEMA_VERSION`, `PHASE`, `OWNER`, `parse(&[u8])`, `count`). The
  thirteen schemas live in `schemas`: aliases, archive_snapshots, close_policy, crates, deps_allowlist, human_budget,
  milestones, open_data_02_rows, owner_rulings, premise_attribution, refusals, sources (schema owner BD-035) and
  tenants. `SCHEMAS` lists them; adding
  a registry means adding it there, which puts it under the fuzz test and the CI lint.
- `hydrate::<S>(installed, bytes)` parses only when `S::PHASE` is installed; otherwise `NotInstalled`, without reading
  the bytes (no placeholder rows, no empty set).
- `load(name, installed, bytes)` is the one load check: the phase rule, then the typed parse, returning the row count.
  The S1/V loader and the CI lint (`xtask lint registries`) both call it, so a file gets the same lint id from both.
- `RegistryError`, a boxed `ErrorRecord { registry, kind, row, path, detail }` read through `Deref`, with
  `lint_id()` (`registry/syntax`, `registry/unknown-field`, `registry/missing-field`, `registry/wrong-type`,
  `registry/bad-value`, `registry/bad-id`, `registry/schema-version`, or a registry's own invariant such as
  `archive/part-unlisted` or `owner_rulings/<rule>`) and `refusal()`: 902 `input_schema_unsupported`, subcase `registry_load_rejected`, exit 5,
  raised by forl-registry, its text naming the file, row and lint id. `NotInstalled` is not a 902.
- `owner_lint::check(registry, &Inputs)` is BD-001's Day-1 owner-ruling checker (`scripts/owner/owner_rulings.py`)
  compiled: the same rows, fields, rules, details and exit code (0, 3, 5, 8) on the recorded fixtures. The caller
  passes the plan text, a repository-file reader (ADRs, evidence links) and the bead map, so the crate does no IO.
  The typed `owner_rulings` parse applies the same rules without those three inputs.
- `toml::parse` / `toml::render`: a TOML 1.0 reader (nesting and dotted keys capped at 64) and its canonical writer;
  `canonical(name, bytes)` renders a registry that passes its parse. `ids` holds the §60.9 per-kind id grammar
  (zero padding is never normalised; `INT-…` adjudication citations are never ids). `nfc` is a Unicode 17.0.0 NFC
  quick check.

## Invariants

- S0: no IO and no `Cx`; file loading lives in S1/V (§60.2). `xtask lint deps` (L-2) checks the library and its tests:
  no file, network or process access in either, so the acceptance tests that need them live in `xtask/tests/bd_032.rs`.
  `cargo tree -p forl-registry -e normal` has forl-types and its upstream only; no forl-market.
- Every parser takes `&[u8]`, refuses unknown fields, reads ids through their grammar (a numeric cell is `BadId`,
  never coerced), and returns a typed error, never a panic or a partial result.
- A `refusals` fix table reads the pairs forl-types' catalogue generator reads (`FIX_ARGUMENTS`): `SupplyInput` takes
  `field`, `HumanAct` `act`, `NarrowClaim` `class` and `None` `why`, and every other variant takes no argument. A
  missing argument is `MissingField` and another variant's argument is `UnknownField`. `bd_032`'s
  `refusal_registries_match_the_generated_catalogue` compares each row's and subcase's fix, argument included, with
  the generated catalogue, and `fix_arguments_follow_their_kind` plants the three mismatches.
- `#![forbid(unsafe_code)]` at the crate root (L-11, §60.5); `xtask lint unsafe` enforces it.
- FORL dependencies: forl-types (the §60.3 "FORL deps" cell). Upstream: none (the acceptance tests use xtask's `toml`
  dependency as a differential oracle).

## Tests

`cargo test -p forl-registry` runs the IO-free unit tests. `cargo test -p xtask --test bd_032` runs the acceptance
tests (inputs: `FORL_BD032_INPUTS` names a directory standing in for
`planning/` on hosts without it; outputs: `FORL_BD032_OUT`). `scripts/e2e/bd_032_registry.sh` runs it and the CI
entry and writes `evidence/BD-032/`.

## Budget

5–8 kLOC (§60.3; mining §28.4 overrun protocol, §60.8). Every job it runs declares cores, memory and wall time
(§72.2 rule 8).

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "parser_core", paths = ["src/error.rs", "src/ids.rs", "src/nfc.rs", "src/nfc_tables.rs", "src/phase.rs", "src/read.rs", "src/toml.rs"], forbid_imports = ["schemas", "owner_lint"] },
  { name = "schemas", paths = ["src/schemas/**/*.rs"] },
  { name = "owner_lint", paths = ["src/owner_lint.rs"] },
]
```
