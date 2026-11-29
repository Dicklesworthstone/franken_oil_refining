# R1 — FrankenSim and its materials database, surveyed for FrankenOilRefining

**Subject:** `/Users/jemanuel/projects/frankensim` at **HEAD `fa79f7eb05` (2026-11-27)**. All file:line citations are at that commit unless another commit is named.
**Scope:** what FrankenSim offers a bottom-up refinery and refining-company simulator, where it falls short, and how FrankenOilRefining should consume and extend it without forking.
**Method:** read-only. I used source reads, `git log`, `grep`/`rg`, `awk` over the TSV corpus, `jq` over the JSON registries, and a small dependency-closure script over the `Cargo.toml` files. I ran no `cargo` command against FrankenSim, because it could write `Cargo.lock` or `target/`. Nothing in FrankenSim was modified.
**Labels:** **FACT** means it was observed in code, data or a git command at the cited location. **INFERENCE** means my reading or extrapolation. Where a FrankenSim document and its code disagree, I report the code.
**Freshness warning:** FrankenSim moves very fast: 10,153 commits since 2026-10-28, including 206 in `fs-thermochem` and 172 in `data/matdb` (FACT, `git log --since=2026-10-28`). Every count here is a snapshot. Older surveys, including `franken_mining/planning/research/R1_frankensim_survey.md`, are stale on most numbers (see Appendix B).

---

## 0. Executive summary

1. **FrankenSim is a large, evidence-typed, pure-Rust multiphysics workspace, and it is in a convergence phase.**
   - FACT: 175 workspace members (174 `fs-*`) out of 195 crate directories, and about 6.5M LOC in `crates/*/src`.
   - FACT: every comprehensive plan carries a "superseded by convergence epic `frankensim-rc-1109-root-3gc12`" banner. `AGENTS.md:233-330` binds all agents to "compose, do not enumerate". No new pairing modules are allowed. An enumeration ratchet freezes `fs-couple` and `fs-material`. Source that was never compiled may not land.
   - FACT: `capability-maturity.json` registers 27 capabilities: 10 at L1, 17 at L2, none at L3 or above. No matdb, thermochemistry, gas or pressure-vessel capability is registered.
   - FACT: the last full-suite receipt (`suite-receipt.json`) dates from 2026-08-01 and reads `not-green`: 7,621 passed, 95 failed, 3 build failures.
2. **The matdb is real, typed and provenance-complete, but it has no namespaces and no refining content.**
   - Identity: `MaterialStateId{chemistry, phase, process, revision}` (`fs-matdb/src/cards.rs:428-437`).
   - Claims: `PropertyClaim{key: PropertyKey{name, QuantitySpec,…}, value: Scalar|Curve|Surface2D, validity, uncertainty, interpolation, observations, provenance}` (`fs-matdb/src/lib.rs:581-587`, `:823`, `:1024`). Claims are content-hashed with BLAKE3.
   - Sources are TSV manifests (`frankensim.matdb-manifest.v1…v9`). `xtask matdb-pack` compiles them into binary packs (`FSMATPK`, `FSMCDPK`, `FSINTPK`, `FSMODPK`). `fs-matdb-store` ingests the packs into a sealed corpus held in an fsqlite database.
   - Contents at HEAD:
     - `seed-v1`: 873 manifests.
     - `kitchen-v1`: 118 manifests.
     - About 6,357 scalar-plus-curve claim rows over 2,023 distinct raw property names.
   - Refining-relevant but thin: about 20 carbon and alloy steel bundles, 15 stainless, 12 nickel alloys (Inconel 625, Monel 400), alumina and insulation boards, methane, permanent gases, IAPWS water, sulfur species, and Peng–Robinson cards for propane and n-butane.
   - **Absent**: Cr-Mo steels (P5/P9/P11/P22/P91), A106/A516/A387, 321, 410/405, 825, 800H, duplex, HK/HP tube alloys, refractory castables, firebrick, catalysts, H2 species, C2+ hydrocarbon species (except kitchen propane and butane), and anything describing crude oil or its fractions.
3. **fs-thermochem is the strongest single asset.** It is Cx-free and asupersync-free, has a closure of 7 crates, about 114k LOC and 907 tests, and carries `#![forbid(unsafe_code)]`. It provides:
   - a Peng–Robinson (1976 κ) mixture EOS with up to 64 components, kij, Péneloux shift and fugacities;
   - Wilson-started Rachford–Rice two-phase PT flash and Michelsen tangent-plane stability, both bounded and refusing on non-convergence;
   - Gibbs minimisation subject to An=b plus charge, up to 128 species;
   - Raoult, NRTL and UNIQUAC VLE;
   - gas kinetics (Arrhenius, third-body, Troe, reverse rates by detailed balance, up to 512 reactions, GRI-Mech 3.0 bundled);
   - Wilke and Chapman–Enskog transport;
   - full IAPWS-IF97.

   There is **no** SRK, PR78, Twu or Mathias–Copeman alpha, Lee–Kesler, pseudo-components, petroleum characterisation, three-phase flash, or heterogeneous or lumped kinetics. Its determinism is same-target bit-identity, not cross-ISA.
4. **Most refining physics would be new work.** None of the following exists in FrankenSim: distillation columns, heat-exchanger rating (LMTD, ε-NTU, Bell–Delaware), fouling, refinery reactors, corrosion and damage mechanisms, pressure-boundary codes, blending properties, process control, or LP/MILP planning. Several crates look relevant by name and are not:
   - `fs-vessel` is a pitcher-pour vessel.
   - `fs-duct` is acoustics.
   - `fs-control` is d/q motor control.
5. **Precedents.**
   - franken_mining consumes FrankenSim **lift-only**: a git pin, no Cargo dependency, a KILL-3 fallback. Its matdb emitter writes JSON with SHA-256, which is **not** the real TSV-plus-BLAKE3 grammar, so it cannot be compiled by `xtask` (INFERENCE from the code).
   - franken_chemistry has the most worked-out extension scheme (ADR "consume, never fork"; NL-01..08; UA-01..25). FrankenOilRefining should align with it.
6. **Recommended posture.**
   - Consume the Cx-free vocabulary leaf by pinned git rev: `fs-qty`, `fs-evidence`, `fs-matdb`, `fs-blake3`, `fs-ivl`, `fs-math`.
   - Put `fs-thermochem` behind exactly one bridge crate.
   - Run the Cx-coupled L3 giants (`fs-material`, `fs-gas`, `fs-matdb-store`, `fs-conduction`, `fs-airflow`) only through an out-of-workspace worker.
   - Author refining data as **genuine** matdb TSV manifests in FrankenOilRefining's own tree, with a reserved pack-id prefix, compiled by a pinned `xtask matdb-pack`.
   - Keep all refining-specific models (assays, columns, reactors, corrosion, codes, economics) downstream. Upstream asks go only to the domain-general owners (EOS rungs, VLLE, heterogeneous rate laws, model-card uncertainty, catalog root) as written proposals.

---

## 1. What FrankenSim is

### 1.1 Repository facts at HEAD

| Item | Value | Basis |
|---|---|---|
| HEAD | `fa79f7eb05`, 2026-11-27 | FACT, `git rev-parse` |
| Commits | 20,956 total; 10,153 since 2026-10-28 | FACT, `git log` |
| Working tree | 147 dirty paths in the owner's live checkout | FACT, `git status --porcelain` |
| Workspace | 175 members (174 `fs-*`), excluding `crates/fs-g1-train` and `tools/bootstrap`; 195 crate directories | FACT, `Cargo.toml` |
| README claims | "164 native crates, 184 dirs, 1,188 integration-test files" | FACT; **stale** compared with `Cargo.toml` |
| Size | about 6.53M LOC in `crates/*/src`; about 9.78M across all crate `.rs` files | FACT, `wc -l` |
| Toolchain | `nightly-2026-07-06` (rustc 1.99.0-nightly 3659db0d3) | FACT, `rust-toolchain.toml` |
| Unsafe | workspace lint `unsafe_code = "deny"` (`Cargo.toml:207-208`); only 20 of 195 `lib.rs` add `#![forbid(unsafe_code)]`, `fs-thermochem` and `fs-gas` among them; registered unsafe capsules in `unsafe-capsules.json` (e.g. `fs-sparse` fma, `fs-exec/src/crew.rs`, `fs-simd`, `fs-lbm`) | FACT |
| Nightly feature | `fs-qty/src/lib.rs:20` `#![feature(generic_const_exprs)]` | FACT |
| Licence | MIT plus an OpenAI/Anthropic rider | FACT, `LICENSE` |

**asupersync coupling is inconsistent** (FACT):
- `Cargo.toml:200-201` has `[patch.crates-io] asupersync = { path = "../asupersync" }`.
- `crates/fs-exec/Cargo.toml:26,29` has a target-specific path dependency `../../../asupersync`.
- `constellation.lock` pins asupersync 0.5.0 at `7a0f2f55`.
- The committed `Cargo.lock:117-118` resolves 0.6.2.
- The sibling checkout is 0.7.0 (`9c64d5d89`).

INFERENCE: a FrankenSim build resolves whatever the sibling `../asupersync` checkout holds at build time. Any FrankenOilRefining crate that pulls in `fs-exec` inherits that ambiguity.

### 1.2 Plans and their status

| Document | Status line | Notes |
|---|---|---|
| `COMPREHENSIVE_PLAN_FOR_FRANKENSIM.md` | line 3, superseded by the convergence epic | Line 387: compressible flow is "not started"; `fs-thermochem` gives "0-D gas state only". This is stale relative to the code; see §3. |
| `COMPREHENSIVE_ADDENDUM_TO_FRANKENSIM_PLAN.md` | superseded | `:557-559` and README `:574/:884` describe the ASME V&V 10/20/40 crosswalk (`fs-crosswalk`). |
| `COMPREHENSIVE_PLAN_TO_EXTEND_FRANKENSIM_TO_NEW_DOMAINS.md` | line 3, superseded by the convergence epic | This is the domain-extension doctrine (§1.4–§1.6 below). |
| `COMPREHENSIVE_BRIDGE_PLAN_FOR_FRANKENSIM.md` | "superseded as the active execution plan by convergence epic `frankensim-rc-1109-root-3gc12`" (line 3) | September 2026. Its "convergence before breadth" diagnosis ("most of it is breadth on side surfaces… committed without being compiled") is the origin of today's operating rules. |
| `COMPREHENSIVE_PLAN_FOR_COMMERCIAL_KITCHEN_DIGITAL_TWINS.md` | active domain plan | **This is the closest precedent for a new industrial domain**; see §1.6. |

