# Stage 2 log · G06

Group G06: WP-M1-01 (Cutpoint II: assays, contaminants, thermo bridge), WP-M1-02 (Pipestill L1 world), WP-M1-03
(Gantry and the C0 ledger), WP-M1-15 (Gantry lab, ADR-029, track A03). 30 plan beads and 4 WP epics elaborated in plan
order (the lead elaborator did WP-M1-01 and WP-M1-15; three forks did WP-M1-02 parts 1–2 and WP-M1-03). Five plan beads
split into 15 children: BD-112 (3), BD-117 (2), BD-118 (2), BD-300 (3), BD-123 (3), BD-126 (2). Final check:
`check_br.py --ids <30 BD ids + 15 child refs>` → errors 0, descriptions checked 45, failing 0; the only warnings for
G06 ids are the 15 expected "extra blocking edge" parent → child notes; `br dep cycles --json` count 0; `br lint` clean
on the 4 WP epics. BD-282 stays `deferred` with `conditional:owner-ruling`.

## Per bead

Format: BD id · br id · non-empty lines · children · structural changes.

### WP-M1-01 (forl-wp-m1-01-8cm) · epic 129 lines
- BD-140 · forl-gymc-j7ly · 228 · none · none
- BD-105 · forl-assay-xayk · 223 · none · none
- BD-106 · forl-mdbassay-piel · 142 · none · none
- BD-107 · forl-contam-wl18 · 190 · none · none
- BD-108 · forl-layera-46ql · 162 · none · none
- BD-109 · forl-thermo-3sd3 · 276 · none · none
- BD-327 · forl-packm1-atll · 215 · none · none (gate bead, G-SUB-PACK:M1; exit verdict rule scoped)
- BD-110 · forl-g-thermo-rv2g · 197 · none · none (gate bead, G-SUB-THERMO:M1; decides KILL-FLG-02; scoped)

### WP-M1-02 (forl-wp-m1-02-0yy) · epic 119 lines (forks A1, A2)
- BD-111 · forl-unitops-2e00 · 242 · none · none
- BD-112 · forl-u-cdu-d65r · 117 · 3 children · split (BD-112 stays a task and is the integration step; blocks on all three)
  - BD-112.1 · forl-u-cdu-1-vg41 · 123 · desalter, preheat train and furnace (§16.3–§16.4); blocked by forl-unitops-2e00, forl-contam-wl18
  - BD-112.2 · forl-u-cdu-2-laiu · 113 · CDU/VDU fractionation-index kernels (§16.5–§16.6); plus BD-112.1
  - BD-112.3 · forl-u-cdu-3-d801 · 73 · gas plants, Kremser/FUG (§16.7); plus BD-112.2
- BD-309 · forl-integwf1-zq0p · 153 · none · none (gate bead; G-INTEG-02:M1, G-WF-04:M1)
- BD-113 · forl-u-fcc-jr5z · 165 · none · none
- BD-114 · forl-u-ht-ytbg · 131 · none · none
- BD-115 · forl-u-ref-vj0q · 135 · none · none
- BD-116 · forl-u-cok-me05 · 221 · none · none
- BD-117 · forl-u-h2s-3miy · 109 · 2 children · split (BD-117 blocks on both; .2 blocked by .1; each on forl-unitops-2e00)
  - BD-117.1 · forl-u-h2s-1-mbs5 · 130 · SMR, PSA and the H₂ header
  - BD-117.2 · forl-u-h2s-2-ail4 · 114 · amine, SWS, SRU (Claus), TGTU
- BD-118 · forl-u-util-381l · 102 · 2 children · split (same pattern)
  - BD-118.1 · forl-u-util-1-jvy1 · 98 · fuel-gas header and flare
  - BD-118.2 · forl-u-util-2-lbwx · 100 · steam, power, cooling water, wastewater
- BD-119 · forl-u-l0-k5tg · 132 · none · none
- BD-120 · forl-flow-3p9q · 143 · none · none
- BD-121 · forl-emis-3b0i · 146 · none · none
- BD-300 · forl-cardoracles-xtj6 · 162 · 3 children · split (each child blocks on all 9 BD-300 plan deps; chain .1 → .2 → .3; gate:/kill: labels kept on BD-300 only)
  - BD-300.1 · forl-cardoracles-1-0s84 · 94 · G-CRUDE-01 and G-PS-06:M1 runs
  - BD-300.2 · forl-cardoracles-2-b5zd · 99 · G-PS-01 and G-PS-02 runs
  - BD-300.3 · forl-cardoracles-3-qwtn · 95 · G-PS-04 run and the KILL-PS-FCC-HB measurement

