# Stage 2 log · G10 (WP-M1-12 Sightglass M1; WP-M2-02 Warrant M2 and what-if)

## Totals
- Plan beads elaborated: 25 (WP-M1-12: 16; WP-M2-02: 9). Children created: 11 (BD-196 ×3, BD-339 ×2, BD-204 ×2, BD-330 ×4).
- WP epics rewritten: WP-M1-12 (forl-wp-m1-12-koz, 80 lines), WP-M2-02 (forl-wp-m2-02-e9p, 89 lines).
- Every description was applied with `br update --description-file`, and its acceptance was set from `extract_ac.py`. The
  per-bead `check_br.py --ids` runs gave 0 D and 0 G errors. `br dep cycles --json` gave 0 after every structural change.
- No `.t1` test beads were needed, because every WP gate has a producing bead that runs it end to end.
- BD-286 stays `deferred` with the `conditional:owner-ruling` label.

## Beads (BD id · br id · non-empty lines · children · structural changes)

### WP-M1-12
- BD-196 · forl-surface-l91t · 148 · 3 · split; the plan bead is now the integration step and depends on .1, .2 and .3.
- BD-196.1 · forl-surface-1-xcad · 193 · — · new child.
- BD-196.2 · forl-surface-2-ygzd · 124 · — · new child.
- BD-196.3 · forl-surface-3-15bq · 128 · — · new child; label `log:refusal`.
- BD-197 · forl-explain-rd7o · 153 · 0 · none.
- BD-321 · forl-cvcreg-3wj2 · 152 · 0 · none.
- BD-320 · forl-crndiff-r4ig · 115 · 0 · none.
- BD-198 · forl-render-3crn · 105 · 0 · none.
- BD-199 · forl-clisurf-bkdi · 94 · 0 · none.
- BD-200 · forl-mcp-9ish · 110 · 0 · none.
- BD-344 · forl-wakebridge-b9v0 · 115 · 0 · none.
- BD-343 · forl-entrant-u2rf · 123 · 0 · none.
- BD-201 · forl-g-sg05-7me2 · 101 · 0 · none.
- BD-339 · forl-seatverbs-8sa0 · 127 · 2 · split; the plan bead is the integration step and depends on .1 and .2.
- BD-339.1 · forl-seatverbs-1-6odu · 96 · — · new child.
- BD-339.2 · forl-seatverbs-2-aw3e · 96 · — · new child.
- BD-372 · forl-handoffint-7vuk · 107 · 0 · none.
- BD-202 · forl-robot-y5ku · 155 · 0 · none.
- BD-203 · forl-g-sg02-mts8 · 122 · 0 · none.
- BD-204 · forl-g-sg03-q2i2 · 109 · 2 · split; the plan bead is the integration step and depends on .1 and .2.
- BD-204.1 · forl-g-sg03-1-iyyd · 82 · — · new child.
- BD-204.2 · forl-g-sg03-2-drvi · 98 · — · new child.
- BD-205 · forl-g-war03-2rpa · 110 · 0 · none.

### WP-M2-02
- BD-222 · forl-ceremony-h3hx · 115 · 0 · none.
- BD-286 · forl-ceremprod-xqua · 98 · 0 · none; still deferred and still labelled `conditional:owner-ruling`.
- BD-223 · forl-wd-9csq · 169 · 0 · none. FE-39 is stated inline: AuthorizeAndReserve, ProbeEffect, AuditReceipt and
  CallerProjection, the durability order, and 306 `reservation_conflict` (exit 6).
- BD-224 · forl-whatif-b30w · 120 · 0 · none.
- BD-225 · forl-policy-1bcu · 122 · 0 · none.
- BD-350 · forl-warp-56tn · 117 · 0 · none.
- BD-226 · forl-mcpfull-yb6t · 96 · 0 · none.
- BD-330 · forl-m2records-9nkz · 134 · 4 · split; the plan bead is the integration step and depends on .1 to .4.
- BD-330.1 · forl-m2records-1-3gst · 92 · — · new child.
- BD-330.2 · forl-m2records-2-b628 · 87 · — · new child.
- BD-330.3 · forl-m2records-3-e8g3 · 81 · — · new child.
- BD-330.4 · forl-m2records-4-ce9s · 74 · — · new child.
- BD-227 · forl-bet10-5vog · 113 · 0 · none.

## Children and their edges
Every child has:
- type task, the plan bead's priority, and the labels `phase:*`, `wp:*` and the WP crate labels, plus its own `log:*`
  labels (gate and kill labels stay on the plan bead);
- a `parent-child` edge to its WP epic, never to the plan bead;
- a `blocks` edge on every plan dependency of its parent;
- a `blocks` edge from the plan bead onto the child.

The chains:
- BD-196.1 → .2 → .3. .1 also depends on forl-registry-lrm. All three depend on forl-war-si3, forl-gymc-j7ly,
  forl-claim-gg2, forl-registry-lrm and forl-wire-fah. BD-196 depends on all three.
- BD-339.1 → .2. Both depend on forl-surface-l91t, forl-g-sg05-7me2, forl-plan-mzv9, forl-checker-jfjt, forl-recon-n4th,
  forl-ledger-lkzl, forl-assay-xayk, forl-gym-4rne, forl-passports-f4zd and forl-cvc-wtys. BD-339 depends on both.
