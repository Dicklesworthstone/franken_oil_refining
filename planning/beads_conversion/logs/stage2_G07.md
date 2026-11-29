# Stage 2 log · G07 (WP-M1-07 Shadow Refinery: sealed worlds; WP-M1-04 Slate: plans and certified solves)

Elaborator G07. Every bead change was made with the `br` CLI (`RUST_LOG=error`, `--lock-timeout 60000`) from the project
root. Descriptions are in `planning/beads_conversion/desc_r1/`; acceptance fields were set with `extract_ac.py` (epics:
from `## Success Criteria`). No file was deleted, no git was used, no plan file was edited, and `.beads/` was never
touched directly. People appear by role only. Requirements were looked up with `plan_tool.py` (cards and sections) and
direct reads of the plan. The work was resumed once after a usage-limit reset; before resuming, every bead was checked
for a desc_r1 draft and for whether `br show` already carried it. All work was done by G07 itself, with no forks.

## Beads (plan order)

| BD id | br id | non-empty lines | children created | structural changes |
|---|---|---|---|---|
| BD-141 | forl-widx-tk8r | 180 | 0 | none |
| BD-142 | forl-truth-ee90 | 179 | 0 | none |
| BD-143 | forl-dr04-t2of | 133 | 0 | none |
| BD-144 | forl-observe-r7bv | 161 | 0 | none |
| BD-145 | forl-g-reg01-lsm3 | 131 | 0 | none |
| BD-146 | forl-events-44ph | 148 | 0 | none |
| BD-306 | forl-hserec-viw5 | 156 | 0 | none |
| BD-147 | forl-pmodel-wsoe | 159 | 0 | none |
| BD-148 | forl-scen-y3nm | 158 | 0 | none |
| BD-149 | forl-world-t94p | 127 | 3 (BD-149.1, BD-149.2, BD-149.3) | split: three unrelated deliverables in `forl-world` (world assembly and draw; runner loop and Actor projection; world-builder DOE and `PlannerDocument`). BD-149 stays a `task` and becomes the integrator (season end to end, reproduction from `BatteryId` and seed, delivered channels). Added blocking edges BD-149 → BD-149.1/.2/.3 and the chain BD-149.1 → BD-149.2 → BD-149.3. Each child carries all 12 of BD-149's blockers. Children are parent-child of WP-M1-07. No plan dependency removed or redirected |
| BD-149.1 | forl-world-1-8uwe | 70 | — | new child: `PlantWorld` assembly and `WorldDraw` sampling from `BatteryId` and seed. Labels phase:M1, wp:WP-M1-07, six WP crate labels, log:e2e, log:seal |
| BD-149.2 | forl-world-2-r3vl | 71 | — | new child: `WorldRunner` loop and `ActorPort` projection with C0 closure per step. log:e2e, log:refusal |
| BD-149.3 | forl-world-3-82b7 | 66 | — | new child: world-builder DOE at θ_nom and the Actor-visible `PlannerDocument`. log:e2e, log:seal |
| BD-305 | forl-identclock-il2i | 129 | 2 (BD-305.1, BD-305.2) | split: the identifiability certificate (G-SR-IDENT, G-SR-IDENT-TEST) and the clock gates (G-CLK-ORDER, G-CLK-AXIS) are separate harnesses. BD-305 stays a `task` (integrator; keeps all gate labels). Edges BD-305 → BD-305.1/.2 and BD-305.1 → BD-305.2; children carry BD-305's four blockers. **Added edge BD-305.2 → BD-148** (forl-scen-y3nm): the G-CLK-AXIS IS-law arm needs `forl-scenario`'s tilted-hazard law; the plan has no BD-305 → BD-148 edge (see inconsistency 5). `br dep cycles` = 0 |
| BD-305.1 | forl-identclock-1-e256 | 71 | — | new child: `IdentCert` computation and the G-SR-IDENT / G-SR-IDENT-TEST harnesses. log:gate |
| BD-305.2 | forl-identclock-2-wu10 | 70 | — | new child: G-CLK-ORDER and G-CLK-AXIS harnesses, including the IS-law arm. log:gate |
| BD-310 | forl-surmarket-0510 | 137 | 0 | none |
| BD-151 | forl-g-sp05-5pje | 146 | 0 | none |
| BD-283 | forl-fork-s8fi | 120 | 0 | none |
| BD-324 | forl-forkqual-vtxc | 115 | 0 | none |
| BD-302 | forl-rungadmit-wtqa | 143 | 0 | none |
| BD-318 | forl-leverfreeze-0q8b | 113 | 0 | none |
| BD-150 | forl-synth-s1en | 106 | 0 | none |
| BD-122 | forl-g-sp04-xnfc | 117 | 0 | none |
| BD-301 | forl-worldcards-djs6 | 134 | 0 | none |
| BD-152 | forl-g-sp01-gj43 | 123 | 0 | none |
| BD-153 | forl-g-sp03-u8cc | 124 | 0 | none |
| BD-154 | forl-g-sp06-7unz | 113 | 0 | none |
| BD-155 | forl-g-sp07-pako | 116 | 0 | none (binomial OC recomputed with python3 -I: n = 40 is the smallest n with power ≥ 0.8 at 0.25; size 0.0419, power 0.818) |
| BD-156 | forl-g-sp08-c7bk | 113 | 0 | none |
| BD-322 | forl-replayrec-xsen | 119 | 0 | none |
| BD-157 | forl-bet05-4rzk | 128 | 0 | none |
| BD-127 | forl-plan-mzv9 | 169 | 0 | none (not split: BD-377 already holds the operational certificates and BD-263 the M4 scheduler) |
| BD-128 | forl-opt-ebv9 | 139 | 0 | none |
| BD-377 | forl-nonantic-wp2y | 149 | 0 | none |
| BD-129 | forl-checker-jfjt | 148 | 0 | none |
| BD-130 | forl-g-opt-ad32 | 157 | 0 | none |

