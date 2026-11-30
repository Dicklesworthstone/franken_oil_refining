# FORL owner-ruling packet

Generated from `registries/owner_rulings.toml` (`blake3:173572203e410009cf30b3f37359ca5c68f9da77e08530ef7420102d88c66f7b`) by `scripts/owner/owner_rulings.py render`. Do not edit by hand: a change is an ADR plus a row update, then a regenerated packet.

The registry holds 27 rows: the 21 OPEN-OWN rulings, the owner-routed OPEN-DATA-03, OPEN-DEL-01, OPEN-SEC-01, OPEN-DEL-03, the lead-ratified OPEN-R1-04 and the superseded OPEN-SEC-02. Every default below governs until an ADR records a ruling. Nothing is decided by silence: an item past its blocking gate is escalated at the next milestone review, its default stays in force, and the plan records that a default, not a decision, governs (§69.1). Rulings are numbered from ADR-030, assigned by the lead.

## 1. The ruling queue

Blocked-artifact order, date-bound asks first (§69.2). Milestone dates are indicative; the named bead or gate binds.

| # | Ruling | Decider | Decide by | Lead recommendation | Cost of keeping the default | Reversible? |
|---|---|---|---|---|---|---|
| 1 | OPEN-DATA-03 / OPEN-DEL-02 | archive owner | 2026-12-15 · BD-002 / BD-289 | Use the two-store default, including one off-site | Capture proceeds; verify both copies before archive closure | Yes |
| 2 | OPEN-OWN-15 | owner | before BD-020 | Ratify the four premises after reviewing attribution | Registries carry lead-default attribution | Yes, by ADR |
| 3 | OPEN-DEL-01 | delivery lead | before BD-014 / BD-015 | One canonical policy (EDR CD-22 item 6; §52, §70.16): two independent RFC 3161 receipts, labelled `timestamp_policy = TwoIndependentTsa`, which G-M0-FORECAST requires. The named weaker fallback, one TSA plus a public git hash, is labelled `timestamp_policy = SingleTsaPlusGit`, reported as that weaker guarantee and not counted toward the two-receipt requirement; a git commit timestamp alone is never independent evidence | One receipt is insufficient for the public registration count | Before registration |
| 4 | OPEN-OWN-02 | owner | before crate or pack publication; BD-248 | Keep the provisional prefix until the namespace is ruled | No public crates or production shared packs | Cheap before publication |
| 5 | OPEN-OWN-16 | owner | before BD-026 budgets | Use 32 core-hours nightly, with per-job receipts | Throughput and campaign size remain capped | Yes |
| 6 | OPEN-SEC-01 | owner / security lead | after OPEN-OWN-19 and before signing a release | Keep tool selection coupled to signer ruling | No release-signing tool ships | Yes before key provisioning |
| 7 | OPEN-OWN-07 | owner | before BD-016 outreach commitments | Coexist and run parity | No replacement positioning | Yes |
| 8 | OPEN-OWN-03 | owner / sponsor | before BD-228 or M1 branch review | Keep public branch resourced until signed intake | Pilot branch waits | Yes before data intake |
| 9 | OPEN-DEL-03 | delivery lead | before BD-077 (M0) | Name two reviewers by role under DR-X1-9 | KILL-M0-1 reviewer arm stays Pending | Yes |
| 10 | OPEN-OWN-18 | owner | BD-059 evidence, before BD-282 | Ratify ADR-026 after BD-058's receipt | No frozen schema or durable C0 receipts | Migration after freeze |
| 11 | OPEN-OWN-04 | owner / counsel | before BD-135 public MX1 claims; BD-248 | Use current hooks and Internal lanes; verify EIA-17 metadata for LQ-R2G-3 | MX1 rights-restricted claims and F7r stay Internal; production packs wait | Yes before release |
| 12 | OPEN-OWN-05 | owner / counsel | before hosted BD-200 access or first distribution | Keep internal evaluation pending whole-suite review | External access and distribution wait | Yes before distribution |
| 13 | OPEN-OWN-06 | owner | before BD-159 audience freeze | Start with LLM tool agents and keep RL gated | RL remains an annex | Yes |
| 14 | OPEN-OWN-08 | owner | before BD-150 and BD-184 | Use W1 Planning first | W2/W3 wait for their evidence | Yes before seal |
| 15 | OPEN-OWN-09 | owner | before suite extraction; BD-023 crate policy | Keep schema-compatible Cx-free crates local until two siblings commit | Shared crate extraction waits | Yes before extraction |
| 16 | OPEN-OWN-12 | owner | before BD-240 public-facing board | Use the private board and public dev lane | Confirmation board stays private | Yes before publication |
| 17 | OPEN-OWN-17 | owner | BD-096 evidence; before the inequality arm of G-M2P-PARITY | Keep solver-only default until independent checker and pinned QP evidence | §69.4 | Yes before parity commitments |
| 18 | OPEN-OWN-20 | owner | before BD-193/239 realism claims | Use HCW1/HCW2 with negative controls and frozen input/target split | Realism claims stay within evaluated scopes | Yes before publication |
| 19 | OPEN-OWN-19 | owner / security lead | before BD-286 | Use air-gapped rehearsal and evaluate the Ed25519 candidate | Dev keys only; no durable signatures | Before the ceremony |
| 20 | OPEN-OWN-21 | owner / counsel | before any Canadian tier above A2 + P; BD-234 | Keep Canadian sites at A2 + P until jurisdiction evidence | No higher Canadian authority | Yes before activation |
| 21 | OPEN-OWN-10 | owner / chemistry lead | before taking BD-266 evidence into kinetic graduation | Keep refining-local kinetics behind the graduation bead and co-file the upstream ask | No upstream graduation; base stocks stay in scope | Yes |
| 22 | OPEN-OWN-11 | owner / counsel | before commercial ceilings above A2; BD-271 | Maintain A2 through M4 and one level lower for SEV2 | Commercial ceilings stay low until veto evidence | Yes before ceiling release |
| 23 | OPEN-OWN-14 | owner | before BD-262 marked promotion | Require the four FE-21 checks and mark-free cross-check | Flagship Reliability stays raw until qualification | Yes before promotion |
| 24 | OPEN-OWN-01 | owner / counsel | before BD-234 promotion or external dispatch BD-271 | Use option (a) | Activation waits within the authority boundary | Yes before activation |
| 25 | OPEN-OWN-13 | owner / counsel | before any non-null BD-271 adapter | Keep null dispatch until liability is ruled | External dispatch unavailable | Yes before enablement |

## 2. Durable-output blockers

Generated from `registries/owner_rulings.toml` (`blake3:173572203e410009cf30b3f37359ca5c68f9da77e08530ef7420102d88c66f7b`) by `scripts/owner/owner_rulings.py render`. Do not edit by hand. Plan §70.2 rule 7 and §69.4: only these six rulings block durable output, each only for the artifacts named. BD-280 reads this rendering at WK0, and `forl doctor --rulings` (BD-101.2) must reproduce it byte for byte from M0.

