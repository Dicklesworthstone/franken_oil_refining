# P1 rulings · slice S3 (G06, G07, G08 and forks F1, F2, F3, F5)

Principles are the numbers 1–8 in `BRIEF_P1_RULINGS.md`. "Edge" means a new blocking edge added with `br dep add`.
A row marked "confirm" keeps the stage-2 handling and changes no bead. Duplicate items in the fork logs point to the
canonical row. All `br` ids are in the last column; "—" means no bead change.

## stage2_G06.md (assays, L1 world, Gantry/C0, lab slice)

| Item | Question | Ruling | P | Plan quote | Beads changed |
|---|---|---|---|---|---|
| G06-I1 | What is "P-15" in BD-109? | Meta-synthesis §8 P-15 (substrate firewall with qualified numerics; heavy, H₂ and aqueous regimes uncertified); anchors §14.11, §55; erratum | 1 | meta §8 "P-15 … one-host thermo; heavy, H₂ and aqueous regimes uncertified" | BD-109 forl-thermo-3sd3 |
| G06-I2 | PK-9 at M1 despite §54.8 "n/a" | §66.2 canonical: PK-9 runs at M1 on every Promoted family; erratum to §54.8 | 1 | §66.2 G-SUB-PACK row; §54.8 "PK-9 promotion … n/a" | BD-327 forl-packm1-atll |
| G06-I3 | G-XT-03:M1 observed vs §70.17 "Pass" | Observed arm governs, never blocks M1; a track claim still needs Pass; optional erratum | 1 | Lead answer (LEAD_INTEGRATION_LOG): G-XT-03 keeps its M1 observed arm; §70.17 "observed: recorded if available, never blocks (FE-04)" | BD-360 forl-xt03-kow8 |
| G06-I4 | ORC-09's 51.727 input vector | Pinned: D = 0.84, T₁₀/T₅₀/T₉₀ = 220/270/330 °C, tol 1e−3 (R6 O-09 [D]; recomputed 51.7274); in BD-360 test and BD-093 row; erratum | 6 | R6_refining_methods_sota.md:1579 "D = 0.84, T = 220/270/330 gives CCI = 51.727" | BD-360 forl-xt03-kow8; BD-093 forl-oracreg-iy6d |
| G06-I5 | BD-360 has no route to a rigorous TVP | No edge (forl-lab K2 cannot import thermo-bridge); TVP is a provenance-labelled run-time input; missing → 506, arm `Pending`; stated in both beads | 3 | §20.13 "A rigorous equilibrium kernel feeds a protocol model"; §60.3 forl-lab deps | BD-360 forl-xt03-kow8; BD-109 forl-thermo-3sd3 |
| G06-I6 | Late-sealed prediction receipt has no code | 510 subcase `prediction_receipt_late`, exit 3, forl-lab; §60.9 erratum | 2 | §20.13 "every prediction receipt is sealed before its result arrives" | BD-360 forl-xt03-kow8 |
| G06-I7 | BD-107 has no sourced incompatible pair | TOY §15.6 pair stays the fixture with its label; no real-crude screening claim until a sourced pair is registered (601 otherwise) | 8 | BD-107 cell "a fixture blend of two crudes known to be incompatible" | BD-107 forl-contam-wl18 |
| G06-I8 | Method editions not named | Owner-level (OPEN-OWN-04); default: fixture editions labelled, user-supplied hooks | 7 | §20.13 rows "each with edition and domain"; OPEN-OWN-04 | BD-354 forl-labscaf-15vj |
| G06-I9 | Brief says Appendix F = fixtures | Brief wording only; no plan defect | — | App. F is the mathematics appendix | — |
| G06-I10 | IntegrityFault exit 8 vs 3 | Exit 3 (§60.9 Law row canonical); BD-120 corrected; erratum §16.2 | 1 | §60.9 101–103 Law exit 3; §16.2 "else IntegrityFault → exit 8" | BD-120 forl-flow-3p9q; BD-111 forl-unitops-2e00 |
| G06-I11 | Reformer L2 timing | M1 L2 Smith runs on P/N/A lumps from bin sub-accounts or a fixture PIONA, never MTHS-projected; erratum §14.12 | 1 | §14.12 "`mths-n-v1` maps ship at M2–M3 with the first L2 reformer" | BD-115 forl-u-ref-vj0q |
| G06-I12 | ORC-12/ORC-23 timing | G-PS-06 row canonical: exact at M1 via `OracleAdmission`; unpinned → arm Indeterminate, G-PS-06:M1 not Pass, rows `Estimated`; erratum §64.7 | 1 | G-PS-06 "O-10, O-12, O-23, O-27 … pass exactly at M1" | BD-300.1 forl-cardoracles-1-0s84; BD-093 forl-oracreg-iy6d |
| G06-I13 | Reformer M1 truth card owner | Confirm: BD-115 | 4 | §13.4/§16.2.8 "L1 severity-indexed" | BD-115 forl-u-ref-vj0q |
| G06-I14 | Gas plant and preheat owner | Confirm: BD-112.3 and BD-112.1 | 4 | §16.2.8 "CDU/VDU (with desalter and preheat)" | — |
| G06-I15 | BD-116 needs forl-clock | Edge BD-116 → BD-060 (test-only dev-dependency; lib does not import clock) | 3 | BD-116 "a cycle average used in an Ops season refuses" (109) | BD-116 forl-u-cok-me05 |
| G06-I16 | BD-309's planted defects | Both run; erratum adds shear-removal sign error to §66 G-INTEG-02 | 8 | BD-309 "a planted sign error in the shear-removal term" | BD-309 forl-integwf1-zq0p |
| G06-I17 | BD-300 lacks edges to BD-118/BD-120 | Edges BD-300 → BD-118, BD-120; BD-300.2 → BD-118; BD-300.3 → BD-120 | 3 | G-PS-01 "Atom closure on 10⁵ random steps per reacting card"; G-PS-04 plant-wide arm | BD-300 forl-cardoracles-xtj6; BD-300.2 forl-cardoracles-2-b5zd; BD-300.3 forl-cardoracles-3-qwtn |
| G06-I18 | ORC-11/12/23 at M1 | As G06-I12 | 1 | as G06-I12 | see G06-I12 |
| G06-I19 | H₂ header owner | Confirm: BD-117.1 | 4 | FE-28 lists H₂ among M1 offsites | — |
| G06-I20 | BD-121 lacks a rulebook edge | No edge: `RuleEditionId` is a claim id kind, parameters are data, editions bind at BD-149 (already → BD-139); 812 raised by forl-emissions; erratum | 3 | §60.3 forl-emissions deps "stream, qty, claim, basis, unitops"; INV-EMS-04 | BD-121 forl-emis-3b0i |
| G06-I21 | Alkylation L0 basis [U] | Confirm: card refuses to load until it declares a basis; never defaulted | 6 | RR6 "does not say volume or mass" | — |
| G06-I22 | G-TANK-03 has no producing edge | Edges BD-330 → BD-124 and BD-330.2 → BD-124 | 3 | §66.9 G-TANK-03 | BD-330 forl-m2records-9nkz; BD-330.2 forl-m2records-2-b628 |
| G06-I23 | FA revision pins | FD-13 @47a8b993e9 governs the build; f32c64a610fc = EDR re-read; 46e48c36102d = README verdict; erratum §31.10 | 1 | §59.3 FD-13 pin; §31.10 "verified at 46e48c36102d" | BD-126 forl-faprep-9815 |
| G06-I24 | KILL-FA-01 phase | M1–M3 (§67.2 canonical); erratum §31.10 | 1 | §67.2 "M1–M3" | BD-126 forl-faprep-9815 |
| G06-I25 | Freeze-boundary refusals have no code | 502 `migration_lock_held` (exit 6, forl-store, payload OPEN-OWN-18); 502 `schema_change_without_migration` (exit 6); §60.9 errata | 2 | BD-059/BD-125 "a production write is refused"; "a later schema change …" | BD-059 forl-ssfreeze-o4q; BD-125 forl-ledger-lkzl; BD-282 forl-c0freeze-w46w |
| G06-I26 | Volume stages omit GOV | Four stages TOV/GOV/GSV/NSV (§57 canonical); erratum §20.5, §14.10 | 1 | §57.2 VolumeStage | — |
| G06-I27 | BD-282 owner crate | Confirm forl-store; label `crate:forl-store` added | 4 | §60.3 forl-store | BD-282 forl-c0freeze-w46w |
| G06-I28 | G-TANK-02/06 planted defects | Declared before the run; a green record without them → 601 `green_without_live_evidence` | 6 | §0.2 rule 4 (planted defect and honest control) | BD-303 forl-tankrec-3hwk; BD-125 forl-ledger-lkzl |
| G06-I29 | G-EMS-02 per-season arm | Edge BD-304 → BD-159 (season runner) | 3 | G-EMS-02 "a `ReportingGap` table per source class every season" | BD-304 forl-emsrec-b02a |
| G06-I30 | G-FA row vs §66.2 split | Confirm three receipts (P/R/F) | 1 | §66.2 three-way split | BD-126 forl-faprep-9815 |
| G06-Q1 | P-15 | See G06-I1 | 1 | — | see G06-I1 |
| G06-Q2 | PK-9 at M1 | See G06-I2 | 1 | — | see G06-I2 |
| G06-Q3 | Observed rule vs "Pass" | See G06-I3 | 1 | — | see G06-I3 |
| G06-Q4 | ORC-09 vector home | See G06-I4 (BD-093 row carries it) | 6 | — | see G06-I4 |
| G06-Q5 | Register a sourced pair? | See G06-I7 | 8 | — | see G06-I7 |
| G06-Q6 | BD-116 → BD-060 | See G06-I15 | 3 | — | see G06-I15 |
| G06-Q7 | BD-115 L1 card; L2 without MTHS | See G06-I11, I13 | 4 | — | see G06-I11 |
| G06-Q8 | IntegrityFault exit | See G06-I10 | 1 | — | see G06-I10 |
| G06-Q9 | ORC-12/23: Indeterminate or move to BD-093? | See G06-I12 (run in BD-300.1; BD-093 holds the rows) | 1 | — | see G06-I12 |
| G06-Q10 | BD-300 edges | See G06-I17 | 3 | — | see G06-I17 |
| G06-Q11 | BD-121 → BD-139 | Rejected; see G06-I20 | 3 | — | see G06-I20 |
| G06-Q12 | H₂ header in BD-117.1 | See G06-I19 | 4 | — | — |
| G06-Q13 | BD-330 → BD-124 | See G06-I22 | 3 | — | see G06-I22 |
| G06-Q14 | Freeze-boundary codes | See G06-I25; OPEN-OWN-18 to owner list | 2, 7 | — | see G06-I25 |
| G06-Q15 | Extra edge BD-123.2 → BD-044 | Confirmed: the custody chain uses `VcfRuleCard` and `ShrinkageCard` (forl-vcf); kept | 3 | §57.4 "GSV = GOV × CTL × CPL (VCF)" | — |
| G06-Q16 | BD-282 owner crate | See G06-I27 | 4 | — | see G06-I27 |
| G06-Q17 | BD-112.k children reached only via BD-112 | Acceptable: the parent blocks on its children, so transitive reach holds | 3 | §70.17 graph inventories govern prerequisites | — |

