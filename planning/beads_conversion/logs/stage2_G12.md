# Stage 2 log · G12

## Summary

**Scope.** Group G12 covers all of phase M3, in five work packages:
- WP-M3-01: Treasury (books, title, FA production).
- WP-M3-02: packs, the solver on a measured miss, MX2.
- WP-M3-03: Gym M3, surfaces, renewables.
- WP-M3-05: tracks A01, A02, A04, A06 and the A03 full set (ADR-029; observed).
- WP-M3-04: the M3 exit.

**Work done.** I elaborated all 25 plan beads and the 5 WP epics in plan order, in the main thread only, with no forks.
- The 11 `EPIC` plan beads were split per §72.2 rule 7 into 29 child tasks: BD-243 (4), BD-244 (2), BD-245 (3), BD-248 (3),
  BD-249 (4), BD-251 (3), BD-252 (2), BD-253 (2), BD-254 (2), BD-255 (2), BD-258 (2).
- For each child:
  - external ref `BD-nnn.k`;
  - `parent-child` to its epic;
  - a `blocks` edge on the previous sibling;
  - `blocks` edges on every upstream bead the parent blocks on;
  - the WP labels.
  The last child holds the epic's acceptance and its `gate:`/`kill:` labels. Each parent stays type `epic` and keeps
  its own labels.
- BD-249's children are `deferred` and carry `conditional:measured-miss`, like their parent.
- Each description was written to `desc_r1/` and applied with `br update --description-file` plus
  `--acceptance-criteria`, extracted from the description's checklist. Each WP epic's acceptance was set from its
  Success Criteria checklist.

**Checks.**
- `br dep cycles --json` gave a count of 0 after every structural change.
- `br lint` on the 5 WP epics: no template warnings.
- `check_br.py` per batch: 0 errors, 0 failing descriptions. The final run over all 54 ids is recorded at the end of
  this log.

## Per bead

Format: BD id · br id · non-empty lines · children · structural changes.

### WP-M3-01 (forl-wp-m3-01-52h) · epic 86 lines
- BD-243 · forl-treas-fsl9 · 200 · 4 · epic split: BD-243.1 forl-treas-1-q1rm (86), BD-243.2 forl-treas-2-8rwg (69),
  BD-243.3 forl-treas-3-x0cj (79), BD-243.4 forl-treas-4-u1f5 (73, keeps acceptance). Inline: LIFO/LCM, RIN subledger,
  ASC 815 hedges, financing and the §31.12 beneficiary waterfall; 841 `intraday_liquidity_breach` (Commercial, exit 3).
- BD-244 · forl-title-akr4 · 101 · 2 · epic split: BD-244.1 forl-title-1-s4px (59), BD-244.2 forl-title-2-nbwq (61, keeps
  acceptance). Inline: equations (31.1)–(31.3) and the beneficiary waterfall routing.
- BD-245 · forl-faprod-quay · 129 · 3 · epic split: BD-245.1 forl-faprod-1-3y9i (63), BD-245.2 forl-faprod-2-bncd (58),
  BD-245.3 forl-faprod-3-ye7s (66, keeps acceptance and `gate:G-M3-FA`).