FACT: `AGENTS.md:233-330` holds the "Operating Rules From The 2026-11-09 Review", which bind every agent writing to `main`:
1. **Compose, do not enumerate** (`:238-264`). New coupled capability may land only as:
   - a Component behind `fs-ports`;
   - a connection or interface law built from cards; or
   - a description plus an oracle test.

   No new `*_with_*` entry points are allowed. `xtask check-enumeration` compares counts in `fs-couple` and `fs-material` against `enumeration-ratchet.json`, and a count "may not rise". Until the Component contract freezes at v1, accepted work is limited to the menu on bead `frankensim-rc-1109-root-3gc12.8.3`: compile repairs, Components for existing owners, adapters, kernel slices, **card data**, and oracle tests.
2. **Behaviour is computed, never put in** (`:266-279`). Any fitted value must be named as fitted in its card.
3. **Uncompiled source does not land** (`:281-296`). Data a test reads counts as source.
4. **No write-back of a partial read** of large files (`:298-312`). This matters to any agent that might patch FrankenSim.

INFERENCE: until RECONV completes, FrankenSim will accept card data, adapters and Components far more readily than new solver families. Upstream asks from FrankenOilRefining should be shaped as card data or as an adapter or Component for an existing owner.

### 1.3 Layers and evidence doctrine

**Layers.** FACT, extension plan crate atlas `:975-1052`: UTIL, L0–L6, TOOL. Each crate has one `CONTRACT.md`. `xtask` gates enforce layering. Ambition tags are [S] (standard), [F] (frontier) and [M] (moonshot).

**Evidence colours.** FACT, `fs-evidence/src/color.rs:209-235`: `Color::{Verified{lo,hi}, Validated{regime,dataset}, Estimated{estimator,dispersion}}`. Composition never promotes a colour.

**Numerical kinds.** FACT, `fs-evidence/src/lib.rs:183-194`: `NumericalKind::{Exact, Enclosure, Estimate, NoClaim}`. `NoClaim` is "infinite band, everything downstream inherits the refusal".

**Claim classes.** FACT, `fs-evidence/src/claim_class.rs` enumerates the kinds of claim a result may support. Examples are `RootOrEventTime`, `ConservedQuantity`, `LocalStability`, `LongHorizonMeanLoad`, `DutyCycleReliability` and `ExactLongChaoticTrajectory`.

**Doctrine D1–D12.** FACT, extension plan `:200-286`. The items that bear on refining:
- **D2:** a typed constitutive graph. This became the `LawNode` / `NodeFactory` / `LawRegistry` in `fs-material/src/graph.rs:178, :986, :1006`.
- **D6:** correlations are `Validated` or `Estimated` and are never promoted by verification. Riazi–Daubert, Lee–Kesler, Nelson curves and API correlations are all D6 objects.
- **D7:** reduced fidelity is a lane, not a fallback. Lumped refinery models are legitimate lanes.
- **D8:** adjoint-or-excuse. A design or optimisation path must provide a gradient or declare why it does not.
- **D9:** verification is not validation.
- **D10:** ageing and corrosion are *state*, not parameters. This is directly relevant to fouling, coking and corrosion allowance.
- **D12:** one research bet per proof lane.
- Products P4 and P5 are at `:81-82`.

### 1.4 Determinism classes

FACT, `docs/DETERMINISM_CLASSES.md:14-16`:
- `Deterministic`: bit-identical across runs, worker counts, build modes **and ISAs**.
- `DeterministicPerIsa`: bit-identical on one ISA only. The contract must say "same-ISA".
- `Fast`: tolerance envelopes only.

FACT, `fs-thermochem/CONTRACT.md:2545-2593`: "fixed-order deterministic for identical inputs under the same compiled arithmetic target", covered by a G5 replay test. Its no-claims list (`:2742-2785`) includes "cross-ISA bit stability before retained G5 evidence exists" (`:2775`).

INFERENCE: a FrankenOilRefining gym can promise exact replay only per target triple. Episode logs must record the target and toolchain, and golden hashes must be kept per ISA.

### 1.5 The matdb doctrine (extension plan §5.10)

FACT, extension plan `:1771-1875`:
- The database is immutable and typed, and every property claim carries provenance, a validity domain and an uncertainty meaning.
- The planned property vocabulary includes **flash point and fire point** and **EOS parameters** (`:1823-1828`).
- "Runtime consumes only normalised packs" (`:1871`). TSV sources are compiled offline; simulations read binary packs.

FACT, `docs/MATERIAL_DATA_EXPANSION_PLAN.md:325` ("Define completeness by the calculation") and `:393-400` ("What counts as delivery"):
- A material is "complete" when a named calculation can run.
- Delivery means:
  1. source identity, condition, units, validity and uncertainty preserved in static files;
  2. compiled and ingested with the existing pack and store tooling;
  3. an existing physical consumer runs a material-dependent check;
  4. coverage reported by material, use case and operating domain.
- Consumer requirement sets, not material-name counts, are the progress measure.

INFERENCE: this is the right acceptance bar for FrankenOilRefining's own packs as well.

### 1.6 Domain-extension rules

**Ownership.** FACT, extension plan `:1007-1013`: one owner per concept. Cross-domain physics extends the existing owner and does not fork a domain copy.
- `fs-thermochem`'s scope (`:1027`) covers species, EOS, equilibrium, kinetics and transport.
- Corrosion "extends `fs-material` first" (`:1037`).
- §5.8 (`:1670-1736`) sets gas and thermochemistry tiers.
- Appendix B begins at `:2807`.

**Kitchen precedent.** FACT, kitchen plan `:66-67`:
- "**Zero code may be added to `crates/fs-couple/src` or `crates/fs-material/src`**".
- "**Zero kitchen-named physics crates** … every L3 physics crate … is 100% domain-general."

Domain data lives in `data/matdb/kitchen-v1/` (FACT, `:127`, `:237`, `:703`). Multi-parameter cards "MUST target `constitutive-v1`", because "`kinetics-v1` is strictly 2-param first-order Arrhenius and `species-v1` is ideal-gas only" (FACT, `:127`). The kitchen effort was allowed exactly two new domain-general L3 crates, `fs-porous` and `fs-multiphase` (FACT, `:714`, `:727`).

INFERENCE: under FrankenSim's own rules, a refining effort *inside* FrankenSim would be held to the same constraints:
- no `fs-refinery`, `fs-crude` or `fs-fcc` crates;
- no code in `fs-material` or `fs-couple`;
- refining data under a `data/matdb/<domain>-v1/` tree;
- domain-general owners extended only via card data, Components or adapters.

Because FrankenOilRefining is a *separate* project that must not modify FrankenSim, the same rules translate into one split. Domain-general mechanisms are upstream *asks*. Everything domain-specific is downstream by construction.

### 1.7 Refining-adjacent mentions in FrankenSim

- FACT: flash and fire point, and EOS parameters, appear in the planned matdb vocabulary (`:1823-1828`). These are planned names, not populated data.
- FACT: corrosion and ageing are doctrine-level state (D10) and an fs-material extension point (`:1037`). No corrosion model exists in code. `rg -il corrosion crates --type rust` finds only `fs-govern/src/traceability.rs:1582,1588` (traceability text), `fs-thermochem/src/stoichiometry/electrolysis.rs:12` (a disclaimer), `fs-material/src/liquid.rs` and `fs-vmanifest/src/i06.rs`.
- FACT: the ASME V&V 10/20/40 crosswalk exists as `fs-crosswalk` (UTIL). This is evidence bookkeeping, not ASME VIII or B31.3 design-code checking.
- FACT: `rg -il 'distillation|fenske|underwood|gilliland|murphree|reboiler'` finds nothing process-related. The closest analogue is `fs-material/src/solvent_extraction/countercurrent.rs`, which implements single-solute ideal countercurrent stages and cites McCabe–Thiele (mining solvent extraction).
- FACT: there are no API 530/571/579/581/941, Nelson curve, sulfidation, naphthenic-acid, Larson–Miller or Barlow matches in any `.rs` file.

### 1.8 Registries

- **`capability-maturity.json`** (FACT): 27 capabilities: L1 10, L2 17, L3–L5 0. Conduction was demoted from L3 to L2 on 2026-11-24 (`7e7816d19c`). None covers matdb, thermochem, gas or vessels.

  INFERENCE: none of the pieces FrankenOilRefining would lean on has a registered maturity above "exists and is tested". Treat their outputs as `Estimated` or `Validated`-at-most, never as qualified.
- **`schema-policy.json`** (FACT, keys `doctrine`, `accretion_scope`, `frozen`, `not_promised`, `ratified`):
  - The doctrine lives in `docs/SCHEMA_POLICY.md`.
  - `accretion_scope` includes `fs-matdb`.
  - `frozen` contains `matdb.pack` at version **8**. Its lockstep constants are `MATDB_PACK_SCHEMA_VERSION=1` through `MATDB_STRESS_PACK_SCHEMA_VERSION=7` (`fs-matdb/src/pack.rs`), `SPECIES_PACK_SCHEMA_VERSION=1`, `INTERFACE_PACK_SCHEMA_VERSION=1`, `MODEL_PACK_SCHEMA_VERSION=1`, `MATERIAL_CARD_PACK_SCHEMA_VERSION=1` and `MATERIAL_CARD_MODEL_PACK_SCHEMA_VERSION=2`.
  - It also freezes `project.fsim` v17, `package.format` v9, `ledger.schema` v20 and `scenario.kitchen` v1.

  INFERENCE: matdb pack formats are an accretion-only frozen surface. Packs FrankenOilRefining compiles today should remain readable by later FrankenSim revisions. Readers must still check schema versions.
- **`identity-schemas.json`** (FACT): 105 registered identities, including `fs-matdb:canonical-parameter-block` and `fs-matdb:property-usage-receipt`. These are byte-schema fingerprints for content hashes.
- **Suite health** (FACT): `suite-receipt.json` (last modified `7115a1b63c`, 2026-10-15) records a run on 2026-08-01 against `88b18883` (dirty), `aarch64-apple-darwin`, status `not-green`: 7,621 passed, 95 failed, 38 ignored, 3 build failures, 95 unexpected red. `suite-known-red.json` has 0 entries.

  INFERENCE: there is no current whole-workspace green evidence. FrankenOilRefining must run the specific tests of every crate it pins, at the pinned revision, on its own builder.

---

## 2. The materials database in depth

### 2.1 Crates and their roles

