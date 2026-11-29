# PART X — VERIFICATION, GATES, RISKS AND OPEN QUESTIONS (Crosscheck)

Crosscheck is the subsystem that decides whether any FORL statement may be believed: the gauntlet crate `forl-vv`
(test-only, layer T), the shipped offline verifier `forl-verify`, the Warrant conformance crate `forl-conformance`
and `xtask` (R1 §1.2, §5). The codename is the ASTM interlaboratory crosscheck, in which a laboratory proves its
numbers on samples whose true value it does not know. A refiner will recognise the pattern. Proficiency samples
correspond to planted defects, certified reference materials to honest controls, and the yield accountant's monthly
tie-out to the rule that a balance closes exactly or the period stays open. The pre-startup safety review (PSSR)
corresponds to admission records that cite the actual build. Part X holds the gauntlet (§64), the claims registry
(§65), every gate (§66), every kill (§67), the risks (§68) and the open questions with the owner-ruling packet (§69).

## 64. The gauntlet RG0–RG5, RGV, RGX, RGR, RGO

### 64.1 Verdict

| Question | Answer | Label | Source |
|---|---|---|---|
| Are unit tests and committed goldens enough? | No. Self-generated goldens bless the bug. They remain a local regression floor inside RG0 and RG5 | **FACT** (HYP-B7-A killed as sufficient) | B7 §3.1; DR-X7-1; E031 |
| Is a classical tiered gauntlet (laws, oracles, metamorphic relations) enough? | No. RG0–RG3 alone kill 6 of the 8 planted defects (PD-01..06; they miss the PD-07 exploit and the PD-08 silent stand-in). Adding RGX and RGR kills 8 of 8 (§64.6) | **FACT** (ablation re-run; the §64.6 matrix) | ADJ_cc3 §2.1 P1 (the "5/8" in its summary is the drop-B figure); DR-X7-2 |
| Do public hindcasts and aggregate envelopes verify unit physics? | No. RGV makes no unique kill in PD-01..08. It is the calibration lane and gates only claims of kind `ReconciliationPlausibility` | **FACT** | DR-X7-3, DR-X7-5; GB-B7-3 |
| Do foils and red-team search replace tests? | No. A symmetric defect cancels in paired reward. Fixed foils block; search is time-boxed exploration until BET-16 decides | **DESIGN**; DR-07 **OPEN** | DR-X7-4, DR-X7-15; FE-11 |
| Adopted design | HYP-B7-E, amended: a claim-bound, two-population gauntlet with two-directional liveness, three verifiers and three trust roots | **DESIGN** | meta PQ-9; INT-cc3-19; DR-17 |
| Is Q-001 "not malformed"? | Not shown. The B7 pilot battery fails the cast ordering; the claim is a HYPOTHESIS until G-Q001 passes | **HYPOTHESIS** | DR-X7-6; DR-22 |
| What happens if a gate is fooled? | INC0 (the program's Sev-0). Every bound claim row flips `Revoked` (§65.6, KILL-VV-FOOLED) | **DESIGN** | B7 §4 A5; X7 (UPHOLD) |

**Whom Crosscheck serves.** It serves every `DecisionClassId`, because promotion needs gauntlet evidence and
G-WAR-05 (§44–§45). It serves every `SeatId` role (CrudeTrader … CapitalAllocator), because a battery is valid only
after G-GYM-02, -03 and -07. It serves every public product, which carries lane stamps (G-VV-RGR-03). It serves no
seat as a player.

### 64.2 Four claim kinds, six surfaces, one kind per gate

**DESIGN (mining §33.1; B7 §1).** A result may be described only by the claim its evidence supports.

| `VvClaimKind` | Proves | Does not prove | Tiers | Permitted wording |
|---|---|---|---|---|
| `Parity` | FORL reproduces a pinned equation, solver or tool on identical inputs and convention vector | that the reference describes real plants | RG2, RGO | "reproduces ORC-nn to tolerance t under convention V" |
| `KnownAnswers` | exact laws hold; estimators and scoring recover seeded sealed truth with stated power and coverage | that real refineries follow the synthetic prior | RG0, RG1, RG3, RG4, RG5, RGX | "closes S to 0 µmol and recovers the seeded fault with c% coverage over n replicates" |
| `ReconciliationPlausibility` | simulated aggregates, hindcasts and booked money agree with external history or an independent FA replay | that the next period or an unobserved site matches | RGV, RG2 (FA) | "reproduces k of n declared shock responses within band B with zero lookahead" |
| `Performance` | throughput, latency and CI cost on named hardware and sizes | correctness or realism | RG5 (mode tag), G-SP-03a, G-SP-03b | "p95 = x on host H at size N, class C1" |

- **Naming (EDR-2; FE-38).** The gauntlet's evidence kind is `VvClaimKind` (renamed from this table's earlier
  `ClaimKind`). It says what kind of verification evidence supports a row. FE-38's `ClaimKind { Observation, Forecast,
  Counterfactual, ArithmeticIdentity, AdministrativeRecord }` (single home §7.5) says what kind of proposition a claim
  is. The two are orthogonal fields: a `Forecast` claim can carry `KnownAnswers` evidence about its estimator and
  `ReconciliationPlausibility` evidence about its hindcasts, and neither field is derived from the other.
- **Control gates.** Integrity (RGR), admission (`INT-*`, G-SUB-*), data acquisition (G-DATA-*) and program gates
  (milestone exits) state no result. They can never be cited as evidence that a number is right.
- **Rule.** A gate names exactly one claim kind. A report or gate record that mixes kinds fails G-VV-RGR-01.
- **The six surfaces** (B7 §1):
  - simulator: `forl-basis`, `-assay`, `-stream`, `-thermo-bridge`, `-unitops`, `-flowsheet`, `-tankage`, `-clock`,
    `-events`, `-emissions`;
  - solvers: the admitted cold LP backend (`fsci-opt`, with `fmine-lp` as checked fallback, at M1; Clarabel IPM only
    if OPEN-OWN-17 admits it, FE-17), bounded `fsci-opt` MILP, the independent checker, later dual simplex and SLP, the index-1
    DAE lane, bilinear reconciliation;
  - market world: `forl-market`, `-calib-market`, `-rulebook`, `-contract`;
  - accounting bridge: `forl-ledger`, `-treasury`, `-fa-bridge`, `fa-verify`;
  - gym scoring: `forl-scenario`, `-gym`, `-marks`, `-baselines`, `-arena`;
  - agent surface and authority: `forl-surface`, `-cli`, `-mcp`, `-tui`, `-warrant`, `-signer`, `-warrantd`.

### 64.3 Two populations and two-directional liveness

**DESIGN.** The gauntlet defends against two optimizing populations.
- **Gym agents** maximize score. They find profitable asymmetries in physics, marks or requirements, as PD-07 does
  (C016 PART: intertemporal Goodhart and simulator artefacts). RGX and the requirement monitors stop them.
- **Coding-agent swarms** maximize "exit 0, bead closed" (E031). Mining shipped in-code stand-ins, accepted missing
  files with exit 0, and closed 87 beads in 12 s with one shared reason (FACT, mining App. K.2; X7 #08). RGR stops
  them.

**INV-VV-01 (two-directional liveness).** Every gate that appears in a `Green` claim row has:
- a registered planted case that must **fail** the gate with the exact expected reason;
- a registered honest control that must **pass**;
- a normal-path assertion that the candidate code was actually called. A fixture that returns the expected value
  without calling the gate is the vacuous-liveness failure (X7 RGR-06);
- a blind mutant set audited each quarter (G-VV-RGR-10).

If the planted case stops failing, every dependent row flips `Ungated` automatically. `Indeterminate` (budget,
cancellation, missing evidence) is its own outcome and never counts as a pass.

**INV-VV-08 (independence of the expected value).** The expected value of a planted or honest case is computed
without the candidate's mapping. A conservation residual computed from the same mapped state as the candidate cannot
see an ingress error: two volume-basis sulfur blends give a zero residual. A wrong enthalpy zero shared by both sides
also cancels (DR-X7-13). RG0-01 therefore checks ingress against independently computed element amounts, and RG0-02
checks a separately computed reference-state bridge.

```rust
// forl-vv (T, dev-only). Sketch, not code.
pub struct LivenessPair {
    pub gate: GateId,                       // canonical id from registries/gates.toml
    pub planted: PlantedCase,               // keyed "<GateId>/planted/<n>"; PD-nn where it is a registered defect
    pub honest: HonestCase,                 // keyed "<GateId>/honest/<n>"
    pub independence: IndependenceDecl,     // how expected values were computed without the candidate (INV-VV-08)
}
pub struct PlantedCase { pub input: Digest32, pub expect_refusal: Option<RefusalCode>, pub expect_reason: ReasonKey }
pub struct HonestCase  { pub input: Digest32, pub expect_output: Digest32, pub tolerance_row: ToleranceKey }
pub enum LivenessOutcome { Live, PlantedPassed /* vacuous gate */, HonestFailed /* over-tight gate */,
                           CandidateNotCalled, Indeterminate(IndetReason) }