- BD-246 · forl-gacc-1mtz · 116 · none · none (gate bead G-ACC-01, G-ACC-02; scoped).
- BD-247 · forl-w2fix-88x2 · 80 · none · none (two-site W2 fixture, unscored; stages KILL-GYM-SEAT's fixture only).

### WP-M3-02 (forl-wp-m3-02-qhc) · epic 72 lines
- BD-248 · forl-packs-1p1l · 124 · 3 · epic split: BD-248.1 forl-packs-1-zvf0 (56), BD-248.2 forl-packs-2-5p30 (60),
  BD-248.3 forl-packs-3-j3y3 (61, keeps acceptance and `gate:G-M3-MATDB`).
- BD-249 · forl-simplex-t810 · 116 · 4 · conditional epic split, children `deferred` + `conditional:measured-miss`:
  BD-249.1 forl-simplex-1-lcup (53), BD-249.2 forl-simplex-2-tg9f (56), BD-249.3 forl-simplex-3-2esq (49), BD-249.4
  forl-simplex-4-nl1d (60, keeps acceptance, `gate:G-M3-SIMPLEX`, `gate:G-M3-SIMPLEX-P`, `kill:KILL-M3-SOLVER`).
- BD-250 · forl-gopt3-6lzp · 97 · none · none (gate bead G-SUB-OPT:M3; scoped).
- BD-251 · forl-mx2-gki9 · 110 · 3 · epic split: BD-251.1 forl-mx2-1-vgsg (54), BD-251.2 forl-mx2-2-e8u5 (56), BD-251.3
  forl-mx2-3-gnuc (57, keeps acceptance and `gate:G-MKT-04`).

### WP-M3-03 (forl-wp-m3-03-5v0) · epic 89 lines
- BD-252 · forl-mcgate-49zt · 88 · 2 · epic split: BD-252.1 forl-mcgate-1-d31e (47), BD-252.2 forl-mcgate-2-cgvr (49,
  keeps acceptance and `gate:G-GYM-08`).
- BD-253 · forl-tui-lypb · 89 · 2 · epic split: BD-253.1 forl-tui-1-vwr3 (48), BD-253.2 forl-tui-2-bq5s (49, keeps
  acceptance and `gate:G-SG-05:M3`).
- BD-333 · forl-m3records-0qqx · 142 · none · none (M3 Crosscheck per-arm records; G-SP-07 readout; scoped).
- BD-254 · forl-search-w9f9 · 81 · 2 · epic split: BD-254.1 forl-search-1-emqh (48), BD-254.2 forl-search-2-ifo8 (49,
  keeps acceptance). The bead is not upstream of BD-259 (graph fact).
- BD-255 · forl-gymn-au8l · 85 · 2 · **optional** epic split: BD-255.1 forl-gymn-1-d4no (47), BD-255.2 forl-gymn-2-5bzf
  (48, keeps acceptance). It waits on BD-241 (the KILL-GYM-RLREF evaluation) and on OPEN-OWN-06.
- BD-256 · forl-bet17-5kzp · 83 · none · **optional**, none. It waits on BD-239 (Wave-2 hindcasts) and BD-214
  (confirmation lane). BET-17 OC stated: 0.983 / 0.540 / 0.027 at n = 100.
- BD-257 · forl-war06-l3hx · 106 · none · none (gate bead G-WAR-06; scoped; P-channel ruling carried separately).
- BD-258 · forl-hefa-juzn · 92 · 2 · **optional** epic split: BD-258.1 forl-hefa-1-at2b (48), BD-258.2 forl-hefa-2-oeyv
  (52, keeps acceptance). It waits on BD-120 and BD-237.

### WP-M3-05 (forl-wp-m3-05-9d4) · epic 83 lines
- BD-355 · forl-compilescaf-x3l8 · 92 · none · none (scaffold).
- BD-356 · forl-voiscaf-22yb · 88 · none · none (scaffold).
- BD-358 · forl-xt01-g4m2 · 114 · none · none (track gate G-XT-01; observed; blocks only A01's claim).
- BD-359 · forl-xt02-8q3j · 106 · none · none (track gate G-XT-02; observed; blocks only A02's claim).
- BD-361 · forl-xt04-5a3d · 117 · none · none (track gate G-XT-04; observed; blocks only A04's claim).
- BD-363 · forl-xt06-hma3 · 125 · none · none (track gate G-XT-06; observed; blocks only A06's claim).
- BD-370 · forl-labfull-zlnz · 122 · none · none (track gate G-XT-03:M3; observed; blocks only A03's claim).

### WP-M3-04 (forl-wp-m3-04-5ke) · epic 71 lines
- BD-259 · forl-m3exit-2smt · 233 · none · none. Reproduces verbatim the §70.1 M3 row, the §70.8 exit criteria, the
  full §70.17 M3 inventory (17 producers), the M3 gate-to-producer rows, the M3 kill-to-decider rows and the §67.2 rows
  for KILL-M3-SOLVER and KILL-FA-01.

## Plan inconsistencies and how they were handled

1. **KILL-FA-01 decider.** The §70.17 kill register reads "| KILL-FA-01 | M1 | BD-126 | Fired, NotFired or Pending
   (§70.2 rule 6) |", while the inventory row for BD-245 reads "G-M3-FA and the KILL-FA-01 disposition".
   - Handling: BD-245.2 refreshes and records the trigger check but does not re-decide it. BD-259 records the decision
     with BD-126 named as its decider.
2. **XT gates "Pass" vs "observed".** The gate-to-producer index lists G-XT-01/02/04/06 and G-XT-03:M3 with disposition
   "Pass", while the M3 inventory says "observed: recorded if available, never blocks (FE-04)".
   - Handling: the inventory and §70.2 rule 12 govern, so the gates are observed at the exit. "Pass" is the track's own
     admission condition.
3. **WP-M3-04 prerequisite.** The prerequisite lists only "M3-03", but BD-259 blocks on producers in WP-M3-01 and
   WP-M3-02 and observes WP-M3-05.
   - Handling: the bead graph governs (§70.17: "Tables are generated from the bead graph").
4. **Optional beads.** The WP-M3-03 name says "BD-255/256/258 are optional public continuations and do not block
   BD-259". But BD-254 is also not upstream of BD-259, and BD-256 carries BET-17, which §71.3 lists among the WP-M3-03
   gates.
   - Handling: the graph fact is stated in each description. BD-256 records BET-17 whenever it runs.
5. **forl-compile deps.** §60.3 lists forl-compile's deps as "plan, opt, contract, tankage, ledger, warrant, claim,
   gym-contract, lab, calib, registry, runtime; treasury (M3)". §43.9's "crates crossed" omits treasury and lab, and
   BD-355's plan deps include BD-243 but not BD-354.
   - Handling: BD-355 follows its plan deps. The gap is noted in the description, and a lab edge is added only when a
     generator needs it.
6. **A03 protocol set.** "the full §20.13 protocol set" (BD-370) is not enumerated beyond D5191, D4737 (Procedure A),
   D613, D6890 (`MethodStandard … | …`) and the CCR/MCR cards.
   - Handling: no method number is invented. The set is fixed by `registries/test_methods.toml` at M3, and the lead is
     asked to rule (open question).
7. **P-20.** P-20, cited in the BD-258 title, is defined only in App. D.3 item 9: "Specialty archetypes first-class;
   chemistry boundary at base oils and asphalt".
   - Handling: quoted from there.
8. **BD-247 and KILL-GYM-SEAT.** BD-247's acceptance says "Stage the M5 co-player swap fixture", while KILL-GYM-SEAT is
   an M5 kill ("M5, fixture M3").
   - Handling: BD-247 only stages the fixture. BD-269 decides the kill.
9. **G-M3-FA alias.** §66.6 labels G-M3-FA "(= G-SUB-FA production)".
   - Handling: the canonical key G-M3-FA is used, and the alias is quoted.
10. **BD-249 trigger source.** BD-249's acceptance names "the BD-130 latency miss" as a trigger source, but BD-130 is not
    a blocking dep of BD-249 in the plan graph.
    - Handling: stated in the description. No edge was added.
11. **"Material" rank flip.** In BD-252 / G-GYM-08, a "material" rank flip has no global threshold in the plan.
    - Handling: the threshold is declared per battery. This is noted as a `Guidance (not a plan requirement)` item.
12. **No planted case.** The G-M3-SIMPLEX-P row and the G-SG-05 row name no planted case.
    - Handling: the planted cases in BD-249.3/.4 and BD-253.2 are marked `Guidance (not a plan requirement)`.
13. **FA lacks BBL60.** §59.6 records that FA's unit registry has "no BBL60", so KILL-FA-01's trigger ("lacks `BBL60` or
    RIN units") currently holds.
    - Handling: stated as a FACT risk in BD-245 and BD-245.2. No outcome is pre-decided.
14. **Clarabel note.** §70.8 says "B5 and meta say "Clarabel permanent"".
    - Handling: FE-17 and §67.2 govern (Clarabel only if OPEN-OWN-17 admitted it).
15. **BET-WAR id.** The BD-257 title says "BET-WAR-3", while §45.5 and §66.6 say "BET-WAR-03".
    - Handling: treated as one bet; the canonical id is BET-WAR-03.
16. **§70.1 bead range.** The §70.1 M3 row lists "BD-243–BD-259" as M3 beads, which includes BD-247 and the optional
    BD-254–BD-258. None of these is in the §70.17 M3 inventory.
    - Handling: the inventory governs exit prerequisites, as BD-259 states.
17. **PD-matrix denominator.** §64.6 gives no explicit M3 line.
    - Handling: 7/7 (PD-01..06 and PD-08) is derived and labelled as derived in BD-259.
18. **M4 split timing.** BD-259 "Splits the M4 epics", but stage 2 already created children for BD-260, BD-263, BD-264 and
    BD-267 (another group).
    - Handling: BD-259 confirms or amends that split against the recorded M3 verdicts, without recreating it. This is
      marked as Guidance.
19. **`reservation_conflict` code.** The plan text I read gives `reservation_conflict` only as a key with "Authority
    exit 6" (§44.11; FX-EDR-08). No numeric code is confirmed.
    - Handling: BD-363 cites the key and exit only.

## Open questions for the lead
- Which methods make up "the full §20.13 protocol set" at M3 (BD-370)? Are CCR and MCR one card each, and which other
  standards are in scope?
- Should BD-355 get a `blocks` edge on BD-354 to match §60.3's `lab` dep for forl-compile?
- Should BD-254 be marked optional like BD-255/256/258, since it feeds no plan bead?
- Should BD-130 become a blocking dep of BD-249, given that it is a named trigger source?
- Should BD-245 carry a `kill:KILL-FA-01` label, or should only BD-126 carry it as decider? Right now BD-245 carries
  only `gate:G-M3-FA`.
- Please confirm that BD-259 should amend the existing M4 stage-2 children rather than re-split them at the M3 exit.

## Final check
Command run:
`python3 planning/beads_conversion/check_br.py --quiet --ids <25 plan BD ids + 29 children>`

Result (run after all edits):
- `{"issues": 598, "plan_beads_mapped": 377, "extra_issues": 158, "blocking_edges": 2098, "errors": 0, "warnings": 96, ..., "descriptions": {"checked": 54, "failing": 0}}`.
- 0 D errors on G12 beads; 0 G errors; no warning names a G12 id (the 96 warnings are other groups' parent→child
  "extra blocking edge" notes).
- An earlier run of the same command reported "checked": 42 while other groups were writing to br concurrently; a
  target listing reproduced all 54 ids and the rerun checked 54.
- `br dep cycles --json`: count 0.

PASS STAGE2 G12 25 29