| Component | Layer | Facts | Role |
|---|---|---|---|
| `fs-matdb` | L1 | 14,678 LOC, about 160 tests. Dependencies: `fs-blake3`, `fs-evidence`, `fs-ivl`, `fs-qty`; closure 6; Cx-free. | Types, claims, cards, pack codecs, query. Module doc `lib.rs:1-24`: "immutable, typed, provenance-complete". |
| `xtask matdb-pack` / `matdb-catalog` | TOOL | `xtask/src/matdb_pack.rs` is 8,951 lines, plus `matdb_pack/{catalog,constitutive,surface}.rs`. Dispatch is `xtask/src/main.rs:8571-8583`. | TSV source compiler, at compiler semantics version 13. |
| `fs-matdb-store` | L6 | Dependencies: `fs-blake3`, `fs-matdb`, `fs-material`, `fsqlite` (path); closure 41, **including `fs-exec`**. Architecture doc at `lib.rs:1-31`. | Corpus ingestion, sealing, discovery and evaluation over fsqlite. |
| `fs-material` | L3 | 633,693 LOC | The consumer of claims and cards via its constitutive graph. |
| `fs-mbd-material` | L3 | — | Mass properties from material cards, for multibody dynamics. |
| `data/matdb/` | data | `seed-v1/` (873 manifests), `kitchen-v1/` (118), `textile-examples/` (0) | TSV sources only. Packs are build outputs. |

### 2.2 Identity and keying (the exact scheme)

**Named material state.** FACT, `fs-matdb/src/cards.rs:428-437`:

```rust
pub struct MaterialStateId {
    pub chemistry: String,   // grade designation, e.g. "AA6061"
    pub phase: String,       // microstructural family, e.g. "wrought"
    pub process: String,     // temper/process, e.g. "T6"
    pub revision: u32,       // advances only through MaterialCard::supersede
}
```

- `Display` renders it as `chemistry/phase/process rev N` (`:440-447`).
- The doc comment is explicit: "AA6061" is not a material state; "AA6061, wrought FCC matrix, T6, revision 3" is.
- FACT: `MaterialCard::assemble` (`:602`) validates the claims and model cards and checks `revision == 0`. `supersede` (`:631`) requires the same chemistry, phase and process, sets `revision + 1`, and binds the predecessor's content hash.
- FACT: I found no syntactic validation of the three string components in `assemble`.

INFERENCE: the components are free text. `/` inside a component would make the `Display` form ambiguous. Colons are admissible.

**Where the state is bound.** FACT, `xtask/src/matdb_pack.rs:819-860`, `:883-895`: a `MaterialStateId` is attached only at compile time, via `--material-state CHEMISTRY PHASE PROCESS REVISION`. That turns a claim pack (`FSMATPK`) into a material-card pack (`FSMCDPK`). The flag is refused for interface, model and species artifacts. Without the flag, the only identity is the manifest's `pack_id`.

FACT, `fs-matdb/src/material_pack.rs:5`: `pack_id` is free text, not a `MaterialStateId`.

**Property key.** FACT, `fs-matdb/src/lib.rs:581-587`:
- `PropertyKey{ name, QuantitySpec, optional hardness-test and tensor contexts }`, with constructors `new` (`:593`), `with_quantity` (`:607`) and `with_hardness_test` (`:621`).
- Names are the raw manifest property tokens, e.g. `density`, `thermal_conductivity`, `specific_heat_capacity`.
- FACT: `ClaimSet` (`:1194`) indexes claims by `by_key: BTreeMap<String, Vec<ClaimId>>`, keyed by the property-name string. `insert_claim` (`:1287`) is append-only.

**Content identities.** FACT:
- `ClaimId` and `ObservationId` are BLAKE3 content hashes over canonical byte encodings.
- The encodings are fingerprinted in `identity-schemas.json`; `fs-matdb:canonical-parameter-block` is the model-card side.
- The corpus digest domain is `org.frankensim.fs-matdb-store.corpus.v2` (`fs-matdb-store/src/lib.rs`).

**Namespaces.** FACT: there is no namespace mechanism in `fs-matdb`. The store keeps pack ids in one unique namespace (`fs-matdb-store/src/lib.rs:245`). A second ingest of the same `pack_id` fails with `StoreError::DuplicatePack` (`:513`, `:1045`, `:1076`; CONTRACT `:44`).

INFERENCE: two projects that both mint `carbon-steel-a516-70` would collide at ingest. The only defence is a pack-id prefix convention, such as franken_chemistry's `fchem-` (§6.2).

**Species identity.** FACT, `fs-qty/src/chemistry.rs:90` (`SpeciesId`) and `:197-230` (`validate_general_id`):
- at most 128 bytes;
- the first byte must be ASCII alphanumeric;
- later bytes are alphanumerics or `_ + - . ( ) [ ]`;
- **no `:` or `/`**.

Element and charge conservation use exact `i128` arithmetic.

INFERENCE: any identifier scheme that must double as a `SpeciesId` (for example a pseudo-component `PC-NBP-450K-SG0.82`) must avoid colons and slashes. franken_chemistry's `fchem:<kind>:<hex64>` form (§6.2) is legal as a `MaterialStateId` component but **not** as a `SpeciesId`.

### 2.3 Claim schema

FACT, `fs-matdb/src/lib.rs`:
- `Provenance{source, license, artifact}` (`:739-761`). An empty licence is refused.
- `ObservationDataset{specimen, method: String, artifact, caveats, provenance}` (`:779`). The method is a free string.
- `PropertyValue::{Scalar, Curve, Surface2D}` (`:823`). A curve is a 1-D tabulation over one declared axis. A `Surface2D` is a 2-D table.
- `UncertaintyModel::{Unstated, HalfWidth, RelativeHalfWidth}` (`:946`).
- `InterpolationPolicy::{LinearInside, ConstantWithinValidity, TabulatedOnly}` (`:1010`).
- `PropertyClaim{key, value, validity: ValidityDomain, uncertainty, interpolation, observations, provenance}` (`:1024`). The validity domain is a box over named axes, e.g. `temperature [294.15, 1255.15] K`, plus categorical 0/1 axes such as `source_specimens_matched [0,0]`.

**Evidence honesty.** FACT, `query.rs:1478` (`honest_certificates`): an `Unstated` uncertainty maps to `NumericalKind::NoClaim`, and half-widths map to `Estimate`. A database value never becomes `Verified`.

INFERENCE: refinery KPIs computed from matdb properties with unstated uncertainty inherit `NoClaim` under FrankenSim's algebra. A gym reward built on them must either accept `NoClaim` bands or carry FrankenOilRefining-side uncertainty.

### 2.4 Constitutive model cards

FACT, `fs-matdb/src/cards.rs:40-90`:
- `MATDB_SCHEMA_VERSION = 1` (`:40`).
- `LawId` (`:46`).
- `ConstitutiveModelCard{ law, law_version, parameters: BTreeMap<String, LawParameter{value, dims}>, state_schema_version, initial_state, validity, sources, provenance }`.

**There is no per-parameter uncertainty field.** INFERENCE: every PR, kinetic or correlation parameter set stored as a model card has no machine-readable uncertainty. Uncertainty can only appear in prose, or as a separate claim pack keyed to the same parameters.

**Worked example.** FACT, `data/matdb/kitchen-v1/gases/lpg-propane-pr-eos/` with `manifest.tsv` (v1) and `constitutive.tsv`:

```
frankensim.constitutive-source.v1
model      pr_eos  peng-robinson-pure  1  0  zero  bounded
parameter  pr_eos  critical_temperature   369.89        K
parameter  pr_eos  critical_pressure      4251200       Pa
parameter  pr_eos  acentric_factor        0.1521        1
parameter  pr_eos  molar_mass             0.0440956     kg/mol
parameter  pr_eos  peneloux_volume_shift  -4.739282e-06 m^3/mol
parameter  pr_eos  normal_boiling_point   231.04        K
parameter  pr_eos  lhv_mass / hhv_mass / sigma_lj / eps_over_kb ...
validity   pr_eos  T  200 2500 K
validity   pr_eos  P  10000 5000000 Pa
```

**Important gap.** FACT: `rg '"peng-robinson-pure"' crates xtask` finds only `crates/fs-matdb/tests/kitchen_v1_packs.rs:953`. No runtime adapter reads this card into `fs_thermochem::eos::PengRobinsonComponentV1`. FACT: `fs-material/src/thermochemical_gas/nonideal.rs:42, :98-99` takes critical constants from a caller-supplied binding struct, and tests hard-code them (`:477-483`, `:537`).

INFERENCE: the "EOS parameters in matdb" path exists only as storage. A card-to-EOS adapter is missing and is the obvious first piece of a FrankenOilRefining thermo bridge (§8).

### 2.5 Source grammar (what a downstream author writes)

FACT: the grammar is documented at `xtask/src/matdb_pack.rs:1-44`. Manifest header versions `frankensim.matdb-manifest.v1` … `v9` are parsed at `:111-119`. A manifest is a tab-separated key/value file. Real example, `data/matdb/seed-v1/inconel-625-special-metals-2013/manifest.tsv`:

```
frankensim.matdb-manifest.v3
pack_id         inconel-625-special-metals-2013
redistribution  permitted   <scope statement>
citation        Special Metals Corporation, INCONEL alloy 625, Aug 2013 ... <URL>
license         Attributed-Numerical-Facts-Only-No-Source-Document-License
source          special-metals-reference  properties.tsv  material-tsv-v1
property        thermal_conductivity  thermal-conductivity  thermal-conductivity
property        specific_heat_capacity specific-heat-capacity dimensional
axis            temperature  temperature  absolute-temperature
axis            source_specimens_matched  source-specimens-matched  dimensional
...
```

The source file (`properties.tsv`, header `frankensim.matdb-source.v1`) has row kinds `observation`, `scalar`, `curve`, `sample`, `uncertainty` and `validity`. For example:

```
scalar       density   density,alloy-reference   density   8440   kg/m3   constant
uncertainty  density   unstated  - - - -
validity     density   temperature   294.15  294.15  K
curve        heat-capacity  heat-capacity,alloy-reference  specific_heat_capacity  temperature  K  J/kg/K  294.15:410,366.15:427,...,1255.15:645  linear
```

**Quantity kinds.** FACT, `matdb_pack.rs:1460-1475` plus `fs-qty/src/semantic.rs` `from_material_convention_name`: `dimensional`, `absolute-temperature`, `temperature-difference`, `pressure`, `energy`, `torque`, `thermal-conductivity`, `cyclic-frequency`/`angular-frequency`, `moisture-*`, `relative-humidity`, `hardness-*`, `indentation-hardness`, `attenuation-*` and `optical-extinction-coefficient`. Most properties are `dimensional` with a unit string.