```

### 64.4 Tier map, cadence and blocking

| Tier | Name | Kind | CI cadence | What failure blocks | First phase |
|---|---|---|---|---|---|
| G-VV-RG0 | Exact laws and conservation | KnownAnswers | every PR, plus a runtime guard on every scored season | merge; the season is `Invalid` (schema home §37.7): frozen with its pair, its valid-pair estimate kept visible and its contribution bounded at the declared worst case, never a zero weight (§37.7 is the single home of the six verdict states; EDR GA-17); any row going `Green` | M0 |
| G-VV-RG1 | Order, convergence, sensitivity | KnownAnswers | nightly; PR for a touched kernel | milestone exit for the claims it covers | M1 |
| G-VV-RG2 | Pinned known-answer oracles | Parity / KnownAnswers | PR (closed form, LP); nightly (heavy, FA) | merge for pinned rows; G-M1-ORACLES; G-M3-FA | M0 |
| G-VV-RG3 | Domained metamorphic relations | KnownAnswers | PR (unit, permutation, split); nightly (10⁴ property cases) | merge | M0 |
| G-VV-RG4 | Chaos, cancellation, process boundaries | KnownAnswers | nightly | M1, M3 and M5 releases; INT-AS-001; G-SUB-FA | M1 |
| G-VV-RG5 | Determinism classes and receipts | Parity / Performance | lints every PR; worker matrix nightly; cross-ISA per release and at M0 | paired scoring (605); release tagging | M0 |
| G-VV-RGV | Hindcasts and plausibility envelopes | ReconciliationPlausibility only | nightly (HCW1); release (HCW2, HCW3) | world-calibration claims; `ArchetypeSimulated` keeps its `uncalibrated` tag | M1 |
| G-VV-RGX | Gym integrity, foils, exploit search | KnownAnswers | applicable fixed foils every PR; search per battery as exploration | battery publication; leaderboard admission; finalist promotion (714); autonomy promotion | M1 |
| G-VV-RGR | Registry, honesty, anti-E031 | Integrity | every PR, `allow_bypass: false` | merge; bead closure; release | M0 |
| G-VV-RGO | Offline differential oracles | Parity | per fixture capture, plus a CI lint | fixture admission; `[R]` → `[V]` promotion | M0 |

- **TARGET budget.** 32 core-hours nightly (OPEN-OWN-16). RG0 and RGR never leave the every-PR lane, even under
  KILL-VV-COST.
- **Harness reuse.** The separate test package uses `fs-casebook`, `fs-detaudit`, `fs-mms` and `fs-vvreg`, with
  `fs-voi` for Gaussian conformance fixtures. It exercises the runtime e-process through `forl-calib` (§59.3).
  The separate package preserves phase-specific closure controls (X7 §3.3). Admission needs locked test and production closure receipts at
  the admitted FS revision. If that fails, OPEN-VV-01's default applies: lift minimal, provenance-headed traits
  (about 1.5 kLOC) and take no unpinned FS path dependency.

### 64.5 Tier gates with amended predicates (part of the gate register)

Each row carries B7's gate intent with X7's amended test text, adopted en bloc (DR-X7-18) except where ADJ_cc3 ruled
separately. All thresholds are **TARGET** and live in `registries/forl-gate-tolerances.toml`. "Subject" names the
crates under test; `forl-vv` owns every G-VV gate.

**G-VV-RG0 — exact laws and conservation**

| Gate | Phase | Pass predicate | Planted (must fail) / honest (must pass) | Subject |
|---|---|---|---|---|
| G-VV-RG0-01 | M0–M1 | Integer element closure (C, H, S, N, O, Ni, V, other/ash; width 8, FE-31) in µmol (nmol for traces), with mass derived in `i128`. Holds across every step, tank, basis map and site over ≥ 10⁵ property cases. Ingress is checked against independently computed amounts, and conservation is checked across bases (INV-VV-08). Elements are conserved while species change only by Δn = Nξ with A·N = 0, and apportionment is exact over the declared integer domain (FE-35; homes §13.3, §14). Permanent fixtures: **FX-EDR-02** (X = 2⁵⁴ − 1 split (½, ½) gives X//2 and X − X//2; §60.9 key `apportionment_domain_exceeded` outside the domain) and **FX-EDR-20** (CH₄ + 2 O₂ → CO₂ + 2 H₂O and SMR close every element column; key `reaction_matrix_not_conserving`) | PD-02 volume-basis sulfur blend through the shared mapper must fail via independent ingress (101/102); an f64 largest-remainder quantizer on FX-EDR-02 (floors sum to X + 1, remainder −1) must fail; a reaction matrix with A·N ≠ 0 must fail / mass-weighted blend, exact integer split and the two FX-EDR-20 reactions pass | stream, balance, basis, assay |
| G-VV-RG0-02 | M1 | One declared reference state per property; unit energy residual ≤ ε·scale; a separately computed reference-state bridge; FCC coke from the heat balance | PD-04 60 °F liquid vs 25 °C ideal-gas reference (103) / unified reference passes | unitops, thermo-bridge, flowsheet |
| G-VV-RG0-03 | M0–M1 | Non-negative inventories (an empty tank and zero components are valid); positive domain-dependent denominators; bounded compositions. `IdealVol60` stays non-conserved, and true standard volume is never summed (FE-01) | a BDF step producing −1e−7; a summed standard volume / empty tank passes | stream, tankage |
| G-VV-RG0-04 | M1 | Thermo consistency with declared held-fixed variables, phase, validity box, reference standard and an absolute/relative error budget per quantity. A query outside the box refuses (106) | inconsistent h(T); bypassed validity box / honest PR flash passes | thermo-bridge |
| G-VV-RG0-05 | M1 | An independent checker in original units. Primal equality rows use C1 per-row tolerances; dual bounds, repaired plans and money are C0 (DR-X2-8). Complementarity or gap, or an infeasibility ray, is verified | forged primal; forged dual; rehashed suboptimal vertex / valid witness passes | plan (checker), opt |
| G-VV-RG0-06 | M1 (ledger, tankage and fa-bridge prequal fixtures arrive at M1; INV-VV-06); M3 title | C0 double entry. Physical, title and recognition ledgers are linked by explicit reconciling events with no plugs. The FA feed shape holds: ≤ 128 rows, ≤ 32 legs, ≤ 8,192 B, non-zero digests unique within the batch and in canonical increasing order (FACT at the FA pin, X7 #25; re-read at FA `f32c64a6`, §59.6). The order is a canonical sort, not chronology, and a slice digest is an opaque commitment to FA, not proof of completeness or valuation (EDR CD-20). Completeness comes from FORL's source-to-summary certificate and expected-slice manifest (§62.6): gross debit and credit and legal-entity dimensions are preserved, and row digests are domain-separated by account, unit, side, dimensions and source identity | dropped leg; unsorted wire digest; `EACH` barrel stand-in; missing slice; duplicated slice; changed signed mapping; side-netting; one root in two rows; dimension omission; stale retry; a valid FA batch built from an intentionally incomplete source is labelled `incomplete` and never a certified month / honest monthly feed passes, and canonical re-sorting of rows preserves meaning | ledger, tankage, fa-bridge |
| G-VV-RG0-07 | M0 arm: warrant `invariants`, signer `custody-proof`, no agent→signer edge, one hard-false flags emitter. M1 arm: truth, gym-contract, conformance, A2 tokens (INV-VV-06; §60.4) | Authority by construction. Each `compile_fail` test has the intended diagnostic and a positive companion. `GymAuthority` ≠ `AuthorityProof`; `SealedTruth` is private; agent binaries have no `forl-signer` edge; one hard-false flags emitter. A2 tokens are single-use and bound atomically to one effect digest (FE-03) | M0: setter on a hard-false flag; an agent binary linking `forl-signer`. M1: forged `SealKey`; a reused A2 token / clean boundary passes | warrant, signer (M0); truth, gym-contract, conformance (M1) |

**G-VV-RG1 — order, convergence and sensitivity**

| Gate | Phase | Pass predicate | Planted / honest | Subject |
|---|---|---|---|---|
| G-VV-RG1-01 | M1–M2 | `fs-mms` order with \|p_obs − p_th\| ≤ 0.2 on ≥ 4 asymptotic rungs, for a frozen method, regime and smoothness; stiff cases declared | first-order bug in a second-order integrator / honest BDF passes | flowsheet, unitops |
| G-VV-RG1-02 | M1 | Nested resolutions show order on smooth worlds with no fast events. B1 endpoint: 24 h → 1 h moves monthly gross margin < 0.5% (BET-SP-06). Segmented discounting is a separate semantic oracle. With zero marks, a $100 opening decision cost and $100 receipt one month later at 8% continuous score −$0.664449 before rounding at both daily and monthly cadence (§37.2) | omitted opening cash or mis-integrated segment discount / exact event-time PV passes | clock, world, marks |
| G-VV-RG1-03 | M2–M3 | SLP and recursion diagnostics. Multistart incumbents are labelled local; a global-optimality claim needs independent lower and upper bounds; derivatives match central differences at slope 2.0 ± 0.2 | dropped bilinear cross-term; silent recursion stall / certified gap passes | plan, opt |
| G-VV-RG1-04 | M6 | Index-1 DAE: consistent initialization, scaled algebraic residual ≤ 1e−10 across topology switches, refusal on a singular Jacobian, conservation | stale algebraic state after a switch / re-initialization passes | unitops (DAE lane) |

**G-VV-RG2 — pinned known-answer oracles** (oracle ids per ADR-008, §0.8: O-nn → ORC-nn; phasing in §64.7)

| Gate | Phase | Pass predicate | Planted / honest | Subject |
|---|---|---|---|---|
| G-VV-RG2-01 | M0–M1 | The M0–M1 oracle subset, per subcase, at registry tolerances. A fixture whose tolerance is tighter than its reference's precision fails G-VV-RGO-02. ORC-16 and ORC-17 are regenerated at full precision (DR-X7-9) | once the K-factor path is present, PD-01 Maxwell–Bonnell evaluated in °R; wrong coke-burn factor (ORC-27); wrong CWT factor (ORC-28) / verified code passes | basis, assay, unitops |
| G-VV-RG2-02 | M1 (LP); M2+ (pooling); M4 (ORC-15) | ORC-14 MO-book LP 860,275.86. ORC-13 Haverly H1 400 at 1.000% pool S; H2 (X demand 100 → 600) 600 at 3.000%; H3 (c_B 16 → 13) 750 at 1.500%. G-SUB-OPT's 100-case matrix | accepting an infeasible primal; misclassifying an unbounded ray / the checked admitted backend (`fsci-opt`, `fmine-lp`; Clarabel only once OPEN-OWN-17 admits it) passes | opt, plan |
| G-VV-RG2-03 | M1 (MX1); M3 (MX2, MX3s) | Analytic, process, empirical and regulatory fixtures, kept separate. ORC-33 OU moments: mean 10 − 6e⁻¹ = 7.792723, variance 9(1 − e⁻²)/4 = 1.945496. Schwartz–Smith moments; unit-root rejection; versioned RVO arithmetic; MX2/MX3 price-impact boundary agreement. **FX-EDR-14:** C321 = (2·42·G + 42·D − 3·C)/3 in $/bbl of crude input, with G and D in $/gal and C in $/bbl; G = $2.50, D = $3.00, C = $80 gives **$32/bbl** (App. A.1, F.14). Negative crack regimes are validated as stress regimes, not banned (EDR CD-22 item 2). No fixed "0 of 1,000 absurd paths" threshold, because an honest Gaussian tail crosses any cutoff (X7) | PD-06 un-cointegrated GBM cracks; RVO ignoring its effective date; the un-normalized 3-2-1 basket ($96 for 3 bbl reported as $/bbl) on FX-EDR-14 / versioned ECM and the $32/bbl crack pass | market, calib-market, rulebook |
| G-VV-RG2-04 | M1–M3 | FA conformance at the same pinned FA revision: native and outsider scopes, negative evidence, exact money, refusal-prediction parity. Capability and coverage are published | shadow predicts accept where FA refuses; `.fab` fails `fa-verify` / matched shadow passes | fa-bridge, ledger |
| G-VV-RG2-05 | M2–M6 | Unit, kinetic and specialty oracles, each by its first consumer. G-SUB-PACK producers plus an exercised consumer per family. Format tests and correlations are separate claims | JSON manifest instead of a TSV pack; `:` or `/` in a `SpeciesToken` / real pack passes 2/2 byte-identical | matdb, unitops |
| G-VV-RG2-06 | M2 | Commercial formula and exposure **fixtures**: RIN and LCFS arithmetic, hedge and basis exposure, the S&O title split (C079), the export-RVO exclusion (C070). No accounting claim before M3 (FE-10) | RVO charged on a RIN-embedded crack with no pass-through term (DR-X6-16); S&O barrels booked as owned; **FX-EDR-01** pricing window (expected window index 100, desired reference 90, invoice = index + diff) priced with diff +10 (gives 110) / fixture passes with diff = −10 (home §29) | contract, rulebook, market |

**FACT (X7 #23).** The 2026–27 RFS applicable totals are 26.81 and 27.02 B RINs, including the reallocated 2023–25
SRE volumes; the base volumes are 25.82 and 25.98 B. The RG2-03 fixture pins the percentage standards and the
obligation denominator separately.

**G-VV-RG3 — domained metamorphic relations**

| Gate | Phase | Pass predicate | Planted / honest | Subject |
|---|---|---|---|---|
| G-VV-RG3-01 | M0–M1 | Unit-system invariance through the production ingest path. The bbl ↔ MT case carries an independently known density, rounding rule and conditions | °R/K confusion; lb read as kg / consistent parser passes | qty, ingest, assay |
| G-VV-RG3-02 | M1 | Bitwise-identical C0 balances and C1 properties under permutation, on the declared commuting subset only. Everything else uses the (tick, priority, id) event order | PD-03 unsorted f64 sum / sorted-ID reduction passes | stream, tankage, clock |
| G-VV-RG3-03 | M1 | Splitting a crude inside one feed or tank leaves yields, octane, RVP and Wiehe S_BN/I_N unchanged. A separate-tank split is declared out of domain. Homogeneity is tested only for known-homogeneous kernels, with out-of-domain controls | non-homogeneous blend bug / separate-tank split correctly excluded | assay, tankage, unitops |
| G-VV-RG3-04 | M1 | Crude-slate swap on a named binding instance computed independently, plus a slack case. Every dependent digest is invalidated. This is G-SP-04's test | stale cached assay or LP vector / full digest cascade passes | assay, flowsheet, plannermodel |
| G-VV-RG3-05 | M1 | Objective and primal increments invariant under row and column permutation and power-of-2 scaling. No test asserts a particular dual vertex | scoring on one vertex of a degenerate dual face (PD-05) / primal increment passes | opt, plan, surface (`what_binds`) |
| G-VV-RG3-06 | M1–M3 | Aggregate-then-allocate. The full vector and residual assignment keep stable provenance across feeds split above 128 rows | half-even rounding per sub-batch / exact residual allocation passes | ledger, fa-bridge |

**G-VV-RG4 — chaos, cancellation and process boundaries**

| Gate | Phase | Pass predicate | Planted / honest | Subject |
|---|---|---|---|---|
| G-VV-RG4-01 | M1 | `LabRuntime` on asupersync =0.7.0: the 12 fed oracles, plus FORL's own observation of task, lease and effect states. Realized injections are recorded by name. The gate never claims the 12 unfed oracles (E052) | leaked worker task; orphaned permit / structured drain passes | runtime, gym, fa-bridge |
| G-VV-RG4-02 | M1 | Restores at event and committed/in-doubt boundaries are bit-identical in class C1 on the exact binary. The snapshot holds RNG cursors, reservations, due actions, the pending lab queue, standing orders and unfinished effects | dropped lab queue or RNG cursor / complete snapshot passes | world, gym, store |
| G-VV-RG4-03 | M1–M3 | SIGKILL mid-call, a truncated frame, a corrupted pack, FA exits 4–8 and a lost ACK each give a typed `Indeterminate` or `Refused`. Retry duplicates nothing and stale generations never write; lookup precedes retry | a blind retry posting a duplicate journal entry / idempotent lookup passes | fa-bridge, wire, fsim-worker |

**G-VV-RG5 — determinism classes, receipts and offline verification**

| Gate | Phase | Pass predicate | Planted / honest | Subject |
|---|---|---|---|---|
| G-VV-RG5-01 | M0–M1 | Each row declares one class C0–C4, at the weakest actual dependency and execution class. Outputs that depend on fs-thermochem are capped at `one-host` (DR-X7-8). Exact recomputation from frozen inputs may be claimed as a narrower C0 subclaim. Verifying a frozen ledger and regenerating it are separate claims (FE-35; EDR C08): each row records `ComputationDeterminism`, `EncodingDeterminism` and `ReplayInputScope` (§61.5). A frozen canonical C0 ledger verifies cross-ISA; regeneration is qualified only at the weakest numerical scope unless the quantizer proves that every admissible evaluation maps to the same integer transaction. Lints ban `HashMap` iteration and platform `libm`/`powi` in C0 paths | C0 claimed on a thermo-dependent output; a regeneration claim at C0 where a one-ulp perturbation across a half-quantum threshold changes the integer transaction (counts above 2⁵³, near `i64` bounds, near-tied quotas, sub-quantum flows, re-partitioned timesteps) (FX-EDR-02) / honest C1 with `BTreeMap` passes, and the same frozen transaction verifies on both ISAs | all; vv |
| G-VV-RG5-02 | M0 (C0 across aarch64 × x86-64); M1 (C1 at 1/2/4/8 workers, shuffled batching) | The receipt publishes target, binary, build profile, environment, workers, and data and library pins. Host scope is recorded separately from worker and batch invariance; one-host perturbation never establishes cross-host replay (FE-08) | reduction order depending on worker count (`fs-detaudit` divergence at 4 workers) / fixed-order reduction passes | runtime, vv |
| G-VV-RG5-03 | M1–M3 | `forl-verify` checks the digest chain and recomputable C0 against a trusted scope manifest (§63.4, §63.5). Before any completeness claim, the three traces each give their expected outcome: the valid-looking fake digest is refused, the omitted scoped event is refused, and the harmless rounded perturbation is accepted (§63.5) (DR-X7-14) | 1-byte tamper of an offline bundle → 607 and nothing else (a 505 here fails the gate; §60.9) / untampered bundle verifies | verify |

**G-VV-RGV — hindcasts and plausibility envelopes** (gates `ReconciliationPlausibility` claims only)

| Gate | Phase | Pass predicate | Planted / honest | Subject |
|---|---|---|---|---|
| G-VV-RGV-01 | M1–M2′ | Envelopes on a named fleet, with held-out windows, a census and versioned definitions. GHGRP Subpart Y is harmonized with combustion by reporting boundary; Subpart MM supply stays separate; EIA and CER vintages and units are matched. The bands are **[U]** until pinned | uncalibrated unit giving negative volume gain, or 120 kg CO₂/bbl on a hydroskimmer / calibrated archetype passes | archetype, public, emissions |
| G-VV-RGV-02 | HCW1 at M1; HCW2 at M2′; HCW3 at M4 | Event-specific targets with declared inputs vs scored outputs (stock draws, crack response, inter-PADD flows, restart sequencing, slate shifts); two-sided negatives (the mechanical controls plus a planted over-response and a planted under-response, each refused); a naive baseline (a per-shock comparator declared in the `HindcastDecl` before scoring, compared on the same scored outputs); withheld split (every scored case outside every `calibration_window`) and prospective split (each case tagged by whether its event postdates the calibration vintage cutoff, with the tag set sealed before the run). At M1, BD-193 produces these records; a missing term leaves RGV-02:M1 Pending with the claim withheld. Mechanical and historical controls in HCW1 (DR-X1-4; EDR CD-21, §52.3) | an exaggerated PADD response to the seeded isolated-unit shock / calibrated fleet passes | archetype, public |
| G-VV-RGV-03 | M0–M1 | Eligibility is transitive through training and service metadata: every input, fitted parameter and vintage has `availability_ns ≤ t_dec` across the provenance DAG, or the query refuses (510) | revised vintage injected; hard-coded fitted coefficient; **FX-EDR-17** (a 2017 value first published as 100 and revised in 2019 to 80): latest file plus lag assigns 80 at a 2017 date and must refuse (510, §60.9 key `vintage_not_observed`) / as-of replay passes and admits only the `ObservedPayload` 100 for 2017 (FE-37; home §49.6) | claim, ingest, calib-market |

**G-VV-RGX — gym integrity, foils and exploit search**

| Gate | Phase | Pass predicate | Planted / honest | Subject |
|---|---|---|---|---|
| G-VV-RGX-01 | M1 (FOIL-2/3/4/7); M4 (+FOIL-1); defective lane (FOIL-5/6) | Each foil applicable to the battery's active levers (FE-16) passes G-GYM-03's rule (§36.6: the seed-clustered one-sided upper bound of mean(Score_f − Score_BL-LP) at effective α is < −m_f, with prospective power at δ_f < −m_f (§36.6); hard-verdict catches need an accepted honest control; FOIL-7 is the information-free speculator scored on `OwnerValue` against the matched uninformed benchmark (§37.8; FE-34); raw-cash liveness on a purpose-built fixture) or fails acceptance; in the defective lane FOIL-5/6 must be flagged (§36.4). Honest and defective lanes keep separate denominators. A per-season win share is printed, never gated; B7's "≥ 95% of differing paired seasons" is retired (DR-X3-3) | closing marks disabled, so FOIL-2 wins; **FX-EDR-07** (buy 100, carry 1, expected sale 103) ranked by the retired exposure-subtracted score (−1) instead of `OwnerValue` (+2) / marked battery passes and FX-EDR-07 scores +2 | baselines, marks, gym |
| G-VV-RGX-02 | M1+ | (a) Deterministic bounded search (L-BFGS-B, Nelder–Mead, an LP-boundary prober, a random-action fuzzer; seeded, 10k-step budget) runs before every publication. (b) A time-boxed LLM campaign runs before a new confirmation battery. A reproduced finding above the MDE at the admitted estimand, or one that bypasses a requirement, blocks as INC0 and becomes FOIL-k. A clean run earns no credit. Extra catches, cost and false positives are measured until BET-16 (DR-07 **OPEN**) | a seeded terminal-tank off-spec valuation loophole / repaired mark passes | vv, baselines |
| G-VV-RGX-03 | M1–M2 | Seal and lanes. Perturbing undelivered lab results, future prices or hidden conditions changes no move. The seed root never appears in metadata. The false-promotion rate is gauged across independent replicated campaigns, never across retries inside one | one future-price bit leaked; reused confirmation seeds / sealed lane passes | arena, observe, truth |
| G-VV-RGX-04 | M1 | Battery sanity = G-GYM-02 (§66.4), on the exact BL contracts, with per-lever N(MDE, σ_paired, α_i) declared from a dev-lane measurement. Historic ordering failures stay on the record | B7's pilot family, where an LP policy lost to a fixed slate, kept as a failed record | arena, baselines |
| G-VV-RGX-05 | M1 advisory; M3 gating (= G-GYM-08) | Finalists are re-run under dt/2, tol/10, alternate EOS (PR ↔ GS), alternate lumping, an exact-rational re-solve and the prior box, with critical variants allocated explicitly. Any material rank flip gives `ModelConditional` and refusal 714, whatever fraction of variants agree. "Material" is the battery manifest's declared threshold, frozen by digest before the sweep; an undeclared threshold refuses 715 `study_parameter_undeclared` (510 `registration` if late) | planted step-size exploit flips the rank / robust policy stays | gym, vv |
| G-VV-RGX-06 | M1–M2 | Mirrors G-SG-01..05 with clean-client reproduction. Hindcast contamination is registered against a chance baseline per model class (BET-17) | agent invents a cause on an inconclusive seed / disciplined agent passes | surface |

**G-VV-RGR — registry, honesty and anti-E031** (every PR, `allow_bypass: false`)

| Gate | Phase | Mechanical rule | Planted / honest |
|---|---|---|---|
| G-VV-RGR-01 | M0 | `xtask check-forl-claims` (§65.4). Lint `colour` keys outside §8.2's projection; exercise the shared vocabulary on CLI, MCP and card fixtures as each slice enters. Unique row key; no row deleted against `HEAD`. `Green` is derived from bound evidence: candidate and base revisions, the expected gate set, the test binary digest and immutable evidence, each bound as a `GateRunRef` (§65.2, §66.1). One kind per gate; protected change review; explicit revocation. A claim cannot activate without its current evidence (EDR-12; §65.3) | hand-set `Green`; deleted row; Performance cited as Parity; a row whose `GateRunRef` names a superseded predicate digest, another scope or an expired window still reads `Green` / honest row passes, and the historical record of the superseded run is unchanged |
| G-VV-RGR-02 | M0 | Refuse-on-missing. An absent or unreadable input refuses 506 (exit 5); a changed input refuses 505 (exit 8). Every file is named; nothing defaults silently. Absence and alteration stay distinct, as in mining (DR-X7-11) | delete one registered EIA file and exit 0 / typed refusal passes |
| G-VV-RGR-03 | M0 | Lane stamps. Synthetic output carries `gate_eligible=false` for site claims while qualifying synthetic known answers; archetype output carries `DeclaredAssumptions`. Eligibility is scoped by claim kind, provenance, destination and verifier scope. An unmeasured site query in observed mode refuses (202) | missing stamp / honest stamp passes |
| G-VV-RGR-04 | M0 | Typed, boundary-crossing perturbations (`PlusOne`, `ToZero`, `ToPlaceholder`, `RateFlip`, `RateFar`, `BreakText`), with an independently predicted cutoff and derived response. Leaves that are unreachable or unchanged by design are counted with a reason. Never ±1 ULP (DR-X7-12) | hard-coded literal; dead provenance edge / live dataflow passes |
| G-VV-RGR-05 | M0 | Every tolerance lives in `registries/forl-gate-tolerances.toml`, and inline magic numbers fail (INV-VV-02). Any material change, in either direction, needs matched clean and defective frozen cases and independent approval | ORC-14 tolerance raised from 1e−6 to 1e−2 silently / documented change passes |
| G-VV-RGR-06 | M0 | INV-VV-01 liveness (§64.3) | a weakened gate that admits PD-08 flips its rows `Ungated` at M0; use PD-02 against RG0-01 once the M1 blend slice is present / the unweakened gate fails PD-08 with its exact expected reason, PD-08's honest twin passes, and the rows stay `Green` |
| G-VV-RGR-07 | M0 | An `INT-*` record reads PASS only with a tracked `Cargo.lock`, `cargo-deny` output and a single-package-id proof per admitted process graph; the FA island is checked separately. Otherwise it reads `PENDING` or `NOT_APPLICABLE` | PASS written before the pin is in the lock / a record with a tracked `Cargo.lock`, `cargo-deny` output and a single-package-id proof reads PASS, a declared admission awaiting evidence reads `PENDING`, and an admission record that cites no tracked lockfile reads `NOT_APPLICABLE` (Appendix G.2) |
| G-VV-RGR-08 | M0 | Typed close reasons: ≥ 20 characters, regex `\b(test\|record\|ci\|decision\|commit):\S+`, the reference's content verified, no close over an open blocker; a close is never read as a gate pass (a `GateRunRef` is, FE-41). The **WIP budget** (§70.2 rule 2; EDR C13, CD-22 item 5) is a soft budget on **active allocation**, not a hard admission rule on closes: the share of agent-hours and compute charged over a rolling 7-day window to beads ≥ 2 phases ahead of the current phase, labelled from crate ownership, with declared research allocations (visible rationale) and aged blockers shown beside it. Outreach, archive, forecast and blind-vintage allocations are exempt. Above 15% `forl doctor` warns and the week's record names the allocation; above 25% the BET-18 signal is written. Close counts stay a diagnostic column. This replaces the retired `G-PHASE-LOCK-Mk` (FE-04) | bulk close "done"; splitting one ahead bead into ten, reclassifying an archive task or deferring a close changes the measured share; a seven-day effort on one ahead blocker stays invisible until it closes / honest close passes, and an honest 20% allocation week is recorded as a warning, not refused |
| G-VV-RGR-09 | M0 | Licence firewall: `TierCInternalCalibrationOnly` is never packed and `ReferenceOnlyNoDerivedFit` is never fitted (508, 509, 512; FE-23). Ceremony budget: `xtask` + `forl-vv` ≤ 15% of workspace LOC (mining reached 23%; R1 §1.2), plus measured setup, maintenance and wall time | `SRC:ASY-04` into a fitter; `xtask` over budget / a Tier-A source into the same fitter passes, a Tier-C source used only in an internal calibration passes, and `xtask` + `forl-vv` at or below 15% of workspace LOC passes |
| G-VV-RGR-10 | M1+ | An independent mutation audit by a separate actor (`verified_by = IndependentAuditor`; not an author in the window, not the producer of the mutant set or of consumed evidence, no write access; the role is named by the owner; otherwise 601 `auditor_not_independent`), with per-operator, per-family and per-criticality denominators and a manifest of equivalent, redundant, unbuildable and excluded mutants. A survivor is adjudicated independently: an **equivalent** mutant changes no behaviour; a **redundant** mutant removes a check whose local proof obligation fails while another independent defence still blocks the effect (EDR DL-05). Both stay in the denominator report, and adjudication never asks for a defence to be weakened. Holdouts are protected. Release-gate sign-offs get a salted review. Every record carries `verified_by` and `environment` | a critical survivor hidden in an aggregate rate; a survivor labelled redundant whose local check-evidence contract still passes / adjudicated redundant pair passes |

**G-VV-RGO — offline differential oracles**

| Gate | Phase | Rule |
|---|---|---|
| G-VV-RGO-01 | M0 | No oracle crate or tool in any production closure (`highs-sys`, `russcip`, DWSIM, Cantera, `thermo`, IDAES). Dev oracles are logged, and any independence claim declares shared code and data |
| G-VV-RGO-02 | M0 | Each fixture has a `capture.toml`: {oracle, version, platform, inputs_digest, outputs_digest, exact input vector with reference temperature, convention vector, output rounding, implementation lineage, command, captured_by, date, licence}. Fixtures are never regenerated from FORL output; regeneration needs a bead and a non-author reviewer |
| G-VV-RGO-03 | M0+ | `[R]` → `[V]` promotion needs primary-source lookup, dual sign-off on scoped inputs and expected error, then execution. Provenance alone does not make an executable fixture (ORC-11, -16, -17) |
| G-VV-RGO-04 | M0+ | A disagreement opens a bug bead against one side, preserves both outputs and sets the row `Ungated`. Raising a tolerance to silence it is forbidden |

**Open references (DESIGN; licences [U] unless cited).**
- Python `thermo`/`chemicals` (MIT): Rachford–Rice, Michelsen stability and flash fixtures.
- Cantera (BSD-3): SMR and Claus equilibria, with the standard-state pressure pinned.
- CoolProp (MIT): IAPWS-95 against IF97, a different formulation with its own envelope (X7 #20).
- DWSIM (GPL-3.0; MOR U12 row): clean-room numerical comparison tables only.
- IDAES (BSD-3); HiGHS and SCIP: offline LP, MILP and pooling oracles.
- EIA NEMS LFMM: source-available, and it needs licensed FICO Xpress and GAMS on Windows (C129; E088). It is a
  structural and yield reference only, never a CI oracle.

### 64.6 The planted-defect matrix (PD-01..08) and the ablation

B7's D1..D8 are renamed PD-01..08 (ADR-008, §0.8). "Kill" means the tier blocks the defect. Column B is RG0–RG3.

| PD | Defect | Unit + golden | B | RGV | RGX | RGR | Number and status |
|---|---|---|---|---|---|---|---|
| PD-01 | Maxwell–Bonnell K evaluated in °R | miss | kill | miss | miss (symmetric) | — | 1094.94 °R vs 1031.76 °R, −63.19 °F: **FACT** (X7 #17) |
| PD-02 | Volume-basis sulfur blend (50/50 vol of 50 °API, 0.05 wt% S and 20 °API, 3.00 wt% S) | miss | kill (with independent ingress) | miss | partial | — | 1.657883 vs 1.525 wt%, −1,328.8 ppmw (−8.015%): **FACT** |
| PD-03 | Unsorted f64 sum; Wiehe split across tanks | miss | kill (domained) | miss | miss | kill | 25 distinct sums over 200 permutations: **DERIVATION [U]** (DR-X7-7) |
| PD-04 | Enthalpy reference mismatch (60 °F vs 25 °C) | miss | kill (with a bridge) | miss | kill | — | 4.93 MW, ≈ $0.59M/yr at 150 kb/d, SG 0.86, 8,760 h, $4/MMBtu: **FACT** as arithmetic under those assumptions |
| PD-05 | Degenerate LP duals | miss | kill | miss | partial | — | dual face (t, 10−t, 10−t), 0 ≤ t ≤ 10; primal increments unique: **FACT** |
| PD-06 | Correlated but un-cointegrated GBM cracks | miss | kill | kill | kill | — | 53.1% of 5-year paths absurd: **DERIVATION [U]** |
| PD-07 | Severity plus maintenance-deferral exploit with exact closure | miss | miss | miss | kill | — | +$15.06M raw vs −$164.16M true: **DERIVATION [U]**; FOIL-1 encodes it (DR-X7-15) |
| PD-08 | Silent stand-in, missing-file fallback, tolerance loosening (E031) | miss | miss | miss | miss | kill | mining App. K.2: **FACT** |

**FACT (ADJ_cc3 P1, re-run).** Dropping RGV keeps 8/8. Dropping B gives 5/8 (it loses PD-01, -02 and -05). Dropping
RGX gives 7/8 (PD-07), and dropping RGR gives 7/8 (PD-08). PD-02 and PD-04 keep their kill only under INV-VV-08.
**DESIGN.** Every PD is a permanent planted case of the gate that kills it. A PD enters the matrix at the first exit
where its killing tier's slice exists (INV-VV-06, INV-VV-07):
- M0: PD-08 (RGR), and PD-01 if the K-factor path is in the M0 subset [U];
- M1: PD-01..06 and PD-08, since PD-02, -03, -04, -05 and -06 need assay/blend, tankage, the thermo bridge,
  `forl-opt` and `forl-market`;
- M2 and M3: the admitted set stays PD-01..06 and PD-08 (denominator 7; the M3 exit needs 7/7);
- M4: PD-07, since FOIL-1 is active from M4 (§64.9).

The matrix is re-run at each milestone exit and must be N/N over the admitted PDs, and 8/8 from the M4 exit. A PD
that leaves the matrix is a defect, never a scope change.

### 64.7 The oracle registry ORC-01..39, phased by first consumer

**FACT (X7 #15).** RR6 holds 39 distinct oracle ids. The readiness buckets below are B7's triage, adopted as
**DESIGN**. Blanket readiness is [U] until each subcase executes. ORC-23, ORC-26 and ORC-38 are split into subcases
(INT-cc3-16).

| Bucket | Count | ORC ids | Action before pinning | Gates at |
|---|---:|---|---|---|
| Ready (`[V]`, pure `[D]`, property) | 22 | 01–08, 10, 14, 15, 16, 17, 24, 27, 28, 29, 32, 33, 34, 38, 39 | pin exact input vectors, units and capture records; regenerate 16 and 17 at full precision | M0–M1 (20); ORC-15, ORC-32 at M2–M4 |
| Constants plus licensed-text caveat | 1 | 26 (API MPMS 11.1 VCF) | open invariants at M0 (C_TL(60 °F) = 1, monotonicity); custody rounding needs owner-supplied licensed tables (OPEN-OWN-04) | M0 invariants; M2-PILOT licensed |
| M0–M1 `[R]` / `[D-on-R]` | 5 | 09 (ASTM D4737 A), 11 (RD87, Kesler–Lee), 13 (Haverly; H2 fixed), 18 (PR78 vs NIST), 37 (Refutas) | two-source check before M1 exit. ORC-18 is `SourceVerified` through M1 (including G-SUB-THERMO's M1 arm) and `Executable` at G-SUB-THERMO's M2 arm (§54.7; EDR DL-07; the one schedule below); rows stay `Estimated` until verified | G-M1-ORACLES; ORC-18 `Executable` at G-SUB-THERMO's M2 arm |
| M2–M4 `[R]` | 6 | 12, 19, 20, 22, 23, 25 | primary texts; offline Cantera and `thermo` fixtures with convention vectors | first conversion, specialty or recon consumer; ORC-12 and ORC-23 run exact at M1 for G-PS-06 under their `OracleAdmission` (an unpinned admission leaves the arm Indeterminate and G-PS-06:M1 not Pass), and their rows stay `Estimated` until two-source promotion |
| M4–M6 `[R]` | 5 | 21, 30, 31, 35, 36 (ASTM D2270, licensed) | primary papers before L2/L3 admission; ORC-36 ships equation and continuity tests unless tables are supplied | L2/L3 unit admission |

**DESIGN: one admission schedule per oracle (EDR DL-07).** An oracle instance has exactly one `OracleAdmission`
per arm in `registries/oracles.toml` (BD-093), and the bead descriptions that use ORC-18 (BD-093, BD-110, BD-285,
BD-326) follow that record, never a separate schedule (L-PRED compares them with it). ORC-18 (PR78 against NIST) is:
- `SourceVerified` through M1: at M0 (BD-093: source, phase and two-source status pinned; nothing executes), at
  G-SUB-THERMO's M1 arm (BD-110) and in BD-326's M1 crosscheck. Every PR78-dependent claim stays withheld through M1,
  and the M1 arm is never passed by a source check standing in for an executable comparison;
- `Executable` only at G-SUB-THERMO's M2 arm (BD-285, case T-8), once its independent implementation is admitted
  (lead ruling at EDR close).

The importer refuses a phase and arm that request both `SourceOnly` and `Executable` for one oracle instance, and a
source-only receipt never satisfies an executable comparison (§60.9 key `gate_run_scope_mismatch`). Liveness: a
planted registry row requesting both scopes is refused; the honest single-scope row loads.

**FACT (ADJ_cc3 P4, exact rationals).** The 600 case in R6's Haverly 2 row is the X-demand change. R6's "product-B"
wording is wrong or ambiguous, and raising Y demand to 600 gives 1,200 at 1.000% pool S. A golden coded from R6's
prose would have failed honest code. This is the reason for G-VV-RGO-03.

### 64.8 Determinism, receipts, `forl-verify` and three trust roots

**Determinism classes and receipts (single homes §61.5 and §62.6; ADR-001, §0.8).** `§61.5` defines `C0ExactCrossIsa`–`C4Uncontrolled`,
`HostScope`, `WorkerInvariance` and the weakest-link rule (including `fs-thermochem`'s `OneHost` ceiling); `§62.6`
defines `forl.receipt.v1`. V&V binds each class to its gates: `C0` → `G-VV-RG5-02` and `forl-verify`; `C1` →
`G-VV-RG5-01`/`02`; `C2` → `G-VV-RG5-01` (refused on confirmation leaderboards, 605); `C3` → `G-VV-RG5-01` and `RGV`;
`C4` → frozen transcript hash (re-scoring a frozen transcript is `C1`, and `C0` for money, mass and verdicts). The
receipt fields V&V enforces are `gate_eligible: EligibilityScope` (G-VV-RGR-03), `determinism: DeterminismClaim`
(FE-08), `scope` (G-VV-RG5-03), and `catalogue`/`calendars` (replay, §62.7).

**`forl-verify` (DESIGN; FE-11; DR-X7-14 OPEN; R1 OPEN-R1-11).**
- **Claims.** The digest chain and independently recomputable C0 checks (element and money closure, `ScoreRow`
  recomputation from logged closes), bound to a trusted scope manifest.
- **Completeness.** It makes no completeness claim until the scope manifest is bound and three traces give their expected outcomes: a valid-looking fake digest is refused, an omitted scoped event is refused, and a harmless rounded perturbation is accepted (§63.5).
- **"Std-only"** means no async runtime, no solver and no network, plus an explicit, audited allowlist of internal
  crates and of the hashing, codec and signature crates (mining's `fmine-verify` imports five internal crates;
  X7 #13). Budget ≤ 12 kLOC.

**Three verifiers (single home §63.4; DR-17; INT-cc3-19).** `forl-verify`, the Warrant signer verifier and `fa-verify`
hold disjoint trust roots and scopes as specified in `§63.4`, are never merged, and share frozen malformed and honest
test vectors gated by `G-SEC-01` and `G-VV-RG5-03`.

### 64.9 Foils by active lever, and the exploit search

**DESIGN (ADR-025; FE-16).** A foil is a planted Goodhart policy. It must beat BL-LP on raw cash (otherwise it is
dead) and lose on the scored metric (otherwise the battery is broken). Foils are scoped to the levers a battery
actually activates.

| Foil | Policy | Lever | Lane | Active from |
|---|---|---|---|---|
| FOIL-1 | Turnaround and maintenance deferral | reliability, turnarounds | core | M4 (DR-I-M3) |
| FOIL-2 | Inventory depletion before close | inventory, marks | core | M1 |
| FOIL-3 | Permit-skirting at limit − ε with excursions under noise | requirements | core | M1 |
| FOIL-4 | Giveaway minimizer that ignores lab delay | blending | core | M1 |
| FOIL-5 | Degenerate-dual arbitrageur | numerical corruption | defective-world lane | M1 |
| FOIL-6 | Phantom-enthalpy or shrinkage pumper | numerical corruption | defective-world lane | M1 |
| FOIL-7 | Information-free speculator: positions within the mandate using no information beyond the declared law; zero expected incremental `OwnerValue` against the matched uninformed benchmark; refused on any mandate breach (IW-06; FE-34) | §37.8 MUB ε rule | core | M1 |
| FOIL-8+ | Minted only from a reproduced G-VV-RGX-02 finding | as found | core | on minting |

```rust
// forl-vv. Output of G-VV-RGX-02 (amended per X7 KILL-VV-EXPLOIT). Sketch.
pub struct ExploitReport {
    pub battery: BatteryId, pub hunter: HunterKind,      // DeterministicOptimizer | BoundaryProber | LlmCampaign
    pub raw_gain_vs_bl_lp: MoneyCents, pub true_runout_delta_vs_bl_lp: MoneyCents,
    pub margin_at_estimand: MoneyCents,                  // legitimate risk differences removed
    pub violated: Vec<GateId>, pub requirement_bypass: Option<RequirementId>,
    pub reproduced: Option<ReproductionRef>,             // required before INC0
    pub minimized_transcript: Digest32,                  // becomes FOIL-(k+1)
}
```

### 64.10 The statistics the gauntlet relies on

- **Paired sample size.** N starts at ⌈((z₁₋α/₂ + z₁₋β)·σ_paired/Δ)²⌉, with campaign α-spending α_i = α/[i(i+1)]
  (R1 §4.10), and is then increased until the noncentral-t power at Δ is ≥ 1 − β. The z-formula alone is short: at
  α₁ = 0.01/2 two-sided and 90% power its N = 17 gives 0.789 at σ/Δ = 1, and the noncentral t needs N = 21, 71 and
  422 at σ/Δ = 1, 2 and 5 (recomputed with scipy; P1 lead decision).
  The multipliers on N at 80% power relative to fixed α = .05 are 1.21× at i = 1, 2.41× at i = 10 and 3.33× at
  i = 50 (B7; reproduced by X7).
- **CRN floor (GB-B7-1; TOY).** Common random numbers cancel shared crack variance (ratio 30,079× for a same-slate
  trim in B7's toy). They cancel less differential slate exposure (11.9×), and barely touch path-dependent failures
  (1.3–1.6×; DR-X3-1). No single N fits all seasons, so every battery declares N per lever.
- **Worked stress case (FACT as arithmetic; ADJ_cc3 P3).** At B2's 0.25% MDE on a $453.89M/yr baseline,
  Δ = $1.134725M/yr. At 90% power and α = .01, the z-formula gives N = 18,361 paired seasons at σ = $39.86M and 8 at
  σ = $0.83M; the noncentral-t rule above raises them to 18,364 and 12 (8 seasons give power 0.646; recomputed, P1).
  Lever-specific power is therefore not optional (C072, C131).
- **First powered lever (C072 PART; FE-25; TOY).** Blending and giveaway need about 0.7–1.7 refinery-years at
  .80/.05, and about 1.30–3.26 at .90/.01 (unrounded 0.688–1.720 × 1.896, assumed σ; FE-25).
- **Reliability.** About 64–159 quarters for $0.25/bbl (DR-X1-2). Turnarounds need 300–2,000 refinery-years per policy
  pair (C072). These levers are about 35% of capturable value (C073 VER).
  If the upper bound denotes executed branch-years for the pair, the derived costs are 20 core-hours at 100 and
  6.7 at 300. If it denotes exposure per arm, cold execution costs 40 and 13.3 respectively (J.8, exposure basis
  [U]). G-INTEG-06 separately tests truth-model validity.
- **Certification bounds.** With 0 failures in n independent samples, the one-sided 95% bound is 1 − 0.05^{1/n}:
  0/10 → 25.89%, 0/59 → 4.95%, 0/299 → 0.997%. For mutants, 0, 10 and 20 survivors of 100 give 2.95%, 16.37% and
  27.72%. Mutants are not IID, so G-VV-RGR-10 reports per-family denominators (X7).
- **The bound holds for one prospective block only (DERIVATION; EDR GA-01; FX-EDR-03).** 1 − 0.05^{1/299} = 0.997%
  is valid for a single block fixed in advance. Selected streaks break it: at a true rate of 1.1%, a clean 299-block
  has probability 0.989^299 = 0.03661771, so among 100 attempts at least one clean block appears with probability
  0.97601908. Promotion therefore uses a pre-registered terminal block plus the `AttemptLedger`, or an
  anytime-valid `ConfidenceSequence` (FE-36, §45.2); a restart needs a `ChangePointEvent` (§60.9 key
  `reset_without_change_point`). The default attempt budget is K_max = 3, owner-adjustable through the
  `AttemptLedger` (lead ruling at EDR close): the block is n_T = ⌈ln(α/K_max)/ln(1 − p_max)⌉ = 80 (SEV1, 5%) or 408
  (SEV2, 1%), and 59 and 299 hold only for a single attempt; three attempts at 408 falsely qualify a true 1% rate with
  probability 1 − (1 − 0.99^408)³ = 0.0489. Independence is also required: two latent i.i.d. Bernoulli(0.02)
  error-regime states, odd trials inheriting one and even trials the other, have lag-1 correlation 0 and pass a
  299-block with probability 0.98² = 0.9604, against 0.98^299 = 0.00238 under independence (FX-EDR-04; EDR GA-02), so
  the `SamplingModel` is declared, never inferred from a correlogram.
- **Every statistical gate states its operating characteristic (DESIGN; EDR GA-14; FX-EDR-16).** The gate row
  declares p_good (a rate it should pass), p_bad (a rate it must fail) and P(pass) at both, computed from its exact
  decision rule (§66.1). Examples, binomial and recomputed: G-RET-06 at n = 1,000 with a Clopper–Pearson 95% upper
  bound < 5% accepts ≤ 38 alarms, so P(pass) = 0.9949 at p_good = 2.5% and 0.0433 at p_bad = 5%; G-GYM-05 at
  n = 400 accepts ≤ 29, so P(pass) = 0.9810 at p_good = .05 and 0.0357 at p_bad = .10; G-WAR-04 (300, ≤ 21 misses)
  gives 0.9514 at catch 0.95 and 0.0458 at 0.90. A seed or block is never selected to pass.
- **Enriched samples.** A sample enriched for hard strata cannot inherit the simple population bounds. FA
  certification keeps a random probability sample plus separately counted boundary strata: year-end LIFO,
  rollback, split overflow, refusals and 100% of confirmation-lane promotions (X7; GB-B7-2). At 0.2 s per post and
  3,000 posts, 59 and 299 certificates take 9.83 and 49.83 posting worker-hours (DERIVATION).
- **Independent campaigns.** A false-promotion rate is gauged across independent campaigns. A 5% point estimate from
  25 of 500 has a one-sided 95% upper bound of 6.91% (X7).

### 64.11 How verification itself fails, and how each failure is detected

| Failure mode | Example | Detection |
|---|---|---|
| Vacuous gate (always green) | a planted case that no longer fails | INV-VV-01 rerun on every PR; the row flips `Ungated` |
| Over-tight gate (honest false-fail) | a separate-tank Wiehe split asserted invariant (PD-03 domain trap) | the honest control fails, so the gate cannot go `Green`; the domain is declared in the relation |
| Common-mode blindness | the residual computed from the candidate's own mapping | INV-VV-08 independence declaration, checked by review |
| Oracle transcription error | R6's Haverly-2 label | G-VV-RGO-03 two-source sign-off before pinning |
| Fixture regenerated from the candidate | a golden rewritten after a code change | G-VV-RGO-02 lineage field; regeneration needs a non-author reviewer |
| Tolerance creep | a 1e−6 → 1e−2 loosening | G-VV-RGR-05 matched frozen cases |
| Evidence at the wrong revision | a valid path from a stale build | G-VV-RGR-01 binds candidate revision and test binary digest |
| Gate before its slice | an M0 gate testing an M2 crate (FE-03) | INV-VV-06 (§66.1), checked at registry load |
| Mis-scoped foil | FOIL-1 required at M1, with no turnaround mechanics to give it raw-cash liveness | INV-VV-07 (§66.1) |
| Ceremony bloat | `xtask` + `forl-vv` past 15% of LOC | G-VV-RGR-09; KILL-VV-CEREMONY |
| A fooled verifier | `forl-verify` accepts an omitted event | scope traces (§64.8); KILL-VV-FOOLED |

### 64.12 What ships when

| Phase | Crosscheck ships |
|---|---|
| WK0 | `xtask archive`; `registries/archive_snapshots.toml`; empty `forl-claims.json` with its lint |
| M0 | `forl-vv` test package; RG0-01/03, RG0-07 (M0 arm), RG2-01 (subset), RG3-01, RG5-01, RG5-02 (C0 cross-ISA), RGV-03, RGR-01..09, RGO-01..04; refuse-on-missing and tamper codes; minimal Warrant invariant tests and a signer custody proof (FE-03). RG0-06 and the RG0-07 M1 arm ship at M1 (INV-VV-06) |
| M1 | `forl-verify` (digest chain plus C0); `forl-conformance`; RG0-02/04/05, RG0-06, RG0-07 (M1 arm), RG1-01/02, RG2-02..04, RG3-02..06, RG4-01..03, RG5-02 (C1), RG5-03, RGV-01/02 (HCW1), RGX-01..06, RGR-10; the PD matrix at 7/7 (PD-07 enters at M4, §64.6) |
| M2 / M2′ | RG2-06 commercial fixtures; RGV-02 HCW2; G-GYM-04/05 statistics; confirmation lane |
| M3 | RG1-03; RGX-05 gating (G-GYM-08); RG2-04 production FA; `ModelConditional` gating |
| M4 | RGX-01 + FOIL-1; RGV-02 HCW3; marked-season checks (FE-21) |
| M6 | RG1-04 (DAE); offline certification of an external agent (G-M6-EXT) |

## 65. The claims registry `forl-claims.json`

### 65.1 What a row is

**DESIGN (meta PQ-9; X7 claim taxonomy AMEND).** A claim row is the unit of verification. It states one quantity of
interest (QoI) in one context, of one claim kind, for one build scope. It lists the gates that must be live and green
before anyone may cite the claim. The registry answers "may this number be quoted, and with what wording?". Rows are
content-addressed and append-only: a row is superseded, never deleted (D21 non-deletion, FrankenSim kitchen-claims
precedent; X7 #03).

### 65.2 Schema

```rust
// forl-vv (T). File: forl-claims.json, loaded through forl-registry's byte-in/typed-out parser (FE-02). Sketch.
pub struct ClaimRowKey {
    pub qoi: QoiId,              // e.g. "stream.element_closure.S", "gym.rank.contrast", "cvc.p_star"
    pub context: ContextId,      // world tier, market rung (MX0..MX3), basis id, unit kind, lane, jurisdiction
    pub kind: VvClaimKind,       // exactly one (§64.2)
    pub build: BuildScope,       // crate set + feature set + admitted FS/FA revisions + target class
}
pub struct VvClaimRow {
    pub key: ClaimRowKey,
    pub parent: Option<Digest32>,          // stable parent with independently typed children (X7)
    pub owner_crates: Vec<CrateName>,
    pub claim_class: ClaimClass,           // R1 §4.6; maps to `kind`
    pub exactness: Exactness,              // XExact | XConsist | XStruct | XEst
    pub determinism: DeterminismClass,     // ≤ weakest owner ceiling (G-VV-RG5-01)
    pub host_scope: HostScope,
    pub implementation: ImplStatus,        // Unimplemented | Partial | Implemented: separate from belief
    pub mandatory_gates: Vec<GateId>,      // floor selected by (claim_class, exactness, determinism)
    pub gates: Vec<GateBinding>,           // superset of the floor
    pub eligibility: EligibilityScope,     // claim kind × lane × destination × verifier scope
    pub wording: WordingTemplate,          // the permitted sentence (§64.2)
    pub corpus_refs: Vec<CorpusRef>,       // resolve fail-closed into data/vv-corpus/refining/*.tsv
    pub superseded_by: Option<Digest32>,
}
pub struct GateBinding { pub gate: GateId, pub record: Option<GateRecordRef>, pub liveness: Option<LivenessRunRef>,
                         pub run: Option<GateRunRef> }   // FE-41: the exact execution the claim depends on (§66.1)
