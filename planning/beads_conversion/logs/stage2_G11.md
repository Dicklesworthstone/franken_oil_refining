# Stage 2 log · G11

## Summary

**Scope.** Group G11 covers five work packages:
- WP-M2-01: confirmation lane and commercial fixtures.
- WP-M2-03: M2-PILOT, conditional on a signed pilot.
- WP-M2-04: M2-PUBLIC (specialty depth, hindcasts and the board).
- WP-M2-06: tracks A09 (certificate arm) and A10, both observed.
- WP-M2-05: the M2 exit.

**Work done.** I elaborated all 33 plan beads and the 5 WP epics in plan order, in the main thread only, with no
forks.
- No plan bead in G11 is an `EPIC`, so no bead was split and no children were created.
- Each description was written to `desc_r1/` and applied with `br update --description-file` plus
  `--acceptance-criteria`, extracted from the description's checklist. The WP epics got the description only.
- The 9 pilot beads keep status `deferred` and label `conditional:pilot-signed`. I re-checked this after all edits.

**Final check.** `check_br.py --ids <33 G11 BD ids>`:
- errors 0;
- descriptions checked 33, failing 0;
- no warning names a G11 id.

The other checks are also clean:
- `br dep cycles --json` returns a count of 0.
- `br lint` on the 5 WP epics reports no template warnings.

## Per bead

Format: BD id · br id · non-empty lines · children · structural changes.

### WP-M2-01 (forl-wp-m2-01-hq8) · epic 127 lines
- BD-338 · forl-f10readout-x0s2 · 177 · none · none (readout; decides KILL-RET-LEDGER)
- BD-214 · forl-confirm-5d5e · 153 · none · none. States: "Confirmation runs on fresh server-held seeds".
- BD-215 · forl-g-gym05-2ff8 · 148 · none · none (gate bead G-GYM-05; scoped)
- BD-216 · forl-g-gym04-1vo0 · 160 · none · none (gate bead G-GYM-04; decides KILL-GYM-MARK; scoped)
- BD-217 · forl-credfix-1wgi · 159 · none · none (gate bead G-VV-RG2-06). Fixtures stated:
  - FX-EDR-01: −10, with invoice 90; the planted +10 gives 110.
  - FX-EDR-10: 0.8646647.
  - FX-EDR-14: $32/bbl; the planted basket is $96.
- BD-284 · forl-g-mkt05-mi4q · 162 · none · none (gate bead G-MKT-05:M2; scoped)
- BD-285 · forl-g-thermo2-qsiv · 159 · none · none (gate bead G-SUB-THERMO:M2; scoped)
- BD-329 · forl-seedpk-xi3l · 136 · none · none (PK-10; scoped)
- BD-328 · forl-oracledev-ey7b · 146 · none · none (G-SP-07:M2 and G-VV-RG2-05:M2 readout)
- BD-218 · forl-iw26-5kel · 111 · none · none (BET-13 ablation readout)
- BD-219 · forl-bet04-comp · 107 · none · none (BET-04 readout)
- BD-220 · forl-geosa-isr4 · 186 · none · none (Pass)
- BD-221 · forl-gfa-8tpm · 163 · none · none (G-SUB-FA:M2 arms; readout)

### WP-M2-03 (forl-wp-m2-03-yeu) · epic 120 lines
All nine beads below are conditional on `pilot-signed` and stay deferred.
- BD-228 · forl-p-agree-60ah · 128 · none · none (G-DATA-01; trigger bead)
- BD-229 · forl-p-deploy-dxpb · 135 · none · none (G-DATA-02, G-SEC-02)
- BD-331 · forl-conductfirst-z1h3 · 141 · none · none (GRD-CONDUCT-01)
- BD-230 · forl-p-import-rosl · 128 · none · none (G-DATA-03)
- BD-231 · forl-p-rcn0-hw70 · 131 · none · none (G-M2P-PARITY)
- BD-232 · forl-p-fwd-wmrq · 151 · none · none (G-M2P-FINDING, G-M2P-PROG; decides KILL-M2-OVERLAY)
- BD-233 · forl-p-war04-azyu · 141 · none · none (G-WAR-04). OC recomputed: 0.9514/0.5577/0.0458.
- BD-234 · forl-p-war05-cni9 · 232 · none · none (G-WAR-05). n_T re-derived: 80/408 and 59/299.
- BD-235 · forl-p-exit-3ntt · 144 · none · none (the M2-PILOT exit). It carries the §70.6 rows and the §70.17 pilot
  inventory verbatim.

