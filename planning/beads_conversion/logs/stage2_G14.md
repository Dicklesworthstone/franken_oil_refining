# Stage 2 log · G14

## Summary

**Scope.** Group G14 covers phases M5 and M6, six work packages in plan order:
- WP-M5-01: whole company and regional market (BD-335, BD-269 EPIC, BD-270 EPIC, BD-336).
- WP-M5-02: owner-ruled dispatch (BD-271 EPIC, conditional; BD-272, conditional; BD-273).
- WP-M5-04: expansion tracks A05 and A12 (BD-357, BD-362, BD-369).
- WP-M5-03: the M5 exit (BD-274).
- WP-M6-01: calibrate-down and the twin of record (BD-275 EPIC, BD-276 EPIC, BD-277 EPIC, BD-278, BD-337, BD-279).
- WP-M6-02: the M6 exit (BD-288).

**Work done.** I elaborated all 18 plan beads and the 6 WP epics in plan order, in the main thread only, with no forks.
- All six `EPIC` beads were split (§72.2 rule 7) into 24 children in total: BD-269 (5), BD-270 (5), BD-271 (3), BD-275 (4),
  BD-276 (4), BD-277 (3). Each child has external ref `BD-nnn.k`, slug `<key>-<k>`, a `parent-child` edge to its epic,
  a `blocks` edge on the earlier sibling, and `blocks` edges on the epic's upstream dependencies.
- The last child of each epic holds the epic's acceptance and its gate and kill keys and labels. Each epic's
  description names that child and has a `## Success Criteria` section after `## Acceptance Criteria`.
- Descriptions were written to `desc_r1/` and applied with `br update --description-file` plus `--acceptance-criteria`,
  extracted from each description's checklist. The WP epics got the description only. A final byte comparison showed
  all 48 br descriptions equal to their `desc_r1/` files.
- BD-271, its three children and BD-272 keep status `deferred` with labels `conditional:owner-ruling` and
  `conditional:pilot-write-lane` (re-checked after all edits).
- The M5 and M6 exit beads reproduce §70.10 / §70.11 and the full §70.17 inventory, gate-index and kill-index rows
  verbatim, filled from `plan_tool.py sec 70.17` by script, not retyped.

**Final check.** `check_br.py --ids <18 G14 BD ids + 24 children>`:
- errors 0 (no `D` and no `G` errors);
- descriptions checked 42, failing 0;
- no warning names a G14 id. Every G14 plan bead has exactly its plan blocking dependencies.

The other checks are also clean:
- `br dep cycles --json` returns count 0.
- All 48 br descriptions (18 plan beads, 24 children, 6 WP epics) are byte-equal to their `desc_r1/` files.

## Per bead

Format: BD id · br id · non-empty lines · children · structural changes.

