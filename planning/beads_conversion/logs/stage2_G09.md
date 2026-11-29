# Stage 2 log · G09 (WP-M1-06 Contango, Netback and Gazette; WP-M1-09 Tieout; WP-M1-11 Fenceline products; WP-M1-14 M1 exit)

Elaborator G09.
- **Tools.** Every bead change was made with the `br` CLI (`RUST_LOG=error`, `--lock-timeout 60000`) from the
  project root. Requirements were looked up with `plan_tool.py` (`card`, `sec`, `gate`, `kill`, `grep`).
- **Where things are.** Descriptions are in `planning/beads_conversion/desc_r1/`. Acceptance fields were set with
  `extract_ac.py`; for the four WP epics they come from the `## Success Criteria` body.
- **Prohibitions observed.** No file was deleted, no git was used, no plan file was edited, `.beads/` was never
  touched directly, and no bare `bv` was run. People appear by role only.
- **Resumption.** The work was resumed after a usage-limit reset and again after a context compaction. Before each
  resumption, every bead was checked for a desc_r1 draft and for whether `br show` already carried it.
- **No forks.** All work was done by G09 itself.
- **Checks.** `br dep cycles --json` was run after each structural change and always reported 0 cycles. The final
  `check_br.py` run over all 36 ids reports 0 errors. Its warnings are all "extra blocking edge" warnings, which are
  expected for split parents and children.

## Beads (plan order)