Every pilot bead states the trigger rule:
- The trigger is `pilot-signed`, taken from BD-016 and BD-228.
- OPEN-OWN-03 defaults to `p_pilot = 0`.
- If the pilot is unsigned at BD-242, the trigger resolves NotTriggered for M2.

### WP-M2-04 (forl-wp-m2-04-e26) · epic 103 lines
- BD-374 · forl-speccards-d3x5 · 162 · none · none. PI fixture −0.79112 recomputed; the wrong sign gives −33.85.
- BD-236 · forl-spec-kgyr · 198 · none · none (G-M2PUB-SPEC; observed)
- BD-237 · forl-rd-h62a · 164 · none · none (observed)
- BD-238 · forl-fleet-w4y5 · 108 · none · none (observed)
- BD-239 · forl-hcw2-fmvf · 177 · none · none (G-M2PUB-HINDCAST; observed). It states the gate:
  - pass at ≥ 14 of 18 scored events, 7 from Wave 1 and 11 from Wave 2;
  - OC recomputed: 0.972 at 0.90, 0.716 at 0.80 and 0.015 at 0.50.
- BD-332 · forl-publicm2records-vp1k · 186 · none · none (G-EMS-03, G-VV-RGV-01:M2-PUBLIC, G-VV-RGV-02:M2-PUBLIC;
  observed)
- BD-240 · forl-leader-eceu · 186 · none · none (G-M2PUB-LEADER; observed)
- BD-241 · forl-adopt-j84c · 160 · none · none (G-M2PUB-USE; decides KILL-GYM-RLREF; observed; exempt outreach)

### WP-M2-06 (forl-wp-m2-06-i43) · epic 116 lines
- BD-366 · forl-xt09-4lvy · 190 · none · none (G-XT-09:M2 certificate arm; observed)
- BD-367 · forl-xt10-y736 · 220 · none · none (G-XT-10 gym-lane arm; observed)

Both beads and the epic state the ADR-029 rules:
- A track gate G-XT-nn blocks only its own track's claim and never an existing phase exit.
- A10 has two arms. The gym-lane arm is on the shared M2 branch (BD-367). The real-lane arm is M2-PILOT, conditional on
  a signed pilot.
- G-XT-10's gym arm is M2.

### WP-M2-05 (forl-wp-m2-05-cfy) · epic 123 lines
- BD-242 · forl-m2exit-m7mv · 372 · none · none (the M2 exit). It reproduces verbatim:
  - its acceptance;
  - the §70.7 table;
  - the §70.6 exit-gate and kill rows;
  - the full §70.17 "M2 exit, BD-242" inventory (31 rows).

  It also records:
  - the §66.8 decision;
  - the unsigned-pilot NotTriggered resolution;
  - the seven kill decisions;
  - the PD-matrix denominator.

## Plan inconsistencies found (reported, not fixed)

1. **No section for the shared M2 branch.** §70 has none. The shared M2 producers (WP-M2-01, -02, -06) are described
   only inside §70.7 (M2-PUBLIC, "Required at BD-242: …") and §70.1. I used §70.7 plus the §70.17 M2 inventory as the
   authority.
2. **"Commercial fixtures" versus the gates that pin them.** G-VV-RG2-06 pins only FX-EDR-01. FX-EDR-10 is pinned by
   G-INTEG-01 and G-TA-01, and FX-EDR-14 by G-VV-RG2-03, yet the brief calls all three "commercial fixtures". BD-217
   states all three inline. It treats FX-EDR-10 and -14 as cross-checks, naming their own consuming gates.
3. **GRD-CONDUCT-01 has no refusal code.** It names the outcome "second competing tenant refused", but no §60.9 code.
   BD-331 records the outcome and lists this as an open question rather than inventing a code.