### WP-M5-01
- BD-335 · forl-adopt5-09pz · 177 · 0 · none.
- BD-269 (EPIC) · forl-w2-kiu9 · 148 · 5 · split into BD-269.1–.5; children block on BD-264, BD-247, BD-263, BD-267,
  BD-268, BD-346 (the epic's upstreams).
  - BD-269.1 · forl-w2-1-28hi · 90 · — · child 1.
  - BD-269.2 · forl-w2-2-4t9b · 80 · — · child 2.
  - BD-269.3 · forl-w2-3-m6ly · 75 · — · child 3.
  - BD-269.4 · forl-w2-4-7zc9 · 72 · — · child 4.
  - BD-269.5 · forl-w2-5-upm6 · 123 · — · last child; labels `gate:G-M5-W2`, `kill:KILL-GYM-SEAT`.
- BD-270 (EPIC) · forl-mx3l-izmd · 111 · 5 · split into BD-270.1–.5; children block on BD-251, BD-048, BD-268.
  - BD-270.1 · forl-mx3l-1-u2pc · 83 · — · child 1.
  - BD-270.2 · forl-mx3l-2-5389 · 77 · — · child 2.
  - BD-270.3 · forl-mx3l-3-z1eb · 79 · — · child 3.
  - BD-270.4 · forl-mx3l-4-avkj · 75 · — · child 4.
  - BD-270.5 · forl-mx3l-5-l42i · 103 · — · last child; labels `gate:G-M5-MARKET`, `kill:KILL-GYM-W3`, `kill:KILL-MKT-03`.
- BD-336 · forl-m5records-iva3 · 121 · 0 · none.
- WP-M5-01 · forl-wp-m5-01-3eo · 74 · — · description only.

### WP-M5-02
- BD-271 (EPIC, conditional `owner-ruling`) · forl-disp-optz · 108 · 3 · split into BD-271.1–.3, all created
  `deferred` with `conditional:owner-ruling`; children block on BD-223, BD-001, BD-268, BD-286.
  - BD-271.1 · forl-disp-1-hys0 · 65 · — · child 1 (deferred).
  - BD-271.2 · forl-disp-2-kirc · 62 · — · child 2 (deferred).
  - BD-271.3 · forl-disp-3-u298 · 76 · — · last child (deferred). **Added edge:** BD-271.3 blocks on BD-273
    (forl-auth5-yvgr), because its per-build authority matrix reuses BD-273's G-M5-AUTH harness. No cycle (checked).
- BD-272 (conditional `pilot-write-lane`) · forl-bet14b-rztx · 91 · 0 · none; stays deferred.
- BD-273 · forl-auth5-yvgr · 143 · 0 · none.
- WP-M5-02 · forl-wp-m5-02-p1c · 66 · — · description only.

### WP-M5-04
- BD-357 · forl-synthscaf-m7p5 · 95 · 0 · none.
- BD-362 · forl-xt05-a1ah · 103 · 0 · none (track gate G-XT-05 withholds only track A05's claim).
- BD-369 · forl-xt12-9ly6 · 111 · 0 · none (track gate G-XT-12 withholds only track A12's claim).
- WP-M5-04 · forl-wp-m5-04-hqv · 58 · — · description only.

### WP-M5-03
- BD-274 · forl-m5exit-hrww · 191 · 0 · none. Added the OPEN-M6-01 decision record at the M5 split (§66.6, §67.2,
  §69.6 ruling 25) as a design item and an acceptance line, because BD-276's acceptance asks for that ruling "at the
  M5-exit split (BD-274)".
- WP-M5-03 · forl-wp-m5-03-x61 · 46 · — · description only.

### WP-M6-01
- BD-275 (EPIC) · forl-l3-ln36 · 108 · 4 · split into BD-275.1–.4; children block on BD-099, BD-266, BD-274, BD-323.
  - BD-275.1 · forl-l3-1-xpj3 · 72 · — · `l3-physics` worker binding (FD-14 receipt, RECONV / UA-FORL-28, W-4).
  - BD-275.2 · forl-l3-2-btms · 65 · — · L2/L3 separation rungs (CDU, VDU, gas plants).
  - BD-275.3 · forl-l3-3-llam · 64 · — · L2/L3 reactor and treating rungs per §16.2.8.
  - BD-275.4 · forl-l3-4-s8q6 · 81 · — · last child: per-unit ADR-019 admission and receipts for BD-276 (the epic has no
    gate or kill labels, so none were moved).
- BD-276 (EPIC) · forl-caldown-opx7 · 109 · 4 · split into BD-276.1–.4; children block on BD-275.
  - BD-276.1 · forl-caldown-1-xs7i · 61 · — · §13.7 steps 1–2 (DOE, targets).
  - BD-276.2 · forl-caldown-2-4k2n · 58 · — · steps 3 and 5 (constrained WLS, `CalibrationReceipt`).
  - BD-276.3 · forl-caldown-3-d1ky · 70 · — · steps 4 and 6 (decision-oriented acceptance, surrogate gating).
  - BD-276.4 · forl-caldown-4-spgs · 94 · — · last child; labels `gate:G-M6-CALDOWN`, `kill:KILL-M6-L3`.
- BD-277 (EPIC) · forl-dae-d470 · 93 · 3 · split into BD-277.1–.3; children block on BD-120, BD-274.
  - BD-277.1 · forl-dae-1-dp2u · 58 · — · mass-matrix BDF/Newton adapter and reference trace.
  - BD-277.2 · forl-dae-2-h7f4 · 61 · — · consistent initialization, topology switches, conservation, DAE oracles.
  - BD-277.3 · forl-dae-3-g51k · 66 · — · last child: refusals 941–943 (+944), lane disposition, promotion test (the
    epic has no gate or kill labels).
- BD-278 · forl-replay6-kdlu · 128 · 0 · none.
- BD-337 · forl-m6records-307g · 116 · 0 · none.
- BD-279 · forl-ext6-ue51 · 104 · 0 · none.
- WP-M6-01 · forl-wp-m6-01-ecy · 64 · — · description only.

### WP-M6-02
- BD-288 · forl-m6exit-d6la · 153 · 0 · none.
- WP-M6-02 · forl-wp-m6-02-yiz · 48 · — · description only.

No plan dependency was removed or redirected. The only added edges are the split edges above and BD-271.3 → BD-273.
`br dep cycles --json` was run after each structural change and returned count 0 each time.

## Plan inconsistencies (reported, not fixed)

1. **KILL-MKT-03 fallback.** §67.2: "capital seasons use MX2"; §28.9: "MX2/MX3s". BD-270.5 follows the acceptance cell
   and §67.2 and records the difference.
2. **KILL-M5-SCALE unit.** §33.3: "Fewer than two multi-site deployments"; §66.6 and §67.2: "< 2 deployment sites and
   < 3 teams". BD-335 follows §66.6/§67.2, as its acceptance cell says.
3. **KILL-M5-SCALE decider.** BD-274's title is "M5 exit review with the KILL-M5-SCALE decision", but the §70.17
   kill-to-decider index names BD-335. BD-274 records the decision that BD-335 makes. §71.3 also lists KILL-M5-SCALE
   under WP-M5-02, while BD-335 is in WP-M5-01.
4. **G-MKT-05 / G-MKT-07 producers.** The gate index assigns G-MKT-05:M5 and G-MKT-07 to BD-336. BD-270's acceptance
   also runs them, as G-M5-MARKET's conduct and hindcast arms (§70.10). BD-270.5 cites them as arms; BD-336 writes the
   `GateRunRef`s.
5. **Value basis for seat swaps.** §33.3 says "B2-relative value"; §67.2 says "BL-LP-relative". BD-269.4 uses
   BL-LP-relative, per §67.2, and records the wording.
6. **G-M5-ADOPT team eligibility.** "Eligible institutional/research teams" has no eligibility rule anywhere [U].
   BD-335 records the rule before counting; until then the team arm stays Pending.
7. **Missing refusal codes.** No §60.9 code is named for an INV-CON-03 violation, or for a W2 site-count violation.
   The beads say "[U]; register under §60.9" and invent no code.
8. **G-M6-CALDOWN metric.** "L3 → L1 error < 1.5% at the B1 speed target" has no defined quantity, norm, DOE domain or
   speed target (BD-276's acceptance: "neither §13.7, §16.2.9 nor §66.6 defines the quantity, its norm or the speed
   target"). §69.6 makes this OPEN-M6-01, "recorded as an OPEN decision at the M5 split", but the BD-274 acceptance cell
   does not mention it. BD-274 now records it; BD-276.4 keeps the arm Pending until it is ruled.
9. **"The other B5 M6 models"** (BD-275's acceptance) are not enumerated. BD-275.2/.3 use the §16.2.8 L2/L3 cells.
10. **L2/L3 wording differs between §13.4 and §16.2.8.** Crude-unit L2: §13.4 "FI + pumparound balance, ~20 flashes at
    40 lumps", §16.2.8 "inside-out + side strippers". FCC L3: §13.4 "molecular/kinetic", §16.2.8 "10-lump +
    Kunii–Levenspiel; Model IV". SMR L3: §13.4 "—", §16.2.8 "2-D tube + furnace". BD-275.2/.3 implement the §16.2.8
    master table and note the difference.
11. **BD-275 is not in the §70.17 M6 inventory**, although BD-276 consumes its receipts and BD-288 records the result.
    BD-288 reads BD-275's admissions through BD-276, BD-278 and BD-337.
12. **G-M6-REPLAY has no standalone gate-table row.** Only the §66.6 row "(= G-SUB-REPLAY at L3)" and its DESIGN
    paragraph exist. BD-278 quotes both, plus the §66.2 G-SUB-REPLAY row for the G-SUB-REPLAY:M6 arm.
13. **§70.11 kills row** says "external simulators as offline oracles only", while §67.2's fallback says "offline oracles
    only". BD-288 and WP-M6-02 quote both.
14. **Naming of the external-certification gate.** §40.6 and §40.8 write "GATE-M6-EXT"; §66.6 writes "G-M6-EXT", as does
    W-4's "GATE-M6-CALDOWN" for G-M6-CALDOWN. The beads use the §66 ids.

## Open questions for the lead

1. Should the OPEN-M6-01 record I added to BD-274 stay there, or move to a separate decision bead? The plan says
   "recorded as an OPEN decision at the M5 split", but no acceptance cell owns it.
2. Should BD-275 be added to the §70.17 M6 inventory (plan fix), given that its admissions feed G-M6-CALDOWN?
3. The KILL-M5-SCALE decider: BD-274 (title) or BD-335 (index)? I followed the index.
4. Should the BD-271.3 → BD-273 edge stay? It is real reuse of the G-M5-AUTH harness, but BD-271's subtree is deferred
   and the edge only matters if the owner rules option (c).
5. Refusal codes for an INV-CON-03 violation and a W2 site-count violation need §60.9 rows (owner or registry ruling).