| BD id | br id | non-empty lines | children created | structural changes |
|---|---|---|---|---|
| BD-133 | forl-market-3ol2 | 161 | 2 (BD-133.1, BD-133.2) | split: MX1 factor kernel vs MX0 replay + `FactorSpec`/`IncidenceBasis`/rights. BD-133 stays a `task` (integration step), blocks on both children |
| BD-133.1 | forl-market-1-tyy7 | 196 | — | new child: MX1 kernel (Schwartz–Smith anchor, log-ratio ECM, joint regime law, jumps, spreads, probability contract). parent-child to WP-M1-06; blocks on BD-046, BD-043, BD-033 |
| BD-133.2 | forl-market-2-pq71 | 162 | — | new child: MX0 replay, `FactorSpec` registry (803), `IncidenceBasis`, `RightsLabel`. Blocks on BD-133.1 plus the parent's upstreams |
| BD-134 | forl-imp1-0w1o | 175 | 0 | none |
| BD-135 | forl-calmkt-2n70 | 213 | 0 | none |
| BD-136 | forl-bet07-6ad3 | 132 | 0 | none |
| BD-137 | forl-g-mkt02-tqgk | 157 | 0 | none |
| BD-139 | forl-rulebook-onfd | 200 | 3 (BD-139.1, BD-139.2, BD-139.3) | split: edition model vs RFS arithmetic vs sanctions. BD-139 stays a `task` (integration step; keeps gate:G-REG-05, gate:G-REG-06), blocks on all three |
| BD-139.1 | forl-rulebook-1-b5al | 131 | — | new child: `RuleEdition`, `edition_at`/`obligations_at`, 812, 510 `rule_edition`, jurisdiction packs. Blocks on BD-046, BD-043 |
| BD-139.2 | forl-rulebook-2-w8j3 | 135 | — | new child: nested RVO cost LP, D7 single assignment, hard limits (704), 106 domain (G-REG-05 arms). Blocks on BD-139.1 plus upstreams |
| BD-139.3 | forl-rulebook-3-zlzy | 122 | — | new child: sanctions editions, `ScreenResult`, program aggregation, INV-REG-04, 813 (G-REG-06 arms). Blocks on BD-139.1 plus upstreams, not on BD-139.2, so it runs in parallel with BD-139.2 (both need only the edition model) |
| BD-138 | forl-contract-ewhh | 251 | 0 | none |
| BD-176 | forl-recon-n4th | 177 | 3 (BD-176.1, BD-176.2, BD-176.3) | split: lift vs RCN1 engine vs accounting and attribution types. BD-176 stays a `task` (integration step), blocks on all three |
| BD-176.1 | forl-recon-1-p76h | 152 | — | new child: lift from `fmine-recon@a99a6eccb5` with provenance, GB-24/GB-25 golden vectors. Blocks on BD-056, BD-054, BD-046 |
| BD-176.2 | forl-recon-2-ztw5 | 163 | — | new child: RCN1 engine (WLS, bilinear S/H₂, covariance from incidence, gross-error tests, MDB, 205). Blocks on BD-176.1 plus upstreams |
| BD-176.3 | forl-recon-3-wmwj | 139 | — | new child: yield and loss accounting, `ReconciliationCertificate`, gap-attribution types and pure combiner. Blocks on BD-176.2 plus upstreams |
| BD-177 | forl-g-recon-v21i | 177 | 0 | none |
| BD-178 | forl-iw07-gzvj | 149 | 0 | none |
| BD-181 | forl-blame-rjpj | 149 | 0 | none |
| BD-307 | forl-regtie-vlo4 | 169 | 0 | none |
| BD-182 | forl-h000-ujwh | 125 | 0 | none |
| BD-188 | forl-arch-4hia | 190 | 3 (BD-188.1, BD-188.2, BD-188.3) | split: schema and classification vs slate prior and run estimate vs the three M1 archetypes. BD-188 stays a `task` (integration step), blocks on all three |
| BD-188.1 | forl-arch-1-o8o3 | 164 | — | new child: schema, capability-first classification with preregistered θ_lube/θ_asphalt, unit reconciliation, presence and lifecycle, seal and label. Blocks on all 9 BD-188 upstreams (BD-120, BD-105, BD-128, BD-046, BD-073, BD-134, BD-122, BD-312, BD-300) |
| BD-188.2 | forl-arch-2-fi17 | 177 | — | new child: `StockFlowObservationModel` (FX-EDR-05), constrained run estimate, priors, parameter box, robustness sweep, IMP-1 hook. Blocks on BD-188.1 plus the 9 upstreams |
| BD-188.3 | forl-arch-3-x5gm | 136 | — | new child: PADD 3 coker, PADD 2 mid-sour, PADD 5 cracking; IMP-1 swap; configuration-aware G-SP-04; BD-300 FCC measurement repeat; held-out realism. Blocks on BD-188.2 plus the 9 upstreams |
| BD-189 | forl-pubarch-17bg | 124 | 0 | none |
| BD-190 | forl-spectag-2vf3 | 111 | 0 | none |
| BD-191 | forl-cvc-wtys | 161 | 2 (BD-191.1, BD-191.2) | split: card engine (forl-plan/forl-archetype) vs the G-CVC-02 harness (forl-arena). BD-191 stays a `task` (integration step; keeps gate:G-CVC-02 and emits the receipt), blocks on both children |
| BD-191.1 | forl-cvc-1-fda2 | 167 | — | new child: CVC engine (incremental runs at (29.1) netbacks and window editions, certified bounds, labelled terms, rank/resolve, screens). Blocks on all 7 BD-191 upstreams (BD-188, BD-183, BD-180, BD-139, BD-133, BD-105, BD-138). Labels log:e2e, log:refusal |
| BD-191.2 | forl-cvc-2-ino2 | 117 | — | new child: G-CVC-02 harness (sealed worlds, P*_truth re-solves, ≥ 200 parcels, four planted defects, closure, §15.8). Blocks on BD-191.1 plus the 7 upstreams. Labels log:e2e, log:gate |
| BD-192 | forl-revslate-v8ao | 199 | 0 | none |
| BD-313 | forl-hcwinputs-6ks8 | 150 | 0 | none |
| BD-193 | forl-hcw1-1eus | 215 | 0 | none |
| BD-194 | forl-anchor-phg7 | 149 | 0 | none |
| BD-195 | forl-dr10-wd1n | 111 | 0 | none |
| BD-213 | forl-m1exit-zwav | 475 | 0 | none. It reproduces verbatim the §70.5 table and its M1 ordering paragraph, the full §70.17 "M1 exit, BD-213" inventory, the M1 gate-to-producer rows, the M1 kill-to-decider rows and the KILL-SP-TRACT §67.2 row |
| WP-M1-06 | forl-wp-m1-06-6av | 125 | — | epic description and acceptance replaced |
| WP-M1-09 | forl-wp-m1-09-8rc | 117 | — | epic description and acceptance replaced |
| WP-M1-11 | forl-wp-m1-11-yul | 131 | — | epic description and acceptance replaced |
| WP-M1-14 | forl-wp-m1-14-zz7 | 103 | — | epic description and acceptance replaced |

**Totals.** 23 plan beads and 13 children (BD-133.1–.2, BD-139.1–.3, BD-176.1–.3, BD-188.1–.3, BD-191.1–.2) were
created as `task`s. Each child is `parent-child` to its WP epic, and its plan bead blocks on it. Gate and kill labels
stay on the plan beads. No plan dependency was removed or redirected. No `.t1` test bead was needed: every WP has a
bead that runs its gates end to end (BD-137, BD-136, BD-139; BD-177, BD-307; BD-191.2, BD-192, BD-193, BD-194; BD-213).

## Plan inconsistencies (reported, not fixed)

1. **G-M1-HINDCAST-W1 kill threshold.**
   - The plan says:
     - §66.4 Fail column: "≥ 2/7 miss → KILL-M1-ARCH".
     - §52.3: "**KILL-M1-ARCH**: ≥ 3 of the 7 scored shocks miss … At ≥ 2 misses the false kill rate at p_good would be
       0.150 (lead ruling, EDR F-05 follow-up). Exactly 2 misses fails G-M1-HINDCAST-W1 … but the archetypes are not
       demoted."
     - §67.2, §24.8, §24.11, §51.7 and §70.5 all say ≥ 3/7.
   - Handling: BD-193, BD-213 and WP-M1-11 follow §67.2 and §52.3. The §66.4 Fail column is read as "the gate fails at
     ≥ 2 misses". The conflict is stated inline in BD-193.