| Ruling | Beads | Held artifact | Effective default | Status | Default digest |
|---|---|---|---|---|---|
| OPEN-OWN-02 | BD-248 | crate publication; emission of `forl-refining-v1-*` and `forl-pc-v1-…` packs; minting `SpeciesToken`/`PackId` into any shared store; the G-M3-MATDB re-run. Reading FS ids is not blocked (FE-07) | `forl-` in plans and internal crates (the source digest excludes the prefix (§54.1), and §60.9 lists the `FREF-REF-nnn` aliases. Naming rationale in ADR-001 (§0.8)); nothing published | Default (in force until ADR) | `blake3:a1cf2ca87e1245ff8d2000ff9f9afadcd4fd1e02cf41f4f213df9684d836a1e6` |
| OPEN-OWN-04 | BD-135, BD-248 | any pack or public product containing Tier-B bytes or derived parameters; custody-grade parity (ORC-26 licensed, API 581 RBI, ORC-36); public MX1 claims; with OPEN-OWN-02, the M3 `refining-v1` pack row (G-M3-MATDB; lead ruling on Part VIII) | Tier B fetched at run time; Tier C internal; open equations plus user-table hooks; derived parameters internal (DR-08; OPEN-R1-08) | Default (in force until ADR) | `blake3:d45e490e71ba1052cbb618f1834b62c1da2cea22431e28fb1e631809d85c6d99` |
| OPEN-OWN-15 | BD-020 | recording the NONGOAL rows, ADR-022 and the data-lane schema as owner-attributed; until ruled, durable registries mark them `attribution = lead_default`. A reversal reopens PQ-4 or PQ-5 (C023) | confirm all four as written in MOR_CASE §0 | Default (in force until ADR) | `blake3:b5eb9acf894ec33077a1294966baa55318cf43f039aab36f028fe776eb223697` |
| OPEN-OWN-17 | BD-096 | any production manifest linking Clarabel (FD-09); the G-SUB-OPT re-run for a Clarabel backend. It does not block G-SUB-OPT at M1 on `fsci-opt`/`fmine-lp` (§61.6), M1 confirmation minting (OPEN-SEC-02 is DESIGN, §63.9), or FD-21 (OPEN-OWN-19) | fail-closed: the M0 spike runs in scratch or dev only; no production `Cargo.toml` links Clarabel until ruled; `fsci-opt` and `fmine-lp` are the fallbacks. The cost of this default is named in §69.4 | Default (in force until ADR) | `blake3:7c7762ca3b46d5f9048c72ec3f2cff037db466207cc568ab618bb276462ef00f` |
| OPEN-OWN-18 | BD-059, BD-282 | `StreamState` freeze; store tables with conserved columns; receipts carrying C0 ledgers | element amounts (LC-1; ADR-026), confirmed by the Rust 10⁵-step HT/SRU/FCC property test. DR-01 is RESOLVED-pending-owner-ratification (FE-31) | Default (in force until ADR) | `blake3:021a6bf974c4cba66165e4f5666491697cf8f7c350cea2ef2c1fb2419bae663d` |
| OPEN-OWN-19 | BD-286 | production human-root keys and the key ceremony; durable keys or tokens signed through FD-21; the signature dependency slot of `forl-verify` and the Warrant verifier | air-gapped `forl-signer`; algorithm by ADR, Ed25519 a candidate; FD-21 provisionally pinned for non-durable M0–M1 dev keys only | Default (in force until ADR) | `blake3:e16739e61f2302c5d1b4b4a690a31ee5d48e23eeb21941baf5b77571d6ea7310` |

OPEN-OWN-03 is not a durable-output blocker: the pilot sponsor decides a branch, not a format (§69.4).

## 3. The rulings, in queue order

### OPEN-DATA-03 (alias OPEN-DEL-02)

- **Question.** Which durable store holds the WK0 archive? The meta requires a named durable store, but no store is named.
- **Options.**
  - the default: two independent operator-owned durable copies on different media, one off-site and neither on scratch storage
  - other stores the owner names; the snapshots are then copied there and re-hashed, and the M0 report records the move
- **Fail-closed default** (in force until ADR). two independent operator-owned durable copies on different media, one off-site and neither on scratch storage (BD-289), both BLAKE3-verified from a second machine (BD-038); the repository keeps locators only; capture never waits on the ruling (lead ruling, FU-20) Digest `blake3:6aaab9efd430c7deb2ac6a265f9cbffb843b02c1041a7e5f5ab3605804450a29`.
- **Deciding evidence.** the operator's store choice
- **Decider.** archive owner (`owner_role = "archive owner"`)
- **Decide by.** BD-002 / BD-289. Date: 2026-12-15. Beads: BD-002, BD-289.
- **Recommendation.** Use the two-store default, including one off-site
- **Cost of keeping the default.** Capture proceeds; verify both copies before archive closure
- **Reversible?** Yes
- **Blocks.**
  - Beads: BD-002, BD-289
  - Artifacts: G-DATA-SNAP-00's durability arm 00b at WK0 exit (BD-289's two copies, BLAKE3-verified from a second machine by BD-038); naming stores other than the default's two copies
  - Refusal codes: none
- **Durable-output blocker.** no
- **Status.** Default
- **Note.** Capture (G-DATA-SNAP-00 arm 00a) never waits on this ruling, and no default may use a scratch volume (Part VII).
- **Row digest.** `blake3:3a660bd3281b73a601da62d0b759949a86bb115037c221b075def4f482211cb6`

### OPEN-OWN-15

- **Question.** Unattributed premises: no real-time control, no private data at start, no FrankenSim fork (ADR-022, §0.8), the loss ordering
- **Options.**
  - confirm
  - amend
- **Fail-closed default** (in force until ADR). confirm all four as written in MOR_CASE §0 Digest `blake3:b5eb9acf894ec33077a1294966baa55318cf43f039aab36f028fe776eb223697`.
- **Deciding evidence.** an owner statement
- **Decider.** owner (`owner_role = "owner"`)
- **Decide by.** before BD-020. Beads: BD-020.
- **Recommendation.** Ratify the four premises after reviewing attribution
- **Cost of keeping the default.** Registries carry lead-default attribution
- **Reversible?** Yes, by ADR
- **Blocks.**
  - Beads: BD-020
  - Artifacts: recording the NONGOAL rows, ADR-022 and the data-lane schema as owner-attributed; until ruled, durable registries mark them `attribution = lead_default`. A reversal reopens PQ-4 or PQ-5 (C023)
  - Refusal codes: none
- **Read by id and digest.** BD-020
- **Claims.** C023, C024 (VER)
- **Durable-output blocker.** yes
- **Status.** Default
- **Row digest.** `blake3:840144f85f1ba891eaf273d2cceb1688853a0900bbbc98446eba41de4263d40d`

### OPEN-DEL-01

- **Question.** Which external timestamp authorities sign M0-FORECAST registrations? [U]
- **Options.**
  - two independent RFC 3161 authorities (timestamp_policy = TwoIndependentTsa), the pair declared in the ledger format before any registration that uses it
  - another pair of independent RFC 3161 authorities, declared in a new ledger format before any registration that uses it