4. **BD-237's fixtures appear only in its acceptance cell.** Its three gallon fixtures (+$0.90, −$0.65, +$1.60/gal)
   and the "BTC" edition appear nowhere else in the plan. I used them as given, with no derivation added.
5. **BD-374 has no §70.17 row of its own.** It is not in BD-242's inventory and reaches the exit only through BD-236.
   It has no exit row to cite, so its exit verdict line follows BD-236 (observed).
6. **BD-238's DR-10 default** is stated in §49.10 and §50.1, not in a section of its own. Both are cited.
7. **KILL-GYM-RLREF phase.** §40.7's table lists it as "| KILL-GYM-RLREF | §40.7 | M3+ |", while §67.2 says "M2
   public onward" and §70.17 has BD-241 decide it at M2. BD-241 follows §67.2 and §70.17.
8. **G-XT-09:M2 and G-XT-10 verdicts.** The §70.17 gate-to-producer index lists both with "Pass", while the M2
   inventory and §70.2 rule 12 say "observed: recorded if available, never blocks (FE-04)". BD-242, BD-366, BD-367 and
   WP-M2-06 use the inventory verdict for the exit, and read "Pass" as the predicate verdict the track's claim needs.
9. **G-M2P-PROG producer.** BD-242's acceptance says "G-M2P-PROG (BD-235)", but the gate index's producer for
   G-M2P-PROG is BD-232. BD-235 is the pilot exit that records it. BD-242 quotes the acceptance verbatim and names
   BD-232 as the producer in its design section.
10. **PD-matrix denominator at M2.** It has no explicit row. §64.6 gives the admitted set at M1 as PD-01..06 and PD-08,
    with PD-07 entering at M4, so BD-242 records the M2 denominator as 7, marked "derived from §64.6".
11. **G-M2PUB-HINDCAST split.** This is confirmed, not inconsistent: 18 = 7 from Wave 1 + 11 from Wave 2.
    - Wave 1: HC-10, -19, -12+22, -13, -27, -02 and -20.
    - Wave 2: HC-03, -07, -08, -09, -14, -15, -16, -17, -21, -24 and -28.
    - HC-01 is not counted.

## Open questions for the lead
- Should the §70.17 gate index read "observed" for G-XT-09:M2 and G-XT-10 (item 8), or is "Pass" meant as the claim
  predicate?
- GRD-CONDUCT-01 needs a refusal code for "second competing tenant refused" (item 3).
- Should BD-374 get its own §70.17 inventory row (item 5)?
- **OPEN-OWN-20.** G-EMS-03's quantile cutoffs and cohort ids are [U]. BD-332 keeps the gate Pending until the study
  is pinned.
- **KILL-GYM-RLREF at M2.** If no RL policy exists by the M2 exit, BD-241 records the kill as Pending, and the
  deterministic engine stays primary. Please confirm that this is the intended reading of "if that comparison is
  unavailable the RL claim stays pending".
- **Courier interval.** G-XT-10's honest control uses a declared fixture interval, because the site value is [U per
  site]. Please confirm a gym-lane fixture is acceptable for the gym arm.

## Process notes
- **apply.sh collision.** Another agent overwrote the shared scratchpad helper `apply.sh` mid-run and changed its
  argument order to `<br-id> <name>`.
  - My next apply (BD-230) failed safely with "failed to read description file". Nothing was applied.
  - I created a private helper, `apply_g11.sh`, with the same steps: `br update --description-file`, then
    `--acceptance-criteria` from `extract_ac.py`.
  - I used `apply_g11.sh` for every later apply. I did not modify or delete the other agent's file.
- **Re-applied after fixes.** Every fix below was made in the `desc_r1` file and then re-applied with `br`:
  - BD-220: the exit verdict line.
  - BD-231: the §61.6 citation.
  - BD-374: the exit line and the 209 key.
  - BD-236: a tautological fallback line.
  - BD-237: the header citation.
  - BD-240: the 802/712 wording and the seal-root naming, now marked Guidance.
  - BD-366: the 112 key.
  - BD-367: the §60.4 citation, the full FX-EDR-19 text, and an unverified 303 row removed.
  - BD-242: the §70.13 citation and the §66.5 Fail entries quoted.
- **Plan and state untouched.** No plan files were edited, no `.beads/` file was touched, and no git was used.