### WP-M1-03 (forl-wp-m1-03-1t3) · epic 102 lines (fork B)
- BD-123 · forl-tank-n3v3 · 158 · 3 children · split (chain .1 → .2 → .3; each on BD-054, BD-043, BD-046; extra edge BD-123.2 → BD-044 forl-vcf-dtu)
  - BD-123.1 · forl-tank-1-vd38 · 148 · tank farm, exact transfers
  - BD-123.2 · forl-tank-2-6a6e · 116 · movement ledger, `LedgerMovementEvent`, custody chain
  - BD-123.3 · forl-tank-3-chur · 92 · carrier messages and linefill
- BD-303 · forl-tankrec-3hwk · 158 · none · none (gate keys G-TANK-01, G-TANK-02, G-TANK-04, G-SUPPORT)
- BD-124 · forl-dr02-5774 · 95 · none · none
- BD-125 · forl-ledger-lkzl · 150 · none · none (gate key G-TANK-06)
- BD-304 · forl-emsrec-b02a · 141 · none · none (gate keys G-EMS-01, G-EMS-02)
- BD-282 · forl-c0freeze-w46w · 125 · none · none (status `deferred`, label `conditional:owner-ruling` kept)
- BD-126 · forl-faprep-9815 · 152 · 2 children · split (each on forl-ledger-lkzl, forl-store-tpn, forl-wire-fah, forl-runtime-22e; .2 on .1; gate/kill labels G-SUB-FA:M1, G-SUB-FA-RECON:M1, G-SUB-FA-PERF:M1, KILL-FA-01 on BD-126 only)
  - BD-126.1 · forl-faprep-1-lwd4 · 101 · outbox, `PostingSlot`, lease
  - BD-126.2 · forl-faprep-2-ptn8 · 96 · batch evidence and splitting

### WP-M1-15 (forl-wp-m1-15-t84) · epic 129 lines
- BD-354 · forl-labscaf-15vj · 208 · none · none
- BD-360 · forl-xt03-kow8 · 249 · none · none (gate bead, G-XT-03:M1; exit verdict rule observed)

## Plan inconsistencies (quoted) and handling

### WP-M1-01 and WP-M1-15 (lead elaborator)
1. **BD-109 acceptance cites an undefined item.** "Heavy, H₂ and aqueous regimes are labelled uncertified (P-15)." No
   P-15 is defined anywhere else in the plan text. Handling: the labelling is implemented per §55's region table and
   §14.11 ("Heavy, H₂ and aqueous regimes are `uncertified` and capped at `ModelledUncalibrated`"); the cell is kept
   verbatim and the gap is recorded in BD-109's open questions.
2. **PK-9 phase.** §54.8's case table marks "PK-9 promotion … | n/a" in the M0–M1 column, while the §66.2 G-SUB-PACK
   predicate says "one exercised consumer per promoted family … PK-9 requires the exact W-1 requirement report" and
   BD-327's acceptance says "Run M1's G-SUB-PACK fixture predicate and PK-9's exact W-1 report on each promoted
   family". Handling: the stricter bead acceptance is followed, so PK-9 runs on every family that becomes `Promoted` at
   M1 and the denominator is printed.
3. **G-XT-03:M1 verdict.** §70.17's bead row for BD-360 says "observed: recorded if available, never blocks (FE-04)",
   while the gate inventory row reads "M1 | G-XT-03:M1 | BD-360 | Pass". Handling: the observed rule (§70.2 rule 12;
   §66.10) governs the exit. Pass is the verdict the track's claim needs, and BD-213 observes the arm without
   requiring it.
4. **ORC-09's second value has no input vector.** "reproduce ORC-09 (CCI = 45.200 and 51.727)" appears in §14.10,
   §20.13, §54.9 and §66.10, but only the first input vector is stated ("ORC-09: D 0.85, T (215, 260, 310) → 45.2",
   §20.6). Handling: BD-360 takes the 51.727 vector from the ORC-09 registry row (BD-093). If the row has no pinned
   vector, the case is recorded `Indeterminate`, never fabricated.
5. **BD-360 has no route to a rigorous TVP.** §20.13 says "A rigorous equilibrium kernel feeds a protocol model", but
   BD-360's deps (BD-354, BD-123, BD-105) include no thermo bridge (BD-109). Handling: the M1 TVP is an
   intrinsic-property input (a fixture, or the §20.6 L2 rung when available). An edge to BD-109 is offered as
   Guidance and raised as a question.