## stage2_G07.md (sealed worlds, Slate)

| Item | Question | Ruling | P | Plan quote | Beads changed |
|---|---|---|---|---|---|
| G07-I1 | forl-integrity slot timing | M0: StreamState accounts; M1: slots in forl-truth (BD-142); M4: forl-integrity; erratum §15.5 | 1 | §60.3 forl-integrity phase M4 | BD-142 forl-truth-ee90 |
| G07-I2 | Latency in G-SUB-OPT | Separate perf readout; correctness predicate unchanged | 8 | BD-130 "Correctness … and latency (p95 < 1 s …)" | BD-130 forl-g-opt-ad32 |
| G07-I3 | BET-SP-6 vs BET-SP-06 | BET-SP-06 canonical (`BET-<AREA>-<NN>`); AC line updated | 1 | §66.4 "BET-SP-06 band" | BD-154 forl-g-sp06-7unz |
| G07-I4 | Lab edge for observe/world | Edge BD-144 → BD-354; BD-149 reached through BD-144 | 3 | §20.13 "forl-observe applies the method's r/R noise and lab delay" | BD-144 forl-observe-r7bv; BD-354 forl-labscaf-15vj |
| G07-I5 | BD-305 → BD-148 edge | Confirm (BD-305.2 → BD-148 exists) | 3 | §25.9 IS-law arm | — |
| G07-I6 | Gate rows missing from card index | Tool gap only (plan_tool), no plan defect | — | — | — |
| G07-I7 | SamplingLawReceipt phase | M1 (§60.3 canonical); erratum §38.7 | 1 | §60.3 | BD-148 forl-scen-y3nm |
| G07-I8 | Debug on seed-bearing types | No Debug impl at all (§24.2/§40.2 homes); compile_fail test; erratum §63.6 | 8 | §24.2 "no Debug" | — (BD-148/BD-149 already state no Debug) |
| G07-I9 | θ*-fitted planner receipt | 314 `planner_fitted_at_truth_theta` (exit 7, evaluator); battery refused | 2 | §24.12 "Refuse the battery" | BD-147 forl-pmodel-wsoe; BD-157 forl-bet05-4rzk |
| G07-I10 | Two-family tilt | 715 `two_family_tilt` (exit 3, forl-scenario) | 2 | §25.6 "each weighted estimate …" | BD-148 forl-scen-y3nm |
| G07-I11 | G-SP-LEVER freeze refusal | 714 `lever_rung_unqualified` (exit 3; fix declare decision_only) | 2 | §34.7 "both refuse" | BD-318 forl-leverfreeze-0q8b |
| G07-I12 | Synthetic world naming | Same objects; no change | 8 | BD-122/BD-150 | — |
| G07-I13 | G-PS-03 scope | Scope = named synthetic worlds; archetype claim needs its own run, else 601 `gate_run_scope_mismatch`; erratum §16.9 | 8 | §16.9 "On each M1 archetype …" | BD-301 forl-worldcards-djs6 |
| G07-I14 | G-MKT-06 band | [U]; declared or 715 `study_value_undeclared` | 6 | §66 G-MKT-06 (no band) | BD-310 forl-surmarket-0510 |
| G07-I15 | G-SP-01 invariant list | Confirm INV-SP-13 runs (stricter); erratum §66.3 | 8 | §13.10 "INV-SP-01/03/05/13" | — |
| G07-I16 | 933 ownership | Band owner forl-opt; subcases emitted by the crates named in each subcase row | 1 | §60.9 933 rows | — |
| G07-I17 | Unnamed checker lint | §60.5 L-9 (check-scope) with a planted solver import | 8 | BD-129 "shares no code path with the solver (lint)" | BD-129 forl-checker-jfjt |
| G07-I18 | Replay/nonanticipativity refusals | 601 `receipt_transplanted` (exit 8); 510 `tree_conditioned_on_unavailable_info` (exit 3) + Red certificate | 2 | BD-322 "transplanted receipt … fail[s]"; BD-377 | BD-322 forl-replayrec-xsen; BD-377 forl-nonantic-wp2y |
| G07-I19 | Gate owners outside WP crates | Confirm: §66 owner rows govern; recorded in the WP epic | 1 | §66 owner columns | — |
| G07-I20 | G-PS-03 vs BET-05 overlap | Separate; no shared thresholds | 1 | §16.9; §3 BET-05 | BD-301 forl-worldcards-djs6 |
| G07-Q1 | OPEN-SR-01; BET-05 DOE size | `StudyDecl` fields; undeclared → 715 `study_value_undeclared` | 6 | §3 BET-05 | BD-157 forl-bet05-4rzk |
| G07-Q2 | Codes for items 9–11, 17–18 | See G07-I9..I11, I17, I18 | 2 | — | see rows |
| G07-Q3 | forl-lab → BD-144/BD-149 | See G07-I4 | 3 | — | see G07-I4 |
| G07-Q4 | "Medium monthly LP" | [U]; declared or 506 → readout Indeterminate; Guidance BD-096 500 × 1,500 | 6 | BD-130 cell | BD-130 forl-g-opt-ad32 |
| G07-Q5 | PH-08 minimum effect | `StudyDecl` field; 715 `study_value_undeclared` | 6 | EDR PH-08 | BD-154 forl-g-sp06-7unz |
| G07-Q6 | OPEN-OWN-17, OPEN-NUM-01/02, OPEN-PLAN-02/03, OPEN-LAT-01 | Defaults stand; OPEN-OWN-17 to owner list | 7 | §69.2 defaults | — |

