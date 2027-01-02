# `forl-registry` contract

Layer S0, codename Piperack. Created at WK0 by BD-021 as an empty skeleton (§60.4); BD-032 implements it.

## Charter

Parsers and lints, bytes in and typed values out, for `registries/*.toml`, including typed `(TenantId, RegionId)`
rows. BD-032 compiles the owner-ruling lint that BD-001's Day-1 checker anticipates. (plan §60.3)

## API

- `RegistrySchema`: one per registry (`NAME`, `SCHEMA_VERSION`, `PHASE`, `OWNER`, `parse(&[u8])`, `count`). The
  schemas live in `schemas`: aliases, archive_snapshots, atomic_weights (M0; schema owner BD-056), calendars and priority (M0; schema owner BD-060), close_policy, crates, decision_classes and
  human_acts (M0; schema owner BD-079), deps_allowlist, gates and gate_runs (BD-086), goals (RC-14), human_budget, lifts (M1; schema owner BD-176.1), loc_budget, milestones,
  open_data_02_rows, owner_rulings, premise_attribution, refusals, sources (schema owner BD-035), oracles (M0; schema owner BD-093), tenants, test_methods (M1; schema owner BD-354), unit_cards (M1; schema owner BD-111) and units (M0; schema owner BD-043). `SCHEMAS` lists them; adding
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
- `crates`, `milestones` and `close_policy` are parsed here and nowhere else: `xtask lint deps`, `lint milestone` and
  `lint close-reasons` take these rows. A cycle in the declared same-layer graph loads, because it is a lint's finding.
