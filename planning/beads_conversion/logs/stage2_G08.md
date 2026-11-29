# Stage 2 log · G08 (WP-M1-08, WP-M1-10, WP-M1-05)

Elaborator G08. Every bead change was made with the `br` CLI (`RUST_LOG=error`, `--lock-timeout 60000`) from the
project root. Descriptions are in `planning/beads_conversion/desc_r1/`; acceptance fields were set with
`extract_ac.py`. No file was deleted, no git was used, no plan file was edited, `.beads/` was never touched directly,
and people appear by role only. Work was split across forks of this elaborator: F1 (season core: BD-158, BD-159 and
its split, BD-373, BD-160, BD-161, BD-319, BD-162), F2 (marks, scoring, casts, market gates: BD-163, BD-164 and its
split, BD-165, BD-166, BD-167, BD-173, BD-174), F3 (gym gates and BET-03: BD-168, BD-341 and its split, BD-169,
BD-170, BD-171, BD-172, BD-175), F4 (lab, passports, calibration: BD-179, BD-180, BD-131, BD-132; it stopped on a
rate limit after applying those four), F5 (BD-340, BD-185, BD-186, BD-187). G08 itself wrote the three WP epics,
BD-183 with its split and BD-184, and checked `br show` before every write so no applied draft was redone. The forks'
own reports are saved as `logs/stage2_G08_F1.md`, `_F2.md`, `_F3.md` and `_F5.md`.

## Beads (plan order)

| BD id | br id | non-empty lines | children created | structural changes |
|---|---|---|---|---|
| WP-M1-08 | forl-wp-m1-08-zd2 | WP epic | — | none (epic description; child br ids listed) |
| BD-158 | forl-warfull-kyu5 | 237 | 0 | none |
| BD-159 | forl-gym-4rne | 198 | 2 (BD-159.1, BD-159.2) | split: stays a `task` and becomes the integration step; added blocking edges BD-159 → BD-159.1, BD-159.2; no plan dependency removed or redirected; `br dep cycles` = 0 |
| BD-159.1 | forl-gym-1-48w8 | 185 | — | new child: season runner core, period closes, (37.1) with C_init, INV-GYM-06; parent-child of WP-M1-08; blocks on BD-140, BD-148, BD-158, BD-149 |
| BD-159.2 | forl-gym-2-j6wc | 204 | — | new child: seats, wakes, move batches, canonical Class-9 order, CRN pairing; same edges plus BD-159.1 |
| BD-373 | forl-hsepolicy-p3f2 | 184 | 0 | none |
| BD-160 | forl-cards-jrlc | 163 | 0 | none |
| BD-161 | forl-stord-6pzu | 170 | 0 | none |
| BD-319 | forl-gymhandoff-ky3b | 177 | 0 | none |
| BD-162 | forl-reqs-l5wv | 190 | 0 | none |
| BD-163 | forl-marks-o3bu | 246 | 0 | none |
| BD-164 | forl-iw06-2tyi | 119 | 2 (BD-164.1, BD-164.2) | split: stays a `task`, integration step holding the plan acceptance; added blocking edges BD-164 → BD-164.1, BD-164.2; `br dep cycles` = 0 |
| BD-164.1 | forl-iw06-1-d9m8 | 166 | — | new child: attribution columns and the exposure ledger; parent-child of WP-M1-08; blocks on BD-163, BD-159 |
| BD-164.2 | forl-iw06-2-fnb6 | 185 | — | new child: matched uninformed benchmark and FOIL-7's ε rule; same edges plus BD-164.1 |
| BD-165 | forl-iw27-ruhh | 172 | 0 | none |
| BD-166 | forl-base-gh0h | 169 | 0 | none |
| BD-167 | forl-foils-kkky | 157 | 0 | none |
| BD-168 | forl-g-gym02-wb1q | 233 | 0 | none |
| BD-341 | forl-coa-igfe | 157 | 2 (BD-341.1, BD-341.2) | split: stays a `task`, the integration and gate step keeping the full acceptance and `gate:G-TANK-05`; added blocking edges BD-341 → BD-341.1, BD-341.2; label `crate:forl-tankage` added (§66.9 owner); `br dep cycles` = 0 |
| BD-341.1 | forl-coa-1-3ho0 | 121 | — | new child: CoA state machine, lifting check, 403 subcases, `OffSpecCase` remedies (forl-tankage); blocks on BD-303, BD-144, BD-160, BD-159 |
| BD-341.2 | forl-coa-2-gsc0 | 119 | — | new child: `HA-COA-RELEASE` environment-run principal, 309, lever disablement (forl-gym); same edges plus BD-341.1 |
| BD-169 | forl-g-gym03-u82k | 193 | 0 | none |
| BD-170 | forl-g-gym01-nvji | 143 | 0 | none |
| BD-171 | forl-g-gym06-l2lg | 138 | 0 | none |
| BD-172 | forl-g-gym07-n83u | 131 | 0 | none |
| BD-173 | forl-g-mkt01-5ypl | 158 | 0 | none |
| BD-174 | forl-g-mkt03-ql7f | 202 | 0 | none |
| BD-175 | forl-bet03-ussr | 142 | 0 | none |
| BD-179 | forl-lab-s1nz | 200 | 0 | none |
| BD-180 | forl-passports-f4zd | 183 | 0 | none |
| WP-M1-10 | forl-wp-m1-10-0gd | WP epic | — | none (epic description; child br ids listed) |
| BD-183 | forl-arena-eiha | 179 | 2 (BD-183.1, BD-183.2) | split: stays a `task` and becomes the integration step (full plan acceptance, `CONTRACT.md`); added blocking edges BD-183 → BD-183.1, BD-183.2; no plan dependency removed or redirected; `br dep cycles` = 0 |
| BD-183.1 | forl-arena-1-8it7 | 251 | — | new child: battery server, 709, lane enum and dev lane, 713, `ScoreRow` admission (716/718/712/802), ranking, 605, per-entry record; parent-child of WP-M1-10; blocks on BD-159, BD-163, BD-166, BD-131, BD-034; labels phase:M1, wp:WP-M1-10, crate:forl-arena, log:study, log:seal |
| BD-183.2 | forl-arena-2-41ns | 197 | — | new child: `ArenaSecret`, `block_key`, `ScenarioVaultRegion` mint with 719, grow-only block ledger with 717, pre-commit 705, α ledger 706, 314; same edges and labels plus BD-183.1 |
| BD-184 | forl-studydecl-wn4s | 244 | 0 | none |
| BD-340 | forl-giveaway-70iw | 254 | 0 | none |
| BD-185 | forl-claim1-mxwg | 215 | 0 | none |
| BD-186 | forl-killpair-am6c | 179 | 0 | none |
| BD-187 | forl-q001-q8kt | 242 | 0 | none |
| WP-M1-05 | forl-wp-m1-05-ewi | WP epic | — | none |
| BD-131 | forl-calib-osgl | 252 | 0 | none |
| BD-132 | forl-scorem0-siwa | 196 | 0 | none |