Totals: 32 plan beads elaborated, 5 children created (BD-149.1–.3, BD-305.1–.2). No `.t1` test bead was added: every gate
of both WPs has a gate bead that runs it end to end (BD-130 for G-SUB-OPT; BD-145, BD-151–BD-156, BD-122, BD-301,
BD-302, BD-305, BD-306, BD-310, BD-318, BD-322, BD-324 for WP-M1-07). `br dep cycles --json` was run after every
structural change; final result `count: 0`.

## Epics

| id | br id | non-empty lines | structural changes |
|---|---|---|---|
| WP-M1-07 | forl-wp-m1-07-o6m | 115 | none (description and acceptance replaced) |
| WP-M1-04 | forl-wp-m1-04-30i | 89 | none (description and acceptance replaced) |

## Plan inconsistencies found (quoted) and how they were handled

1. **forl-integrity slot timing.** §15.5 places the IW-01 damage slots with `forl-integrity` at M0, but §60.3 starts
   `forl-integrity` at M4 and BD-142's acceptance says "damage slots exist with `mechanical_integrity_signoff = false`".
   Handled: BD-142 and BD-143 own the slots in `forl-truth` at M1; no integrity crate code is assumed before M4.
2. **Latency in G-SUB-OPT.** BD-130's acceptance: "Correctness … and latency (p95 < 1 s on the medium monthly LP) are
   recorded separately"; §66.2's predicate: "Latency is measured in the F-kind M0 spike (b) and OPEN-NUM-02, not here
   (§64.2: one kind per gate)". Handled: BD-130 records latency as a separate `perf` readout that triggers BD-249 on a
   miss and never affects the P-kind correctness verdict.
3. **Bet alias spelling.** BD-154's acceptance says "INV-SP-11 within the BET-SP-6 band"; §66.4 says "BET-SP-06 band".
   §3's BET-05 row gives the meta alias "BET-SP-4" while §24.6 writes "BET-05 = BET-SP-04". Treated as the same bets
   (zero-padding aliases); both spellings quoted in the beads.
4. **Lab edge.** §60.3 lists `forl-lab` among `forl-observe`'s and `forl-world`'s dependencies, but BD-144 and BD-149
   have no edge to BD-354 (the lab bead). Handled: no edge added (no plan dependency invented); the beads consume lab
   results through `ChannelValue`s; flagged for the lead.