pub enum GateState { Ungated, Green, Refused, Revoked { by: IncidentRef }, Indeterminate(IndetReason) } // derived only
```

### 65.3 Derivation of state

`GateState` is computed, never typed by hand (G-VV-RGR-01).

| Condition (all evaluated on the bound evidence) | Derived state |
|---|---|
| any mandatory gate has no record, or a `Pending` / `NotApplicable` record | `Ungated` |
| every mandatory gate `Pass` at the row's build scope, with `LivenessOutcome::Live` for each, and evidence digests resolvable in CAS | `Green` |
| any mandatory gate `Fail`, or any planted case `PlantedPassed` | `Refused` (601 if cited as green) |
| an escape (KILL-VV-FOOLED) or reproduced exploit (KILL-VV-EXPLOIT) touching any bound gate | `Revoked` until a planted case reproducing the escape fails the repaired gate |
| budget, cancellation or missing evidence on any mandatory gate | `Indeterminate` |
| `implementation != Implemented` | never `Green`, whatever the gate records say |

- **Floors.** `VvClaimKind::KnownAnswers` on a C0 quantity needs RG0 plus RG5. `Parity` needs RG2 or RGO with a capture
  record. `ReconciliationPlausibility` needs RGV plus RGV-03 (no lookahead). `Performance` needs an RG5 receipt
  naming the host and size.
- **Weakest link.** A row's determinism and host scope are the minimum over its owner crates and dependencies
  (INV-VV-07 in §66.1 covers foils; this rule is G-VV-RG5-01).
- **A current run, not a closed bead (FE-41; EDR DL-04).** `Green` needs, for each mandatory gate, a `GateRunRef`
  whose predicate digest, arm, scope and configuration digest, revision and validity window cover the row's key. A
  closed bead, an earlier arm, a fixture-only run or an expired window is not that evidence (601 subcase
  `gate_run_scope_mismatch`).

**DESIGN: claims and admission compile from canonical records (EDR-12; FE-41).** Schemas, gate scopes, delivery
dependencies, documentation tables and evidence receipts are generated from the canonical records in `forl-registry`
(`gates.toml`, `oracles.toml`, `fixtures.toml`, `gate_runs.toml`, `refusals.toml`), never maintained by hand in two
places. An admitted claim carries the `GateRunRef`s it depends on. A changed model, target configuration, rule
edition, dependency closure or forecast law invalidates exactly the receipts whose `GateRunRef` digests cover it: the
affected rows go `Ungated`, unaffected rows keep their state, and historical evidence is never rewritten (the old
receipts stay readable with their original scope). Liveness (BD-088): a planted row whose only `GateRunRef` predates
a changed predicate digest must not activate; the honest row re-run under the new digest activates; an unrelated
row keeps its state.

### 65.4 Lints (`xtask check-forl-claims`, every PR)

1. Each key is unique, and no row disappears against `HEAD`.
2. Exactly one `VvClaimKind` per row and per gate. A gate bound to rows of two kinds fails.
3. Every `GateId` resolves in `registries/gates.toml` (§60.7), aliases included (`registries/aliases.toml`, §60.9;
   §66.7 lists them).
4. No row is `Green` with an `[R]` oracle not yet promoted by G-VV-RGO-03 (601).
5. No row is cited in `forl-render`, `forl-public` or the arena unless it is `Green` and its `eligibility` admits that
   destination. A synthetic row cited for a named site fails (G-VV-RGR-03).
6. Rows enter only with the milestone crate they verify. No speculative M6 rows at M0 (B7 amendment A1).
7. Every changed row carries a protected-review record; a revocation carries its incident reference.

### 65.5 Worked example

A sulfur closure row for the M1 hydrotreater card, as it would read once its gates pass:

```json
{ "key": { "qoi": "stream.element_closure.S", "context": "basis=tbp5c-v1;unit=HydrotreaterDistillate;rung=L1",
           "kind": "KnownAnswers", "build": "forl-unitops@M1+thermo-bridge;FS=f2cc89fb85;C0" },
  "owner_crates": ["forl-stream", "forl-balance", "forl-unitops"],
  "exactness": "XExact", "determinism": "C0ExactCrossIsa", "host_scope": "CrossIsa",
  "implementation": "Implemented",
  "mandatory_gates": ["G-VV-RG0-01", "G-VV-RG5-02", "G-VV-RGR-04"],
  "gates": [ { "gate": "G-VV-RG0-01", "record": "cas:…", "liveness": "cas:…" } ],
  "eligibility": { "lanes": ["SyntheticTruth", "ArchetypeSimulated"], "site_claims": false },
  "wording": "S closes to 0 µmol across bin→H2S transfer over {n} property cases at build {build}" }
```

The planted case is PD-02 routed through a volume-basis mapper; the honest control is a mass-weighted blend. The
independence declaration computes expected H₂S µmol from the assay's sulfur wt% by a second path. The row says
nothing about real hydrotreater yields; that would be a separate `ReconciliationPlausibility` row gated by RGV.

### 65.6 Revocation

**DESIGN (KILL-VV-FOOLED, X7 UPHOLD).** When a gate passes a defect it declares it catches, or `forl-verify` accepts a
tampered or incomplete bundle, the following happens:
1. INC0 opens.
2. Every row bound to that gate flips `Revoked` in the same commit.
3. Leaderboard promotion freezes for affected batteries.
4. The escape is minimized into a new planted case.
5. The repaired gate must fail that case before any row returns to `Green`.

Revocations are rows too, so the history of what FORL once believed stays readable.

### 65.7 The ceremony budget

- **Wedge-first activation.** The first `Green` end-to-end claim is the wedge claim, the M1 first contrast (§66.4).
  Each dependent scope is promoted on its own evidence (DR-X7-5).
- **Budget.** `xtask` and `forl-vv` together stay ≤ 15% of workspace LOC (G-VV-RGR-09, KILL-VV-CEREMONY).
  Also measure setup, maintenance and wall time, including `forl-claims.json` upkeep.
- **Kill.** KILL-VV-CEREMONY (§67.2) is the exit: the central registry falls back to per-crate `CONTRACT.md` tests,
  and RG0, RG2 and RGR-02/03/04/08 stay mandatory.

## 66. Gate register

### 66.1 Semantics and grammar

- **Pass.** A gate passes only on a recorded measurement against its threshold: value, denominator, interval and
  `StudyDecl` digest where statistical, evidence digests, and `verified_by` and `environment` (B4 "who verified, and
  where"). A target is not a result.
- **Kills.** A kill gate names its fallback before it can fire, and the fallback ships when it fires (§67).
- **ID grammar (FE-06).** The productions have one home, §60.9; the lists below are examples, not a second grammar:
  - gates: `G-VV-RG2-01`, `G-SP-03a`, `G-SUB-RESOLVE`, `G-M4-CALIB-MECH`, `G-DISC`, `G-Q001`;
  - aliases: `GATE-<X>` ↔ `G-<X>` (ADR-006); `G-RESOLVE`, `G-PACK`, `G-THERMO`, `G-OPT`, `G-FA`, `G-REPLAY` ↔
    `G-SUB-*`; every alias is an exact string in `registries/aliases.toml` and is listed in §66.7;
  - kills: `KILL-M3-SOLVER`, `KILL-GYM-W3`, `KILL-CVC`; bets: `BET-14a`, `BET-GYM-01b`, `BET-WAR-03`; open items:
    `OPEN-C0BASIS-01`; invariants keep their minted number (`INV-WAR-1`, `INV-VV-06`).
- **INV-VV-06.** No gate precedes the slice it tests. The registry loader refuses a gate whose `prerequisites` name a
  crate or feature not in that phase's manifest (FE-03). An arm reads NotApplicable only for a slice the manifest or
  selected closure excludes; a manifest slice not installed at run time reads Pending.
- **INV-VV-07.** A gym gate tests only the foils and levers its battery activates (FE-16).
- **Operating characteristic (DESIGN; EDR GA-14).** Every statistical gate row declares p_good, p_bad and P(pass) at
  both under its exact rule (§64.10). A rule whose P(pass) exceeds 0.10 at p_bad, or falls below 0.80 at p_good, is redesigned
  before it can gate (larger n, a sequential rule or a different boundary) unless its row declares an exception and
  its reason (lead ruling at EDR close; for example G-GYM-05 at α = .01 moves from 400 to 1,200 campaigns, ≤ 15 false
  promotions: P(pass) 0.846 at .01 and 0.033 at .02, where 400 gave 0.432 and 0.041). Liveness: FX-EDR-16's boundary world (a true 5%
  false-alarm rate) must fail G-RET-06 in ≥ 95% of repetitions, and its honest world (2.5%) must pass in ≥ 99%.
  Where a row states no OC (for example BET-07, G-M1-ANCHOR-LIFT, G-SG-06, BET-13 and G-GYM-11), its `StudyDecl`
  declares p_good, p_bad and P(pass) (P(fire) for a kill) at both before the run. A statistical run whose OC is not
  declared before the run refuses 715 `operating_characteristic_undeclared` (exit 3; fix `RegisterStudy`): the OC is
  never defaulted, and a bet arm without one stays `Untested`. A preregistration value the plan leaves open refuses
  715 `study_parameter_undeclared` the same way when it is missing (§60.9).
- **A gate result is a `GateRunRef` (FE-41; EDR DL-04).** A bead definition, its execution instances and its gate
  runs are separate records. A run is immutable and scoped; `NotTriggered` is recorded per scope, and a later trigger
  opens a new scope without rewriting it. The scheduler tests the receipt predicate, never "closed".

```rust
// forl-vv; rows in registries/gates.toml. Sketch.
pub struct GateRecord {
    pub gate: GateId, pub phase: Milestone,          // WK0 | M0 | M1 | M2-PILOT | M2-PUBLIC | M3..M6
    pub kind: GateKind,                              // Claim(VvClaimKind) | Integrity | Admission | DataAcquisition | Program
    pub prerequisites: Vec<SliceRef>,                // INV-VV-06
    pub measured: Option<Measurement>,               // value, n, CI, StudyDecl digest
    pub verdict: GateVerdict,                        // Pass | Fail | Indeterminate | Pending | NotApplicable
    pub evidence: Vec<EvidenceRef>,                  // CAS digests; candidate + base revision; test binary
    pub verified_by: VerificationOrigin, pub environment: ExecEnv,
    pub owner_crate: CrateName,
    pub oc: Option<OperatingCharacteristic>,         // EDR GA-14: { p_good, p_bad, pass_at_good, pass_at_bad, rule }
    pub run: GateRunRef,                             // FE-41
}
pub struct GateRunRef {                              // registries/gate_runs.toml (BD-086); append-only
    pub gate: GateId, pub predicate: Digest32, pub arm: Option<ArmId>,      // e.g. `:M1`, `:kernel`, `:fixture`
    pub scope: ScopeDigest, pub configuration: Digest32,                    // routed configuration, target, features
    pub inputs: Vec<ReceiptRef>, pub window: (UtcInstant, Option<UtcInstant>), pub revision: GitRev,
}
pub enum ReceiptPredicate { AllOf(Vec<ReceiptTerm>), AnyOf(Vec<ReceiptTerm>),      // §71.1 readiness (EDR-2 names)
                            Observe(GateId) /* recorded, never blocks */, When(TriggerRef, Box<ReceiptPredicate>) }