**Profiles.** FACT: one output artifact may contain only one source profile (`matdb_pack.rs`, `mixed_source_profiles`), and v2+ declarations apply only to material and interface sources. The profiles are:

| Profile | Meaning |
|---|---|
| `material-tsv-v1` | property claims |
| `interface-tsv-v1` | interface claims |
| `contact-tsv-v1` | contact claims |
| `nasa9-v1` | NASA-9 polynomials |
| `species-v1` | one gas/ideal-gas association |
| `kinetics-v1` | exactly one first-order reaction, `k = A·exp(−T_a/T)` |
| `constitutive-v1` | up to 128 parameters and 32 validity axes |

**CLI.** FACT, `matdb_pack.rs:875-980` and `:1029-1032`: `--manifest`, `--out`, `--material-state C P PR REV` and `--source-inputs`. **Absolute paths are accepted** (`if path.is_absolute()`, `:1029`).

INFERENCE: a downstream project can compile manifests held in its own tree. The `matdb-catalog` command, however, is hard-coded to `data/matdb/seed-v1` (`matdb_pack/catalog.rs:365`), so downstream corpora cannot be searched with it.

### 2.6 Packs, codecs and versions

FACT:

| Magic | File:line | Contents |
|---|---|---|
| `FSMATPK` | `pack.rs:38` | normalised claim set |
| `FSMCDPK` | `material_pack.rs:33` | material card: claim set plus `MaterialStateId` plus models |
| `FSINTPK` | `interface_pack.rs:22` | interface claims |
| `FSMODPK` | `model_pack.rs:26` | constitutive model cards |

Receipts are `FSMATUR`, U3 and U4. The pack schema constants are listed in §1.8. Each pack's bytes are re-admitted after writing (`verify_bytes`, `matdb_pack.rs:849-851`).

### 2.7 Query and usage receipts

FACT, `fs-matdb/src/query.rs`:
- `QueryPoint` (`:223`).
- `SelectionPolicy::{SingleClaimOnly, PreferObservationBacked}` (`:310`).
- `PropertySample` (`:486`).
- `PropertyUsageReceipt` (`:506`, v2/v3), a byte-fingerprinted identity.
- `MaterialAnswer` (`:1342`).
- Entry points `query_envelope` (`:1522`), `query` (`:1729`), `query_typed` (`:1743`) and `query_pinned_typed` (`:1760`).
- `material_answer` (`:1971-2010`) builds a provenance prefix from the first 8 bytes of the hash (`:1990-1992`).

A query outside a claim's validity box refuses; it does not extrapolate.

INFERENCE: a gym agent that pushes a heater tube past a curve's 1,255 K upper bound gets a refusal, not a number. FrankenOilRefining must treat refusals as first-class episode events and not swallow them.

### 2.8 Store and sealed corpora

FACT, `fs-matdb-store/src/lib.rs`:
- `open` (`:965`), `ingest_bundle` (`:1033`), `seal_corpus` (`:1198`), `require_sealed` (`:1215`), `evaluate` (`:1532`) and `discover` (`:1597`).
- `PackKind` has 5 variants (`:56`).
- Sealing produces a corpus digest. Consumers can require a specific sealed digest, and changes surface as `CorpusChanged`.

INFERENCE: sealing is exactly what a gym needs for reproducible episodes ("this episode used corpus digest X"). The store, however, depends on `fs-material` and `fs-exec` (closure 41), so it belongs in the worker tier, not the in-process tier.

### 2.9 Contents by family

FACT, counts from commands at HEAD (method in Appendix A):

| Measure | Value |
|---|---|
| Manifests | seed-v1 873 (923 directory entries, including `.md` notes), kitchen-v1 118, textile-examples 0; **991 total** |
| Manifest versions | v1 346, v3 637, v5 3, v6 1, v9 4 |
| Source profiles (by source line) | material-tsv 814, constitutive 116, interface 35, species 12, nasa9 8, contact 6, **kinetics-v1 0** |
| seed-v1 rows | scalar 5,611, curve 746, sample 37, observation 2,735, uncertainty 6,397, validity 30,856 |
| kitchen-v1 rows | parameter 2,466, model 208 |
| Distinct raw property names (seed-v1) | 2,023. Top: density 340, thermal_conductivity 263, Cp 211, hf 123, gf 109, s0 104 |
| Redistribution | 991 of 991 `permitted` |

Family counts from a name heuristic, which is **rough**: a bundle can be multi-family, and "other" is large.

| Family | Bundles | Refining relevance |
|---|---|---|
| Wood / bio | 105 | none |
| Mining thermochemistry (JANAF/NBS/USGS) | 75 | Gibbs and enthalpy data for S, SO2, SO3, H2SO4; useful for SRU/Claus and acid plants |
| Polymers | 63 | seals and liners, low |
| Aqueous ions | 61 | sour-water and amine chemistry, partial (H2S(aq), NH3(aq), HCN(aq), HS⁻) |
| Other metals | 61 | low |
| Carbon / alloy steel | 20 | carbon-steel-cast-c033, A36, 1018, A572, AISI 1045/4140/4130; Fe-2.25/5/9Ni |
| Stainless | 15 | 304/304L/310/316/316L/347/1.4401/1.4404 |
| Nickel alloys | 12 | Inconel 625 (`inconel-625-special-metals-2013`), 718, X750, Monel 400, Ni 200/201; Hastelloy X only as a contact-interface card |
| Other | 245 | mixed |

**Present and refining-relevant** (FACT, directory names plus spot reads):
- Materials: zirconium 702/705, cupronickel C70600, brasses; alumina AD96/AD995 and α-alumina Shomate caloric; calcium-silicate board, mineral wool, Pyrogel, rigid PU foam insulation.
- Gases: methane (species and NASA-9), N2, O2, Ar, He, CO2, CO, SF6, water vapour, air, plus transport bundles.
- Water: IAPWS SR6-08 liquid.
- Sulfur: SO2 and SO3 gas, H2SO4 liquid, H2S(aq), orthorhombic S.
- Fuels and oils: isooctane flame speed (NACA TN-2680), Shell S2 heat-transfer oil, glycols; kitchen cooking oils (`kitchen-v1/oils/`, 8 bundles).
- Hydrocarbons: kitchen-v1 Peng–Robinson and species cards for propane and n-butane (`kitchen-v1/gases/lpg-*`), plus refrigerants including R-290.

**Absent** (FACT, negative name search at HEAD):
- Cr-Mo steels: 1¼Cr-½Mo, 2¼Cr-1Mo, 5Cr, 9Cr, P91.
- Carbon steel product forms: A106, A516, A285, A387.
- Other alloys: 321, 410/405 stainless, Alloy 825, 800H/HT, C-276 bulk, duplex 2205/2507, HK-40, HP-modified cast tubes.
- Refractory castables, firebrick, ceramic fibre.
- Catalysts and supports: zeolite Y/ZSM-5, γ-alumina extrudates, CoMo, NiMo, Pt-Re.
- An H2 gas species bundle; C2 and above alkanes except propane and n-butane; aromatics; olefins.
- Crude oils, assays, petroleum fractions, coke, asphalt or bitumen.
- Amines (MEA/DEA/MDEA) and caustic.
- Any kinetics-v1 pack.

**Stale inventory.** FACT: `docs/MATERIAL_DATA_INVENTORY.md:166` still says "183 bundles". The inventory document is not a reliable count.

### 2.10 Temperature dependence

FACT: temperature dependence is carried by `Curve` claims over an `absolute-temperature` axis, by `Surface2D` (e.g. temperature × pressure or frequency), by NASA-9 polynomials (`nasa9-v1`), and by model cards whose validity boxes declare T and P ranges.

Interpolation is per claim (`LinearInside`, etc.), and outside the box the query refuses. Example: Inconel 625 `k(T)` and `Cp(T)` cover 294–1255 K, with uncertainty `unstated`.

INFERENCE: high-temperature refinery service, such as heater tubes at 900–1,100 K and FCC regenerators at about 1,000 K, is inside the range for the few alloys present. Creep-rupture data (Larson–Miller) is absent for all of them.

### 2.11 Licensing

FACT, licence field distribution over 991 manifests:

| Licence | Manifests |
|---|---|
| `Attributed-Numerical-Facts-Only-No-Source-Document-License` | 461 |
| US Government public use | 112 |
| Published scientific facts, attribution retained | 103 |
| CC0 USDA | 76 |
| NIST public information | 55 |
| CC-BY-4.0 variants | about 90 |
| NASA NTRS | 27 |
| Other | remainder |

FACT: `fs-matdb/CONTRACT.md:1330` notes that some retained CC BY-NC-ND terms "do not grant commercial or adaptation rights".

INFERENCE: refining data (API Technical Data Book, API 941, ASME II-D, vendor catalyst sheets, crude assays from majors) is mostly **not** freely redistributable. FrankenOilRefining's packs need the same honest licence field and a licence tier policy (see franken_chemistry §4.5), and may need private, non-redistributed packs.

### 2.12 Extending the matdb without forking

**Works today** (FACT plus INFERENCE):
1. Author manifests and sources in FrankenOilRefining's tree, e.g. `franken_oil_refining/data/matdb/refining-v1/<pack-id>/manifest.tsv`, in the real TSV grammar (§2.5). Use `material-tsv-v1` for property claims and `constitutive-v1` for EOS, kinetic and correlation parameter sets.
2. Compile with the pinned FrankenSim `xtask`, e.g. `cargo run -p xtask -- matdb-pack --manifest /abs/... --out /abs/...`. Absolute paths are accepted (`matdb_pack.rs:1029`). Run it in a **separate clone at the pinned rev, with `CARGO_TARGET_DIR` outside the FrankenSim tree**, never in the owner's dirty live checkout.
3. Add `--material-state` when a material card (`FSMCDPK`) is wanted.
4. Read packs in-process with `fs-matdb` codecs (Cx-free), or ingest and seal them with `fs-matdb-store` in the worker.

**Does not work, or is missing** (FACT):
- `matdb-catalog` is seed-v1-only (`catalog.rs:365`).
- There is no namespace or ownership of pack ids, only uniqueness (`DuplicatePack`).
- There is no uncertainty on model-card parameters.
- `kinetics-v1` holds one first-order reaction per pack.
- `species-v1` is ideal-gas only.
- No adapter reads a PR card into `PengRobinsonComponentV1`.

