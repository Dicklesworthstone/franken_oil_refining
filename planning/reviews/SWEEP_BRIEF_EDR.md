# EDR close sweep brief: part files 01–11

The external-deep-review round (EDR) has finished integrating into `planning/plan_parts/01–11`. Your job is the
close sweep on those files only:

- apply every **cross-part follow-up** aimed at them;
- apply the **lead rulings made during integration**;
- remove **surviving contradictions** of the new governing definitions.

## Rules

- First read the first 100 lines of `/Users/jemanuel/projects/AGENTS.md`.
- **Never delete any file.** No git. Edit **only** `planning/plan_parts/01_part0_partI.md` … `11_partVIII.md`.
- EDR-F is still editing 12, 13, 15 and `gen_partXI/`. Never touch those files, `PLAN_SPINE.md` or the checker scripts.
- Keep every heading and label (FACT/DESIGN/HYPOTHESIS/TARGET/OPEN/TOY/[U]). Cite the review as `EDR <id>`, never
  bare `DR-`. Recompute any number you change with python3.
- The governing definitions are `PLAN_SPINE.md` FE-34..FE-41 and ADR-029, and `reviews/INTEGRATOR_BRIEF_DR.md`
  EDR-1..EDR-15. Read those first.

## 1. Cross-part follow-ups to apply

Read the "Cross-part follow-ups" sections of `reviews/EDR_A_DISPOSITION.md`, `EDR_B_…`, `EDR_C_…`, `EDR_D_…` and
`EDR_E_…`.

- **Which ones:** apply every follow-up whose target file is in 01–11.
- **Already applied:** some were applied by the target group itself (EDR-B applied EDR-A F12, EDR-D F19–F21 and
  EDR-E B2–B4; EDR-E reports F22, B1–B4 and C1 as applied). For each follow-up, check the target text first. If it
  is already there, record "already applied".
- **A changed anchor:** apply the follow-up's intent at the nearest correct place and record what you did.
- **Ruling overrides:** where a follow-up conflicts with a ruling in §2, the ruling wins. Adjust the follow-up text
  and record the change.

## 2. Lead rulings made during integration (apply in 01–11)

1. **G-SG-01 gym arm.**
   - The gate is now **≥ 36 of 40** gym tasks, replacing ≥ 18 of 20. It has the same design as the surface arm:
     p_good 0.95, p_bad 0.80.
   - P(pass) is 0.952 at 0.95, 0.629 at 0.90 and 0.076 at 0.80. The old 18/20 design passed an 80% agent 0.206 of
     the time.
   - Fix every mirror in 08, including §34's competence text, the M1 row, §38.9's OC table and the curriculum
     table, plus any in 01 or 09.
2. **Default calibration-qualification margin.**
   - The default is ±8 points around nominal-80 coverage ([0.72, 0.88], as in ADR-028), tested by a 90%
     Clopper–Pearson TOST.
   - At n = 300 per stratum, P(pass) is 0.917 for a calibrated forecaster and 0.039 at the 0.72 edge, so ≈ 300
     stays the planning size.
   - A decision class may declare a tighter margin. At ±5 points it needs 750 per stratum (P = 0.914); 300 give
     0.385.
   - Edit §45.10 in 09 and EDR-E's follow-ups A1 and A2 into 02 (§2 table, §10.6) to match. Say that n ≈ 300 is
     the probability of accepting a calibrated forecaster, not positive evidence by itself.
3. **Promotion step 2** is a one-sided 90% upper bound (α₂ = 0.10). The six steps form an intersection–union test,
   and no stronger joint assurance level is claimed. Resolve any "pending the lead" text in 09.
4. **Attempt budget.** K_max = 3 is the default and the owner can adjust it through the `AttemptLedger`. Block sizes
   are 80 (SEV1) and 408 (SEV2) at K_max = 3; 59 and 299 hold only for a single attempt.
5. **Unknown-terms P0 rows.** ST-01, ST-02, ST-11, ST-25 and ASY-12 get a **WK0 "P0 rights determination
   (OPEN-DATA-02)"** bead. It records a `UseGrant`, or a statutory basis such as US federal public domain under
   17 U.S.C. §105. WK0 archival (Fetch and Retain) is unaffected. M0 consumers of an undetermined row use its
   declared fallback. State this in §49 (10).