5. **Missing BD-305 → BD-148 edge.** G-CLK-AXIS's IS-law arm (§25.9: "a stressed set changes the draw law on one declared
   hazard axis (§25.6)") needs `forl-scenario`, but the plan lists BD-305's deps as BD-149, BD-141, BD-060, BD-147 only.
   Handled: added BD-305.2 → BD-148 (a child edge, so the plan bead's edges are unchanged).
6. **Gate rows not in the card index.** `plan_tool.py card BD-153` shows no gate rows for "G-SP-03a", "G-SP-03b:M1" or
   "G-SP-03b:promoted", although §66.4 has the rows "G-SP-03a (rate)" and "G-SP-03b (fork latency)" and §70.17 has "M1 |
   G-SP-03a, G-SP-03b:promoted | BD-153". Handled: predicates quoted from §66.4 directly.
7. **SamplingLawReceipt phase.** §38.7 lists `SamplingLawReceipt` at M2, while §60.3 and BD-148's acceptance put it at
   M1. Handled: M1 ships the type, ESS and `LawKind` (BD-148); the M2 estimator use stays with §38.
8. **Debug on seed-bearing types.** §63.6 says "redacting Debug"; §24.2 says "no Debug". Handled: no derived Debug, only a
   redacting manual impl.
9. **No code for a θ\*-fitted planner receipt.** §24.12 says "Refuse the battery" for an INV-SP-12 violation and §24.5 says
   "The evaluator checks that `receipt.theta_point` equals the published θ_nom commitment", but no refusal code is named.
   Guidance in BD-147 and BD-157: 314 `sealed_truth_access`.
10. **No code for a two-family tilt** (a weighted estimate with two tilted hazard families, §25.6 "each weighted estimate
    uses one tilted hazard family"). Guidance in BD-148; flagged.
11. **No code for a G-SP-LEVER freeze refusal** (§34.7: "both refuse"). Guidance in BD-318; flagged.
12. **Synthetic world naming.** BD-122 says "candidate synthetic archetypes" while BD-150 says "named synthetic worlds".
    Treated as the same objects (BD-150's frozen W1 Planning worlds).
13. **G-PS-03 scope.** §16.9: "On each M1 archetype, monthly yield gaps per major product fall in T-SP-GAP", but at M1 the
    gym runs on named synthetic worlds before IMP-1-admitted archetypes (§70 M1 row). Handled in BD-301: runs on BD-150's
    named synthetic worlds as the M1 archetype stand-ins.
14. **G-MKT-06 band.** §66 gives G-MKT-06 no numeric comparison band. Handled in BD-310: the band is registered in the
    `StudyDecl` before the run.
15. **G-SP-01 invariant list.** §13.10's G-SP-01 row says "INV-SP-01/03/05/13 green on ≥ 10⁵ generated cases" while §66.3
    and BD-152 say "INV-SP-01/03/05". Handled: BD-152 runs INV-SP-13 as well.
16. **933 ownership.** §60.9's band row gives 931–934 to `forl-opt`, while the subcase row gives
    `execution_projection_missing` to `forl-plan` and BD-127 checks `plan_stale` on certificate read. Handled: emitted by
    the crate named in each row; recorded in BD-127/BD-128/BD-377.
17. **Unnamed lint.** BD-129: "the checker shares no code path with the solver (lint)", and no §60.5 lint (L-1 … L-11)
    covers it. Guidance in BD-129: an L-9 `check-scope` rule over the checker module family.
18. **Unnamed refusals in replay and nonanticipativity.** BD-322's "transplanted receipt … fail[s]" and BD-377's
    nonanticipativity violation have no named code. Guidance: 601 when a transplanted receipt is cited (BD-322); a Red
    certificate plus 510 for a tree conditioned on an unavailable `InfoKey` (BD-377).
19. **Gate owners outside the WP crate set.** G-SP-01 (forl-balance, forl-stream), G-SP-03a (forl-flowsheet), G-SP-03b
    (forl-whatif), G-SP-06 (forl-clock), G-SP-07 (forl-basis), G-SP-08 and G-SUB-REPLAY (forl-runtime, forl-vv), G-PS-*
    (forl-unitops) are owned by crates outside WP-M1-07's §71.3 crate list. Recorded in the WP epic; no code moved.
20. **Overlap of G-PS-03 and BET-05.** Both measure monthly planner-vs-truth yield gaps (§16.9 per archetype and L1
    family; §3 as a median over M1 worlds). Handled: BD-301 records the per-world gate; BD-157 records the BET-05 median
    readout from its own frozen `StudyDecl`; they share no thresholds.

## Open questions for the lead

- OPEN-SR-01: which units carry a gap that passes T-SP-GAP; the BET-05 DOE size is not fixed by the plan (a `StudyDecl`
  field in BD-157).
- Registry codes for items 9–11 and 17–18 above (θ\*-fitted fit receipt, two-family tilt, lever-freeze refusal, checker
  independence lint, transplanted receipt, nonanticipativity violation).
- Whether `forl-lab` (BD-354) should block BD-144 and BD-149 (item 4).
- The "medium monthly LP" for BD-130's latency readout is not sized in the plan; Guidance proposes BD-096's 500 × 1,500
  family so the M0 and M1 latency records are comparable.
- The registered minimum effect that triggers clock refinement (EDR PH-08, BD-154) is not fixed; it is recorded as a
  `StudyDecl` field.
- OPEN-OWN-17 (Clarabel), OPEN-NUM-01/02, OPEN-PLAN-02/03, OPEN-LAT-01 stay at their fail-closed defaults.