6. **Late-sealed lab receipt has no refusal code.** "every prediction receipt is sealed before its result arrives" has
   no dedicated §60.9 code. Handling: it is treated as a gate failure. Guidance points to 510 `lookahead` (forl-observe)
   and marks this as not a plan requirement.
7. **BD-107 has no sourced incompatible crude pair.** The acceptance requires "a fixture blend of two crudes known to be
   incompatible", but the plan names no sourced pair. Handling: the fixture uses §15.6's TOY worked example (H: S_BN 60,
   I_N 40; P: S_BN 20, I_N 0) and keeps its TOY label. A Wiehe mixing oracle is a §15.6 candidate, not yet an ORC row.
8. **Editions are not named.** No edition ids for D5191, D4737, D613 or D6890 appear in the plan, yet BD-354 requires
   rows "with edition and domain". Handling: fixture editions are labelled as fixtures and production editions come
   from the user-supplied method source (OPEN-OWN-04). None is invented.
9. **Brief versus plan wording.** The brief lists "Appendix F (fixtures)", but the plan's Appendix F is the mathematics
   compendium and its fixtures sit in its subsections (F.10 for Wiehe, F.14 for fixtures). Handling: App. F
   subsections are cited by number. Not a plan defect.

### WP-M1-02 (fork A1)
10. **IntegrityFault exit code.** §16.2.2 says "IntegrityFault → exit 8", while §60.9 and §13.11 give exit 3 (Law) for
    101–103. Handling: BD-111 follows the §60.9 registry and records the conflict.
11. **Reformer L2 timing.** §14.12 says "`mths-n-v1` maps ship at M2–M3 with the first L2 reformer", and §13.4 has L2
    P/N/A "projected from `mths-n-v1`". BD-115 nevertheless ships the L2 Smith card at M1, and §70.5 lists it at M1.
    Handling: the M1 card runs on P/N/A lumps from fixtures or bin sub-accounts, without the MTHS map.
12. **O-12 and O-23 timing.** §64.7 puts ORC-12 and ORC-23 in "M2–M4 [R]", while G-PS-06 says "O-10, O-12, O-23, O-27
    and the G&H worked case pass exactly at M1". Handling: O-23 runs at M1 as a G-PS-06 subcase, and its row stays
    `Estimated` until two-source promotion.
13. **Reformer M1 truth card has no owner.** The reformer's M1 truth is "L1 severity-indexed" (§13.4, §16.2.8), but no
    bead owns that card. Handling: it is included in BD-115's scope and flagged.
14. **Gas plant and preheat train have no owner.** BD-112's title omits them, but §16.2.8's "CDU/VDU (with desalter and
    saturates gas plant)", §16.4's preheat train and §16.7's gas plant need them. Handling: they became BD-112.3 and
    BD-112.1.
15. **BD-116 lacks a forl-clock edge.** BD-116's acceptance requires "a cycle average used in an Ops season refuses
    109", but 109 is owned by `forl-clock` (BD-060) and BD-116 has no edge to it. Handling: no edge was added, the check
    sits behind a trait, and the question is raised.
16. **BD-309's planted defects.** BD-309's acceptance names "a planted sign error in the shear-removal term", but the
    G-INTEG-02 row names only "the unprojected integrator". Handling: both planted defects run. This is a gap, not a
    conflict.

### WP-M1-02 (fork A2)
17. **BD-300 lacks edges to BD-118 and BD-120.** G-PS-01's "Atom closure on 10⁵ random steps per reacting card" covers
    BD-118's combustion cards. G-PS-04's plant-wide arm (§17.15, §19.11, "every card on one `EnthalpyReference`")
    needs BD-120 and BD-118. BD-300's deps include neither. Handling: flagged, and no edge was added.
18. **ORC-11, -12 and -23 at M1.** §64.7 buckets ORC-12 and ORC-23 at M2–M4, yet G-PS-06 needs them "exact at M1", and
    ORC-11 still needs its two-source check. Handling: those arms record Indeterminate and the rows stay `Estimated`.
19. **H₂ header has no owner.** FE-28 lists H₂ among the M1 offsites, but BD-118's acceptance names no H₂ header.
    Handling: it is assigned to BD-117.1.
20. **BD-121 lacks a rulebook edge.** §60.3 gives forl-emissions deps "stream, qty, claim, basis, unitops", and BD-121
    depends only on BD-120. Yet `EmissionRecord.edition: RuleEditionId` needs RuleEdition data (BD-139). Handling: it
    loads fixture editions by id, refuses 812 on a missing parameter, and is flagged.