2. **KILL-CVC trigger.**
   - The plan says:
     - §67.2 and BET-09: "G-M1-REVEALED-SLATE Spearman lift ≤ 0".
     - §52.2 step 4: "Fail (the BET-9 falsifier): the CI upper bound is ≤ 0 … Inconclusive: any other result".
   - Handling: BD-192 applies §52.2, which §66.4 calls authoritative, and records the point estimate beside the CI.
3. **G-MKT-02 unit-root arm.** The per-path 1% unit-root test conflicts with DR-X6-10. BD-137 applies it to the
   ensemble and flags it.
4. **G-REG-06 placement.** G-REG-06 is owned by BD-139 (`forl-rulebook`), but §29.5 puts transaction eligibility in
   `forl-contract` (BD-138, a downstream bead). Handling: BD-139.3 evaluates the eligibility arms over fixture edge
   tuples, and BD-138 re-runs them on `TransactionEligibility`.
5. **IMP-1 hook ordering.** The IMP-1 hook is §51.4 step 9 of the compiler, but BD-134 precedes BD-188. Handling:
   BD-134 computes IMP-1 from capacity inputs, and BD-188.2 re-emits the hook outputs for audit.
6. **Factor registry filename.** The plan names no file for the `FactorSpec` registry. BD-133.2 specifies the
   registry by type and refusal (803) and invents no filename.
7. **Missing operating characteristics (§66.1 requires them).**

   | Gate | Missing values | Where they are declared |
   |---|---|---|
   | BET-07 | OC [U] | — |
   | G-M1-RECON | OC [U]; "power ≥ .85" is not tied to a gross-error size | the `StudyDecl` |
   | G-CVC-02 | p_good and p_bad [U]; only the binomial SE 2.12 pp is given | the `StudyDecl` |
   | G-M1-ANCHOR-LIFT | OC [U] | the `StudyDecl`, from BD-168's σ_paired |
   | G-SG-06 and BET-13 | numeric fraction and power values [U] | — |

8. **BD-307 ownership.** BD-307 is labelled `forl-recon`, but G-SG-06's owner is `forl-surface` and G-REG-02's owner
   is `forl-rulebook`. Handling: the bead keeps its `crate:forl-recon` label, and its gate table names each gate's owner crate (forl-rulebook,
   forl-recon, forl-surface).
9. **BD-191 owner crates.** §72.7 lists `forl-archetype` and `forl-public` for WP-M1-11. G-CVC-02's owners are
   forl-plan, forl-assay and forl-arena, and the card is computed by Slate solves. Handling: the test packages are
   forl-plan (BD-191.1), forl-arena (BD-191.2) and forl-archetype (BD-191).
10. **Missing refusal codes.**
    - Archetype liveness ("class label before digest"; "threshold change after fit", BD-188.1): no code [U].
    - The HCW1 input/scored split violation (BD-313): no code [U].
11. **KILL-M1-ARCH fallback gates.** §67.1 says "A fallback is a design, so it carries its own gates". No gate id is
    named for the `SyntheticOnly` demotion or the L1 refit [U]. Handling: BD-193 verifies the demotion through lane
    eligibility, and the exit accepts Fired only once that check has passed.
12. **DR-10 inputs undefined.** "Qualified archetype" is not defined, and "the planned M2′ count" is "a few" plus
    three specialty archetypes, with no number. Handling: BD-195 states the basis and count it used, as Guidance.
13. **Unverified values.**
    - The EIA-814 crude product-code field [U].
    - The HC-24 crude volume (~200 kb/d) [U].
    - The θ values [U].
    - EIA-820 lube and asphalt labels [U].

## Open questions for the lead

1. Confirm the ≥ 3/7 KILL-M1-ARCH threshold, and correct the §66.4 Fail cell (item 1).
2. Confirm that KILL-CVC fires on the CI upper bound ≤ 0 (§52.2), not on a point lift ≤ 0 (item 2).
3. Supply the OCs for G-CVC-02, G-M1-ANCHOR-LIFT, G-M1-RECON (with the gross-error size behind "power ≥ .85"), BET-07,
   G-SG-06 and BET-13 (item 7).
4. Name a fallback gate for KILL-M1-ARCH's `SyntheticOnly` demotion and L1 refit (item 11).
5. Assign refusal codes for archetype liveness and the hindcast split violation (item 10).
6. Rule on the DR-10 qualified-archetype definition and the M2′ count (item 12).
7. Confirm the G-REG-06 evaluator placement across BD-139.3 and BD-138 (item 4), and BD-307's label (item 8).