- BD-204.1 → .2. Both depend on forl-explain-rd7o, forl-gym-4rne and forl-warfull-kyu5. BD-204 depends on both.
- BD-330.1 → .2 → .3 → .4. All four depend on forl-whatif-b30w, forl-policy-1bcu, forl-credfix-1wgi, forl-g-thermo2-qsiv,
  forl-faprep-9815, forl-mcpfull-yb6t and forl-entrant-u2rf. BD-330 depends on all four.

No plan dependency was removed or redirected.

## Plan inconsistencies (quoted) and how each was handled

### Statistics and gate definitions
1. **G-SG-01 threshold.** FE-03's gym arm text says "≥ 18/20". §41.11 and §66.4 record the lead ruling at EDR close: "40 gym
   tasks, ≥ 36 correct … the old ≥ 18 of 20 passed an 80%-competent agent with P = 0.206".
   - Handling: ≥ 36/40 is used for both arms (BD-202, BD-330.3, WP-M1-12).
2. **G-SG-03 power.** §66.4 states "power .95". §41.11 and §45.10 give 0.946 for the sign test of ≥ 26 of 40. I recomputed
   0.946 at a 75% win rate and a size of 0.040 at 50%.
   - Handling: 0.946 is used (BD-204).
3. **G-WAR-03 OC.** The §44.10 and §66.4 rows give no operating characteristic.
   - Handling: wherever a promotion reads the escalation rate, BD-205 uses G-SG-04's seed OC (default ≥ 58/60), declared in the
     `StudyDecl`.
4. **BD-203 family set.** The plan bead says "per agent family" but names no family set.
   - Handling: the set is marked "[U: the plan names no family set]" and must be declared in the `StudyDecl`.

### Bead acceptance cells and their gate keys
5. **BD-224 and the G-SR-TWIN arm.** The acceptance says "the M2 G-SR-TWIN arm", but the gate key G-SR-TWIN:M2 is produced by
   BD-330 (§70.17).
   - Handling: BD-224 produces the twin evidence, and BD-330.3 and BD-330 record the scoped ref.
6. **BD-224 and BD-283.** The acceptance says "on BD-283's engine", but BD-283 is only a transitive dependency through BD-153.
   - Handling: no edge was added. BD-224 takes the engine version from BD-153's measured receipt.
7. **BD-343 and refusal 705.** 705 is typed at M1, while the general confirmation workflow is the M2 re-run (G-SG-10:M2, BD-330).
   - Handling: the M1 fixture covers 705, and BD-330.3 runs the M2 arm.

### Missing refusal codes
8. **BD-321.** There is no distinct refusal key for an ineligible-vintage lot or a prohibited carry.
   - Handling: both default to the INV-REG-03 requirement verdict, 704.
9. **BD-222.** §60.9 assigns no code to "production key creation, the production ceremony and signature-slot activation …
   refused" without the OPEN-OWN-19 ADR.
   - Handling: BD-222 uses a typed refusal that names OPEN-OWN-19 and does not invent a code.

### Verdict rules and kill wording
10. **BD-350 exit verdict.** The bead card says "exit verdict rule: readout". §70.17 says "observed: recorded if available,
    never blocks (FE-04)".
    - Handling: both are stated. The two agree that the verdict never blocks.
11. **KILL-WAR-P trigger.** §67.2 says "show no gain over incumbent rules in the gym". §45.9 says "on sealed natural and
    stressed sets plus ≥ 24 months of as-known-at replay".
    - Handling: BD-350 requires both arms before the panel counts as complete. Otherwise the kill is Pending.
12. **BET-10 unresolved arm.** §3 says "Otherwise the economic arm is unresolved, never a pass". The BD-227 acceptance names
    Pending only for "an incomplete paired comparison".
    - Handling: BD-227 records an unresolved arm as Pending with its reason, so the claim stays withheld.
13. **BD-330 fixtures.** "Maintain independent honesty, risk and capacity fixtures" is not enumerated anywhere in the plan.
    - Handling: BD-330.1 reads them as G-VV-RGR honesty (anti-E031), BD-217's exposure fixtures and INV-CON-02 capacity
      fixtures. This is marked [U].

### Not plan errors
- **Shared scratchpad collision (operational).** Another agent overwrote the shared `apply.sh`. One of my calls failed safely
  and nothing was applied. I used my own `g10_apply.sh` from then on and did not touch the other agent's file.
- **My own drafting errors, fixed before close.** The BD-199 heading was corrected to the exact plan title. The BD-320
  honest-control wording was fixed: paired dev-lane twin runs produce the diff, and the identical-scaffold case is guidance
  only.

## Open questions for the lead
1. Should §60.9 assign a code to production signer operations attempted without the OPEN-OWN-19 ADR (BD-222)?
2. BET-10: should an unresolved economic arm be recorded as Pending (my reading) or as NotFired with the claim withheld?
3. BD-330: which fixtures does "independent honesty, risk and capacity fixtures" mean?
4. Several values are left to preregistration and are not fixed by the plan:
   - the G-GYM-11 MDE;
   - the KILL-MKT-02 P&L noise band;
   - the KILL-WAR-P per-class margins.

   Is that intended, or should defaults go into `registries/forl-gate-tolerances.toml`?
5. Should BD-224 get a direct edge to BD-283, given that its acceptance cell names "BD-283's engine"?
6. BD-203 needs a named agent-family set, and BD-321 needs refusal keys for an ineligible-vintage lot and a prohibited carry.
7. Should G-WAR-03 get its own OC row, instead of borrowing G-SG-04's seed OC?