- `schemas::load_authority(classes, acts)` (BD-079; §44.5–§44.8, FE-14) parses `decision_classes.toml` and
  `human_acts.toml`, runs the rules that need both (`human_acts/unknown-class`, `decision_classes/unknown-act`,
  `decision_classes/act-outside-jurisdiction`) and returns `Authority { classes, acts, classes_epoch, acts_epoch }`.
  Each epoch is `Digest32::of` over the file's canonical rendering: key order and formatting never move it, row order
  does (the "registry epoch" BD-080's `CheckReceipt` binds). Each parse's own rules: `worst-case-unspecified` (a
  `worst_case` severity without consequence horizon and reversal model), `canadian-above-a2p` (a CA-federal or
  CA-provinces row above A2, or on lane E, until OPEN-OWN-21), `jurisdiction-out-of-grammar` and `jurisdiction-rows`
  (exactly US-federal, US-CA, CA-federal, CA-provinces), `band-a-ceiling`, `delegation-forbidden` (HA-SEC-CERT,
  HA-NI52109-CERT, HA-BOARD-RESOLUTION), `unknown-selector` and `duplicate-id`, each under its registry's prefix.
  `Authority::acts_for(class, jurisdiction)` lists the acts in force for a class there (`per carrier` counts
  everywhere, P1 S2 G03-I24). The plan's cells stay verbatim beside their typed reading;
  `scripts/registry/import_authority.py` writes both files and `plant_authority.py` the BD-079 fixtures.
- `calendars` and `priority` (BD-060; §25.2, §25.4, §57.4) are parsed into forl-types' row types. A civil day is
  86,400 s at a fixed offset: a row with another day or with boundaries on the clock on the wall is
  `calendars/dst-dependent-day` until OPEN-CLK-02 is ruled, while seasons with both instants in UTC load as labels,
  one after the other without a year between them and within two hours of the calendar's offset; `utc` has neither
  (`calendars/utc`). The control clock runs at 1 to 60 s (`calendars/control-period`).
  A month or a year with a fixed period is `calendars/month-is-civil`, a deciding clock less than four times as slow
  as the next faster one `calendars/hierarchy`, and a role order that does not begin with Hse and Reliability
  `priority/role-order`. `src/schemas/clock.rs` lists every rule.
- `gates` (BD-086; §66, §70.17) holds each gate's phase, kind, arms, predicate text and digest. A row with `statistical = true` says how
  often the gate passes a good and a bad subject: a counting rule with both chances, or that the study declares them. Without either it is
  `gates/oc-undeclared`, and a rule that nothing could pass is `gates/oc`. `schemas::admit_gates(gates, milestones)` refuses a gate that is
  due before any of its crates exists (`gates/before-its-slice`, INV-VV-06).
- `lgate::check(gates, beads, installed, all_phases)` (L-GATE, BD-086; §71.2 rule 4): every gate and arm has one producer bead of a
  fitting phase, or points to a row that has one, and every `gate:` label resolves. A row that is only cited is held. The caller
  passes the beads through `Labelled`, so the crate does no IO. It stands here and not in `forl-vv` because `xtask lint gates` runs
  from week 0 on, and `forl-vv` begins with M0.
- `gate_runs` (BD-086; §66.1, FE-41) holds each producer's record byte for byte beside its BLAKE3. The gate, the verdict and the rest are
  read out of the record: `gate_runs/record-digest`, `gate_runs/record`, `gate_runs/duplicate`.
- `schemas::read_claims(bytes)` (BD-086; §65.2) reads `forl-claims.json`, the only JSON file here and no entry of `SCHEMAS`. A row that lists no
  gate, a mandatory gate that it does not bind, and a second row for one quantity, context and build are refused (`claims/no-gate`,
  `claims/mandatory-unbound`, `claims/duplicate-key`). What the rows mean is `forl-vv`'s check.
- `atomic_weights` (BD-056; §13.3, §14.5, OPEN-SP-11) names one edition of IUPAC's table. LC-1 pins hydrogen and sulfur, and every other
  element that a stream counts comes from the edition: an element without a weight is `atomic_weights/unpinned`, and other numbers for the two
  pinned ones are `atomic_weights/lc-1`. A weight is a whole number of pg/µmol (`atomic_weights/exact`). The invented refinery weighs with
  the same table, except for its hydrogen: it takes the edition's 1.008.
- `lifts` (BD-176.1; ADR-022) says of each file that came from a sister repository where it stood, at which commit (`lifts/pin`), and word for word what FORL changed
  in it (`lifts/swap`). A file has one row (`lifts/file`). `xtask lint lifts` holds the files against it.
- `test_methods` (BD-354; §14.10, §20.13) holds an edition of each test method that forl-claim names, with what it reports (`test_methods/standard`) and for
  which samples it is: what they need, what they may not hold, and from where to where something may lie (`test_methods/limits`). Two editions are two
  rows, and a standard without one is refused (`test_methods/edition`). A row's digest binds all that it says.
- `unit_cards` (BD-111; §16.2.6, §14.13) says what model stands behind a unit of one of the 25 kinds (`unit_cards/kind`), and for a
  hydrotreater, a lube step and a header also what it works on (`unit_cards/service`). A row names the zero of its heats and the published
  cases that the model rests on, or what it assumes (`unit_cards/unsourced`). A vector that only a planner reads names the deeper card by which the
  unit runs (`unit_cards/truth`). `UnitCardRow::truth_rung` and `UnitCardRow::credit` are what a `LeverRungMap` needs of it (§24.3): who knows a
  unit better than its planner earns something only where the unit runs by another model. Reactions are written as equations over molecules with their
  formulas (`unit_cards/equation`) and stand beside the digest of their balance (`unit_cards/proof`). forl-unitops works that balance out
  again when it loads the cards and holds it against the row with `UnitCardRow::confirm`. `UnitCardRow::card` is the card of the receipts.
- `units` (BD-043.1; §57.4) is rendered from forl-qty's table and is not written by hand; that crate's
  `tests/bd_043_1.rs` compares the bytes. The parser takes no row for granted: a unit twice is `units/duplicate-id`, a
  unit of no dimension or a dimension without its base unit `units/dimension`, and a factor that is not a positive
  ratio in lowest terms `units/ratio`.
- `oracles` (BD-093; §54.7, §64.7) holds the known answers that code is compared with. A row above `Estimated` needs the
  checks of its bucket (`oracles/unchecked`), an answer needs its inputs (`oracles/no-input`), and no tolerance is
  narrower than the digits of the answer allow (`oracles/tolerance`). A gate's arm uses an oracle in one way only
  (`oracles/dual-scope`). `schemas::admit_oracles(oracles, milestones)` refuses a comparison at a phase before its crate
  exists (`oracles/before-its-crate`). The source has the other rules.
- `schemas::load_classes(classes, acts)` (BD-080) is `load_authority` and then INV-WAR-12 (§44.4–§44.6, §46.2):
  `DC-SIS`, `DC-REG`, `DC-PRA` and every Band A class stay at A0 without a real-lane verb, `DC-SIS` without a gym verb
  too, Band B ends at A2, and above that REV3 admits A4, REV2 admits A3 (A4 with a feasibility witness) and the others
  nothing. The error names every class that breaks the rule. A veto window that closes before a REV1 commitment
  binds has no field in the file, so REV1 stays at A2. `xtask lint registries` still loads with `load_authority`,
  because BD-079's planted tables have to be well formed; a program that lets an agent act uses `load_classes`.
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
entry and writes `evidence/BD-032/`. `cargo test -p forl-registry --test bd_079` runs BD-079's tests over the shipped
authority registries and `tests/fixtures/bd_079/` (all `include_bytes!`); `scripts/e2e/bd_079_decision_class_registries.sh`
runs them with the loader (`xtask lint registries --installed M0`) and writes `evidence/BD-079/`.

## Budget

5–8 kLOC (§60.3; mining §28.4 overrun protocol, §60.8). Every job it runs declares cores, memory and wall time
(§72.2 rule 8).

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "parser_core", paths = ["src/error.rs", "src/ids.rs", "src/nfc.rs", "src/nfc_tables.rs", "src/phase.rs", "src/read.rs", "src/toml.rs"], forbid_imports = ["schemas", "owner_lint", "lgate"] },
  { name = "schemas", paths = ["src/schemas/**/*.rs"] },
  { name = "lgate", paths = ["src/lgate.rs"] },
  { name = "owner_lint", paths = ["src/owner_lint.rs"] },
]
```