**Anti-pattern seen in mining.** FACT: franken_mining's `fmine-materials/src/corpus.rs:230-290` emits JSON labelled `"frankensim.matdb-manifest.v1"` and seals it with SHA-256 (`:374`). Real manifests are TSV, with the header line `frankensim.matdb-manifest.vN` and BLAKE3 identities.

INFERENCE: those files would be refused by `xtask matdb-pack`. FrankenOilRefining must test its emitter by **actually compiling** the emitted files with the pinned `xtask` in CI. Matching the label is not enough.

---

## 3. fs-thermochem in depth

### 3.1 Shape

FACT:
- L1; about 113,871 LOC; 907 `#[test]` functions, mostly unit tests, plus 4 integration files (`heat_capacity.rs`, `nrtl_uniquac_sorption.rs`, `peng_robinson_refrigerants.rs`, `proximate_choi_okos.rs`).
- `CONTRACT.md` is 4,636 lines.
- Dependencies: `fs-math`, `fs-matdb`, `fs-qty`. Closure 7 `fs-*` crates. **Neither asupersync nor `fs-exec`.**
- `#![forbid(unsafe_code)]`.
- `lib.rs:1-21` lists the modules and re-exports.
- 206 commits since 2026-10-28.

**Bounded capacities** (FACT, `pub const MAX_*`):

| Capacity | Limit | Location |
|---|---|---|
| PR components | 64 | `eos/peng_robinson.rs:31` |
| Gibbs-equilibrium species | 128 | `equilibrium/composition.rs:48` |
| Kinetic reactions | 512 | `kinetics.rs:51` |
| Wilke gas components | 128 | `transport.rs:29` |
| Kinetic-theory transport species | 128 | `transport/kinetic.rs:35` |
| Frozen ideal-gas mixture | 128 | `mixture.rs:26` |
| Stoichiometry species / reactions | 256 / 256 | `stoichiometry.rs:33-34` |
| Solubility caloric components | 64 | `solution/solubility/caloric.rs:30` |

INFERENCE: 64 PR components is enough for a lumped refinery stream: about 10–15 light ends, 30–40 pseudo-components and a few heteroatom carriers. It is tight for detailed naphtha PIONA (100+ species) and for "molecule-based" reactor models, which need hundreds to thousands of species.

### 3.2 Cubic EOS

FACT, `eos/peng_robinson.rs` (2,028 lines; the `eos/` tree totals 8,863), CONTRACT `:3736-3830`:
- **Inputs.** Each component carries caller-supplied Tc, Pc, ω and molar mass. "No critical property, interaction coefficient or phase identity is inferred from a species name." An optional symmetric kij matrix provides classical quadratic mixing. Up to 64 components.
- **PT evaluation.** Keeps every real cubic root with `Z>B`. Returns molar volume, density, residual Gibbs and per-component ln φ. The caller selects the smallest, largest or minimum-Gibbs root. "No root clipping, van-der-Waals loop smoothing, phase lever rule or critical-region regularization."
- **Density-coordinate evaluation.** `evaluate_density_temperature` and `evaluate_density_caloric` provide residual U, H, S and Cv and pressure derivatives. They refuse mechanical instability.
- **Péneloux volume translation.** FACT: the integration test `peng_robinson_refrigerants.rs:115` shows Péneloux improving liquid density against NIST for R-134a, R-290 and R-744, and `:467` shows the zeotropic glide of five-component R-448A.
- **α-function.** PR76 κ only (`:379`, `:1452`). No PR78 high-ω branch, Twu, Mathias–Copeman or Soave–Redlich–Kwong.
- The evaluator version is 4.

### 3.3 Flash and stability

FACT, CONTRACT `:3738-3765`, `eos/peng_robinson/flash.rs` and `stability.rs`:
- **`stability_pt`** (`stability.rs:130`) runs Michelsen-style tangent-plane searches from liquid-like and vapour-like Wilson seeds.
  - A negative TPD is a concrete instability witness.
  - Two non-negative converged searches are "not a global stability certificate".
  - Iteration exhaustion refuses.
- **`two_phase_flash_pt`** (`flash.rs:132`) runs Wilson start plus Rachford–Rice and can initialise from a TPD witness.
  - It publishes only a non-trivial split with material balance, fugacity equality and no Gibbs increase.
  - "it does not prove stability against a third phase" (`:3754`).
  - Pure-fluid or azeotropic coexistence is outside its scope.
- Both functions have cancellation-aware variants and bounded evaluation counts, and they never publish partial results.
- There are also `phase_screen`, `saturation`, `caloric` and `partial_caloric` modules.

**PH flash.** FACT, a PH (enthalpy-specified) flash lives in **fs-material**, not fs-thermochem: `fs-material/src/thermochemical_gas/nonideal/flash/enthalpy.rs:206` `two_phase_flash_pressure_enthalpy`, and `:241` for the increment form. It is a safeguarded secant over the original PT flash. "its secant is numerical and is never exposed as a mixed heat capacity."

FACT: `fs-gas/src/material/phase_heat_exchanger.rs` builds a steady two-chamber heat exchanger on that PH-increment owner, with phase change and no averaged Cp.

INFERENCE: these are the right primitives for flash drums, condensers and partial vaporisers. Because they live in `fs-material` (633k LOC, ratchet-frozen) and `fs-gas` (closure 34), FrankenOilRefining reaches them only through the worker, or by re-implementing a PH flash on top of fs-thermochem's PT flash in its own bridge, which is about 300 lines (INFERENCE).

**Not available:**
- VLLE or three-phase flash (free water in hydrocarbon systems is routine in refineries);
- `T_bubble`/`T_dew` envelope tracing with critical-point location;
- PS/VT flashes for multicomponent PR (the fs-material equilibrium tree has isochoric and isobaric pure-fluid paths, `nonideal/equilibrium/{isobaric,isochoric}.rs`);
- an EOS-based solid or wax phase.

### 3.4 Gibbs minimisation

FACT: `equilibrium.rs` (3,768 lines) and `equilibrium/composition.rs` minimise G subject to `A n = b`, plus charge balance where declared. They use Newton with a KKT fallback, up to 128 species, and handle ideal-gas and condensed species from NASA-9 or matdb thermochemistry.

INFERENCE: this suits:
- reformer, SMR and Claus furnace equilibrium;
- equilibrium-limited conversion bounds, e.g. isomerisation and dehydrogenation in reforming;
- combustion in fired heaters and FCC regenerators (CO/CO2 split).

It is ideal-gas equilibrium. Non-ideal (PR-fugacity) reactive equilibrium is not offered.

### 3.5 Liquid-solution thermodynamics and the spinodal work

FACT, `solution.rs` (2,613 lines):
- `VaporPressureLawV1` (Antoine/Wagner) at `:1088`.
- `BubblePointV1` at `:1608`, `IsothermalFlashV1` at `:1661`, `ModifiedRaoultVleV1` at `:1690`.
- `solution/nrtl.rs` and `solution/uniquac.rs` (asymmetric activity models, added for the kitchen KM0 work).
- Multicomponent regular solutions with spinodal and stability checks (`solution/stability.rs`) and bounded miscibility-gap discovery (`solution/discovery.rs`). CONTRACT `:684-714` covers multicomponent stability and cites the Michelsen liquid tangent-plane at `:711`.
- **Commit `3e579e7e03` (2026-11-27)** aligned the discovery path's one-trial evaluation budget with the spinodal check, so a single-trial discovery cannot claim more than the spinodal test admits.

INFERENCE: NRTL and UNIQUAC with γ-φ VLE cover amine/water, sour-water stripping (NH3-H2S-H2O is electrolyte, so only partly), sulfolane and glycol extraction, MTBE/TAME and alkylation acid phases, given supplied parameters. **UNIFAC (predictive group contribution) is absent**, so every binary pair needs supplied, sourced parameters.

### 3.6 Kinetics

FACT: elementary reactions; modified Arrhenius; third-body; Lindemann and Troe falloff; reverse rates from detailed balance via thermochemistry; up to 512 reactions. Bundled mechanisms are GRI-Mech 3.0 (53 species, 325 reactions) and an H2/O2 mechanism (10 species, 29 reactions), both transcribed from Cantera 3.2.0. **There is no time integrator in fs-thermochem.** Stiff parcel integration is in `fs-gas` (backward Euler, SDIRK2).

**Absent:**
- surface or heterogeneous kinetics: LHHW, Eley–Rideal, adsorption-inhibition denominators, catalyst-mass-based rates, effectiveness factors;
- catalyst deactivation (coke-on-catalyst, metals);
- lumped pseudo-reaction networks (FCC 4/10-lump, hydrocracking continuous lumping, reforming 20-lump, hydrotreating HDS/HDN orders).

INFERENCE: gas-phase homogeneous kinetics covers fired-heater combustion, the Claus thermal stage and steam-cracker-like pyrolysis if a mechanism is supplied. It does not cover any catalytic refinery reactor.

### 3.7 Transport

FACT: Wilke mixing rule; Maxwell–Stefan; Chapman–Enskog kinetic theory with Lennard-Jones parameters, which the propane PR card carries as `sigma_lj` and `eps_over_kb`.

INFERENCE: this covers gases. Liquid hydrocarbon viscosity and thermal conductivity correlations are absent: Twu, Lohrenz–Bray–Clark, API Procedure 11A4.x, corresponding-states TRAPP. Liquid viscosity is central to refinery hydraulics, HX rating and blending.

### 3.8 Water and steam

FACT: `water/` tree, 9,682 lines: IAPWS-IF97 regions 1–5, region-3 backward and interval enclosures, the SR1-86 melting and sublimation releases, ice, and transport.

INFERENCE: this is a complete steam-system foundation for refinery utilities: boilers, steam turbines, letdown, stripping steam and condensate.

### 3.9 Stoichiometry, aqueous chemistry and solubility

FACT: `stoichiometry/` provides element balance and an acid–base, complexation and precipitation assemblage (`MAX_DISSOCIATIONS=8`, `MAX_FAMILIES=32`, `MAX_SALT_PHASES=8`) and electrolysis bookkeeping. `solution/solubility/` provides solubility calorics. These were built for mining.

INFERENCE: they are partly reusable for sour water (H2S/NH3/CO2 speciation), desalter brine chemistry and caustic treating, given activity data. They are not a full electrolyte EOS (no eNRTL, no Pitzer high ionic strength that I could find).

### 3.10 Determinism and no-claims

FACT, CONTRACT `:2545-2593`:
- Fixed-order deterministic on the same compiled target.
- Mixture pairs are canonicalised by species before every fixed-order sum, so a permutation of the declared inputs gives the same result.
- Logarithms come from the versioned deterministic `fs-math`.
- The mechanical EOS is "one fixed allocation-free scalar tree".