Totals: 31 plan beads, 8 children, 3 WP epics. `br lint` on the three epics: no template warnings. No test bead
(`.t1`) was needed: every WP gate has a producing bead with its own end-to-end script.

## Plan inconsistencies and how they were handled

WP-M1-08 (season core, marks, casts, gates):
1. BD-159's cell says "study-law refusals 701–714 fire on fixtures", but 705, 706 and 712 are arena-side (BD-183,
   downstream of BD-159), and the full semantics of 704, 707, 710 and 711 belong to BD-162, BD-160 and BD-161, which
   also depend on BD-159. Handled: BD-159 builds the gym-side guard for each code and fires it on a fixture; the
   later beads own the full rules; BD-183.1 mirrors 709 and 713 at the arena.
2. §60.3 lists forl-gym's deps as "gym-contract, scenario, warrant, lab, runtime", but no forl-lab bead (the scaffold
   is BD-354, WP-M1-15) is upstream of BD-159 or BD-179. Handled: no edge added; the runner core does not call
   forl-lab. Suggested edge for the lead: BD-179 → BD-354.
3. §22.11 calls the HSE verdict "an evaluator artifact (forl-gym, E)", while §66.9 names forl-events (`hse`) as
   G-HSE-03's owner and BD-306 places the adjudicator in `forl-events::hse`. Handled: adjudicator in forl-events,
   in-season evaluator in forl-gym, gate owner forl-events.
4. G-HSE-03's in-season arm key is never named; §70.17 maps unscoped `G-HSE-03` to BD-373 and `G-HSE-03:fixture` to
   BD-306. Handled: BD-373 records `G-HSE-03` with no suffix, once all its arms pass.
5. `PositionMandateRef` appears only inside `PrimaryUtility::OwnerValue` (§37.8), yet W1 Planning batteries declare
   `OperatingCash` and still carry FOIL-7, which needs the mandate check. Default: the manifest declares the mandate
   for every battery where FOIL-7 applies. `PositionMandate`'s home is §31.5 (Treasury, BD-243, a later phase).
6. §60.9 prints no exit for the 704 subcase `avoidability_witness_missing`. Default: exit 3 (the StudyLaw row default).
7. forl-calib (BD-131) is not upstream of BD-160. Handled: BD-160 proves a `Missing` slot is scored at baseline by
   byte-identity with the baseline forecast.