6. **θ_lube / θ_asphalt** are preregistered by digest in the archetype-compiler bead, from the public capacity
   distribution, before any fit. Until then the `CapabilityVector` is reported raw with no class label (§51).
7. **Type and crate names.**
   - The method id type is **`TestMethodId`**. `MethodObservable` keeps its name. Both live in `forl-claim` (K0),
     are produced by `forl-lab` and are consumed as data. `forl-contract` never imports `forl-lab`.
   - `InfoKey` and `InfoFiltrationId` live in `forl-claim` (K0).
   - The compute entitlement type is `ComputeEntitlement`.
   - `SamplingLawReceipt`'s home is §38.6, and §25.6 cites it.
   - `SimDurationNs` is an axis-neutral length (alias `DurationNs`).
   - New-crate codenames: `forl-lab` Gantry, `forl-compile` Sightglass, `forl-voi` Retain, `forl-synth` Revamp.
   - Make 01–11 consistent with all of these.
8. **Refusal subcase.** A plan with no executable projection refuses with **933's subcase
   `execution_projection_missing`**.
9. **A11.** Its owners are `forl-contract` and `forl-lab`. `forl-world` consumes it (the sealed-world customer
   response).
10. **The CD-11 executable-arbitrage-cycle check** runs in the M2 market kernel over the battery's declared storage
    and transport capacities. It does not wait for A04's rights graph (M3), which later generalizes it.
11. **Battery utility by scope.** Narrow-operations batteries such as W1 Planning declare a pre-tax `OperatingCash`
    subset. Company and capital batteries use `OwnerValue`. Every season kind, Company included, declares its
    latency model.
12. **ORC-18** is `SourceVerified` through M1 and `Executable` only at the M2 arm (T-8).
13. **G-XT-nn belongs to track Ann.**
14. **FX-EDR-04** is the **alternating** construction: odd trials take latent state Z₁ and even trials take Z₂, with
    Z₁ and Z₂ i.i.d. Bernoulli(0.02). Consecutive trials have correlation 0, and P(all 299 clean) = 0.9604. Fix any
    01–11 text that describes it as halves.

## 3. Surviving-contradiction sweep (01–11 only)

Grep 01–11 for each of the old propositions below.

- **Exposure and scoring:**
  - "world defect" used for any predictable price process;
  - "outside skill", "is not skill" or "variance pool" used to delete value from the score;
  - `mean_pool_delta` as the ranked score.
- **Qualification:**
  - "clean streak" or "restart rule" used as qualification;
  - an `n_eff`/ESS inside a zero-failure formula.
- **Public data:**
  - "imports ≤ runs" or imports treated as charge;
  - "period end plus maximum publication lag" used as a historical vintage;
  - `TierCInternalCalibrationOnly` used as a permission to fit.
- **Material:**
  - "defined species … conserved";
  - f64 quotas in apportionment.
- **Commercial:**
  - a +10 pricing differential;
  - a probability greater than 1 from a rate;
  - a 3-2-1 crack quoted per bundle rather than per bbl.
- **Causal:**
  - "forced" losses with no `AvoidabilityWitness`;
  - Good–Turing over the CSB corpus used as a probability.

For each hit, either fix it under FE-34..FE-41 or record why it is correct in context: a historical note, a quote
of the old rule marked superseded, or a fixture's wrong answer.

## 4. Checks and output

1. `cd planning/plan_parts && python3 assemble.py --check-only`. It must report 72 sections and appendices A–L.
2. Run the coverage checker:

   ```
   python3 <session-scratchpad>/check_edr_coverage.py . ../reviews
   ```

   Report the missing count. Some IDs are homed in 12–15, which EDR-F is still writing.
3. Write `planning/reviews/EDR_SWEEP_01_11.md` with four parts:
   - one row per follow-up: source, target, status (applied / already applied / adapted with the reason);
   - one row per ruling applied, with the sections changed;
   - one row per contradiction hit, with its resolution;
   - the check outputs.
4. Print exactly `PASS SWEEP DONE reviews/EDR_SWEEP_01_11.md`.