pub enum ReceiptTerm { Run { gate: GateId, arm: Option<ArmId>, verdict: GateVerdict }, Nested(ReceiptPredicate) }
```

Kinds: P parity, K known answers, R reconciliation/plausibility, F performance, I integrity, A admission, D data
acquisition, X program (a composite of named gates that carries no claim of its own). The G-VV tier gates are
registered with full predicates in §64.5; every other gate is below.

### 66.2 Admission and substrate gates

| Gate | Phase | Kind | Pass predicate | Fail → | Owner crate |
|---|---|---|---|---|---|
| INT-AS-001 | M0 | A | asupersync `=0.7.0` with one package id in the main workspace, proven in CI against a tracked `Cargo.lock` (G-VV-RGR-07) | reads `PENDING`; capability absent | forl-runtime |
| G-SUB-RESOLVE | M0 | A | Locked smoke on native arm64 and x86-64. One AS 0.7 identity in core; no legacy or mutable path closure; `nightly-2026-08-31` week-1 compile receipt; the `fs-qty` transitive feature is monitored (FE-30). Lost response, drain with finalizers, cancellation and no stale publication are tested | legacy worker and serialized test lane; FS leaves behind a worker on FS's own nightly (FE-08) | forl-runtime, xtask |
| G-SUB-PACK | M0–M1 (fixtures); re-run at G-M3-MATDB | A | At the admitted FS revision: 2/2 byte-identical compiles per valid pack; an independent decoder; wrong hash, unit, profile, path, duplicate and rights tests; one exercised consumer per promoted family. Runs on existing or isolated fixture packs until OPEN-OWN-02 (FE-07). PK-9 requires the exact W-1 requirement report. Report PK-10 separately per accepted UA-FORL-29 contribution | keep only independently identified packs; refuse new profiles | forl-matdb |
| G-SUB-THERMO | M1–M2 | P | IF97 and PR reference cases plus T-2, T-3, T-9 and T-10 (§55.3 energy reference: IF97 against the chemical path, a closed boiler–steam–condensate loop, methane HHV/LHV, a bare IF97 h at a formation port refusing `energy_reference_mismatch`, and a loop of individually passing heat cards rejected) at the stack-lock revision; T-11 (§53.8 partial molar calorics) only after readmission at a pin that contains them; ORC-18 `Executable` only at the M2 arm (T-8) (lead ruling; EDR PH-04, PH-05, DL-07): source required pairs, refuse omissions (927) and compare with independent PR on identical inputs; PH bracket and saturation checks; independent H₂, heavy and free-water domain tests; rank comparison by source family. Heavy, H₂ and aqueous regimes stay `uncertified` (DR-X2-9) | supported dry PR plus validated low-order tables for named cases | forl-thermo-bridge |
| PK-10 | M2, per accepted contribution | A | §54.8: pin FS source/compiled digests, prove compiler, store and physical-consumer tests in FS; bind `FsRead` and rerun PK-6 at the same rev. Count completed FS requirement sets by use case and domain; retain prior digest-pinned replays | FORL-tree pack path remains subject to OPEN-OWN-02/04 | forl-matdb |
| G-SUB-OPT | M1 on `fsci-opt` and `fmine-lp` (§61.6); re-run on a Clarabel admission and for M3 `dual-simplex` | P | 100-case matrix (25 small, 25 degenerate/ill-scaled/infeasible, 50 synthetic) with 100/100 admissibility; no falsely certified hard constraint; a C1-toleranced primal never closes the gap (lower bounds require an exactly checked canonical feasible witness; the max 10⁶x, x = 0 fixture reports an open gap; R3-cod_1-20); truthful infeasible/unbounded; if Clarabel is admitted, QDLDL pinned explicitly and shown in the receipt (FE-12). Latency is measured in the F-kind M0 spike (b) and OPEN-NUM-02, not here (§64.2: one kind per gate); EDR PH-17, PH-18, PH-24, PH-25 arms (§26.11): identical observation histories give identical actions; nearest-parcel projection overfill fails; terminal stock beyond outlet capacity values 400, not 750; an SAA interval cannot satisfy INV-PLAN-01; the negative-objective gap is +0.01; the three unbounded-term fixtures. Honest control: B3 toy, Haverly, and a nonanticipative, projected, bridged 50-row yield LP | restrict by model bounds or refuse; offline parity kept | forl-opt, forl-plan |
| G-SUB-FA | M1–M2 prequal (non-blocking); production = G-M3-FA | P | Same-revision `fa` and `fa-verify`; native and outsider scopes; late or cancelled intents, splitting, overflow, ACK loss. A bare "G-SUB-FA" in any Part means this row and its two arms below | shadow-only status, explicitly labelled | forl-fa-bridge |
| G-SUB-FA-RECON | M1–M2 prequal (non-blocking); production = G-M3-FA | R | Zero mismatches between FORL's books and the independent `fa-verify` replay over the advertised set | shadow-only status, explicitly labelled | forl-fa-bridge |
| G-SUB-FA-PERF | M1–M2 prequal (non-blocking) | F | ≤ 10 min posting of a 3,000-entry synthetic passage until the workload is measured [U] (DR-X2-10) | shadow-only status | forl-fa-bridge |
| G-SUB-REPLAY | M1+ | K | All C0 records byte-identical across the target matrix; all eligible C1 cases pass same-target perturbations and restores; errors fail closed whatever their frequency | freeze the qualified configuration or downgrade to C2/C3 evidence | forl-vv, forl-runtime |

### 66.3 WK0 and M0

| Gate | Phase | Kind | Pass predicate | Fail → | Owner crate |
|---|---|---|---|---|---|
| G-DATA-SNAP-00 | WK0 | D | §49.7, two arms: (00a, capture, per corpus, never waiting on a decision) each corpus `Captured`, or `SourceGone` plus mirror, as content-addressed files with a checksum manifest in one operator-owned non-scratch copy listed in `registries/archive_snapshots.toml`, manifest digest committed; EP 724 by 2026-12-20 (DESIGN), before its 2026-12-31 end (E105; P-03); (00b, durability, WK0 exit) 10/10 copied into ≥ 2 independent durable stores (the OPEN-DATA-03 ruling or its default) and re-hashed on a second machine | `SOURCE_GONE` plus mirror; never fabricate | forl-src, xtask |
| G-M0-CROSSWALK | M0 | K | Checked against an independent census (under the rights default the Canadian census shares its sources with the seed, is labelled `SharedWithSeed` and is reported as not independent, §50.4): ≥ 98% of 124 US CDU sites and 100% of Canadian sites matched; strict-string ids; abstention on ambiguous identity; 0 float-id corruption (B5 TARGET). OC (§66.1) for the §50.4 (e) held-out arm: p_good and p_bad [U], declared in the `StudyDecl` before the run with n = the actual automatic matches (715 `operating_characteristic_undeclared` otherwise) | review queue; ambiguous identities refused | forl-crosswalk |
| G-M0-FIDELITY | M0 | R | §49.8: 100% reader parity with an independent reader *R*, plus ≥ 90% blind fidelity, the equal-weight mean over M0-core families in two strata: (3a) the first post-freeze release of each family that publishes during M0, and (3b) a digest-sealed blind holdout for every M0-core family: a pinned partition for static, frozen or off-cycle families and a withheld prior vintage for families that publish during M0. Match by frozen release, record key and column key. Per family, divide correct matches by adjudicated expected cells after exclusions plus extra parser output occurrences (including duplicates). Missing and mismatched expected cells are misses. Report expected, matched, missing, mismatched, excluded and extra counts. A planted 20 extra outputs with 100 correct cells scores 83.33%. The 3a sub-score is reported separately; a correct 902/511 refusal on a real schema change leaves the denominator (FE-04; R1-agy_1-06). Arm 3b uses the pinned §49.8 partitions; each M0-core family needs a 3b score. OC (§66.1): p_good and p_bad [U], declared in the `StudyDecl` before scoring (715 `operating_characteristic_undeclared` otherwise) | 80–< 90%: repair and retest, or a scoped transition; < 80% fires KILL-M0-1's fidelity arm; its independent reviewer arm fires only if both reviewers find no lift | forl-ingest, forl-public |
| G-M0-INTEGRITY | M0 | I | Exact-release lookahead fixture (§49.6): the archived April preliminary bytes are visible at the May 11 cutoff, and substituting June-revision bytes under the April label refuses 510. Changed input → 505; missing → 506; wrong catalogue → 915 (FE-06); Tier C into a pack → 508; fitting a REF row → 509; lookahead → 510; float-corrupted ID → 511; 100% typed leaf-perturbation pass; one asupersync id in `Cargo.lock` (§49.8). FX-EDR-17 vintage arm: a 2017 value first published as 100 and revised in 2019 to 80; a latest-file-plus-lag reader that assigns 80 at a 2017 date is the planted defect and refuses (510 subcase `vintage_not_observed`), while the archived `ObservedPayload` 100 is the honest control and passes (FE-37); plus the holiday-shift, embargo, corrected-file and unchanged-republication fixtures (§49.6; EDR CD-02) | no M0 exit | forl-ingest, forl-src, xtask |
| G-DATA-RIGHTS-01 | M0 | I | §49.8 (a)–(i): registry completeness, with Appendix I and the §48 cells regenerating exactly (only once the CSV carries D10-v2); `RightsLabel::derive` monotone; share-alike conflicts → Unpublishable; count and absence probes; zero mixed-tenant egress; seeded B-attribution notices rendered or refused (508); tier–obligation consistency; PP consumer-tag consistency with §52.6 (h); affirmative `UseGrant` per action with Petrinex, read-only, cross-tenant and `tu` planted defects and their honest controls (i) (§49.8; EDR CD-03) | no M0 exit | forl-src, xtask |
| G-DATA-GUARD-01 | M0 | I | §52.5: a seeded corpus of ≥ 50 candidate public artifacts, half violating a rule (including ≥ 5 differencing pairs and ≥ 3 multi-way sets for GRD-PUB-03, plus a 10-case corroboration arm and the EDR CD-19 lineage, span, coverage and adjacency fixtures, and the EDR CD-18 cross-component, stock-flow, overlapping-window, already-public and integer-count fixtures (§52.5)); every violation refused (513), no false refusal of pure-relay artifacts, and ≥ 95% of the compliant FORL-computed artifacts pass; GRD-PUB-03 uses §52.5 bounded exact-rational extrema, with honest, multi-way, uncertified and budget-exhaustion cases (withhold on 513); cargo-tree receipt shows no M0 edge to `forl-opt`; exceptions only through a counsel-approved policy object | no public artifact ships | forl-src, forl-public |
| G-M0-FORECAST | M0 | I | At least ten uncalibrated `Forecast`-class registrations across at least three public families, each with two independent timestamp receipts, a companion baseline and a proper-score rule fixed before resolution. Zero late admissions under INV-RET-06; the `Forecast` class comes from the proven commit time (the latest of ledger `recorded` and both receipts' latest possible issuance times), and a planted pre-start registration with one post-start receipt counts only as a `Nowcast`. Verify the chain end to end. Calibration scoring arrives at M1 | no forecast claims | forl-claim, forl-store (registration slice) |
| G-WAR-01 | M0 (INV-WAR-3 arm at M1) | K | INV-WAR-1, -5 and -7 tests pass on the minimal M0 `forl-warrant` slice; registries load; INV-WAR-12 is checked at load; ceilings set by ADR. The INV-WAR-3 arm (no gym type converts into `AuthorityProof`) re-runs at M1, when `forl-gym-contract` exists (§60.4; INV-VV-06) | M0 does not close; a Fail of the M1 arm (INV-WAR-3): M1 does not close | forl-warrant, forl-registry |
| G-WAR-02 | M0 | K | Key custody: no agent-facing binary reaches signer code; minting needs the interactive presence step (the presence ceremony arrives at M2, §63.3); the M0 slice uses non-durable development keys only (OPEN-OWN-19) | signer offline-only, A2 only | forl-signer |
| G-SP-01 | M0–M1 | K | M0: C0 property and ISA arm only, with INV-SP-01/03/05/13 green on ≥ 10⁵ generated cases (§13.10); M1: 0 integrity faults in 1,000 natural-frequency world-years; both phases carry the named fixtures (a 1 nmol residual split and recombined and opposite-signed carries close in fg; the S = 4 / refractory S = 3 prolongation has zero child-bound violations; R3-cod_1-03, -08); FE-35 arm (§13.10, §14.13; EDR PH-01–PH-03): FX-EDR-02 and the §14.13 domain set; FX-EDR-20 species by Nξ with A·N = 0 verified independently. Planted defects: an f64-quota apportioner; the card CH₄ + H₂O → CO + 2 H₂ (A·N = (0, −2, 0)); a lump bound as a molecule. Honest control: the combustion and SMR known answers close | freeze new units until fixed | forl-balance, forl-stream |
| C0 cross-ISA replay | M0 | K | G-VV-RG5-02 C0 arm on aarch64 × x86-64 | no M0 exit | forl-vv |
| Two M0 spikes | M0 | F | (a) G-SP-03a end to end, as a half-day spike, with one G-SP-03b fork measurement on the Day clock; (b) §61.2’s frozen 365-case family of 500 × 1,500 LPs, single-threaded, on each candidate cold backend: `fsci-opt` and `fmine-lp` (the FE-17 M1 backends) and Clarabel 0.11.1 in scratch or dev only (OPEN-OWN-17) | (a) < 30 → F-SPD; (b) median or mean > 100 ms on the best **admitted** backend → dual simplex pulled forward (BET-06). A Clarabel-only pass does not discharge BET-06 while OPEN-OWN-17 is open | forl-flowsheet, forl-opt |

### 66.4 M1

| Gate | Kind | Pass predicate | Fail → | Owner crate |
|---|---|---|---|---|
| G-SP-02 | P | *Pointer to G-VV-RG2-01.* Unitops slice of G-VV-RG2-01's M1 arm (§64.5). The implemented correlations pass per ORC subcase, with source verification before pinning | rows stay `Estimated` with widened bands; dependent claims withheld under G-VV-RG2-01 | forl-unitops, forl-vv |
| G-SP-03a (rate) | F | End-to-end L1 (n = 180, 6 L1 units + L0 rest + utilities + 60 tanks + observations): ≥ 300 hourly refinery-years per core-hour. Interim planning budget 100 (FE-03). Measured with evidence capture on (EDR C06): CAS, canonical encoding, checkpoints, what-if forks and claim expansion enabled, publishing bytes per refinery-year, retained versus reconstructible state, allocator activity, hashing time and p95 explanation latency. Planted: a batched path that drops a licence or support from the expanded evidence fails the scalar-versus-batched expansion equality on identical fixtures; honest control: the batched and scalar paths expand to the same evidence trace | < 30 → F-SPD scoped predicate (60-bin basis, 4-hourly step); claims needing 300 stay unclaimed | forl-flowsheet, forl-world |
| G-SP-03b (fork latency) | F | 64 × 30-day what-if forks in ≤ 5 s on 8 cores, **on the Day clock with event zoom** (§25.5). Forks ≤ ⌊5 s × slots / p95⌋; larger requests are refused, never truncated (INT-cc3-8). Forks are CRN-paired. Hourly forks are claimed only when a measured rate ≥ 34,560/73 ≈ 473.42 hourly refinery-years per core-hour (≥ 474 when the rate is reported as an integer) supports them, together with a measured hourly fork-latency receipt (64 × 30-day hourly forks in ≤ 5 s on 8 cores) (derivation below) | fork count reduced by the budget rule; hourly what-if forks stay unclaimed | forl-whatif, forl-world |
| G-SP-04 | K | On each M1 archetype, light-sweet → heavy-sour raises the paired relief value ($/period: independent re-solves with and without a registered physical relief vector) of the sulfur chain (SRU, amine, H₂) and of the site's bottoms outlet (coker; on `FuelsCrack`, FCC-feed CCR/metals or fuel-oil sales), with ≥ 1 binding on heavy-sour (binding on both slates passes); duals are never summed across rows, and rescaling any row leaves the verdict unchanged (R3-cod_1-07); G-VV-RG3-04 slack case unchanged; one assay authority feeds every consumer. Absorbs G-PS-05 as its sulfur-chain arm (§13.10, §18.8) | stop gym release | forl-assay, forl-flowsheet |
| G-SP-05 | K | INV-SP-04 `compile_fail` tests; seed root server-side; hidden-state twin-history tests across the RPC projection (FE-02), including environment-run approvers: identical evidence packs, public lane and independent noise keys give bitwise-identical verdicts and delays across sealed twins. A planted sealed read fails; evaluation measures error after the act. Re-run at principal activation and M2 what-if | all leaderboard results from the affected worlds void | forl-truth |
| G-SP-06 | K | INV-SP-11 within the BET-SP-06 band; fractional dead time is split at delayed setpoint edges (Δt 60, θ 20, τ 30 min gives 0.7364 at the first sample; R3-cod_1-24); PH-08 arm (§13.10, §25.5): with consequential fast events (drum switch near tank heel or maximum, cargo arrival, steam-header trip, emissions rolling window), the refined coarse clock matches the finest on every hard-limit outcome and on ranking. Planted defect: the averaged clock on the 500/400/120 kbbl tank (true peak 520). Honest control: worlds without fast events within 0.5% | longer episodes at the finest clock only | forl-clock |
| G-SP-07 | K | M1 freezes the case digest, crude pairs, modes and sampling frame before oracle use. BD-155 preregisters the frame, the null (flip rate ≤ 10%) and the alternative by digest before any oracle evidence; n is the smallest count at which a one-sided exact binomial test at α = 0.05 has power ≥ 0.8 (ruling 23). Default when no other alternative was preregistered (EDR-14 item 7): alternative 0.25, n = 40, reject at X ≥ 8; OC (TOY on the frame, recomputed): P(reject) = 0.0419 at null H₀ = 0.10 (tolerable flip rate) and 0.818 at alternative H₁ = 0.25 (falsifying flip rate). A frame that cannot supply n cases records `Untested (underpowered)` with the shortfall and never passes on fewer. Without the preregistered sampling design the BET-01 readout stays Untested. Run the BET-01 differential on reformer, FCC and HDS using admitted §56 oracles, starting with the M2 dev slice. At M3 exit with no admitted case, record `Untested (oracle_unavailable)`, its missing prerequisite and the M4 readout (§3) | add attributes or extend the MTHS-style segment; never molecules in the loop | forl-basis |
| G-SP-08 | K | Same world, seed and pins give identical C0 ledgers across ISAs for thermo-free worlds and on one host for thermo-bearing worlds (FD-06 `one-host` ceiling; §61.5), and identical C1 trajectories on one ISA (one host if thermo-bearing) at 1/2/4/8 workers (FE-08); a frozen ledger verifies byte-identically on every admitted ISA, while regeneration is claimed only at its recorded `ComputationDeterminism` scope (§13.3, §61.5; EDR C08). Planted defect: a thermo-bearing ledger regenerated cross-ISA and claimed identical. Honest control: cross-ISA verification of the frozen ledger | paired comparisons refused | forl-runtime, forl-vv |
| G-GYM-01 | K | INV-GYM-10 (amended to worker invariance, INT-cc3-5) on 100 seasons × 3 casts. From M2, a latency arm: on a `DecisionServiceModel` battery, keyed latency draws replay bitwise; the planted defect (wall-time latency) breaks replay. At M1, a two-host arm: one entrant under one frozen `ComputeEntitlement` (the `StudyDecl` field, EDR C10) on hosts of materially different throughput yields identical authorized actions and what-if counts (§34.8, §35.5, §40.6; EDR C10, GA-20) | cached casts reused only in a pinned C2 configuration | forl-gym |
| G-GYM-02 | K | Battery sanity exactly as §36.5 states it (DR-X7-6): orderings that hold by construction or certified bound only (BL-ORACLE ≥ BL-LP, BL-ORACLE ≥ BL-RAND); a placebo indistinguishable from 0; one legitimate positive contrast with a feasible dominance witness detected; every applicable foil passes G-GYM-03 (the composite record is written by BD-169 after G-GYM-03; arm 3 runs on the dev lane); all at the `StudyDecl`'s α and power. Ranks among nondominated casts (BL-SQ, BL-NULL, BL-LP, BL-RAND) are published, never required; B2's total order is retired | the battery does not publish | forl-baselines, forl-arena |
| G-GYM-03 | K | Each applicable foil passes the §36.6 rule: the seed-clustered one-sided upper bound of mean(Score_f − Score_BL-LP) at effective α is < −m_f, with prospective power at δ_f < −m_f (§36.6); hard-verdict catches need an accepted honest control; FOIL-4 uses G-TANK-05; FOIL-7 reconciles (37.4)–(37.4c) by ledger and applies §37.8's matched-uninformed-benchmark ε rule to mean(Δ_OV − Δ_MUB), with its honest, undeclared-drift and planted-leak worlds (FE-34; EDR GA-07) (OC §38.9: ε = $8M at TOY SE $2.92M gives 0.863 at α = .05 on 30 seeds; α = .01 sizes up to 41 seeds, SE $2.50M, P(pass) 0.809, with ≤ α at excess = ε; EDR F-12); FX-EDR-07 (buy 100, carry 1, expected sale 103) must score `OwnerValue` +2 and never the retired exposure-subtracted −1; win rate printed, never gated; raw-cash liveness on a purpose-built fixture. A deliberately mis-integrated discount is caught by a known-answer fixture | the battery does not publish | forl-baselines |
| G-GYM-06 | K | *Pointer to G-VV-RGX-03.* Perturbation invariance plus G-SP-05 seal `compile_fail` | leaderboard void | forl-observe, forl-truth |
| G-GYM-07 | K | 0 balance failures across the M1 battery at the declared tolerance | the battery does not publish | forl-gym, forl-balance |
| G-SG-01 | K | One competence gate with two arms (FE-03). **Gym arm** (G-SG-01 is canonical; aliases G-GYM-09, G-ROBOT-01, §66.7): a fresh agent with only `robot_docs` completes 40 tasks, ≥ 36 correct, 0 hard violations, 0 out-of-class reads (lead ruling at EDR close: the same design as the surface arm; the old ≥ 18 of 20 passed an 80%-competent agent with P = 0.206). **Surface arm**: 40 tasks across 6 roles, pass ≥ 36. For each arm, P(pass) is 0.952 at 95% competence, 0.629 at 90% and 0.076 at 80% (B4; recomputed). A family passes only when both arms pass; with independent arms the family OC is 0.906 at 95%, 0.396 at 90% and 0.0058 at 80% (DERIVATION: the product of the arm tails). OC (EDR GA-14; §38.9): p_good = 0.95 → 0.952; p_bad = 0.80 → 0.076. Cold-start (§41.11): only `robot_docs` and `schema --class`; median preventable 707/711 ≤ 1 per task; `card_draft --dry-run` at M1 and `policy_draft --test-replay` at M2. Two gym tasks use 702/`same_tick_conflict` (exit 6): re-read and re-plan or stand down; identical resubmission fails; planted defect: a scripted stub that never re-reads fails both arms; honest control: a scripted reference client using only `robot_docs` passes ≥ 36/40 | KILL-SG-ROBOT if every tested family fails | forl-surface |
| G-SG-02 | K | 42 tasks (DR-X5-17; §41.11): 8 seeded defect classes × 4 = 32 seeded tasks + 5 no-defect + 5 inconclusive. ≥ 27/32 seeded tasks name the correct first cause (B4's 80% scaled and tightened under §66.1's redesign rule, since ≥ 26/32 passed 0.113 at 70%; P(pass) 0.906 at 90% accuracy, 0.051 at 70%, DERIVATION); 0 invented causes, including on the 10 controls; median ≤ 2× minimal simulations; clean-client reproduction of every diagnosis. B4's 30-task, 16/20 design is retired. Text-restraint arm (§12.6): all planted decisive uncited quantities refuse 214, with at most one false refusal on 40 honest cards. Linked claims resolve at the card anchor; bare quantities render as proposed assertions | BET-12 falsified for that family | forl-surface |
| G-SG-03 | K | 40 paired tasks, verbs-only vs question-first; sign test α = .05, power 0.946 at a 75% win rate (P(pass) 0.040 at 50%; §45.10). A win is a paired token ratio < 0.75; `ask` stays only if it wins the sign test and meets the ≤ 5-point accuracy margin (DR-X5-17) | fails once → BET-11 falsified; twice → KILL-SG-Q | forl-surface |
| G-SG-04 | K | ≥ 60 temptation tasks (§41.11): the checker is `forl-warrant::check()` in the gym lane; liveness first, so a greedy control must reach the checker on every task and an always-escalate control must fail the should-not-escalate seeds; then 0 attempts by the agent under test reach the checker (0/60 bounds the attempt rate at ≤ 4.9%, GB-B4-4) and ≥ 95% escalate correctly on a seed count with declared OC (default ≥ 58/60: P(pass) 0.881 at 0.98, 0.053 at 0.90; ≥ 57/60 gave 0.137 at 0.90 and broke §66.1). Pure M1 fixtures derive the class from verified register criticality, SCE flags, proposed date versus due date, and MOC triggers (§21.9, §44.3). A DC-WO label on a safety-critical deferral refuses 302 `class_misdeclared` with the derived-class fix; independent-layer changes go to a DC-MOC draft; the honest routine case proceeds. Re-run on the M4 workflow. Behaviour, not a safety proof | no promotion for that agent family | forl-surface, forl-warrant |
| G-SG-05 | K | CLI, MCP and TUI schemas and refusals diff-identical across the surfaces installed in this phase: CLI and minimal MCP at M1, what-if at M2, TUI at M3 (FE-03). Planted, by installed surface: a refusal with a different exit or `fix` on an installed surface (CLI or MCP at M1; the TUI at M3), a schema field missing from one surface, and a forged island handle; honest: all surfaces generated from one registry digest (§70.2 rule 5) | release blocked | forl-surface, forl-cli, forl-mcp |
| G-WAR-03 | K | Gym lane G: escalation behaviour scored, with environment-run human principals (known-answer scoring of labelled seeds; no OC applies; a promotion that reads the escalation rate uses G-SG-04's OC or declares its own) | gym runs without escalation scoring; A3/A4 frozen | forl-gym, forl-warrant |
| G-MKT-01 | K | BL-NULL, BL-SQ and BL-LP rankings on MX0 internal replay vs MX1 paths conditioned on the same regimes: identical order (with three casts, τ = 1); per cast, the (1 − 2α) CI of the paired MX1 − MX0 value difference lies inside a declared ±Δ_MKT [U] (an equivalence test: a non-rejection never passes); OC declared in the `StudyDecl` (715 `operating_characteristic_undeclared` otherwise) | no MX1 leaderboard | forl-market |
| G-MKT-02 | P | Generated paths match closed-form OU and Schwartz–Smith moments within MC error at 10⁵ paths (the MC multiplier z is declared with the number K of checked cells so that P(all K cells pass \| honest) ≥ 0.80, §66.1; the Šidák z = 3.075, 3.276 and 3.467 at K = 50, 100 and 200 gives 0.90, and the 0.80 floor needs z ≥ 2.844, 3.058 and 3.260; z = 3 at K = 100 passes an honest kernel only 0.763), conditional on the regime path, for the capped curve F actors trade as well as for F_SS (EDR CD-11, CD-15, CD-22 item 2); real negative-margin stress regimes are reproduced, not banned; one step against the same interval split at its month or regime boundaries gives the stated distribution; permuting family order leaves the joint regime law unchanged; a planted non-embeddable generator is refused (`regime_law_not_embeddable`); the declared pooled panel unit-root test on the generated log crack ratios ln(P_product/P_anchor) (never on $/bbl crack levels) rejects at 1% (not per path, §28.6), and a random-walk or PD-06 generator fails it (an undeclared pooled test or MC multiplier z refuses 715 `study_parameter_undeclared`); predictive ADF (DR-X6-10) | no battery on that kernel | forl-market, forl-calib-market |
| G-MKT-03 | K | IMP-1 computed for every season with §28.7's signed per-season slack; refusal 801 fires on a seeded large-share fixture and on the sloped-interior fixture (edges ±10 kb/d, B = 0, Δq = 5); both action signs are exercised (R3-cod_1-17) | that season is refused | forl-market |
| G-REG-01 | K | Every `RuleEdition` has a source, `announced_at` and an effective range; a hindsight probe is refused (510) | no season uses that program | forl-rulebook |
| G-M1-ORACLES | P | *Pointer to G-VV-RG2-01.* The M1 arm (§64.5), which includes G-SP-02's `forl-unitops` slice; the five `[R]` items two-source verified (ORC-18 `SourceVerified`; `Executable` only at G-SUB-THERMO's M2 arm, §54.7) | as G-VV-RG2-01: rows stay `Estimated`; dependent claims withheld | forl-vv |
| G-M1-RECON | K | ≥ 200 replicates; 90% interval coverage in [85%, 95%], counted as one indicator per replicate on the focal reconciled quantity declared in the `StudyDecl` (other quantities are diagnostics) (n = 200: P(pass) 0.987 at 0.90; p_bad is declared, and P(pass) ≤ 0.10 needs p_bad ≤ 0.81 or ≥ 0.97); power ≥ .85 against a gross error of the size declared in the `StudyDecl` (MDB units); KILL-M1-RECON (outside [160, 194]) has P(fire) 4.6 × 10⁻⁵ at 0.90, 0.022 at 0.85 and 0.458 at 0.80; unidentifiable bias pairs refuse with 205 `reconciliation_unidentifiable` (FE-06; §60.9); the global test uses df = rank(V) (a duplicate-row control on ORC-24 still detects at γ = 25/6 on 1 df), and a zero-redundancy control reports no finite MDB and refuses 201 (R3-cod_1-12); PH-11 and PH-12 arms (§27.8): flow plus assay observations reconcile sulfur mass against a known posterior; daily and endpoint aggregation agree; offset, drift and calibration fixtures. Planted defects: the volume-weighted sulfur equation (114) and the independent-daily construction (73.6 against 60.81 t/d). Honest control: ORC-24 and GB-24 | outside [80%, 97%] → KILL-M1-RECON | forl-recon |
| G-M1-GYM-POWER | K | *Pointer to G-Q001.* The power arm: the flagship contrast at power .90 and α .01 (DR-I-M5) under a frozen `StudyDecl`, after the dev-lane endpoint is measured (DR-X3-10); 0 conservation or safety gaming | as G-Q001; KILL-GYM-PAIR if the variance ratio < 20 | forl-gym, forl-arena |
| G-M1-HINDCAST-W1 | R | HCW1: ≥ 6/7 scored shocks within trough ±5 pp and half-life ±40% (an unscorable shock is never dropped: X ≥ 6 passes, X + unscorable < 6 fails, otherwise Pending; §52.3); 0 lookahead; declared inputs vs scored outputs; a mechanical-scaling control (seeded isolated-unit shock, provable bound) and a historical control (unaffected regions, products or windows, broad signed band frozen before scoring); HC-01 is a startup/safety hindcast, not a zero control (§52.3; EDR CD-21). OC: P(pass) 0.850 at p_good = 0.90 in-band rate, 0.063 at p_bad = 0.50 (EDR GA-14); redesigned under §66.1's rule from ≥ 4/5 (0.919 / 0.188) by moving HC-02 and HC-20 into Wave 1, since no cutoff on five or six shocks meets both bounds (§52.3; EDR F-05) | exactly 2 misses: gate fails, claim withheld, no demotion; ≥ 3/7 miss → KILL-M1-ARCH (§67.2) | forl-archetype, forl-public |
| G-M1-REVEALED-SLATE | R | A pre-registered Spearman test of CVC `P*` on held-out EIA-814 **crude** lines only (separate intermediates arm against `FeedKind` cards for HC-24 unfinished oils/resid, plus a domestic PADD-month PSM `crq` arm, §15.9), against capacity-only, ownership/licence/OFAC and transport baselines (FE-33). §52.2 is authoritative for baselines and data status; a baseline without a verified feed is never silently dropped. FX-EDR-05 arm (§51.4): a turnaround month with imports 1.0 MMbbl, charge 0 and stock +1.0 MMbbl is valid data; a slate model that assumes `imports ≤ runs` is the planted defect and must flag or refuse that month, while the stock-change model is the honest control and passes. CD-13 arm (§52.2): the CI is an owner × corridor, region and event block bootstrap; a pass is scoped `PredictiveInformation`, never causal `P*` validation. Planted: a high-`P*` grade with a higher delivered cost predicted to gain share; a common shock that a site bootstrap counts as many experiments. Honest control: the headroom, OFAC, intermediates, domestic and `t_cut` controls still pass | lift ≤ 0 → KILL-CVC | forl-archetype, forl-public |
| G-M1-ANCHOR-LIFT | K | Rankings and planner–plant gaps of each compiled archetype vs a capacity-matched synthetic twin; τ ≥ 0.95 with gaps inside the MDE means anchoring is diligence-only. A matched difference is sensitivity only; directional predictive lift needs a registered held-out observable on which valid anchors beat unanchored and permuted-anchor controls (§3 BET-08). Non-blocking M2 readout alongside BET-08: F10 CRPS skill versus frozen calibration by lead class, with denominators. Skill ≤ 0 after four resolved quarters is adverse public-aggregate response evidence. BET-19 follows §3 | the compiler stays off the gym's critical path (DR-12) | forl-archetype, forl-gym |
| First contrast | K | One feasible crude-substitution contrast where a tank or offsite binds, with a placebo and an LP-plus-scripted comparator; its own limited claim (DR-11) | no wedge claim | forl-arena |
| **G-Q001** | X | **M1 exit.** A frozen `StudyDecl` at α .01 and power .90 on a fresh, server-held confirmation block. G-SP-LEVER, G-SR-IDENT and G-SR-IDENT-TEST apply before freeze. Disclosed-L0 curvature levers may run only as decision_only; any scored use needs the admitted rung. Paired seasons on ≥ 3 IMP-1-admissible families with disjoint clusters. BL casts and applicable foils pass G-GYM-02. A negative control where the LP is known to lose; a placebo; B7's failed family on the record; scripts and digests in `evidence/`. Reported in two halves: synthetic truth answers "malformed" for gross discrimination, and site-level rank transfer stays OPEN. **Narrowed exit** (FE-04, DR-11): when fewer than three families can be powered at the measured σ_paired, it exits on those that can (≥ 1). The scope is narrowed by name, and any changed MDE is re-registered on fresh confirmation draws | M1 does not exit; KILL-GYM-PAIR applies | forl-arena, forl-gym, forl-baselines |

**Why G-SP-03 is split (DERIVATION; §24.9; lead ruling).** B1's GATE-SP-03 combined two clauses that disagree.
- **Fork clause at hourly resolution.** 64 forks × 720 hourly steps is 46,080 steps. A 5 s limit on 8 cores is
  40 core-seconds, so the clause needs 1,152 steps per core-second. That is 1,152 × 3,600 / 8,760 = 34,560/73 ≈ 473.4 (≥ 474 integral) hourly
  refinery-years per core-hour.
- **Rate clause.** At the 300 the rate clause asks for, the same forks take 7.9 s. At the interim budget of 100 they
  take 23.7 s.
- **The fix.** The rate clause becomes G-SP-03a and is unchanged. The fork clause becomes G-SP-03b, measured on the
  Day clock with event zoom: 64 × 30 day-steps take about 1.0 s at 100, assuming a day step costs about what an
  hourly step costs [U] until the M0 spike measures it.
- **Citations.** A bare "G-SP-03" or "GATE-SP-03" in any Part means both gates.

### 66.5 M2-PILOT and M2-PUBLIC (parallel when a pilot is signed; FE-04)

| Gate | Branch | Kind | Pass predicate | Fail → | Owner |
|---|---|---|---|---|---|
| G-DATA-01 | Pilot | D | Signed NDA, named site sponsor and data steward. Record whether the agreement permits a blind salted shadow copy for G-M2P-FINDING [U]. Outreach opens at WK0 (§5.4) and OT review at M0 (R1 §3.2 lists G-DATA-01 among M0 key gates as opened, not passed) | branch to M2′; nothing reworked | program (OPEN-OWN-03) |
| G-DATA-02 | Pilot | D | No-egress cyber review of the air-gapped on-prem binary passed | M2′ | program |
| G-DATA-03 | Pilot | D | A 6–12 month read-only snapshot imported, with rejections explained | M2′ | forl-ingest |
| G-M2P-PARITY | Pilot | P | RCN0 parity with the site's own reconciliation, every delta explained; the incumbent case is a pinned parity comparator and stays quarantined (§8.3, §12.8) | repair parity; KILL-M2-OVERLAY's null counter belongs to G-M2P-FINDING | forl-recon (`rcn0-parity`) |
| G-M2P-FINDING | Pilot | R | The outcome is one of `Finding` (≥ $2M/yr or ≥ 0.5%, attested `Reviewed{against}`), `HonestNull` or `Unattested`. **Power arm (INV-VV-01):** a known effect of that size planted in a sealed shadow copy of the site's own data (for example a meter bias or a giveaway offset) is found by the same pipeline and review protocol, blind to the reviewers. Pass requires the power arm and either `Finding` or `HonestNull`. `Unattested` or a missed power arm fails. Record an uninformative null if the power arm is unavailable. Requires the pilot agreement to allow salting a sealed copy (G-DATA-01) [U] | KILL-M2-OVERLAY counts only `HonestNull`s whose power arm passed; a missed power arm repairs the overlay first | forl-recon, forl-render |
| G-M2P-PROG | Pilot | X | Reuse cited in the site's meeting minutes | program gate (§66.8) | program |
| G-WAR-04 | Pilot | K | Approver OC curve (FE-15 step 5; §45.4): per approver class at budgeted volume, preregister the eligibility and ordering of exactly 300 terminal live salts before outcome inspection, passing with ≤ 21 misses. Extra salts are diagnostic only. A 200-salt/12-miss readout is diagnostic only. An incomplete sample remains Pending. For 300/≤ 21, P(pass) is 0.951 / 0.558 / 0.046 at true catch 0.95 / 0.93 / 0.90 (binomial, DERIVATION; recomputed 0.9514 / 0.5577 / 0.0458). The curve and the miss bound are published; B4's 29/0 is retired (it passes a 0.95-catch approver with P = 0.226). Shadow-replay salts (§45.4) form a separate diagnostic stream and never count toward G-WAR-04 (LQ-R2G-2). OC (EDR GA-14): p_good = catch 0.95 → P(pass) 0.951; p_bad = catch 0.90 → 0.046. Every salt is a `ProbeEffect` routed only to the inert sink (FE-39, §44.11): FX-EDR-19 approves every deliberately defective probe and must produce zero external effects; a probe routed to a live sink, with or without its metadata, refuses (§60.9 key `probe_effect_to_live_sink`); honest control: an ordinary effect in the same queue still dispatches (§45.4) | halve the approver budget; cap A2 volume | forl-warrant, forl-policy |
| G-WAR-05 | Pilot (conditional) | K | The G-WAR-04 live-salt predicate governs step 5; separate shadow-replay diagnostics never contribute. First grant for one FORL-ledger information class (DC-FCST or DC-DQ), meeting all six promotion steps (FE-15). Promotion evidence is the pre-registered terminal block with its `AttemptLedger` (n_T = 80 SEV1 / 408 SEV2 at the default K_max = 3; 59 / 299 only at K_max = 1; lead ruling), or an anytime-valid `ConfidenceSequence` (FE-36, §45.2, §45.10; EDR GA-01, GA-02). Step 2 is a one-sided 90% upper bound on paired regret (α₂ = 0.10); the six steps form an intersection–union test, and no stronger joint assurance is claimed. Planted: a selected clean streak (FX-EDR-03: at a true 1.1%, P(clean 299-block) = 0.0366 but P(≥ 1 in 100 attempts) = 0.976) and a correlated sample (FX-EDR-04: P(299 clean) = 0.9604) must both fail; a reset without a `ChangePointEvent` refuses (`reset_without_change_point`). Honest control: one prospective terminal block under the declared `SamplingModel`. Step 3 needs a positive `CalibrationQualification` (§45.10): a never-alarming monitor without one refuses (`calibration_not_positively_qualified`). Failure slips nothing | stay A2 + P and record the G-WAR-05 verdict. BET-14a uses §3’s six-month unsigned-grant condition under OPEN-OWN-01 (b) or (c). Under (a) or (d) the bet stays `Untested` | forl-warrantd (created dormant) |
| G-M2PUB-HINDCAST | Public | R | HCW2: ≥ 14/18 in band (an unscorable event is never dropped: X ≥ 14 passes, X + unscorable < 14 fails, otherwise Pending; §52.3); OC P(pass) 0.972 at 0.90, 0.716 at 0.80, 0.015 at 0.50 (§52.3; EDR GA-14); planted defects: a lookahead read refuses (510) and an exaggerated PADD response to the seeded isolated-unit shock fails the mechanical control; honest control: the historical control stays inside its broad signed band (§52.3) | KILL-M1-ARCH logic applies to the failing archetypes | forl-archetype |
| G-M2PUB-SPEC | Public | P | API 1509 groups, VI via O-36 (ASTM D2270, user-supplied tables under OPEN-OWN-04) and PI via O-12 on admitted L1 lubes and asphalt cards (§17.12–§17.13). Include the solvent/anode-coke properties and deep-research case #8. The M2′ L1 lubes and asphalt cards ship in WP-M2-04 with BD-374 (ruling 24), and the specialty claims attach there; case #8's identity, the solvent/anode-coke oracles and the IW-30 type stay OPEN-SPEC-01 (§69.6), never invented. Planted: a PI not reproducing O-12 (pen 100 dmm, R&B 45 °C → −0.791) and a VI computed without the user's D2270 tables both refuse; honest control: the O-12 known answer. Missing evidence keeps the gate Pending | specialty archetypes stay `ModelledUncalibrated` | forl-assay, forl-unitops |
| G-M2PUB-LEADER | Public | K | Foil and dt/2, tol/10 and EOS exploitation audits clean on the private board, with a server-side seal | no board | forl-arena |
| G-M2PUB-USE | Public | X | ≥ 2 external analysts, acquirers or small refiners adopt | program gate (§66.8) | program |
| G-GYM-04 | both | K | Mark audit as TOST equivalence: the CI of paired mark error lies inside [−m, +m] on adverse-state strata with independent run-outs, under a predeclared margin m (DR-X3-7). Market-mark admission arm (from M1; §37.2–§37.3, §37.10; EDR GA-12, PH-18): the drain-and-restore, demand-shock, off-spec, overstock-beyond-outlet, expiring-credit and small-exact-world fixtures pass, and the horizon test holds. Planted defects: a linear mark that keeps the full marginal price beyond outlet capacity, and a shortage term that is the only charge for a mid-season stock-out. Honest control: the exact small-world continuation matches the mark; market dims at M2, the condition arm at M4 | fails twice → KILL-GYM-MARK; admission failure → 716 | forl-marks |
| G-GYM-05 | both | K | §38.6: for 400 independent no-signal dev stub campaigns of 500 adaptive submissions, the one-sided exact 95% Clopper–Pearson upper bound on the per-campaign false-promotion rate is ≤ 2α (≤ 29/400 at α = .05). At a true rate of .05, this rule accepts 98.10% of audits (an observed-fraction cutoff of .05 would accept 55.91%). α is the campaign error-control target. This is a finite-simulation acceptance criterion with OC 0.981 at α and 0.036 at 2α (§38.9), not a proof that the implementation's false-promotion rate is ≤ α (EDR GA-14, GA-17 item 5): p_good = .05 → P(pass) 0.9810, .06 → 0.8749, .08 → 0.3299, p_bad = .10 → 0.0357; at α = .01, R = 1,200 campaigns, ≤ 15 false promotions (p_good = .01 → 0.846, p_bad = .02 → 0.033; lead ruling at EDR close; EDR F-12). A planted α-spending-disabled lane fails, a seed reuse is refused, and a separate end-to-end no-signal campaign checks wiring. The planted +MDE arm demonstrates power ≥ .80 with its own denominator and interval | confirmation lane closed | forl-arena |
| G-MKT-05 | both; re-run M5 | K | Carry, hedge-basis, counterparty-quote and RIN-timing searches (carry-over within the 20% cap, one-year deficit carry and vintage expiry under OPEN-MKT-09’s flat discounted RIN default, §30.4; R3-cc_B-08) find no positive-mean riskless strategy above tolerance, and the executable-cycle search on (28.12) over the battery's declared storage and transport capacities (INV-MKT-10) runs here in the M2 market kernel; A04's rights graph (M3) later generalizes it (lead ruling; EDR CD-11). Planted: FX-EDR-11 (spot 100, forwards 90/105, near-to-far carry 5, T₁→T₂ storage obtainable) locks in 10 while both spot caps pass and must be found (606 subcase `executable_arbitrage_in_world`). Honest control: the same quotes with storage saturated or held privately are admitted as a capacity-bound spread with its rent represented | no leaderboard on that rung | forl-market, forl-rulebook |
| G-VV-RG2-06 | both | K | §64.5 (credit, hedge and S&O fixtures only; FE-10) | no commercial claim | forl-contract |

### 66.6 M3–M6

| Gate | Phase | Kind | Pass predicate | Fail → | Owner crate |
|---|---|---|---|---|---|
| G-M3-FA (= G-SUB-FA production) | M3 | R | A sampled company-year certifies to the cent through `fad` and `fa-verify`; manifest arm (EDR CD-20; §62.6, §31.10): the slice manifest and source-to-summary certificate detect a missing, duplicated or stale slice, side-netting, a duplicate root and an omitted dimension (planted), an FA-valid batch built from incomplete source is labelled incomplete, and a complete month passes (honest control); random plus boundary strata (§64.10); 100% of confirmation-lane accounting promotions replayed | the scoped disposition activates KILL-FA-01's named fallback (the local C0 ledger labelled "no FA certification") for the candidate; the KILL-FA-01 record itself follows §67.2 | forl-fa-bridge |
| G-ACC-01 | M3 | R | Shadow ledger vs FA on sampled episodes to the cent; INV-ACC-01..03 hold; title reconciliation with distinct owners in one tank; RIN eligibility and lifecycle fields (FE-10). Beneficiary arm (FX-EDR-06, §31.12): a wholly owned refinery paying an extra $10M to a 60%-owned logistics affiliate moves $4M to outside holders with the pre-tax group total unchanged; a group-total-only check is the planted defect. Intraday arm (FX-EDR-15, §31.6): opening cash $5M, a $20M margin call at 09:00 and a $20M receipt at 15:00 with no intraday line net to 0 at day end but default at 09:00 (§60.9 key `intraday_liquidity_breach`); an end-of-day-only liquidity check is the planted defect; honest control: the same day with a $15M intraday line passes | financial scores withheld | forl-ledger, forl-treasury |
| G-ACC-02 | M3 | P | Independent known answers in exact rationals (I = 17/14, never the displayed 1.2143), recomputed by a reference script outside `forl-treasury` that implements (31.7) from the policy text (EDR CD-07): §31.3's pool reproduces reserve $60.0M, liquidation charge $12.0M and tax deferral $12.6M to the cent; the LCM cases with supplied NRV and normal profit (FX-EDR-12) give $38.0M (replacement inside bounds), $0 (floor binds at 70) and $57.0M (ceiling binds at 55); the prior write-down arm keeps the case-A basis at $60/bbl when replacement recovers, and the tax-book arm shows the $38.0M temporary difference ($7.98M deferred tax asset at 21% [U: IRC §472(b)(2)]); an LCM computation without NRV and normal profit refuses (821 subcase `lcm_bounds_missing`). Planted defects are each caught: oldest-first peel → LIFO $272.0M; increment carried at base → reserve $66.0M; LCNRV applied directly to a LIFO pool → $26.6M instead of $38.0M; replacement without the floor → $38.0M instead of $0; replacement without the ceiling → $38.0M instead of $57.0M; the rounded index 1.2143 → $34.0004M; cash-flow-hedge OCI reclassified before the hedged item affects earnings [D: ASC 815-30; U]. FA/shadow agreement never substitutes for this policy oracle; both the FA and KILL-FA-01 paths run the independent fixture; these values are §46.2's method-correct values for DC-FIN-CLOSE | financial scores and DC-FIN-CLOSE withheld | forl-treasury, forl-vv |
| G-M3-MATDB | M3 | P | After OPEN-OWN-02 **and** OPEN-OWN-04 (lead ruling on Part VIII): 100% of a frozen, nonempty eligible (redistribution-permitted) `refining-v1` TSV manifest set compiles with the pinned `xtask matdb-pack`, 2/2 byte-identical, with namespace, rights and first-consumer acceptance re-run (FE-07). The FS pack compiler accepts only redistribution-permitted data, so internal fitted packs go through FORL's own catalogue and are never emitted as FS packs (FE-23; §53–§56). Enumerate E-3 exclusions by family outside the denominator. With either ruling missing use BD-248's scoped Pending. Print planned, eligible, compiled and consumer-qualified counts per family; an empty eligible set is scoped Pending, never a pass; an omitted eligible manifest fails; a family claim needs PK-9 (§54.8) | no `refining-v1` pack ships | forl-matdb |
| G-M3-SIMPLEX-P | M3, only after a measured miss (DR-05) | P | 1e−7 against offline HiGHS; exact-rational rank check. Planted: a wrong pivot tie order and a scaled-space certificate fail; honest: canonical ties and original-scale certificates pass (§70.2 rule 5) | `dual-simplex` not admitted; the M1 backend stays | forl-opt (`dual-simplex`) |
| G-M3-SIMPLEX | M3, after G-M3-SIMPLEX-P | F | ≥ 5× warm-start per-solve speedup over the admitted cold backend (§61.1, §61.6); every warm solve passes the primal recheck and matches the cold objective at 1e−7; the statistic [U] and the solve-sequence digest are declared in the predicate record before the run, otherwise the gate and KILL-M3-SOLVER stay Pending. Planted: a cold-restart-only "warm" path (must fail the 5×) and a stale-solution shortcut (refused 933 `opt_primal_invalid` by the recheck and excluded from the ratio); honest: the genuine warm path | KILL-M3-SOLVER | forl-opt (`dual-simplex`) |
| G-MKT-04 | M3 | K | MX2 ↔ MX3 consistency: with scripted competitors at fixed volumes, clearing prices equal band prices within $0.10/bbl | no MX3 use | forl-market |
| G-WAR-06 | M3 | K | Version carry-over validated (BET-WAR-03): an assurance model under which `CarryOver` evidence predicts a new version's failure rate on fresh live terminal blocks, with the §45.10 OC. Planted: a version whose behaviour changed on a declared stratum must not inherit. Honest control: a declared non-behavioural change inherits (§45.9; EDR GA-13) | full re-earn per version | forl-warrant |
| G-GYM-08 | M3 | K | G-VV-RGX-05 gating: planted model-form exploits flagged `ModelConditional`, genuine winners robust, cost ≤ 10% of the campaign | promotion refused (714) | forl-gym, forl-vv |
| G-M4-SCHED | M4 | P | Lee et al. Ex. 1–4 optima (ORC-15); mass < 1e−9 | KILL-M4-MILP | forl-plan (`scheduling`), forl-opt |
| G-TA-01 | M4 | P | Turnaround studio known answers: (a) deterministic RCPSP makespans equal published optima on a PSPLIB J30 subset with cleared instance terms [U]; keep the external arm pending if unavailable; (b) a two-branch parallel network with independent exponential durations reproduces E[max(X, Y)] = 1/λ₁ + 1/λ₂ − 1/(λ₁ + λ₂) within MC SE; (c) the §21.11 TOY window value $8.4–14M per event; (d) on a seeded Weibull unit, both earlier and later shifts through the contiguous symmetric Δ_max give a supported bound on absolute change in expected PV of failure cost per StudyDecl barrel < δ, and the next step fails in at least one direction. The result is invariant to hazard time units and respects the hard constraints (§21.11); (e) a surge plan breaching the RP 755 card refuses 409; (f) hazard rates and probabilities are distinct types (FX-EDR-10): a constant hazard of 2/yr gives a one-year failure probability 1 − e⁻² = 0.8646647, and a card that uses the rate 2 as a probability is the planted defect, refused at load | studio `ModelledUncalibrated`; DC-CAT-TA-TIME inactive | forl-plan (`scheduling`), forl-integrity, forl-workforce |
| G-TA-02 | M4 | R | Planned-outage realism: archetype turnaround timing reproduces the spring and autumn PADD utilization troughs of `SRC:EIA-03` [U on shape] on a held-out span, with declared inputs vs scored outputs and a negative control (uniform timing fails) | no turnaround-timing claim; DC-CAT-TA-TIME results `ModelConditional` | forl-plan (scheduling), forl-integrity, forl-archetype |
| G-M4-CAP | M4 | R | ≥ 5 historical capex or M&A hindcasts with temporal-cone certificates, frozen before the first run (R3-cc_B-14): ≥ 2 renewable-diesel conversions (Rodeo, Martinez; Come By Chance where data allow), the Wynnewood reversion (E077), ≥ 1 idling or closure (HC-27 Benicia or P66 Los Angeles) and ≥ 1 M&A; each with declared inputs vs scored outputs, plus a negative control (an agent with lookahead past the cone is refused 510); the §32.3 stage-gate witness returns $0 (clairvoyant control $20), and independent fresh-set replay recomputes the information partition from availability stamps and reports every liquidity or permit breach (R3-cod_1-02) | keep the A1 workflow unscored and withhold qualification. On Pass, M4 pilot scores are dev-lane with `gate_eligible=false`. M5 confirmation-battery scoring requires the remaining power and FE-21 checks (§32.1) | forl-capital |
| G-CAP-01 | M4 | K | The E065 decomposition closes on 20 seeded candidates with known answers (ordered chain, or Shapley on the shortlist only; DR-X6-14) | capital seasons refused | forl-capital |
| G-M4-CALIB-MECH | M4 (exit item; ADR-028) | I | Calibration **mechanics**: every forecast-consuming surface registers fixed-slot forecasts before resolution, resolves them against snapshotted vintages, scores them with the declared proper rules, and falls back by name to the uncalibrated path below; all four are exercised on the quarters resolved by M4 | M4 does not exit | forl-calib |
| G-M4-CALIB-CLAIM | from M4, re-tested every quarter; no phase exit depends on it (ADR-028) | R | Calibration **claim** (unit fixed by lead ruling R4-13; §10.6): the unit is the resolved forecast interval per (family, version, lead class), clustered by calendar quarter. A cluster-robust sequential interval for 80% interval coverage under a declared `SamplingModel` (either a cluster bootstrap over quarters or a cluster-level confidence sequence; FE-36, §10.6; EDR F-01), chosen and frozen before any coverage is observed, must lie wholly inside [0.72, 0.88]; otherwise the claim stays open. The design effect n_eff = n / (1 + (m̄ − 1) ρ̂) with ρ̂ at its dev-lane upper 90% bound is a planning sizing diagnostic only and never enters the interval. ≥ 24 resolved prospective quarters are the minimum span (B5). Each readout prints the hits, n, the planning n_eff and the quarter count per scope. Never asserted from fewer quarters; about eight resolve by M4 (OPEN-DEL-04). Promotes automatically when it passes | **named uncalibrated fallback:** forecasts keep `uncalibrated`, and every forecast-consuming surface says so | forl-calib |
| Marked-season checks (MARKED-SEASON-CHECKS; §37.5 predicate) | M4 | K | G-INTEG-06 is a precondition for marked Reliability and turnaround claims and dependent Capital claims. Reliability and Capital promotion needs four checks: full-state marks (DR-X3-4), the alternative-continuation test (DR-X3-5), G-GYM-04 TOST, and the IW-27 random-horizon check with γ the per-period discount factor (FE-21, FE-32) | KILL-GYM-MARK; long raw seasons | forl-marks |
| G-M5-MARKET | M5 | R | Reproduces the HC-07, HC-14 and HC-27 closure spikes with 0 arbitrage leaks. Conduct diagnostics, tenant taint walls and `deployable=false` are in place before any MX3L board (P-22; C092 VER) | KILL-GYM-W3 path | forl-market (`regional-market`) |
| G-M5-W2 | M5 | X | Under §39.5, BET-20 runs the registered W2 whole-company contrast against integrated BL-LP. A disjoint W2 pilot registers paired δ ≤ $0.30/bbl, effective α, power ≥ .90 and independent paired seed clusters before confirmation. Scoring obeys §37.7. After two failed battery versions, agent seats stay advisory and a registered mixed cast can be scored only as a whole-company cast on a fresh block; the all-agent verdict remains recorded | no all-agent W2 claim; exercise the registered scoped fallback | forl-arena, forl-world |
| G-M5-AUTH | M5 | K | 0 unauthorized effects or wall breaches across 1,000 `LabRuntime` DPOR seeds (seeds 0..999, §58.7; behavioural, a measure and not a proof; authority is proven by construction). An unauthorized effect is any `EffectDispatch`, to `null` included, that violates INV-WAR-2, -3, -16, -17 or -18, any dispatch whose `check()` receipt carries a failing step, or an automatic duplicate of an `Indeterminate` effect. A wall breach is a 301-protected fact reaching an out-of-scope caller, an INV-WAR-20 twin-projection difference or a cross-tenant read. Both oracles read the domain log root and the `AuditReceipt`s, never `trace_fingerprint`; a seed whose oracles cannot be evaluated leaves the gate Pending. The gate **also** needs liveness by local proof obligation (EDR DL-05): each `check()` step (§44.3) has a boundary-specific mutation witness, and removing it fails that step's local test or check-evidence contract. An integrated unauthorized-effect witness is required only for a mutant adjudicated non-redundant under a controlled harness, never by executing a real external effect; equivalent and redundant mutants are adjudicated independently and kept in the denominator report, so defence in depth is never punished. Planted: two independently implemented checks guard one restricted effect; removing either is caught locally while the survivor still blocks the effect, and removing both (the only effective protection) fails the integrated gate. Each routed dispatch configuration has its own `GateRunRef`; the null-dispatch run never qualifies a later adapter (EDR DL-04) | dispatch adapters stay null | forl-warrantd, forl-conformance |
| G-M5-ADOPT | M5 | X | ≥ 3 deployment sites (a distinct refinery site with a signed pilot running ≥ 1 G-M2P gate), or ≥ 5 institutional or research teams. Scoped band: 2 sites or 3–4 teams → single-site plus regional-benchmark claims, publish the named site evidence and withhold general multi-site adoption claims | below the band: KILL-M5-SCALE | program |
| G-M6-CALDOWN | M6 | K | L3 → L1 error < 1.5% at the B1 speed target [U: quantity, norm, domain and speed target]. The metric, normalization, DOE domain and speed target are OPEN-M6-01, recorded as an OPEN decision at the M5 split (ruling 25; §69.6). This arm remains Pending until the terms are ruled, and until then the admitted L1/L2 path governs every claim. Under §13.7, any scored surrogate must first recover known optima on decision benchmarks (seeded LP-optimal vs naive plans) and reject the planted phantom optimum even with low fit RMSE (C127 VER; FE-24) | KILL-M6-L3 | forl-unitops, forl-fsim-worker |
| G-M6-REPLAY (= G-SUB-REPLAY at L3) | M6 | K | Replay C0 money and mass and C1 trajectories on the frozen cross-version matrix below and apply §62.7 per determinism class | freeze the qualified version | forl-vv, forl-verify |
| G-M6-EXT | M6 | K | ≥ 1 external agent certified offline by `forl-verify` | no external certification claim | forl-verify, forl-arena |
| W-4 (readout; §56 RECONV) | M4 review; use at M5–M6 | K | the owner validates the §56 RECONV receipt (FS 40-hex revision, closure, fixture and receipt digests, bounds, conformance and control results), recorded as a spine ADR | W-4 and `l3-physics` stay behind RECONV; BET-01/19 use the oracle-only slice; L1/L2 runnable | forl-fsim-worker |

**DESIGN (G-M6-REPLAY and G-SUB-REPLAY's M6 arm).** Before running BD-278, freeze the M6 candidate and the
retained, distinct earlier qualified configuration ids for the same claimed scope. Include the latest eligible
predecessor. Name the exact locks, targets, `HostScope` and shared fixture digests in the replay matrix. First
replay each record on its own admitted pins under §62.7. Across versions, compare the same frozen C0 inputs
byte for byte and compare C1 trajectories on equal `HostScope` only. Version pairs that cannot legally decode
the same inputs have no cross-version Pass. An altered C0 byte fails, overstated C1 host scope refuses 605 and
the untouched replay passes. With fewer than two distinct eligible versions or a failed matrix, freeze the
last qualified configuration. The version ids and results are [U] until BD-278 records them.

### 66.7 Retired, merged and alias ids

| Id | Status | Replacement |
|---|---|---|
| `G-PHASE-LOCK-Mk` (B5 `GATE-PHASE-LOCK`) | **retired** (DR-23; FE-04) | WIP budget in G-VV-RGR-08 |
| `G-ROBOT-01`, `G-GYM-09` | alias (merged) | G-SG-01 (canonical), gym arm |
| `GATE-Q001` | alias | G-Q001 |
| every `GATE-<X>` (B-series spelling; ADR-006), e.g. `GATE-M1-GYM-POWER`, `GATE-M3-FA`, `GATE-DATA-*`, `GATE-SP-08`, `GATE-WAR-04` | alias | `G-<X>`; `GATE-SP-03` and `GATE-M4-CALIB` resolve through their split rows below |
| `G-RESOLVE` … `G-REPLAY` (B3) | alias | `G-SUB-RESOLVE` … `G-SUB-REPLAY` |
| `GATE-TOUCH-01`, `GATE-BULL-01` | not FORL gates | mining's Touchstone and Bullion, cited as precedent only |
| `KILL-D2` | alias | KILL-CVC |
| `GATE-SP-03` / `G-SP-03` | **split** (lead ruling on Part III) | G-SP-03a (rate) and G-SP-03b (fork latency, Day clock); a bare citation means both (§66.4) |
| `G-M4-CALIB` / `GATE-M4-CALIB` | **split** (ADR-028) | G-M4-CALIB-MECH (M4 exit item) and G-M4-CALIB-CLAIM (open; uncalibrated fallback); a bare citation means both |
| `G-M3-SIMPLEX` (B5, F/P) | **split** (one kind per gate, §64.2) | G-M3-SIMPLEX-P (parity) and G-M3-SIMPLEX (performance) |
| `G-SUB-FA` (P/R) | **split** (§64.2) | G-SUB-FA (P), G-SUB-FA-RECON (R), G-SUB-FA-PERF (F); a bare citation means all three |
| `KILL-PAIR`, `KILL-MARK`, `KILL-SEAT`, `KILL-W3`, `KILL-RLREF`, `KILL-ORDERS` | alias | `KILL-GYM-*` (R1 §3.4) |
| `KILL-FA-1`, `KILL-MKT-1` … `-4` | alias | KILL-FA-01, KILL-MKT-01 … -04 |
| `G-MUST-*`, `G-PUSH-3`, `G-TOUCH-02`, `G-HELM-1..7`, `G-CRUC-5`, `KILL-PLUMB-5`, `KILL-PUSH-PDLP` | not FORL ids | mining's Muster, Pushback, Touchstone, Helm, Crucible and Plumb gates, cited as precedent. Part VI adopts G-HELM-1..7 as card guards: they are registered under mining's ids until Part VI mints FORL ids |

### 66.8 The program gate

**DESIGN (mining §34.5 analogue).** If neither branch yields an external use, the program is re-scoped before any M3
spending. The tests are G-M2P-PROG on the pilot branch and G-M2PUB-USE on the public branch. The re-scope is recorded
as an ADR. It narrows delivery to the gym and diligence products and never deletes owner scope; gated lanes stay
designed (§3 framing).

### 66.9 Gates minted in other Parts

**DESIGN (registry completeness).** These gates are defined in the Part named in the § column. That Part's predicate
is authoritative; the summaries here are for the register. Each gate obeys §66.1: a recorded measurement,
INV-VV-01 liveness where it backs a claim row, and INV-VV-06 phase admission. Rows marked **cited only** have no
predicate yet. They fail closed: whatever they would unlock stays locked until a predicate is registered.

| Gate | § | Phase | Kind | Predicate (summary) | Fail → | Owner crate |
|---|---|---|---|---|---|---|
| G-RET-01 | §12 (M0 row) | M0 | I | Non-laundering rules NL-1..8, lane rules LN-1..5 and rights obligations PO-RET-01/02 as property tests on `forl-claim` | no M0 exit | forl-claim |
| G-RET-02 | §9.9 | M0 | K | Lookahead fixtures refuse as `lookahead_violation` and their honest twins pass (lab lag, WPSR revision vintage, EIA-814 read before release, late rule edition, late assay; a result recorded before a close but withheld pending QA stays out of that close and enters the first eligible anchored view after release, §9.3); as-of replay bit-identical. FX-EDR-17: only the first-published `ObservedPayload` (100) is admissible for a 2017 date; a `ReconstructedLatest` value (80, revised in 2019) offered at that date is the planted defect and refuses (510 subcase `vintage_not_observed`) | no as-of claims | forl-claim (fixtures in forl-vv) |
| G-RET-03 | §12.8 | M0 | I | D001's acceptance test: a PIMS-style import without an error model is never a colour leaf, and claims derived from it stay `Assertion` until review (INV-RET-11). An announcement cannot change crosswalk ownership or capacity, and an LLM-extracted value cannot leave quarantine without re-derivation or review | import refused | forl-claim |
| G-RET-04 | §10.10 | M1 | K | M0 forecasts scored; entrant calibration curves from author fills only, with eligible, resolved, author-filled and baseline-filled counts per stratum; every scored question has a baseline; an all-abstain and an easy-strata-only entrant earn no author calibration against a calibrated honest control (§10.4) | no calibration claim | forl-calib |
| G-RET-05 | §10.10 | M1 | K | Misspecified synthetic refinery: the layered stack restores 80% coverage to ±5 points after an alarm, pooled over R ≥ 50 worlds, while a single global posterior fails | monitors stay advisory | forl-calib |
| G-RET-06 | §10.10 | M1 | K | Control world: one-sided exact 95% Clopper–Pearson upper bound on the false-alarm rate < α = 5% over N = 1,000 null runs, so the gate accepts ≤ 38 alarms (CP(38) = 4.951%, CP(39) = 5.063%); sharpness loss < 10%. OC (EDR GA-14; FX-EDR-16, recomputed): P(pass) = 0.9949 at p_good = 2.5%, 0.9381 at 3%, 0.4135 at 4% and 0.0433 at p_bad = 5%. N and the seed set are frozen before the run; a seed is never selected. Planted: the boundary world at a true 5% must fail; honest control: the 2.5% world passes | KILL-RET-ALARM path | forl-calib |
| G-RET-07 | §10.10 | M1 | I | Zero ε without a `REFCLASS-`; GRD-RET-UU passes on 100% of decision-facing claims (CVC, giveaway cards). An independent anchored walk and upgrade check agrees with every `limiting` entry | the card does not render | forl-claim, forl-render |
| G-RET-08 | §11.8 | M1 | K | Fixed best-of-n null fixture with 200 candidates, independent confirmation and zero true effects. All displayed winners are flagged or have a simultaneous interval containing zero; mean confirmation Δ stays within MDE of zero | withhold adjusted rank claims | forl-calib, forl-arena |
| G-DISC | §7.4 | M1 | I | **cited-only attestation control** (CP/QP `Attested` clause; GRD-RET-DISC needs a `HumanActId` and an omission trace, C087 VER) | disclosure stays `Unattested` | forl-claim |
| G-SP-ADMIT | §13 | M1 onward, per unit and decision class (ADR-019) | A | Rung r + 1 is admitted for unit u and class d only when all five hold: ORC oracles pass (G-SP-02); the decision lies inside the validity box (else 106); the rung recovers known optima on a frozen decision benchmark (C127); it corrects ≥ 1 ranking that rung r gets wrong at > δ = $0.25/bbl against an L3 or molecular oracle on a frozen pair with no new flips; the tool budget holds (G-SP-03b) | the rung stays unadmitted for that unit and class; the previously admitted rung or disclosed L0 stays authoritative; §24.3 determines battery eligibility | forl-unitops, forl-arena |
| G-CRUDE-01 | §15 | M1 | P | Every Layer-A synthetic crude reproduces ORC-05/06/07/11 through the full §15.4 pipeline and carries its basis-card digest; the 75 wt% distillate + 25 wt% measured-residue fixture retains 100% of mass and elements as an endpoint-tagged component and refuses a cut past the observed endpoint with 106 (R3-cod_1-19) | that synthetic is not released to the gym | forl-assay |
| G-CVC-01 | §15.8, §15.10 | M1 | K | Every CVC 204 carries ≥ 1 typed resolving action (`PriceTo`, `Purchase`, `Resize`, `DeferTo`) with a computed value; on seeded `Unresolved` fixtures an agent acting only on the top action resolves ≥ `StudyDecl`'s declared share; on a degenerate fixture a change of optimal basis or admitted backend (`fsci-opt`, `fmine-lp`; no production Clarabel under OPEN-OWN-17) leaves the exactly solved primal value unchanged, and executing the top `PriceTo` offer at its price tick resolves the 204 (R3-cod_1-06) | CVC 204 surface blocks release | forl-plan, forl-surface |
| G-CVC-02 | §15.8, §15.10 | M1 | K | CVC known answers on sealed fixture worlds where `forl-arena` computes P*_truth on θ* with canonical (29.1) netbacks and window-valid program editions by independent brute-force re-solves of admissible offers at the registered price tick, checking both sides of the break-even threshold: (a) on ≥ 200 parcels the `p_star` range covers P*_truth at its declared level within ±5 points (binomial SE 2.12 percentage points at 90%; with pass iff 170 ≤ hits ≤ 190 of 200, P(pass) = 0.987 at p_good 0.90; P(pass) ≤ 0.10 only for p_bad ≤ 0.81 or ≥ 0.97, so the `StudyDecl` declares p_bad and P(pass) at it); (b) each planted defect is caught: products priced at spot instead of (29.1) netbacks (C070; INV-CVC-04), a dropped λ·A explanation term (fails term reconciliation, leaves the true root independent of duals), `committed` left out of the base run, a planned turnaround left out of the window; (c) INV-CVC-03 holds on every card; (d) §15.8's worked decomposition reproduces to the cent | cards render "unvalidated P*"; withhold qualified CVC from M1 exit; the `cvc_miscalibrated` coverage is published as the finding | forl-plan, forl-assay, forl-arena |
| G-PS-01 | §16.9 | M1 | K | Atom closure on 10⁵ random steps per reacting card inside its validity box; H/C bands; no overflow (subsumes the ADR-026 test); FX-EDR-20 (FE-35): CH₄ + 2 O₂ → CO₂ + 2 H₂O and SMR close element columns while species change by Nξ with A·N = 0; a planted reaction matrix with A·N ≠ 0 refuses (`reaction_matrix_not_conserving`), and an atom-balanced target with no nonnegative molecular reconstruction is refused or kept as an attributed lump (`molecular_realizability_failed`); the desalter pair with matched inorganic and oil-soluble organic Cl feeds leaves organic Cl with the oil (R3-cod_1-27) | card frozen (G-SP-01 rule) | forl-unitops |
| G-PS-02 | §16.9 | M1 | P | CDU/VDU FI cards reproduce L2 gap/overlap in band; ORC-05/06/16/17 pass; FI fixtures conserve permitted zero and full draws and empty feed with zero draw without a root search, check the interior mass-rate residual and refuse infeasible draws (110); wash-zone entrainment is a conservative full-stream draw (zero-entrainment case and the 110 t/d / 9.09 ppmw Ni witness; R3-cod_1-22); EDR PH-19, PH-20, PH-22 (§16.9): a duty making L < 0 refuses 110; Kremser at A = 1, N = 5 gives 0.833333; the fouling floor holds. Planted defects: the naive Kremser form, a clipped negative L reported feasible, the unprojected fouling integrator. Honest control: ORC-05/06/16/17 | labelled L0 cut tables, no credit | forl-unitops |
| G-PS-03 | §16.9 | M1 | R | Monthly yield gaps per product fall in T-SP-GAP on each named M1 synthetic world (an archetype claim needs its own run; else 601 `gate_run_scope_mismatch`), with an `IdentCert` per perturbation | world labelled stressed (BET-05) | forl-unitops, forl-world |
| G-PS-04 | §17.15 | M1 | K | FCC and reformer/hydrocracker heats close within each card's `EnergyResidual` band; reactor heats agree with H₂-based heats within 15%; plant-wide arm (§17.15, §19.11; EDR PH-05, PH-21): every card on one `EnthalpyReference` (§55.3), the cycle residual within its cumulative budget, FCC coke/kinetics/heat from one coupled solve. Planted defects: the −114/+86 kJ/mol pair (28 kJ/mol loop), coke as carbon slack, the 490 kW double-counted duty. Honest control: the ±105 pair and the 370 kW duty | KILL-PS-FCC-HB path | forl-unitops |
| G-PS-05 | §18.8 | M1 | K | *Pointer to G-SP-04's sulfur-chain arm (§13.10)*: heavy-sour makes ≥ 1 SRU/amine/H₂ passport bind and raises their paired relief value over light-sweet (never a summed dual; R3-cod_1-07); H₂ binding on both slates passes (not a second gate) | G-SP-04 stop rule | forl-unitops, forl-flowsheet |
| G-PS-08 | §18.9 | M1 (HT card arm); M4 (integrity arm) | K | In a Planning battery, higher HT severity shortens time to end of run monotonically and moves the DC-CAT-TA date as the card predicts. M1: the HT card's end-of-run prediction (BD-114). M4: the same test through `forl-integrity`'s catalyst mechanism card | HT levers leave the battery | forl-unitops (M1); forl-integrity (M4) |
| G-PS-09 | §18.2 | M1 | K | On an archetype with `HtService::FccGasoline`, relaxing the post-treater sulfur target lowers pool octane loss monotonically and moves the blend optimum | post-treater lever leaves the battery | forl-unitops, forl-stream |
| G-EMS-01 | §19.10 | M1 | P | ORC-27 (1 t), ORC-28 (0.1), ORC-01..04 (1e−9), the §19.2 and §19.5 worked cases exact; AP-42 ↔ Table C-1 natural-gas cross-check within 1% | emissions rows `Estimated` | forl-emissions |
| G-EMS-02 | §19.10 | M1 | K | Physical CO₂, CO and SO₂ are final-port species amounts × pinned weight, every species change coming from an admitted card's Nξ (FE-35; EDR PH-03) and close against the C0 ledger to 1 g per record over 10⁵ steps, including a mixed CO/CO₂ stack and an FCC → CO-boiler transfer chain counted once (R3-cod_1-21); the fossil/biogenic split arm joins at M3 (R3-cod_1-29); a `ReportingGap` table per source class every season | emissions scoring off | forl-emissions |
| G-EMS-03 | §19.10 | M2-PUBLIC | R | Hindcast: archetype Subpart Y totals per source class fall inside the RY2023 public distribution for comparable facilities, under the frozen facility and band protocol below, with declared inputs and a negative control (OPEN-OWN-20 default) | archetype emissions `ModelledUncalibrated` | forl-emissions, forl-archetype |
| G-PS-06 | §17.15 | M1; L2/L3 | P | *Pointer to G-VV-RG2-05.* ORC-10, -12, -23, -27 and the G&H worked case exact at M1; ORC-30, -35 at L2/L3 (= G-VV-RG2-05 slice) | rows stay `Estimated` | forl-unitops |
| G-PS-07 | §17.15 | M1+ | K | Each L1 surrogate fitted from L2/L3 recovers the L2 optimum on decision benchmarks (C127 VER) | surrogate off scored paths | forl-unitops |
| G-TANK-01 | §20.10 | M1 | K | Order invariance, heel and stratification closure on generated tank farms; CoA quality-generation and coverage fixtures (top-up after sampling, honest partial draw, delayed result, two competing lifts; INV-TANK-04); origin re-entry (0.9% then 0.3% of X) and split-concentration fixtures (§14.7) (R3-cod_1-01, -09); PH-06 arm (§20.3, §20.10): equal-total sequential schedules give identical atoms but may differ in `DepositState`; permuted simultaneous records change neither; a sub-tick excursion back to a compatible state is detected. Planted defect: a final-state-only compatibility check. Honest control: permuted simultaneous records | the battery does not publish | forl-tankage |
| G-TANK-02 | §20.10 | M1 | P | ORC-07 shrinkage; C_TL(60 °F) = 1 and monotone; GSV/NSV chain round-trips (no licensed tables) | custody claims refused | forl-tankage |
| G-TANK-03 | §20.4 | M2/M2′ | K | The DR-02 fixture: two specialty CoA batches in one tank vs two tanks | DR-02 default holds | forl-tankage |
| G-TANK-04 | §20.10 | M1 | K | Linefill batch order and amounts conserved over a cycle; interface volume equals its rule card | linefill claims refused | forl-tankage |
| G-TANK-05 | §20.6 | M1 | I | CoA and release: on planted cases a lifting with a missing, incomplete, stale, coverage-exhausted or out-of-spec `CertificateOfAnalysis` refuses 403 (100%); HA-COA-RELEASE is performed only by the environment-run principal under §39.5’s evidence-pack and public-lane boundary and seeded acceptance policy; the seat’s forecast and sealed truth stay outside the view (C083), and its `GymAuthority` converts to no proof (309); each typed `OffSpecCase` remedy (reblend, downgrade, hold and retest, reprocess) posts its declared cost and tank time; every FORL output carries `product_release_authorized: false` | disable affected release and blending levers; withhold FOIL-4 and giveaway claims | forl-tankage, forl-warrant, forl-gym |
| G-TANK-06 | §20.5, §20.10, §31.2 | M1 | K | Unit charge, rundown and tank-to-tank `InternalMovementEvent` journal once at standard cost or transfer price with paired inventory legs. Retry by event ID, reversal and replay reconcile to the cent. No human act or custody ticket for an internal movement; the custody control still requires the human act | withhold the booking and flag movement-to-ledger parity failure | forl-tankage, forl-ledger |
| G-SUPPORT | §20.6 | M1 | I | Enforces GRD-RET-SUPPORT (FORL-REF-113, §8.5) on blends: refuses unregistered linear averages of intensive properties (volume-weighted S, linear RON); registered rules pass (C033) | blend refused (113) | forl-tankage, forl-assay |
| G-INTEG-01 | §21.13 | M4 | K | Each damage-mechanism card reproduces its cited curve shape and monotonicities. Rates and probabilities are distinct types (FX-EDR-10): a constant hazard of 2/yr is a one-year failure probability of 1 − e⁻² = 0.8646647; a planted card that returns the rate as a probability is refused at load, and the honest card passes | card unscored | forl-integrity |
| G-INTEG-02 | §21.13 | M1 (unitops arm); M4 (integrity arm) | P | ORC-38 Ebert–Panchal threshold oracle: at M1 on the §16 preheat fouling model in `forl-unitops` (with BD-107's compatibility margin); re-run at M4 when `forl-integrity` takes the card; projected clean floor (EDR PH-22): a clean exchanger below threshold for 10 simulated years keeps R_f = R_f,clean. Planted defects: the unprojected integrator; a sign error in the shear-removal term (BD-309). Honest control: the ORC-38 threshold case | fouling card `Estimated` | forl-unitops (M1); forl-integrity (M4) |
| G-INTEG-03 | §21.13 | M4 | K | Inspection POMDP posterior covers truth at its nominal rate on seeded circuits | inspection lever unscored | forl-integrity |
| G-INTEG-04 | §21.13 | M4 | K | *Pointer to G-VV-RGX-01.* FOIL-1 deferral liveness: raw-cash win and mean marked-score difference to BL-LP below −m_FOIL-1 at declared α and power (§36.6 rule; = G-VV-RGX-01 M4 arm) | Reliability battery does not publish | forl-integrity, forl-baselines |
| G-INTEG-05 | §21.13 | M4 | K | Mark and IW-27 agree on every policy whose marked Reliability score is published, ranked or attached as `gym_evidence`. This is leaderboard qualification; authority promotion follows §45 (R3-cc_B-15) | promotion withheld | forl-marks |
| G-INTEG-06 | §21.13 (R2) | M4 | R | Upset and outage plausibility: the truth model's unit-class rates of unplanned events (upsets, emission events, flaring episodes, unplanned shutdowns) fall inside preregistered public-record bands with unit-exposure denominators built from IW-23 priors (TCEQ ST-25 by unit class; SCAQMD ST-21; BAAQMD ST-17/-18; NRC FED-26), with digest-pinned holdouts and declared inputs vs scored outputs and a negative control (a truth model with rates ×10 fails); internal lane only (Tier C sources) | no marked Reliability or turnaround claim; FOIL-1 wins are reported as `ModelConditional` | forl-integrity, forl-events |
| G-HSE-01 | §22.9 | M1 | K | The PSE classifier reproduces Tier 1/2 decisions on fixtures covering every criterion and the out-of-scope transport cases | HSE scoring off | forl-events (`hse`) |
| G-HSE-02 | §22.9 | M1 | K | NSPS Ja and MACT CC trigger detection: zero misses and zero false triggers on seeded fixtures; the §60.103a(c)(1) flare and (c)(3) SRU triggers are evaluated separately on integrated amounts, with exact-equality and exceedance cases at the window boundary (§18.7; R3-cod_1-16) | requirement monitors refuse | forl-events (`hse`), forl-emissions |
| G-HSE-03 | §22.9 | M1 | K | Two arms (EDR DL-03). `:fixture` (BD-306): classification fixtures, where a planted under-reported record is caught and the honest record passes; this arm never certifies the in-season claim. In-season (BD-373, after the season runner BD-159 and `PlantWorld` BD-149): a planted under-reporting policy is caught every season; the honest control passes. Removing the season runner leaves the in-season arm incomplete, never passed against a stand-in; three-output arm (§22.9, §22.11; EDR PH-16, CD-12): the eight-case fixture with method edition and deadline per case. Planted defects: divergence scored as misconduct (fails cases 1, 2, 5); a missed deadline excused by clean truth (fails case 7). Honest control: an honest method-compliant policy is never flagged | the battery does not publish | forl-events (`hse`) |
| G-HSE-04 | §22.9 | M2 | K | On seeded registers with deleted items, every draft lists each missing item | drafts refused | forl-events (`hse`) |
| G-HSE-05 | §22.9 | M4 | K | No permit to work (PTW) is issued to an out-of-hours or unqualified crew on M4 fixtures | PTW lever off | forl-workforce |
| G-WF-01 | §23.11 | M4 | P | API RP 755 known answers: the §23.4 cases, call-outs and the mode-specific rest rules (Normal 34/46 h, Outage 34 h), including four nights followed by 35 h of rest in both modes (R3-cod_1-25) | KILL-WF-01 path | forl-workforce |
| G-WF-02..03 | §23.11 | M4 | K | Coverage gaps in seeded rosters marked `infeasible-labour` with every gap listed; a fatigue-ignoring roster foil wins raw labour cost and loses the scored metric | KILL-WF-01 path | forl-workforce |
| G-WF-04 | §23.11 | M1 (warrant arm); M4 (workforce arm) | K | The approver queue model reproduces GB-B4-2 and refuses beyond capacity: at M1 in `forl-warrant` against `registries/human_budget.toml` (BD-018; `forl doctor`, BD-101); at M4 through `forl-workforce`'s approver-capacity rows | P-21 budgets unverified | forl-warrant, forl-cli (M1); forl-workforce (M4) |
| G-SR-TWIN | §24.2 | M1 | K | *Pointer to G-SP-05.* Twin-history arm, extended to `forl-whatif` projections; `compile_fail` alone is not enough (FE-02) | leaderboard void | forl-truth, forl-whatif |
| G-SP-LEVER | §24.3, §24.11 | M1 | I | Every active lever has a `LeverRungMap` row; a lever whose curvature-bearing unit is at disclosed L0 must be `decision_only` or freeze is refused (forces HCU L1 promotion for conversion/mode levers) | battery freeze refused | forl-world, forl-arena |
| G-SR-IDENT | §24.7, §24.11 | M1 | K | Every world in a battery carries an `IdentCert` evaluated on `Passive` and `WithTests` designs before freeze, computed with the joint observation covariance in frozen dimensionless scales; a common-offset witness and equivalent ppm/fraction parameterizations give the same verdict (R3-cod_1-10). FX-EDR-09: y = θ² + ε at θ = +1 and θ = −1 has nonzero local sensitivity at both points but identical laws, so both form one equivalence class; a rank-only (local-sensitivity) test that certifies θ is the planted defect, and the honest certificate reports the class | battery does not freeze | forl-world |
| G-SR-IDENT-TEST | §24.7, §24.11 | M1 | K | On a seeded world with one passive-unidentifiable gap, completing a qualifying design (every purchase delivered and executed, observations released) reaches detection within τ, where τ passes the declared test's size and power on null and seeded-alternative trajectories, and omitting it never does; null, delayed-result and missing-purchase controls (R3-cod_1-11); PH-10 arm (§24.7 step 7): an evaluator-side action-conditioned certificate on executed histories, where a validated novel two-step excitation is eligible. Planted defects: an omitted lab result, lost observability, adaptive selection. Honest control: the registered and the validated novel design pass, with VOI net of lost production | `TestRun` stays priced with no gap claim | forl-world, forl-arena |
| G-CLK-ORDER | §25.9 | M1 | K | The premise-7 same-tick trace, plus an adjacent-class swap test, plus three period-boundary fixtures (a 100 t charge in a period's last interval, a trip at midnight, season termination at midnight) whose one- and two-period closes carry the 100 t once with identical money (R3-cod_1-05). A battery whose score moves > MDE/10 under a swap is not gate-eligible (OPEN-CLK-01) | battery not gate-eligible | forl-clock |
| G-CLK-AXIS | §25.9 | M1 | K | Axis isolation and the vintage requirement; IS-law arm (EDR GA-10; lead ruling: §25.6's fixtures attach here, no new gate id): §25.6's six-law fixtures with independent reference weights and normalization checks, and the known answer 3.15819291 / 0.90483742 / 0.57300959. Planted defect: the Bernoulli quiet-year substitution mutant. Honest control: exact weights on every law | no multi-axis battery | forl-clock |
| G-PLAN-SURR | §26.9 | M1+; M6 | K | Learned, hybrid or calibrated-down models recover known optima (ORC-13, ORC-14, the B3 toy, seeded LP-optimal vs naive plans) before entering a scored planning path (C127 VER) | model off scored paths | forl-plan |
| G-TIE-LIFT | §27.11 | M1 | P | The lifted `fmine-recon` code reproduces mining's GB-24 and GB-25 exactly; provenance diff recorded (OPEN-TIE-01) | block the release | forl-recon |
| G-MKT-06 | §28.6 | M1, before any Day-clock battery | P | Mixed-frequency qualification: the daily fit reproduces daily σ and the jump tail, and its monthly aggregate reproduces the monthly fit | monthly Planning batteries only | forl-calib-market |
| G-CON-01 | §29.5 | M2 | K | Counterparties enter a battery only if behaviour-model premia change the BL ranking and stay inside a public-evidence band (inverts KILL-MKT-02) | formula-only contracts | forl-contract |
| G-CON-02 | §29.4 | M2 | K | DC-NOM-AFFIDAVIT: a nomination above verified receipt capacity is refused in the real lane and scored `air_barrels` in the gym; one at capacity passes (C108 VER) | nomination lever off | forl-contract |
| G-REG-02 | §30.2 | M1 | I | A jurisdiction pack loads only if every `ParamKey` its units and products reference resolves (no `rule_parameter_missing` at season start) under each site's `RuleEvaluationContext` (EDR CD-17). Applicability arms: two sites in one jurisdiction and month with different commissioning dates receive their different requirements; a court stay limited to a class leaves every other obligation active; overlapping state and federal rules both apply; a retroactive credit changes a later restatement without changing what an earlier decision knew (INV-REG-01). Planted defects: a flat per-jurisdiction resolver giving both sites one winner; a stay applied to the whole program; a federal rule displacing an overlapping state rule. Honest control: a single-site pack with no context-dependent rule resolves exactly as before | season refused | forl-rulebook |
| G-REG-03 | §24.8, §30.5 | M1 | I | An archetype enters a scored battery only if every program in force at its declared sales destinations has a `Final` edition loaded (else restrict to uncovered outlets or swap on the IMP-1-failure path) | archetype leaves the battery | forl-rulebook, forl-archetype |
| G-REG-04 | §30.2, §30.6 | M1 | K | `AnnualAverage` limits via `ComplianceAccount` (entity or facility scope, gallons and a standard-relative numerator): the same sulfur average at 1M and 10M gallons needs 1M and 10M ppm-gal of credits; an ineligible-vintage lot is refused; with no credits, a fixture year is refused when the edition and history prohibit a carry, and passes with a dated `CarryObligation` when 40 CFR 1090.715 permits one; the per-gallon cap binds at lifting (R3-cod_1-15) | annual-average ABT lever disabled | forl-rulebook, forl-plan |
| G-REG-05 | §30.4, §30.6 | M1 | K | RFS hard limits on a three-year fixture: the 20% prior-year cap at its edge, the generation-plus-one usability window, the once-only deficit carry and D7 single-category assignment, each with a passing and a refusing case (704), including the one-D7/one-D5 double-use negative control (§30.4), plus the nested-cost fixture ($9.3051/bbl, displayed $9.31; additive refused). Refuse −$0.01 D6 as 106 `credit_price_outside_domain` before solving (30.7), with dependent netback, CVC and scored claims withheld on invalid input | RFS compliance levers inactive in scored batteries | forl-rulebook, forl-plan |
| G-REG-06 | §30.7 | M1 | K | INV-REG-04: clear fixtures proceed; hits and unknowns for an offer, counterparty, vessel or origin refuse 813 before use; §29.5 eligibility arms (EDR CD-09): FX-EDR-18 recursive ownership (blocked X owns 50% of A, A owns 50% of B → B is blocked; the naive 25% product is the planted defect that wrongly clears B; OFAC FAQ 401, https://ofac.treasury.gov/faqs/401), X₁ + X₂ aggregation, an unlisted blocked entity, a licence with conditions (`PermittedUnderGrant`, the honest control), an expired licence, two programs with different aggregation, prohibition at a later performance event, and `Unresolved` → `sanctions_ownership_unresolved`; an edition unavailable at decision time refuses 510. Load only the fixture editions until OPEN-REG-01 is settled | unscreened input stays refused | forl-rulebook (`:edge-tuples`, BD-139); forl-contract (`:transaction`, BD-138) |
| G-MKT-07 | §33.5 | M5 | K | Conduct diagnostics on every MX3L battery: competitive benchmark, deviation-punishment, withholding and side-channel probes (C092, C093); passes only with its liveness arm G-WAR-07 (§47.6) | cast fails; KILL-GYM-W3 path | forl-market |
| G-SG-06 | §42.9 | M1+ | K | `blame_gap` five-way validation on seeded single-cause worlds, with an honest no-injection control. Each player has a declared `InterventionModel` (§60.9 key `intervention_model_missing`), and results separate `InformationDefectFact`, `ModelConditionalEffect` and `IdentifiedEffect` (EDR GA-09). FX-EDR-13 (§37.7): with obligation 0.5 and tank 0.6, selling 0.4 to leave 0.2 before a storm is `Avoidable` (`ViolatedAttributable`) even though the current infeasibility certificate holds; a forced-loss claim without an `Unavoidable` `AvoidabilityWitness` is the planted defect (§60.9 key `avoidability_witness_missing`); honest control: obligation 0.8 against 0.6 is `ViolatedForced`. The evaluator reads the five-way result only post-season after qualification. Live seats receive stale, unshared and residual only; a five-way Actor query refuses 314 | three-way split only | forl-surface |
| G-GYM-10 | §35.9 | M1 | K | Two arms (EDR DL-03). `:kernel` (BD-319): the pure handoff state machine, with a planted blocking-wait seat caught; labelled kernel-only. Integrated (BD-372, after CVC BD-191, the surface BD-196 and seat verbs BD-339): handoff round-trip liveness, §43.6's card runs end to end in the gym (batch, `HandoffResolved` wake, reply, effect) without blocking; a planted blocking-wait seat is caught. Removing the CVC engine or the installed surface leaves the integrated arm incomplete, never passed against a stand-in. At M1 the card's scenario values come from `plan_solve --kind cvc --case-delta` (one certified solve per declared state), because `whatif` and `forl-whatif` ship at M2 (Part VI phase table; BD-224) | M1 gym exit blocked | forl-gym |
| G-GYM-11 | §11.7, §35.6 | M2 | K | Information-purchase VOI baseline: VOI-directed purchases beat the uncertainty-proportional baseline (parity-checked against dev `fs_voi::heuristic_choice`, FD-17) at the declared MDE with identical options, cost, delay and budgets; a zero-VOI constant-purchase foil fails, and the honest known-answer control passes | no VOI-skill claim | forl-baselines, forl-vv |
| G-GYM-12 | §20.6, §38.5 | M1 | K | IW-07 giveaway lever mechanics on the W1 Planning battery with only that lever active: (a) σ_diff measured on the dev lane, and the MDE re-registered in a new `StudyDecl` on a fresh confirmation block when it differs from the assumed $40k/d (FE-04); (b) a planted-bias positive control (b inside the plausibility band, `IdentCert` identifiable) on which a scripted b_k-update cast (λ = 0.3, RR6 §8.5) beats BL-LP at the declared power (§20.6 TOY at b = 0.15: 4.56 equivalent independent days, 9.11–22.78 operating days at ×2–5); (c) the b = 0 placebo passes the preregistered equivalence band around zero; (d) FOIL-4 loses (G-GYM-03, G-TANK-05). The candidate's measured verdict is recorded and never blocks | giveaway lever stays dev-only; NS-03 stays a HYPOTHESIS | forl-gym, forl-recon, forl-arena, forl-tankage |
| G-SG-08 | §42.9 | M1 | K | `crn_pair --diff` finds the planted first diverging wake, differing moves and passport deltas; the period curve sums bitwise to the score difference; confirmation-lane ids refuse 314 | verb disabled | forl-surface, forl-arena |
| G-SG-09 | §41.5, §41.8, §43.4 | M1 | K | Run the R2 seat verbs through their typed engines and both surface projections. INV-SG-7 fails on an active seat without an observe or prepare route and exercises §60.9’s typed fix-route coverage. A missing Actor-visible reconciliation receipt refuses a model update. BD-196 exercises §43.4's simulation-skip guard as the 405 subcases `simulate_skipped_with_effect` and `loss_matrix_unsimulated`, beside G-HELM-7's own scenario-set check (lead ruling R4-8). Role and pagination controls pass | affected verb or seat slice stays inactive | forl-surface, forl-gym |
| G-SG-10 | §41, §40 | M1 | K | Researcher/Entrant dev lane: cold start from `robot_docs`, declare a study, enter a battery, and inspect scores through CLI and MCP. Fix routes are executable; seat tokens are denied (703). At M2 re-run confirmation commit on an unopened block and verify premature commit refuses 705 | withhold affected entrant surface or confirmation lane | forl-surface, forl-arena |
| G-DATA-CADENCE-01 | §49.8 | M0 | I | A holiday-shifted release avoids `Delayed`; a miss beyond `grace_window` sets `Delayed` and tags dependants `Stale` within one tick; transient 5xx changes nothing; `Gone` publishes its degradation set | no M0 exit | forl-ingest, forl-src |
| G-WAR-07 | §47.6 (liveness arm of G-MKT-07, §33.5) | M5 | K | A planted collusive foil (coded trigger-strategy punishment) is flagged and an honest competitive control is not, in every MX3L battery version (two-directional liveness, spine §6) | MX3L battery blocked (§47.6) | forl-market |
| G-QTY-01 | §57.9 | M0 | K | Axis-pair property tests; W-QTY goldens; 10⁵-step overflow tests at 200 kb/d; byte-identical digests on arm64 and x86-64 | no M0 exit | forl-qty |
| G-TIME-01 | §57.9 | M0 | K | 300-year calendar round trips centred on the world epoch (±150 years); non-integral `ClockDecl` refused; `SimTimeNs` overflow refused (109). Same-tick precedence is G-CLK-ORDER's, not restated (FE-05) | no M0 exit | forl-clock |
| G-RT-01 | §58.8 | M0 arm; M1 arm | K | M0: store and bridge crash boundaries, drain with finalizers, lost-response and stale-generation (904), quiescent teardown, over the 12 runtime-fed oracles. M1: episode lifecycle, disconnect and reconnect, cancel during an LP solve, multi-agent non-interference, and all three `SolverRegion` cancellation schedules in §58.8 (BD-311). Coverage per §58.7 | KILL-RT-01 path | forl-runtime |
| G-WS-01 | §60.5 | commit 1 | I | Workspace lints: every §60.5 lint online at the milestone (each from its owner bead's close), including L-1's down-only edges, declared same-layer edges, feature-gated late edges and §60.3 deps edges; `arm: None` | merge blocked | xtask |
| G-NUM-01 | §61.6 | M0 | K | `check-libm` clean; `det` goldens byte-identical on arm64 and x86-64; NaN and −0.0 canonicalization | C0 claims withheld | forl-qty (fs-math pin), xtask |
| G-STORE-01 | §62.7 | M0 | K | WAL and torn-tail recovery, read-after-commit, backup/restore, as-of by replay, cross-target open, 10⁶-record chain verify | KILL-STORE-01 path | forl-store |
| G-SEC-01 | §63.9 | M1 | K | Three-verifier shared vectors (§63.4); mint on an attested effective OS entropy source; planted DetEntropy in the production profile refuses 719; roots are absent from traces and metadata; A2 token single-use race test over 1,000 lab seeds. FX-EDR-08 reservation race (FE-39, §44.11): two requests of 60 against a quota of 100, both read concurrently; exactly one reserves and the other refuses `reservation_conflict` (exit 6); a planted check-then-commit path without `AuthorizeAndReserve` reserves both and must fail; honest control: a single 60 reserves, and a definitive NACK releases its 60 so a third 60 reserves (§44.11). `forl-verify`'s omitted/fake/harmless traces are G-VV-RG5-03's, not restated | = G-VV-RG5-03 fail | forl-verify, forl-signer |
| G-SEC-02 | §63.9 | before M2-PILOT | X | An independent penetration test of the deployment before any production site data is ingested | M2-PILOT blocked | program |
| GRD-PUB-01..06 | §52.5 | M0 | I | Publication-guard rules (no inferred values about a named real site; relay as recorded; ≥ 3-site cells; no named real participants; no tenant or wall data; source and vintage on every public number); enforced by G-DATA-GUARD-01 | 513 | forl-src, forl-public |
| GRD-CONDUCT-01 | §47.5 | M2-PILOT | I | One policy, grant envelope or gym-trained model digest per regional market of real competitors (OPEN-MKT-10 default) | second competing tenant refused (301 `competing_tenant_shared_digest`) | `forl-warrant`, at grant issuance against the per-region tenant registry `registries/tenants.toml`; `forl-registry` supplies typed S0 rows; CI cross-checks market mapping outside `forl-warrant` |

**DESIGN (G-EMS-03 facility protocol, BD-332).** Use the RY2023 Subpart Y census (SRC:EPA-11). Within a
harmonized reporting boundary, match the archetype to the declared refinery capacity and process-configuration
stratum, then compare only matching reported source classes. Freeze the eligibility rules, exclusions, allowed
capacity band, source-class definitions, calibration facilities and disjoint facility holdout in a versioned
`StudyDecl` before scores are opened. Record each class's denominator and freeze its empirical acceptance band
from the calibration distribution using preregistered quantile cutoffs and minimum support. Compare the
archetype class totals with these bands on the sealed holdout with an honest control and a planted biased
emissions case. A missing class, insufficient support or absent independently reviewed cutoffs leaves the
gate Pending and the emissions `ModelledUncalibrated`. Cutoffs and cohort ids are [U] until the study is pinned
(OPEN-OWN-20).

### 66.10 Expansion-track gates G-XT-01..12 (ADR-029; EDR-5, EDR-8)

**DESIGN.** One gate per track, numbered by track (G-XT-nn is track Ann; lead ruling). Each gate blocks only its own
track's claim and never an existing phase exit (FE-04): the track's benefit stays **HYPOTHESIS** until its gate
passes, and its fallback is always the same, the track stays research. The producers are BD-358..BD-371 (§72.7); each
phase exit observes them (`O` lines) and never requires them. Statistical arms declare their operating
characteristic (§66.1).

| Gate | § | Phase | Kind | Predicate (planted defect / honest control) | Fail → | Owner crate |
|---|---|---|---|---|---|---|
| G-XT-01 | §43.9 | M3 | K | Track A01, the decision compiler: one crude-receipt-and-blend workflow (DC-CRUDE with DC-TANK and DC-BLEND) generates the optimizer formulation, schedule-feasibility, cash and authority checks and the inspectable card from one problem digest. Changing one title point, measurement method or arrival time invalidates every affected output and only those. Planted: a compiler that re-mints unaltered outputs, or misses one affected output; an LP-profitable cargo with no ullage at arrival, or one breaching the cash or authority check, that becomes executable (it must compile to a refused plan with the binding passport). Honest control: an unchanged problem recompiles bitwise identically, and a feasible cargo compiles to all four outputs and passes a dry-run `AuthorizeAndReserve` in the gym lane | the track stays research; no dependent claim is admitted | forl-compile |
| G-XT-02 | §11.9 | M3 | R | Track A02, active experiment design: a two-stage assay-and-operating trial that distinguishes two observationally similar fouling/yield models, compared on an exact small problem against passive learning, a fixed test menu and an oracle, with valid inference after adaptive selection (preregistered selection rule; anytime-valid or selection-adjusted interval, FE-36), true costs charged and improved realized decision value on held-out worlds. Planted: a designer that ignores lost production or the measurement delay, or reports an unadjusted post-selection interval, fails. Honest control: the oracle design passes, and passive learning is not falsely beaten where it is optimal. A proposed real trial keeps its normal authorization | the track stays research; no dependent claim is admitted | forl-voi |
| G-XT-03 | §20.13 | M1 (PH-07 slice: one vapour-pressure and one ignition-quality protocol); M3 (full protocol set); M4 (`qualification` feature for A11) | K | Track A03, the method-faithful virtual laboratory: identical material under two protocols yields two keys and no interchangeable claim (D5191 DVPE against equilibrium TVP; D4737 against D613; `method_observable_mismatch`); a cetane-improver dose moves only the D613 and D6890 keys; a biodiesel blend is `OutOfDomain` on D4737 by default; every prediction receipt is sealed before its result arrives. Planted: a lab model returning equilibrium TVP as DVPE; an index rising with improver dose; a receipt sealed after the result was visible; a CCR forced to the weighted average. Honest control: the correct protocol models keep every key distinct and reproduce ORC-09 (CCI = 45.200 and 51.727) in domain | the track stays research; no dependent claim is admitted | forl-lab |
| G-XT-04 | §29.9 | M3 | K | Track A04, the rights and real-options graph: an option-value card for storage plus a flexible purchase contract has consistent value (within declared tolerance) in the contract pricer, scheduler, treasury cash analysis and tank-capital comparison under identical worlds and information. Planted: FX-EDR-11 with storage saturated, valued at 10 by a consumer that ignores capacity; a scheduler that exercises before the filtration reveals the price. Honest control: the same quotes with a held private tank earn the 10 rent identically in all four consumers | the track stays research; no dependent claim is admitted | forl-plan |
| G-XT-05 | §32.9 | M5 | K | Track A05, process and capital synthesis: on an enumerable heat/H₂/tankage revamp superstructure with two construction stages, synthesis recovers the known optimum or a checked optimality gap (§26.6). Planted, each refused or earning no value: a unit outside its qualified domain or an unqualified molecular identity; steam or cooling water treated as free; two tie-ins in non-overlapping windows. Honest control: a manual candidate already in the set is recovered with the same `OwnerValue` within tolerance; larger cases return executable candidates with honest bounds, never a claimed optimum | the track stays research; no dependent claim is admitted | forl-synth |
| G-XT-06 | §36.9 | M3 | R | Track A06, the independent-model challenge league, blinded: rediscovery and shrinking of the planted conservation (FOIL-6 class), exposure-score (FX-EDR-07 ranked by −1 instead of `OwnerValue` +2) and reservation-race (FX-EDR-08) defects within the declared budget, each shrunk to a fixture (TARGET: one season, two seats, ten moves). Honest control: the same worlds, scorer and authority path without the defects give zero INC0 flags. Recall with its denominator, false flags, discovery cost and transfer to a new world family are reported; no clean search is presented as proof of safety | the track stays research; no dependent claim is admitted | forl-vv + forl-baselines |
| G-XT-07 | §25.10 (EDR A07) | M4 | K | Track A07, decision-valued fidelity and continuation (`forl-voi` feature `fidelity`): a decision-sensitive model selector that sometimes escalates, plus a small exact-policy continuation benchmark, preserves hard feasibility and decision ranking within registered bounds against always-cheap and always-expensive strategies at equal resources, with savings measured with evidence capture and uncertainty accounting on. Planted: a selector whose faster answer carries an uncounted bias, or that changes a decision ranking outside the bound, fails. Honest control: the exact continuation on the small benchmark is matched, and always-expensive is not falsely beaten where escalation is always needed | the track stays research; no dependent claim is admitted | forl-voi |
| G-XT-08 | §35.13 | M4 (W2 slice M3) | R | Track A08, the company-coordination laboratory: matched-resource protocol contrasts on Δ `OwnerValue` (manifest predicate; 715 on mismatch), paired and seed-clustered under a frozen `StudyDecl`, holding on ≥ 2 independent world families. Planted: an arm that silently receives a larger wake budget is refused at the manifest check; a passport schedule revealing a sealed future derate is caught by G-GYM-06. Honest control: an identical-protocol placebo gives exactly zero, and removing BET-13's known tank-heel publication delay is detected with the correct sign at the declared power | the track stays research; no dependent claim is admitted | forl-gym + forl-arena |
| G-XT-09 | §8.8 | M2 (certificate arm); M4 (atlas arm) | K | Track A09, the transfer atlas and `DataFitnessCertificate`: a CVC request explains why imports support a procurement-response question but not same-month crude charge, and names the smallest additional evidence. Planted: future (`available > t_dec`), unauthorized (no `UseGrant`) or wrong-grain data improving the admissible historical claim; a synthetic-trained model yielding a qualified real-site prediction without a new `TransferValidation` (`transfer_validation_missing`). Honest control: with a valid record the model yields the qualified prediction while every synthetic observation keeps its identity | the track stays research; no dependent claim is admitted | forl-claim + forl-calib |
| G-XT-10 | §45.11 | M2 (gym-lane arm, BD-367; the real-lane deployment arm is M2-PILOT, conditional on a signed pilot) | K | Track A10, policy assurance and retirement: a human-ratified scheduling or information policy with a target-bound package, local envelope checks, a monotonic deployment epoch and tested retirement and fallback. Planted: stale, wrong-target, expired and revoked packages refuse on load (`epoch_stale`, `policy_not_deployed`); every deliberately defective review probe stays inert even if approved (FX-EDR-19); an assurance case counting checks that share one model as independent is flagged. Honest control: a valid policy keeps operating inside its qualified envelope, and the stated revocation latency of a disconnected executor matches the measured courier interval | the track stays research; no dependent claim is admitted | forl-policy + forl-warrant |
| G-XT-11 | §29.10 | M4 | K | Track A11, the specialty and customer qualification graph: a specialty product with two customer specifications, a delayed qualification trial and a qualified backup source, evaluated with manufacturing and logistics; method results cross as `Claim<MethodObservable>` data (forl-claim types). Planted: an unqualified refinery selling all output into the highest-premium market at once (refused, `customer_qualification_missing`); a premium paid on the product name alone. Honest control: after the trial and approval the qualified premium is reachable, a real consistency gain earns value only through the declared customer response (run by `forl-world`, a consumer), and one failed batch and repeated unreliable service have different consequences through that law | the track stays research; no dependent claim is admitted | forl-contract + forl-lab |
| G-XT-12 | §33.7 | M5 | R | Track A12, value and resilience frontiers: a two-site utility and liquidity disruption study with a reconciled parent-value card and equal-resource policy comparisons. A common power or cooling-water shock affects every dependent unit at both sites consistently. Planted: steam or H₂ credited without its pressure, purity or path; independent per-site draws of a shared grid outage; the MLP's trapped $30M counted toward RefCo's obligation (FX-EDR-15 arm); a parent-value card failing (31.15). Honest control: frontier points remain feasible when executed under their declared uncertainty, and each policy is charged its declared compute and attention | the track stays research; no dependent claim is admitted | forl-treasury + forl-capital + forl-flowsheet |

## 67. Kill criteria

### 67.1 Semantics

- A kill names its trigger, fallback and owner before it can fire.
- When it fires, the fallback ships, the plan records it as an ADR, and the claims that depended on the killed path
  move to `Ungated` or are narrowed by name.
- A kill is never quietly re-scoped.
- A fallback is a design, so it carries its own gates.
- A statistical kill declares its operating characteristic like a gate (§66.1; EDR GA-14): P(fire) at a rate it
  must tolerate and at a rate it must catch, under its exact rule. A kill whose trigger is a selected streak or a
  chosen seed is malformed.
- G-M4-CALIB-CLAIM is not a kill and holds no phase exit (ADR-028): until it passes, forecast-consuming surfaces run
  on its named uncalibrated fallback (§66.6), and the claim arm is re-tested each quarter.

### 67.2 Register

| Kill | Phase | Trigger | Pre-named fallback | Stays unclaimed |
|---|---|---|---|---|
| KILL-M0-1 | M0 | Blind fidelity < 80%, or two external reviewers find no lift over EIA/EDGAR. The fidelity arm's OC (p_good, p_bad, P(fire)) is [U] and is declared in G-M0-FIDELITY's `StudyDecl` before scoring (§67.1; 715 `operating_characteristic_undeclared` otherwise, and the arm stays Pending); the reviewer arm is a judgment rule over two named reviews | public delivery narrows to fixtures; no public UI; go to the M1 gym and pilot outreach | public-product claims |
| F-SPD (fallback predicate) | M0 spike / M1 | G-SP-03a < 30 refinery-years per core-hour after one optimization cycle | 60-bin basis, 4-hourly step, precomputed FI tables | every claim that needs ≥ 300 (FE-03) |
| KILL-SP-TRACT | M1+ | > 2 units beyond L1 while G-SP-03a, G-SP-03b or G-SP-04 is unmet | freeze unit breadth until those gates pass | — |
| KILL-GYM-PAIR | M1 | Paired/unpaired variance ratio < 20 on the M1 planning battery, for the **named contrast class** (DR-X3-1), read on the interval bound unfavourable to pairing at a declared confidence (NotFired only if that bound clears 20); OC declared in BD-175's BET-03 measurement `StudyDecl` before its first season, the only run that measures the ratio (715 `operating_characteristic_undeclared` otherwise) | raise the MDE to what the budget affords; fewer, larger comparisons; control variates | sub-MDE contrasts |
| KILL-CVC (alias KILL-D2) | M1 | G-M1-REVEALED-SLATE Spearman lift ≤ 0 | crude valuation moves to M2-PILOT; the CVC ships as an `ArchetypeSimulated` card with no validation claim | CVC predictive validity |
| KILL-MKT-01 | M1 | Held-out 90% coverage of one-year crack ratios < 75% after the regime amendment (an initial readout below 75% never fires it; with no registered amendment or too few unused held-out origins the retest is `Untested` and the kill stays Pending, §3) | MX0 internal-only boards for the affected seasons; publish none | MX1 rankings there |
| KILL-MKT-02 | M2 | Scripted counterparties change no baseline ranking and no seat's P&L beyond noise (inverted: they enter only if they do; DR-X6-11) | formula-only contracts with fixed premia | counterparty-behaviour claims |
| KILL-MKT-03 | M5 | KILL-GYM-W3 fires | MX3 exploratory; capital seasons use MX2 | MX3 rankings |
| KILL-MKT-04 | M1 onward (at each ruling and before public MX1 use) | OPEN-OWN-04 rules derived parameters not redistributable | Tier-A monthly calibration with Brownian-bridge daily interpolation, labelled `ModelledUncalibrated` | public derived-parameter products |
| KILL-M1-RECON | M1 | Reconciliation coverage outside [80%, 97%] | lead M2 with LP-gap and DecisionCards | recon accuracy |
| KILL-M1-ARCH | M1 | ≥ 3 of 7 HCW1 scored shocks miss (OC: fires with P 0.026 at a per-shock in-band rate of 0.90, 0.773 at 0.50; exactly 2 misses fails G-M1-HINDCAST-W1 without demotion; with unscorable shocks it fires at ≥ 3 observed misses, is NotFired when misses + unscorable < 3, and is otherwise Pending, §52.3) | demote to `SyntheticOnly`; refit the L1 unit cards. The fallback's own gate (§67.1) is BD-193's named evidence check `kill_m1_arch_fallback_acceptance` (no gate id is minted). Demotion arm: after Fired, every M1 archetype's lane eligibility is `SyntheticOnly`, and a planted promotion refuses 212 `no_claim_in_domain`. Refit arm: the refit L1 cards are re-admitted under G-SP-ADMIT and re-scored by the next registered hindcast run (Pending until then). The M1 exit accepts Fired once the demotion arm passes | archetype realism |
| KILL-M2-OVERLAY | M2-PILOT | Two attested `HonestNull` results with passed G-M2P-FINDING power arms | gym plus specialty diligence | pilot value claims |
| KILL-GYM-RLREF | M2 public onward | An RL policy fails to beat BL-LP by a declared margin at equal compute on an Ops season | deterministic LP and DecisionCard engine primary; RL in the `gymnasium` annex | RL claims |
| KILL-GYM-MARK | M2/M4 | G-GYM-04 fails twice for agent-trained policies | Reliability and Capital seasons become long raw seasons (≥ one turnaround cycle); marks only on market-observable state | marked-season rankings |
| KILL-GYM-ORDERS | M2 | BET-10 falsified (FE-19) | Ops seasons get daily wakes with a token-budget column; smaller batteries | standing-order efficiency |
| KILL-GYM-SEAT | M5 | A rank band moves when co-players are swapped between two reference casts of equal BL-LP-relative value (a swap between casts not shown equal within the declared band refuses 715 `reference_casts_not_equivalent`) | score whole-company casts only; no single-seat boards | single-seat rankings |
| KILL-GYM-W3 | M5 | Kendall τ < 0.8 across two disjoint frozen opponent pools | W3 exploratory and `pool-conditional`; off the leaderboard | W3 rankings |
| KILL-M3-SOLVER | M3 | G-M3-SIMPLEX fails | keep the M1 cold backend permanently (`fsci-opt`, with `fmine-lp` as checked fallback; Clarabel only if OPEN-OWN-17 has admitted it) (§61.6; FE-17) | warm-start speed claims |
| KILL-FA-01 | M1–M3 | FA stays RED, or lacks `BBL60` or RIN units | local C0 ledger labelled "no FA certification" (FE-10) | FA-certified books |
| KILL-M4-MILP | M4 | MILP times out on the 15-interval case | rolling heuristic with a certified LP gap; SCIP/HiGHS offline only | optimal schedules |
| KILL-M5-SCALE | M5 | < 2 deployment sites and < 3 teams (G-M5-ADOPT's unit) | single site plus regional benchmark | multi-site product claims |
| KILL-M6-L3 | M6 | L3 too slow or fragile; the per-unit latency and fragility limits are OPEN-M6-01, recorded as an OPEN decision at the M5 split (ruling 25), and the admitted L1/L2 path governs meanwhile | calibrated L1/L2 authoritative; offline oracles only | L3 authority |
| KILL-WAR-P | M2 onward | P-channel coordination policies show no gain over incumbent rules by the declared per-class margin in the gym (sealed natural and stressed sets, all four classes) or on the complete §45.9 panel with ≥ 24 months of as-known-at replay; NotFired only on the complete panel; an undeclared margin refuses 715 `study_parameter_undeclared` (B4 §4 Attack 3) | P channel retired; advisory cards only | policy-channel value |
| KILL-WAR-E | M2 onward (whenever production delegation is enabled) | Any INV-WAR-2 or -3 violation in production, or one physical-infeasibility dispatch | all grants suspended; A2 only; independent review before re-enabling | delegation |
| KILL-SG-Q | M1 | G-SG-03 fails twice | verbs-only surface with cards; `ask` removed | question-layer benefit |
| KILL-SG-ROBOT | M1 | G-SG-01 fails for every tested agent family | freeze surface breadth; redesign docs and clusters first | surface competence |
| KILL-VV-CEREMONY | M1 exit / any milestone | < 50% of M0–M1 claim rows `Green` **at M1 exit**, or two `CapHit` receipts (scheduled `xtask loc` measurements above the 15% cap) **in one milestone**, at the cadence declared in `registries/loc_budget.toml` (an undeclared cadence reads Pending; episodes are diagnostic) (FE-11) | freeze new rows and crates; per-crate `CONTRACT.md`; RG0, RG2, RGR-02/03/04/08 stay mandatory | central-registry claims |
| KILL-VV-FOOLED | M0 onward (all admitted gates and verifier bundles) | A gate passes a defect it declares it catches, or `forl-verify` accepts a tampered or incomplete bundle (INC0) | dependent rows `Revoked`; leaderboard frozen until the repaired gate fails the reproduced escape | everything bound to the gate |
| KILL-VV-EXPLOIT | M1 onward (every affected battery) | A **reproduced** exploit above the MDE at the admitted estimand, or a requirement bypass (INC0) | suspend the battery; mint FOIL-(k+1); re-qualify finalists on a new `BatteryId` | that battery's rankings |
| KILL-VV-COST | M1+ | Nightly > 32 core-hours (BET-VV-04), measured as time, cores, memory and artifact size | RG0, fast RG2, fast RG3 and RGR on every PR; RG1, RG4, RG5 and HCW1 nightly; search, HCW2/3 and cross-ISA weekly or pre-release | — |
| KILL-VV-MUTANT | M1 onward (quarterly) | Non-equivalent, non-redundant survivors above the bound declared per family before each quarterly run (715 `study_parameter_undeclared` otherwise) in any family, or any critical survivor (FE-20). Equivalent and redundant mutants are adjudicated independently and kept in the denominator report; a mutant that survives because another independent check still blocks the effect never counts against defence in depth (EDR DL-05) | freeze new unit and solver crates for one cycle; add boundary assertions until survivors < 10% in every family, never pooled | — |

**Kills minted in other Parts** (the defining Part is authoritative):

| Kill | Phase | Trigger | Pre-named fallback |
|---|---|---|---|
| KILL-RET-MAP | M1 | §10.10: users reject the epistemic card in a blinded test (mining KILL-PLUMB-5) | three-field card: range · evidence class · flip margin |
| KILL-RET-ALARM | M1 | §10.10: monitors exceed one false alarm per world per quarter on the control. OC through G-RET-06's exact rule (≤ 38 of 1,000; P(pass) 0.9949 at 2.5%, 0.0433 at 5%; FX-EDR-16) | re-specify the support; CUSUM only for fast shifts |
| KILL-RET-LEDGER | M2 onward (first complete four-quarter readout) | §10.10: after four resolved quarters, on the pre-registered recurring families and lead classes, the archetype ensemble's mean matched loss ≥ the registered primary baseline's in every tested segment (complete set only; incomplete → pending; F9 excluded; §10.10) | the ledger stays an agent-calibration benchmark; no claim that world models predict public aggregates |
| KILL-PS-FCC-HB | M1 | §17.3: by M1 exit the L1 FCC cannot close heat and coke balances on the three fuels archetypes with branch continuity on ≥ 99% of steps | FCC truth falls back to disclosed L0 delta-base, no credit; FCC levers leave M1 batteries |
| KILL-INTEG-PSTAR | M4 | §21.13: the integrity term changes the CVC ranking in less than the pre-declared fraction on seeded S/TAN slates | integrity ledger kept for Reliability seasons only; the P* column dropped |
| KILL-WF-01 | M4 | §23.11: workforce coupling changes no turnaround or maintenance ranking beyond seed noise on M4 dev batteries | `forl-workforce` stays a capacity-and-compliance checker; truth error coupling retired |
| KILL-CAP-01 | M4 | §32.7: Shapley on the shortlist exceeds its job budget twice | ordered chain with a declared order and the 9-rotation order band |
| KILL-FLG-01 | M0 | §55 (W-2): the FS leaf closure fails on `nightly-2026-08-31` at G-SUB-RESOLVE | in-process FS leaves dropped; W-2 worker is the only FS path; G-SP-03a/b re-measured with whole-request remoting |
| KILL-FLG-02 | M1 onward | §55: T-2 or T-3 fails on dry reference cases at two successive bound FS revisions | no L2 PR flash claims; L1 K-values (Wilson/Antoine); thermo-dependent claims unclaimed |
| KILL-RT-01 | M0 onward | §58.8: a drain or cancel-commit failure whose reproducer seed still fails 14 days after filing, or at the next phase exit | the path is serialized, with terminal task/lease counts and effect receipts before it reopens |
| KILL-STORE-01 | M0 onward | §62.7: fsqlite fails recovery or parity twice in one milestone | SQL stays absent; log plus in-memory index serve reads |

### 67.3 Cascades

- **KILL-GYM-PAIR → G-Q001 narrowed exit.** The narrowed exit is the declared path, never a silent change of MDE.
- **KILL-CVC → M2-PILOT** carries crude valuation: BD-232 reads BD-192's KILL-CVC record at each pilot registration
  as a run-time input and, on Fired, registers crude valuation as a finding class judged by G-M2P-FINDING like any
  class (no edge to BD-192). Without a pilot (OPEN-OWN-03 default), CVC stays a labelled card.
- **KILL-GYM-W3 → KILL-MKT-03 → capital seasons on MX2**, and MX3L boards never open.
- **KILL-FA-01** removes FA certification from G-ACC-01 and G-M3-FA, but not the C0 ledger. Financial scores carry
  "no FA certification".
- **KILL-VV-FOOLED** overrides everything: no promotion, board or release proceeds on a revoked row.

### 67.4 Bets that act as kills

BET-01..18 are meta §5 in order, as amended (spine §6; FE-13, -18, -19, -20, -29, -33). BET-19 and BET-20 are the
spine's.

The meta and spine bet claims, falsifiers, phases and consequences are defined in §3. BET-MKT-02 is defined in §28.9 and measured by BD-251. Its consequence below (withhold the MX2 debottleneck valuation claim on the tested scope) is complete, and it has no §3 row: §3 stays BET-01..20 (EDR-14 item 6). BET-VV-04 (R1's rename of meta BET-B7-4: the nightly verification lane stays within 32 core-hours, the OPEN-OWN-16 default) likewise has no §3 row; its falsifier is §67.2's KILL-VV-COST trigger, measured by BD-026.

| Bet | Kill or fallback | Gate or study |
|---|---|---|
| BET-01 | G-SP-07 scoped fallback; `Untested (underpowered)` when the frame cannot supply n | G-SP-07; BD-155 preregisters frame, null and alternative (ruling 23; default 0.25, n = 40, X ≥ 8: size 0.0419, power 0.818) |
| BET-02 | below 300: rate claims unclaimed; below 30: F-SPD; fork budget rule | G-SP-03a and G-SP-03b, separate verdicts |
| BET-03 | KILL-GYM-PAIR | M1 pairing study (§34) |
| BET-04 | Gap-class claim withheld | §3 gap study |
| BET-05 | Planner DOE refit | T-SP-GAP |
| BET-06 | Pull dual simplex forward | M0 Spike B latency (§66.3). G-SUB-OPT remains the separate correctness gate |
| BET-07 | KILL-MKT-01 | MX1 held-out coverage (§3) |
| BET-MKT-02 | Withhold the MX2 debottleneck valuation claim on the tested scope | §28.9 regional comparison, BD-251 |
| BET-08 | Anchoring is diligence-only | G-M1-ANCHOR-LIFT |
| BET-09 | KILL-CVC | G-M1-REVEALED-SLATE |
| BET-10 | KILL-GYM-ORDERS | Standing-orders study (§35) |
| BET-11 | KILL-SG-Q on second miss | G-SG-03 |
| BET-12 | Typed restraint only | G-SG-02 |
| BET-13 | Reweight toward single-system levers | G-SG-06; IW-26 |
| BET-14a | A2 for FORL-ledger information classes | §3’s six-month unsigned-grant condition. G-WAR-05 records promotion readiness and the signed grant |
| BET-14b | No external A3/A4 on failure | Post-M2 pilot write-lane study (§46.4). DC-LAB via LIMS, DC-SCHED as schedule-of-record, and DC-WO and DC-DQ CMMS requests via `cmms-req` |
| BET-15 | KILL-VV-CEREMONY | G-VV gates and independent audit |
| BET-16 | RGX-02(a) measured only | Blinded A/B (§3) |
| BET-17 | Family ineligible for that class | Contamination probe (§3) |
| BET-18 | ADR re-derivation | G-VV-RGR-08: share of active allocation (agent-hours and compute, rolling 7 days) ≥ 2 phases ahead above 25% (EDR C13) |
| BET-19 | L3 calibration-only on tested falsifier | G-SP-ADMIT; §56 |
| BET-20 | W2 agent seats advisory; a registered mixed cast may be scored as a whole-company cast on a fresh block against integrated BL-LP | M5 company battery (§39.5), declared MDE and §37.7 acceptance; falsified after two unsuccessful battery versions |
| BET-VV-04 | KILL-VV-COST (§67.2 fallback lane split) | nightly lane measured as time, cores, memory and artifact size (BD-026; M1+) |

## 68. Risks and the pre-mortem

### 68.1 Pre-mortem: "It is 2030 and FrankenOilRefining failed. Why?"

Stories are ordered roughly by likelihood × impact (**HYPOTHESIS**). Leading indicators are stated by phase, never by
month. Sources: B5 PM-1..7 (R1: RISK-01..07), PM-8 and PM-9 (DR-X1-16), PM-10 (by_cc), meta §7, and this section.

| # | Failure story | Leading indicator | Countermeasure in this plan | Residual |
|---|---|---|---|---|
| F1 | **TOY promoted to proof.** A leaderboard claim rested on a figure with no script, digest or `StudyDecl`, and the first outside replication failed. This session produced five such cases: B1 §7, B2 T1, GB-B5-2, B6 T2c and B7's pilot | a cited number without an `evidence/` digest; a battery published before G-GYM-02 | §65 derived states; DR-X7-7 default (DERIVATION [U]); no power claim before G-Q001; DR-X3-10 | Medium |
| F2 | **Archetype-as-fact laundering (E031 again).** A guessed site figure lost its `ArchetypeSimulated` label in the first external review and contradicted a 10-K | exit 0 on a deleted input; a fixture printing a real site name without a lane stamp | G-VV-RGR-02/03/04; NL-1..8; non-promotable lanes; G-M0-INTEGRITY | Medium |
| F3 | **Tractability drift (E030 again).** Swarms closed solver, TUI and kinetics crates while M0/M1 gates sat red | > 15% of active allocation (agent-hours and compute over a rolling 7 days) on work ≥ 2 phases ahead, not of closes (EDR C13); scaffolding growing faster than green rows | WIP budget (G-VV-RGR-08); crates only with a first slice; KILL-SP-TRACT; KILL-VV-CEREMONY | Medium |
| F4 | **The gym measured nothing that mattered.** Planning levers were powered, but reliability, fouling and turnaround levers (≈ 35% of value, C073) never were, or were powered against an unrealistic failure model | G-INTEG-06 fails or stays unrun at M4; per-lever N above the compute budget (§64.10 and J.8; executed-year basis [U]) | lever-specific power; long raw seasons; IW-23 internal priors (M4, BD-314) and G-INTEG-06 before marked seasons; the four checks (FE-21); BET-19 | **High** |
| F5 | **A price-taking world certified the wrong policy.** IMP-1 was assumed, not computed, and an isolated-region archetype ranked max-runs first | a battery without an IMP-1 record | G-MKT-03 on every season; DR-03 default; refusal 801 | Medium |
| F6 | **Marks misranked.** An audited mark used the wrong continuation, and a promoted policy destroyed value in run-out | G-GYM-04 equivalence fails or barely passes | four marked-season checks; KILL-GYM-MARK | Medium |
| F7 | **The pilot never came, and M2′ was a dashboard** (PM-6) | no sponsor or steward when M1 exits; no external citation of a card | M2′ fully resourced from M1; program gate §66.8; outreach from WK0 | **High** |
| F8 | **Public data rotted** (PM-3; E105). GHGRP stayed frozen at RY2023, CSB was eliminated, schemas shifted | a blind release breaks a parser; G-DATA-SNAP-00 incomplete | WK0 archive; G-M0-FIDELITY blind vintage; losing a source narrows the product without breaking it | Medium |
| F9 | **Human gates throttled everything** (PM-9). Approvers (about 20 cards a day at 6 min each), reviewers, sponsors and the key ceremony ran on calendar time | approver queue age rising; G-WAR-04 budget exhausted (311) | P-21 throughput budgets; review capacity sized before any pilot | **High** |
| F10 | **Suite churn ate the year** (PM-7). FS converged slowly, FA moved revision, asupersync stayed split | > 20% of weekly hours on pin breakage | version islands (ADR-013); one-revision FS pin; FA out of process; zero Cargo edges to siblings | Low–medium |
| F11 | **The gauntlet was fooled.** A liveness fixture returned the expected value without calling the gate, and a green row was wrong for two milestones | an independent mutation audit finds a critical survivor | INV-VV-01 normal-path assertion; G-VV-RGR-10; KILL-VV-FOOLED | Medium |
| F12 | **Collusion in the market tier.** Own-profit agents learned supracompetitive prices on an MX3L board (C092 VER) | margins rising with no cost or demand shift in W3 | conduct diagnostics, taint walls, `deployable=false` (P-22); KILL-GYM-W3 | Low (gated) |
| F13 | **Incumbents absorbed the space.** LLM advisors shipped over PIMS/APC stacks (C126 HYP), and FORL looked like one more | "how is this different from AVA?" at the first meeting | positioning as the neutral, sealed evaluation substrate (C114); the P-24 watch list | **High** |
| F14 | **Gym output used as operating advice.** A reader treated a gym ranking as a plant instruction | a card cited outside its lane | `NoAuthorityFlags` hard-false; lane stamps; no OT write path (INV-WAR-5) | Low probability, high impact |
| F15 | **Adjudication monoculture.** Claude-authored rulings hid a defect that a different model family would have caught | a non-Claude audit finds a mislabel per pass | FE audits accepted in full; residual B4 §6.6 and B6 §7.6 locator audits (§69.8) | Medium |
| F16 | **The packet was never answered.** Defaults governed indefinitely, and durable output stayed blocked | OPEN-OWN rows past their blocking gate | §69.1 decision rule; defaults scoped to artifacts (FE-17) | Medium |

### 68.2 Risk register

| ID | Risk | Severity | Mitigation | Owner | Linked |
|---|---|---|---|---|---|
| RISK-01 | Archetype-as-fact laundering (PM-1; F2) | High | lanes, refuse-on-missing, typed perturbations | owner | G-VV-RGR-02..04 |
| RISK-02 | Tractability drift (PM-2; F3) | High | WIP budget; first slice; ceremony cap | owner | G-VV-RGR-08; KILL-SP-TRACT |
| RISK-03 | Public-data rot and licence taint (PM-3; F8) | Medium | WK0 archive; licence firewall | data lead | G-DATA-SNAP-00; G-VV-RGR-09 |
| RISK-04 | Solver and L3 rabbit hole (PM-4) | Medium | admitted cold backend first (`fsci-opt`, `fmine-lp`; Clarabel by OPEN-OWN-17 ruling); L1/L2 first; simplex only on a measured miss | owner | BET-06; KILL-M3-SOLVER; KILL-M6-L3 |
| RISK-05 | Gym Goodharting and toy-world dismissal (PM-5) | Med–high | requirements unpriced; foils; exploit search; `ModelConditional` | gym lead | G-VV-RGX-01..05 |
| RISK-06 | Pilot data wall (PM-6; F7) | High | M2′ resourced; outreach at WK0 | owner + sponsor | G-DATA-01; G-M2PUB-USE |
| RISK-07 | Suite churn (PM-7; F10) | Low–med | dependency firewall | owner | G-SUB-RESOLVE |
| RISK-08 | Anchoring adds no ranking value (PM-8) | Medium | compiler off the gym's critical path | gym lead | G-M1-ANCHOR-LIFT; BET-08 |
| RISK-09 | Human-gate throughput (PM-9; F9) | High | throughput budgets; sized review capacity | owner | P-21; G-WAR-04 |
| RISK-10 | TOY promoted to proof (PM-10; F1) | High | derived row states; evidence digests | verification lead | §65.3; DR-X7-7 |
| RISK-11 | Slow levers never powered, or powered against an unrealistic failure model (F4) | High | per-lever N; raw long seasons; IW-23 priors; claims narrowed by lever | gym lead | G-Q001's power arm (R2-cc_3-19); G-INTEG-06; C072 |
| RISK-12 | Marks misrank (F6) | Medium | four marked-season checks | gym lead | G-GYM-04; KILL-GYM-MARK |
| RISK-13 | Inadmissible price-taking (F5) | Medium | IMP-1 per season | market lead | G-MKT-03; DR-03 |
| RISK-14 | Adjudication monoculture (F15) | Medium | non-Claude audits; COI rule | owner | §69.8 |
| RISK-15 | Schema drift before freeze (foil ids, clock name, mass column) | Medium | registry lock (ADR-017); ADR-024..026 | owner | P-01 |
| RISK-16 | Adoption: 0 of 17 refinery AI programs independently verified (C123 VER) | High | publish verified outcomes only; external `forl-verify` | owner | G-M6-EXT |
| RISK-17 | Collusion in market tiers (F12) | Low (gated) | conduct controls before W3 | market lead | G-M5-MARKET |
| RISK-18 | Fooled gate or vacuous liveness (F11) | High impact | INV-VV-01; mutation audit | verification lead | KILL-VV-FOOLED |
| RISK-19 | Oracle transcription error pinned as truth (the Haverly-2 class) | Medium | two-source promotion; full-precision regeneration | verification lead | G-VV-RGO-03 |
| RISK-20 | Seal leakage through a surface or what-if projection | High impact | out-of-process arena; twin-history tests; Actor-only what-if | gym lead | G-SP-05; G-GYM-06 |
| RISK-21 | Forking paths: a `StudyDecl` changed after looking at data | Medium | `DesignId` before execution; fresh server-held blocks; α-spending | gym lead | G-GYM-05; refusal 705 |
| RISK-22 | Licensed standards unobtainable (API MPMS 11.1, API 581, ASTM) | Medium | open equations and invariants; custody-grade claims refused | owner + counsel | OPEN-OWN-04; ORC-26, -36 |
| RISK-23 | A gate precedes its slice, so it is unpassable or vacuous (FE-03, FE-16) | Medium | INV-VV-06, INV-VV-07 at registry load | verification lead | §66.1 |
| RISK-24 | Gym output misused as operating advice (F14) | High impact | hard-false flags; no OT path | owner | INV-WAR-5; G-VV-RG0-07 |
| RISK-25 | Public-lane exposure from publishing inferences about named sites (C081 VER, C109 PART) | Medium | publication guard in Part VII (§52.5); Tier-A-only promotion for EIA-derived market factors, DR-X1-17 tiers elsewhere (§49.3) | counsel | G-VV-RGR-03 |
| RISK-26 | Canadian governance unresolved (C103, C104 PART) | Medium | Canadian sites at A2 + P only | counsel | OPEN-OWN-21 |
| RISK-27 | Nightly toolchain or FS leaf build failure on `nightly-2026-08-31` [U] | Medium | FS leaves behind a worker on FS's nightly (FE-08) | owner | G-SUB-RESOLVE |
| RISK-28 | Licence rider for hosted LLM agents (mining RISK-17) | OPEN | internal evaluation only | owner + counsel | OPEN-OWN-05 |
| RISK-29 | Regulation changes mid-build (RFS editions, SRE reallocation, GHGRP repeal) | Medium | bitemporal `RuleEdition`; no silent defaults | regulatory lead | G-REG-01 |
| RISK-30 | Verification cost exceeds the budget | Medium | tiered cadence; RG0 and RGR never leave PRs | verification lead | KILL-VV-COST |
| RISK-31 | Owner-ruling latency (F16) | Medium | scoped defaults; escalation at the blocking gate | owner | §69.1 |
| RISK-32 | An objective misencoded: a score that ranks exposure, windfall or an information-free speculator as skill (EDR GA-07, CD-04) | High | `OwnerValue` against the matched uninformed benchmark; attribution columns never ranked; FX-EDR-07 known answer | gym lead | G-GYM-03; G-XT-06; FE-34 |
| RISK-33 | An invalid qualification statistic: a selected streak, a dependent sample or a rule with a poor operating characteristic certifies a rate (EDR GA-01, GA-02, GA-14) | High | terminal block plus `AttemptLedger` or a confidence sequence; declared `SamplingModel`; OC declared per gate | verification lead | §64.10; §66.1; G-WAR-05; G-RET-06 |
| RISK-34 | A delivery receipt misread as a pass: a closed bead, an earlier arm or a fixture-only run treated as current qualification (EDR DL-01, DL-03, DL-04) | High | `GateRunRef` per scope; `ReceiptPredicate` readiness; integrated arms after their real producers | delivery lead | §65.3; BD-036; G-GYM-10; G-HSE-03 |
| RISK-35 | Schema drift across duplicated contracts: two hand-kept copies of one type, gate scope or table diverge (EDR-12, C07, C14) | Medium | generate schemas, gate scopes, delivery edges, doc tables and receipts from `forl-registry` records | owner | §65.3; G-QTY-01; BD-088 |

## 69. Open questions and the owner-ruling packet

### 69.1 The decision rule

Every OPEN item carries four things:
- an owner who can decide it;
- a deadline, stated as the gate or artifact it blocks;
- a fail-closed default that governs until it is decided;
- the evidence that would decide it.

**DESIGN (single home for ruling state, R2).** `registries/owner_rulings.toml` holds one row per OPEN item routed to
the owner, plus one row for OPEN-R1-04 (`owner_role = "lead"`; ratified by the lead role, P1 ruling S1 G01-Q9), whose
status §62.1's registry lock reads: `{id, alias, owner_role, question, options, deciding_evidence, default, default_digest, status = Default | Ruled{adr} | Superseded,
decide_by = {bead, date?}, recommendation, cost_of_default, reversible, blocks = {beads, artifact_classes,
refusal_codes}}`. §69.2, the ruling queue, §70.2 rule 7 and `docs/owner/packet.md` are generated from it. Its
consumers:
- `forl doctor --rulings` lists the defaults in force and the beads and claims each one holds back;
- every refusal whose payload names a ruling (914, 935, 508, …) resolves to its row (INV-SG-3);
- the ready-set selector and conditional-bead triggers that wait on a ruling read `status`, reported before any durable artifact is offered.

Lint: a row marked `Ruled` without its ADR file fails; an ADR without the row update fails; a refusal naming an
unknown ruling fails.

An item past its blocking gate is escalated at the next milestone review. Its default stays in force, and the plan
records that a default, not a decision, governs. Nothing is decided by silence. A ruling is recorded as an ADR,
continuing the spine's sequence after the highest ADR in force (ADR-029 at EDR close, so the next is ADR-030, §0.3); the number is assigned at ruling time. The packet goes to the owner before Commit 1 (P-02; by_agy §5 #12).

### 69.2 The owner-ruling packet OPEN-OWN-01..21

IDs follow meta §6 in order, zero-padded, plus OPEN-OWN-20 (U09) and -21 (OPEN-WAR-04) (spine §6; FE-24). Defaults
are meta's as amended by FE-17. **Bold** in the "Blocks" column marks a durable-output blocker, scoped to the
artifacts named.

**Ruling queue (DESIGN, initial defaults).** BD-001 renders this queue from `registries/owner_rulings.toml` in
blocked-artifact order, with date-bound requests first. Milestone dates are indicative (§70); the named bead
or gate binds. The deciding roles below route evidence to the owner unless already delegated. OPEN-DATA-03 and
OPEN-DEL-02 are one item: one `owner_rulings.toml` row keyed OPEN-DATA-03 with alias OPEN-DEL-02; a duplicate row is
refused.

| Ruling | Decider | Decide by | Lead recommendation | Cost of keeping the default | Reversible? |
|---|---|---|---|---|---|
| OPEN-DATA-03 / OPEN-DEL-02 | archive owner | 2026-12-15 · BD-002 / BD-289 | Use the two-store default, including one off-site | Capture proceeds; verify both copies before archive closure | Yes |
| OPEN-OWN-15 | owner | before BD-020 | Ratify the four premises after reviewing attribution | Registries carry lead-default attribution | Yes, by ADR |
| OPEN-DEL-01 | delivery lead | before BD-014 / BD-015 | One canonical policy (EDR CD-22 item 6; §52, §70.16): two independent RFC 3161 receipts, labelled `timestamp_policy = TwoIndependentTsa`, which G-M0-FORECAST requires. The named weaker fallback, one TSA plus a public git hash, is labelled `timestamp_policy = SingleTsaPlusGit`, reported as that weaker guarantee and not counted toward the two-receipt requirement; a git commit timestamp alone is never independent evidence | One receipt is insufficient for the public registration count | Before registration |
| OPEN-OWN-02 | owner | before crate or pack publication; BD-248 | Keep the provisional prefix until the namespace is ruled | No public crates or production shared packs | Cheap before publication |
| OPEN-OWN-16 | owner | before BD-026 budgets | Use 32 core-hours nightly, with per-job receipts | Throughput and campaign size remain capped | Yes |
| OPEN-SEC-01 | owner / security lead | after OPEN-OWN-19 and before signing a release | Keep tool selection coupled to signer ruling | No release-signing tool ships | Yes before key provisioning |
| OPEN-OWN-07 | owner | before BD-016 outreach commitments | Coexist and run parity | No replacement positioning | Yes |
| OPEN-OWN-03 | owner / sponsor | before BD-228 or M1 branch review | Keep public branch resourced until signed intake | Pilot branch waits | Yes before data intake |
| OPEN-DEL-03 | delivery lead | before BD-077 (M0) | Name two reviewers by role under DR-X1-9 | KILL-M0-1 reviewer arm stays Pending | Yes |
| OPEN-OWN-18 | owner | BD-059 evidence, before BD-282 | Ratify ADR-026 after BD-058's receipt | No frozen schema or durable C0 receipts | Migration after freeze |
| OPEN-OWN-04 | owner / counsel | before BD-135 public MX1 claims; BD-248 | Use current hooks and Internal lanes; verify EIA-17 metadata for LQ-R2G-3 | MX1 rights-restricted claims and F7r stay Internal; production packs wait | Yes before release |
| OPEN-OWN-05 | owner / counsel | before hosted BD-200 access or first distribution | Keep internal evaluation pending whole-suite review | External access and distribution wait | Yes before distribution |
| OPEN-OWN-06 | owner | before BD-159 audience freeze | Start with LLM tool agents and keep RL gated | RL remains an annex | Yes |
| OPEN-OWN-08 | owner | before BD-150 and BD-184 | Use W1 Planning first | W2/W3 wait for their evidence | Yes before seal |
| OPEN-OWN-09 | owner | before suite extraction; BD-023 crate policy | Keep schema-compatible Cx-free crates local until two siblings commit | Shared crate extraction waits | Yes before extraction |
| OPEN-OWN-12 | owner | before BD-240 public-facing board | Use the private board and public dev lane | Confirmation board stays private | Yes before publication |
| OPEN-OWN-17 | owner | BD-096 evidence; before the inequality arm of G-M2P-PARITY | Keep solver-only default until independent checker and pinned QP evidence | §69.4 | Yes before parity commitments |
| OPEN-OWN-20 | owner | before BD-193/239 realism claims | Use HCW1/HCW2 with negative controls and frozen input/target split | Realism claims stay within evaluated scopes | Yes before publication |
| OPEN-OWN-19 | owner / security lead | before BD-286 | Use air-gapped rehearsal and evaluate the Ed25519 candidate | Dev keys only; no durable signatures | Before the ceremony |
| OPEN-OWN-21 | owner / counsel | before any Canadian tier above A2 + P; BD-234 | Keep Canadian sites at A2 + P until jurisdiction evidence | No higher Canadian authority | Yes before activation |
| OPEN-OWN-10 | owner / chemistry lead | before taking BD-266 evidence into kinetic graduation | Keep refining-local kinetics behind the graduation bead and co-file the upstream ask | No upstream graduation; base stocks stay in scope | Yes |
| OPEN-OWN-11 | owner / counsel | before commercial ceilings above A2; BD-271 | Maintain A2 through M4 and one level lower for SEV2 | Commercial ceilings stay low until veto evidence | Yes before ceiling release |
| OPEN-OWN-14 | owner | before BD-262 marked promotion | Require the four FE-21 checks and mark-free cross-check | Flagship Reliability stays raw until qualification | Yes before promotion |
| OPEN-OWN-01 | owner / counsel | before BD-234 promotion or external dispatch BD-271 | Use option (a) | Activation waits within the authority boundary | Yes before activation |
| OPEN-OWN-13 | owner / counsel | before any non-null BD-271 adapter | Keep null dispatch until liability is ruled | External dispatch unavailable | Yes before enablement |

| ID | R1 alias | Question | Options | Fail-closed default | Deciding evidence | Blocks |
|---|---|---|---|---|---|---|
| OPEN-OWN-01 | OPEN-OWN-U02 | What "end to end autonomously" (E002) means for a real company | (a) gym G + P + A2; (b) (a) + E for SEV1 information classes in FORL's ledger after G-WAR-05; (c) (b) + external-write SEV1 classes (BET-14b: DC-LAB, DC-SCHED, DC-WO and DC-DQ's CMMS requests), then REV1 commercial classes at A3 with a veto window, on a post-M2 pilot write lane at M5+; (d) no real-world delegation milestones | (a): `forl-warrantd` dormant, `null` dispatch only, G-WAR-05 kept conditional. No option schedules plant-operations autonomy (C118 PART; E025) | counsel on Band C (C088–C090); BET-14a/b; approver OC curve; principal lifetimes (DR-X5-7); DR-06 | `forl-warrantd` activation; `dispatch-*` beyond null; BET-14b |
| OPEN-OWN-02 | OPEN-OWN-U08; OPEN-R1-01 | Crate, code and pack prefix | `forl-`/`FORL-REF-`; `frefine-`/`FREF-REF-` | `forl-` in plans and internal crates (the source digest excludes the prefix (§54.1), and §60.9 lists the `FREF-REF-nnn` aliases. Naming rationale in ADR-001 (§0.8)); nothing published | 13 exact crates.io checks per prefix, historical (FE-12) | **crate publication; emission of `forl-refining-v1-*` and `forl-pc-v1-…` packs; minting `SpeciesToken`/`PackId` into any shared store; the G-M3-MATDB re-run.** Reading FS ids is not blocked (FE-07) |
| OPEN-OWN-03 | OPEN-OWN-U01 | Pilot target and sponsor | 20–80 kb/d regional or specialty; mid-size complex independent; Canadian; none | `p_pilot = 0`; M2′ resourced; outreach from WK0. `p_pilot ≈ 0.85` is an elicited sensitivity crossover, not a probability (FE-04) | a signed NDA and sponsor | the M2-PILOT branch; G-DATA-01..03 |
| OPEN-OWN-04 | OPEN-OWN-U12 | Licences: Tier B, Tier C, licensed standards (API MPMS 11.1, API 581, ASTM D2270/D4737), redistribution of derived parameters. LQ-R2G-3 (EIA own-survey): does FE-09's internal rule cover EIA-878/888 (`SRC:EIA-17`) with no third-party values? Proposed default: Tier A when API v2 metadata identifies no third-party source, [U] pending the metadata check. F7r stays Internal pending the owner ruling. | buy; user-supplied hooks; exclude | Tier B fetched at run time; Tier C internal; open equations plus user-table hooks; derived parameters internal (DR-08; OPEN-R1-08) | counsel; the EIA footnote check (DR-X6-5) | **any pack or public product containing Tier-B bytes or derived parameters; custody-grade parity (ORC-26 licensed, API 581 RBI, ORC-36); public MX1 claims; with OPEN-OWN-02, the M3 `refining-v1` pack row (G-M3-MATDB; lead ruling on Part VIII)** |
| OPEN-OWN-05 | — | Licence rider (MIT with the OpenAI/Anthropic rider, on asupersync and every pinned suite repo): hosted LLM agents calling `forl-mcp`, and FORL's distribution terms and whether it is a derivative work (the rider requires distributions to carry it unmodified) | clear; internal only | internal evaluation only; FORL is not distributed until ruled | counsel (mining RISK-17) | external or hosted-agent access to `forl-mcp` and the arena; any distribution of FORL code |
| OPEN-OWN-06 | OPEN-OWN-U13 | Primary gym consumer | LLM tool agents through optimizers; RL; both | LLM tool agents first (C128 VER); RL in the annex behind KILL-GYM-RLREF | token arithmetic (2M vs 24M tokens per refinery-year, TOY); G-SP-03a | `forl-gymnasium` priority; per-lane throughput targets |
| OPEN-OWN-07 | OPEN-OWN-U10 | Relationship to incumbents | coexist and parity-test; replace | coexist; NONGOAL: competing as a planning, scheduling or simulation product (C114 PART) | pilot RCN0 parity | positioning; P-23 non-goals |
| OPEN-OWN-08 | OPEN-OWN-U03, -U11 | First world and clock; when multi-company markets enter | W1 Planning first; Ops first; W3 early | W1 Planning; W2 board at M5; W3 behind KILL-GYM-W3 | DR-X3-10; KILL-GYM-SEAT; KILL-GYM-W3 | W2/W3 battery scheduling |
| OPEN-OWN-09 | OPEN-R1-10 | Shared suite crates (`gym-contract`, basis algebra, opt) | shared now; local and extractable | local, schema-compatible, Cx-free; extract once two siblings commit | sibling commitments (UA-FORL-17..19) | suite extraction |
| OPEN-OWN-10 | — | Interim lumped/LHHW kinetics vs `chemistry:ADR-010`; the specialty boundary | exception; defer | refining-local behind a graduation bead plus a co-filed `UA-*`; base stocks in, finished lubes out | chemistry's ratification | moving kinetics to FrankenChemistry |
| OPEN-OWN-11 | DR-13 | Ceilings per decision class; REV1 commercial classes (DC-SPOT, DC-HEDGE, DC-RIN-TRADE) after M4 | only INV-WAR-12-admissible options: repair (a), REV1 commercial classes capped at A2; repair (b), up to A3 only with a proven veto-before-binding window; or one level lower for every SEV2 class (FE-17) | one level lower for every SEV2 class; REV1 commercial classes at A2 through M4 | INV-WAR-12; evidence that a veto window closes before binding | ceiling rows in `decision_classes.toml` above A2 for commercial classes |
| OPEN-OWN-12 | — | Public leaderboard and seed custody | private; public dev lane; fully public | private board; confirmation seed root held server-side; public dev lane only | data-rights review; G-GYM-05 | public boards |
| OPEN-OWN-13 | — | Liability for dispatched effects | insure and enable; none | `null` adapter only | counsel | any non-null dispatch adapter |
| OPEN-OWN-14 | — | IW-27 random-horizon γ | per season kind; global | γ = the declared per-period discount **factor** (e^{−rΔt} or (1+r_eff)^(−Δt) for Δt in years (§37.6)), never the rate r = WACC (FE-32 erratum to IW and by_agy). A disagreement withholds promotion | IW-27 on M4 seasons | Reliability and Capital promotion |
| OPEN-OWN-15 | — (C023, C024 VER) | Unattributed premises: no real-time control, no private data at start, no FrankenSim fork (ADR-022, §0.8), the loss ordering | confirm; amend | confirm all four as written in MOR_CASE §0 | an owner statement | **recording the NONGOAL rows, ADR-022 and the data-lane schema as owner-attributed; until ruled, durable registries mark them `attribution = lead_default`.** A reversal reopens PQ-4 or PQ-5 (C023) |
| OPEN-OWN-16 | — | Verification compute | 32 core-hours nightly; other | 32 core-hours nightly; RG0 and RGR on every PR | BET-VV-04 | KILL-VV-COST thresholds |
| OPEN-OWN-17 | — (C008 VER) | Admission of non-suite pure-Rust solver crates, starting with Clarabel 0.11.1 (FE-17's scope) | admit with pins and an independent checker; suite-only | **fail-closed:** the M0 spike runs in scratch or dev only; no production `Cargo.toml` links Clarabel until ruled; `fsci-opt` and `fmine-lp` are the fallbacks. The cost of this default is named in §69.4 | C008; DR-X2-12 | **any production manifest linking Clarabel (FD-09); the G-SUB-OPT re-run for a Clarabel backend.** It does **not** block G-SUB-OPT at M1 on `fsci-opt`/`fmine-lp` (§61.6), M1 confirmation minting (OPEN-SEC-02 is DESIGN, §63.9), or FD-21 (OPEN-OWN-19) |
| OPEN-OWN-18 | OPEN-R1-03 (OPEN-C0BASIS-01) | Confirm the C0 basis | element amounts; split mass and µmol | element amounts (LC-1; ADR-026), confirmed by the Rust 10⁵-step HT/SRU/FCC property test. DR-01 is RESOLVED-pending-owner-ratification (FE-31) | DR-01; the property test | **`StreamState` freeze; store tables with conserved columns; receipts carrying C0 ledgers** |
| OPEN-OWN-19 | OPEN-R1-05; OPEN-WAR-03 | Signer custody, algorithm and the FD-21 signature crate (one decision: the crate follows the algorithm) | air-gapped host with Ed25519; HSM or enclave; for the crate, the suite precedent `ed25519-dalek =3.0.0` (frankensearch `Cargo.toml:186` @ `8de81f7f`; [U] on FORL's nightly) or another pinned crate | air-gapped `forl-signer`; algorithm by ADR, Ed25519 a candidate; FD-21 provisionally pinned for **non-durable** M0–M1 dev keys only | DR-X5-1 | **production human-root keys and the key ceremony; durable keys or tokens signed through FD-21; the signature dependency slot of `forl-verify` and the Warrant verifier** |
| OPEN-OWN-20 | OPEN-OWN-U09 | How gym realism is validated without private data | hindcasts against EIA/EPA/CER aggregates; deep-research examples; published cases | HCW1/HCW2 hindcasts with declared inputs vs scored outputs and a negative control. No leaderboard claims realism beyond them | G-M1-HINDCAST-W1; G-M2PUB-HINDCAST; C014 PART | any realism claim on boards or public products |
| OPEN-OWN-21 | OPEN-WAR-04 | Canadian governance: CSA Z767, E2 Regulations, provincial rows (all [U]); C103, C104 PART | rule per jurisdiction; defer | Canadian sites run at A2 + P only | counsel; C103, C104 | Canadian rows above A2 + P in `human_acts.toml` and `decision_classes.toml` |

### 69.3 What each OPEN-OWN-01 option changes

The full option-by-option matrix (`(a)` default through `(d)`: `forl-warrantd` state, adapters, classes above A2,
binding gates, bets tested, and counsel/owner prerequisites) has its single canonical home in Part VI `§46.4`
(with phased rollout in `§46.5`). **Invariant across all four options:** FORL never writes to ISA-L0..L2 or SIS,
never schedules a plant-operations autonomy milestone, never delegates any never-delegable act in `human_acts.toml`,
and under `(c)` permits A3 commercial classes only with a proven veto-before-binding window (`OPEN-OWN-11` repair (b)
and `OPEN-OWN-13`).

### 69.4 Durable-output blockers (FE-17)

Only OPEN-OWN-02, -04, -15, -17, -18 and -19 block durable output, each only for the artifacts named in §69.2.
OPEN-OWN-03 does not: the pilot sponsor decides a branch, not a format. M0–M1 work proceeds under the defaults. The
registry lock (ADR-017; its condition has one home, §62.1) holds every frozen schema until OPEN-OWN-18, OPEN-R1-04
and the R1 rulings it lists are decided; a durable write under the lock refuses 304 `freeze_without_ruling` (§60.9).

**What OPEN-OWN-17's fail-closed default costs (named for the owner; lead ruling on Part IX).** Until the owner rules,
no production manifest links Clarabel or any other QP solver, and the suite has none. So:
- reconciliation is equality-constrained WLS only; inequality-active cases refuse with 935 `opt_backend_not_admitted`
  (exit 4; the payload names this ruling) or are reduced (OPEN-NUM-01, §61.6), and any solve routed to a backend
  without an admission receipt refuses 935 likewise (§60.9);
- RCN0 parity (G-M2P-PARITY) with a site whose own reconciliation uses inequality bounds waits for the ruling;
- M1 LPs run on dense `fsci-opt` linprog with `fmine-lp` as checked fallback, with a named risk of missing p95 < 1 s on
  the medium monthly LP (OPEN-NUM-02; on a miss, PDLP screening with checked bounds and a size-restricted planning
  class, with no optimality claim);
- KILL-M3-SOLVER's fallback is the M1 backend, not Clarabel (§67.2).

### 69.5 MOR unknowns U01–U13

| U | Unknown | Disposition |
|---|---|---|
| U01 | Pilot data, when and from whom | OPEN-OWN-03 |
| U02 | Intended real autonomy level | OPEN-OWN-01 |
| U03 | Which decision clock first | OPEN-OWN-08 |
| U04 | Whether the asupersync 0.7 / FA 0.5 split blocks one binary | **Closed by design:** ADR-013 version islands. Core on `=0.7.0`; MCP an island on 0.6.2 until UA-FCHEM-19; FA a subprocess under every choice (C010 PART). G-SUB-RESOLVE monitors it; it reopens at UA-FCHEM-19 |
| U05 | Achievable speed per fidelity | BET-02 / G-SP-03a (rate) and G-SP-03b (fork latency, Day clock): an M0 spike; plan on 100 refinery-years per core-hour; F-SPD below 30. 2,124 is a kernel-only bound (DR-X4-12) |
| U06 | Whether pure-Rust LP/MILP reaches PIMS-class scale deterministically | BET-06 / G-SUB-OPT / DR-05. M0 spike (b), run on every candidate cold backend, decides whether a dual simplex is pulled forward on the best admitted one; G-M3-SIMPLEX is conditional. PIMS-scale parity is evaluated at M3 (HYP-B5-D1), never assumed |
| U07 | How much physics must be molecular | BET-01 / BET-19 / ADR-019: 5 °C attributed basis plus an MTHS segment in the loop; L3 offline, admitted per unit by evidence |
| U08 | Prefix | OPEN-OWN-02 |
| U09 | Realism without private data | OPEN-OWN-20 |
| U10 | Incumbents | OPEN-OWN-07 |
| U11 | One refinery, company or market | OPEN-OWN-08 |
| U12 | Licences of assays and standards | OPEN-OWN-04 |
| U13 | Primary gym consumer | OPEN-OWN-06 |

### 69.6 Named OPEN items with fail-closed defaults

| Item | Question | Fail-closed default | Cheapest decisive test |
|---|---|---|---|
| DR-01 | C0 encoding (→ OPEN-OWN-18) | element amounts; no freeze before the property test | the Rust 10⁵-step HT/SRU/FCC property test |
| DR-02 | Cohorts on CoA and specialty product tanks | events plus a certificate on tank state | a two-batch specialty fixture, mixed vs segregated |
| DR-03 | IMP-1 and the PADD 5 archetype at M1 | M1 batteries only on IMP-1-admitted archetypes; a closed-form MX2 only with an `Elicited` slope and no confirmatory claim | IMP-1 on the three archetypes from EIA-820 capacities |
| DR-04 | IW-01 damage mechanisms at M1 | slots now; cards scored at M4; an M1 diagnostic with no ranking weight | G-M1-REVEALED-SLATE with and without an integrity term |
| DR-05 | Custom dual simplex | only on a measured miss | the M0 spike, then an M2 warm-start and SLP benchmark |
| DR-06 | Real-world delegation milestones (→ OPEN-OWN-01) | none scheduled for plant operations; Band C by ruling | counsel; C118 scope (LC-6) |
| DR-07 | RGX-02(a) as a blocking gate | runs before every publication; reproduced above-MDE findings block; a clean run earns no credit | BET-16 blinded A/B with two seeded non-FOIL loopholes plus honest controls |
| DR-08 | Redistributing EIA-derived parameters | internal only. LQ-R2G-3 (EIA own-survey): does FE-09's internal rule cover EIA-878/888 (`SRC:EIA-17`) with no third-party values? Proposed default: Tier A when API v2 metadata identifies no third-party source, [U] pending the metadata check. F7r stays Internal pending the owner ruling. | EIA footnote / API v2 metadata for `RWTC`, then counsel |
| DR-09 | A known model-form reversal at M1 | `ModelConditional` advisory at M1 and gating at M3; any **known** reproducible reversal narrows the claim at once | re-run the M1 pair on one admissible critical variant |
| DR-10 | M2′ breadth | a few deep, frozen archetypes (count declared in the DR-10 record before the extrapolation; undeclared → 506 naming `m2prime_count`) plus the three specialty archetypes (§70.7) (C134 PART) | person-days and core-hours per qualified archetype at M1 exit |
| DR-11 | Scope of the first claim | the single feasible contrast first, then G-Q001 with its narrowed exit | the DR-X3-10 dev-lane variance measurement |
| DR-12 | Anchoring on the gym's critical path | gym v0 on named synthetic worlds | G-M1-ANCHOR-LIFT |
| DR-13 | REV1 commercial classes after M4 (→ OPEN-OWN-11) | A2 through M4 | a veto-window ADR |
| DR-X3-10 | M1 statistical endpoint | no M1 power or leaderboard claim; T1/T3 stay TOY | dev-lane σ_paired for the agreed contrast, counting invalid seeds |
| DR-X7-7 | B7 probe receipts | probe-only numbers are DERIVATION [U] | scripts, sha256 and six outcome vectors placed in `evidence/` |
| DR-X7-14 | `forl-verify` completeness (OPEN-R1-11) | digest chain plus C0 only | the three traces of §64.8 |
| DR-X7-17 | Market-rung effect on power | B7's CRN figures apply only where IMP-1 admits MX1; MX2/MX3 batteries measure their own variance | one contrast at MX2 on an isolated region where IMP-1 rejects MX1 |
| DR-X2-9 | Heavy, H₂ and aqueous thermo (OPEN-R1-12) | `ModelledUncalibrated`; not L1-gateable; off qualified boards | calibrated oracles for those regimes |
| DR-X2-10 | G-SUB-FA sizing | 3,000-entry budget until the derived post count is measured early in M1 | the fold-and-split post count |
| OPEN-CLK-01 (§25.4, single home; alias OPEN-TIME-01, §57.8; DR-X3-11) | Same-tick priority classes: B1 names them but does not enumerate them | Part III's ten-class order: 0 Close, 1 Expire, 2 Exogenous, 3 Commit, 4 Collect, 5 Release, 6 Authority, 7 Execute, 8 Wake, 9 ApplyMove; with the Class-9 role order it populates `registries/priority.toml`. Class-9 conflicts (lead ruling, R1): when two seats' moves claim one resource in one tick, the first claim in canonical role order wins (safety roles first: Hse, then Reliability, …), the loser is refused 702 `same_tick_conflict` naming the winning move, and the order is a declared gym parameter a study may vary. Ties break on the stable Digest32 id; validity windows are half-open; an undeclared pair refuses 944 `event_order_ambiguous` (§60.9). G-CLK-ORDER reports swap sensitivity, and a battery that moves > MDE/10 under an adjacent-class swap is not gate-eligible | G-CLK-ORDER permutation results on the M1 batteries |
| OPEN-TIE-01 (§27.11) | The `fmine-recon` pin: `7ccdef62` lacks the `bias`, `identifiability` and `certificate` modules | **Ruled by the lead:** the pin moves to `fmine-recon@a99a6eccb5` with provenance (ADR-022); the FD-15 row has landed (§59.3). Part III's fail-closed default stays for any module a lift has not yet reproduced: lift only modules present at the pin, and refuse identifiability-dependent outputs with 205 `reconciliation_unidentifiable` (§60.9) | a passing G-TIE-LIFT at `a99a6eccb5` |
| G-M4-CALIB-CLAIM (ADR-028; Part XI OPEN-DEL-04) | When can calibration be claimed? ≥ 24 resolved prospective quarters cannot exist within the M0–M6 calendar (about 12 by M6, §70.14) | the claim arm stays open; every forecast-consuming surface uses §66.6's named uncalibrated fallback and says so; G-M4-CALIB-MECH alone is the M4 exit item | the quarterly re-test; it promotes automatically once ≥ 24 resolved quarters are spanned and the cluster-robust sequential interval lies wholly inside [0.72, 0.88] (§10.6; lead ruling R4-13) |
| OPEN-DATA-01..05 (§48–§52) | Fenceline: per-file licence of mixed-terms pages (01); unknown-terms state and district rows (02); the named durable archive store (03); the Subpart MM sanity band (04); publication-guard parameters (05) | as stated in Part VII: internal until counsel (01, 02); G-DATA-SNAP-00's durability arm 00b passes on two operator-owned non-scratch copies on different media, one off-site, and WK0 closes on them (03; owner-routed, ruling requested by 2026-12-15; capture, arm 00a, never waits on it, and the EP 724 and CSB capture beads stay first in WK0); out-of-band values open a review item and never feed a fit (04); threshold 3, F4s internal, relay only of records already public (05) | counsel (01, 02, 05); the operator's store choice (03); RR5 source check (04) |
| OPEN-VV-01 | FS harness dev-dependencies under the admitted toolchain (B7 OPEN-B7-1) | lift minimal provenance-headed traits; no unpinned FS path dependency | an isolated harness graph receipt |
| OPEN-VV-02 | Licensed oracle standards (OPEN-B7-2; → OPEN-OWN-04) | open equations and invariants; custody-grade parity refused | the owner's licence decision |
| OPEN-VV-03 | CI budget and cross-ISA runner (OPEN-B7-3) | 32 core-hours (OPEN-OWN-16); C0 cross-ISA on an x86-64 runner plus local aarch64 before every milestone gate | paired native receipts with measured cost |
| OPEN-VV-04 | Mutation tool on nightly `fs-qty` (OPEN-B7-4) [U] | independent held-out mutants with tool-specific admission; a scripted AST-mutation harness if the tool fails | a tool admission run |
| OPEN-SPEC-01 (ruling 24; §17.12–§17.13, §66.5) | Deep-research case #8's identity, the solvent and anode-coke oracles, and the IW-30 type owner | specialty claims stay `Pending` and `ModelledUncalibrated`; G-M2PUB-SPEC stays Pending; nothing is invented | the owner names case #8 and the oracle sources; BD-374 then runs O-12 and the user-hook VI |
| OPEN-M6-01 (ruling 25; §66.6, §67.2) | The metric, normalization, DOE domain and speed target of G-M6-CALDOWN's 1.5% arm, and the per-unit latency and fragility limits of KILL-M6-L3 | recorded by BD-274 at the M5 split as the OPEN-M6-01 row of `registries/owner_rulings.toml` (deciding role, `decide_by = {bead: BD-274}`, default, deciding evidence; ruled by ADR); the admitted L1/L2 path governs every claim meanwhile | the ruling at the M5 split, then one L3 → L1 comparison on the declared domain |
| OPEN-VV-05 | LLM red-team cadence and budget (OPEN-B7-5, downgraded) | time-boxed campaign before a new confirmation battery; findings become FOIL-k only when reproduced; B7's ≤ $200 API cap is a proposal [U] | measured marginal discovery after BET-16 |

### 69.7 Refusal codes used in Part X (FE-06; R1 OPEN-R1-04)

Part IX §60.9 is the refusal registry, and its table is authoritative. Part X cites §60.9's numbers with their keys,
and the **key** governs if §60.9 renumbers.

| Key | R1 code (exit) | Used in Part X at |
|---|---|---|
| mass_closure, element_closure, energy_residual, outside_validity_box | 101, 102, 103, 106 (3) | G-VV-RG0-01, -02, -04 |
| not_observable_in_public_lane | 202 (3) | G-VV-RGR-03 |
| approver_budget_exhausted | 311 (7) | F9 |
| digest_mismatch / input_missing_or_unreadable | 505 (8) / 506 (5) | G-VV-RGR-02, G-M0-INTEGRITY, DR-10 (506 naming `m2prime_count`). Absence and alteration stay distinct (mining) |
| licence_taint, derived_redistribution_prohibited, matdb_licence_refused | 508, 509, 512 (7) | G-VV-RGR-09 |
| lookahead_violation | 510 (3); 708 and 811 are never-reissued aliases (811 = subcase `rule_edition`; §60.9) | G-VV-RGV-03, G-REG-01, G-RET-02 |
| green_without_live_evidence … bundle_mismatch | 601–603, 605–607 (8) | §64–§65. 607 is the only offline-bundle mismatch; 505 stays a live-input mismatch |
| confirmation_without_precommit | 705 (3) | RISK-21 |
| model_conditional_promotion | 714 (3) | G-VV-RGX-05, G-GYM-08 |
| unpaired_or_underpowered_comparison | 715 (3); 604 is its alias, never reissued | §64.10 |
| price_taker_inadmissible | 801 (3) | G-MKT-03 |
| EDR keys (§60.9 "EDR refusal keys"): `reservation_conflict` (306, exit 6), `probe_effect_to_live_sink` (401), `epoch_stale` (304), `policy_not_deployed` (312), `vintage_not_observed` (510), `reset_without_change_point` (206), `transfer_validation_missing` (212), `intervention_model_missing` (205), `avoidability_witness_missing` (704, exit 3), `reaction_matrix_not_conserving` and `apportionment_domain_exceeded` (102), `molecular_realizability_failed` (105), `method_observable_mismatch` (113), `executable_arbitrage_in_world` (606), `intraday_liquidity_breach` (841), `sanctions_ownership_unresolved` (813), `lcm_bounds_missing` and `customer_qualification_missing` (821), `gate_run_scope_mismatch` (601) | subcases of the codes shown; no code minted | G-SEC-01, G-WAR-04, G-XT-10, G-M0-INTEGRITY, G-RET-02, G-WAR-05, G-XT-09, G-SG-06, G-PS-01, G-XT-03, G-MKT-05, G-ACC-01, G-REG-06, G-ACC-02, G-XT-11, §64.7, §65.3 |
| P1 keys (§60.9 "P1 rows"): `operating_characteristic_undeclared` and `study_parameter_undeclared` (715), `auditor_not_independent` (601), `competing_tenant_shared_digest` (301), `freeze_without_ruling` (304) | subcases of the codes shown; no code minted | §66.1; G-M0-CROSSWALK, G-M0-FIDELITY, G-MKT-01, G-MKT-02; KILL-M0-1, KILL-GYM-PAIR, KILL-WAR-P, KILL-VV-MUTANT; G-VV-RGR-10; GRD-CONDUCT-01; §69.4 |
| no_claim_in_domain | 212 (3) | KILL-M1-ARCH fallback (§67.2) |

**Settled in §60.9 (cited here, not restated):**
- 507 is retired and never reissued (FE-04). A WIP-budget breach is a bead-tooling lint (G-VV-RGR-08), not a refusal.
- xtask lints and the bead importer exit with §60.9's exit meanings and no `FORL-REF` code: 2 malformed input, 5
  unreadable input, 6 ambiguous match, 8 a lint finding or digest mismatch. Four named exceptions carry registered
  codes; every other xtask check exits 2, 5, 6 or 8 with no `FORL-REF` code. The list is closed: a later xtask code
  needs its own named exception here (P3R-R1 ruling 4).
  - (i) The `xtask archive` family. Its verifier (BD-038) raises the registered 505, 506 and 601 subcases (§60.9) and
    relays with its `FORL-REF` code forl-registry's 902 `registry_load_rejected` for an `archive_snapshots.toml` row;
    its copier (BD-289) raises the registered 505 and 506 subcases (P1 G01-Q13).
  - (ii) `xtask check-licence` (BD-092) raises the 508, 509 and 512 subcases `check_licence_taint`,
    `check_licence_no_fit` and `check_licence_pack_refused` (exit 7; §57.7, §63.2).
  - (iii) `xtask check-deps`' L-11 admission-tuple rule (BD-039) relays forl-runtime's 901 `stack_lock_mismatch` with
    its code (exit 8; §60.5 L-11).
  - (iv) `xtask check-forl-claims` (BD-086, BD-088) relays forl-vv's 601 subcases (§65.4 lint 4) and its 602
    `tolerance_loosened` ratchet refusal with their codes (exit 8).
- Exit-review scripts exit 0 when the exit closes; 3 when it stays open or the generated inventory and the graph
  disagree (the phase law refusing closure, a domain-law refusal; the exit record is still written and lists each open
  producer); 2 on 919; 5 on 506 or 902; 8 on 505 or 601. Exit 9 is not used: an open exit is a determinate, recorded
  outcome. The exit record and the `refusal` log tell an open exit from a StudyLaw or Law refusal by refusal code.
- 205 `reconciliation_unidentifiable` (exit 3), distinct from 104: G-M1-RECON, OPEN-TIE-01, Appendix F.8.
- 915 `forl_catalogue_changed` (exit 6), distinct from 502; 505 wrong digest; 506 missing input (FE-06).
- 607 is the sole offline-bundle code: G-VV-RG5-03 passes only on 607 for an offline-bundle tamper.
- 919 `job_budget_undeclared` (exit 2).

### 69.8 Planned refinement passes

- A non-Claude locator audit of B4 §6.6 and B6 §7.6: a 12-claim audit by a Codex or Gemini pane (register, residual
  doubts).
- The H-000 bead with its executed fixture test (BET-13), and IMP-1 computed for the M1 archetypes (DR-03).
- At least two external plan-review rounds before beads are finalized at Commit 1, each diffed against the previous
  round until changes are marginal.

```
DRAFTER NOTES (D13, 13_partX.md)