- **Fail-closed default** (in force until ADR). One canonical policy (EDR CD-22 item 6; §52): two independent RFC 3161 receipts, which G-M0-FORECAST counts. The named weaker fallback, one RFC 3161 token plus a public git commit hash, is labelled `timestamp_policy = SingleTsaPlusGit`, reported as weaker and never counted toward the two-receipt requirement. A git commit timestamp alone is never independent evidence of when content existed Digest `blake3:1304b268bf7e69b3bb12ba94e28ef28d036f405bcc903d53370342ffdf9fdc9e`.
- **Deciding evidence.** the authorities' policies and trust roots, and that the two are independent (different operators and roots)
- **Decider.** delivery lead (`owner_role = "delivery lead"`)
- **Decide by.** before BD-014 / BD-015. Beads: BD-014, BD-015.
- **Recommendation.** One canonical policy (EDR CD-22 item 6; §52, §70.16): two independent RFC 3161 receipts, labelled `timestamp_policy = TwoIndependentTsa`, which G-M0-FORECAST requires. The named weaker fallback, one TSA plus a public git hash, is labelled `timestamp_policy = SingleTsaPlusGit`, reported as that weaker guarantee and not counted toward the two-receipt requirement; a git commit timestamp alone is never independent evidence
- **Cost of keeping the default.** One receipt is insufficient for the public registration count
- **Reversible?** Before registration
- **Blocks.**
  - Beads: BD-014, BD-015
  - Artifacts: counting a registration toward G-M0-FORECAST with fewer than two independent verified receipts; a change of authorities without a new declared ledger format
  - Refusal codes: none
