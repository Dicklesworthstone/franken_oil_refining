# BD-032: the registry parsers, the owner-ruling lint and `xtask lint registries`

Bead `forl-registry-lrm`. This page replaces the one of 2026-12-01, which told of a run at 87de553. The code has grown since, and
three of the things that page called open are done. Of its blockers BD-031 and BD-023 are closed, and BD-002 has to close first.

## What there is

- **`forl-registry`** (S0) takes the bytes of a registry and gives typed rows, or a `RegistryError` with a lint id. It does no IO. Each file in
  `registries/` has its `RegistrySchema`; a file without one, or a schema without a fuzz seed, fails a test.
- **The ids** of §60.9 are checked by kind. Zero padding is never normalised, and a number in an id's place is `BadId`.
- **`hydrate` and `load`** decide by phase before they look at a byte: a registry of a later phase is `NotInstalled` and never gives rows.
- **`owner_lint::check`** is BD-001's Day-1 checker compiled. The plan, the evidence links and the bead map come in as inputs.
- **`xtask lint registries`** does the same typed load as a lint, through `forl-store`'s loader, and then the owner-ruling check. That check
  needs the repository beside the bytes, so a `Ruled` row whose ADR is missing passes the loader. Only the lint refuses it, with exit 8.

## The run

`scripts/e2e/bd_032_registry.sh` ran on 2026-12-30 at `2e40c3d3` on the x86-64 build host, with 8 cores, 32 GB and 90 minutes declared. It took
two and a quarter minutes, and each of its nine steps ended with exit 0 (`e2e.jsonl`).

- **Tests** (`test_output.txt`): 19 passed. Two paths of the build host are shortened in that file, so its BLAKE3 is not the one that step 1 names.
- **Load** (`registries.jsonl`): of the 17 files in `registries/`, 15 load at WK0, and `decision_classes` and `human_acts` wait for M0. `tenants` has a schema and
  no file yet. All 17 parse in `honest_parse.jsonl`.
- **Fuzzing** (`fuzz.jsonl`): 18 lines, one for each of the 17 files and one for `tenants`, with 10,000 inputs each and no panic.
- **The archive register** loads with nine rows as ADR-031 left it, with the two stores named.

## Acceptance criteria

1. **Parsers take `&[u8]`, and files are loaded above S0: met.** `forl_store::load_registry` and `load_all` are the S1 loaders since 9b000a8.
   forl-src loads the source catalogue and the archive register through them.
2. **L-2 finds no `std::fs`: met.** `xtask lint deps` exits 0 (step 6). It looks at the tests of an S0 crate too.
3. **10⁴ fuzzed inputs for each registry, typed errors, no panic: met** (`fuzz.jsonl`). The mutations are flipped bytes, cut and spliced lines,
   deep nesting, invalid UTF-8, huge integers and changed fields. Every 16th input is also read with the `toml` crate. Three seeds are cut down,
   so that an input changes a row and not one cell in 250: three sources, three gates without the split, retired and id-less tables, and an
   archive register of two parts without stores. Those tables and the stores are parsed by the tests and not fuzzed.
4. **The bytes-in schemas and the compiled owner-ruling lint, with the Day-1 fixture replayed: met** (`day1_replay.jsonl`). Each verdict
   equals the one that BD-001's own checker gave. The planted `Ruled` row without an ADR is refused with `ruled_without_adr`.
5. **Later schema owners plug into the same contract: met for those that exist.** BD-027's `loc_budget`, BD-035's `sources`, BD-079's
   `decision_classes` and `human_acts`, BD-086's `gates` and RC-14's `goals` came after this crate and use it. Calendars, priority,
   units, gate tolerances, verbs and coverage, questions, fix routes and the tenants' file belong to their own beads.
6. **Only the registries of an installed phase hydrate: met** (`hydration.jsonl`). `tenants` is `NotInstalled` before M2-PILOT. A test schema
   that panics when parsed shows that its bytes are not read.
7. **A failing row is 902 `registry_load_rejected`, exit 5, with file, row and lint id, and the lint gives the same payload: met** (`load_902.jsonl`,
   step 7). A missing file is `forl-store`'s 506. `lint_registries_reports_each_file_with_its_registered_refusal` runs the program for both.
8. **The tenant parser gives `TenantId` and `RegionId` without a market edge: met** (`dependency_tree.jsonl`): forl-registry needs forl-types and
   fs-blake3 and nothing above S0.
9. **Closing evidence: met, with another command.** The bead says `cargo test -p forl-registry --test bd_032`. The tests are in
   `xtask/tests/bd_032.rs`, because L-2 allows no file or process in the tests of an S0 crate, and these read the registry folder
   and start programs. The close policy takes `xtask/bd_032`.
10. **The archive register keeps BD-002's row rules: met.** A second row for a capture, a part that is not listed and a status that its parts
    contradict are each refused with 902. A row with a missing part loads only as `Partial`, with that part named. Five rows and their
    verdicts stand in `tests/fixtures/bd_032/bd002_crosscheck.jsonl`, with the digest of each file and of BD-002's tool.
    `scripts/archive/test_bd_002.py` holds the tool to each recorded problem, word by word. `archive_row_rules` holds this parser to the
    same verdict for each file, refused or not, and checks rows and lint ids on three of them. The nightly run has the Python suite; the push
    gate does not.

## Where this differs from the bead

- **`local:` sources.** The register's WK0-02 names `local:EIP-FOIA-RY2024`, which is no `SourceId`. It is accepted only when it is also one of the
  row's parts (`archive/local-source-unlisted`).
- **Extra keys of a capture are kept and not checked.** The capture tool writes keys of its own beside the core fields. They go into an open map.
- **Nesting and dotted keys end at 64.** Beyond that this reader refuses what the `toml` crate would take.
- **A default text whose NFC check says "maybe" is refused**, even when it is in NFC. The crate does not carry the data to decide it.
- **Personal data means e-mail addresses.** Neither checker finds names.

## Not covered

- `lint registries` stands in the lint roster but not in G-WS-01, because §60.5 does not list it there.
- **BD-002's own fixtures.** The test plan asks for a replay of fixtures that BD-002 publishes, byte for byte, with the digest of its schema.
  BD-002 has none: its suite makes its cases while it runs. The five rows above are this bead's.
- **Second parsers.** `xtask` reads `crates.toml`, `milestones.toml`, `close_policy.toml` and `deps_allowlist.toml` with code of its own beside these
  schemas. A commit that ends this for the first three is written and not on `main`. `forl-signer` looks up one row of `owner_rulings.toml` by itself; what it
  finds changes the text of a refusal and nothing else.
- **The owner-ruling check is not fuzzed.** The typed parse before it is.
- **Row counts.** Step 2 of the script holds only the owner rulings to a fixed number of rows (27). Of the others it asks for more than none, because they grow.
- **A second processor.** Both runs on record are on x86-64. The bead does not ask for arm64, and this page claims nothing about it.
- **An independent reader** went through the ten criteria on 2026-12-30, before this run, and found this page wrong in five places and silent about four promises of the bead. Both are mended above. Criteria 2 and 9 waited for the run.