FACT, no-claims `:2742-2785`: no cross-ISA bit stability; no experimental validation of supplied parameters ("this is not experimental validation of its parameters", `:3764`).

### 3.11 Negative findings

FACT: no matches in `fs-thermochem/src` for SRK/Soave, PR78, Lee–Kesler, Riazi, Twu, Watson K, UNIFAC, pseudo-component, TBP or ASTM D86/D2887 distillation conversion, or characterisation.

INFERENCE: everything that turns "a crude assay" into "a set of PR components" must be written downstream or asked for upstream. This is the single most important missing layer for refining.

---

## 4. Other crates and their refining relevance

Closure is the transitive count of `fs-*` crates, computed by my script from `Cargo.toml` files. "Cx" means that `fs-exec` is in the closure; I use this as the asupersync-coupling proxy, because the script ignores target-specific dependencies. Maturity is the code state I observed, not a `capability-maturity.json` level unless stated.

| Crate | Layer, size | Status / key APIs (FACT) | Refining use (INFERENCE) | Cx |
|---|---|---|---|---|
| `fs-qty` | UTIL | `Qty<M,KG,S,K,A,MOL>` (`lib.rs:245`); unit table `parse.rs:233-366` (m g s K A mol N Pa J W V C Wb H Ohm S F T Hz L min h rad deg %, one affine `degC`). **No bar, psi, °F, bbl, lb, ft, BTU, tonne, day.** `CompositionBasis` (`semantic.rs:71`); exact i128 chemistry. Needs nightly `generic_const_exprs`. | Dimensional backbone. Oilfield units must be a FrankenOilRefining I/O layer. | no |
| `fs-evidence` | L0 | colours, `NumericalKind`, `ClaimClass`, V&V model | Gym reward and evidence bookkeeping | no |
| `fs-math`, `fs-ivl`, `fs-blake3`, `fs-rand` | L0/UTIL | deterministic libm, intervals, hashing, RNG | Determinism foundation | no |
| `fs-sparse` | L2, closure 0 | sparse direct and iterative, preconditioners (has an unsafe fma capsule) | Flowsheet Newton Jacobians | no |
| `fs-solver` | L2 | Krylov, Newton, continuation | Equation-oriented flowsheet solve, column MESH | check |
| `fs-time` | L2 | integrators | Dynamic units | check |
| `fs-opt` | L2 | continuous problem IR only | NLP formulation; **no LP/MILP**, so planning LP must come from frankenscipy `fsci-opt` (`linprog.rs`, MILP tests) or downstream | check |
| `fs-material` | L3, 633,693 LOC | constitutive graph (`graph.rs:178/986/1006`); creep (Norton plus Arrhenius); fatigue (rainflow); adsorption (Langmuir); `reaction_flow` (CSTR); `reaction_batch`; separation; `solvent_extraction/countercurrent.rs`; `thermochemical_gas/nonideal` (PR binding, PT/PH flash calorics, isobaric/isochoric pure-fluid storage). **Ratchet-frozen.** 1,332 commits in 30 days. | Creep and fatigue for tubes; CSTR; PH flash. Worker only. | yes |
| `fs-gas` | L3, 225,665 LOC, closure 34 | stiff parcel chemistry (backward Euler, SDIRK2); `equilibrium_flow` (throttle, compressor); nozzles; GRI-30 burner; `material/phase_heat_exchanger.rs`; feature `experimental-euler`; wall exchange with turbulent friction | Fired-heater combustion; throttling valves; compressors; condensing HX. Worker only. | yes |
| `fs-multiphase` | L3, 10,326 LOC | Rohsenow boiling, Zuber CHF, Nusselt condensation, NRTL suppression, PR refrigeration cycle (`cycle.rs`, `condenser_fouling_factor` at `:360`, a **multiplier**), kitchen vessel | Reboiler and condenser heat-transfer correlations; refrigeration (propane chillers, alkylation) | check |
| `fs-porous` | L3 | 1-D ALE reactive porous media | Packed-bed analogue (coke-bed or catalyst-bed sketch) | check |
| `fs-convection` | L2 | `CorrelationCard`; `correlation_catalog()` (`lib.rs:824`); `CorrelationId` (`lib.rs:57-97…`) with Dittus–Boelter, Gnielinski (+developing), Sieder–Tate, Hausen, laminar ducts, Churchill–Bernstein, Churchill–Chu, flat plate; `tube_bank.rs` (Zukauskas, Re 1e3–2e5); `fire.rs` (Heskestad) | Tube-side and shell-side h; convection section of heaters. **The pattern for FrankenOilRefining's own correlation cards.** | check |
| `fs-conduction` | L2 (demoted 2026-11-24), 252 commits in 30 days | P1 FEM, radiation enclosure, layered, lumped, transient | Heater radiant section; refractory-lined walls; insulation heat loss | yes |
| `fs-thermal` | L3 | enthalpy timeline | Storage and latent-heat bookkeeping | check |
| `fs-airflow` | L3, closure 70 | pipe and fan networks (`graph.rs`: `ΔP = AQ + BQ\|Q\|`, Colebrook); Churchill (1977) friction (`…/hydraulic/churchill.rs`); thermal transport on graphs | Single-phase incompressible hydraulic networks (cooling water, utility headers). No two-phase. | yes |
| `fs-flux` | L3 | 2-D BDM Navier–Stokes; compressible module | Detailed CFD, out of scope for a plant gym | yes |
| `fs-tribo` | L3 | Archard, Stribeck, rolling loss | Rotating-equipment wear (pumps, compressors), niche | check |
| `fs-system` | L4 | composition kernel with energy, entropy and stream-mass ledgers; lumped elements (`elements.rs`) for mechanical, rotational, electrical and thermal domains | **The integration contract** a flowsheet Component would implement under rule 1 | yes |
| `fs-ports` | L4 | `PortKind` (`lib.rs:52`), `StreamPort` (`:1714`), `StreamConstituentFlow` (`:729`), `ChemicalEnergyAccounting` (`:1022`) | Stream port vocabulary; the model for FrankenOilRefining's stream type | check |
| `fs-uq` | L4 | KL, PCE, MLMC, Sobol, copulas | Crude-quality and price uncertainty, sensitivity | check |
| `fs-voi`, `fs-schedule-e2e` | L4 | VOI (closure 5); makespan plus VOI (closure 7) | Inspection planning (RBI value of information); turnaround scheduling | no |
| `fs-bo`, `fs-dfo`, `fs-constraint`, `fs-robust`, `fs-eproc`, `fs-tropical` | L4 | GP Bayesian optimisation; derivative-free optimisation; robust and e-process statistics | Gym baselines; online optimisation | mostly no |
| `fs-surrogate` | L4 | POD/DEIM; all dependencies optional | Fast surrogates of slow units | no (default features) |
| `fs-assimilate` | L4 | dense Joseph, UD factor (`factor.rs`), grouped calibration covariance (`groups.rs`), EKF seam (`nonlinear.rs`), robust admission (`robust.rs`), dimensioned front door (`dimensioned.rs`); caps 256 states / 4,096 observations (`lib.rs:68,74`); `kitchen.rs` tracks a condenser fouling factor | Soft sensors, data reconciliation, fouling and catalyst-activity tracking. The kitchen fouling tracker is the closest analogue. | yes (now) |
| `fs-regime` | L1 | Buckingham-π regime admission | Correlation validity admission | no |
| `fs-verify`, `fs-vvreg`, `fs-crosswalk`, `fs-casebook`, `fs-govern` | UTIL | verification and V&V registries, ASME V&V crosswalk, governance | Evidence packaging for gym tasks | no |
| `fs-ledger`, `fs-session` | L6 | fsqlite ledger (4 GC tests red); sessions (closure 40) | Episode ledgers, if worker-hosted | yes |
| `fs-cli` | TOOL, closure 107 | Cooling 0.1 verbs; `frankensim system` lowers a JSON scene to `SystemBuilder` (`system_command.rs`) | A **subprocess** entry point for the worker | yes |
| `fs-mbd-material` | L3 | mass properties from cards | none | check |
| **False friends** | | `fs-vessel` (L6) is a laminar pour from a pitcher; `fs-duct` is acoustics; `fs-control` is d/q motor PI control | **Do not use** for pressure vessels, piping or process control | — |

The Cx-free set (FACT, by closure script): fs-qty, fs-evidence, fs-matdb, fs-thermochem, fs-sparse, fs-voi, fs-surrogate (default features), fs-schedule-e2e, fs-control, fs-regime, fs-rand, fs-verify, fs-vvreg, fs-crosswalk, fs-casebook, fs-govern, fs-eproc, fs-robust, fs-tropical, fs-math, fs-ivl and fs-blake3. `fs-la` and `fs-assimilate` have **recently become** Cx-coupled through `fs-exec`.

---

## 5. Refining gaps and where each belongs

**Placement rules** (from §1.2 and §1.6):
- **Up**: a domain-general mechanism with an existing owner crate. It goes to that owner as card data, a Component or an adapter, as a written proposal FrankenSim maintainers may land.
- **Down**: refining-specific models, standards, proprietary or licensed data, economics, and anything that would need a domain-named crate or code in `fs-material`/`fs-couple`.
- **Down-then-up**: domain-general in principle, but with no FrankenSim owner and no acceptance under the current convergence menu. Build it downstream behind a clean interface and offer it later.