21. **Alkylation L0 basis.** The alkylation L0 basis is [U] ("RR6 does not say volume or mass"). Handling: BD-119
    refuses to load the card until it declares a basis.

### WP-M1-03 (fork B)
22. **G-TANK-03 has no producing edge.** BD-124's acceptance is G-TANK-03's predicate, but §66.9 lists G-TANK-03 as
    "TARGET, M2/M2′" and §70.17 assigns it to BD-330, whose deps exclude BD-124. Handling: BD-124 builds the fixture
    and verdict table only, and no edge was added.
23. **FA revision.** BD-126 and FD-13 pin "FA@47a8b993e9". §31.10 says "verified at 46e48c36102d, 2026-11-23", and
    §59.6, §62.6 and §64.5 cite `f32c64a610fc…`. Handling: all three are quoted, and the FD-13 pin and the admission
    receipt decide.
24. **KILL-FA-01 phase.** §31.10 lists "M3", while §67.2 says "M1–M3". Handling: it is decided at M1 per BD-126 and
    §67.2, with re-runs at M2 and M3.
25. **Freeze-boundary refusals have no code.** "a production write is refused" (BD-059, BD-125) and "a later schema
    change without a migration record is refused" (BD-282) name no FORL-REF code. Handling: the code is left to the
    registry. A Guidance line in BD-282 suggests exit 6.
26. **Volume stages.** BD-123 says "TOV/GOV/GSV/NSV", while §20.5's chain omits GOV. Handling: the §57 four
    `VolumeStage` states are kept.
27. **BD-282 owner crates.** BD-282's row names no owner crates beyond the WP's. Handling: forl-store is inferred as the
    first owner (`cargo test -p forl-store --test bd_282`) and labelled as inferred.
28. **G-TANK-02 and G-TANK-06 planted defects.** Their predicates name no planted defects, although §0.2 rule 4 requires
    them. Handling: candidate mutants are written under Guidance.
29. **G-EMS-02 per-season arm.** G-EMS-02 needs "a `ReportingGap` table per source class every season", while BD-304
    scopes it to the 10⁵-step fixture run. Handling: the per-season arm is recorded Pending until the runner exists.
30. **G-FA row versus §66.2.** §31.10's single G-FA row conflicts with §66.2's three-way P/R/F split. Handling: BD-126
    records three receipts and quotes both.

## Open questions for the lead
1. BD-109: what is "P-15" in the acceptance cell? Should the reference be corrected to a §55 or §14.11 anchor?
2. BD-327: confirm that PK-9 runs at M1 on every promoted fixture family, despite §54.8's "n/a" in the M0–M1 column.
3. BD-360: confirm that the observed rule overrides the §70.17 gate row's "Pass" for the M1 exit. Should BD-360 get an
   edge to BD-109 for a rigorous TVP? Should a late-sealed `PredictionReceipt` refuse with 510 or a new key?
4. ORC-09: where is the input vector for CCI = 51.727 pinned? Should BD-093's row carry it?
5. BD-107: should a sourced incompatible crude pair be registered, replacing the TOY §15.6 example as the acceptance
   fixture?
6. BD-116: add an edge to BD-060 (forl-clock) for the 109 Ops-season check?
7. BD-115: confirm that the L1 severity-indexed reformer truth card belongs here, and that the M1 L2 card runs without
   the `mths-n-v1` map.
8. 101–103 IntegrityFault exit: 3 (§60.9) or 8 (§16.2.2)?
9. ORC-12 and ORC-23 at M1: accept "Indeterminate, rows `Estimated`", or move their verification into BD-093?
10. BD-300: add edges to BD-118 and BD-120, or move G-PS-04's plant-wide arm to a bead that already depends on BD-120?
11. BD-121: add an edge to BD-139 (forl-rulebook)?
12. Confirm that the H₂ header belongs in BD-117.1.
13. Add an edge from BD-330 to BD-124 for G-TANK-03?
14. Which FORL-REF codes and exits should the pre-ruling production-write guard (BD-059, BD-125) and the post-freeze
    schema-change guard (BD-282) use?
15. Confirm the extra edge BD-123.2 → BD-044 (forl-vcf-dtu).
16. Confirm BD-282's owner crate (forl-store first).
17. Split children (BD-112.k) are reached by BD-300, BD-302 and BD-309 only through BD-112. Is that acceptable?
