# R1 review — cc_2 · Parts IX, X and the appendices (excluding Appendix I)

**Reviewer:** cc_2 (Claude; drafted Part XI, so Part XI is not reviewed here).

**Scope.** I read these three part files in full:
- `planning/plan_parts/12_partIX.md` (§57–§63);
- `planning/plan_parts/13_partX.md` (§64–§69);
- `planning/plan_parts/15_appendices.md` (A–H and J–L; Appendix I belongs to cc_3).

I checked them against `COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md` (17,702 lines) and against `planning/PLAN_SPINE.md` §3, §6 and §9.

**Method.**
- Every `-` line below is copied exactly from the part file named in its target. Where a file line is long, the `-` line still quotes it in full.
- Cross-part checks were done by grep on the assembled plan. Line numbers prefixed `plan:` refer to the assembled file.
- I re-derived every number I cite. Where I could not verify a claim, I mark it **[U]**.
- This review re-opens no spine decision. Proposals 02 and 03 apply spine FE-17 *as written*, and they say so.

**Arithmetic and claims I checked and found correct.** None of these needs a proposal:
- W-QTY-1..4 and W-TIME-1. W-QTY-4 and F.2 are each correct for their own inputs; the inputs differ (see 25).
- The §61.4 dual-bound example and GB-NUM-1.
- The FA idempotency key: 58 bytes and 260 bits.
- Zero-failure sample sizes of 59, 299 and 2,995.
- The PD-02, PD-04 and ORC-33 figures.
- α-spending multipliers of 1.21, 2.41 and 3.33.
- N = 18,361 at σ = $39.86M and N = 8 at σ = $0.83M (ADJ_cc3 P3), and the factor 1.896.
- The Clopper–Pearson bounds. I recomputed the one-sided 95% upper bounds: 25/500 gives 0.0691, 10/100 gives 0.1637 and 20/100 gives 0.2772.
- G-SG-01's surface arm (≥ 36/40): 0.952, 0.629 and 0.076 at 95%, 90% and 80% competence.
- G-SG-04 at 4.9% and G-WAR-04 at 9.8%.
- G-SP-03: 473.4, 7.9 s, 23.7 s and 1.0 s.
- The E.1 totals, the D scores, the F.3 telescoping example and random-horizon identity, F.6 (126 days, σ ≈ 18), F.7 (473 and the e-process martingale), F.11 (42.16 cSt and $70k/d), J.4, J.7 and J.8.

---

## Summary table

| # | Severity | Category | One line |
|---|---|---|---|
| 01 | critical | correctness | RG0-06, RG0-07, G-WAR-01 and G-WAR-02 run before their slices exist; the INV-VV-06 loader refuses them, so M0 cannot close |
| 02 | high | consistency | Part X and Appendices C and L still treat Clarabel as the production LP backend, against FE-17 and §61.6 |
| 03 | high | architecture | OPEN-OWN-17's "Blocks" column blocks every non-suite crate and G-SUB-OPT's production pass. G-SUB-OPT cannot pass at M1, and the signer/CSPRNG slots are ambiguous |
| 04 | high | dedupe / correctness | Two incompatible `forl.receipt.v1` schemas (§62.6 vs §64.8), two `HostScope` spellings and two three-verifier tables |
| 05 | high | consistency | §69.7, RG5-03, G-M1-RECON, OPEN-TIE-01 and F.8 still use pre-§60.9 refusal codes (507 open, 205 "proposed", "505 or 607") |
| 06 | high | dedupe / consistency | Appendix G.2's FD ledger is stale: the `7ccdef62` pin, FD-18..20 unnumbered and FD-21 missing |
| 07 | high | correctness | Appendix A.2 swaps the members of `EvidenceLane` and `EventObservationClass` |
| 08 | medium | consistency | Appendix G.1 omits UA-FORL-20..27 |
| 09 | medium | correctness | §64.1 says RG0–RG3 alone kill 5/8; the §64.6 matrix shows 6/8 (5/8 is "drop B") |
| 10 | medium | correctness | Three gate rows carry two or more claim kinds, breaking §64.2's one-kind rule and G-VV-RGR-01 |
| 11 | medium | dedupe | Gates that duplicate one another (G-GYM-06/RGX-03, G-SR-TWIN/G-SP-05 and others) get one id plus aliases |
| 12 | medium | correctness | G-SUB-OPT's predicate and phase in §66.2 disagree with §61.6 (QDLDL is unconditional; "M1–M2") |
| 13 | medium | correctness | G-SP-08's wording cannot hold for thermo-bearing worlds; Part I's wording is correct |
| 14 | medium | dedupe | OPEN-TIME-01 and OPEN-CLK-01 are the same open item with two different defaults |
| 15 | medium | consistency | Part IX still uses the retired codename "Docket" (ADR-027) |
| 16 | medium | clarity | Stale section pointers: §66.9 (four rows), §58.4 → "§61.7" and §58.7 → "§62.5" |
| 17 | medium | correctness | A.2 and E.6 say "Every class ships at A2", contradicting spine §3's A1 caps and its no-agent classes |
| 18 | medium | correctness | A.2 and §61.5 describe stream keying without `SeedBlockId`, so confirmation seeds look derivable |
| 19 | medium | clarity | Conduits C1–C5 collide with determinism classes C0–C4 |
| 20 | medium | clarity | §60.7 omits `gates.toml`, `aliases.toml`, `forl-claims.json` and others; §65.4 points at invisible DRAFTER NOTES |
| 21 | medium | consistency | "R1 commercial classes" should read "REV1 commercial classes" (R1 is the research report) |
| 22 | medium | clarity | Dual-simplex trigger "≥ 2×" (§61.1) vs acceptance "≥ 5× warm-start" (G-M3-SIMPLEX): not stated which is which |
| 23 | medium | dedupe | Two different ID grammars (§60.9 and §66.1); neither parses `KILL-CVC` or `G-SP-03a` |
| 24 | low | correctness | Crate LOC total: rows sum to 419–698, not "≈ 431–698" |
| 25 | low | consistency | Two H-overflow derivations: 7.19 yr at 870 kg/m³ and 12.8 wt%, vs 7.24 yr at 850 and 13 wt% |
| 26 | low | correctness | CRN trim ratio: F.6 gives 30,334× while §64.10 gives 30,079×; the printed SDs give 30,079× |
| 27 | low | consistency | Appendices cite R2, R4 and R6 rather than RR2, RR4 and RR6, and use an undefined "[R]" label |
| 28 | low | correctness | Appendix J: EBITDA $6–12/bbl and the 335–370M RIN count do not reproduce from the rows; J.6 uses 365 days where J.1 uses 350 |
| 29 | low | consistency | The glossary uses the non-canonical `KILL-W3` |
| 30 | low | clarity | C.5 section pointers for FE-06 and FE-12 are stale |
| 31 | low | consistency | The registry-lock condition is listed differently in §62.1 and §69.4 |

---

## CRITICAL

### R1-cc_2-01 · Four M0 gates test crates that only exist at M1

- **Target:**
  - `13_partX.md` §64.5: `| G-VV-RG0-06 | M0–M1 fixtures; M3 title |` and `| G-VV-RG0-07 | M0 |`;
  - §64.12: `| M0 | \`forl-vv\` test package; RG0-01/03/06/07`;
  - §66.3: `| G-WAR-01 | M0 | K | INV-WAR-01, -03, -05 and -07` and `| G-WAR-02 | M0 | K |`.