| # | Gap (FACT: absent at HEAD) | Placement | Rationale (INFERENCE unless a FACT cite) |
|---|---|---|---|
| G1 | **Petroleum characterisation**: TBP/D86/D2887/SimDist conversion, pseudo-component cutting, Watson K, Riazi–Daubert, Twu, Lee–Kesler Tc/Pc/ω, Kesler–Lee ω, MW from Tb/SG | **Down** (`fori-assay`) | Domain-specific D6 correlations, emitted as `constitutive-v1` cards or generated PR components with `Estimated` colour. Pseudo-component ids must obey `SpeciesId` syntax (no `:` or `/`). |
| G2 | **Cubic-EOS rungs**: PR78 κ, SRK, Twu/Mathias–Copeman α, T-dependent kij, Lee–Kesler/BWRS | **Up** to `fs-thermochem` (scope `:1027`) | Domain-general EOS physics with one owner. Downstream interim: PR76 is acceptable for light ends. A PR78 κ branch (ω > 0.491) matters for heavy pseudo-components. |
| G3 | **VLLE / three-phase flash** with free water; flash envelope; critical point | **Up** to `fs-thermochem` | The CONTRACT explicitly disclaims third-phase stability (`:3754`), so it is a recognised owner gap. Interim downstream: water as a separate immiscible phase using the "free-water" approximation, labelled `Estimated`. |
| G4 | **Card-to-EOS adapter** (`peng-robinson-pure` to `PengRobinsonComponentV1`) | **Down** first (thermo bridge), then **Up** to `fs-thermochem` or `fs-matdb` as an adapter | It fits the rule-1 menu ("adapters"). The law id is used only in a test today (FACT, `fs-matdb/tests/kitchen_v1_packs.rs:953`). |
| G5 | **Heterogeneous and lumped kinetics**: LHHW, adsorption terms, catalyst-mass basis, deactivation state; a `kinetics-v2` profile or a multi-reaction constitutive grammar | Algebra **Up** (`fs-thermochem` kinetics, `xtask` profile); networks and parameters **Down** | The rate-law algebra is domain-general. FCC, hydrocracking and reforming lump networks and their fitted parameters are refining data (`constitutive-v1` packs, fitted values named as fitted under rule 2). |
| G6 | **Reactor models**: PFR, packed bed with ΔP (Ergun), adiabatic beds with quench, riser/regenerator, delayed coker drum, reformer train | **Down** (`fori-reactors`), as Components on an `fs-ports`-shaped interface | `fs-material` CSTR/batch exist but are ratchet-frozen and Cx-coupled. A domain-general PFR Component could later go upstream ("Component for existing owner"). |
| G7 | **Columns**: MESH/inside-out, tray hydraulics (flooding, weeping), packing HETP, side strippers, pump-arounds, crude/vacuum/FCC main fractionator | **Down-then-up** (`fori-columns`) | No FrankenSim owner (the only analogue is single-solute countercurrent SX in `fs-material`). This would require a new domain-general crate, which FrankenSim currently does not accept. |
| G8 | **HX rating and design**: LMTD/F-factor, ε-NTU, Kern/Bell–Delaware shell side, air coolers, two-phase condensing/boiling in tubes | **Down-then-up** (`fori-hx`), built on the `fs-convection` CorrelationCard pattern | Tube-side h is available as a pattern (Gnielinski, Sieder–Tate, Zukauskas). Shell-side Bell–Delaware and network rating do not exist. |
| G9 | **Fouling** (Ebert–Panchal threshold, crude preheat train, asphaltene stability) | **Down** | D10 says fouling is state. FrankenSim has only scalar multipliers (`fs-multiphase/src/cycle.rs:360`; `fs-assimilate/src/kitchen.rs:171`). |
| G10 | **Corrosion and damage**: McConomy/Couper–Gorman sulfidation, naphthenic acid (TAN), HTHA (API 941), wet H2S/HIC/SSC, CUI, polythionic SCC, amine and ammonium bisulfide corrosion, creep life (Larson–Miller, API 530/579 Omega) | **Down** (`fori-integrity`), as D10 state variables with `Validated`/`Estimated` colour | The plan says corrosion "extends `fs-material` first" (`:1037`), but `fs-material` is frozen for new code (kitchen `:66`). API curves are standard-specific and licensed. A generic damage-state Component contract is a possible later upstream ask. |
| G11 | **Pressure-boundary codes**: ASME VIII-1/2 thickness, B31.3, API 579 FFS, API 581 RBI, PSV sizing (API 520/521) | **Down** | Standards and licensing; never FrankenSim scope. `fs-vessel` is a false friend. |
| G12 | **Blending and product properties**: RON/MON (non-linear blending), RVP (index blending), cetane index (D4737), pour, cloud and freeze point, flash point, Refutas viscosity, sulfur, aromatics, distillation of blends | **Down** (`fori-blend`), as correlation cards | The plan vocabulary has flash and fire point names (`:1823-1828`). Use those exact names in packs. The calculations themselves are refining-specific. |
| G13 | **Liquid hydrocarbon transport** (viscosity, thermal conductivity; Twu/API/TRAPP) | **Down** first; liquid-phase CS models **Up** later | Needed by G7, G8 and hydraulics. |
| G14 | **Hydraulics**: two-phase ΔP (Beggs–Brill, Lockhart–Martinelli), pump and compressor curves, control valves (ISA Cv) | **Down**; reuse the `fs-airflow` single-phase network via the worker or the Pattern posture | `fs-airflow` covers single-phase Colebrook/Churchill networks (FACT). |
| G15 | **Process control** (PID, cascade, override, MPC) | **Down** | `fs-control` is motor control (false friend). |
| G16 | **Planning and economics** (LP/MILP refinery planning, crude selection, scheduling, tankage, prices) | **Down**; frankenscipy `fsci-opt` for LP/MILP | Outside FrankenSim scope. `fs-opt` is a continuous IR only. `fs-schedule-e2e` and `fs-voi` are optional patterns. |
| G17 | **Units** (bar, psi, °F, °API, bbl, BPSD, lb, BTU, tonne, day) | **Down** (I/O boundary); an optional **Up** ask for parse aliases in `fs-qty` | Keep SI internally. The `fs-qty` unit table has none of these (FACT). |
| G18 | **Material data**: Cr-Mo grades, A106/A516/A387, 321/410/825/800H/duplex/HK/HP, refractories, castables, ceramic fibre, catalysts and supports, H2 and C2+ species, amines | **Down** packs in FrankenOilRefining's tree (a `fori-` prefix). Freely redistributable, domain-general alloys may be *offered* upstream to `seed-v1`. | Kitchen precedent is a domain data tree (`kitchen-v1`), but FrankenOilRefining must not write under `frankensim/data/matdb` (franken_chemistry NL-rules, §6.2). |
| G19 | **Matdb infrastructure**: model-card parameter uncertainty; catalog over arbitrary roots; pack-id namespace ownership | **Up** (`fs-matdb`, `xtask`) | Domain-general. Downstream workarounds: a separate uncertainty claim pack; own catalog index; prefix convention. |
| G20 | **Electrolyte thermodynamics** (sour water, amines: eNRTL or Kent–Eisenberg) | Algebra **Up** (`fs-thermochem` solution); parameters **Down** | The mining aqueous framework is partial (FACT, §3.9). |

---

## 6. Precedents: how siblings consume FrankenSim

### 6.1 franken_mining

FACT:
- **Workspace.** 41 `fmine-*` crates; `nightly-2026-08-31`; `asupersync =0.5.0`; unsafe forbidden.
- **No FrankenSim Cargo dependency.** `franken-stack.lock` row `FD-FSIM-00` gives the posture:
  - **lift**;
  - git pin `20463525d9775a18c1b237d2676f364f367175ab`;
  - confined to `fmine-core`, `fmine-evidence`, `fmine-numerics` and `fmine-geom`;
  - KILL-3 fallback (permanent lift-only).
- **Lifts.** `registries/lifts.toml` lists 14 lifts plus analogues.
- **My drift check at HEAD.** 10 of 14 lifted sources are unchanged. `det.rs` has 1 later commit; `fs-sparse` `lib.rs`, `direct.rs` and `precond.rs` have 4, 3 and 5.

  INFERENCE: lifts drift within weeks even in "stable" leaves.
- **Plan sections.** §13.9 (`:1885-1959`) and §13.10 (`:1960-1975`) describe "lift-only until re-convergence" and the RECONV gate. §27.1 (`:6190-6246`) gives the stack table.
- **Integration test.** `INT-FSIM-001` appears only in `planning/brenner/B4_substrate_and_integration.md`. I found no record of it being run.
- **Matdb emitter.** `crates/fmine-materials` emits a JSON "matdb manifest" sealed with SHA-256 (`corpus.rs:230-290`, `:374`), not the TSV/BLAKE3 grammar (§2.12).

**Lessons for FrankenOilRefining** (INFERENCE):
- (a) Lift-only is safe but loses fs-thermochem and the matdb codecs, the two most valuable assets for refining.
- (b) Emitters must be validated by running the real compiler.
- (c) Pins need a drift report on a schedule.

### 6.2 franken_chemistry

FACT:
- **`planning/PLAN_SPINE.md`.**
  - §32 ("Stockroom") is a title only in the structure table.
  - ADR-019 is "Consume, never fork", with a destination-agnostic emitter.
  - Toolchain `nightly-2026-08-31`; asupersync 0.7.0.
- **`planning/brenner/analyses/R1_unified_crate_map_and_schema.md`** (written against FrankenSim `f3656d0ebd`):
  - ADR-001..014 and the FD ledger (§1.3).
  - Identities (§4.1), including a `MaterialStateId` mapping `fchem:<kind>:<hex64>`.
  - Property-key rules (§4.2):
    - reuse seed-v1 keys, with no prefix on property names;
    - put the method into the key or a mandatory validity axis;
    - use `*_known [0,0]` axes for unknown conditions;
    - lossless re-key.
  - NL-01..08, e.g. pack ids prefixed `fchem-` and "never write under `frankensim/data/matdb`".
  - Pack-family and namespace table (§4.4), licence tiers (§4.5), and upstream asks UA-01..25 (§4.7).
- **`B1_substrate_and_consumption.md`.**
  - Tier postures (§5.1): the vocabulary leaf by path, pinned in `franken-stack.lock` plus a per-crate tree hash; `fs-thermochem` only through a bridge crate; L3 through a worker workspace.
  - Ratchet rules (§5.3), matdb carriers and invariants I-M1..4 (§5.4), gates G-B1-1..5, and K-B1-3.

**Consistency notes** (INFERENCE):
- franken_chemistry's tiering matches what HEAD supports. The leaf is still Cx-free, and fs-thermochem is still asupersync-free.
- Its `fchem:` colon form is legal as a `MaterialStateId` component but illegal as a `SpeciesId` (FACT, `fs-qty/src/chemistry.rs:197-230`). FrankenOilRefining should use a colon-free and slash-free form for anything that may become a species: pseudo-components and lumps.
- Its "reuse seed-v1 property keys, no prefix" rule is right. `ClaimSet.by_key` is a plain string map, and consumers match on names such as `thermal_conductivity`.
- Both siblings use `nightly-2026-08-31`, while FrankenSim uses `nightly-2026-07-06`. Whether `fs-qty`'s `generic_const_exprs` code builds on the later nightly is **unverified**. It is a gating check for any in-process consumption.
- FrankenOilRefining's pack-id prefix should not collide with `fchem-` or `fmine-`. `fori-` is suggested; the exact prefix is the planning lead's call.
- Shared materials (e.g. 316L, used by both chemistry and refining) should be negotiated so that one project owns the pack and the other references its `pack_id`. Otherwise sealing the same corpus in one store fails with `DuplicatePack`.