- **Durable-output blocker.** no
- **Status.** Default
- **Note.** BD-014 closed on 2026-11-30 under this default: forecasts/wk0/format.json declares DigiCert and FreeTSA (the OPEN-RET-04 DESIGN default, the pair mining's forecasts/fy2026 used). The decide-by is past for BD-014, so a default, not a decision, governs (§69.1). BD-015 still waits.
- **Row digest.** `blake3:9ddb5692a47509174557e966ce6ec4a6c0407db3c2d3e25fe4a85430def8853d`

### OPEN-OWN-02 (alias OPEN-OWN-U08, OPEN-R1-01)

- **Question.** Crate, code and pack prefix
- **Options.**
  - `forl-`/`FORL-REF-`
  - `frefine-`/`FREF-REF-`
- **Fail-closed default** (in force until ADR). `forl-` in plans and internal crates (the source digest excludes the prefix (§54.1), and §60.9 lists the `FREF-REF-nnn` aliases. Naming rationale in ADR-001 (§0.8)); nothing published Digest `blake3:a1cf2ca87e1245ff8d2000ff9f9afadcd4fd1e02cf41f4f213df9684d836a1e6`.
- **Deciding evidence.** 13 exact crates.io checks per prefix, historical (FE-12)
- **Decider.** owner (`owner_role = "owner"`)
- **Decide by.** before crate or pack publication; BD-248. Beads: BD-248.
- **Recommendation.** Keep the provisional prefix until the namespace is ruled
- **Cost of keeping the default.** No public crates or production shared packs
- **Reversible?** Cheap before publication
- **Blocks.**
  - Beads: BD-248
  - Artifacts: crate publication; emission of `forl-refining-v1-*` and `forl-pc-v1-…` packs; minting `SpeciesToken`/`PackId` into any shared store; the G-M3-MATDB re-run. Reading FS ids is not blocked (FE-07)
  - Refusal codes: `914 pack_prefix_unratified`
- **Read by id and digest.** BD-020, BD-248, BD-329
- **Durable-output blocker.** yes
- **Status.** Default
- **Row digest.** `blake3:eeed59b3c86ada3045fefa1105d486d5161f747b5c26f7beb53558bd9a278d56`

### OPEN-OWN-16

- **Question.** Verification compute
- **Options.**
  - 32 core-hours nightly
  - other
- **Fail-closed default** (in force until ADR). 32 core-hours nightly; RG0 and RGR on every PR Digest `blake3:ca1469ce5f4d850937ecef924aaa7acaa15de3766b447e8a4d9fe865015d48bc`.
- **Deciding evidence.** BET-VV-04
- **Decider.** owner (`owner_role = "owner"`)
- **Decide by.** before BD-026 budgets. Beads: BD-026.
- **Recommendation.** Use 32 core-hours nightly, with per-job receipts
- **Cost of keeping the default.** Throughput and campaign size remain capped
- **Reversible?** Yes
- **Blocks.**
  - Beads: BD-026
  - Artifacts: KILL-VV-COST thresholds
  - Refusal codes: none
- **Durable-output blocker.** no
- **Status.** Default
- **Row digest.** `blake3:2d72361eb3fd5a8609c0503c8dc507052dcd61ee1e2ddceee4a21adef0f0360c`

### OPEN-SEC-01

- **Question.** Release-signing tool: which tool signs FORL releases?
- **Options.**
  - select the tool together with the OPEN-OWN-19 signer ruling (custody, algorithm, FD-21 crate)
  - ship no release-signing tool
- **Fail-closed default** (in force until ADR). none shipped until OPEN-OWN-19 is ruled Digest `blake3:f2c89af95c91034e8e229e0f86d4a45b3ea5bdeb44ab5e6f4993b709a99ef937`.
- **Deciding evidence.** the OPEN-OWN-19 ruling (DR-X5-1)
- **Decider.** owner / security lead (`owner_role = "owner"`)
- **Decide by.** after OPEN-OWN-19 and before signing a release.
- **Recommendation.** Keep tool selection coupled to signer ruling
- **Cost of keeping the default.** No release-signing tool ships
- **Reversible?** Yes before key provisioning
- **Blocks.**
  - Beads: BD-286
  - Artifacts: a shipped release-signing tool; signed releases
  - Refusal codes: none
- **Durable-output blocker.** no
- **Status.** Default
- **Row digest.** `blake3:0003e56bda028e92cee80fd4c4abb19987e1664b0fb473650a04e0758acd639a`

### OPEN-OWN-07 (alias OPEN-OWN-U10)

- **Question.** Relationship to incumbents
- **Options.**
  - coexist and parity-test
  - replace
- **Fail-closed default** (in force until ADR). coexist; NONGOAL: competing as a planning, scheduling or simulation product (C114 PART) Digest `blake3:ca61e23adcf19acb86377b11da227dcea4a0258ae42f3f5196136711fd60efa3`.
- **Deciding evidence.** pilot RCN0 parity
- **Decider.** owner (`owner_role = "owner"`)
- **Decide by.** before BD-016 outreach commitments. Beads: BD-016.
- **Recommendation.** Coexist and run parity
- **Cost of keeping the default.** No replacement positioning
- **Reversible?** Yes
- **Blocks.**
  - Beads: BD-016
  - Artifacts: positioning; P-23 non-goals
  - Refusal codes: none
- **Durable-output blocker.** no
- **Status.** Default
- **Row digest.** `blake3:d722bc52c5eab0b4fa15da9b60a73ff91e219d17bf92dcb3a1b5ea447ab10457`

### OPEN-OWN-03 (alias OPEN-OWN-U01)

- **Question.** Pilot target and sponsor
- **Options.**
  - 20–80 kb/d regional or specialty
  - mid-size complex independent
  - Canadian
  - none
- **Fail-closed default** (in force until ADR). `p_pilot = 0`; M2′ resourced; outreach from WK0. `p_pilot ≈ 0.85` is an elicited sensitivity crossover, not a probability (FE-04) Digest `blake3:c80c7c8edc1ce4c9b7d492766ff56d7993582ed09c62eef915e1f85d442dec03`.
- **Deciding evidence.** a signed NDA and sponsor
- **Decider.** owner / sponsor (`owner_role = "owner"`)
- **Decide by.** before BD-228 or M1 branch review. Beads: BD-228.
- **Recommendation.** Keep public branch resourced until signed intake
- **Cost of keeping the default.** Pilot branch waits
- **Reversible?** Yes before data intake
- **Blocks.**
  - Beads: BD-228
  - Artifacts: the M2-PILOT branch; G-DATA-01..03
  - Refusal codes: none
- **Read by id and digest.** BD-335
- **Durable-output blocker.** no
- **Status.** Default
- **Row digest.** `blake3:e4b311a9b45945b5f51191801317371a547a06028c83684b5a315dad9a8f8a33`

### OPEN-DEL-03

- **Question.** Who are the two external reviewers for KILL-M0-1's no-lift arm?
- **Options.**
  - name two independent reviewers by role under DR-X1-9
  - leave the reviewer arm Pending
- **Fail-closed default** (in force until ADR). Record reviewer arm Pending when either review is missing. G-M0-FIDELITY uses parity and blind fidelity (§66.3) Digest `blake3:7e0a1a134105d1ff20353e0d2d4edb8b2738767056da2ab21dfcea986556d5d4`.
- **Deciding evidence.** two reviewers named by role under DR-X1-9, with their independence recorded
- **Decider.** delivery lead (`owner_role = "delivery lead"`)
- **Decide by.** before BD-077 (M0). Beads: BD-077.
- **Recommendation.** Name two reviewers by role under DR-X1-9
- **Cost of keeping the default.** KILL-M0-1 reviewer arm stays Pending
- **Reversible?** Yes
- **Blocks.**
  - Beads: BD-077, BD-017
  - Artifacts: KILL-M0-1's reviewer arm (it stays Pending)
  - Refusal codes: none
- **Durable-output blocker.** no
- **Status.** Default
- **Row digest.** `blake3:babf0ea32f1a61967c901109eb391e3ce88022cccd487df49740659044e20c8d`

### OPEN-OWN-18 (alias OPEN-R1-03, OPEN-C0BASIS-01)

- **Question.** Confirm the C0 basis
- **Options.**
  - element amounts
  - split mass and µmol
- **Fail-closed default** (in force until ADR). element amounts (LC-1; ADR-026), confirmed by the Rust 10⁵-step HT/SRU/FCC property test. DR-01 is RESOLVED-pending-owner-ratification (FE-31) Digest `blake3:021a6bf974c4cba66165e4f5666491697cf8f7c350cea2ef2c1fb2419bae663d`.
- **Deciding evidence.** DR-01; the property test
- **Decider.** owner (`owner_role = "owner"`)
- **Decide by.** BD-059 evidence, before BD-282. Beads: BD-059, BD-282.
- **Recommendation.** Ratify ADR-026 after BD-058's receipt
- **Cost of keeping the default.** No frozen schema or durable C0 receipts
- **Reversible?** Migration after freeze
- **Blocks.**
  - Beads: BD-059, BD-282
  - Artifacts: `StreamState` freeze; store tables with conserved columns; receipts carrying C0 ledgers
  - Refusal codes: `304 freeze_without_ruling`
- **Read by id and digest.** BD-020, BD-059
- **Durable-output blocker.** yes
- **Status.** Default
- **Row digest.** `blake3:edb141405504328978ac8722b2a23752e9c6b4c2fe8ec96d05a9dbb2ec51339a`

### OPEN-OWN-04 (alias OPEN-OWN-U12)

- **Question.** Licences: Tier B, Tier C, licensed standards (API MPMS 11.1, API 581, ASTM D2270/D4737), redistribution of derived parameters. LQ-R2G-3 (EIA own-survey): does FE-09's internal rule cover EIA-878/888 (`SRC:EIA-17`) with no third-party values? Proposed default: Tier A when API v2 metadata identifies no third-party source, [U] pending the metadata check. F7r stays Internal pending the owner ruling.
- **Options.**
  - buy
  - user-supplied hooks
  - exclude
- **Fail-closed default** (in force until ADR). Tier B fetched at run time; Tier C internal; open equations plus user-table hooks; derived parameters internal (DR-08; OPEN-R1-08) Digest `blake3:d45e490e71ba1052cbb618f1834b62c1da2cea22431e28fb1e631809d85c6d99`.
- **Deciding evidence.** counsel; the EIA footnote check (DR-X6-5)
- **Decider.** owner / counsel (`owner_role = "owner"`)
- **Decide by.** before BD-135 public MX1 claims; BD-248. Beads: BD-135, BD-248.
- **Recommendation.** Use current hooks and Internal lanes; verify EIA-17 metadata for LQ-R2G-3
- **Cost of keeping the default.** MX1 rights-restricted claims and F7r stay Internal; production packs wait
- **Reversible?** Yes before release
- **Blocks.**
  - Beads: BD-135, BD-248
  - Artifacts: any pack or public product containing Tier-B bytes or derived parameters; custody-grade parity (ORC-26 licensed, API 581 RBI, ORC-36); public MX1 claims; with OPEN-OWN-02, the M3 `refining-v1` pack row (G-M3-MATDB; lead ruling on Part VIII)
  - Refusal codes: `508 licence_taint`
- **Read by id and digest.** BD-135, BD-248, BD-329
- **Durable-output blocker.** yes
- **Status.** Default
- **Row digest.** `blake3:5d35396ff18ea098e8dfa8a2c23054ebecd0906d6889c195d41701ce06fe801b`

### OPEN-OWN-05

- **Question.** Licence rider (MIT with the OpenAI/Anthropic rider, on asupersync and every pinned suite repo): hosted LLM agents calling `forl-mcp`, and FORL's distribution terms and whether it is a derivative work (the rider requires distributions to carry it unmodified)
- **Options.**
  - clear
  - internal only
- **Fail-closed default** (in force until ADR). internal evaluation only; FORL is not distributed until ruled Digest `blake3:c1cebdaae0765b7c1b38cc620910b6cdbb44129f060b151496c3edbc7604c72b`.
- **Deciding evidence.** counsel (mining RISK-17)
- **Decider.** owner / counsel (`owner_role = "owner"`)
- **Decide by.** before hosted BD-200 access or first distribution. Beads: BD-200.
- **Recommendation.** Keep internal evaluation pending whole-suite review
- **Cost of keeping the default.** External access and distribution wait
- **Reversible?** Yes before distribution
- **Blocks.**
  - Beads: BD-200
  - Artifacts: external or hosted-agent access to `forl-mcp` and the arena; any distribution of FORL code
  - Refusal codes: none
- **Durable-output blocker.** no
- **Status.** Default
- **Row digest.** `blake3:d02c1a9b487702b1ec1ece8cd01646107520424e1c6ac0b973c454579252c25c`

### OPEN-OWN-06 (alias OPEN-OWN-U13)

- **Question.** Primary gym consumer
- **Options.**
  - LLM tool agents through optimizers
  - RL
  - both
- **Fail-closed default** (in force until ADR). LLM tool agents first (C128 VER); RL in the annex behind KILL-GYM-RLREF Digest `blake3:f1e5ae8d9aa95c48bf2f37dc21d4d38cc400bf703541fb337d415922453d3248`.
- **Deciding evidence.** token arithmetic (2M vs 24M tokens per refinery-year, TOY); G-SP-03a
- **Decider.** owner (`owner_role = "owner"`)
- **Decide by.** before BD-159 audience freeze. Beads: BD-159.
- **Recommendation.** Start with LLM tool agents and keep RL gated
- **Cost of keeping the default.** RL remains an annex
- **Reversible?** Yes
- **Blocks.**
  - Beads: BD-159
  - Artifacts: `forl-gymnasium` priority; per-lane throughput targets
  - Refusal codes: none
- **Durable-output blocker.** no
- **Status.** Default
- **Row digest.** `blake3:ff7ae5d92996b12716304c826d6cbf8f6e8910854970269e7906b154669a2d4d`

### OPEN-OWN-08 (alias OPEN-OWN-U03, OPEN-OWN-U11)

- **Question.** First world and clock; when multi-company markets enter
- **Options.**
  - W1 Planning first
  - Ops first
  - W3 early
- **Fail-closed default** (in force until ADR). W1 Planning; W2 board at M5; W3 behind KILL-GYM-W3 Digest `blake3:fc37f9d172eb89d1f8217987a0e502c71a7dd7aa4ddb407e8e6f4302a120338c`.
- **Deciding evidence.** DR-X3-10; KILL-GYM-SEAT; KILL-GYM-W3
- **Decider.** owner (`owner_role = "owner"`)
- **Decide by.** before BD-150 and BD-184. Beads: BD-150, BD-184.
- **Recommendation.** Use W1 Planning first
- **Cost of keeping the default.** W2/W3 wait for their evidence
- **Reversible?** Yes before seal
- **Blocks.**
  - Beads: BD-150, BD-184
  - Artifacts: W2/W3 battery scheduling
  - Refusal codes: none
- **Durable-output blocker.** no
- **Status.** Default
- **Row digest.** `blake3:b5ed53b96fb489510573f1803639552aebf49e023cdccc0c436f6c5b9a99815f`

### OPEN-OWN-09 (alias OPEN-R1-10)

- **Question.** Shared suite crates (`gym-contract`, basis algebra, opt)
- **Options.**
  - shared now
  - local and extractable
- **Fail-closed default** (in force until ADR). local, schema-compatible, Cx-free; extract once two siblings commit Digest `blake3:71ad7595486b8772872b64aee63988b11166fd8ca0c09eebee85064c145c0b1d`.
- **Deciding evidence.** sibling commitments (UA-FORL-17..19)
- **Decider.** owner (`owner_role = "owner"`)
- **Decide by.** before suite extraction; BD-023 crate policy. Beads: BD-023.
- **Recommendation.** Keep schema-compatible Cx-free crates local until two siblings commit
- **Cost of keeping the default.** Shared crate extraction waits
- **Reversible?** Yes before extraction
- **Blocks.**
  - Beads: BD-023
  - Artifacts: suite extraction
  - Refusal codes: none
- **Durable-output blocker.** no
- **Status.** Default
- **Row digest.** `blake3:31cdaacafdf395ecccfbc278fdde4cec673ec5ae762096ca24f19f75a61880d6`

### OPEN-OWN-12

- **Question.** Public leaderboard and seed custody
- **Options.**
  - private
  - public dev lane
  - fully public
- **Fail-closed default** (in force until ADR). private board; confirmation seed root held server-side; public dev lane only Digest `blake3:b6e9ac53e65f2033e47e823538a21d36296a2839edd6930a9b8b97083abc6736`.
- **Deciding evidence.** data-rights review; G-GYM-05
- **Decider.** owner (`owner_role = "owner"`)
- **Decide by.** before BD-240 public-facing board. Beads: BD-240.
- **Recommendation.** Use the private board and public dev lane
- **Cost of keeping the default.** Confirmation board stays private
- **Reversible?** Yes before publication
- **Blocks.**
  - Beads: BD-240
  - Artifacts: public boards
  - Refusal codes: none
- **Durable-output blocker.** no
- **Status.** Default
- **Row digest.** `blake3:86551b0f41ab973ad0c2805a60bf18c66cc47a3f6198cac8c14c46c13e540ff7`

### OPEN-OWN-17

- **Question.** Admission of non-suite pure-Rust solver crates, starting with Clarabel 0.11.1 (FE-17's scope)
- **Options.**
  - admit with pins and an independent checker
  - suite-only
- **Fail-closed default** (in force until ADR). fail-closed: the M0 spike runs in scratch or dev only; no production `Cargo.toml` links Clarabel until ruled; `fsci-opt` and `fmine-lp` are the fallbacks. The cost of this default is named in §69.4 Digest `blake3:7c7762ca3b46d5f9048c72ec3f2cff037db466207cc568ab618bb276462ef00f`.
- **Deciding evidence.** C008; DR-X2-12
- **Decider.** owner (`owner_role = "owner"`)
- **Decide by.** BD-096 evidence; before the inequality arm of G-M2P-PARITY. Beads: BD-096.
- **Recommendation.** Keep solver-only default until independent checker and pinned QP evidence
- **Cost of keeping the default.** §69.4
- **What that cost means.**
  - reconciliation is equality-constrained WLS only; inequality-active cases refuse with 935 `opt_backend_not_admitted` (exit 4; the payload names this ruling) or are reduced (OPEN-NUM-01, §61.6), and any solve routed to a backend without an admission receipt refuses 935 likewise (§60.9);
  - RCN0 parity (G-M2P-PARITY) with a site whose own reconciliation uses inequality bounds waits for the ruling;
  - M1 LPs run on dense `fsci-opt` linprog with `fmine-lp` as checked fallback, with a named risk of missing p95 < 1 s on the medium monthly LP (OPEN-NUM-02; on a miss, PDLP screening with checked bounds and a size-restricted planning class, with no optimality claim);
  - KILL-M3-SOLVER's fallback is the M1 backend, not Clarabel (§67.2).
- **Reversible?** Yes before parity commitments
- **Blocks.**
  - Beads: BD-096
  - Artifacts: any production manifest linking Clarabel (FD-09); the G-SUB-OPT re-run for a Clarabel backend. It does not block G-SUB-OPT at M1 on `fsci-opt`/`fmine-lp` (§61.6), M1 confirmation minting (OPEN-SEC-02 is DESIGN, §63.9), or FD-21 (OPEN-OWN-19)
  - Refusal codes: `935 opt_backend_not_admitted`
- **Claims.** C008 (VER)
- **Durable-output blocker.** yes
- **Status.** Default
- **Row digest.** `blake3:3065d95693663c5934c64d8ee9af21296197bdcca3330d6f350c3bc15fd9241d`

### OPEN-OWN-20 (alias OPEN-OWN-U09)

- **Question.** How gym realism is validated without private data
- **Options.**
  - hindcasts against EIA/EPA/CER aggregates
  - deep-research examples
  - published cases
- **Fail-closed default** (in force until ADR). HCW1/HCW2 hindcasts with declared inputs vs scored outputs and a negative control. No leaderboard claims realism beyond them Digest `blake3:ffb6ef52f7cacde4eb0650ee67080431d34f118d81adb42c3e0be9f65c14c0fc`.
- **Deciding evidence.** G-M1-HINDCAST-W1; G-M2PUB-HINDCAST; C014 PART
- **Decider.** owner (`owner_role = "owner"`)
- **Decide by.** before BD-193/239 realism claims. Beads: BD-193, BD-239.
- **Recommendation.** Use HCW1/HCW2 with negative controls and frozen input/target split
- **Cost of keeping the default.** Realism claims stay within evaluated scopes
- **Reversible?** Yes before publication
- **Blocks.**
  - Beads: BD-193, BD-239
  - Artifacts: any realism claim on boards or public products
  - Refusal codes: none
- **Durable-output blocker.** no
- **Status.** Default
- **Row digest.** `blake3:9fbc72e0e836bea8d3a5407e75338d605a2cb3090878d0fa763fe60ca7f56bab`

### OPEN-OWN-19 (alias OPEN-R1-05, OPEN-WAR-03)

- **Question.** Signer custody, algorithm and the FD-21 signature crate (one decision: the crate follows the algorithm)
- **Options.**
  - air-gapped host with Ed25519
  - HSM or enclave
  - for the crate, the suite precedent `ed25519-dalek =3.0.0` (frankensearch `Cargo.toml:186` @ `8de81f7f`; [U] on FORL's nightly) or another pinned crate
- **Fail-closed default** (in force until ADR). air-gapped `forl-signer`; algorithm by ADR, Ed25519 a candidate; FD-21 provisionally pinned for non-durable M0–M1 dev keys only Digest `blake3:e16739e61f2302c5d1b4b4a690a31ee5d48e23eeb21941baf5b77571d6ea7310`.
- **Deciding evidence.** DR-X5-1
- **Decider.** owner / security lead (`owner_role = "owner"`)
- **Decide by.** before BD-286. Beads: BD-286.
- **Recommendation.** Use air-gapped rehearsal and evaluate the Ed25519 candidate
- **Cost of keeping the default.** Dev keys only; no durable signatures
- **Reversible?** Before the ceremony
- **Blocks.**
  - Beads: BD-286
  - Artifacts: production human-root keys and the key ceremony; durable keys or tokens signed through FD-21; the signature dependency slot of `forl-verify` and the Warrant verifier
  - Refusal codes: none
- **Durable-output blocker.** yes
- **Status.** Default
- **Row digest.** `blake3:3e407a54183111bd4a7816c4de679de6d66fd714dd5767b29b260988882a6af1`

### OPEN-OWN-21 (alias OPEN-WAR-04)

- **Question.** Canadian governance: CSA Z767, E2 Regulations, provincial rows (all [U]); C103, C104 PART
- **Options.**
  - rule per jurisdiction
  - defer
- **Fail-closed default** (in force until ADR). Canadian sites run at A2 + P only Digest `blake3:8db4a8089057e2a1a823eaca344a61aabd5d5ba8ccd49d58f7c9a900074e9f1d`.
- **Deciding evidence.** counsel; C103, C104
- **Decider.** owner / counsel (`owner_role = "owner"`)
- **Decide by.** before any Canadian tier above A2 + P; BD-234. Beads: BD-234.
- **Recommendation.** Keep Canadian sites at A2 + P until jurisdiction evidence
- **Cost of keeping the default.** No higher Canadian authority
- **Reversible?** Yes before activation
- **Blocks.**
  - Beads: BD-234
  - Artifacts: Canadian rows above A2 + P in `human_acts.toml` and `decision_classes.toml`
  - Refusal codes: none
- **Durable-output blocker.** no
- **Status.** Default
- **Row digest.** `blake3:efe723b85d96d8734b508dca83ca4218d2742601ad4677a11f6bd3e1c93bb4e3`

### OPEN-OWN-10

- **Question.** Interim lumped/LHHW kinetics vs `chemistry:ADR-010`; the specialty boundary
- **Options.**
  - exception
  - defer
- **Fail-closed default** (in force until ADR). refining-local behind a graduation bead plus a co-filed `UA-*`; base stocks in, finished lubes out Digest `blake3:5ae62616581fdf285e19e83307ea803a8f7e89f1832a35ad9f3bd21136e9a50c`.
- **Deciding evidence.** chemistry's ratification
- **Decider.** owner / chemistry lead (`owner_role = "owner"`)
- **Decide by.** before taking BD-266 evidence into kinetic graduation. Beads: BD-266.
- **Recommendation.** Keep refining-local kinetics behind the graduation bead and co-file the upstream ask
- **Cost of keeping the default.** No upstream graduation; base stocks stay in scope
- **Reversible?** Yes
- **Blocks.**
  - Beads: BD-266
  - Artifacts: moving kinetics to FrankenChemistry
  - Refusal codes: none
- **Durable-output blocker.** no
- **Status.** Default
- **Row digest.** `blake3:c7c6a940c990cc13658954b525bf76a601ed0f578cd85651411fd769f5913de6`

### OPEN-OWN-11 (alias DR-13)

- **Question.** Ceilings per decision class; REV1 commercial classes (DC-SPOT, DC-HEDGE, DC-RIN-TRADE) after M4
- **Options.**
  - only INV-WAR-12-admissible options: repair (a), REV1 commercial classes capped at A2
  - repair (b), up to A3 only with a proven veto-before-binding window
  - or one level lower for every SEV2 class (FE-17)
- **Fail-closed default** (in force until ADR). one level lower for every SEV2 class; REV1 commercial classes at A2 through M4 Digest `blake3:5bec361a8b9310bd8ee0efc1c4d55b08e2eb4f1f4fa6e54cdb77c3b75a3272ad`.
- **Deciding evidence.** INV-WAR-12; evidence that a veto window closes before binding
- **Decider.** owner / counsel (`owner_role = "owner"`)
- **Decide by.** before commercial ceilings above A2; BD-271. Beads: BD-271.
- **Recommendation.** Maintain A2 through M4 and one level lower for SEV2
- **Cost of keeping the default.** Commercial ceilings stay low until veto evidence
- **Reversible?** Yes before ceiling release
- **Blocks.**
  - Beads: BD-271
  - Artifacts: ceiling rows in `decision_classes.toml` above A2 for commercial classes
  - Refusal codes: none
- **Durable-output blocker.** no
- **Status.** Default
- **Row digest.** `blake3:77dc1a70152a6e49e75dce3532ece924c0263e468171fd6c2d5a491a96be5732`

### OPEN-OWN-14

- **Question.** IW-27 random-horizon γ
- **Options.**
  - per season kind
  - global
- **Fail-closed default** (in force until ADR). γ = the declared per-period discount factor (e^{−rΔt} or (1+r_eff)^(−Δt) for Δt in years (§37.6)), never the rate r = WACC (FE-32 erratum to IW and by_agy). A disagreement withholds promotion Digest `blake3:456299be39d6b871908aab7d0326d3241aeaad8d914dd3c428cd6f95b465f9cc`.
- **Deciding evidence.** IW-27 on M4 seasons
- **Decider.** owner (`owner_role = "owner"`)
- **Decide by.** before BD-262 marked promotion. Beads: BD-262.
- **Recommendation.** Require the four FE-21 checks and mark-free cross-check
- **Cost of keeping the default.** Flagship Reliability stays raw until qualification
- **Reversible?** Yes before promotion
- **Blocks.**
  - Beads: BD-262
  - Artifacts: Reliability and Capital promotion
  - Refusal codes: none
- **Durable-output blocker.** no
- **Status.** Default
- **Row digest.** `blake3:2721faad367b748ebc2fada12c7533ad3d27411c9afeb42102d2c3d56c824ce9`

### OPEN-OWN-01 (alias OPEN-OWN-U02)

- **Question.** What "end to end autonomously" (E002) means for a real company
- **Options.**
  - (a) gym G + P + A2
  - (b) (a) + E for SEV1 information classes in FORL's ledger after G-WAR-05
  - (c) (b) + external-write SEV1 classes (BET-14b: DC-LAB, DC-SCHED, DC-WO and DC-DQ's CMMS requests), then REV1 commercial classes at A3 with a veto window, on a post-M2 pilot write lane at M5+
  - (d) no real-world delegation milestones
- **Fail-closed default** (in force until ADR). (a): `forl-warrantd` dormant, `null` dispatch only, G-WAR-05 kept conditional. No option schedules plant-operations autonomy (C118 PART; E025) Digest `blake3:261bebb63e7b1918aa3ad90f190d1fcfcccb73436ae57f4ea9aa46e4b47604a5`.
- **Deciding evidence.** counsel on Band C (C088–C090); BET-14a/b; approver OC curve; principal lifetimes (DR-X5-7); DR-06
- **Decider.** owner / counsel (`owner_role = "owner"`)
- **Decide by.** before BD-234 promotion or external dispatch BD-271. Beads: BD-234, BD-271.
- **Recommendation.** Use option (a)
- **Cost of keeping the default.** Activation waits within the authority boundary
- **Reversible?** Yes before activation
- **Blocks.**
  - Beads: BD-234, BD-271
  - Artifacts: `forl-warrantd` activation; `dispatch-*` beyond null; BET-14b
  - Refusal codes: none
- **Read by id and digest.** BD-271
- **Durable-output blocker.** no
- **Status.** Default
- **Row digest.** `blake3:5f52478d3546a8ea68e35cb14acc8c24a0f51a076faebf43d6322cf49b385807`

### OPEN-OWN-13

- **Question.** Liability for dispatched effects
- **Options.**
  - insure and enable
  - none
- **Fail-closed default** (in force until ADR). `null` adapter only Digest `blake3:82e79248cf3c18586eb48040ad580901a1c583eb94fcacb3a88d48b686977fe3`.
- **Deciding evidence.** counsel
- **Decider.** owner / counsel (`owner_role = "owner"`)
- **Decide by.** before any non-null BD-271 adapter. Beads: BD-271.
- **Recommendation.** Keep null dispatch until liability is ruled
- **Cost of keeping the default.** External dispatch unavailable
- **Reversible?** Yes before enablement
- **Blocks.**
  - Beads: BD-271
  - Artifacts: any non-null dispatch adapter
  - Refusal codes: none
- **Read by id and digest.** BD-271
- **Durable-output blocker.** no
- **Status.** Default
- **Row digest.** `blake3:1f058055fd9282f78564071ab15d6172a011fcfa9297efd7b214e94a897b8565`

## 4. Rows ratified by the lead role

These rows are listed apart from the owner queue: the lead role ratifies them, and the owner is not asked to decide them (§69.1; P1 ruling S1 G01-Q9; P3R-R1 row 40).

### OPEN-R1-04

- **Question.** Refusal numbering: does the §60.9 refusal registry keep R1's numbering (R1 §3.5 as proposed, amended by FE-06)? R1 departs from mining in four places: lookahead in 5xx with exit 3 (mining uses 1xx: 108, 110); 507's exit 8 becomes 6; 604 is re-homed to 715; and the B3 string-code exits.
- **Options.**
  - ratify R1's numbering as amended by FE-06 (§60.9)
  - renumber to mining's codes where R1 departs from them
- **Fail-closed default** (in force until ADR). the §60.9 refusal registry as designed (R1 §3.5 as proposed, amended by FE-06); no durable schema freezes until the lead ratifies it (ADR-017 registry lock, §62.1) Digest `blake3:006035a33b1d6fe5a6d257dd8c74b7d2b10d7013a1af284d391c76b949564475`.
- **Deciding evidence.** the lead's review of the four departures against mining's codes, recorded at BD-059's freeze evidence
- **Decider.** lead (`owner_role = "lead"`)
- **Decide by.** BD-059's freeze guard, before BD-282. Beads: BD-059, BD-282.
- **Recommendation.** Ratify at BD-059's freeze evidence, before BD-282
- **Cost of keeping the default.** No durable schema freeze: a durable write under the registry lock refuses 304 freeze_without_ruling
- **Reversible?** Yes, before the freeze
- **Blocks.**
  - Beads: BD-059, BD-282
  - Artifacts: every frozen schema under the registry lock (ADR-017; §62.1); BD-059's freeze-boundary guard
  - Refusal codes: `304 freeze_without_ruling`
- **Read by id and digest.** BD-059
- **Durable-output blocker.** no
- **Status.** Default
- **Note.** Listed apart from the owner queue: the lead role ratifies it, and the owner is never asked to decide it (P1 ruling S1 G01-Q9; P3R-R1 row 40).
- **Row digest.** `blake3:b2161ad9f12b4b7a8c30aed928e537ad3614060bb7311d2534b185e66e558727`

## 5. Superseded records

### OPEN-SEC-02

- **Question.** Entropy for `ArenaSecret`, seed roots and nonces: which entropy source?
- **Options.**
  - asupersync 0.7.0's OsEntropy through Cx::random_bytes (adopted)
  - an independent entropy crate (needs its own ADR)
- **Resolution.** DESIGN (resolved by evidence, R2): asupersync 0.7.0's `OsEntropy` through `Cx::random_bytes` in `ScenarioVaultRegion` (§58.2, §58.4); `getrandom` is already in the closure through the admitted pin, so no crate is admitted. Any proposal for an independent entropy crate requires its own ADR; the M1 slice uses the existing admitted pin Digest `blake3:3740a8e479c22da4f60e80adf26a18e2ebc93fdc3112c1c84811e1bee9530e09`.
- **Evidence.** `planning/plan_parts/12_partIX.md#63.9-OPEN-SEC-02`; `planning/plan_parts/01_part0_partI.md#0.8`
- **Deciding evidence.** asupersync 0.7.0's admitted pin already carries getrandom in its closure (§58.2, §58.4)
- **Decider.** owner / security lead (`owner_role = "owner"`)
- **Decide by.** resolved by evidence (R2).
- **Recommendation.** None: resolved by evidence (R2)
- **Cost of keeping the default.** None
- **Reversible?** An independent entropy crate needs its own ADR
- **Blocks.**
  - Beads: none
  - Artifacts: none
  - Refusal codes: none
- **Durable-output blocker.** no
- **Status.** Superseded
- **Row digest.** `blake3:76711a3acf5933574f39d72839421eda96f2adadcd467959395d8fedbcfe69c6`

## 6. Row digests

Beads that read a row by id and digest (BD-329, BD-335 and others) compare against these.

| Row | Status | Default digest | Row digest |
|---|---|---|---|
| OPEN-DATA-03 | Default | `blake3:6aaab9efd430c7deb2ac6a265f9cbffb843b02c1041a7e5f5ab3605804450a29` | `blake3:3a660bd3281b73a601da62d0b759949a86bb115037c221b075def4f482211cb6` |
| OPEN-DEL-01 | Default | `blake3:1304b268bf7e69b3bb12ba94e28ef28d036f405bcc903d53370342ffdf9fdc9e` | `blake3:9ddb5692a47509174557e966ce6ec4a6c0407db3c2d3e25fe4a85430def8853d` |
| OPEN-DEL-03 | Default | `blake3:7e0a1a134105d1ff20353e0d2d4edb8b2738767056da2ab21dfcea986556d5d4` | `blake3:babf0ea32f1a61967c901109eb391e3ce88022cccd487df49740659044e20c8d` |
| OPEN-OWN-01 | Default | `blake3:261bebb63e7b1918aa3ad90f190d1fcfcccb73436ae57f4ea9aa46e4b47604a5` | `blake3:5f52478d3546a8ea68e35cb14acc8c24a0f51a076faebf43d6322cf49b385807` |
| OPEN-OWN-02 | Default | `blake3:a1cf2ca87e1245ff8d2000ff9f9afadcd4fd1e02cf41f4f213df9684d836a1e6` | `blake3:eeed59b3c86ada3045fefa1105d486d5161f747b5c26f7beb53558bd9a278d56` |
| OPEN-OWN-03 | Default | `blake3:c80c7c8edc1ce4c9b7d492766ff56d7993582ed09c62eef915e1f85d442dec03` | `blake3:e4b311a9b45945b5f51191801317371a547a06028c83684b5a315dad9a8f8a33` |
| OPEN-OWN-04 | Default | `blake3:d45e490e71ba1052cbb618f1834b62c1da2cea22431e28fb1e631809d85c6d99` | `blake3:5d35396ff18ea098e8dfa8a2c23054ebecd0906d6889c195d41701ce06fe801b` |
| OPEN-OWN-05 | Default | `blake3:c1cebdaae0765b7c1b38cc620910b6cdbb44129f060b151496c3edbc7604c72b` | `blake3:d02c1a9b487702b1ec1ece8cd01646107520424e1c6ac0b973c454579252c25c` |
| OPEN-OWN-06 | Default | `blake3:f1e5ae8d9aa95c48bf2f37dc21d4d38cc400bf703541fb337d415922453d3248` | `blake3:ff7ae5d92996b12716304c826d6cbf8f6e8910854970269e7906b154669a2d4d` |
| OPEN-OWN-07 | Default | `blake3:ca61e23adcf19acb86377b11da227dcea4a0258ae42f3f5196136711fd60efa3` | `blake3:d722bc52c5eab0b4fa15da9b60a73ff91e219d17bf92dcb3a1b5ea447ab10457` |
| OPEN-OWN-08 | Default | `blake3:fc37f9d172eb89d1f8217987a0e502c71a7dd7aa4ddb407e8e6f4302a120338c` | `blake3:b5ed53b96fb489510573f1803639552aebf49e023cdccc0c436f6c5b9a99815f` |
| OPEN-OWN-09 | Default | `blake3:71ad7595486b8772872b64aee63988b11166fd8ca0c09eebee85064c145c0b1d` | `blake3:31cdaacafdf395ecccfbc278fdde4cec673ec5ae762096ca24f19f75a61880d6` |
| OPEN-OWN-10 | Default | `blake3:5ae62616581fdf285e19e83307ea803a8f7e89f1832a35ad9f3bd21136e9a50c` | `blake3:c7c6a940c990cc13658954b525bf76a601ed0f578cd85651411fd769f5913de6` |
| OPEN-OWN-11 | Default | `blake3:5bec361a8b9310bd8ee0efc1c4d55b08e2eb4f1f4fa6e54cdb77c3b75a3272ad` | `blake3:77dc1a70152a6e49e75dce3532ece924c0263e468171fd6c2d5a491a96be5732` |
| OPEN-OWN-12 | Default | `blake3:b6e9ac53e65f2033e47e823538a21d36296a2839edd6930a9b8b97083abc6736` | `blake3:86551b0f41ab973ad0c2805a60bf18c66cc47a3f6198cac8c14c46c13e540ff7` |
| OPEN-OWN-13 | Default | `blake3:82e79248cf3c18586eb48040ad580901a1c583eb94fcacb3a88d48b686977fe3` | `blake3:1f058055fd9282f78564071ab15d6172a011fcfa9297efd7b214e94a897b8565` |
| OPEN-OWN-14 | Default | `blake3:456299be39d6b871908aab7d0326d3241aeaad8d914dd3c428cd6f95b465f9cc` | `blake3:2721faad367b748ebc2fada12c7533ad3d27411c9afeb42102d2c3d56c824ce9` |
| OPEN-OWN-15 | Default | `blake3:b5eb9acf894ec33077a1294966baa55318cf43f039aab36f028fe776eb223697` | `blake3:840144f85f1ba891eaf273d2cceb1688853a0900bbbc98446eba41de4263d40d` |
| OPEN-OWN-16 | Default | `blake3:ca1469ce5f4d850937ecef924aaa7acaa15de3766b447e8a4d9fe865015d48bc` | `blake3:2d72361eb3fd5a8609c0503c8dc507052dcd61ee1e2ddceee4a21adef0f0360c` |
| OPEN-OWN-17 | Default | `blake3:7c7762ca3b46d5f9048c72ec3f2cff037db466207cc568ab618bb276462ef00f` | `blake3:3065d95693663c5934c64d8ee9af21296197bdcca3330d6f350c3bc15fd9241d` |
| OPEN-OWN-18 | Default | `blake3:021a6bf974c4cba66165e4f5666491697cf8f7c350cea2ef2c1fb2419bae663d` | `blake3:edb141405504328978ac8722b2a23752e9c6b4c2fe8ec96d05a9dbb2ec51339a` |
| OPEN-OWN-19 | Default | `blake3:e16739e61f2302c5d1b4b4a690a31ee5d48e23eeb21941baf5b77571d6ea7310` | `blake3:3e407a54183111bd4a7816c4de679de6d66fd714dd5767b29b260988882a6af1` |
| OPEN-OWN-20 | Default | `blake3:ffb6ef52f7cacde4eb0650ee67080431d34f118d81adb42c3e0be9f65c14c0fc` | `blake3:9fbc72e0e836bea8d3a5407e75338d605a2cb3090878d0fa763fe60ca7f56bab` |
| OPEN-OWN-21 | Default | `blake3:8db4a8089057e2a1a823eaca344a61aabd5d5ba8ccd49d58f7c9a900074e9f1d` | `blake3:efe723b85d96d8734b508dca83ca4218d2742601ad4677a11f6bd3e1c93bb4e3` |
| OPEN-R1-04 | Default | `blake3:006035a33b1d6fe5a6d257dd8c74b7d2b10d7013a1af284d391c76b949564475` | `blake3:b2161ad9f12b4b7a8c30aed928e537ad3614060bb7311d2534b185e66e558727` |
| OPEN-SEC-01 | Default | `blake3:f2c89af95c91034e8e229e0f86d4a45b3ea5bdeb44ab5e6f4993b709a99ef937` | `blake3:0003e56bda028e92cee80fd4c4abb19987e1664b0fb473650a04e0758acd639a` |
| OPEN-SEC-02 | Superseded | `blake3:3740a8e479c22da4f60e80adf26a18e2ebc93fdc3112c1c84811e1bee9530e09` | `blake3:76711a3acf5933574f39d72839421eda96f2adadcd467959395d8fedbcfe69c6` |