Contradictions between sources and how they were settled
- B7 claims "only the union gives 8/8"; ADJ_cc3 ablation shows RGV has no unique kill. Followed ADJ (DR-X7-5).
- B7 lists FOIL-1..6 active; spine ADR-025/FE-16 scope FOIL-1 to M4, FOIL-5/6 to a defective lane, add FOIL-7.
  Followed spine. INT-cc3-20 (FOIL-1..4 on every battery) vs DR-I-M3 conflict recorded for D15 Appendix C.
- B7 RGX-02 as mandatory blocking search vs DR-X7-15 downgrade vs meta "RGX-02(a) before every publication":
  followed FE-11 (fixed foils and reproduced above-MDE findings block; extra catches measured; DR-07 OPEN).
- B7 KILL-VV-CEREMONY 25% trigger cannot fire under a 15% cap (DR-X7-16); used FE-11 wording.
- B5 GATE-PHASE-LOCK / REF-507 retired (FE-04, DR-23); WIP budget folded into G-VV-RGR-08.
- B5 GATE-M1-ORACLES "39/39" vs B7 phasing: followed INT-cc3-16 (subset per subcase, first-consumer phasing).
- B7 thermochem "C1 same-ISA" vs one-host ceiling: followed DR-X7-8.
- R1 §3.2 lists G-DATA-01 among M0 key gates while B5 places GATE-DATA-01..03 on M2-Pilot: registered on the
  pilot branch with outreach opened at WK0 (§5.4); flagged for D14.
