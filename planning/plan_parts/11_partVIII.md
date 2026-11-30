# PART VIII — MATERIALS DATA AND FRANKENSIM (Flange)

Flange is the upstream boundary: `forl-matdb` (V), `forl-thermo-bridge` (K, under Pipestill in spine §5), the
`forl-fsim-worker` island, plus `wire` and `search-worker`, which Part IX covers. Part VIII does three things the
owner asked for (E003: "really leverage and expand on frankensim and frankensim's existing elaborate materials
database"). It checks what FrankenSim (FS) supplies, designs the refining catalogue as matdb-shaped data, and lists
every upstream ask with its fail-closed fallback.

Two binding rules apply throughout:
- **ADR-022 (why: §0.8):** FORL consumes FS and never forks it.
- **OPEN-OWN-02 (U08) and OPEN-OWN-04 (U12):** no pack and no `SpeciesId` leaves scratch before both are ruled
  (meta OPEN-OWN-2; FE-17).

Labels follow spine §7. Line citations are `path:line` at the FS revision in §53.1, except §53.8, which states its
own read.

**Two of the six semantic boundaries (DESIGN; EDR C16; table in §0.4).** Flange is where upstream data cross the
*Composition* boundary (§54.2–§54.3 feed the one `ComponentLayout` of §14.13) and the *Energy and dynamics* boundary
(§55.3's `EnthalpyReference` and its transforms). Each boundary carries six attributes: canonical types, a transition
law, a receipt, a property suite, an independent known answer and a fault-injection boundary. §13.15 tabulates all
six boundaries; §55.3 gives the energy row in full, and §14.13 owns the composition types.

## 53. What FrankenSim and matdb supply today (checked)

| Capability | FACT at FS `819d36bd96` | Verdict for FORL |
|---|---|---|
| Species identity | `SpeciesId`, ≤ 128 B, `[A-Za-z0-9_+\-.()\[\]]`, first byte alphanumeric (`crates/fs-qty/src/chemistry.rs:90`, `:197-230`); C020 VERIFIED | Read FS IDs as strict strings; FORL tokens are its own (§54.2) |
| Material identity | `MaterialStateId{chemistry, phase, process, revision: u32}` (`crates/fs-matdb/src/cards.rs:428-437`, Display `:440-447`) | A material state, **not** a species token (FE-07) |
| Pack IDs | `pack_id` is free text (`require_text`, `xtask/src/matdb_pack.rs:1212-1219`, `:1748`); model/property/axis IDs are `[A-Za-z0-9._-]{1,128}` (`:1772-1791`); duplicates detected per store (`fs-matdb-store/src/lib.rs:513`) | No namespaces (E046); global uniqueness is FORL policy (FE-07) |
| Claims and query | `PropertyClaim` (`fs-matdb/src/lib.rs:1024`); `UncertaintyModel::{Unstated, HalfWidth, RelativeHalfWidth}` (`:946`); Unstated → `no_claim` (`src/query.rs:1478-1485`); `NoClaimInDomain` (`:1869`) | Adopt; FORL never imputes a missing bound (203) |
| Formats | FSMATPK (surface v8 frozen, `schema-policy.json`), FSMCDPK, FSMODPK, FSINTPK, FSSPCPK, contact; each has `from_bytes_verified` | Bind each pack by content hash (§54.8) |
| Compiler | `xtask matdb-pack`: semantics v13, manifests v1–v9, 7 profiles; redistribution must be `permitted` (`:1221-1235`) | Consume offline at a bound rev; restricted data cannot be packed |
| Store | `fs-matdb-store`, L6, fsqlite path dep, `fs-material`; BLAKE3 seal in pack-id order | Not in core; test-only parity oracle (DR-X2-6) |
| Thermo | PR76 ≤ 64 components, k_ij, Péneloux; PT flash; stability; NASA-9 adapter; no SRK/PR78/GS/VLLE/characterisation/PH (C018 VERIFIED) | One bridge; gaps become asks (§55–§56). Source-bound partial molar calorics exist in a later FS tree (§53.8); they are not a PH flash |
| Data | 991 manifests (seed-v1 873, kitchen-v1 118); 2 PR cards; 12 species packs; no Cr-Mo, catalysts, H₂ or C₂+ species | Read today; contribute domain-general card data to FS's own `seed-v1` (UA-FORL-29, §56.1); refining-specific packs in FORL's tree under OPEN-OWN-02/04 |

### 53.1 Revision bound and method

- **FACT.** Read-only `git show`/`git grep`/`git ls-tree` at FS HEAD `819d36bd96a13087f08802f16c4de0148db36554`
  (2026-11-27 22:27:56 −0500). R1's pin `f2cc89fb85` (FD-06) and RR1's survey rev `fa79f7eb05` are ancestors. Of the
  five commits in `f2cc89fb85..819d36bd96`, none touches `fs-matdb`, `fs-matdb-store`, `fs-qty`, `fs-evidence`,
  `fs-blake3`, `fs-ivl`, `fs-math`, `fs-obs`, `xtask/src/matdb_pack*` or `data/matdb`; one touches `fs-thermochem`
  (`17e9a9d6f8`, Newton line-search fix). Every RR1 line citation I re-checked holds.
- **FACT (R2 re-check).** At FS HEAD `1db0c116997d5a8fcbd06483c1ecb48b9de44578` (2026-11-28 11:46:59 −0500), two
  commits follow `819d36bd96`. `b21249bd88` adds TPD-safeguarded GDEM acceleration to PR stability (`stability.rs`,
  `flash.rs`); `1db0c11699` touches only kitchen-web. No matdb, xtask or `data/matdb` path changed, and the §53.5
  citations (`peng_robinson.rs:13`, `:40-45`, `:378-379`; `flash.rs:132`, `:142`, `:163`; `stability.rs:130`, `:140`;
  `phase_screen.rs:107`) hold. FD-06's pin `f2cc89fb85` therefore predates two PR solver fixes (`17e9a9d6f8`,
  `b21249bd88`). The stack lock names the admitted rev, and G-SUB-THERMO T-2 and T-3 run at that rev.
- **DESIGN.** The admitted FS revision is a stack-lock field, not a prose pin: FD-05/FD-06 bind one 40-hex rev for
  leaves, compiler and worker (FE-08); drift refuses 901 (`stack_lock_mismatch`).
- **FACT (doc drift).** `COMPREHENSIVE_PLAN_FOR_FRANKENSIM.md:387` still says "fs-thermochem supplies 0-D gas state
  only", contradicted by code; the extend-to-new-domains plan carries a superseded banner (line 3). FORL cites code and
  CONTRACT files, never these plans, for capability facts.

### 53.2 Identity and grammar (FACT)

- **Species packs.** Pack ID must equal the `SpeciesId` (`species_pack_id_mismatch`, `matdb_pack.rs:3319`, `:3557`);
  phase gas/ideal-gas only (`unsupported_species_phase`, `:3330`; `crates/fs-matdb/CONTRACT.md:170-215`). The 12 IDs:
  `Ar CO2 CO He CH4 Ne N2 O2 SF6 H2O` (seed-v1) and `C3H8 C4H10` (kitchen-v1). The `C4H10` pack is `lpg-n-butane`:
  **FS `C4H10` means n-butane.**
- **Reference states are free text per pack.** `CH4` declares `NASA-TP-2002-211556-reference-elements-298.15K-1bar`,
  `C4H10` declares `janaf-298.15K-formation`, both at 100 kPa (`species.tsv` line 2). FORL maps each label to a
  `StdStateId` and refuses an undeclared equivalence (924, §55).
- **Constitutive** model and law IDs pass `require_identifier` (`matdb_pack/constitutive.rs:64-65`).
- **Corrections.** The chemistry plan treats pack IDs as identifier-restricted; at this rev they are `require_text`.
  R1 §4.11's "pack IDs are globally unique" overstates FS, which detects duplicates only within one store or ingest
  bundle (`fs-matdb-store/src/lib.rs:513`, `:1033`) (FE-07).

### 53.3 Claims, observations and query (FACT)

- `PropertyKey` = name, quantity dims, hardness test, tensor components (`lib.rs:581`); `PropertyValue` scalar, curve,
  surface (`:823`); `InterpolationPolicy::{LinearInside, ConstantWithinValidity, TabulatedOnly}` (`:1010`);
  `ClaimSet` keyed by name string (`:1194`, `:1198`); `insert_claim` (`:1287`) validates provenance, payload,
  uncertainty and validity; an empty source or licence refuses (`Provenance`, `:739-762`).
- A claim without an `ObservationDataset` is citation-only and "can never be more than Estimated-class evidence
  downstream" (`lib.rs:773-779`).
- **New since RR1:** `JointStatistics`, covariance/correlation blocks per observation, lower-triangle PSD
  (`fs-matdb/CONTRACT.md:170-215`). It covers **claims** only; constitutive parameters carry no uncertainty
  (`ConstitutiveModelCard`, `cards.rs:71`; `LawParameter{value, dims}`, `:61`).
- Query: `QueryPoint` (`query.rs:223`); `SelectionPolicy::{SingleClaimOnly, PreferObservationBacked}` (`:310`);
  `query`/`query_typed`/`query_pinned_typed` (`:1729`, `:1743`, `:1760`); receipts FSMATUR/U3/U4 (`:53`, `:65-67`;
  `PropertyUsageReceipt` `:506`) with their own `from_bytes_verified` (`:776`).

### 53.4 Profiles, formats, caps and the store (FACT)

- **Profiles:** `material-tsv-v1`, `interface-tsv-v1`, `nasa9-v1`, `kinetics-v1`, `species-v1`
  (`matdb_pack.rs:123-127`), `constitutive-v1` (`constitutive.rs:17`), `contact-tsv-v1` (`contact_pack.rs`). Sources
  across the 991 manifests:
  material 814, constitutive 116, interface 35, species 12, nasa9 8, contact 6. Headers: v1 346, v3 637, v5 3, v6 1,
  v9 4.
- **Caps** (`:141-156`): manifest 1 MiB; 64 MiB per source; 256 MiB total; 256 sources; 200,000 records; 128-byte
  identifiers; 10⁶ curve knots; 256 joint members; 16 NASA-9 regions; kinetics exactly 1 reaction. Constitutive
  source `frankensim.constitutive-source.v1`: rows `model`, `parameter` (linear units only), `validity`; caps 128
  models, 128 parameters, 32 axes per pack (`constitutive.rs:1-22`).
- **Verified decoders** (`from_bytes_verified(expected, bytes)`): FSMATPK `pack.rs:718` (magic `:38`, schemas `:20-34`);
  FSMCDPK `material_pack.rs:195`; FSMODPK `model_pack.rs:351`; FSINTPK `interface_pack.rs:131`; FSSPCPK
  `species_pack.rs:410` (domain `org.frankensim.fs-matdb.normalized-species-pack.v1`, 16 MiB cap).
- **Compiler behaviour:** mixed profiles refuse (`:1489`); existing output refuses (`:5858`, `:5946`); absolute source
  paths are accepted (`:1030`, `:1698`); `matdb-catalog` is hard-coded to `data/matdb/seed-v1` (`catalog.rs:365`);
  the manifest must say `redistribution permitted <terms>` or it refuses `redistribution_refused` (`:1221-1235`).
  **There is no internal or restricted compile class.** All 991 FS manifests are `permitted`; the largest licence
  classes are Attributed-Numerical-Facts (461) and US Government (112) (RR1).
- **Store.** `fs-matdb-store` (L6) depends on `fs-blake3`, `fs-matdb`, `fs-material` and path `../../../frankensqlite`
  (async-api). Corpus domain `…fs-matdb-store.corpus.v2` (`src/lib.rs:49`); `PackKind` (`:56`); `CorpusChanged`
  (`:494`); `DuplicatePack` (`:513`); `open`/`ingest_pack`/`ingest_bundle`/`seal_corpus`/`require_sealed`
  (`:965`, `:1013`, `:1033`, `:1198`, `:1215`); `materials_with`/`valid_at`/`packs`/`evaluate` (`:1276`, `:1363`,
  `:1417`, `:1532`). The seal is a BLAKE3 fold over content hashes in pack-id order (CONTRACT `:20-72`). Verdict: it
  pulls `fs-material` and async fsqlite, so it stays out of core; production binds packs in-process (§54.8).

### 53.5 fs-thermochem, closure, toolchain, units (FACT)

- **Thermo.** L1; deps `fs-math`, `fs-matdb`, `fs-qty`; re-exports `fs_qty::chemistry::SpeciesId` (`src/lib.rs:65-69`).
  `PengRobinsonComponentV1{critical_temperature, critical_pressure, acentric_factor, molar_mass}`
  (`src/eos/peng_robinson.rs:40-45`) takes **no species ID**; `with_volume_shift` (`:47-60`) adds a constant Péneloux
  c_i that keeps VLE and translates v, Z and H^R (`:138-145`); κ is PR76 only (`:378-379`); ≤ 64 components (`:31`);
  k_ij symmetric with zero diagonal. `two_phase_flash_pt`/`_cancellable` (`eos/peng_robinson/flash.rs:132`, `:142`)
  start from Wilson K (`:163`, `:382`), and the docs warn Wilson can miss the real split (`:130`); stability
  (`…/stability.rs:130`, `:140`); `phase_screen_pt_cancellable` (`…/phase_screen.rs:107`); NASA-9 adapter
  (`lib.rs:747`); stoichiometry 256/256 (`stoichiometry.rs:33-34`). CONTRACT disclaims third-phase stability
  (`:3754`) and cross-ISA bit stability (`:2775`). grep finds no SRK, PR78, Twu, Lee–Kesler, Riazi, Watson, UNIFAC,
  pseudo-component, Grayson–Streed or Chao–Seader. PH flash exists only in `fs-material` (652 lines,
  asupersync-coupled, count-ratcheted; C018 VERIFIED). Law ID `peng-robinson-pure` appears only in
  `crates/fs-matdb/tests/kitchen_v1_packs.rs:953`: **no runtime card adapter.**
- **Closure.** `fs-matdb` → {fs-blake3, fs-evidence, fs-ivl, fs-qty}; `fs-evidence` → {fs-blake3, fs-obs, fs-qty};
  `fs-ivl` → {fs-evidence, fs-math}; `fs-qty` → {fs-blake3}. Closure 7 crates for `fs-matdb`, 8 with `fs-thermochem`;
  no asupersync (C053 VERIFIED). `fs-qty` needs `#![feature(generic_const_exprs)]` (`fs-qty/src/lib.rs:20`); FS
  builds on `nightly-2026-07-06` (`rust-toolchain.toml`).
- **FE-08 direct deps of Flange:** `fs-matdb` in `forl-matdb`; `fs-blake3` in `forl-types` only (FD-18, §59.2),
  which supplies `fs_blake3::ContentHash(pub [u8; 32])` (`fs-blake3/src/lib.rs:459`; not re-exported by `fs-matdb`)
  to `forl-matdb` through its existing `types` edge; whether `Digest32` is `ContentHash` itself or a conversion from
  it is [U] (R5-cc_J2-12);
  `fs-thermochem` in `forl-thermo-bridge`; `fs-qty` in `forl-qty` only. **Within Flange, `fs-ivl` and `fs-math` are
  transitive only**; across the workspace `fs-math` is a direct dependency of `forl-qty` (strict-mode `det` math,
  FD-19) and `fs-ivl` of `forl-opt` (outward-rounded checker bounds, FD-20; §59.2). FE-30: Cargo still compiles `fs-qty` through `fs-evidence`, `fs-matdb` and `fs-thermochem`; G-SUB-RESOLVE
  lists that reach rather than pretending isolation.
- **Units.** `fs-qty/src/parse.rs:233-357`: m g s K A mol N Pa J W V C Wb H Ohm S F T Hz L min h rad deg %, affine
  degC (`:839`). No bar, psi, bbl, °F, °R, BTU, tonne, day or °API (G17): `forl-qty` converts at I/O; SI inside.

### 53.6 Data census and refining coverage (FACT, `git ls-tree` at HEAD)

| Refining need | Present in FS (read-only) | Absent |
|---|---|---|
| Piping, vessels | carbon-steel-cast-c033, A36, 1018, 4130, 4140, A572; Fe-2.25/5/9Ni | A106, A516, A387; Cr-Mo P5/P9/P11/P22/P91 |
| Stainless, Ni | 304/304L/310/316/316L/347/1.4401/1.4404/17-4PH/301; Inconel 625/718/X750; Monel 400; Ni 200/201; C70600; Zr 702/705; Hastelloy X (interface card only) | 321, 410, 405, 825, 800H, duplex; HK/HP |
| Refractory, insulation | alumina AD96/AD995/α; calcium-silicate board; mineral wool; Pyrogel | castables, ceramic fibre, firebrick |
| Catalysts | none | supports, zeolites, CoMo/NiMo, Pt/Re, Ni |
| Species | CH₄, C₃H₈, n-C₄H₁₀, N₂, O₂, CO, CO₂, H₂O, Ar, He, Ne, SF₆; NASA-9 CO₂/N₂/O₂/H₂O/SF₆; PR cards propane, n-butane | H₂, H₂S(g), NH₃(g), C₂H₆, C₂H₄, propene, iC₄, C₅+, aromatics, oxygenates |
| Aqueous, sulfur | IAPWS water; SO₂, SO₃, H₂SO₄; H₂S(aq), HS⁻, NH₃(aq), NH₄⁺, HCN(aq); orthorhombic S | amines, NH₄HS, NH₄Cl, sour-water VLE |
| Petroleum | none | all of RR1 G1 (crude, cut, pseudo-component, base oil) |

**Worked anchor (FACT).** `data/matdb/kitchen-v1/gases/lpg-propane-pr-eos/constitutive.tsv`: `model pr_eos
peng-robinson-pure 1 0 zero bounded`; Tc 369.89 K, Pc 4,251,200 Pa, ω 0.1521, M 0.0440956 kg/mol, Péneloux
−4.739282×10⁻⁶ m³/mol, Tb 231.04 K; validity T 200–2500 K, P 10⁴–5×10⁶ Pa; licence
`CC0-1.0-NIST-Public-Domain-With-Literature-Citations`. The n-butane card: Tc 425.125 K, Pc 3,796,000 Pa, ω 0.2002,
M 0.0581222 kg/mol. Implication: a propane flash at a 6 MPa hydrotreater pressure is **outside the card's box** and
refuses 106; it needs a new card, not a clamp.

### 53.7 Rules FS applies to itself that FORL adopts

- **FACT.** Compose, do not enumerate (`AGENTS.md:238`); the admissible menu is compile repairs, Components,
  adapters, kernel slices, card data, oracle tests (`:263`); fitted values are named as fitted (`:267`); data a test
  reads counts as code (`:281` ff.); no write-back of a partial read (`:298`).
  `docs/MATERIAL_DATA_EXPANSION_PLAN.md:325` "Define completeness by the calculation"; `:393` delivery = preserve the
  source, compile and ingest with a refusal test, run a physical consumer, report coverage by use case.
- **DESIGN.** FORL's family promotion rule (G-SUB-PACK PK-9, §54.8) adopts these four points verbatim.

**Failure modes.** A capability claim cites a stale plan (review lint requires a code/CONTRACT citation at a bound
rev); FS moves under a prose pin (901 at stack-lock load); the transitive `fs-qty` reach is missed (G-SUB-RESOLVE
crate list). **Seats and grounding.** §53 serves every seat indirectly. A refiner recognises it as the simulator's
component databank and method list (RR6 §2.1: PR or SRK with pseudo-components, GS/K10 for H₂-rich and vacuum
systems, IF97, Lee–Kesler enthalpy); matdb differs by refusing outside validity and refusing unstated uncertainty.
**Phase.** WK0 freezes this inventory with the stack lock; G-SUB-RESOLVE (M0) re-checks it.

### 53.8 Partial molar calorics (round EDR; EDR repository evidence table)

- **FACT (read from the local FS working tree on 2026-11-28; no git operation was used to establish its revision,
  so the tree's commit is [U] here).** The review inspected the same file at `986403454878a41ae315d4b88664c863264c00d8`.
  `crates/fs-thermochem/src/eos/peng_robinson/partial_caloric.rs` (217 lines) is declared by
  `peng_robinson.rs:28` (`pub mod partial_caloric;`). Quoted from it:
  - `:1` "Source-bound partial molar calorics of one homogeneous PR mixture."
  - `:8` "The caller adds each original species' ideal-reference enthalpy."
  - `:24` "Add the original ideal enthalpy once; flow work is already included."
  - `:30` "Partial volumes can be negative and are not clipped or phase volumes."
  - `:38` "Storage is bounded to 64 records; evaluation and copying allocate nothing."
  - `:77` "In particular this does not admit a two-phase mixture." `:75–:77` leave complete Cv, species ideal
    calorics, source/transport domains and phase stability "with their existing owners".
  - `:79` "Euler identities are sum(x_i hbar_i^R)=H^R and sum(x_i vbar_i)=v; no post-hoc redistribution is used to
    force their floating-point sums."
  - `:81` `pub fn evaluate_density_partial_calorics(&self, temperature: Temperature, density: Density) ->
    Result<PengRobinsonPartialCaloricEvaluationV1<'_>, PengRobinsonErrorV1>`. It applies the constant Péneloux shift
    −(c_i − c_mix) (`:148`, `:151`).
- **What it establishes.** FS can supply the energy and volume carried by one species leaving one homogeneous PR
  state: J/mol and m³/mol, at fixed T and p, on the original component axis. That is the right quantity for a
  species-selective transfer such as a hydrogen purge, a membrane permeate, an absorber's selective uptake or a
  side-draw. A mole-fraction share of the bulk departure is not. It does not establish a PH flash: §53.5's "no PH"
  stands. It does not establish phase admission, or any reference state: the caller adds h_i^ig(T) once, on §55.3's
  `EnthalpyReference`.
- **DESIGN (bridge consequences; no consumer admitted yet).**
  1. The bridge adds each species' ideal-reference enthalpy exactly once, through §55.3's transform for that
     species.
  2. It never subtracts the Péneloux shift again. §55.1's double-shift guard and T-4's bad control extend to this
     path.
  3. It checks the two Euler identities as closures at T-3's tolerance and never forces them.
  4. It keeps negative partial volumes. Clipping one refuses at review.
  5. It calls the function only on a state that tangent-plane stability has admitted as single-phase; a two-phase
     request refuses 921.
- **Admission.** The upstream readmission at G-SUB-RESOLVE lists this capability, and the G-SUB-THERMO case T-11
  (§55.2) qualifies it at an admitted pin that contains it. **No pin moves in this round** (EDR §2 implementation
  order): FD-06 and the stack lock are unchanged, and a first selective-transfer consumer in a §16 unit kernel is
  HYPOTHESIS until T-11 passes.

## 54. Extending matdb for refining: packs, `SpeciesToken`s, pseudo-components, assays, catalysts, materials of construction and corrosion, property methods; the pack emitter

| Piece | Home | Form | Ships | Blocked by |
|---|---|---|---|---|
| Catalogue manifest | `forl-matdb` | FORL TSV of `CatalogueEntry` rows, digest-bound | M0 (reads FS packs only) | nothing (FE-07: reading needs no ruling) |
| `SpeciesToken` + crosswalk | `forl-types` (token), `forl-matdb` (crosswalk) | validated newtype; crosswalk rows | M0 validation; minting after ruling | OPEN-OWN-02, UA-FORL-02 |
| Pseudo-components | `forl-assay` fits; `forl-matdb` `assay` feature (§60.4) | constitutive-v1 FSMODPK, model ID = PC token | M1 isolated fixtures; M3 production | OPEN-OWN-02, -04; UA-FORL-04 |
| Assays | `forl-assay` native dataset | `AssayRevision` records, never matdb | M1 | rights (FE-09, FE-23) |
| Base oils, bitumen, solvents | `forl-matdb` | `material-tsv-v1` OpaqueGrade packs | M2′ internal; M3 packs | OPEN-OWN-02, -04 |
| Catalysts | `forl-matdb` (static); world (state) | `catalyst-support` packs + `MaterialStateId.process` lifecycle | M3 packs; M4 consumer | OPEN-OWN-02, -04 |
| Alloys, refractories | `forl-matdb`; consumer `forl-integrity` | `alloy`, `refractory` packs | M3 compile; M4 promotion | OPEN-OWN-02, -04 |
| Damage mechanisms | `forl-integrity` (K) | open-equation cards + user tables in a `RestrictedClaimSet` | M4 | user API 581/941/939-C copies |
| Property methods | `forl-assay`, `forl-stream` (K; blend-rule cards, §14.10) | registered correlation cards | M1 | oracles O-09, O-11, O-18, O-37 |
| Emitter | `forl-matdb` | `emit`/`place` driving pinned `xtask matdb-pack` | M1 scratch; M3 place | GATE-M3-MATDB |

**FE-02.** M0 `forl-matdb` has no edge to M1 `forl-assay`: the M0 slice is the catalogue reader; pseudo-component
lowering sits behind the `assay` feature (§60.4; earlier drafts said `pseudo-packs`) that first compiles at M1
(fixture-only, non-durable).

### 54.1 Namespace, families and pack IDs

```text
pack-id = "forl-refining-v1-" family "-" subject "-p" rev        ; R1 §4.11, FORL-restricted, ≤ 128 bytes
family  = "alloy" | "catalyst-support" | "pseudo-component" | "material-tsv-v1"        ; R1
        | "refractory" | "property-method" | "damage-mechanism"                         ; proposed here
        | "method-card"                                                                 ; §54.9 (ADR-029)
subject = slug *("-" slug) ; slug = 1*[a-z0-9]      rev = [1-9] *[0-9]
```

- **DESIGN.** Directory `data/matdb/refining-v1/<family>/<subject>/` holds `manifest.tsv` plus one profile source;
  e.g. `forl-refining-v1-alloy-sa387-gr22-cl2-normalized-tempered-p1`. Banned (R1 §4.11, B5 §5.2): `fchem-`,
  `foil-`, `Assayer`, `ProcessRoute`, and `MoleculeId` for a pseudo-component; a banned or unratified prefix refuses
  914 (`pack_prefix_unratified`). The `forl-` prefix is ADR-001 (§0.8), unratified until OPEN-OWN-02.
- **Species packs are the exception.** An FSSPCPK pack ID must equal the `SpeciesId` (§53.2), so it cannot carry the
  prefix. FORL emits species packs only for FS consumers in the M5–M6 worker (§56), behind the collision guard.
- **Namespace independence.** A pack's FORL source digest excludes the prefix string, so a U08 ruling for `frefine-`
  re-renders IDs and FS content hashes while `forl_source_digest` (lineage) is unchanged.

### 54.2 `SpeciesToken` rules

```rust
pub struct SpeciesToken(Box<str>);        // forl-types; R-ST-1; byte-compared, never case-folded
pub struct FsSpeciesIdText(Box<str>);     // an FS ID read as a strict string (INV-OWN-08)
pub enum SpeciesOrigin { FsRead { id: FsSpeciesIdText, fs_rev: FsRev, pack: CatalogueEntryRef },
                         ForlMinted { ruling: OwnerRulingRef } }                    // OPEN-OWN-02
pub enum IsomerClass { UniqueFormula, FsDefined, ForlQualified, Lump }               // Lump is never a species;
                                     // a Lump row sits on an AttributedLump slot of the ComponentLayout (§14.13)
pub struct SpeciesCrosswalkRow { token: SpeciesToken, origin: SpeciesOrigin, isomer: IsomerClass,
    elements: ElementVector, molar_mass: MolarMassPinned, std_state: StdStateId, cas: Option<CasText> }
```

- **R-ST-1 (grammar, DESIGN).** `[A-Za-z0-9][A-Za-z0-9._-]{0,127}` = FS `SpeciesId` ∩ FS identifier. Derivation:
  `SpeciesId` admits `_ + - . ( ) [ ]`, the identifier admits `. _ -`; the intersection is alphanumerics plus
  `. _ -`, first byte alphanumeric, both cap at 128. Such a token is legal as species-pack ID, model ID and
  property-key suffix alike; failure refuses 511.
- **R-ST-2.** FS IDs are read with their FS meaning (`C4H10` = n-butane, §53.2); **reading needs no prefix ruling**
  (FE-07). A species path that meets a basis slot with no crosswalk row refuses 916 (`species_crosswalk_unresolved`).
- **R-ST-3.** FORL mints a **formula** token only for a formula with exactly one isomer in scope: `H2`, `H2S`, `NH3`,
  `C2H6`, `C2H4`.
- **R-ST-4.** Every multi-isomer formula gets a **FORL-qualified non-formula** token after OPEN-OWN-02: C₄+ (FE-07)
  and, stricter than FE-07, C₃H₆ (propene/cyclopropane), C₆H₆, C₇H₈, C₂H₆O. Spelling is UA-FORL-02; R1's
  `forl.n-C4H10`/`forl.i-C4H10` is **not adopted**; the FE-07 reading is name-based (e.g. `<px>.isobutane`). FORL
  never mints `C4H10`.
- **R-ST-5 (amended by FE-35; EDR PH-02).** Lumps (C4=, C5=, C8 aromatics, coke, FAME and RD; FAME and RD are two slots because FAME carries ester oxygen and RD does not, §14.3) are `IsomerClass::Lump`:
  never a `SpeciesToken`, species pack or Gibbs species; elements and heat are carried as for pseudo-components
  (INV-FLG-04). **This ruling is executed by the one canonical `ComponentLayout` (§14.13), not by this list.**
  - *Slot kinds.* A lump is a `ComponentKind::AttributedLump` slot carrying its own element amounts. A boiling-range
    bin is a `ComponentKind::Pseudocomponent` (§54.3). MTBE and ethanol are two separate `DefinedSpecies` slots and
    never share one.
  - *Generated outputs.* Every count assertion, serializer layout, port crosswalk, Gibbs admission rule and memory
    estimate is generated from the layout digest. This table and §14's slot census are readings of it.
  - *Bind refusals.* A crosswalk row whose `IsomerClass` disagrees with its slot's `ComponentKind` refuses at bind. A
    lump presented to a molecular or Gibbs adapter refuses with the 917 subcase `lump_bound_as_molecule`.
  - *Coke.* A conversion of variable coke to elemental carbon refuses `lump_bound_as_molecule` unless an admitted
    transformation card accounts for its hydrogen, sulfur, nitrogen, metals and ash.
  - *Naming.* The review's five kinds map onto FE-35's four plus `ComponentRef::OpaqueGrade` (§54.4): MolecularSpecies
    is `DefinedSpecies`; BoilingPseudoComponent is `Pseudocomponent`; OpenEndpointResidue is a `Pseudocomponent` with
    an open endpoint, or `Unresolved` while it is uncharacterized. FE-35's names govern.
- **R-ST-6 (collision guard).** At bind time, a FORL token or pack ID equal to an FS ID in the bound corpus or the
  FORL catalogue is accepted only with identical bytes; otherwise 911 (`matdb_id_collision`). Cross-store uniqueness
  is FORL policy (FE-07).
- **OPEN-FLG-01 (spelling, timing).** Default: no species token is minted; defined species are keyed by `tbp5c-v1`
  basis-registry slot names (registry IDs, R1 §4.1), and the crosswalk attaches tokens only after OPEN-OWN-02 and an
  FS answer to UA-FORL-02.

| `tbp5c-v1` defined slots (R1 §4.2) | FS at `819d36bd96` | Class | Action |
|---|---|---|---|
| N₂, O₂, CO, CO₂, H₂O, C1, C3, nC4 | species packs `N2 O2 CO CO2 H2O CH4 C3H8 C4H10` | FsDefined | read now |
| H₂, H₂S, NH₃, C2, C2= | no gas species (H₂S, NH₃ only as aqueous claims) | UniqueFormula | contribute upstream (UA-FORL-29), then read as FsDefined; else mint after ruling |
| C3=, iC4, iC5, nC5, benzene, toluene, MTBE, ethanol | none | ForlQualified | mint after ruling + UA-FORL-02 |
| C4=, C5=, C8 aromatics, coke, FAME, RD (six slots, §14.3) | n/a | Lump (`AttributedLump` slot, §14.13) | never a species; carries its own elements |
| elemental S | orthorhombic S (solid claims) | material | read as `MaterialStateId` |

### 54.3 Pseudo-components

```rust
pub struct PseudoComponentId(Digest32);  // domain "refining.pseudo-component.v1", prefix-independent (§54.1)
pub struct PseudoBinding {               // B3 §3.1 amended: no generated SpeciesId
    pseudo_id: PseudoComponentId, model_id: ModelIdText,  // rendered PC token = constitutive model ID
    surrogate_elements: Option<ElementalAssayRef>, fit: ModelRef, reference: StdStateId }
pub struct PcParams { tc: KelvinPinned, pc: PascalAbs, omega: f64, molar_mass: MolarMassPinned,
    peneloux_c: M3PerMol, tb: KelvinPinned, sg60: f64, ig_cp: LeeKeslerIgCpRef, rights: RightsLabel,
    uncertainty: ForlParamUncertainty }  // FS model params carry none (§53.3) → UA-FORL-21
```

- **Identity.** R1: `PseudoComponentId = H(basis rev, cut, endpoints+pressure, method+version, fitted-param digest)`,
  token `forl-pc-v1-b0450-b0451-<64hex>`. **DESIGN (DR-X2-11):** the digest also covers the temperature unit tag;
  endpoints are integer mK (no affine °C), pressure Pa absolute with its AET convention. Length 11 + 6 + 6 + 64 =
  87 bytes: passes R-ST-1 and the 128-byte model-ID cap (X2 compiled it 2/2 byte-equal).
- **Departure from B3 (DESIGN).** `PseudoBinding.generated_id: SpeciesId` is dropped: `PengRobinsonComponentV1` takes
  no species ID (§53.5), so a PR flash never needs one, which removes the E050 risk. A Gibbs or species path that
  asks for a pseudo-component refuses 917 (`pseudo_bound_as_species`).
- **Storage.** A characterisation set is constitutive-v1 FSMODPK packs, family `pseudo-component`: one model per bin,
  law `peng-robinson-pure` v1 with the kitchen card's parameter names, plus `specific_gravity_60f` (unit `1`) and
  validity axes T, P. Count: ⌈180/128⌉ = 2 packs per `tbp5c-v1` set (`constitutive.rs:20-22`); ⌈900/128⌉ = 8 for
  `tbp1c-v1`; 1 for a ≤ 64-lump projection. Cut, basis and method stay in the FORL catalogue row; FS sees only model
  IDs and parameters. That is the honest fallback for UA-FORL-04.
- **Worked bin (TOY).** Bin k covers [−50 + 5k, −45 + 5k) °C; k = 100 → [450, 455) °C → Tb = 452.5 °C = 725.65 K
  (725,650 mK). The method (RD80, RD87, Kesler–Lee or Twu; RR6 §1.4) maps (Tb, SG) to Tc, Pc, ω, M. Péneloux c is
  **fitted**, c = v_PR(288.71 K, 101.325 kPa) − M/ρ_obs, and named as fitted (AGENTS.md:267). RR6 §1.4 accuracy
  (Tc ~1%, Pc 3–5%, M 3–5%, worse above 850 K and for K_W < 10.5) becomes `ForlParamUncertainty` until UA-FORL-21.
- **Rights (FE-23, OPEN-OWN-04).** Tier-A-fitted parameters are packed only if OPEN-OWN-04 rules derived parameters
  redistributable (default: internal). Anything touching a `TierCInternalCalibrationOnly` row is never packed; a
  `ReferenceOnlyNoDerivedFit` row (ASY-04) never enters a fit (509).

### 54.4 Assays and graded products

- **DESIGN (B3 §3.2; the G-PACK fallback keeps assays native).**
  `AssayRevision{grade, batch_or_composite, method, sampling, observed_at, available_at, units, curves, custody,
  data_use, source}` lives in `forl-assay`, never in matdb. Raw artifacts are immutable, kept by digest; conversions
  (D86/D2887/D1160/D2892 → TBP, rebinning, molar conversion) are evidence-linked derived records; extrapolation that
  invents residue refuses.

| Lane (RR5 §6; FE-09, FE-23) | Sources | Licence class | Uses |
|---|---|---|---|
| Tier A seed | ASY-12 DOE SPR (16 XLS); ASY-13 NOAA ADIOS (1,460, per-record provenance); ASY-15 COA (9,076, CC BY 4.0); ASY-09 ANP (~79); ASY-14 ECCC (124, OGL-Canada) | redistributable with attribution | fit (ASY-12 only after BD-375's P0 rights determination, §49.3); pack after OPEN-OWN-04 |
| Tier C vendor | ASY-01 ExxonMobil (42), ASY-02 bp (36), ASY-03 Equinor (46) | `TierCInternalCalibrationOnly` | internal fits only under a `UseGrant` with `Fit` (§49.3; FE-37); never packed |
| Reference only | ASY-04 TotalEnergies (58) | `ReferenceOnlyNoDerivedFit` | comparison; never fitted |

R1 §4.3 lists `SRC:ASY-01..04` as Tier C internal; FE-09/FE-23 move ASY-04 to reference-only.

- **OpaqueGrade cards.** Base oils, bitumen and solvents are `ComponentRef::OpaqueGrade{grade: GradeToken, …}`:
  FORL-internal records at M2′ (three specialty archetypes), then `material-tsv-v1` packs after OPEN-OWN-02/04, which
  chemistry ingests as `OpaqueGrade` (B5 §5.1). Properties: kinematic viscosity, VI, flash, pour, penetration,
  softening point; licensed method tables (ASTM D2270 etc.) stay user-supplied (OPEN-OWN-04).
- **Recognition.** RR6 §1.1: whole-crude properties, a D2892 TBP to about 400 °C AET, D5236 residue and 10–20 cut
  property sets. The `AssayRevision` fields mirror that.

### 54.5 Catalysts

- **DESIGN.** What a catalyst *is* is static data in `catalyst-support` packs (material-tsv-v1): bulk and particle
  density, pore volume, surface area, crush strength, c_p, k. Identity is `MaterialStateId{chemistry: "<support +
  metals>", phase: "solid", process: fresh|presulfided|spent|regenerated|rejuvenated, revision}`: FS's own process
  field carries the lifecycle (FE-07). What it is *doing* (activity, selectivity, deactivation) is world state driven
  by interim lumped/LHHW kinetics (OPEN-OWN-10; UA-FORL-09); catalyst life (RR6 §7.5: 2–5 years) is a world clock,
  not a property. Vendor datasheets are proprietary and enter only as user rows in a `RestrictedClaimSet` (§54.6).
  FS has dense alumina only (AD96/AD995/α), not a γ-alumina support: every support is new. Serves DC-CAT-TA, DC-WO;
  UnitEngineer, Reliability.

### 54.6 Materials of construction, corrosion and damage

```rust
pub struct RestrictedClaimSet {         // in-process only; never serialized, never packed (FE-23)
    claims: fs_matdb::ClaimSet,         // via insert_claim (lib.rs:1287); licence string non-empty
    rights: RightsLabel,                // single home §28.10 (forl-types, S0): tenant/wall/licence/source sets;
                                        // monotone derivation in forl-src (§49.3)
    source_digest: Digest32 }           // the user's table bytes, never copied out
// The mechanism-card type has one home, Part III §21.6 `MechanismCard` in `forl-integrity`; Flange owns only where
// its constants come from:
pub enum ConstRef { Pack(CatalogueEntryRef), User(RestrictedClaimRef) }   // bound by `MechanismCard.params`
// Card outputs are Claims entering ModelledUncalibrated (§8.1), colour Estimated until IW-02 qualification.
```

- **Alloys and refractories (DESIGN).** Subjects: Cr-Mo P5/P9/P11/P22/P91, A106/A516/A387, 321/347/410/405, 825,
  800H, duplex, HK/HP, castables, ceramic fibre. `MaterialStateId.process` names the heat treatment
  (`normalized-tempered`) or a service-exposed state. Open physical data go to packs (E(T), k(T), α(T), ρ). Code
  values (ASME II-D allowables, API 579-1 Larson–Miller, API 941 Nelson curves, API 939-C McConomy curves) are
  licensed and stay **user-supplied** (IW-01, IW-02 [U]; E089). FS seed-v1 grades (304/316/347/625 …) are read,
  never re-packed.
- **Mechanism cards (IW-01; RR6 §7.2–7.3).** About six laws in `forl-integrity` (K, M4), with `Estimated` outputs until qualification:
  high-temperature sulfidation (McConomy/Couper–Gorman); naphthenic acid (TAN, velocity, T); HTHA (API 941 8th ed.
  2016); NH₄HS (K_p) and NH₄Cl/HCl overhead; PTA/CUI/amine/HIC screens; creep (Larson–Miller). Each is a FORL
  open-equation law whose constants come from a pack or user table, with a validity box; RBI follows API 581 4th ed.
  (Jan 2025) with user tables.
- **Damage state (DESIGN; EDR PH-15; the state registry's home is §21.6).** Flange supplies constants, never
  state.
  - *The registry.* Mechanism-specific state is a `MechanismState` registry in `forl-integrity`. It covers the
    thickness profile and pitting distribution, crack size and orientation, creep damage, fatigue cycle count,
    hydrogen-attack exposure and damage, and the deposit and insulation-moisture state.
  - *What a pack row binds.* A pack or user-table row binds the constants of the law that evolves one named state. A
    law row that names no state field fails PK-9's consumer check.
  - *Screens.* A Nelson curve (API 941) or McConomy curve is a screen on current conditions. A crack can grow at
    unchanged thickness, so a screen alone never mints a remaining-life estimate.
  - *Signoff.* The no-mechanical-signoff limit is unchanged.
- **Why downstream.** FS's extension plan routes corrosion into `fs-material`/`fs-solid` (extend plan `:1037`), but
  `fs-material` is frozen by `enumeration-ratchet.json`, and refining screens are domain data, not domain-general
  physics; RR1 G10 places them **Down**.
- **OPEN-FLG-02.** The `RestrictedClaimSet` gives licensed tables FS's query honesty (validity refusal, `no_claim`)
  without packing; the library admits any non-empty licence (`lib.rs:751-762`). Default if FS review objects: the
  rows sit in `forl-store` with FORL-side validity checks and no FS query path.
- **Recognition and seats.** An inspector sees IOW sulfidation/TAN/HTHA screens and RBI damage factors; fouling ties
  in (RR6 §7.1: preheat recovers 60–70% of CDU heat; fouling cuts CIT by 10–40 °C). Serves DC-WO, DC-DEFER, DC-MOC
  (a TAN or sulfur slate change triggers metallurgy review), DC-CAPEX; Reliability, Hse, CapitalAllocator,
  CrudeTrader (opportunity crudes).

### 54.7 Property methods

```rust
pub struct PropertyMethodCard { id: PropMethodId, method: CharMethodId, version: u16,
    inputs: Vec<PropKey>, output: PropKey, additivity: Additivity,      // R1 §4.5 tags
    constants: Vec<NamedConst>, validity: ValidityBox, accuracy: UncertaintyRef,
    oracle: Option<OracleId>, status: OracleStatus /* Estimated until the two-source check */ }
```

- **DESIGN.** Correlations run as FORL kernels in `forl-assay` (characterisation) and `forl-stream` (blend-rule cards,
  §14.10; there is no `forl-blend` crate in the §60 map), with constants
  and validity as registered cards, optionally emitted as `property-method` constitutive-v1 packs (law = method ID,
  parameters = constants; RR1 G1). Methods (RR6 §1.4–1.6, §2.5): RD80/RD87, Kesler–Lee, Lee–Kesler ω, Twu, Watson
  K; Lee–Kesler ideal-gas c_p; RVP^1.25 index; Refutas (ORC-37: 14.534/10.975); D4737 cetane index (ORC-09: 45.2);
  shrinkage (ORC-07; C033 PART: StdVolume needs a card; FE-01: `IdealVol60` is non-conserved); Wiehe S_BN/I_N.
- **Why FORL kernels and registered cards (DESIGN; R4-cc_J-10).** FrankenSim has no petroleum characterisation or
  blending (§53; C018 VER), and these correlations are refining-specific, so ADR-022's upstream route for
  domain-general card data (UA-FORL-29) does not fit them. They are K-layer kernels, so they take no `Cx`, clock, RNG
  or IO (INV-OWN-02; FE-02) and replay with the stream state they feed (§61.5). They are registered cards with
  validity boxes, not inline formulas, for two reasons: an unregistered linear average (volume-weighted sulfur,
  linear RON) is the defect G-SUPPORT refuses (C033 PART), and §20's planner–truth gap must be a declared difference
  between cards, not an accident of code. A new correlation is therefore a `PropertyMethodCard` with an oracle row
  (§64.7), placed in the crate that consumes it: `forl-assay` for characterisation, `forl-stream` for blending.
- **Oracle gating (B7:486).** ORC-09, ORC-11, ORC-18 and ORC-37 stay `Estimated` until the two-source check at M1
  (G-VV-RG2-01, to which GATE-M1-ORACLES points); ORC-18 then stays `SourceVerified` through M1 and is `Executable`
  only at the M2 arm (below; lead ruling at EDR close). Serves DC-BLEND, DC-CRUDE, DC-LAB; Planner, ProductMarketer,
  CrudeTrader.
- **ORC-18's single admission schedule (DESIGN; FE-11; EDR DL-07).**
  - *The schedule.* ORC-18 (PR78 against NIST) is `SourceVerified` through M1, including G-SUB-THERMO's M1 arm. It is
    `Executable` only at G-SUB-THERMO's M2 arm, where T-8 compares the remap with an independent PR78.
  - *Receipts.* A source-only receipt never satisfies an executable comparison.
  - *The importer.* The oracle-registry importer rejects a phase/arm row that requests both `SourceOnly` and
    `Executable` for the same oracle instance.
  - *Dependent claims.* PR78-dependent claims stay withheld until the `Executable` receipt exists, and the receipt
    carries its arm and scope.
  - *One registry row.* BD-093, BD-110, BD-326 and the §64 oracle table are generated from that one registry row
    (EDR-12).

### 54.8 The catalogue manifest and the pack emitter

```rust
pub struct CatalogueEntry { pack_id: PackIdText, family: PackFamily, fs_format: FsFormat, // FSMATPK|FSMODPK|…
    fs_content_hash: [u8; 32], forl_source_digest: Digest32, fs_rev: FsRev, compiler_semantics: u16, // 13
    toolchain: ToolchainId, rights: RightsLabel, consumer: Option<ConsumerRef>, status: EntryStatus }
pub enum EntryStatus { FsRead, Fixture, Compiled, Promoted }          // Promoted needs PK-9
pub struct EmitRequest { source: PackSourceRef, fs: FsRevBinding, out: ScratchDir }
pub struct EmittedPack { pack_id: PackIdText, fs_format: FsFormat, fs_content_hash: [u8; 32],
    forl_source_digest: Digest32, receipts: [CompileReceipt; 2] }
pub enum Destination { Scratch, ForlTree { family: PackFamily, subject: SubjectSlug },
                       NoEmit { reason: RefusalCode } }
fn emit(req: &EmitRequest) -> Result<EmittedPack, Refusal>;
fn place(p: &EmittedPack, d: Destination) -> Result<PlacedPack, Refusal>;  // ForlTree needs OPEN-OWN-02 + -04
```

- **Emitter rules (DESIGN; chemistry plan §32.7 as the model).**
  - **E-1.** `emit` writes TSV only and runs `cargo xtask matdb-pack` in a separate read-only FS checkout at the bound
    rev. FORL never writes FS binary formats (DR-X2-3 kills lifting upstream artifact semantics).
  - **E-2.** 2/2 byte-identical output, also across two checkout roots; relative source paths only, since FS accepts
    absolute ones (§53.4). A path-dependent hash triggers UA-FORL-25.
  - **E-3.** `redistribution permitted` is written only if every row's `RightsLabel` (single home §28.10; derivation in
    forl-src, §49.3) permits redistribution of derived
    content; otherwise the request never reaches the compiler (509 or 508).
  - **E-4.** One profile per pack; caps checked before the call (§53.4); never overwrite (`output_exists`); a change
    bumps `-p<rev>`; material cards supersede via `cards.rs:631`.
  - **E-5.** `place(ForlTree)` refuses 914 until OPEN-OWN-02 and relays the owned 509 `derived_redistribution_prohibited` payload from the Source rights boundary (`forl-src::RightsOps`) until OPEN-OWN-04; MatDB raises no local 509. Fixtures are `Scratch`: an
    isolated store, never committed, never ingested next to production entries.
- **Digest rules (DESIGN).** The FS content hash binds bytes; the FORL source digest (BLAKE3 over the `forl-types`
  canonical encoding, temperature unit included) binds meaning. The catalogue digest is BLAKE3 over all FORL entries
  sorted by `pack_id` bytes. It is **not** the FS corpus seal and is never compared with it: FS's `live_digest`
  hashes length-framed (pack id, content hash, kind) under its own domain (`fs-matdb-store/src/lib.rs:1169–1189` at
  `819d36bd96`), while FORL's entries also carry rights, compiler data and consumers, so the preimages differ. PK-7
  and W-1 consume the native FS seal as issued and record it beside the catalogue digest; parity compares the sorted,
  complete (pack id, kind, content hash) inventory from both sides and the pinned query answers, through each side's
  supported interface, and binds both digests in the parity receipt. Planted controls: a missing pack and a same-id
  changed pack fail parity; a FORL-only consumer-metadata change moves the catalogue digest and keeps inventory
  parity (R4-cod_1-06). At load each pack decodes through its
  format's `from_bytes_verified(expected, bytes)` (§53.4), with distinct outcomes (FE-06): pack hash mismatch 505;
  bound catalogue digest differs **915** `forl_catalogue_changed` (exit 6, distinct from 502); missing pack 506;
  unknown format 912/913.

**Invariants.** INV-FLG-03: `SpeciesToken`, `MaterialStateId` text, `PackIdText` and `PseudoComponentId` are four
newtypes with no conversions (FE-07). INV-FLG-04: a pseudo-component or lump is never a `SpeciesToken`, `MoleculeId`,
species-pack ID or Gibbs species, and its `ComponentKind` is fixed by the layout digest (FE-35). INV-FLG-05: nothing leaves `Scratch` before OPEN-OWN-02 and -04. INV-FLG-06: the
collision guard (R-ST-6). INV-FLG-07: restricted classes are never packed; ReferenceOnly data are never fitted.
INV-FLG-08: every bound pack is hash-verified.

| G-SUB-PACK case (B3 G-PACK; FE-07 staging) | M0–M1 | Production (after OPEN-OWN-02/04) |
|---|---|---|
| PK-1 2/2 byte-identical compile per valid source at the bound rev and toolchain | FS packs + scratch fixtures (B3 probe: crmo-p22, refractory, catalyst-support, H2, C2H6, pc-demo) | re-run on `refining-v1` |
| PK-2 same bytes from two checkout roots (E-2) | yes | yes |
| PK-3 negative controls: invalid_species_id, species_pack_id_mismatch, unsupported_species_phase, invalid_unit, redistribution_refused, unsupported_manifest_schema, output_exists, mixed_source_profiles | yes | yes |
| PK-4 the rev admits `constitutive-v1` and `--material-state` (the older binary refused both) | yes | yes |
| PK-5 independent decoder; wrong-hash, unit, profile, path, duplicate, rights tests | yes | yes |
| PK-6 collision guard: equal ID, different bytes → 911 | fixture | full FS corpus + catalogue |
| PK-7 store parity: identical canonical (pack id, kind, content hash) inventory and pinned query answers between the worker's sealed store and `forl-matdb`; the native FS seal and the catalogue digest are recorded separately in the receipt | test-only | test-only |
| PK-8 rights: no Tier C / ReferenceOnly row reaches E-3 (count/absence tests, FE-09) | yes | yes |
| PK-9 promotion: preserve the source; compile, ingest and test the unsupported-state refusal; exercise the physical consumer. Lower each consumer's `MaterialRequirement` (§15.4) to a W-1 `DiscoveryRequest`; require `DiscoveryStatus::Complete` on the exact material and domain plus a separate evidence-floor check (FS expansion plan :325, :393–400; B3) | per promoted family (fixtures; §66.2) | per family |
| PK-10 upstream acceptance (UA-FORL-29) | n/a | Per contributed family: FS accepted the source at a named FS rev; its own compiler, store and physical-consumer tests pass with the contribution (FS delivery steps 1–4); source and compiled pack digests are pinned. At that rev FORL binds the upstream entry as `FsRead` and re-runs PK-6. Retire a FORL duplicate from new bindings while keeping old digest-pinned replays. Count completed FS consumer requirement sets per use case and domain |

The qualification report names cases and denominators. **G-M3-MATDB** (canonical §66 row; GATE-M3-MATDB alias): after
OPEN-OWN-02 and -04, the planned family and first-consumer inventory and its eligible (redistribution-permitted)
manifest subset are frozen before production compilation; the eligible set must be nonempty, and 100% of it
compiles 2/2 with the pinned `xtask matdb-pack` (B5). Entries stopped before the compiler (E-3: 508/509) are listed
by family and are outside the compile denominator. The report prints planned, eligible, compiled and
consumer-qualified counts per family. An empty eligible set is a scoped Pending with its reason, never a 100% pass;
an eligible manifest omitted from the run fails the report; a family claim also needs PK-9 at its consumer phase
(R4-cod_1-08). PK-1..PK-8 re-run (FE-07); with either ruling missing, BD-248's scoped Pending applies. **Fallback:** retain only
valid, independently identified packs; refuse new semantic profiles; keep assays native. **Failure modes:** a
licence-laundered `permitted` row (PK-8 + E-3 static check); a prefix flip after packs exist (prefix-independent
source digest + 914); an FS duplicate across stores (PK-6).

### 54.9 Method packs for the virtual laboratory (track A03; ADR-029)

**DESIGN (EDR A03, PH-07). The track's home and its nine fields are §20.13; this subsection owns only the
catalogue data that track binds. The benefit is HYPOTHESIS until G-XT-03 passes.**

```rust
pub struct MethodPackRow {                       // forl-matdb (V) lowers it; forl-lab (K) receives constants injected
    method: TestMethodId,                        // type owned by forl-claim (K0; lead ruling, §60.3): standard + edition
                                                 // (§20.13); the pack row carries it as an opaque forl-types strict-string
                                                 // id, bound at the composition root
    quantity: ObservableQuantity,                // with `method`, exactly one MethodObservableKey per row
    card: LabModelCardId, law: ForlLawId, constants: Vec<NamedConst>,   // `card` likewise: an opaque strict-string id,
                                                 // bound to forl-lab's type at the composition root
    domain: ValidityBox,                         // includes the method's stated exclusions (e.g. D4737 and biodiesel, §20.13)
    precision: Option<PrecisionRef>,             // repeatability r and reproducibility R where the rights permit
    rights: RightsLabel, source: CatalogueEntryRef }
```

- **Storage and layering.**
  - *Packs.* Family `method-card`: constitutive-v1 FSMODPK packs whose law is the method-card ID and whose parameters
    are its constants, as §54.7's `property-method` packs.
  - *Layering.* `forl-lab` is K and cannot depend on `forl-matdb` (V). `forl-matdb` therefore lowers each row into a
    `LabModelCard`'s constants, and the composition root injects them, exactly as §55.1 does for the bridge.
  - *Contract specs.* `forl-contract` sees none of this. It names a spec by `TestMethodId` and receives
    `Claim<MethodObservable>` as data (§29.10 for A11's contract use; §60.2).
- **Rules.**
  - *One key per row.* Two editions are two rows. A row requested under another key refuses
    `method_observable_mismatch`: D4737 never serves D613.
  - *Licensed material.* Licensed method text and licensed precision tables stay user-supplied (OPEN-OWN-04, as §54.6's
    code tables) and enter as a `RestrictedClaimSet`. Only constants whose source licence permits redistribution are
    packed (E-3).
  - *Domains.* An out-of-domain request returns `OutOfDomain` from `forl-lab`, never a clamp.
- **Phase.** An M1 slice for the first deliverable's keys (D5191 DVPE, `CetaneIndexD4737`, and the separate D613 and
  D6890 keys), held as FORL-native method-card records in `forl-lab` (BD-360; the fallback below) while production
  packs wait on OPEN-OWN-02 and OPEN-OWN-04; the `method-card` packs (BD-370) and the full track at M3.
- **Acceptance (pack arm of G-XT-03; canonical row §66).**
  - *Required behaviour.* Two editions of one method compile to two rows with distinct digests. A cross-key request
    refuses `method_observable_mismatch`. A row missing its domain exclusion fails PK-9's consumer check.
  - *Honest control.* ORC-09 (CCI = 45.200 at D = 0.85, T₁₀/T₅₀/T₉₀ = 215/260/310 °C and 51.727 at D = 0.84,
    T₁₀/T₅₀/T₉₀ = 220/270/330 °C, tolerance 1e−3 (R6 O-09)) is reproduced in domain from the packed constants.
  - *Planted defect.* A row that packs a Tier C precision table must stop at E-3 (509).
- **Fallback.** Method cards stay FORL-native records in `forl-lab` with no packs, as the G-PACK fallback keeps assays
  native.

## 55. The thermo bridge and certified regions

| Region | Method (bridge) | Status | Why |
|---|---|---|---|
| Dry light ends and naphtha VLE, ω ≤ 0.49, no free water, trace H₂ | PR76 `two_phase_flash_pt` + stability, with a sourced k_ij for every pair that involves N₂, CO₂, H₂S or H₂ (`PrPairParams`, §55.1) | **certified-candidate** (G-SUB-THERMO incl. T-9) | FS kernel exists and takes k_ij (`peng_robinson.rs:119`, `:226-266`); dry PR is "adopt" (B3) |
| Steam and water | IF97 forward points (Region 1 300 K / 3 MPa; Region 3 650 K / 500 kg/m³) | **certified-candidate** | B3 TARGET; FS IAPWS present (C018); IF97 identity checked, not assumed (OPEN-FLG-04); an IF97 enthalpy reaches another port only through §55.3's registered transform |
| Named validated tables | low-order tables per named case | certified within the named case | G-THERMO fallback (B3:779) |
| Heavy cuts, 0.49 < ω ≤ 1.5 | PR78 via the ω-remap (§55.1) | **uncertified** | DR-X2-9; no calibrated oracle (UA-FORL-11) |
| H₂-rich (HT/HCU recycle, reformer net gas) | PR76 refuses; GS/Chao–Seader absent | **uncertified** | UA-FORL-06, -10, -11 |
| Free water, aqueous | staged immiscible water phase | **uncertified** | CONTRACT `:3754`; UA-FORL-07 |
| Electrolyte (amine, SWS, NH₄HS) | not in the bridge; L1 shortcut cards | **uncertified** | UA-FORL-24 |
| Near-critical; reactive | refuse (922); out of bridge scope | n/a | B3 |

**Qualified basis = dry PR + IF97 + validated tables** (DR-X2-9 default). **INV-FLG-09:** an uncertified family is
capped at `ModelledUncalibrated` (OPEN-R1-12), scored only as an `uncertified` scenario family, never on a qualified
leaderboard (926), and G-SUB-THERMO cannot promote it. **OPEN-FLG-04 (is FS's IAPWS kernel IF97?):** default — the
steam region stays uncertified until T-1 reproduces the published IF97 points through it.

### 55.1 Bridge shape

```rust
pub struct PrComponentParams { tc: KelvinPinned, pc: PascalAbs, omega_src: f64, omega_eff: f64,
    alpha_law: AlphaLaw /* Pr76 | Pr78Remap */, molar_mass: MolarMassPinned, peneloux_c: M3PerMol,
    domain: ValidityBox, source: CatalogueEntryRef }        // K-level FORL type, lowered by forl-matdb (V)
pub struct PrPairParams { a: SlotKey, b: SlotKey, law: KijLaw,
    domain: ValidityBox, source: CatalogueEntryRef }
pub enum KijLaw { Constant(f64), LinearInT { at: KelvinPinned, kij_at: f64, dkij_dt_per_kelvin: f64 } }
pub enum ThermoReplayMode { Recompute, Recorded { receipt: Digest32 } }
pub struct ThermoScope { host: HostScope, worker_invariant: bool, weakest_dep: DeterminismClass }  // FE-08
// FlashSpec, FlashCondition, FlashReceipt and trait PropertyPackage exactly as B3 §4 / R1
```

- **Layering (DESIGN; INV-OWN-01).** `forl-thermo-bridge` (K, M1, no default features) is the sole `fs_thermochem`
  importer, reaches `fs_qty` types only through `forl-qty::fs_boundary` (INV-FLG-01, §56.1), and never imports
  `fs_matdb`: `forl-matdb` (V) lowers catalogue entries into `PrComponentParams` and `PrPairParams`, and the
  composition root injects them (K and E cannot depend on V). ≤ 64 components per flash (FS cap; B1 uses ≤ 40 lumps
  per unit). Each 180-bin → lump reduction is a `CutReductionRef` checked for invariance on whole-stream decisions
  (DR-X4-13; B3:370-434); failure refuses 925.
- **Card adapter (G4 Down first; UA-FORL-20).** Read `critical_temperature`, `critical_pressure`, `acentric_factor`,
  `molar_mass`, `peneloux_volume_shift` by name with dims checked (K, Pa, 1, kg/mol, m³/mol). The lowered
  `PrComponentParams` and `PrPairParams` are bound to the exact catalogue entries and parameter claims they came
  from, including the digest of their FORL-side `ForlParamUncertainty` record (§54.3; FS model parameters carry
  none, UA-FORL-21), and the bridge keeps a digest of each
  applicable FS `PropertyUsageReceipt` where FS emits one. Rights and uncertainty are verified before injection and
  composed into the flash claim (INV-FLG-10). The intersection of the card's validity box and every pair row's box
  is the qualified domain (106 outside it; 203 when a decision-input parameter has no stated uncertainty). Parity:
  kitchen propane and n-butane cards (§53.6), plus a control whose uncertainty record is missing: it decodes and
  compiles but refuses 203 at decision use (R4-cod_1-07).
- **Binary interactions (DESIGN; UA-FORL-30).** FS’s PR accepts an n × n `binary_interactions` matrix with a zero
  diagonal and symmetry within `KIJ_TOL`. An empty vector gives all zeros (`peng_robinson.rs:119, :226–266`).
  The FORL catalogue supplies unordered pair rows with a source, rights, uncertainty and validity. The bridge
  binds them by canonical slot pair and catalogue digest, checks each pair’s domain and emits an explicit matrix.
  Hydrocarbon–hydrocarbon pairs may use zero when the profile permits it, with an `Assumed` provenance leaf.
  Each pair involving N₂, CO₂, H₂S or H₂ needs an in-domain sourced value. A sourced zero counts. An unsourced pair
  refuses with `FORL-REF-927 binary_interaction_unsourced` (exit 5, §60.9), with the missing pair in the typed
  fix. A supplied value outside its validity box refuses
  106. Pair order and component ordering must agree in the receipt. Certified PT/PH initially uses constant k_ij.
  At a requested temperature, a pinned temperature law can yield a matrix for uncertified PT comparison. Admit it
  to qualified enthalpy or PH only after derivative-aware parity and closure tests pass.
- **PR78 through PR76: an exact algebraic remap (DESIGN, verified by test).** PR's α = [1 + κ(1 − √T_r)]² depends on
  ω only through κ (`peng_robinson.rs:378-379`), so passing ω′ = κ76⁻¹(κ78(ω)) makes Z, ln φ, H^R and S^R equal to
  PR78's. *Derivation:* κ76(ω′) = 0.37464 + 1.54226ω′ − 0.26992ω′² peaks at ω′ = 1.54226/(2 × 0.26992) = 2.857 with
  κ = 2.578; κ78(ω) = 0.379642 + 1.48503ω − 0.164423ω² + 0.016666ω³ (RR6 §2.2, ω > 0.49) reaches 2.578 at
  ω ≈ 1.763. Worked (my calculation): ω 0.6 → κ78 1.21507 → ω′ 0.61007; 1.0 → 1.71692 → 1.07113; 1.5 → 2.29348 →
  1.8308. **Box** 0.49 < ω ≤ 1.5 keeps ω′ ≤ 1.83, clear of the ill-conditioned peak; beyond it refuses 921.
  *Caveat:* ω also seeds Wilson K (`flash.rs:163`, `:382`), and FS warns Wilson can miss a split (`:130`), so every
  remapped flash also runs tangent-plane stability (`stability.rs:130`); disagreement refuses 922.
  **OPEN-FLG-03:** is the remap an "adapter" (AGENTS.md:263) or must it wait for UA-FORL-27? Default: enabled only
  in uncertified heavy families; identity tested against an independent PR78 at 10⁻¹² relative on ln φ; never
  certified before O-18 is executable (FE-11; §54.7: `SourceVerified` through M1, `Executable` at G-SUB-THERMO's M2
  arm).
- **PH flash (C019 PART, route b).** An outer bracketed 1-D solve on T against the **total** molar enthalpy of the
  PT flash, about 2× RR1's 300-line estimate. For PT vapour mole fraction β, solve
  H = (1 − β)·H_L(T, P, x) + β·H_V(T, P, y), where each phase's H is Σ (phase mole fraction)·h_i^ig(T) plus that
  phase's FS translated residual enthalpy. FS's translated residual already contains the Péneloux term
  (H^R_tr = H^R_PR − p·Σ x_i c_i, `peng_robinson.rs:138–146`; `residual_enthalpy_j_mol` uses the translated Z,
  `:1153–1155`, `:1220–1225`), so the bridge never subtracts it again: for propane at 3 MPa a second subtraction
  would shift H by 14.2178 J/mol (322.43 J/kg). A mass-specific target converts once with the feed molar mass. T-4
  carries a nonzero-shift two-phase known answer, the single-phase limits and a bad control that applies the shift
  twice (R4-cod_1-05). h^ig from
  NASA-9 (`lib.rs:747`) for defined species with NASA-9 packs, Lee–Kesler c_p for pseudo-components. **One reference
  state per `PropertyPackage`:** mixing a formation basis with a sensible-only basis, or the free `species.tsv` labels
  of §53.2 without a declared equivalence, refuses 924. §55.3 extends the rule across packages and units (EDR PH-04). No bracket → 923. Route (c), Lee–Kesler correlations, is the
  L1 enthalpy; route (a), `fs-material` PH via the worker, is parity only (W-3).
- **Remote granularity (DR-X2-2).** A worker round trip is about 18–24 µs CPU against 1.1–12 µs per PR evaluation,
  so per-evaluation remoting would cost 18/12 = 1.5× to 24/1.1 ≈ 22× the evaluation. **INV-FLG-11:** only whole
  PT, PH or solve requests go remote.

### 55.2 Determinism and replay (INT-5; FE-08)

- **FACT.** FS disclaims cross-ISA bit stability (CONTRACT `:2775`); its classes are `Deterministic`,
  `DeterministicPerIsa`, `Fast` (`docs/DETERMINISM_CLASSES.md:12-16`).
- **DESIGN.** Thermo outputs carry `ThermoScope`: host scope `one-host`, worker/batch invariance tested separately at
  1/2/4/8 workers (G-SP-08), and the weakest dependency's class. One-host perturbation never establishes cross-host
  replay. Cross-host replay uses `ThermoReplayMode::Recorded`: the C0 integer transfer derived from a flash is
  replayed from the recorded `FlashReceipt` digest, not recomputed, so C0 records stay byte-identical across the
  target matrix (G-SUB-REPLAY) while recomputation is checked per host. "C1 for one-host thermo" stays withdrawn
  (DR-23).
- **Generation and verification are separate scopes (DESIGN; EDR PH-01; exact apportionment's home is §14.11 and
  §14.13).**
  - *The pattern.* Recorded-flash replay is the correct pattern. The flash is C1 one-host *generation*; the integer
    transfer it produces is C0 *verification*. An integer output type never implies cross-ISA generation.
  - *Projection.* Every projection of a flash result into C0 amounts goes through §14's exact apportionment over
    canonicalized integer weights, with checked i128 and stable ties. That covers phase-split amounts, a lump
    reduction's inverse and an MTHS map. A projection never uses `floor(f · X)` in binary64.
  - *Counterexample (FX-EDR-02, home §14; recomputed).* At X = 2⁵⁴ − 1 with weights (0.5, 0.5), binary64 rounds X to 2⁵⁴ and each floor
    is 2⁵³ = 9,007,199,254,740,992, so the remainder is −1. The exact split is X//2 and X − X//2.
  - *Receipt.* The canonical-weight digest is recorded beside the `FlashReceipt`, so a replay re-verifies the integer
    split without recomputing the flash.
- **Sim-to-real scope of thermo outputs (DESIGN; EDR PH-26; the definitions' homes are §7.5 and §8.6).**
  - *World subjects.* A flash on a world's state carries that world's `SubjectWorld` and origins.
  - *Surrogates.* A surrogate trained on world flashes (for example a reduced K-value or enthalpy card for L1)
    predicts a real site only with LN-2a's current `TransferValidation`.
  - *Calibrate-down.* A fully synthetic calibrate-down experiment (W-4 under GATE-M6-CALDOWN) needs no real-site
    admission, because its subject is synthetic.

| Proposed code (B3 string) | Key | Exit |
|---|---|---|
| 921 `PHASE_OUTSIDE_MODEL` | phase_outside_model | 3 |
| 922 `FLASH_AMBIGUOUS` | flash_ambiguous (stability disagreement, near-critical) | 3 |
| 923 `FLASH_NOT_BRACKETED` | flash_not_bracketed | 3 |
| 924 `REFERENCE_STATE_MISMATCH` | reference_state_mismatch | 5 |
| 924 subcase (§60.9 key) | `energy_reference_mismatch`: an energy port receives a value on another `EnthalpyReference` with no admitted transform, such as a bare IF97 h at a formation port (§55.3) | 5 |
| 925 `ASSAY_REDUCTION_UNQUALIFIED` | assay_reduction_unqualified | 3 |
| 926 (new) | thermo_region_uncertified_on_qualified_path | 3 |
| 903 `FLASH_WORK_CAP` | existing work_budget_exhausted | 4 |

Every row carries the binding variable, model and supported range (B3). T-2, T-3 and T-9 run at the exact
stack-lock FS revision. A pin change requires re-admission.

| G-SUB-THERMO case, M1–M2 (B3:779; DR-X4-13) | Bar |
|---|---|
| T-1 IF97 forward points | published values reproduced |
| T-2 PR reference cases against an independent implementation; kitchen propane/n-butane parity | agreement at stated tolerance |
| T-3 total and per-component closures | 10⁻⁸ relative, named absolute floors |
| T-4 PH energy; bracket and saturation checks; two-phase total enthalpy with a nonzero Péneloux shift, single-phase limits, and a double-shift bad control that must fail | ≤ max(0.1 J/kg, 10⁻⁸ × explicit scale) |
| T-5 H₂-rich, heavy and free-water states | refused or labelled uncertified |
| T-6 accuracy and rank by source family | no material rank reversal outside declared uncertainty |
| T-7 unit traps (°R/K, gauge/absolute, kg/kmol vs kg/mol) | refused or converted exactly |
| T-8 remap identity (OPEN-FLG-03); the M2 arm, at which ORC-18 becomes `Executable` (§54.7) | 10⁻¹² on ln φ |
| T-9 sour and inert light ends (N₂, CO₂, H₂S and trace H₂ with C1–C5) | Each missing required pair refuses; an out-of-domain row refuses 106; admitted rows, including a sourced zero, agree with independent PR PT at T-2’s tolerance. Reordered components give equivalent results. Missing hydrocarbon-only pairs exercise the declared zero fallback and `Assumed` leaf |
| T-10 energy reference (§55.3; EDR PH-04, PH-05) | ER acceptance (a)–(f) of §55.3, at T-4's tolerance; every planted defect refuses or fails |
| T-11 partial molar calorics, only after readmission at a pin that contains them (§53.8) | Euler identities at T-3's tolerance; partial enthalpies against an independent finite difference of n·H at fixed T and p; a double-shift bad control fails; a two-phase request refuses 921 |

The numbers are initial test bars, not physical accuracy (B3). **Fallback:** supported dry PR plus named tables;
unsupported regimes reported. **KILL-FLG-02:** T-2 or T-3 fails on dry reference cases at two successive bound FS
revs → FORL stops claiming L2 PR flash; units fall back to L1 K-values (Wilson/Antoine; RR6 §2.7) and every
thermo-dependent claim stays unclaimed.

**Failure modes.** A Péneloux shift altering the split (impossible per `peng_robinson.rs:138-145`; T-2 checks); a
Wilson miss passing as "no split" (mandatory stability, 922); a pseudo-cut leaking into Gibbs (917); an uncertified
result on a leaderboard (926 plus a board-admission lint); a bare IF97 enthalpy at a formation port
(`energy_reference_mismatch`); individually passing heat cards that create energy around a loop (§55.3 ER-6; §19.11);
a floating quota projected into C0 (exact apportionment, §14). **Classes and seats.** DC-OPS, DC-CRUDE (cut yields and
the CVC), DC-BLEND (light-end RVP), DC-ENV-REPORT (fuel-gas composition); UnitEngineer, Planner, CrudeTrader.
**Phase.** Bridge M1; G-SUB-THERMO M1–M2; the remap behind OPEN-FLG-03. **Grounding.** RR6 §2.1/§2.7 put PR/SRK at L3,
GS at L2 and Wilson at L1; FORL's qualified basis is narrower than an incumbent simulator's default menu and says so.

### 55.3 The energy-reference contract (single home for `EnthalpyReference` and its transforms)

**DESIGN (EDR PH-04, PH-05; FE-35's typed state; §19 and §16–§18 consume it).** §55.1 already keeps one
reference state per `PropertyPackage` and guards the Péneloux double count. That rule does not combine a steam
cycle's enthalpy with a combustion or reaction formation enthalpy, because a package label supplies no offset. This
subsection makes the network's reference and every transform into it explicit.

```rust
pub struct EnthalpyReference {                   // forl-thermo-bridge (K); one per network; its id is in the stream schema
    id: EnthalpyReferenceId, t_ref: KelvinPinned /* 298.15 K */, p_ref: PascalAbs /* 100 kPa */,
    elements: Box<[(Element, RefPhase)]>,        // standard reference states: C graphite; H2, O2, N2 gas; S orthorhombic
    compounds: CompoundPhaseConvention,          // e.g. ideal-gas caloric functions for gases; declared liquid basis
    formation: FormationTableDigest,             // ΔfH° per DefinedSpecies, each with source and uncertainty
    combustion_water: WaterConvention,           // Hhv (product water liquid) | Lhv (product water vapour)
    digest: Digest32 }
pub struct EnthalpyTransform {                   // registered; affine per species and phase
    from: SourceDatum,                           // If97 | SensibleOnly { t0: KelvinPinned } | Nasa9 | Correlation(CardId)
    to: EnthalpyReferenceId, offsets: OffsetTableDigest, domain: ValidityBox, digest: Digest32 }
pub struct EnergyPort { reference: EnthalpyReferenceId, transform: Option<Digest32>, kind: EnergyKind }
pub enum EnergyKind { Sensible, Formation, Residual, Total }
// Typed values, one construction path: TotalEnthalpy::compose(FormationEnthalpy, SensibleEnthalpy,
// ResidualEnthalpy, &EnthalpyReference). Latent and non-ideal departures live in the residual term (§13.3).
```

- **ER-1 One reference per network.** Every energy port binds an `EnthalpyReferenceId`. A value crossing ports on
  different references carries a registered transform digest, or it refuses with the 924 subcase
  `energy_reference_mismatch`.
- **ER-2 IF97 has its own datum.** FACT: IAPWS-IF97 sets the specific internal energy and entropy of saturated
  liquid water to zero at the triple point, where h = 0.611783 J/kg (IAPWS-IF97 release, equations 8–10;
  https://iapws.org/public/documents/UWTF-/IF97-Rev.pdf). Recomputing p·v at the triple point (611.657 Pa ×
  1.00021 × 10⁻³ m³/kg) gives 0.611785 J/kg, which agrees within the rounding of v (±3.1 × 10⁻⁶ J/kg; EDR F-17).
  - *That datum is not a formation basis.* FACT: standard formation enthalpy takes elements in their specified
    reference states, graphite for carbon (NIST, https://wtt-pro.nist.gov/wtt-pro/help/properties/enthalpy_form.html).
  - *The transform.* On a formation basis at (T_ref, p_ref), water's registered transform is
    h_net(T, p) = ΔfH°(H₂O, l)/M_H₂O + [h_IF97(T, p) − h_IF97(T_ref, p_ref)].
  - *The offset.* With ΔfH°(H₂O, l) = −285.83 kJ/mol [U until the §55 card pins its table] and M = 18.015268 g/mol,
    the offset is −15.866 MJ/kg.
  - *The IF97 term.* h_IF97(T_ref, p_ref) is computed through the admitted kernel at T-1, never typed in.
- **ER-3 Every other source declares its datum.** A sensible-only source enters with its T0 and a formation offset.
  A NASA-9 source is checked, not assumed, to carry ΔfH° at 298.15 K: §53.2's `CH4` pack declares
  `NASA-TP-2002-211556-reference-elements-298.15K-1bar`, and T-10(a) evaluates it at 298.15 K against the formation
  table. A free-text label with no declared equivalence still refuses 924 (§53.2).
- **ER-4 Typed enthalpies.** An adapter that adds latent heat to a `TotalEnthalpy` fails at the type level, so
  §16.4's furnace duty uses either an explicit sensible-plus-latent path or a total-enthalpy path. The partial
  molar path (§53.8) adds h_i^ig once through ER-2/ER-3 and keeps §55.1's single Péneloux shift.
- **ER-5 Pseudo-component reference enthalpies.** A per-bin ΔfH from an elemental HHV correlation is an admitted
  approximation with covariance, never an exact reaction energy. Element amounts alone cannot separate isomers. Joint
  qualification against measured calorific values and process reaction-heat data is HYP-SP-ENTH (§13.3).
- **ER-6 Cycle consistency.**
  - *Plant level.* §19.11 owns the plant-level first-law and cycle gate with its cumulative error budget.
  - *Bridge level.* A split or merge with no mixing model preserves total enthalpy within the transforms'
    arithmetic. A reduced-order kernel records its energy discrepancy as residual evidence in `energy_residual_j`,
    never as a source of tradable energy.
  - *Adversarial property.* "No profitable thermodynamic cycle under the admitted model" is searched for: a search
    over closed loops of admitted cards that finds net work or fuel saving at zero external input has found a
    defect.
- **ER acceptance (G-SUB-THERMO T-10, §55.2).**
  - (a) The same water stream evaluated through IF97 plus ER-2's transform and through the chemical path agrees.
  - (b) A boiler–steam–condensate loop closes, with the offsets cancelling on the closed nonreacting loop.
  - (c) Methane combustion, CH₄ + 2 O₂ → CO₂ + 2 H₂O at 298.15 K and 100 kPa, on the tabulated ΔfH° (CH₄ −74.87, CO₂
    −393.51, H₂O(l) −285.83, H₂O(g) −241.83 kJ/mol; [U] until pinned) gives HHV 890.30 and LHV 802.30 kJ/mol. These
    are 55.495 and 50.009 MJ/kg at M = 16.043 g/mol. The difference, 88.00 = 2 × 44.00 kJ/mol, is the
    vaporization of the two product waters. An HHV compared with an LHV refuses.
  - (d) A bare IF97 number at a formation port refuses `energy_reference_mismatch`.
  - (e) In a reacting case the offsets contribute exactly Σ ΔfH°·Δn with Δn = Nξ.
  - (f) Two unit heat cards that each pass a 15% band but create energy around a loop are rejected by the cycle check.
  - *Planted defects.* A transform applied twice; the IF97 datum treated as a formation basis; latent heat added to
    a total; the Péneloux shift subtracted twice on the partial path.
  - *Honest control.* The correct transforms pass every case.
- **Phase (EDR-11).** `EnthalpyReferenceId` is a field of the durable stream schema and freezes with ADR-026 (R1).
  The transform set and T-10 come before the first battery whose score depends on cross-package energy (R2).

| C16 attribute (energy boundary) | Here |
|---|---|
| Canonical types | `EnthalpyReference`, `EnthalpyTransform`, `EnergyPort`, the four typed enthalpies |
| Transition law | energy balance on one reference; transforms are registered affine offsets per species and phase |
| Receipt | `FlashReceipt` plus the transform digests and the reference id; `energy_residual_j` (§13.3) |
| Property suite | offset cancellation on closed nonreacting loops; split/merge invariance; no profitable cycle (ER-6) |
| Independent known answer | IF97 against the chemical path; methane HHV/LHV (T-10) |
| Fault-injection boundary | bare IF97 at a formation port; double Péneloux; latent heat added to a total; undeclared `species.tsv` labels |

## 56. FrankenSim workers, heavy physics, upstream asks

| Worker slice | Purpose | Phase | Granularity |
|---|---|---|---|
| W-1 store parity and coverage | Ingest and seal the same packs, then compare the canonical inventories and query answers for PK-7, recording the native FS seal beside the catalogue digest (§54.8). Run the bound use-case requests through `discover` for PK-9. Emit a digest-bound `CoverageReport` with Complete / Partial / Unavailable and named property and law gaps for the `state_query --kind material_gaps` view (Part VI §41.5) | M0–M1, test-only (DR-X2-6); re-run at each admitted FS rev | whole bundle |
| W-2 toolchain fallback | host `fs-matdb`/`fs-thermochem` calls on FS's nightly if FS leaves fail on `nightly-2026-08-31` (FE-08) | named early fallback, armed at G-SUB-RESOLVE | whole PT/PH/solve |
| W-3 PH parity | `fs-material` PH vs bridge route (b) (C019 route a) | M1–M2 | whole request |
| W-4 heavy physics | L3 truth generators (`l3-physics`): domain-general FS Components; species packs for FS consumers | M5–M6 after RECONV; `l3-physics` at M6 | whole case |

**RECONV (DESIGN; UA-FORL-28).** B5 places the M5–M6 heavy worker after FrankenSim reconvergence. The owner records
the exit against a receipt that names the 40-hex FS revision, toolchain and lockfile digest for the future W-4
workspace. The receipt includes passing FS-owned tests for `fs-material`, `fs-gas`, `fs-conduction`, `fs-airflow`,
`fs-ports` and `fs-couple` (§59.3), plus a reproducible FORL worker-boundary smoke case at the same pins. The smoke
case compiles that closure in an isolated harness and checks a deterministic request/receipt round trip, including
a wrong-stack-lock refusal. The owner validates the named test list, logs and digests at M4 review. Missing or
failed evidence holds W-4 and `l3-physics` behind RECONV. Run the heavy slices only at their scheduled phases
after the owner records the pass. The earlier INT-9 pointer was a W2-phasing item, as settled in R1.

**Oracle-only slice before RECONV (DESIGN; BET-01, BET-19).** From M2, an in-process dev lane uses only the PR
bridge (FD-06) and the FORL `fsci-integrate` adapter (FD-07) once those pins are admitted, plus FORL-local kinetics
under OPEN-OWN-10 (molecular or lumped). Start with the reformer on `mths-n-v1` species, then HDS and FCC. Use the
two-source oracle audit (§54.7) to admit each unit's oracle at its declared support. The records carry the case,
input and pin digests, oracle tolerance and scope. Entries begin as `ModelledUncalibrated` with `Estimated` colour.
Admitted reference outputs serve G-SP-07 and BET-19/BD-266 only. W-4 owns L3 truth generation and any oracle that
requires heavy closures, including column PH or coupled heat transfer. The dev slice emits no packs, gym truth or
scored lanes. It lives behind `forl-unitops`'s M2 test-only `oracle-only` feature (§60.3–§60.4). At M3 exit record
a G-SP-07 run on at least one unit with an admitted oracle, or record BET-01 as `Untested (oracle_unavailable)`
naming the missing prerequisite and the M4 readout. Record BET-19 under §3 at M4/M5. With an unavailable pin or
an unadmitted oracle, this slice cannot qualify that unit.

```rust
// forl-fsim-worker: own Cargo workspace, FS toolchain and FS rev; speaks forl wire frames
pub struct WorkerBinding { fs_rev: FsRev, toolchain: ToolchainId, slices: BTreeSet<WorkerSlice>,
    generation: u64, scope: ThermoScope }
// requests and replies: B3's WorkRequest / CheckedReceipt / QualifiedOutcome, unchanged. QualifiedOutcome's success
// variant carries the output digest and the CheckedReceipt; its name is fixed by BD-045's goldens, and a rename is a
// new schema version (the other variants are §58.6's).
```

- **DESIGN.** The worker is a V island: a separate process with its own lockfile, never in core's Cargo graph. Every
  request carries `stack_lock` and `catalog`; a mismatch refuses before allocation (901; 915 for the catalogue); a
  stale generation refuses 904; a lost reply is `Indeterminate` (905), never retried blind; an unsupported slice
  refuses 902.
- **W-1** needs fsqlite at `../../../frankensqlite`. **OPEN-FLG-05:** if that layout cannot be reproduced, PK-7 is
  reported "not run", never green. Divergence refuses **918** (`fs_store_parity_divergence`, exit 8) and blocks the
  G-SUB-PACK report.
- **W-1 coverage (DESIGN).** Lower exact quantities, property keys and any required law versions and pins into
  `DiscoveryRequest`. Use `DiscoveryDomain::LocalState` for a point and `Envelope` with matching axis descriptors
  for a representable `ValidityBox` (`fs-matdb-store/src/lib.rs:256–321`). Match the requested `MaterialStateId`
  and the selected pack digests to the exact candidate. Unsupported axes or requirements stay gaps. Preserve
  `unknown_properties` and `unknown_models` as distinct from a missing or partial candidate. Apply the consumer’s
  evidence floor and rights separately from FS’s coverage status (`:386–440`). Bind the report to the request,
  corpus digest and stack lock. Sightglass serves the last eligible report under the caller’s rights. A stale or
  absent report is unavailable for promotion; the store stays off the runtime path.
- **W-2** supports exactly verified pack decode/query, dry PT/PH flash and stability. **KILL-FLG-01:** if the FS leaf
  build/test closure fails on `nightly-2026-08-31` at G-SUB-RESOLVE (UA-FORL-01 unanswered), in-process FS leaves are
  dropped, W-2 becomes the only FS path, and G-SP-03a is re-measured with whole-request remoting.
- **W-4.** L3 stays an offline truth generator (C008 VERIFIED; C054 VERIFIED) whose outputs calibrate L1/L2 under
  GATE-M6-CALDOWN; KILL-M6-L3 → calibrated L1/L2 authoritative. That calibrate-down is synthetic and needs no
  real-site admission. A real-site claim from a calibrated L1/L2 card needs LN-2a's `TransferValidation` (§8.6; EDR
  PH-26). FS has no columns, refinery reactors or HX rating
  (RR1 G6–G8), so W-4 uses domain-general Components only and never asks FS for refinery-named physics (FS forbids
  domain-named crates). G-SUB-REPLAY applies at L3 (M6).
- `wire` and `search-worker` (frankensearch subprocess, RR4) are specified in Part IX.

### 56.1 Upstream asks (each routed through the owner; ADR-022)

| UA | Ask [target] | RR1 | Fail-closed fallback | Needed |
|---|---|---|---|---|
| UA-FORL-01 | toolchain `nightly-2026-08-31` for fs-qty [FS] | — | W-2 on FS nightly (KILL-FLG-01) | M0 |
| UA-FORL-02 | FORL-qualified isomer IDs [FS] | — | no tokens minted; registry slot keys (OPEN-FLG-01) | M3 |
| UA-FORL-03 | matdb namespace for `forl-refining-v1` [FS] (C007 PART) | G19 | FORL uniqueness policy + PK-6 | M3 |
| UA-FORL-04 | pseudo-component pack family [FS matdb] | — | constitutive-v1 PR cards + catalogue metadata | M3 |
| UA-FORL-05 | SRK [fs-thermochem] | UA-OR-1 | PR76 / PR78-remap only; SRK cases unclaimed | M2 |
| UA-FORL-06 | Grayson–Streed / Chao–Seader [fs-thermochem] | — | H₂-rich uncertified; GS (RR6 §2.3: 260–430 °C, < 20 MPa) as an uncertified FORL L2 card | M2 |
| UA-FORL-07 | free-water VLLE flash [fs-thermochem] | UA-OR-2 | staged water phase, uncertified | M2 |
| UA-FORL-08 | global flash certificate [fs-thermochem] | — | stability + 922 | M2 |
| UA-FORL-09 | lumped/LHHW kinetics [FS] | UA-OR-4 | refining-local behind a graduation bead (OPEN-OWN-10) | M1 |
| UA-FORL-10 | PR78/SRK/GS qualification evidence [fs-thermochem] | — | DR-X4-13 refusals | M2 |
| UA-FORL-11 | heavy/H₂/aqueous oracles [FS] | — | `uncertified` families (DR-X2-9) | M2–M4 |
| UA-FORL-12, -13 | fsci entries; ODE events [fsci] | — | Part IX | M1 |
| UA-FORL-14..16 | FA units, RED exit, genesis [FA] | — | Part IV; KILL-FA-1 | M3 |
| UA-FORL-17..19 | shared gym contract, basis, opt [suite] | — | local and extractable (OPEN-OWN-09) | M2+ |
| **UA-FORL-20** | runtime adapter `peng-robinson-pure` → `PengRobinsonComponentV1` [fs-thermochem or fs-matdb] | UA-OR-3, G4 | FORL adapter in the bridge (§55.1) | M1 |
| **UA-FORL-21** | constitutive-parameter uncertainty/covariance (like claim `JointStatistics`) [fs-matdb, xtask]; co-file UA-FCHEM-11 | UA-OR-5, G19 | `ForlParamUncertainty` in the catalogue, else 203 | M1 |
| **UA-FORL-22** | `matdb-catalog --root <dir>` (today `catalog.rs:365`) [xtask] | UA-OR-6 | FORL catalogue index | M1 |
| **UA-FORL-23** | fs-qty aliases bar, psi, °F, °R, bbl, BTU, tonne, day [fs-qty] | UA-OR-7, G17 | `forl-qty` boundary conversion | optional |
| **UA-FORL-24** | electrolyte activity algebra (eNRTL or Kent–Eisenberg) [fs-thermochem] | UA-OR-8, G20 | L1 shortcut cards, uncertified | M4 |
| **UA-FORL-25** | path-independent `matdb-pack` output or a documented guarantee [xtask] | — | relative paths only; filed only if PK-2 fails | M1 |
| **UA-FORL-26** | refresh `COMPREHENSIVE_PLAN_FOR_FRANKENSIM.md:387` [FS docs] | — | cite code and CONTRACT only | none |
| **UA-FORL-27** | PR78 κ and Twu / Mathias–Copeman α as named laws [fs-thermochem] | UA-OR-1, G2 | ω-remap, uncertified (OPEN-FLG-03) | M2 |
| **UA-FORL-28** | RECONV: review the pinned heavy-worker dependency closure and qualification receipt (§56) [FS] | — | W-4 stays gated; BET-01/19 use the oracle-only slice | M4 |
| **UA-FORL-29** | Review domain-general card data for FS’s `data/matdb/seed-v1/<slug>/`. Candidate gaps: gas species and critical constants (H₂, H₂S, NH₃, C₂H₆, C₂H₄), Cr-Mo or stainless grades, refractories, bitumen and mineral base oils. FS chooses the use case, accepts the sources and tests, assigns IDs and owns the result (PK-10) [FS matdb] | — | Continue FORL-tree pack work under OPEN-OWN-02/04 | M2 |
| **UA-FORL-30** | Pair-parameter manifest profile (k_ij with source, validity and uncertainty) [fs-matdb, xtask] | — | `PrPairParams` in the FORL catalogue (§55.1) | M1 |

- **UA-FORL-29 source and delivery (DESIGN; ADR-022).** The owner routes the contribution for FS review. At
  `1db0c11699`, the FS source layout is `data/matdb/seed-v1/<slug>/manifest.tsv` with a declared profile and sidecar
  (e.g. `nitrogen/species.tsv` with `species-v1`, or `argon-transport-lemmon2004/properties.tsv` with
  `material-tsv-v1`). FS lists card data on its accepted-work menu (`AGENTS.md:262–265`). Submit only Tier A
  or redistribution-permitted Tier B-attribution data, with attribution
  carried in the manifest and output. Obtain the applicable OPEN-OWN-04 ruling before submitting Tier B bytes or
  derived parameters. Tier C and `ReferenceOnlyNoDerivedFit` are ineligible. Eligible sources per candidate
  **[U]** are established during review. FS’s existing `xtask matdb-pack`, store and physical-consumer tests
  exercise the contribution under its own delivery rules (FS `docs/MATERIAL_DATA_EXPANSION_PLAN.md:315–316,
  393–400`). FS reviews and owns any merge. FORL records the accepted FS rev plus source and compiled-artifact
  digests in the catalogue binding before recognizing the new card.
- **Co-filed with chemistry (INT-12):** UA-FCHEM-05 species-v2, -06 kinetics-v2, -07 fractional orders, -11
  parameter uncertainty, -17 CRPS/Brier, -19 fastmcp on AS 0.7, -24 determinism and replay; the toolchain, isomer
  and namespace asks (UA-FORL-01..03) go as one packet.
- **Deliberately not asked:** an internal/restricted compile class in xtask. FE-23 says those classes are never
  packed; the `RestrictedClaimSet` (§54.6) is the whole design.
- **Ask discipline (DESIGN).** Each ask is a bead carrying its FS-menu category (`AGENTS.md:263`), a falsifiable
  acceptance test FORL supplies, and the fallback above, which is already live. No ask sits on a critical path
  without a shippable fallback (meta residual risk 9: suite churn). RECONV gates only the heavy worker.

**Invariants, gates, kills.** INV-FLG-01: one importer per upstream (`fs_matdb` + `fs_blake3` → `forl-matdb`;
`fs_thermochem` → bridge; `fs_qty` → `forl-qty`; INV-OWN-01). The FS flash API takes `fs_qty::Temperature` and
`fs_qty::Pressure` (`use fs_qty::{Density, MolarMass, Pressure, Temperature};` at
`crates/fs-thermochem/src/eos/peng_robinson.rs:13`, checked at `819d36bd` and again at `b21249bd88`; `fs-thermochem`
re-exports only `fs_qty::chemistry` and `fs_qty::semantic` items), so `forl-qty` exports an `fs_boundary` module
(conversions to and from those types) and the bridge reaches `fs_qty` only through it (FE-30's transitive reach,
made explicit). An xtask lint fails if `fs-qty` appears in any `Cargo.toml` other than `forl-qty`'s, or a `fs_qty::`
path appears outside `forl-qty`. INV-FLG-02: no FS type in a durable schema
(INV-OWN-08). INV-FLG-10: an `Unstated` uncertainty on a decision input refuses 203; FORL never imputes one.
INV-FLG-11: whole-request remoting. INV-FLG-12: FS rev, toolchain and compiler semantics live in the stack lock
(901). Gates: G-SUB-RESOLVE (M0, with the FE-30 crate list; its readmission list includes §53.8's partial calorics),
G-SUB-PACK (M0–M1; production re-run), G-SUB-THERMO (M1–M2; T-10 and the conditional T-11 added in round EDR),
G-SUB-REPLAY (M1+; L3 at M6), GATE-M3-MATDB. Kills: KILL-FLG-01, KILL-FLG-02; KILL-M6-L3 (meta).

**Failure modes.** An ask stalls (the fallback is already the default); the worker drifts from core (generation 904
plus PK-7); FS's toolchain diverges from FORL's (G-SUB-RESOLVE plus KILL-FLG-01). **Classes and seats.** Every
thermo- and material-dependent class of §54–§55; the worker serves the gym's L3 lane at M6 for UnitEngineer and
Reliability. **Grounding.** Refiners run rigorous simulators offline to tune planning-model vectors; W-4 plays that
role and never sits in the fast loop (RR1 Tier C).

```text
DRAFTER NOTES (D11, Part VIII)

FS revision read: 819d36bd96a13087f08802f16c4de0148db36554 (HEAD, 2026-11-27 22:27:56 -0500). R1 pin f2cc89fb85 and
RR1 rev fa79f7eb05 are ancestors; in f2cc89fb85..HEAD only 17e9a9d6f8 touches a Flange leaf (fs-thermochem).

Contradictions and corrections
- R1 §4.11 "pack IDs are globally unique": FS checks duplicates only within one store or ingest bundle
  (fs-matdb-store CONTRACT :20-72; lib.rs:513, :1033). Per FE-07, global uniqueness is FORL policy (PK-6).
- Chemistry plan Part V treats pack IDs as identifier-restricted; at 819d36bd96 pack_id is require_text
  (xtask/src/matdb_pack.rs:1212-1219). FORL restricts itself to SpeciesId ∩ identifier (R-ST-1).
- xtask compiles only `redistribution permitted` (:1221-1235). With FE-23 and the OPEN-OWN-04 default (derived
  parameters internal), no fitted pseudo-component pack ships under defaults, even from Tier A. Meta M3 "refining-v1
  packs once U08 is ruled" also needs OPEN-OWN-04 (FE-17). Lead: amend the M3 row wording in §70-§72.
- B3 PseudoBinding.generated_id: SpeciesId dropped: PengRobinsonComponentV1 takes no species ID
  (peng_robinson.rs:40-45).
- R1 §4.2 lists C4= (lumped), C5=, C8 aromatics, coke and FAME/RD among defined species. Here they are
  IsomerClass::Lump, never SpeciesTokens. Lead/D3: should lumps be ComponentRef::Pseudo with a lump CutId?
- R-ST-4 is stricter than FE-07 (C4+): it also covers C3H6, C6H6, C7H8 and C2H6O.
- Spine §5 puts thermo-bridge under Pipestill; R1 under Flange. §55 specifies the bridge; Part III owns its use.
- IW-01 "alloy packs land with their consumer" vs B5/meta alloy packs at M3: compile at M3 (GATE-M3-MATDB),
  promote at M4 with forl-integrity (PK-9).
- B5 M2 "emit frefine- base-oil pack" retired: base oils are internal at M2′; packs only after OPEN-OWN-02/04.
- RR1 uses the old `fori-` prefix throughout; read as forl-. FS doc COMPREHENSIVE_PLAN_FOR_FRANKENSIM.md:387 is
  stale (UA-FORL-26). B3 ComponentRef names (SpeciesId, ReferenceStateId, CharacterizationId, GradeId,
  SpecificationId) are rendered with R1 names (SpeciesToken, StdStateId, CharMethodId, GradeToken, SpecId).
- Length: 651 lines against a 550 target; §53 is the checked inventory the owner asked for (E003).

New IDs (minted here; lead to ratify)
- INV-FLG-01..12 (01/02 restate INV-OWN-01/08 locally). KILL-FLG-01 (toolchain), KILL-FLG-02 (dry PR).
- OPEN-FLG-01 isomer spelling/timing; -02 RestrictedClaimSet in-process; -03 PR78 ω-remap; -04 FS IAPWS = IF97?;
  -05 store-parity layout.
- G-SUB-PACK cases PK-1..9; G-SUB-THERMO cases T-1..8; worker slices W-1..4; rules R-ST-1..6, E-1..5.
- Refusals (proposals for D12/D13 and §61): 915 forl_catalogue_changed (6); 916 species_crosswalk_unresolved (5);
  917 pseudo_bound_as_species (5); 918 fs_store_parity_divergence (8); 921-925 from B3's thermo strings; 926
  thermo_region_uncertified_on_qualified_path (3); FLASH_WORK_CAP → 903. If 92x is wrong for simulation-law
  refusals, re-home 921-925 into 1xx (113-117).
- Pack families refractory, property-method, damage-mechanism (beyond R1's four).
- Types: CatalogueEntry, EntryStatus, EmitRequest, EmittedPack, Destination, PlacedPack, RestrictedClaimSet,
  DamageMechanismCard, PropertyMethodCard, PcParams, PrComponentParams, ThermoScope, ThermoReplayMode, WorkerBinding,
  SpeciesCrosswalkRow, SpeciesOrigin, IsomerClass, FsSpeciesIdText.
- UA-FORL-20..27 (RR1 UA-OR-1/3/5/6/7/8 had no R1 number; 25-27 new). App. G should carry them.

Doubts
- The ω-remap is exact for the EOS algebra; whether FS treats it as an adapter or as semantic lifting (DR-X2-3) is
  OPEN-FLG-03 (default: uncertified only). The 0.49 < ω ≤ 1.5 box and 10⁻¹² tolerance are my DESIGN choices.
- RestrictedClaimSet relies on fs-matdb admitting any non-empty licence (lib.rs:751-762): my reading of code, not an
  FS statement (OPEN-FLG-02).
- Whether xtask output bytes depend on the checkout path is unknown; PK-2 tests it (UA-FORL-25 only if it fails).

Cross-references
- §14/§15 (basis, assays, characterisation, CVC); §18 (unit cards, lumps); §21 (integrity/RBI, alloy consumer); §59
  (crate table: forl-matdb, forl-thermo-bridge, forl-fsim-worker; FE-02 `assay` feature, no M0 edge to
  forl-assay); §61 (refusal registry 915-926); §62 (toolchain FE-08, FE-30); §66 (gates); §69 (OPEN-OWN-02/04,
  OPEN-FLG-*); App. G (UA register).
```