8. forl-warrant's §60.3 deps are "types, registry, claim"; BD-158's INV-WAR-3 arm tests gym types. Needs either a
   K1→K1 edge to forl-gym-contract or the compile_fail doctests hosted in forl-gym-contract (lead to choose).
9. G-WAR-01's only registered Fail → is "M0 does not close" (§66.3); the plan states no separate fallback for its M1
   (INV-WAR-3) arm. Recorded in WP-M1-08 and BD-158.
10. BD-166's cell says "Each cast beats naive policies on the battery's own streams", while §36.5 says "BL-LP >
    BL-RAND is **not** one", nondominated ranks are "published, not required", and BL-SQ is "not assumed to dominate
    anything". Handled: cell kept verbatim, read through §36.5 (only certified-bound orderings are required).
11. BD-167: "FOIL-1 is refused by a W1 manifest" has no §60.9 code. Handled: a manifest-load refusal under INV-VV-07
    with BD-261 named in the typed fix; code assignment raised.
12. §60.3 puts `AttributionColumns`, `ControlVariateSpec` and `ControlMean` in forl-arena (V), but BD-183 is not
    upstream of BD-164 and BD-140 reserves `AttributionColumns` in forl-gym-contract. Handled: computation in E crates
    (forl-gym, forl-marks, forl-baselines), types in forl-gym-contract, the arena consumes them.
13. BL-ORACLE plans "on plant truth", but forl-baselines' §60.3 deps (gym-contract, plan, opt, plannermodel) give it no
    path to truth. Raised.
14. G-MKT-01's "value differences inside the CIs" is ambiguous, Kendall τ over three casts can only be ±1 or ±1/3,
    and §66.1 requires an OC the plan does not give. Handled: one reading as labelled Guidance; OC to be declared in
    the `StudyDecl`. G-MKT-03's sloped-interior fixture states only that the slack is negative; the test asserts the
    sign.
15. FOIL-7's registry entry is in BD-167, its body and ε rule in BD-164.2, and BD-167 does not depend on BD-164;
    BD-169 joins them. No edge added.
16. §66.4 requires that "every applicable foil passes G-GYM-03", but BD-169 (G-GYM-03) depends on BD-168 (G-GYM-02).
    Handled: BD-168 reads BD-169's run as an input and stays Pending (no publication) until it exists.
    Similarly §36.5 arm 3 makes BD-185's crude-substitution contrast G-GYM-02's M1 legitimate positive contrast, but
    BD-168 → BD-169 → BD-185; an edge would be a cycle, so BD-185's record is offered as evidence.
17. G-TANK-05 (§66.9) lists "(reblend, downgrade, hold and retest)", §20.6 adds "reprocess (slop to the crude unit)".
    All four are tested.
18. The WP-M1-08 crate list and the WP crate labels omit gate owner crates: forl-tankage (G-TANK-05), forl-market
    (G-MKT-01/03), forl-observe/forl-truth (G-GYM-06) and forl-balance (G-GYM-07). Handled: `crate:forl-tankage`
    added to BD-341; the others are named in their beads' descriptions.
19. G-GYM-01: §34.8 says "M1; latency arm M2" with no phase for the two-host arm, while §66.4 puts both after "From
    M2". BD-170 runs the M1 arm and registers the other two as M2 Pending. Its "3 seat casts" are never named.
20. G-GYM-07 counts "zero mass, element or enthalpy balance failures … at the declared tolerance", while §27.2 says
    "The energy residual (103) is reported separately and is not C0". Handled: mass and element exact; enthalpy
    against the card band plus the cycle budget; 103 outside the band makes the season invalid (INV-GYM-09).
21. G-VV-RGX-03's false-promotion clause belongs to G-GYM-05's campaign audit (BD-215), not upstream of BD-171; BD-171
    records it Pending.
22. The spine FE-03 still reads "gym arm ≥ 18/20 with zero hard violations", while §66.4 and §38.9 give ≥ 36 of 40
    (lead ruling). The beads use ≥ 36/40. Not a G08 bead's acceptance; reported only.

WP-M1-10 (arena and first claim):
23. BD-185's cell says "Produces FIRST-CONTRAST (§70.5 predicate)", but §70.5 has no such row; the predicate is the
    §66.4 "First contrast" row. Handled: the §66.4 row is used, the cell kept verbatim.
24. BD-175 (BET-03) depends only on BD-159 and measures "the declared class", while the class is fixed by BD-185's
    `StudyDecl`. Handled: BD-186 checks the two class digests match (Pending on mismatch); no edge added.
25. Rounding only: §20.6 "about 126 paired days" and "≈ 4.6 … ≈ 9.1–22.8" against §38.5/§66.9's 125.58, 4.56 and
    9.11–22.78. The exact figures are used.