- **Category:** correctness. **Severity:** critical.
- **Rationale.**
  - §66.1 defines INV-VV-06: "No gate precedes the slice it tests. The registry loader refuses a gate whose `prerequisites` name a crate or feature not in that phase's manifest (FE-03)."
  - The §60.3 crate table (Part IX) puts these crates at M1: `forl-truth`, `forl-conformance`, `forl-gym-contract`, `forl-ledger` ("M1 (unscored)"), `forl-tankage`, `forl-fa-bridge` ("M1 prequal; M3") and `forl-verify`. It gives `forl-warrant` "M0 (invariants); M1 full" and `forl-signer` "M0 (custody proof); M2 ceremony".
  - **G-VV-RG0-07** is set to M0, but its subjects include `truth` and `conformance`. Its predicate names `GymAuthority` (from forl-gym-contract, M1) and "a reused A2 token", which needs the dispatch record path.
  - **G-VV-RG0-06** tests `ledger, tankage, fa-bridge`, and all three arrive at M1.
  - Under INV-VV-06, either the `gates.toml` loader refuses these rows at M0 (and §66.3's M0 exit cannot close) or the loader is weakened. Either way the plan contradicts itself.
  - Part IX has already ruled the staging:
    - §60.4: "G-WAR-01 at M0 covers INV-WAR-1, -5 and -7 over the M0 workspace. Its INV-WAR-3 arm … re-runs at M1, when `forl-gym-contract` exists (FE-03)".
    - §63.9: "| G-WAR-01 | INV-WAR-1, -5 and -7 tests over the M0 workspace; INV-WAR-3 re-run at M1 (§60.4) | M0 |".
    - §63.3 gives M0 "an interactive presence step"; "The M2 ceremony adds the presence ceremony".
  - Part X §66.3 contradicts all of this. It also zero-pads `INV-WAR-01`, while Parts VI and IX write `INV-WAR-1`. Ids and aliases are exact strings (§60.9, `registries/aliases.toml`), so the padded form is a second, undeclared id for the same invariant.
- **Change** (`13_partX.md`):

```diff
@@ §64.5 RG0
-| G-VV-RG0-06 | M0–M1 fixtures; M3 title | C0 double entry. Physical, title and recognition ledgers are linked by explicit reconciling events with no plugs. The FA feed shape holds: ≤ 128 rows, ≤ 32 legs, ≤ 8,192 B, strictly increasing non-zero digests (FACT at the FA pin, X7 #25) | dropped leg; unsorted digest; `EACH` barrel stand-in / honest monthly feed passes | ledger, tankage, fa-bridge |
-| G-VV-RG0-07 | M0 | Authority by construction. Each `compile_fail` test has the intended diagnostic and a positive companion. `GymAuthority` ≠ `AuthorityProof`; `SealedTruth` is private; agent binaries have no `forl-signer` edge; one hard-false flags emitter. A2 tokens are single-use and bound atomically to one effect digest (FE-03) | forged `SealKey`; setter on a hard-false flag; a reused A2 token / clean boundary passes | warrant, truth, signer, conformance |
+| G-VV-RG0-06 | M1 (ledger, tankage and fa-bridge prequal fixtures; INV-VV-06); M3 title | C0 double entry. Physical, title and recognition ledgers are linked by explicit reconciling events with no plugs. The FA feed shape holds: ≤ 128 rows, ≤ 32 legs, ≤ 8,192 B, strictly increasing non-zero digests (FACT at the FA pin, X7 #25) | dropped leg; unsorted digest; `EACH` barrel stand-in / honest monthly feed passes | ledger, tankage, fa-bridge |
+| G-VV-RG0-07 | M0 arm: warrant `invariants`, signer `custody-proof`, no agent→signer edge, one hard-false flags emitter. M1 arm: truth, gym-contract, conformance, A2 tokens (INV-VV-06; §60.4) | Authority by construction. Each `compile_fail` test has the intended diagnostic and a positive companion. `GymAuthority` ≠ `AuthorityProof`; `SealedTruth` is private; agent binaries have no `forl-signer` edge; one hard-false flags emitter. A2 tokens are single-use and bound atomically to one effect digest (FE-03) | M0: setter on a hard-false flag; an agent binary linking `forl-signer`. M1: forged `SealKey`; a reused A2 token / clean boundary passes | warrant, signer (M0); truth, gym-contract, conformance (M1) |
@@ §64.12
-| M0 | `forl-vv` test package; RG0-01/03/06/07, RG2-01 (subset), RG3-01, RG5-01, RG5-02 (C0 cross-ISA), RGV-03, RGR-01..09, RGO-01..04; refuse-on-missing and tamper codes; minimal Warrant invariant tests and a signer custody proof (FE-03) |
+| M0 | `forl-vv` test package; RG0-01/03, RG0-07 (M0 arm), RG2-01 (subset), RG3-01, RG5-01, RG5-02 (C0 cross-ISA), RGV-03, RGR-01..09, RGO-01..04; refuse-on-missing and tamper codes; minimal Warrant invariant tests and a signer custody proof (FE-03). RG0-06 and the RG0-07 M1 arm ship at M1 (INV-VV-06) |
@@ §66.3
-| G-WAR-01 | M0 | K | INV-WAR-01, -03, -05 and -07 tests pass on the minimal M0 `forl-warrant` slice; registries load; INV-WAR-12 is checked at load; ceilings set by ADR | M0 does not close | forl-warrant, forl-registry |
-| G-WAR-02 | M0 | K | Key custody: no agent-facing binary reaches signer code; minting needs the presence ceremony; the M0 slice uses development keys only (OPEN-OWN-19) | signer offline-only, A2 only | forl-signer |
+| G-WAR-01 | M0 (INV-WAR-3 arm at M1) | K | INV-WAR-1, -5 and -7 tests pass on the minimal M0 `forl-warrant` slice; registries load; INV-WAR-12 is checked at load; ceilings set by ADR. The INV-WAR-3 arm (no gym type converts into `AuthorityProof`) re-runs at M1, when `forl-gym-contract` exists (§60.4; INV-VV-06) | M0 does not close | forl-warrant, forl-registry |
+| G-WAR-02 | M0 | K | Key custody: no agent-facing binary reaches signer code; minting needs the interactive presence step (the presence ceremony arrives at M2, §63.3); the M0 slice uses non-durable development keys only (OPEN-OWN-19) | signer offline-only, A2 only | forl-signer |
```

**Forwarded (outside scope):** Part VI (plan:10061 and plan:10072) also lists INV-WAR-3 at M0 ("G-WAR-01 | INV-WAR-1, -3, -5, -7"). cc_3 should align it.

---

## HIGH

### R1-cc_2-02 · Part X and Appendices C and L still assume Clarabel is the production backend (FE-17)

- **Target:**
  - `13_partX.md` §64.2: `- solvers: Clarabel IPM`;
  - §64.5: `| G-VV-RG2-02` ("checked Clarabel passes");
  - §66.3: `| Two M0 spikes`;
  - §66.6: `| G-M3-SIMPLEX`;
  - §67.2: `| KILL-M3-SOLVER`;
  - §67.4: `| BET-06 Clarabel`;
  - §68.2: `| RISK-04`;
  - §69.5: `| U06`;
  - `15_appendices.md` C.1: `| DR-05 |`;
  - `15_appendices.md` L.3: `| PDLP as the LP engine (X003)`.
- **Category:** consistency. **Severity:** high.
- **Rationale.**
  - Spine FE-17 (binding) says: "no production `Cargo.toml` links Clarabel until the owner rules; `fsci-opt` and `fmine-lp` are the fallbacks".
  - Part IX implements this:
    - FD-09: "**blocked**: no production `Cargo.toml` links it until OPEN-OWN-17 is ruled";
    - §61.6 G-SUB-OPT: "**M1**, on `fsci-opt` and `fmine-lp`";
    - §61.6 KILL-M3-SOLVER: "keep the admitted cold backend permanently (B5; amended for FE-17)".
  - Part XI follows it too ("keep the M1 backend").
  - Part X and Appendices C and L still describe a Clarabel-first program:
    - KILL-M3-SOLVER's fallback is "Clarabel permanent". If OPEN-OWN-17 is ruled suite-only, that fallback is a crate that may never be linked, so the kill names a fallback that cannot ship (§64.2: "A kill gate names its fallback before it can fire, and the fallback ships when it fires").
    - G-M3-SIMPLEX benchmarks against "cold Clarabel", a baseline that may not exist in production.
    - BET-06 and spike (b) time only Clarabel. The bet therefore measures a backend that M1 does not ship, so it cannot falsify the M1 plan. It must also time `fsci-opt` and `fmine-lp` on the same 500 × 1,500 LP.
  - The same stale text sits in Part III §26 (plan:5826, plan:5937 and plan:5939). That is outside my scope and is forwarded.
- **Change:**

```diff
@@ 13_partX.md §64.2
-  - solvers: Clarabel IPM, bounded `fsci-opt` MILP, the independent checker, later dual simplex and SLP, the index-1
+  - solvers: the admitted cold LP backend (`fsci-opt` and `fmine-lp` at M1; Clarabel IPM only if OPEN-OWN-17 admits
+    it, FE-17), bounded `fsci-opt` MILP, the independent checker, later dual simplex and SLP, the index-1
@@ 13_partX.md §64.5
-| G-VV-RG2-02 | M1 (LP); M2+ (pooling); M4 (ORC-15) | ORC-14 MO-book LP 860,275.86. ORC-13 Haverly H1 400 at 1.000% pool S; H2 (X demand 100 → 600) 600 at 3.000%; H3 (c_B 16 → 13) 750 at 1.500%. G-SUB-OPT's 100-case matrix | accepting an infeasible primal; misclassifying an unbounded ray / checked Clarabel passes | opt, plan |
+| G-VV-RG2-02 | M1 (LP); M2+ (pooling); M4 (ORC-15) | ORC-14 MO-book LP 860,275.86. ORC-13 Haverly H1 400 at 1.000% pool S; H2 (X demand 100 → 600) 600 at 3.000%; H3 (c_B 16 → 13) 750 at 1.500%. G-SUB-OPT's 100-case matrix | accepting an infeasible primal; misclassifying an unbounded ray / the checked admitted backend (`fsci-opt`, `fmine-lp`; Clarabel once admitted) passes | opt, plan |
@@ 13_partX.md §66.3
-| Two M0 spikes | M0 | F | (a) G-SP-03a end to end, as a half-day spike, with one G-SP-03b fork measurement on the Day clock; (b) 365 solves of a 500 × 1,500 LP in single-threaded Clarabel 0.11.1, in scratch or dev only (OPEN-OWN-17) | (a) < 30 → F-SPD; (b) median or mean > 100 ms → dual simplex pulled forward (BET-06) | forl-flowsheet, forl-opt |
+| Two M0 spikes | M0 | F | (a) G-SP-03a end to end, as a half-day spike, with one G-SP-03b fork measurement on the Day clock; (b) 365 solves of a 500 × 1,500 LP, single-threaded, on each candidate cold backend: `fsci-opt` and `fmine-lp` (the FE-17 M1 backends) and Clarabel 0.11.1 in scratch or dev only (OPEN-OWN-17) | (a) < 30 → F-SPD; (b) median or mean > 100 ms on the best *admitted* backend → dual simplex pulled forward (BET-06). A Clarabel-only pass does not discharge BET-06 while OPEN-OWN-17 is open | forl-flowsheet, forl-opt |
@@ 13_partX.md §66.6
-| G-M3-SIMPLEX | M3, only after a measured miss (DR-05) | F/P | 1e−7 against offline HiGHS; ≥ 5× warm-start speedup over cold Clarabel; exact-rational rank check | KILL-M3-SOLVER | forl-opt (`dual-simplex`) |
+| G-M3-SIMPLEX | M3, only after a measured miss (DR-05) | F (correctness arm split out as G-M3-SIMPLEX-P, see R1-cc_2-10) | ≥ 5× warm-start speedup over the admitted cold backend (§61.6) | KILL-M3-SOLVER | forl-opt (`dual-simplex`) |
@@ 13_partX.md §67.2
-| KILL-M3-SOLVER | M3 | G-M3-SIMPLEX fails | Clarabel permanent | — |
+| KILL-M3-SOLVER | M3 | G-M3-SIMPLEX fails | keep the admitted cold backend permanently (§61.6; FE-17): `fsci-opt`/`fmine-lp`, or Clarabel only if OPEN-OWN-17 admitted it | — |
@@ 13_partX.md §67.4
-| BET-06 Clarabel | median or mean > 100 ms per solve (365 solves > 36.5 s) → dual simplex pulled forward (FE-18) | M0 spike |
+| BET-06 cold LP backend | median or mean > 100 ms per solve (365 solves > 36.5 s) on the best admitted backend → dual simplex pulled forward (FE-18; FE-17) | M0 spike (b) |
@@ 13_partX.md §68.2
-| RISK-04 | Solver and L3 rabbit hole (PM-4) | Medium | Clarabel-first; L1/L2 first; simplex only on a measured miss | owner | BET-06; KILL-M3-SOLVER; KILL-M6-L3 |
+| RISK-04 | Solver and L3 rabbit hole (PM-4) | Medium | admitted cold backend first (`fsci-opt`/`fmine-lp`; Clarabel by OPEN-OWN-17 ruling); L1/L2 first; simplex only on a measured miss | owner | BET-06; KILL-M3-SOLVER; KILL-M6-L3 |
@@ 13_partX.md §69.5
-| U06 | Whether pure-Rust LP/MILP reaches PIMS-class scale deterministically | BET-06 / G-SUB-OPT / DR-05. The Clarabel spike decides whether a dual simplex is pulled forward; G-M3-SIMPLEX is conditional. PIMS-scale parity is evaluated at M3 (HYP-B5-D1), never assumed |
+| U06 | Whether pure-Rust LP/MILP reaches PIMS-class scale deterministically | BET-06 / G-SUB-OPT / DR-05. M0 spike (b), run on every candidate cold backend, decides whether a dual simplex is pulled forward; G-M3-SIMPLEX is conditional. PIMS-scale parity is evaluated at M3 (HYP-B5-D1), never assumed |
@@ 15_appendices.md C.1
-| DR-05 | Custom dual simplex at M3 | OPEN | Only on a measured miss; KILL-M3-SOLVER keeps Clarabel; median or mean > 100 ms per solve pulls it forward (FE-18) | OPEN-OWN-17; §26 |
+| DR-05 | Custom dual simplex at M3 | OPEN | Only on a measured miss; KILL-M3-SOLVER keeps the admitted cold backend (§61.6; FE-17); median or mean > 100 ms per solve on that backend pulls it forward (FE-18) | OPEN-OWN-17; §26; §61 |
@@ 15_appendices.md L.3
-| PDLP as the LP engine (X003) | Primal-infeasible up to 1.7e4; no warm start | Clarabel behind an independent checker; `fmine-lp` as comparator (FD-16) |
+| PDLP as the LP engine (X003) | Primal-infeasible up to 1.7e4; no warm start | the admitted cold backend behind the independent checker (§61.4): `fsci-opt` at M1, Clarabel only if OPEN-OWN-17 admits it; `fmine-lp` as dev comparator and `pdlp` fallback, always checked (FD-16) |
```

### R1-cc_2-03 · OPEN-OWN-17's "Blocks" column is wider than FE-17

- **Target:** `13_partX.md` §69.2, the row `| OPEN-OWN-17 | — (C008 VER) |`, last cell "**any production manifest linking Clarabel or another non-suite crate; G-SUB-OPT production pass**".
- **Category:** architecture. **Severity:** high.
- **Rationale.** This applies spine FE-17 as written ("each scoped to the artifacts it blocks"); it re-opens nothing. The cell has three problems.
  1. **"or another non-suite crate" catches the signer and the CSPRNG.**
     - FD-21, the signature crate, is consumed by `forl-signer` at M0 and by `forl-verify` and `forl-warrantd`. Its row reads "pin; non-suite (OPEN-OWN-17 policy) | G-WAR-02, G-SEC-01 | M0 dev keys only, non-durable".
     - OPEN-SEC-02's CSPRNG crate is likewise "admitted under OPEN-OWN-17's policy".
     - As written, the signer manifest is a blocked "production manifest" at M0. G-WAR-02 (M0) and G-SEC-01 (M1) then cannot pass before the owner rules. Yet spine §9 lists only six blockers, each scoped, and M0–M1 is meant to "proceed under the defaults" (§69.4).
  2. **"G-SUB-OPT production pass" contradicts the §61.6 ruling.** That ruling says G-SUB-OPT "gates at **M1**, because `forl-opt` ships at M1 … and FE-17 leaves it on backends that need no owner ruling … A Clarabel admission … re-opens the gate". If the cell stands, G-SUB-OPT cannot pass at M1, and with it every scored LP claim.
  3. **The suite-only option is not followed through.** A fresh agent cannot tell what happens to FD-21 and OPEN-SEC-02 if the owner chooses suite-only. Whether any suite crate provides asymmetric signatures or a CSPRNG is **[U]**: a grep of RR4 for `ed25519`, "signature crate", `CSPRNG` and `getrandom` finds nothing.
- **Change** (`13_partX.md` §69.2):

```diff
-| OPEN-OWN-17 | — (C008 VER) | Admission of non-suite pure-Rust crates, starting with Clarabel 0.11.1 | admit with pins and an independent checker; suite-only | **fail-closed:** the M0 spike runs in scratch or dev only; no production `Cargo.toml` links Clarabel until ruled; `fsci-opt` and `fmine-lp` are the fallbacks | C008; DR-X2-12 | **any production manifest linking Clarabel or another non-suite crate; G-SUB-OPT production pass** |
+| OPEN-OWN-17 | — (C008 VER) | Admission of non-suite pure-Rust crates, starting with Clarabel 0.11.1; then the FD-21 signature crate and the OPEN-SEC-02 CSPRNG crate | admit with pins and an independent checker; suite-only (then FD-21 and OPEN-SEC-02 need a named suite crate or an upstream ask [U: no suite candidate verified]) | **fail-closed:** the M0 spike runs in scratch or dev only; no production `Cargo.toml` links Clarabel until ruled; `fsci-opt` and `fmine-lp` are the fallbacks. FD-21 and the CSPRNG crate are provisionally pinned for **non-durable** M0–M1 use only (dev keys; no confirmation battery minted) | C008; DR-X2-12 | **any production manifest linking Clarabel (FD-09); durable keys or tokens signed through FD-21; minting confirmation seed roots (OPEN-SEC-02); the G-SUB-OPT re-run for a Clarabel backend.** It does **not** block G-SUB-OPT at M1 on `fsci-opt`/`fmine-lp` (§61.6), G-WAR-02 or G-SEC-01 on non-durable keys |
```

Part IX, `12_partIX.md` §59.3, FD-21: the "Mode" cell needs the matching wording.

```diff
-| FD-21 | one signature crate (algorithm by ADR; Ed25519 a candidate) | `forl-signer`, `forl-verify`, `forl-warrantd` | pin; non-suite (OPEN-OWN-17 policy) | G-WAR-02, G-SEC-01 | M0 dev keys only, non-durable (§63.3) |
+| FD-21 | one signature crate (algorithm by ADR; Ed25519 a candidate) | `forl-signer`, `forl-verify`, `forl-warrantd` | pin; non-suite: provisional for non-durable M0–M1 keys; durable signing waits on OPEN-OWN-17 and OPEN-OWN-19 (§69.2) | G-WAR-02, G-SEC-01 | M0 dev keys only, non-durable (§63.3) |
```

### R1-cc_2-04 · Two incompatible `forl.receipt.v1` schemas, two `HostScope` spellings and two verifier tables

- **Target:**
  - `12_partIX.md` §62.6: `pub struct ReproducibilityReceipt {           // schema "forl.receipt.v1" (B7 §6.6, amended)`;
  - `13_partX.md` §64.8: `pub struct ReproducibilityReceipt {` and its table `| \`forl-verify\` | pinned receipt schema and scope manifest |`;
  - `12_partIX.md` §61.5: `pub enum HostScope { OneHost, SameIsa, CrossIsa }`;
  - `12_partIX.md` §63.4.
- **Category:** dedupe / correctness. **Severity:** high.
- **Rationale.** Both structs claim the same frozen schema tag, but their fields differ.

  | Field | §62.6 (Part IX) | §64.8 (Part X) |
  |---|---|---|
  | `schema` | absent | `SchemaTag` |
  | `gate_eligible` | `bool` | `EligibilityScope` (by kind, provenance, destination) |
  | rustc | `rustc_version` | `rustc` |
  | `profile` | absent | `BuildProfile` |
  | `catalogue`, `calendars` | present | **absent** |
  | input root | `transcript_or_input_root` | `input_root` |
  | determinism | `DeterminismClaim` (class + HostScope + WorkerInvariance) | `DeterminismClass` + `host_scope` + `workers: u16` |
  | `scope` | absent | `Option<ScopeManifestDigest>` |
  | `HostScope` variants | `SameIsa` (§61.5) | `SameIsaAudited` |

  - Replay (§62.7) needs `catalogue` and `calendars`.
  - G-VV-RGR-03 needs eligibility by claim kind, which a `bool` cannot express.
  - G-VV-RG5-03 and `forl-verify` need `scope`.
  - So each struct is wrong for the other part's gates. Once the registry lock (ADR-017) freezes one of them, the other part's gates break.
  - The verifier tables also disagree on trust roots. §63.4 gives `forl-verify` "the trusted scope plus the published log-checkpoint keys"; §64.8 gives "pinned receipt schema and scope manifest". These are different roots, and §63.4 is the more complete one.
  - **Single home:** §62.6 for the receipt, §61.5 for `HostScope` and the C0–C4 table, and §63.4 for the verifiers. §64.8 keeps only the V&V-specific prose and points to them.
- **Change:**

```diff
@@ 12_partIX.md §62.6
-pub struct ReproducibilityReceipt {           // schema "forl.receipt.v1" (B7 §6.6, amended)
-    lane: EvidenceLane, gate_eligible: bool, target_triple: String, rustc_version: String,
-    stack_lock: Digest32,                     // Cargo.lock + franken-stack.lock + island locks
-    catalogue: Digest32, calendars: Digest32, battery_or_case: Digest32, transcript_or_input_root: Digest32,
-    determinism: DeterminismClaim,            // class + HostScope + WorkerInvariance (FE-08)
-    verified_by: VerificationOrigin,          // CiRun { id, sha } | LocalSelfVerified | IndependentAuditor
-    output: Digest32, fa_bundle: Option<Digest32>,   // checked separately by `fa-verify`
-}
+pub struct ReproducibilityReceipt {           // schema "forl.receipt.v1" (B7 §6.6, amended). SINGLE HOME; §64.8 cites it
+    schema: SchemaTag,                        // "forl.receipt.v1"
+    lane: EvidenceLane,
+    gate_eligible: EligibilityScope,          // by claim kind, provenance and destination (G-VV-RGR-03)
+    target_triple: String, rustc_version: String, profile: BuildProfile,
+    stack_lock: Digest32,                     // Cargo.lock + franken-stack.lock + island locks
+    catalogue: Digest32, calendars: Digest32, battery_or_case: Digest32, transcript_or_input_root: Digest32,
+    determinism: DeterminismClaim,            // class (weakest dependency) + HostScope (§61.5) + WorkerInvariance{workers} (FE-08)
+    scope: Option<ScopeManifestDigest>,       // first/last index, required events, initial state, close witnesses (§63.5)
+    verified_by: VerificationOrigin,          // CiRun { id, sha } | LocalSelfVerified | IndependentAuditor
+    output: Digest32, fa_bundle: Option<Digest32>,   // checked separately by `fa-verify`
+}
@@ 13_partX.md §64.8
-```rust
-// forl-types / forl-vv. Schema "forl.receipt.v1" (R1 ADR-001). Sketch.
-pub struct ReproducibilityReceipt {
-    pub schema: SchemaTag,                    // "forl.receipt.v1"
-    pub lane: EvidenceLane,                   // PublicObserved | ArchetypeSimulated | SyntheticTruth | PilotObserved
-    pub gate_eligible: EligibilityScope,      // by claim kind, provenance and destination (G-VV-RGR-03)
-    pub target_triple: String, pub rustc: String, pub profile: BuildProfile,
-    pub stack_lock: Digest32,                 // Cargo.lock + pinned FS/FA revisions
-    pub battery_or_case: Digest32, pub input_root: Digest32,
-    pub determinism: DeterminismClass,        // weakest dependency's ceiling
-    pub host_scope: HostScope,                // OneHost | SameIsaAudited | CrossIsa; separate from worker invariance (FE-08)
-    pub workers: u16,
-    pub scope: Option<ScopeManifestDigest>,   // first/last index, required events, initial state, close witnesses
-    pub verified_by: VerificationOrigin,      // CiRun{id, sha} | LocalSelfVerified | IndependentAuditor
-    pub output: Digest32, pub fa_bundle: Option<Digest32>,
-}
-```
+The receipt schema `forl.receipt.v1` has one home: §62.6 (R1 ADR-001). The fields V&V depends on are
+`gate_eligible: EligibilityScope` (G-VV-RGR-03), `determinism: DeterminismClaim` with `HostScope` from §61.5
+(`OneHost | SameIsa | CrossIsa`; FE-08), and `scope` (G-VV-RG5-03). The C0–C4 class table also lives in §61.5.
@@ 13_partX.md §64.8 verifier table
-| `forl-verify` | pinned receipt schema and scope manifest | receipts, claim rows, episode logs, C0 closure | authority, financial statements |
+| `forl-verify` | §63.4 (single home): the trusted scope manifest, the pinned receipt schema and the published log-checkpoint keys | receipts, claim rows, episode logs, C0 closure | authority, financial statements |
```

The §63.4 row (`12_partIX.md`) gains the schema pin, so that one table carries all three parts of the root:

```diff
-| `forl-verify` (T, shipped) | receipts, claim rows, the log chain, MMR proofs, recomputable C0 balances and ledger closure, `ScoreRow` recomputation | the trusted scope plus the published log-checkpoint keys | verify human authority or FA ledger law |
+| `forl-verify` (T, shipped) | receipts, claim rows, the log chain, MMR proofs, recomputable C0 balances and ledger closure, `ScoreRow` recomputation | the trusted scope manifest, the pinned `forl.receipt.v1` schema and the published log-checkpoint keys | verify human authority or FA ledger law |
```

The C0–C4 table in §64.8 duplicates §61.5. The integrator should collapse it to a pointer. I give no diff here because the two tables are worded differently row by row, so the merge is editorial.

### R1-cc_2-05 · Refusal codes in Part X and Appendix F predate §60.9's settlement

- **Target:**
  - `13_partX.md` §69.7, `**Forwarded to D12, not settled here:**`;
  - §64.5: `| G-VV-RG5-03` ("505 or 607");
  - §66.4: `| G-M1-RECON`;
  - §69.6: `| OPEN-TIE-01`;
  - `15_appendices.md` F.8: "number assigned in §65".
- **Category:** consistency. **Severity:** high.
- **Rationale.** §60.9 (Part IX) is D12's settled registry, and §69.7 itself says "its table is authoritative". It settles:
  - 205 `reconciliation_unidentifiable`, "settles FE-06's identifiability code";
  - 507 "*retired* (phase_lock_violation); never reissued";
  - 915 `forl_catalogue_changed`;
  - 919 `job_budget_undeclared`;
  - 607 "the **sole** offline-bundle code (incl. a trusted-scope gap)";
  - 505, whose row says "bundle case → 607".

  Part X still presents 507 as an open choice and 205 as "proposed", and offers "505 or 607" for an offline bundle tamper. That last one is a gate that can pass on the wrong code: it accepts exactly the 505/607 confusion FE-06 removed. F.8 sends the reader to "§65", which is the claims registry and holds no refusal codes.
- **Change:**

```diff
@@ 13_partX.md §69.7
-**Forwarded to D12, not settled here:**
-- **`phase_lock_violation` (507).** It has no meaning once the phase lock is retired (FE-04). Either reserve it, or
-  re-key it as `wip_budget_exceeded` (exit 6) so that `xtask check-beads` refuses further ≥ 2-phase-ahead closes in a
-  week over budget. Either change is safe only because nothing has frozen (ADR-017).
-- **FE-06's new refusals.** Part X cites these by name only:
-  - a reconciliation-identifiability refusal distinct from `nonconservative_basis_map` (104). D6 proposes 205, which
-    R1 does not list.
-  - a `FORL_CATALOGUE_CHANGED` refusal distinct from `stale_anchor` (502).
-  - distinct codes for wrong catalogue, wrong digest and missing input.
+**Settled by D12 in §60.9 (cited here, not restated):**
+- 507 is retired and never reissued (FE-04). A WIP-budget breach is a bead-tooling lint, not a refusal code.
+- 205 `reconciliation_unidentifiable` (exit 3), distinct from 104: G-M1-RECON, OPEN-TIE-01, F.8.
+- 915 `forl_catalogue_changed` (exit 6), distinct from 502; 505 wrong digest; 506 missing input (FE-06).
+- 919 `job_budget_undeclared` (exit 2).
@@ 13_partX.md §64.5
-| G-VV-RG5-03 | M1–M3 | `forl-verify` checks the digest chain and recomputable C0 against a trusted scope manifest (§64.8). The fake digest, harmless rounded perturbation and omitted scoped event traces pass before any completeness claim (DR-X7-14) | 1-byte tamper → 505 or 607 / untampered bundle verifies | verify |
+| G-VV-RG5-03 | M1–M3 | `forl-verify` checks the digest chain and recomputable C0 against a trusted scope manifest (§63.4). The fake digest, harmless rounded perturbation and omitted scoped event traces pass before any completeness claim (DR-X7-14) | 1-byte tamper of an offline bundle → 607 and nothing else (a 505 here fails the gate; §60.9) / untampered bundle verifies | verify |
@@ 13_partX.md §66.4
-| G-M1-RECON | K | ≥ 200 replicates; 90% interval coverage in [85%, 95%]; power ≥ .85; unidentifiable bias pairs refuse with the reconciliation-identifiability code (FE-06) | outside [80%, 97%] → KILL-M1-RECON | forl-recon |
+| G-M1-RECON | K | ≥ 200 replicates; 90% interval coverage in [85%, 95%]; power ≥ .85; unidentifiable bias pairs refuse with 205 `reconciliation_unidentifiable` (FE-06; §60.9) | outside [80%, 97%] → KILL-M1-RECON | forl-recon |
@@ 15_appendices.md F.8
-code, distinct from 104 (FE-06; number assigned in §65). Levels: RCN0 parity first, then RCN1–RCN3.
+code, 205 `reconciliation_unidentifiable`, distinct from 104 (FE-06; §60.9). Levels: RCN0 parity first, then RCN1–RCN3.
```

OPEN-TIE-01 (§69.6) needs the same text change: "the reconciliation-identifiability refusal" becomes "205 (§60.9)". That cell is a single long line, and the only edit is that phrase.

### R1-cc_2-06 · Appendix G.2's FD ledger is stale; make it a pointer to §59.3

- **Target:** `15_appendices.md` §G.2, rows `| FD-15, -16 | fmine-recon@7ccdef62` and `| (unnumbered) | fs-blake3, fs-ivl, fs-math`, plus F.8's "lifted from `fmine-recon@7ccdef62`".
- **Category:** dedupe / consistency. **Severity:** high.
- **Rationale.**
  - §59.3 (Part IX) is the updated FD ledger. There:
    - FD-15 is `fmine-recon@a99a6eccb5`, "**supersedes R1 ADR-011's `7ccdef62`**", with the FACT that `bias.rs`, `identifiability.rs` and `certificate.rs` are absent at `7ccdef62`.
    - FD-16 also covers the `forl-opt` `pdlp` fallback.
    - FD-18..20 number `fs-blake3`, `fs-math` and `fs-ivl`.
    - FD-21 is the signature crate.
  - G.2 still has the old pin, the unnumbered row and no FD-21.
  - A fresh agent who reads the appendix first would lift from a revision that lacks the modules G-M1-RECON needs.
  - Two homes for a pin table will drift again, so G.2 should point to §59.3 rather than restate it.
- **Change** (`15_appendices.md`):

```diff
@@ G.2
-| FD-15, -16 | fmine-recon@7ccdef62 → `forl-recon`; fmine-lp (by rev) → `forl-conformance` | lift with provenance-diff test; dev comparator |
+| FD-15, -16 | fmine-recon@a99a6eccb5 → `forl-recon` (supersedes ADR-011's `7ccdef62`); fmine-lp (by rev) → `forl-conformance` (dev) and the `forl-opt` `pdlp` fallback | lift with provenance-diff test (G-TIE-LIFT); dev comparator; fallback backend |
-| (unnumbered) | fs-blake3, fs-ivl, fs-math @FS, direct leaf deps per the meta | pin; which are direct deps is recorded at G-SUB-RESOLVE (FE-08) |
+| FD-18..20 | fs-blake3 → `forl-types`; fs-math → `forl-qty`; fs-ivl → `forl-opt` (@FS, direct) | pin; G-SUB-RESOLVE (FE-08); FD-18 also official BLAKE3 vectors |
+| FD-21 | one signature crate (algorithm by ADR) → `forl-signer`, `forl-verify`, `forl-warrantd` | non-suite; non-durable dev keys until OPEN-OWN-17 and OPEN-OWN-19 |
+
+**§59.3 is the single home of the FD ledger.** This table is an index only; if they differ, §59.3 governs.
@@ F.8
-**FACT (mining §20.3, R2 §1.3; lifted from `fmine-recon@7ccdef62`, ADR-011).** Measured extensive flows x with
+**FACT (mining §20.3, RR2 §1.3; lifted from `fmine-recon@a99a6eccb5`, FD-15, superseding ADR-011's pin).** Measured extensive flows x with
```

### R1-cc_2-07 · Appendix A.2 swaps the members of `EvidenceLane` and `EventObservationClass`

- **Target:** `15_appendices.md` A.2: `- **Evidence class**: the ranking from Measured down to Assertion. **\`EvidenceLane\`** (Observed, Reported,`.
- **Category:** correctness. **Severity:** high.
- **Rationale.**
  - Part II §7.5 (plan:885) defines `EvidenceLane {PublicObserved, PilotObserved, ArchetypeSimulated, SyntheticTruth}` and `EventObservationClass {ObservedRegulatorOrSatellite, ReportedDisclosure, InferredFromAggregates}`. §49.5 agrees, and so does §64.8's comment on `lane`.
  - The glossary entry gives `EvidenceLane` the observation-class members and says `EventObservationClass` "keeps" `PublicObserved` and `PilotObserved`. That is the inverse of FE-23.
  - An agent that builds from the glossary would mint the wrong enum, and the frozen receipt `lane` field would become unparseable.
- **Change:**

```diff
-- **Evidence class**: the ranking from Measured down to Assertion. **`EvidenceLane`** (Observed, Reported,
-  InferredFromAggregates, ArchetypeSimulated, SyntheticTruth) is a distinct enum from **`EventObservationClass`**
-  (keeps `PublicObserved`, `PilotObserved`) (FE-23).
+- **Evidence class**: the ranking from Measured down to Assertion. **`EvidenceLane`** (`PublicObserved`,
+  `PilotObserved`, `ArchetypeSimulated`, `SyntheticTruth`; §7.5) is a distinct enum from **`EventObservationClass`**
+  (`ObservedRegulatorOrSatellite`, `ReportedDisclosure`, `InferredFromAggregates`; §49.5) (FE-23).
```

---

## MEDIUM

### R1-cc_2-08 · Appendix G.1 omits UA-FORL-20..27

- **Target:** `15_appendices.md` §G.1, after `| UA-FORL-17..19 | Shared \`franken-gym-contract\``.
- **Category:** consistency. **Severity:** medium.
- **Rationale.**
  - §59.5 routes "UA-FORL-20..27 (§56): bound to FD-03, FD-05 and FD-06".
  - Part VIII §56.1 (plan:12562–12569) defines all eight asks, with owners and milestones. UA-FORL-20, -21 and -22 are M1 asks.
  - G.1 is titled "Upstream asks" but stops at -19, so an agent filing asks from the appendix would miss three M1 dependencies.
  - The added rows take their titles and defaults verbatim from §56.1, and G.1 should be marked as an index of §56.1.
- **Change:**

```diff
 | UA-FORL-17..19 | Shared `franken-gym-contract`, basis algebra and `franken-opt` [suite] | OPEN-R1-10 | Suite-wide reuse | FORL-local, schema-compatible, Cx-free; extract when two siblings commit (OPEN-OWN-09) |
+| UA-FORL-20 | Runtime adapter `peng-robinson-pure` → `PengRobinsonComponentV1` [fs-thermochem or fs-matdb] | §56.1; UA-OR-3 | M1 PR cards | FORL adapter in the bridge (§55.1) |
+| UA-FORL-21 | Constitutive-parameter uncertainty/covariance [fs-matdb, xtask]; co-file UA-FCHEM-11 | §56.1; UA-OR-5 | M1 parameter uncertainty | `ForlParamUncertainty` in the catalogue, else 203 |
+| UA-FORL-22 | `matdb-catalog --root <dir>` [xtask] | §56.1; UA-OR-6 | M1 catalogue index | FORL catalogue index |
+| UA-FORL-23 | fs-qty aliases bar, psi, °F, °R, bbl, BTU, tonne, day [fs-qty] | §56.1; UA-OR-7 | Optional | `forl-qty` boundary conversion |
+| UA-FORL-24 | Electrolyte activity algebra (eNRTL or Kent–Eisenberg) [fs-thermochem] | §56.1; UA-OR-8 | M4 sour-water physics | L1 shortcut cards, uncertified |
+| UA-FORL-25 | Path-independent `matdb-pack` output or a documented guarantee [xtask] | §56.1 | M1, only if PK-2 fails | relative paths only |
+| UA-FORL-26 | Refresh `COMPREHENSIVE_PLAN_FOR_FRANKENSIM.md:387` [FS docs] | §56.1 | none | cite code and CONTRACT only |
+| UA-FORL-27 | PR78 κ and Twu / Mathias–Copeman α as named laws [fs-thermochem] | §56.1; UA-OR-1 | M2 | ω-remap, uncertified (OPEN-FLG-03) |
```

### R1-cc_2-09 · §64.1's ablation figure contradicts the §64.6 matrix it cites

- **Target:** `13_partX.md` §64.1: `| Is a classical tiered gauntlet (laws, oracles, metamorphic relations) enough? | No. RG0–RG3 alone kill 5 of the 8`.
- **Category:** correctness. **Severity:** medium.
- **Rationale.**
  - In the §64.6 matrix, column B (RG0–RG3) shows "kill" for PD-01..06 and "miss" for PD-07 and PD-08. That is **6/8**.
  - The 5/8 figure is the *drop-B* result: "Dropping B gives 5/8 (it loses PD-01, -02 and -05)".
  - ADJ_cc3_X2_X7.md:138 gives the same kill list, while ADJ_cc3_X2_X7.md:154 repeats the mis-statement, so the error came in from the adjudication summary.
  - The row is labelled **FACT**, so the label is currently attached to a wrong number.
- **Change:**

```diff
-| Is a classical tiered gauntlet (laws, oracles, metamorphic relations) enough? | No. RG0–RG3 alone kill 5 of the 8 planted defects PD-01..08. Adding RGX and RGR kills 8 of 8 | **FACT** (ablation re-run) | ADJ_cc3 §2.1 P1; DR-X7-2 |
+| Is a classical tiered gauntlet (laws, oracles, metamorphic relations) enough? | No. RG0–RG3 alone kill 6 of the 8 planted defects (PD-01..06; they miss the PD-07 exploit and the PD-08 silent stand-in). Adding RGX and RGR kills 8 of 8 (§64.6) | **FACT** (ablation re-run; the matrix in §64.6) | ADJ_cc3 §2.1 P1 (matrix at line 138; the "5/8" at line 154 is the drop-B figure); DR-X7-2 |
```

### R1-cc_2-10 · Three gate rows carry two or more claim kinds

- **Target:**
  - `13_partX.md` §66.6: `| G-M3-SIMPLEX | … | F/P |`;
  - §66.2: `| G-SUB-FA | … | P/R |`;
  - §66.9: `| G-WF-01..03 | §23.11 | M4 | P/K |`.
- **Category:** correctness. **Severity:** medium.
- **Rationale.**
  - §64.2 says "A gate names exactly one claim kind", and G-VV-RGR-01 enforces it.
  - As written, the gate registry fails its own lint, or the lint is relaxed. A fresh agent cannot tell which kind's evidence lane, tolerance file and α apply.
  - Each of these rows already has two separable predicates, so the fix is to split them.
- **Change** (`13_partX.md`; this composes with R1-cc_2-02's edit of the same row):

```diff
@@ §66.6
-| G-M3-SIMPLEX | M3, only after a measured miss (DR-05) | F/P | 1e−7 against offline HiGHS; ≥ 5× warm-start speedup over cold Clarabel; exact-rational rank check | KILL-M3-SOLVER | forl-opt (`dual-simplex`) |
+| G-M3-SIMPLEX-P | M3, only after a measured miss (DR-05) | P | 1e−7 against offline HiGHS; exact-rational rank check | `dual-simplex` not admitted | forl-opt (`dual-simplex`) |
+| G-M3-SIMPLEX | M3, after G-M3-SIMPLEX-P | F | ≥ 5× warm-start speedup over the admitted cold backend (§61.6) | KILL-M3-SOLVER | forl-opt (`dual-simplex`) |
@@ §66.2
-| G-SUB-FA | M1–M2 prequal (non-blocking); production = G-M3-FA | P/R | Same-revision `fa` and `fa-verify`; native and outsider scopes; late or cancelled intents, splitting, overflow, ACK loss; ≤ 10 min posting of a 3,000-entry synthetic passage until the workload is measured [U]; zero mismatches over the advertised set | shadow-only status, explicitly labelled | forl-fa-bridge |
+| G-SUB-FA | M1–M2 prequal (non-blocking); production = G-M3-FA | P | Same-revision `fa` and `fa-verify`; native and outsider scopes; late or cancelled intents, splitting, overflow, ACK loss | shadow-only status, explicitly labelled | forl-fa-bridge |
+| G-SUB-FA-RECON | M1–M2 prequal (non-blocking); production = G-M3-FA | R | Zero mismatches between FORL's books and the independent `fa-verify` replay over the advertised set | shadow-only status, explicitly labelled | forl-fa-bridge |
+| G-SUB-FA-PERF | M1–M2 prequal (non-blocking) | F | ≤ 10 min posting of a 3,000-entry synthetic passage until the workload is measured [U] | shadow-only status | forl-fa-bridge |
@@ §66.9
-| G-WF-01..03 | §23.11 | M4 | P/K | API RP 755 known answers; coverage gaps marked `infeasible-labour`; a fatigue-ignoring roster foil wins raw labour cost and loses the scored metric | KILL-WF-01 path | forl-workforce |
+| G-WF-01..02 | §23.11 | M4 | P | API RP 755 known answers; coverage gaps marked `infeasible-labour` | KILL-WF-01 path | forl-workforce |
+| G-WF-03 | §23.11 | M4 | K | A fatigue-ignoring roster foil wins raw labour cost and loses the scored metric | KILL-WF-01 path | forl-workforce |
```

The kind letters follow §64.2's table: P is `Parity`, K is `KnownAnswers`, R is `ReconciliationPlausibility` and F is `Performance`.
- G-SUB-FA's row actually holds three kinds: a P protocol arm, an R replay arm and an untagged F latency clause.
- In G-WF-01..03, I read the RP 755 known answers as P (parity with a pinned standard) and the foil-liveness clause as K. The integrator may prefer K for both, which would leave one id with no split.

### R1-cc_2-11 · Duplicate gates: keep one id and alias the rest

- **Target:**
  - `13_partX.md` §66.4: `| G-GYM-06 | K | Perturbing undelivered lab results`;
  - §66.9: `| G-SR-TWIN | §24.2 | M1 | K | Twin-history test`;
  - §66.7 (the alias table).
- **Category:** dedupe. **Severity:** medium.
- **Rationale.**
  - G-GYM-06 restates G-VV-RGX-03's predicate word for word: "Perturbing undelivered lab results, future prices or hidden condition changes moves nothing".
  - G-SR-TWIN ("Twin-history test across the RPC projection … (FE-02)") is a strict subset of G-SP-05 ("hidden-state twin-history tests across the RPC projection (FE-02)").
  - D13's own notes list more overlaps:
    - G-INTEG-04 is RGX-01's M4 arm; its row already says so.
    - G-PS-06 is a slice of RG2-05; its row says so too.
    - G-SEC-01 overlaps RG5-03 and RG0-07.
    - G-TIME-01's "same-tick precedence tests" duplicate G-CLK-ORDER.
    - G-NUM-01 overlaps RG5-01.
  - Two ids for one predicate means two places for the tolerance to drift, and two rows that can disagree on a fallback. G-GYM-06 voids the leaderboard; RGX-03's fallback is in §64.5.
  - §66.7 already has the alias mechanism.
- **Change** (`13_partX.md`):

```diff
@@ §66.4
-| G-GYM-06 | K | Perturbing undelivered lab results, future prices or hidden condition changes moves nothing; seal `compile_fail` tests pass | leaderboard void | forl-observe, forl-truth |
+| G-GYM-06 | K | **Alias of G-VV-RGX-03** (perturbation invariance) plus G-SP-05 (seal `compile_fail`); no separate predicate (§66.7) | leaderboard void | forl-observe, forl-truth |
@@ §66.9
-| G-SR-TWIN | §24.2 | M1 | K | Twin-history test across the RPC projection; `compile_fail` alone is not enough (FE-02) | leaderboard void | forl-truth, forl-whatif |
+| G-SR-TWIN | §24.2 | M1 | K | **Alias of G-SP-05**'s twin-history arm, extended to `forl-whatif` projections (FE-02) | leaderboard void | forl-truth, forl-whatif |
```

Add to §66.7: `G-GYM-06 → G-VV-RGX-03 + G-SP-05`, `G-SR-TWIN → G-SP-05`, `G-INTEG-04 → G-VV-RGX-01 (M4 arm)` and `G-PS-06 → G-VV-RG2-05 (slice)`. For G-SEC-01, G-TIME-01 and G-NUM-01, the row should keep only the clauses that are not already in the overlapping gate. **[U]** I did not diff those three, because they are partly distinct; G-SEC-01's 1,000-seed A2 race is not in RG5-03.

### R1-cc_2-12 · G-SUB-OPT's predicate and phase in §66.2 disagree with §61.6

- **Target:** `13_partX.md` §66.2: `| G-SUB-OPT | M1–M2 | P | 100-case matrix`.
- **Category:** correctness. **Severity:** medium.
- **Rationale.**
  - §61.6 rules: "QDLDL pin shown in the receipt if Clarabel is admitted (FE-12) | **M1**, on `fsci-opt` and `fmine-lp`". Its timing paragraph adds: "G-SUB-OPT gates at **M1**".
  - §66.2 makes "QDLDL pinned explicitly (FE-12)" unconditional, with phase "M1–M2".
  - While FE-17 keeps Clarabel out, nothing links QDLDL (Clarabel's factorization). The unconditional clause therefore cannot pass at M1, and "M1–M2" lets a scored M1 claim go out ungated.
- **Change:**

```diff
-| G-SUB-OPT | M1–M2 | P | 100-case matrix (25 small, 25 degenerate/ill-scaled/infeasible, 50 synthetic) with 100/100 admissibility; no falsely certified hard constraint; truthful infeasible/unbounded; QDLDL pinned explicitly (FE-12); measured latency | restrict by model bounds or refuse; offline parity kept | forl-opt, forl-plan |
+| G-SUB-OPT | M1 on `fsci-opt` and `fmine-lp` (§61.6); re-run on Clarabel admission and for M3 `dual-simplex` | P | 100-case matrix (25 small, 25 degenerate/ill-scaled/infeasible, 50 synthetic) with 100/100 admissibility; no falsely certified hard constraint; truthful infeasible/unbounded; if Clarabel is admitted, QDLDL pinned explicitly and shown in the receipt (FE-12). Latency is measured in the F-kind spike (b), not here (§64.2 one kind) | restrict by model bounds or refuse; offline parity kept | forl-opt, forl-plan |
```

### R1-cc_2-13 · G-SP-08 cannot pass for thermo-bearing worlds as worded

- **Target:** `12_partIX.md` §61.6: `| G-SP-08 | Same world, seed and pins give identical C0 ledgers on two ISAs`; `13_partX.md` §66.4: `| G-SP-08 | K |`.
- **Category:** correctness. **Severity:** medium.
- **Rationale.**
  - FD-06 caps `fs-thermochem` at `one-host` (§61.5; OPEN-NUM-03: "thermo-bearing paired seasons are one-host").
  - "Identical C0 ledgers on two ISAs" is therefore unachievable for any world whose C0 ledger passes through a thermo-bearing step, so as worded G-SP-08 fails on every thermo-bearing world.
  - Part I's G-SP-08 row (plan:2138) already has the right scope: "identical C0 ledgers across hosts for thermo-free worlds, and on one host for thermo-bearing worlds (FD-06 caps `fs-thermochem` at one-host; §61.5)".
  - D12's note 3 asked for this rewording, and both Part IX and Part X still have the old text.
- **Change** (the same text in both files):

```diff
@@ 12_partIX.md §61.6
-| G-SP-08 | Same world, seed and pins give identical C0 ledgers on two ISAs and identical C1 trajectories on one ISA at 1/2/4/8 workers (FE-08) | M1 |
+| G-SP-08 | Same world, seed and pins give identical C0 ledgers across ISAs for thermo-free worlds and on one host for thermo-bearing worlds (FD-06 `one-host` ceiling; §61.5), and identical C1 trajectories on one ISA (one host if thermo-bearing) at 1/2/4/8 workers (FE-08; = Part I's row) | M1 |
@@ 13_partX.md §66.4
-| G-SP-08 | K | Same world, seed and pins give identical C0 ledgers on two ISAs and identical C1 trajectories on one ISA at 1/2/4/8 workers (FE-08) | paired comparisons refused | forl-runtime, forl-vv |
+| G-SP-08 | K | Same world, seed and pins give identical C0 ledgers across ISAs for thermo-free worlds and on one host for thermo-bearing worlds (FD-06; §61.5), and identical C1 trajectories on one ISA (one host if thermo-bearing) at 1/2/4/8 workers (FE-08) | paired comparisons refused | forl-runtime, forl-vv |
```

### R1-cc_2-14 · OPEN-TIME-01 and OPEN-CLK-01 are one open item with two defaults

- **Target:** `12_partIX.md` §57.8: `| OPEN-TIME-01 | Same-tick precedence classes`; `13_partX.md` §69.6: `| OPEN-CLK-01 (D6 §25.4; DR-X3-11) |`.
- **Category:** dedupe. **Severity:** medium.
- **Rationale.**
  - Both items cover same-tick precedence, with different defaults:
    - OPEN-TIME-01: "B1's priority classes; any pair not declared in `registries/priority.toml` refuses with 944".
    - OPEN-CLK-01: "D6's nine-class order: 0 Close, 1 Expire, 2 Exogenous, 3 Commit, 4 Collect, 5 Release, 6 Authority, 7 Execute, 8 Wake. Ties break on the stable Digest32 id".
  - Part III §25 (plan:5674, plan:5799) owns OPEN-CLK-01, and Part V (plan:7734) points there.
  - The two defaults are compatible: the nine-class order fills `priority.toml`, and 944 covers pairs it does not declare. They should be stated once.
- **Change:**

```diff
@@ 12_partIX.md §57.8
-| OPEN-TIME-01 | Same-tick precedence classes (lab return, expiry, approval, refusal, decision) | B1's priority classes; any pair not declared in `registries/priority.toml` refuses with 944 | §25 trace test (FE-05) |
+| OPEN-TIME-01 | **Alias of OPEN-CLK-01** (§25.4, single home). Default: D6's nine-class order populates `registries/priority.toml`; any pair it does not declare refuses with 944 `event_order_ambiguous` | §25 trace test; G-CLK-ORDER (FE-05) |
```

Part X's OPEN-CLK-01 row should add "an undeclared pair refuses 944 (§60.9)". Its last cell is one long line, so I only name the phrase to add.

**Forwarded:** Part XI (plan:15321) says "undeclared ties refuse 934". That is wrong: 934 is an OPT code, and §60.9 has 944 `event_order_ambiguous`. Part XI is my own draft and outside this round's scope.

### R1-cc_2-15 · Part IX still uses the retired codename "Docket" (ADR-027 → Gazette)

- **Target:** `12_partIX.md` §60.3: `| **forl-emissions** |`, `| forl-rulebook | K | Docket |` and `| forl-search-worker | V island | Flange |`.
- **Category:** consistency. **Severity:** medium.
- **Rationale.** Spine ADR-027 retired "Docket" as a codename in favour of Gazette. Part IX's crate table, which is the source `registries/crates.toml` is generated from, still uses it three times. A registry built from it would carry a retired codename.
- **Change:**

```diff
-| **forl-emissions** | **K** | **Pipestill** | **combustion, SMR, FCC regenerator, flare, fugitive and sulfur emissions from flowsheet state; emission factors and methods as cards; feeds Docket and permits** | **stream, qty, claim, basis, unitops** | — | **M1 (CO₂, SO₂)** | **6–10** |
+| **forl-emissions** | **K** | **Pipestill** | **combustion, SMR, FCC regenerator, flare, fugitive and sulfur emissions from flowsheet state; emission factors and methods as cards; feeds Gazette and permits** | **stream, qty, claim, basis, unitops** | — | **M1 (CO₂, SO₂)** | **6–10** |
-| forl-rulebook | K | Docket | `RuleEdition`, programs, RVO and RIN arithmetic | types, qty, claim | — | M1 | 8–12 |
+| forl-rulebook | K | Gazette | `RuleEdition`, programs, RVO and RIN arithmetic | types, qty, claim | — | M1 | 8–12 |
-| forl-search-worker | V island | Flange | corpus search for `ask`, `explain`, Docket texts | wire | frankensearch (worker) | M3 | 2–4 |
+| forl-search-worker | V island | Flange | corpus search for `ask`, `explain`, Gazette texts | wire | frankensearch (worker) | M3 | 2–4 |
```

### R1-cc_2-16 · Stale or dangling section pointers

- **Target:**
  - `13_partX.md` §66.9: rows `| G-NUM-01 | §61.5 |`, `| G-STORE-01 | §62.6 |`, `| G-SEC-01 | §63.7 |` and `| G-SEC-02 | §63.7 |`;
  - `12_partIX.md` §58.4: "(R1 §4.10; §61.7)";
  - `12_partIX.md` §58.7: "domain log root (§62.5)".
- **Category:** clarity. **Severity:** medium.
- **Rationale.** I checked each against Part IX's headings.

  | Pointer as written | What is actually there | Correct pointer |
  |---|---|---|
  | G-NUM-01 → §61.5 | gates are listed in §61.6 | §61.6 |
  | G-STORE-01 → §62.6 | §62.6 is "Receipts"; storage gates are in §62.7 | §62.7 |
  | G-SEC-01, G-SEC-02 → §63.7 | §63.7 is "Rights are sets" | §63.9 ("Gates, failure modes and phases") |
  | §58.4 → "§61.7" | §61.7 does not exist; Randomness is in §61.5 | §61.5 |
  | §58.7 → "§62.5" | §62.5 is the fsqlite projection; the log root is in §62.3 | §62.3 |

- **Change:**

```diff
@@ 13_partX.md §66.9
-| G-NUM-01 | §61.5 | M0 | K | `check-libm` clean; `det` goldens byte-identical on arm64 and x86-64; NaN and −0.0 canonicalization | C0 claims withheld | forl-qty (fs-math pin), xtask |
-| G-STORE-01 | §62.6 | M0 | K | WAL and torn-tail recovery, read-after-commit, backup/restore, as-of by replay, cross-target open, 10⁶-record chain verify | KILL-STORE-01 path | forl-store |
-| G-SEC-01 | §63.7 | M1 | K | Three-verifier vectors; `forl-verify` omitted/fake/harmless traces; A2 token single-use race test over 1,000 lab seeds | = G-VV-RG5-03 fail | forl-verify, forl-signer |
-| G-SEC-02 | §63.7 | before M2-PILOT | X | An independent penetration test of the deployment before any production site data is ingested | M2-PILOT blocked | program |
+| G-NUM-01 | §61.6 | M0 | K | `check-libm` clean; `det` goldens byte-identical on arm64 and x86-64; NaN and −0.0 canonicalization | C0 claims withheld | forl-qty (fs-math pin), xtask |
+| G-STORE-01 | §62.7 | M0 | K | WAL and torn-tail recovery, read-after-commit, backup/restore, as-of by replay, cross-target open, 10⁶-record chain verify | KILL-STORE-01 path | forl-store |
+| G-SEC-01 | §63.9 | M1 | K | Three-verifier vectors; `forl-verify` omitted/fake/harmless traces; A2 token single-use race test over 1,000 lab seeds | = G-VV-RG5-03 fail | forl-verify, forl-signer |
+| G-SEC-02 | §63.9 | before M2-PILOT | X | An independent penetration test of the deployment before any production site data is ingested | M2-PILOT blocked | program |
@@ 12_partIX.md §58.4
-  (R1 §4.10; §61.7). Seed roots for confirmation are minted from an operating-system CSPRNG through the audited
+  (RR1 §4.10; §61.5). Seed roots for confirmation are minted from an operating-system CSPRNG through the audited
@@ 12_partIX.md §58.7
-  identity is the domain log root (§62.5).
+  identity is the domain log root (§62.3).
```

**[U]** I assume "R1 §4.10" in §58.4 means research report RR1, as the spine citation rule requires. If it means the R1 plan-review document instead, keep "R1".

### R1-cc_2-17 · "Every class ships at A2" contradicts spine §3

- **Target:** `15_appendices.md` A.2: `  policy-ratification level. Every class ships at A2 (ADR-020).`; E.6: `| "Every class ships at L1" (C090, P03 delegability scale) | Every class ships at A2 (ADR-020) |`.
- **Category:** correctness. **Severity:** medium.
- **Rationale.**
  - Spine §3 gives three tiers: agent-eligible classes ship at **no more than** A2; DC-APC, DC-MOC, DC-DEFER and DC-CAPEX are capped at A1; DC-SIS and DC-REG have no agent path.
  - "Every class ships at A2" over-grants authority to six classes, and two of them are the safety and regulatory classes.
  - The glossary is where a fresh agent will look up a ceiling.
- **Change:**

```diff
@@ A.2
-  policy-ratification level. Every class ships at A2 (ADR-020).
+  policy-ratification level. Agent-eligible classes ship at no more than A2; DC-APC, DC-MOC, DC-DEFER and DC-CAPEX are
+  capped at A1; DC-SIS and DC-REG have no agent path (spine §3; ADR-020).
@@ E.6
-| "Every class ships at L1" (C090, P03 delegability scale) | Every class ships at A2 (ADR-020) | Different scales (A.3); A2 is the spine's statement of the same posture |
+| "Every class ships at L1" (C090, P03 delegability scale) | Agent-eligible classes ship at ≤ A2; four classes capped at A1; DC-SIS and DC-REG have no agent path (spine §3; ADR-020) | Different scales (A.3); the A-ceilings are the spine's statement of a stricter posture |
```

### R1-cc_2-18 · Stream keying omits `SeedBlockId`, so confirmation seeds look derivable from the public manifest

- **Target:** `15_appendices.md` A.2: `- **\`BatteryId\` / \`DesignId\`**: \`DesignId\` hashes the pre-execution manifest without seed commitments and keys every`; `12_partIX.md` §61.5: `and the \`WorldIndex\` axes (FE-05).`.
- **Category:** correctness. **Severity:** medium.
- **Rationale.**
  - Part V (plan:7789) says "Streams are keyed on `DesignId`, not `BatteryId`", and its `StreamKey` carries `block: SeedBlockId`.
  - §63.6 says confirmation roots are "fresh, disjoint, server-held blocks minted per battery" and "No API returns a `seed_root`".
  - The two shorter statements leave out the block. A.2 says `DesignId` "keys every stream", and §61.5 says streams are keyed "on `DesignId` and the `WorldIndex` axes".
  - Read literally, they let anyone holding the public manifest re-derive confirmation streams. That defeats G-SP-05 and FE-05.
- **Change:**

```diff
@@ 15_appendices.md A.2
-- **`BatteryId` / `DesignId`**: `DesignId` hashes the pre-execution manifest without seed commitments and keys every
-  stream; `BatteryId` adds the commitments (FE-05; DR-X3-9).
+- **`BatteryId` / `DesignId`**: `DesignId` hashes the pre-execution manifest without seed commitments. A stream key is
+  (`DesignId`, `SeedBlockId`, `WorldIndex` axes); confirmation blocks draw from server-held roots that no API returns
+  (§63.6). `BatteryId` adds the commitments (FE-05; DR-X3-9; Part V `StreamKey`).
@@ 12_partIX.md §61.5
-and the `WorldIndex` axes (FE-05). Exogenous keys are (battery, season, process, calendar bucket); endogenous keys
+the `SeedBlockId` (whose confirmation roots are server-held, §63.6) and the `WorldIndex` axes (FE-05; Part V
+`StreamKey`). Exogenous keys are (battery, season, process, calendar bucket); endogenous keys
```

### R1-cc_2-19 · Conduits C1–C5 collide with determinism classes C0–C4

- **Target:** `12_partIX.md` §63.3: `- **Conduits.** C1 Z-DMZ → Z-FORL, data in.`; `- **C5** (DR-X5-13)`; §63.9: `- M5: C3 adapters`; `15_appendices.md` A.3 (the table "Scales that share letters").
- **Category:** clarity. **Severity:** medium.
- **Rationale.**
  - Part IX uses "C1" to mean both "conduit Z-DMZ → Z-FORL" (§63.3) and "deterministic to tolerance" (§61.5), and "C3" for both a write lane and a class.
  - Part VI does the same (plan:10062, "except C2 and C3").
  - A.3 exists to stop exactly these collisions (ADR-008 renamed RCN, REV and SEV for this reason).
  - Renaming the conduits to CD1–CD5 is cheaper than renaming the determinism classes, which appear in hundreds of rows. A lint can then reject a bare "Cn" outside a determinism context.
- **Change:**

```diff
@@ 12_partIX.md §63.3
-- **Conduits.** C1 Z-DMZ → Z-FORL, data in. C2 Z-FORL → Z-WARRANT, `EffectIntent` only. C3 Z-WARRANT → L4 business
-  systems, from M5 and only by owner ruling. C4 Z-SIGNER → Z-WARRANT, signed tokens and grants.
-- **C5** (DR-X5-13): Z-FORL → human → Z-OT, file only. The file carries the ratified `body_digest` and a Z-SIGNER
+- **Conduits** (CD, renamed from C to avoid determinism classes C0–C4; A.3). CD1 Z-DMZ → Z-FORL, data in. CD2 Z-FORL →
+  Z-WARRANT, `EffectIntent` only. CD3 Z-WARRANT → L4 business systems, from M5 and only by owner ruling. CD4 Z-SIGNER
+  → Z-WARRANT, signed tokens and grants.
+- **CD5** (DR-X5-13): Z-FORL → human → Z-OT, file only. The file carries the ratified `body_digest` and a Z-SIGNER
@@ 12_partIX.md §63.9
-- M5: C3 adapters, only by owner ruling (OPEN-OWN-01, OPEN-OWN-13).
+- M5: CD3 adapters, only by owner ruling (OPEN-OWN-01, OPEN-OWN-13).
@@ 15_appendices.md A.3
 Other scales renamed to avoid collisions (ADR-008): reversibility REV0–REV3; reconciliation RCN0–RCN3; severity
+conduits CD1–CD5 (§63.3; not determinism classes C0–C4);
```

**Forwarded:** Part VI's INV-WAR-4 "except C2 and C3" (plan:10062) needs the same rename (cc_3).

### R1-cc_2-20 · The repository layout omits registries other parts depend on, and §65.4 points at invisible notes

- **Target:** `12_partIX.md` §60.7: `├── registries/             crates, loc_budget, lifts, refusals,` (two lines); `13_partX.md` §65.4: `3. Every \`GateId\` resolves in \`registries/gates.toml\` (proposed; DRAFTER NOTES), aliases included.`.
- **Category:** clarity. **Severity:** medium.
- **Rationale.**
  - These files are named elsewhere but missing from §60.7's tree:
    - `registries/gates.toml` (§65.4 lint 3; INV-VV-06's loader);
    - `registries/aliases.toml` (§60.9: "Aliases are exact strings in `registries/aliases.toml`");
    - the gate tolerance file `forl-gate-tolerances.toml`, named in §64.5 (13_partX.md lines 120 and 213);
    - `forl-claims.json` (§65).
  - assemble.py moves DRAFTER NOTES blocks out to INTEGRATION_NOTES.md. So "(proposed; DRAFTER NOTES)" in the assembled plan points a fresh agent at text that is not in the plan (plan:14449).
- **Change:**

```diff
@@ 12_partIX.md §60.7
-├── registries/             crates, loc_budget, lifts, refusals, calendars, priority, units, decision_classes,
-│                           human_acts, verbs, questions, oracles, unit_cards, sources, archive_snapshots
+├── registries/             crates, loc_budget, lifts, refusals, calendars, priority, units, decision_classes,
+│                           human_acts, verbs, questions, oracles, unit_cards, sources, archive_snapshots,
+│                           gates (§66; INV-VV-06), aliases (§60.9), gate tolerances (§64)
+├── forl-claims.json        the claims registry (§65)
@@ 13_partX.md §65.4
-3. Every `GateId` resolves in `registries/gates.toml` (proposed; DRAFTER NOTES), aliases included.
+3. Every `GateId` resolves in `registries/gates.toml` (§60.7), aliases included (`registries/aliases.toml`, §60.9).
```

### R1-cc_2-21 · "R1 commercial classes" should read "REV1 commercial classes"

- **Target:** `13_partX.md` §69.2: `| OPEN-OWN-11 | DR-13 | Ceilings per decision class; R1 commercial classes after M4 |` (and in OPEN-OWN-01's cell); §69.6: `| DR-13 | R1 commercial classes after M4 (→ OPEN-OWN-11) |`.
- **Category:** consistency. **Severity:** medium.
- **Rationale.**
  - ADR-008 and A.3 rename reversibility to REV0–REV3, because "R1" is research report RR1 or review round 1.
  - Part 0 (plan:623, plan:632) and Part VI (plan:9928) already write "REV1 commercial classes (DC-SPOT, DC-HEDGE, DC-RIN-TRADE)".
  - Part X keeps "R1" in five places. The spine's FE-17 text still says "R1 commercial classes" too, but A.3 governs naming. This is a spelling fix, not a decision change.
- **Change** (`13_partX.md`):

```diff
@@ §69.2
-| OPEN-OWN-11 | DR-13 | Ceilings per decision class; R1 commercial classes after M4 | only INV-WAR-12-admissible options: repair (a), R1 commercial classes capped at A2; repair (b), up to A3 only with a proven veto-before-binding window; or one level lower for every SEV2 class (FE-17) | one level lower for every SEV2 class; R1 commercial classes at A2 through M4 | INV-WAR-12; evidence that a veto window closes before binding | ceiling rows in `decision_classes.toml` above A2 for commercial classes |
+| OPEN-OWN-11 | DR-13 | Ceilings per decision class; REV1 commercial classes (DC-SPOT, DC-HEDGE, DC-RIN-TRADE) after M4 | only INV-WAR-12-admissible options: repair (a), REV1 commercial classes capped at A2; repair (b), up to A3 only with a proven veto-before-binding window; or one level lower for every SEV2 class (FE-17) | one level lower for every SEV2 class; REV1 commercial classes at A2 through M4 | INV-WAR-12; evidence that a veto window closes before binding | ceiling rows in `decision_classes.toml` above A2 for commercial classes |
@@ §69.6
-| DR-13 | R1 commercial classes after M4 (→ OPEN-OWN-11) | A2 through M4 | a veto-window ADR |
+| DR-13 | REV1 commercial classes after M4 (→ OPEN-OWN-11) | A2 through M4 | a veto-window ADR |
```

The same substitution applies in OPEN-OWN-01's option (c), "(b) + R1 commercial classes at A3".

### R1-cc_2-22 · The dual-simplex trigger and acceptance thresholds are not labelled

- **Target:** `12_partIX.md` §61.1: `| Own simplex | Bounded dual simplex only on a measured miss: ≥ 2× end to end at matching proof quality, or BET-06's falsifier |`.
- **Category:** clarity. **Severity:** medium.
- **Rationale.**
  - §61.1 says the simplex is built "only on a measured miss: ≥ 2× end to end". G-M3-SIMPLEX requires "≥ 5× warm-start speedup".
  - A reader can take these as two conflicting thresholds for the same thing. They are probably a trigger (a ≥ 2× *expected* end-to-end gain justifies the build) and an acceptance test (a ≥ 5× *measured* warm-start gain on the per-solve kernel), but neither part says so.
  - A fresh agent cannot tell whether a 3× result keeps or kills the feature.
- **Change:**

```diff
-| Own simplex | Bounded dual simplex only on a measured miss: ≥ 2× end to end at matching proof quality, or BET-06's falsifier | **DESIGN** | DR-05; FE-18 |
+| Own simplex | Bounded dual simplex only on a measured miss. **Trigger** (build it): a profiled ≥ 2× end-to-end season gain at matching proof quality is projected, or BET-06's falsifier fires. **Acceptance** (keep it): G-M3-SIMPLEX's ≥ 5× measured warm-start per-solve speedup over the admitted cold backend; a miss fires KILL-M3-SOLVER | **DESIGN** | DR-05; FE-18 |
```

### R1-cc_2-23 · Two different ID grammars

- **Target:** `12_partIX.md` §60.9, `**ID grammar (FE-06, per-kind productions).**`; `13_partX.md` §66.1, `- **ID grammar (FE-06).** Productions are per kind, with exact scoped aliases:`.
- **Category:** dedupe. **Severity:** medium.
- **Rationale.** Both sections give FE-06 productions, and they differ in four ways.
  1. Bets: `BET-<NN>[a-z]?` in §60.9 vs `BET-<NN>[a|b]` and `BET-<AREA>-<NN>[b]` in §66.1.
  2. Gates: §60.9's `G-<AREA>[-<SUB>]*-<NN|NAME>` vs §66.1's five alternatives.
  3. Kills: §60.9 has no kill production at all.
  4. Missing ids: §66.1's `KILL-<AREA>-<NAME|NN>` does not parse **KILL-CVC** (plan:2583; §15.9), and neither gate grammar parses **G-SP-03a** or **G-SP-03b** (§66.3), because `<NN>` has no suffix.

  "Lint refuses an unparsable ID" (§60.9), so either production refuses live ids. §60.9 should be the single home, since it sits beside the refusal registry and `aliases.toml`.
- **Change:**

```diff
@@ 12_partIX.md §60.9
-- `G-<AREA>[-<SUB>]*-<NN|NAME>` parses `G-VV-RG2-01`, `G-SUB-RESOLVE` and `G-Q001` (GATE-Q001 is its alias; its
-  narrowed exit is Part X's row).
+- `G-<AREA>[-<SUB>]*-<NN[a-z]?|NAME>` parses `G-VV-RG2-01`, `G-SP-03a`, `G-SUB-RESOLVE` and `G-Q001` (GATE-Q001 is
+  its alias; its narrowed exit is Part X's row).
+- `KILL-<AREA>[-<SUB>]*[-<NN|NAME>]` parses `KILL-M3-SOLVER`, `KILL-GYM-W3` and `KILL-CVC`.
@@ 13_partX.md §66.1
-- **ID grammar (FE-06).** Productions are per kind, with exact scoped aliases:
+- **ID grammar (FE-06).** The productions have one home, §60.9; the lists below are examples, not a second grammar.
```

---

## LOW

### R1-cc_2-24 · The crate LOC total is mis-derived

- **Target:** `12_partIX.md` §60.3: `**Totals (derived).** R1's rows sum to 408–680 kLOC`.
- **Category:** correctness. **Severity:** low.
- **Rationale.** I summed the 67 rows of the §60.3 table by script, counting `dispatch-{…}` × 5 and `≤` caps as 0 at the low end. The table, including the ADR-023 rows, sums to **419–698 kLOC**: 408 + 11 = 419 at the low end and 680 + 18 = 698 at the high end. The text instead rounds R1's low figure up to ~420 *before* adding 11, which gives an unrepresentable 431. The §60.1 and §60.8 TARGET must use the same figure.
- **Change:**

```diff
-**Totals (derived).** R1's rows sum to 408–680 kLOC, with `≤` budgets counted as zero at the low end; R1 rounds
-this to ~420–680. ADR-023 adds 11–18 kLOC, giving **≈ 431–698 kLOC** of product crates by M6.
+**Totals (derived).** R1's rows sum to 408–680 kLOC, with `≤` budgets counted as zero at the low end. ADR-023 adds
+11–18 kLOC, giving **419–698 kLOC** of product crates by M6 (the table above, summed; R1's "~420–680" is the
+pre-ADR-023 rounding).
```

### R1-cc_2-25 · Two H-overflow derivations with different inputs

- **Target:** `12_partIX.md` §57.6: `- **W-QTY-4: why the cumulative ledger is i128 (derived; FE-31 states ~7.24 years).**`; `15_appendices.md` F.2: `| i64 overflow of cumulative H at 200 kb/d |`.
- **Category:** consistency. **Severity:** low.
- **Rationale.**
  - Each derivation is correct for its inputs. I re-derived both:
    - 870 kg/m³ and 12.8 wt% give 3.513 × 10¹⁵ µmol/d, so 2,625 d, or 7.19 yr.
    - 850 kg/m³ and 13 wt% give 3.486 × 10¹⁵ µmol/d, so 2,646 d, or 7.24 yr.
  - Two inputs sets for the same headroom figure invite a "which is right" question. F.2 should cite W-QTY-4 rather than re-derive it.
  - The conclusion (i128) is unchanged.
- **Change:**

```diff
-| i64 overflow of cumulative H at 200 kb/d | 3.49×10¹⁵ µmol/d → 7.24 years | DERIVATION: 200,000 bbl/d × 0.158987 m³ × 850 kg/m³ × 0.13 / 1.00794 g/mol; (2⁶³−1)/rate (FE-31) |
+| i64 overflow of cumulative H at 200 kb/d | 3.51×10¹⁵ µmol/d → 7.19 years (FE-31's 7.24 uses 850 kg/m³ and 13 wt%) | DERIVATION, single home W-QTY-4 (§57.6): 200,000 bbl/d × 0.158987 m³ × 870 kg/m³ × 0.128 / 1.00794 g/mol; (2⁶³−1)/rate |
```

### R1-cc_2-26 · CRN trim ratio: F.6 uses B7's figure, while §64.10 uses the one reproducible from the printed SDs

- **Target:** `15_appendices.md` F.6: `  operational noise. Probe ratios: same-slate giveaway trim 30,334×; moderate slate change 49.8×; large slate change`.
- **Category:** correctness. **Severity:** low.
- **Rationale.**
  - B7 (B7_verification_gauntlet.md:228) prints σ_paired $0.83M against σ_unpaired $143.95M and states 30,334×.
  - (143.95/0.83)² = **30,079×**. ADJ_cc3 P3 (ADJ_cc3_X2_X7.md:140) and X7 (X7_cod1_on_B7.md:55) both verify this and attribute 30,334× to unrounded inputs.
  - §64.10 already uses 30,079×, and Part V (plan:7815) uses 30,334×. One figure with its provenance is better than two.
- **Change:**

```diff
-  operational noise. Probe ratios: same-slate giveaway trim 30,334×; moderate slate change 49.8×; large slate change
+  operational noise. Probe ratios: same-slate giveaway trim 30,079× from the printed SDs (B7 states 30,334× from unrounded inputs; ADJ_cc3 P3); moderate slate change 49.8×; large slate change
```

**Forwarded:** Part V (plan:7815) should get the same treatment (cc_1).

### R1-cc_2-27 · Research-report citations use R#, not RR#, and an undefined "[R]" label

- **Target:**
  - `15_appendices.md` A.1: `(R6 §7.2 [R])`;
  - F.10: `**FACT (R6 §1.6 [V references]).**`;
  - F.11: `**FACT (R6 §1.5 [V]/[R] as marked there).**`;
  - G.1: `| R4 §8 |` (×3);
  - F.8: `R2 §1.3` (fixed in 06);
  - `13_partX.md` §64.7: "R6 holds 39".
- **Category:** consistency. **Severity:** low.
- **Rationale.**
  - The spine's citation rule writes research reports as RR1..RR6, because "R1" is overloaded (round 1, reversibility, R1 ADR numbers).
  - I checked the targets. `planning/research/R4_runtime_suite_and_siblings.md` §8 is "Part B1: franken_chemistry, and the refining/chemistry boundary"; it discusses SRK, Grayson–Streed, VLLE and LHHW at lines 509–511 and 787–819. So "R4 §8" means **RR4 §8** and is correctly targeted.
  - `[R]` and `[V]` are the research report's own markers. Citing them needs a gloss.
- **Change** (`15_appendices.md`; representative hunks, and the same substitution applies to the other occurrences):

```diff
@@ A.1
-- **TAN**: total acid number (mg KOH/g). Naphthenic-acid corrosion becomes material above about 0.5 (R6 §7.2 [R]).
+- **TAN**: total acid number (mg KOH/g). Naphthenic-acid corrosion becomes material above about 0.5 (RR6 §7.2, marked "[R]" there).
@@ G.1
-| UA-FORL-09 | Lumped and LHHW kinetic laws [FS] | R4 §8; OPEN-WDG-04 | Graduation of local kinetics | Refining-local behind a graduation bead (OPEN-OWN-10) |
+| UA-FORL-09 | Lumped and LHHW kinetic laws [FS] | RR4 §8; OPEN-WDG-04 | Graduation of local kinetics | Refining-local behind a graduation bead (OPEN-OWN-10) |
```

### R1-cc_2-28 · Appendix J arithmetic does not reproduce from its own rows

- **Target:** `15_appendices.md` J.1: `| EBITDA | $6–12/bbl → $420–840M/yr | DERIVATION from the rows above |`; J.3: `- RVO: obligated volume 2.2–2.45 B gal × 14–16% → 335–370M RINs`; J.6: `  $0.30/bbl × 200,000 bbl/d × 365 d = $21.9M/yr.`.
- **Category:** correctness. **Severity:** low.
- **Rationale.**
  - **J.1.** Interval arithmetic on the rows gives margin − opex − turnaround = (12 − 5.7 − 1.4) to (18 − 5.3 − 0.8) = **$4.9–11.9/bbl**, or $343–833M/yr at 70 MMbbl. "$6–12" is close to margin − opex with turnaround excluded (6.3–12.7), but the row says "from the rows above". J.4's "share of EBITDA" (19/840 to 161/420, i.e. 2–38%) inherits the error: on the corrected band it is 19/833 to 161/343, i.e. 2–47%.
  - **J.3.** 2.2 × 0.14 = 0.308 B and 2.45 × 0.16 = 0.392 B, which gives **308–392M** RINs, not 335–370M. The dollar range $335–890M follows from 335–370M, so the RIN count probably comes from year-specific percentages in P02 **[U]**. Either state those percentages or correct the product.
  - **J.6.** It uses 365 days, while J.1 sets 350 operating days "throughout". At 350 days, $0.30/bbl × 200 kb/d is $21.0M/yr.
- **Change:**

```diff
@@ J.1
-| EBITDA | $6–12/bbl → $420–840M/yr | DERIVATION from the rows above |
+| EBITDA | $4.9–11.9/bbl → $343–833M/yr (margin − cash opex − turnaround, interval arithmetic; $6.3–12.7 before turnaround) | DERIVATION from the rows above |
@@ J.3
-- RVO: obligated volume 2.2–2.45 B gal × 14–16% → 335–370M RINs × $1.0–2.4 = $335–890M/yr gross. Wholesale pass-through
+- RVO: obligated volume 2.2–2.45 B gal × 14–16% → 308–392M RINs × $1.0–2.4 = $308–941M/yr gross (P02's 335–370M uses year-specific percentages [U]). Wholesale pass-through
@@ J.6
-  $0.30/bbl × 200,000 bbl/d × 365 d = $21.9M/yr.
+  $0.30/bbl × 200,000 bbl/d × 350 d = $21.0M/yr (J.1 convention; $21.9M at 365 d).
```

J.4's "share of EBITDA" row should then read `| share of EBITDA ($343–833M) | 2% | 47% | 19/833 and 161/343 |`.

### R1-cc_2-29 · The glossary uses the non-canonical `KILL-W3`

- **Target:** `15_appendices.md` A.2: `  learning clearing behind KILL-W3 (DR-X6-12).`; Appendix B rows `| H-B2-F \`bb-qwt\`` and `| H-B6-C \`bb-a4c\``.
- **Category:** consistency. **Severity:** low.
- **Rationale.**
  - The plan uses `KILL-GYM-W3` 30 times (for example plan:6345 and plan:6359) and `KILL-W3` 9 times.
  - Only `GATE-<X>` ↔ `G-<X>` is a declared alias family (ADR-006). No `KILL-W3` alias is declared, so §65.4's lint refuses it.
  - Either use the canonical id or declare the alias in `aliases.toml`. Using the canonical id is simpler.
- **Change:**

```diff
-  learning clearing behind KILL-W3 (DR-X6-12).
+  learning clearing behind KILL-GYM-W3 (DR-X6-12).
```

The same substitution applies in Appendix B's two rows.

### R1-cc_2-30 · C.5 section pointers for FE-06 and FE-12 are stale

- **Target:** `15_appendices.md` C.5: `| 06 | HIGH | Refusals and grammar |` and `| 12 | MED | Evidence |`.
- **Category:** clarity. **Severity:** low.
- **Rationale.**
  - FE-06 points at "§0.3, §65". The refusal registry and the ID grammar actually live in §60.9 (and §66.1 per R1-cc_2-23), and §65 is the claims registry.
  - FE-12's QDLDL clause is implemented in §61.6 and §66.2, not in "§65, App. E". Its "[U]" can go: FD-09 records "QDLDL pinned explicitly".
- **Change:**

```diff
-| 06 | HIGH | Refusals and grammar | Distinct codes; per-kind ID grammar; decision ids always qualified (H-B5-D1, CVC, H-B6-D1) | §0.3, §65 |
+| 06 | HIGH | Refusals and grammar | Distinct codes; per-kind ID grammar; decision ids always qualified (H-B5-D1, CVC, H-B6-D1) | §0.3, §60.9, §66.1 |
-| 12 | MED | Evidence | MOR final; C118 + E025 for policy exclusion; QDLDL pinned [U] | §65, App. E |
+| 12 | MED | Evidence | MOR final; C118 + E025 for policy exclusion; QDLDL pinned if Clarabel is admitted (FD-09) | §61.6, §65, App. E |
```

### R1-cc_2-31 · The registry-lock condition is listed differently in §62.1 and §69.4

- **Target:** `12_partIX.md` §62.1: `| Registry lock | No durable schema freezes before ADR-003, ADR-004, ADR-005, INT-cc2-1..6 and OPEN-C0BASIS-01 (OPEN-OWN-18) are ruled |`; `13_partX.md` §69.4: `registry lock (ADR-017) holds every frozen schema until OPEN-OWN-18, OPEN-R1-04 and the R1 rulings it lists are`.
- **Category:** consistency. **Severity:** low.
- **Rationale.** §62.1 names the ADRs and INT items. §69.4 names OPEN-OWN-18 and OPEN-R1-04, the refusal-registry ruling, which §62.1 omits. An agent checking "can I freeze `forl.receipt.v1`?" gets two different checklists. Keep one list, in §62.1, and add OPEN-R1-04 to it.
- **Change:**

```diff
@@ 12_partIX.md §62.1
-| Registry lock | No durable schema freezes before ADR-003, ADR-004, ADR-005, INT-cc2-1..6 and OPEN-C0BASIS-01 (OPEN-OWN-18) are ruled | **DESIGN** | ADR-017; FE-31 |
+| Registry lock | No durable schema freezes before ADR-003, ADR-004, ADR-005, INT-cc2-1..6, OPEN-C0BASIS-01 (together OPEN-OWN-18) and OPEN-R1-04 (refusal registry) are ruled. Single home; §69.4 cites it | **DESIGN** | ADR-017; FE-31 |
@@ 13_partX.md §69.4
-registry lock (ADR-017) holds every frozen schema until OPEN-OWN-18, OPEN-R1-04 and the R1 rulings it lists are
+registry lock (ADR-017; condition in §62.1) holds every frozen schema until OPEN-OWN-18, OPEN-R1-04 and the R1 rulings it lists are
```

---

## Forwarded, outside my scope (no proposals)

| Where | Issue | Owner |
|---|---|---|
| Part III §26 (plan:5826, plan:5937, plan:5939) | "KILL-M3-SOLVER → Clarabel permanent", "cold Clarabel": the same FE-17 staleness as 02 | agy_1 |
| Part VI (plan:10061, plan:10072) | INV-WAR-3 listed at M0 in G-WAR-01 (see 01); INV-WAR-4 "except C2 and C3" (see 19) | cc_3 |
| Part V (plan:7815) | CRN trim ratio 30,334× (see 26) | cc_1 |
| Part XI BD-033 | "undeclared budget refuses 915 (exit 2)" should be **919** `job_budget_undeclared` (exit 2), per §60.9 | cod_1 / lead (my own draft) |
| Part XI (plan:15321) | "undeclared ties refuse 934" should be **944** `event_order_ambiguous` (see 14) | cod_1 / lead (my own draft) |
| Spine FE-17 text | still says "R1 commercial classes"; A.3/ADR-008 naming governs (see 21) | lead |