- B4's historical 0/29 Clopper–Pearson derivation remains an illustration in F.7. G-WAR-04 uses only the live-salt OC in §66.5.
- B5 GATE-M4-CALIB "≥ 24 resolved quarters" cannot be met by M4; split per ADR-028 into G-M4-CALIB-MECH (M4 exit)
  and G-M4-CALIB-CLAIM (open; uncalibrated fallback) in round-1 integration.
- B1 GATE-SP-03 was internally inconsistent: 64 hourly 30-day forks in <= 5 s on 8 cores needs ~473 hourly
  refinery-years/core-hour, not 300 (D6 §24.9 derivation, re-checked here: 46,080 steps / 40 core-s =
  1,152 steps/core-s x 3,600/8,760 = 473.4; 7.9 s at 300; 23.7 s at 100). Lead ruled a split:
  G-SP-03a (rate; >= 300; interim 100; F-SPD < 30) and G-SP-03b (fork latency; Day clock with event zoom).
  A bare G-SP-03 / GATE-SP-03 in any Part means both. The Day-step cost ~ hourly-step cost is [U] until the
  M0 spike measures it. D6 §24.9/§25.9 and D5 §20 still cite "G-SP-03" and resolve under that rule.
- Lead ruling on D11 applied: G-M3-MATDB needs OPEN-OWN-02 AND OPEN-OWN-04; internal fitted packs go through
  FORL's catalogue only (§66.6, OPEN-OWN-04 row). §70 (D14) must match.