26. 802 `replay_on_leaderboard` is registered with owner forl-market in the Commercial row 801–804 (§60.9), while the
    board is forl-arena's (§40.4: "Replaying a published episode onto a board is refused with 802"). Handled: BD-183.1
    issues it with the registry's owner field; raised.
27. Discovery at M1: §41.5's `season_run` takes "--lane dev|discovery", while §40.8's M1 row ships "`forl-arena` dev
    lane; type-privacy seals; lane enum". Handled: BD-183.1 builds the full lane enum and serves Dev; serving Discovery
    at M1 is raised.
28. §38.8's M2 row ships "`ControlMean` estimators", while KILL-GYM-PAIR (M1) names "add control variates" in its
    fallback and §60.3 puts `ControlMean` in forl-arena. Handled: BD-184 validates the representation at M1 (no
    same-sample mean; population match, 715 subcase `control_mean_population_mismatch`); BD-164.2 carries the
    E_innov known-mean estimator; raised.
29. BD-191 (CVC) blocks on BD-183, but its cell names no arena artefact. Handled: BD-183 reads it as the sealed-truth
    source for G-CVC-02's "independent true-parameter threshold re-solves"; raised.
30. The plan names no refusal for an unfrozen `StudyDecl` presented at `confirm_commit`. Handled: BD-184 suggests,
    as labelled Guidance, treating it as no precommit (705).

WP-M1-05 and the lab and passport beads:
31. FE-15 step 2 reads "upper 80% CI ≤ δ_class", while §45.2 states the one-sided 90% upper bound (α₂ = 0.10). These
    are the same bound; BD-131 uses the §45.2 wording.
32. BD-179's cell charges a lab purchase "to the season's `CostColumns`", while §37.9 defines `CostColumns` as what
    the agent spent (tokens, wakes, tool payloads). Whether the price is also a cash event in the primary utility is
    not stated; BD-179 records it in `CostColumns` as the cell says and raises it.
33. BD-132: the crate that composes `forl-store` reads, BD-312 vintages and `forl-calib` scoring is not named
    (forl-calib depends only on claim and runtime). Guidance given; raised.

## Open questions for the lead
- Owner and lead rulings due: OPEN-OWN-06 (before BD-159's audience freeze; default LLM tool agents first),
  OPEN-OWN-08 (before BD-150 and BD-184; default W1 Planning first), OPEN-OWN-12 (default private board, public dev
  lane only), OPEN-OWN-05 (default internal rows only), DR-X3-10 and DR-11 (fail-closed defaults stated in BD-184).
- Edges: add BD-179 → BD-354 (forl-lab)? Choose the forl-warrant/forl-gym-contract test placement for BD-158.
- Codes: assign one for "FOIL-1 refused by a W1 manifest" (BD-167) and confirm 704 `avoidability_witness_missing`
  exit 3; confirm 802's owner crate.
- Lanes and α: should BD-185's scored run use dev seasons disjoint from the pilot or a confirmation subblock? Do
  BD-186's fallback run and G-Q001's MDE re-registrations spend the internal G-Q001 campaign's α? Is Discovery served
  at M1?
- Unstated values: FOIL-7's per-battery ε and planted excess (ε = $8M is TOY only); IW-27's frozen tail bound B per
  battery; IMP-1's tail level and margin; BD-340's σ_diff tolerance, b plausibility band and placebo equivalence band;
  the CoA approver error model and latency law; foil margins m_f and alternatives δ_f; BD-175's member contrasts and
  whether the 20× test uses the point ratio or an interval bound; G-Q001's negative-control family; G-GYM-01's three
  casts; per-origin staleness budgets (BD-180).
- OCs the plan does not give: G-GYM-12, KILL-GYM-PAIR, FIRST-CONTRAST, G-Q001 (until σ is measured) and G-MKT-01;
  each is marked [U] and computed in its `StudyDecl` before the run.
- Unowned items: INV-WAR-13, INV-WAR-17, INV-WAR-19, INV-WAR-20 and the `ObligationQueue` type (§44.11) have no
  owning bead.
- BD-161: does a registry-attached critical trigger count as the escalation trigger that avoids 711 (default no)?
  BD-319: is a handoff reply exactly at the deadline late under §25.4's class order? BD-341.1: what moves a CoA to
  `Withdrawn`? BD-168: is "budgeted clairvoyant" BL-ORACLE a failed ordering arm (read strictly here)?
- Outside G08: BD-151's description gives 903 for budget exhaustion, but 903 is the fork-budget refusal (§24.9);
  child titles across groups mix "BD-nnn.k · title" and "BD-nnn.k title".