---

## 7. Build and test posture

| Aspect | FACT | INFERENCE for FrankenOilRefining |
|---|---|---|
| Toolchain | `nightly-2026-07-06`; `fs-qty` needs `generic_const_exprs` | FrankenOilRefining must be on a nightly that compiles the pinned leaf. Either adopt FrankenSim's pin for the leaf crates or prove `nightly-2026-08-31` works (gate). |
| Unsafe | workspace `deny`; `forbid` in only 20 crates (fs-thermochem and fs-gas among them); capsules registered | Leaf plus fs-thermochem is forbid-or-deny. `fs-sparse` has an fma capsule. FrankenOilRefining's own `#![forbid(unsafe_code)]` holds because dependency unsafety is not affected by the lint. |
| Determinism | same-target bit identity (fs-thermochem `:2545`); classes doc | The gym records target, toolchain, FrankenSim pin and corpus digest per episode. Goldens are per ISA. |
| Test evidence | suite receipt 2026-08-01, not green (95 failures); fs-ledger 4 GC tests red | Run the pinned crates' own tests on FrankenOilRefining's builder at each pin bump, and record a receipt. |
| Compile cost | `fs-material` is 633k LOC in one crate; `fs-gas` 226k; `fs-cli` closure 107; `fs-matdb-store` closure 41 | In-process consumption of L3 would dominate FrankenOilRefining build times and couple it to asupersync drift. Keep L3 in a separately built worker with its own `target/`. |
| Churn | 30-day commits: fs-material 1,332; fs-gas 341; fs-airflow 308; fs-conduction 252; fs-thermochem 206; fs-matdb 11; fs-qty 2; fs-evidence 0; fs-matdb-store 0 | The leaf is stable. fs-thermochem changes daily, so pin it and review diffs at bump time. L3 is volatile. |
| asupersync | patch to `../asupersync` (0.7.0 sibling) against Cargo.lock 0.6.2 against constellation 0.5.0 | Do not let a FrankenOilRefining crate depend transitively on `fs-exec`. If the worker needs it, build the worker in a clone whose sibling layout is pinned too. |
| Live tree | 147 dirty paths in the owner's checkout | Never build from `/Users/jemanuel/projects/frankensim` directly. Use a clean clone or worktree at the pinned rev, with `CARGO_TARGET_DIR` outside it. |

---

## 8. Recommended consumption posture

INFERENCE throughout; it synthesises the facts above.

**Tier A: consume in-process, pinned.**
- Crates: `fs-qty`, `fs-evidence`, `fs-matdb`, `fs-math`, `fs-ivl` and `fs-blake3`. Optionally add `fs-sparse`, `fs-voi`, `fs-regime`, `fs-surrogate` (default features) and `fs-uq` if Cx-free at the pin.
- Mechanism: git dependency at an exact rev, recorded in a `franken-stack.lock` row with a per-crate tree hash.
- Gate: on every bump, a CI check fails if any Tier-A crate's closure gains `fs-exec` or asupersync.
- Rationale: these are Cx-free, closure ≤ 7, low churn, and they carry the evidence and matdb semantics FrankenOilRefining must speak natively.

**Tier B: fs-thermochem through exactly one bridge crate** (e.g. `fori-thermo`). The bridge owns:
1. **The card-to-EOS adapter** (G4): `constitutive-v1` `peng-robinson-pure` cards and kij cards to `PengRobinsonComponentV1` and mixtures.
2. **Generated pseudo-component components** from `fori-assay`, with `Estimated` colour.
3. **A PH/PS flash** over `two_phase_flash_pt`, following the fs-material design (safeguarded secant, no exposed mixed Cp).
4. **A free-water approximation** until upstream VLLE exists.
5. **Colour and refusal mapping** into gym observations.

No other FrankenOilRefining crate may import `fs_thermochem` directly. This localises churn (206 commits in 30 days) and keeps a single place for upstream migration.

**Tier C: worker or airlock for Cx-coupled L3.**
- Crates: `fs-material`, `fs-gas`, `fs-matdb-store`, `fs-conduction`, `fs-airflow`, `fs-assimilate`, `fs-system` and `fs-cli`.
- These run in a separate Cargo workspace (e.g. `franken_oil_refining/workers/fsim-worker/`) built from a clean pinned clone.
- They are invoked as a persistent, batched subprocess with pack- and JSON-framed requests.
- Uses: sealed-corpus ingest and discover; fired-heater radiant-section FEM; combustion parcels; single-phase hydraulic networks; assimilation.
- The gym's fast loop must not depend on Tier C. Tier C is for offline calibration, surrogates (`fs-surrogate` POD/DEIM) and "high-fidelity lane" episodes (D7).

**Tier D: Pattern, and lift only by exception.**
- Re-implement small, stable formulas (Churchill friction, Zukauskas, Rachford–Rice variants) under FrankenOilRefining's own licence, citing the FrankenSim file as pattern.
- Lift verbatim only with a registry row and a drift check, as in mining's `lifts.toml`, because lifts drift (§6.1).

**Data posture.**
1. Author `franken_oil_refining/data/matdb/refining-v1/<fori-…>/manifest.tsv` plus sources in the real TSV grammar. Reuse seed-v1 property names (`density`, `thermal_conductivity`, `specific_heat_capacity`, …) and the planned `flash_point`/`fire_point` vocabulary. Put method and condition into validity axes, using the `*_known [0,0]` convention.
2. Compile with the pinned `xtask matdb-pack` in CI. That is the only accepted proof of format fidelity, which closes the mining failure mode.
3. Ship packs plus sources. Seal per release with `fs-matdb-store` in the worker, and record the corpus digest in every gym episode.
4. Carry an honest licence per pack. Keep non-redistributable refinery data (API, ASME, vendor and assay sources) in a private tier that never enters a public corpus.
5. Store model-parameter uncertainty in a sibling claim pack until G19 lands upstream.
6. Coordinate pack-id prefixes and shared materials with franken_chemistry.

**Upstream-ask list.** Send these to FrankenSim as written proposals and never as edits by FrankenOilRefining agents:
- UA-OR-1: PR78 κ and SRK, plus Twu α (G2).
- UA-OR-2: VLLE and three-phase stability (G3).
- UA-OR-3: a card-to-EOS adapter (G4).
- UA-OR-4: heterogeneous rate-law algebra and a multi-reaction kinetics profile (G5).
- UA-OR-5: model-card parameter uncertainty (G19).
- UA-OR-6: `matdb-catalog --root` (G19).
- UA-OR-7: optional `fs-qty` oilfield unit aliases (G17).
- UA-OR-8: electrolyte activity algebra (G20).

Each should be shaped as card data, an adapter, or a Component for an existing owner, because that is what the convergence menu accepts today (`AGENTS.md:262-264`). Cross-reference franken_chemistry's UA-01..25 to avoid duplicates.

**Gates to set early** in FrankenOilRefining's plan:
- (1) The Tier-A leaf builds and its tests pass on FrankenOilRefining's chosen nightly.
- (2) Tier-A closure is free of `fs-exec` and asupersync.
- (3) Emitted manifests compile with the pinned `xtask`.
- (4) Methane/ethane PR flash reproduces FrankenSim's own test values through the bridge.
- (5) A drift report on each pin bump: files changed in pinned crates and the CONTRACT diff.
- (6) A RECONV trigger: when FrankenSim freezes the Component contract v1 and `capability-maturity.json` registers relevant capabilities, re-evaluate moving Tier C pieces in-process.

---

## Appendix A — Verification commands (all read-only)

```bash
cd /Users/jemanuel/projects/frankensim
git rev-parse --short=10 HEAD; git log -1 --format=%ad --date=short
git rev-list --count HEAD; git log --since=2026-10-28 --oneline | wc -l
git status --porcelain | wc -l
# manifests and versions
find data/matdb/seed-v1 -name manifest.tsv | wc -l          # 873
find data/matdb/kitchen-v1 -name manifest.tsv | wc -l       # 118
for f in $(find data/matdb -name manifest.tsv); do head -1 "$f"; done | sort | uniq -c
# source profiles
for f in $(find data/matdb -name manifest.tsv); do awk -F'\t' '$1=="source"{print $4}' "$f"; done | sort | uniq -c
# row kinds in seed-v1 sources
find data/matdb/seed-v1 -name '*.tsv' ! -name manifest.tsv -exec awk -F'\t' '{print $1}' {} + | sort | uniq -c
# licence and redistribution distribution
for f in $(find data/matdb -name manifest.tsv); do awk -F'\t' '$1=="license"{print $2}' "$f"; done | sort | uniq -c | sort -nr
# refining-name negative search
ls data/matdb/seed-v1 | grep -iE 'p91|p22|a516|a106|a387|321|825|800h|duplex|2205|castable|firebrick|zeolite|catalyst|hexane|benzene|toluene|crude|naphtha'
# thermochem caps and negatives
rg -n 'pub const MAX_[A-Z_]*: usize' crates/fs-thermochem/src
rg -il 'soave|srk|pr78|lee.?kesler|riazi|twu|watson|unifac|pseudo.?component' crates/fs-thermochem/src
# card-to-EOS adapter search
rg -n '"peng-robinson-pure"' crates xtask
# registries
jq '.frozen[] | select(.id=="matdb.pack")' schema-policy.json
jq '.identities | length' identity-schemas.json
jq -c '.run.executed_at, .status, .totals' suite-receipt.json
```

## Appendix B — Stale figures corrected

| Figure | Older source | At HEAD `fa79f7eb05` |
|---|---|---|
| Matdb bundles | "183 bundles" (`docs/MATERIAL_DATA_INVENTORY.md:166`); mining R1 "267 dirs" | 873 seed-v1 manifests plus 118 kitchen-v1 |
| Kitchen plan seed-v1 | "910 entries (860 manifest.tsv packs)" (kitchen plan `:127`) | 923 entries, 873 manifests |
| Capability registry | 15 capabilities, one L3 | 27 capabilities, zero L3 (conduction demoted 2026-11-24) |
| fs-thermochem | about 8k LOC, ideal-gas "0-D gas state only" (main plan `:387`) | about 114k LOC with PR, flash, stability, NRTL/UNIQUAC, IF97, GRI-30 |
| Crate count | README 164 native / 184 dirs | `Cargo.toml` 175 members (174 `fs-*`), 195 dirs |
| asupersync | constellation 0.5.0 | Cargo.lock 0.6.2; path patch to the sibling checkout at 0.7.0 |
| Suite | — | last receipt 2026-08-01, not green (7,621 / 95 / 38; 3 build failures) |