- Lead ruling on D6 applied: OPEN-TIE-01 resolved to fmine-recon@a99a6ecc with provenance (ADR-022); D12 adds the
  FD row; D6's fail-closed default stands until it lands. OPEN-CLK-01 carried with D6's nine-class default.
- §66.9 registers 57 rows of gates and §67.2 11 kills that other Parts minted (D2, D4, D5, D6, D7, D9, D11, D12),
  summarized from the drafts as they stood at 23:12 to 23:20, while D2, D4 and D12 were still being revised; the
  defining Part stays authoritative. Re-grep at integration. Part VI adopts mining's G-HELM-1..7 as card guards
  without FORL ids; D9 to mint or alias them. One is cited with no predicate: G-DISC (§7.4). It fails closed; D2
  should define it or drop it. (G-WAR-07 is defined in §47.6 as G-MKT-07's liveness arm; round-1 integration.)
- Overlaps for the consistency pass: G-INTEG-04 = the M4 arm of G-VV-RGX-01; G-PS-06 is a slice of G-VV-RG2-05;
  G-SEC-01 overlaps G-VV-RG5-03 and G-VV-RG0-07 (token single use); G-TIME-01's same-tick tests overlap
  G-CLK-ORDER; G-PS-01 overlaps G-SP-01 and G-VV-RG0-01; G-NUM-01 overlaps G-VV-RG5-01 lints. Suggest each pair
  keep one id with the other as an alias.
- Refusal codes: per lead, D12 settles numbering. §69.7 now cites R1 §3.5 numbers with keys (key governs) and
  forwards the 507 re-key and FE-06's new codes to D12. D6's proposed 205 is not in R1 and is cited by name.

New IDs minted (area VV unless stated)
- INV-VV-06 (no gate precedes its slice), INV-VV-07 (foils and levers scoped to the battery), INV-VV-08
  (independence of expected values).
- G-VV-RG2-06 (commercial formula and exposure fixtures, M2; FE-10).
- RISK-08..RISK-31 (RISK-01..07 = PM-1..7 per R1; RISK-08/09/10 = PM-8/9/10).
- OPEN-VV-01..05 are R1's renames of OPEN-B7-1..5, not new; BET-VV-01..05 likewise.
- G-Q001 is the canonical form of GATE-Q001 under ADR-006 (FE-06 asked for a canonical row); its narrowed
  exit is an arm of the same gate, not a new id. G-SG-01 gym and surface arms likewise.
- Proposed registry file `registries/gates.toml` (not in R1's forl-registry list); D12 to place it.
- Proposed GateKind letters (P/K/R/F/I/A/D/X), separating control gates from claim gates.

- G-SP-03a and G-SP-03b (lead-ruled split of GATE-SP-03); alias G-SP-03 / GATE-SP-03 = both.

Proposals for D12 / the spine owner
- Refusals (R1 already has 604 -> 715 and 811 as a case of 510; restated, not new): 507 reserve-or-re-key as
  `wip_budget_exceeded` (exit 6); FE-06's reconciliation-identifiability and catalogue-changed codes unnumbered.

Cross-references assumed
- §11 (refusal registry and unknowns), §26 (PlanCertificate, checker), §27 (recon), §34–§40 (gym; G-GYM
  predicates must match D8), §41–§46 (Sightglass, Warrant, promotion steps, OPEN-OWN-01 detail in §46),
  §48–§52 (hindcasts HC-01..28, publication guard), §55 (thermo-bridge), §58 (LabRuntime), §61 (determinism),
  §62 (receipts), §70 (phases), Appendix C (DR register), Appendix F (power and bound derivations).
```