## stage2_G08.md (Shakedown core, Arena, calibration scoring)

| Item | Question | Ruling | P | Plan quote | Beads changed |
|---|---|---|---|---|---|
| G08-I1 | 701–714 on fixtures vs arena-side codes | Confirm: gym-side guards here; full rules downstream | 1 | BD-159 "study-law refusals 701–714 fire on fixtures" | BD-159 forl-gym-4rne |
| G08-I2 | forl-lab not upstream of BD-179 | Edge BD-179 → BD-354 | 3 | §60.3 forl-gym deps "… lab, runtime" | BD-179 forl-lab-s1nz; BD-354 forl-labscaf-15vj |
| G08-I3 | HSE verdict crate | Adjudicator in forl-events (`hse`); erratum §22.11 | 1 | §66.9 G-HSE-03 owner forl-events | BD-306 forl-hserec-viw5 |
| G08-I4 | G-HSE-03 in-season arm key | `G-HSE-03:in-season` (DL-03 suffix canonical) plus unscoped composite after both arms; erratum §70.17 | 1 | Lead answer: DL-03 suffixes canonical | BD-373 forl-hsepolicy-p3f2 |
| G08-I5 | PositionMandate on OperatingCash batteries | Declared in every manifest where FOIL-7 applies; missing → 715 `study_value_undeclared` | 8 | §37.8 `PrimaryUtility::OwnerValue{…PositionMandateRef}` | BD-140 forl-gymc-j7ly |
| G08-I6 | 704 `avoidability_witness_missing` exit | Exit 3 (lead answer; printed in the EDR table) | 1 | LEAD_INTEGRATION_LOG: `avoidability_witness_missing` → 704 exit 3 | — |
| G08-I7 | forl-calib not upstream of BD-160 | Edge BD-160 → BD-131; byte-identity test kept | 3 | BD-160 "Missing scored at baseline" | BD-160 forl-cards-jrlc |
| G08-I8 | INV-WAR-3 needs K1→K1 edge? | No edge; compile_fail doctests in forl-vv `vv-m1`; crate-graph check | 1 | §60.3 forl-warrant deps "types, registry, claim" | BD-158 forl-warfull-kyu5 |
| G08-I9 | G-WAR-01 M1 fallback | M1 arm Fail → M1 does not close (only Pass permitted); erratum §66.3 | 8 | §66.3 "M0 does not close" | BD-158 forl-warfull-kyu5 |
| G08-I10 | "Each cast beats naive" vs §36.5 | Read through §36.5: only certified-bound orderings required | 1 | §36.5 "BL-LP > BL-RAND is **not** one" | BD-166 forl-base-gh0h |
| G08-I11 | FOIL-1 on W1 manifest code | 715 `foil_out_of_lever_scope` (exit 3, forl-baselines; fix drop until BD-261) | 2 | BD-167 "FOIL-1 is refused by a W1 manifest" | BD-167 forl-foils-kkky |
| G08-I12 | Where `AttributionColumns` lives | Type in forl-arena (§60.3); `AttributionDecl` in gym-contract; E-local records; BD-183.1 assembles and byte-checks; same split for ControlMean/ControlVariateSpec | 1, 4 | §60.3 forl-arena owns `AttributionColumns` | BD-140 forl-gymc-j7ly; BD-183.1 forl-arena-1-8it7; BD-164.1 forl-iw06-1-d9m8; BD-164.2 forl-iw06-2-fnb6 |
| G08-I13 | BL-ORACLE has no path to truth | Evaluator-only `OracleProblem` (K, BD-140) built by BD-149.2 from truth; edge BD-166 → BD-149.2; no forl-truth import | 3, 4 | §60.3 forl-baselines deps; INV-OWN-03 | BD-140 forl-gymc-j7ly; BD-166 forl-base-gh0h |
| G08-I14 | G-MKT-01 ambiguity, τ over 3 casts, OC | Identical order (τ = 1), per-cast (1−2α) CI of MX1−MX0 inside ±Δ_MKT [U]; non-rejection never passes; OC [U] → 715 `oc_undeclared`; G-MKT-03 sign check | 5, 6, 8 | §66.4 "Kendall τ ≥ 0.8, value differences inside the CIs" | BD-173 forl-g-mkt01-5ypl; BD-174 forl-g-mkt03-ql7f |
| G08-I15 | FOIL-7 split | Confirm: BD-169 joins them | 1 | — | — |
| G08-I16 | G-GYM-02 needs BD-169 and BD-185 results | Run-time inputs (edges would be cycles): arm 4 `Pending` until BD-169's run; BD-169 writes the composite; arm 3 on the dev lane in BD-168 (717 bars reuse); BD-185 evidence only | 3 | §66.4 "every applicable foil passes G-GYM-03"; §36.5 arm 3 | BD-168 forl-g-gym02-wb1q; BD-169 forl-g-gym03-u82k; BD-185 forl-claim1-mxwg |
| G08-I17 | G-TANK-05 remedy list | All four tested incl. reprocess; erratum §66.9 | 8 | §20.6 "reprocess (slop to the crude unit)" | BD-341 forl-coa-igfe |
| G08-I18 | Gate owners missing from crate labels | Labels added: BD-173/BD-174 `crate:forl-market`; BD-171 `crate:forl-observe`, `crate:forl-truth`; BD-172 `crate:forl-balance` | 1 | §66 owner columns | BD-171 forl-g-gym06-l2lg; BD-172 forl-g-gym07-n83u; BD-173; BD-174 |
| G08-I19 | G-GYM-01 phasing; 3 casts | Two-host arm runs at M1 (§34.8 "M1; latency arm M2"; "From M2" binds the latency sentence); casts named in `StudyDecl` or 715; erratum §66.4 | 8 | §34.8 "M1; latency arm M2" | BD-170 forl-g-gym01-nvji |
| G08-I20 | G-GYM-07 enthalpy vs 103 | Mass/element exact; enthalpy against declared card band; 103 outside band → season invalid; tolerance declared or 715 | 1, 6 | §27.2 "The energy residual (103) is reported separately and is not C0" | BD-172 forl-g-gym07-n83u |
| G08-I21 | G-VV-RGX-03 false-promotion clause | Confirm: `Pending` here, evaluated by BD-215; not claimed at M1 | 8 | §64.5 G-VV-RGX-03 "gauged across independent replicated campaigns" | BD-171 forl-g-gym06-l2lg |
| G08-I22 | FE-03 18/20 vs 36/40 | Already fixed by the applied lead erratum (≥ 36/40); report only | 1 | LEAD_INTEGRATION_LOG FE-03 erratum | — |
| G08-I23 | FIRST-CONTRAST "§70.5 predicate" | §66.4 "First contrast" row is the predicate; erratum | 1 | §66.4 "First contrast | K | One feasible crude-substitution contrast …" | BD-185 forl-claim1-mxwg |
| G08-I24 | BD-175 class vs BD-185's StudyDecl | Confirm digest check in BD-186 (run-time input); members declared in BD-185's `StudyDecl` | 3 | §67.2 named-contrast variance test | BD-175 forl-bet03-ussr |
| G08-I25 | Rounding 126 vs 125.58 | Exact figures used; erratum §20.6 | 1 | §38.5/§66.9 125.58, 4.56, 9.11–22.78 | — |
| G08-I26 | 802 owner | §60.9 family owner forl-market; emitted by forl-arena; erratum to the 802 row | 1 | §40.4 "Replaying a published episode onto a board is refused with 802" | BD-183.1 forl-arena-1-8it7 |
| G08-I27 | Discovery at M1 | Not served at M1 (§40.8 ships dev lane + lane enum); `--lane discovery` → 715 `lane_not_served` | 2, 8 | §40.8 M1 "`forl-arena` dev lane; type-privacy seals; lane enum" | BD-183.1 forl-arena-1-8it7 |
| G08-I28 | ControlMean M2 vs KILL-GYM-PAIR fallback M1 | M1 fallback uses BD-164.2's E_innov known-mean estimator only; general estimators M2; erratum §38.8 | 1, 8 | §38.8 M2 "`ControlMean` estimators" | BD-164.2 forl-iw06-2-fnb6; BD-186 forl-killpair-am6c |
| G08-I29 | BD-191 → BD-183 purpose | Confirm: sealed-truth source for G-CVC-02 re-solves; plan edge kept | 3 | G-CVC-02 "independent true-parameter threshold re-solves" | — |
| G08-I30 | Unfrozen StudyDecl at confirm_commit | 705 `studydecl_not_frozen` (exit 3) | 2 | §40.3 "must first commit … else 705" | BD-184 forl-studydecl-wn4s |
| G08-I31 | FE-15 80% CI vs §45.2 90% one-sided | Same bound; no change | 1 | §45.2 α₂ = 0.10 | — |
| G08-I32 | Lab purchase price | Priced move: cash debit in primary utility and a `CostColumns` record; BET-10 reads tokens only; erratum §37.9 | 8 | §35.6 "priced moves at prices from the battery's KPI list" | BD-179 forl-lab-s1nz |
| G08-I33 | BD-132 composer crate | forl-arena `forecast_ledger` module (deps calib, store); edge BD-132 → BD-183.1; erratum §60.3 | 4 | §60.3 forl-arena deps "… baselines, calib, store, runtime, wire" | BD-132 forl-scorem0-siwa |
| G08-Q1a | OPEN-OWN-06 | Default LLM tool agents first; owner list | 7 | §69.2 | — |
| G08-Q1b | OPEN-OWN-08 | Default W1 Planning first; owner list | 7 | §69.2 | — |
| G08-Q1c | OPEN-OWN-12 | Default private board, public dev lane only; owner list | 7 | §69.2 | — |
| G08-Q1d | OPEN-OWN-05 | Default internal rows only; owner list | 7 | §69.2 | — |
| G08-Q1e | DR-X3-10 | Fail-closed default stands (no M1 power/board claim until σ_paired measured); closed by measurement, not the owner | 1 | §69.6 DR-X3-10 | — |
| G08-Q1f | DR-11 | Default stands: single contrast first, then G-Q001 with narrowed exit | 1 | §69.6 DR-11 | — |
| G08-Q2a | BD-179 → BD-354 | See G08-I2 | 3 | — | see G08-I2 |
| G08-Q2b | Warrant/gym-contract test placement | See G08-I8 | 1 | — | see G08-I8 |
| G08-Q3a | FOIL-1 code | See G08-I11 | 2 | — | see G08-I11 |
| G08-Q3b | 704 exit 3 | See G08-I6 | 1 | — | — |
| G08-Q3c | 802 owner | See G08-I26 | 1 | — | see G08-I26 |
| G08-Q4a | BD-185 lane | Fresh confirmation subblock after `confirm_commit`; dev seasons only for σ and BD-168 arm 3 (the plan does not route α policy to the owner) | 8 | §40.3 "Confirmation … claims and promotion" | BD-185 forl-claim1-mxwg |
| G08-Q4b | BD-186 fallback / G-Q001 re-registrations α | Same lineage-keyed α sequence; each a new submission at the next α_i; no reset | 8 | §40.3 "the ledger keys reuse on the candidate lineage and the seeds, not on the campaign label" | BD-186 forl-killpair-am6c; BD-187 forl-q001-q8kt |
| G08-Q4c | Discovery at M1 | See G08-I27 | 8 | — | see G08-I27 |
| G08-Q5a | FOIL-7 ε and planted excess | [U]; 715 `study_value_undeclared` | 6 | ε = $8M TOY | BD-164.2 forl-iw06-2-fnb6; BD-169 forl-g-gym03-u82k |
| G08-Q5b | IW-27 tail bound B | Declared per battery; 715 | 6 | §37.8 IW-27 | BD-165 forl-iw27-ruhh |
| G08-Q5c | IMP-1 tail level and margin | Declared per battery (0.02 TOY); 715 | 6 | §28.7 | BD-174 forl-g-mkt03-ql7f |
| G08-Q5d | BD-340 σ_diff tolerance, b band, placebo band | [U]; 715 | 6 | §66.9 G-GYM-12 | BD-340 forl-giveaway-70iw |
| G08-Q5e | CoA approver error model, latency law | [U]; 715 | 6 | §20.6 | BD-341 forl-coa-igfe |
| G08-Q5f | Foil margins m_f, δ_f | [U]; 715 | 6 | §36.6 | BD-169 forl-g-gym03-u82k |
| G08-Q5g | BD-175 members; 20× point vs interval | Members declared in BD-185's `StudyDecl`; NotFired only if the unfavourable-side interval bound clears 20 | 6, 8 | §67.2 "ratio < 20" | BD-175 forl-bet03-ussr; BD-186 forl-killpair-am6c |
| G08-Q5h | G-Q001 negative-control family | Named in `StudyDecl`; 715 | 6 | §66.4 "A negative control where the LP is known to lose" | BD-187 forl-q001-q8kt |
| G08-Q5i | G-GYM-01's three casts | Named in `StudyDecl`; 715 | 6 | §34.8 "3 seat casts" | BD-170 forl-g-gym01-nvji |
| G08-Q5j | Per-origin staleness budgets | Declared; 715 at battery load | 6 | BD-180 | BD-180 forl-passports-f4zd |
| G08-Q6a | G-GYM-12 OC | Arm (b) at declared power (Guidance 0.80/α .05 on dev defaults); overall [U] → 715 `oc_undeclared` | 5 | §66.9 G-GYM-12 "beats BL-LP at the declared power" | BD-340 forl-giveaway-70iw |
| G08-Q6b | KILL-GYM-PAIR OC | [U] → 715 `oc_undeclared` (§67.1 requires one) | 5 | §67.1 | BD-186 forl-killpair-am6c |
| G08-Q6c | FIRST-CONTRAST OC | [U] → 715 `oc_undeclared` | 5 | §66.4 First contrast | BD-185 forl-claim1-mxwg |
| G08-Q6d | G-Q001 OC | Computed (scipy): z-formula N gives exact t power 0.789 at σ/Δ = 1 (i = 1, N = 17) and 0.878 at σ/Δ = 2, below .90 (and below §66.1's .80 at σ/Δ = 1); P(pass\|0) = 0.0025. Binding: N chosen for noncentral-t power ≥ .90 (21/71/422); erratum §64.10 | 5 | §64.10 "N = ⌈((z₁₋α/₂ + z₁₋β)·σ_paired/Δ)²⌉" | BD-187 forl-q001-q8kt |
| G08-Q6e | G-MKT-01 OC | See G08-I14 | 5 | — | see G08-I14 |
| G08-Q7 | INV-WAR-13/17/19/20 and `ObligationQueue` unowned | Assigned to BD-158 (forl-warrant owns the §44.11 K types; queue = forl-store collection, edge BD-158 → BD-034); scope, design, AC, tests added; BD-161 note updated | 4 | §44.11 "forl-warrant (K) types"; §60.9 "`probe_effect_to_live_sink` and `obligation_queue_overflow` ship at M1 (`forl-warrant` …)" | BD-158 forl-warfull-kyu5; BD-161 forl-stord-6pzu |
| G08-Q8a | BD-161: registry critical trigger avoids 711? | No: author must declare one | 8 | §35.5 "whatever the author writes" | BD-161 forl-stord-6pzu |
| G08-Q8b | BD-319: reply at deadline | Late (half-open windows) | 8 | §25.4 "Validity windows are half-open, [start, end)" | BD-319 forl-gymhandoff-ky3b |
| G08-Q8c | BD-341.1: transition to Withdrawn | Explicit recorded withdrawal act from Released/Held; terminal; lift → 403; erratum §20.6 | 8 | §20.6 `CoaState {…, Withdrawn}` | BD-341.1 forl-coa-1-3ho0 |
| G08-Q8d | BD-168: budgeted clairvoyant BL-ORACLE | Ordering arm unmet without a certified bound; battery does not publish | 8 | §66.4 G-GYM-02 | BD-168 forl-g-gym02-wb1q |
| G08-Q9a | BD-151 903 citation | Correct: 903 is §60.9's generic `work_budget_exhausted` (exit 4), also used by §16.2, §25.3, §26.12 and §24.9; wording sharpened | 1 | §26.12 "Runtime work-budget exhaustion stays 903 (exit 4)" | BD-151 forl-g-sp05-5pje |
| G08-Q9b | Child title format mix | Cosmetic; check_br does not test it; no rename (would touch other slices); lead may normalise | — | — | — |

## Fork logs (F1, F2, F3, F5)

| Item | Question | Ruling | P | Plan quote | Beads changed |
|---|---|---|---|---|---|
| F1-I1 | 701–714 | See G08-I1 | 1 | — | see G08-I1 |
| F1-I2 | Lab edge | See G08-I2 | 3 | — | see G08-I2 |
| F1-I3 | HSE crate | See G08-I3 | 1 | — | see G08-I3 |
| F1-I4 | G-HSE-03 key | See G08-I4 | 1 | — | see G08-I4 |
| F1-I5 | PositionMandateRef scope | See G08-I5 | 8 | — | see G08-I5 |
| F1-I6 | PositionMandate crate at M1 | forl-gym-contract (BD-140, K); BD-243 consumes; erratum §60.3, §37.8 | 4 | §37.8; §31.5 home | BD-140 forl-gymc-j7ly; BD-243 |
| F1-I7 | 704 exit | See G08-I6 | 1 | — | — |
| F1-I8 | forl-calib upstream | See G08-I7 | 3 | — | see G08-I7 |
| F1-I9 | K1→K1 edge | See G08-I8 | 1 | — | see G08-I8 |
| F1-I10 | DC-SIS gym move code | 401 subcase `gym_sis_move` (Safety, exit 7; forl-warrant check, forl-gym precheck; `Fix::None`; bypass review is a DC-MOC A1 draft) | 2 | §60.9 401 `isa_l0_l2_or_sis_write` | BD-158 forl-warfull-kyu5; BD-159 forl-gym-4rne |
| F1-Q1 | Unowned INV-WAR | See G08-Q7 | 4 | — | see G08-Q7 |
| F1-Q2 | OPEN-OWN-06 | See G08-Q1a | 7 | — | — |
| F1-Q3 | 711 trigger | See G08-Q8a | 8 | — | see G08-Q8a |
| F1-Q4 | Deadline reply | See G08-Q8b | 8 | — | see G08-Q8b |
| F1-Q5 | Child titles | See G08-Q9b | — | — | — |
| F2-I1 | Beats naive | See G08-I10 | 1 | — | see G08-I10 |
| F2-I2 | FOIL-1 code | See G08-I11 | 2 | — | see G08-I11 |
| F2-I3 | AttributionColumns | See G08-I12 | 1, 4 | — | see G08-I12 |
| F2-I4 | BL-ORACLE truth path | See G08-I13 | 3, 4 | — | see G08-I13 |
| F2-I5 | G-MKT-01 | See G08-I14 | 5, 8 | — | see G08-I14 |
| F2-I6 | G-MKT-03 slack value | Sign check suffices | 8 | §28.7 signed slack | BD-174 forl-g-mkt03-ql7f |
| F2-I7 | FOIL-7 split | See G08-I15 | 1 | — | — |
| F2-I8 | "(P-08)" in BD-163 | Meta-synthesis §8 P-08 (marks one dimension at a time) = App. D.3 item 4; erratum | 1 | meta §8 "P-08 Marks one dimension at a time" | BD-163 forl-marks-o3bu |
| F2-Q1 | Rule items 1, 3, 4, 5; code for 2 | See F2-I1..I5 | — | — | — |
| F2-Q2 | FOIL-7 ε | See G08-Q5a | 6 | — | see G08-Q5a |
| F2-Q3 | IW-27 B | See G08-Q5b | 6 | — | see G08-Q5b |
| F2-Q4 | IMP-1 tail and margin | See G08-Q5c | 6 | — | see G08-Q5c |
| F2-Q5 | G-MKT-01 harness crate | forl-vv `vv-m1` (T); gate owner stays forl-market | 1 | §60.3 layering (forl-baselines casts) | BD-173 forl-g-mkt01-5ypl |
| F3-I1 | G-GYM-02 / G-GYM-03 order | See G08-I16 | 3 | — | see G08-I16 |
| F3-I2 | G-TANK-05 reprocess | See G08-I17 | 8 | — | see G08-I17 |
| F3-I3 | BD-341 crate label | Confirm `crate:forl-tankage` | 1 | §66.9 owners | — |
| F3-I4 | G-GYM-01 phasing | See G08-I19 | 8 | — | see G08-I19 |
| F3-I5 | G-GYM-07 enthalpy | See G08-I20 | 1, 6 | — | see G08-I20 |
| F3-I6 | G-VV-RGX-03 clause | See G08-I21 | 8 | — | see G08-I21 |
| F3-I7 | G-GYM-01 casts | See G08-Q5i | 6 | — | see G08-Q5i |
| F3-Q1 | Budgeted clairvoyant | See G08-Q8d | 8 | — | see G08-Q8d |
| F3-Q2 | BD-175 members; 20× | See G08-Q5g | 6, 8 | — | see G08-Q5g |
| F3-Q3 | Withdrawn | See G08-Q8c | 8 | — | see G08-Q8c |
| F3-Q4 | TARGETs (CoA model, m_f, δ_f, ε, perturbation sizes) | See G08-Q5e, Q5f, Q5a; perturbation sizes declared in `StudyDecl` (715) | 6 | — | see rows |
| F3-Q5 | BD-151 903 | See G08-Q9a | 1 | — | see G08-Q9a |
| F5-I1 | FIRST-CONTRAST predicate | See G08-I23 | 1 | — | see G08-I23 |
| F5-I2 | BD-185 as G-GYM-02 positive contrast | See G08-I16 | 3 | — | see G08-I16 |
| F5-I3 | BD-175 class | See G08-I24 | 3 | — | see G08-I24 |
| F5-I4 | Rounding | See G08-I25 | 1 | — | — |
| F5-Q1 | BD-185 lane and α | See G08-Q4a | 8 | — | see G08-Q4a |
| F5-Q2 | BD-186 fallback α | See G08-Q4b | 8 | — | see G08-Q4b |
| F5-Q3 | OCs (G-GYM-12, KILL-GYM-PAIR, FIRST-CONTRAST, G-Q001) | See G08-Q6a..Q6d | 5 | — | see rows |
| F5-Q4 | BD-340 values | See G08-Q5d | 6 | — | see G08-Q5d |
| F5-Q5 | G-Q001 negative control | See G08-Q5h | 6 | — | see G08-Q5h |

## Blocking edges added (consumer → producer)

BD-179 → BD-354; BD-144 → BD-354; BD-300 → BD-118; BD-300 → BD-120; BD-300.2 → BD-118; BD-300.3 → BD-120;
BD-116 → BD-060; BD-330 → BD-124; BD-330.2 → BD-124; BD-304 → BD-159; BD-160 → BD-131; BD-166 → BD-149.2;
BD-158 → BD-034; BD-132 → BD-183.1. Rejected (no cycle risk, not needed): BD-360 → BD-109, BD-121 → BD-139.
Rejected as cycles: BD-168 → BD-169, BD-168 → BD-185 (handled as run-time inputs). `br dep cycles --json` is empty.
