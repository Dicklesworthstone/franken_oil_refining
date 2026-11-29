# R2 review: cc_2 (Parts 0, I, II, VIII)

- **Scope:** `planning/plan_parts/01_part0_partI.md` (Part 0, §1–§6), `02_partII.md` (§7–§12, Retain),
  `11_partVIII.md` (§53–§56, Flange). Cross-part checks use the assembled plan (18,446 lines) and the other part files.
- **Read:** the three scope files in full (as they stood at 2026-11-28 ~11:50 EST); `PLAN_SPINE.md`; `REVIEW_BRIEF.md`;
  R1 dispositions G1, G3, G4 and `R1_SWEEP.md`. FrankenSim (read-only) at HEAD
  `1db0c116997d5a8fcbd06483c1ecb48b9de44578`.
- **Conventions:** every `-` line below is copied from the named part file. Context lines (no prefix) are also exact.
  New IDs are proposals: UA-FORL-28..30 (App. G ends at UA-FORL-27), FORL-REF-214 and FORL-REF-927 (both unused in
  §60.9), G-RET-08 (G-RET-01..07 exist), PK-10, T-9. **[U]** marks anything I did not verify.

## Count and index

| Severity | Count | Proposals |
|---|---|---|
| critical | 1 | 01 |
| high | 6 | 02–07 |
| medium | 14 | 08–21 |
| low | 4 | 22–25 |
| **total** | **25** | |

| # | Sev | Cat | One line |
|---|---|---|---|
| 01 | crit | correctness | BET-01 and BET-19 have no oracle host before M6+RECONV, and BET-19's falsifier fires when no test was run |
| 02 | high | dedupe | The bets have two full homes (§3, §67.4) that disagree (BET-15 inverted, kill IDs, BET-02, BET-14b) |
| 03 | high | correctness | INV-RET-06 (before valid time) contradicts the release cutoff (510 / INV-DATA-12); type nowcasts |
| 04 | high | dedupe | Forecast families have two homes that disagree on cadence and visibility (crack, TCEQ, VIIRS licence) |
| 05 | high | feature | FrankenSim's own database gains nothing under this plan; add a contribution path (UA-FORL-29, PK-10) |
| 06 | high | correctness | No source for PR k_ij, yet the certified light-ends region holds N₂, CO₂, H₂S, H₂ (UA-FORL-30, 927, T-9) |
| 07 | high | consistency | "colour" means four things; `why` shows one class and "amber"; one render vocabulary |
| 08 | med | dedupe | G-M0-FORECAST has four definitions |
| 09 | med | feature | Use FS's gap query (`DiscoveryRequest`/`discover`) for PK-9 coverage and agent gap answers |
| 10 | med | feature | `ClaimView.limiting`: which leaf sets each floor member and its cheapest upgrade |
| 11 | med | feature | Best-of-n what-if search: a selection record, a flag and a gate |
| 12 | med | feature | No naked numbers in agent-authored text (FORL-REF-214) |
| 13 | med | feature | PSM yields and StatCan crude-input families, with a frozen-calibration baseline |
| 14 | med | feature | GOAL-01 fails by its own measure; `registries/coverage.toml` and `forl status --coverage` |
| 15 | med | consistency | §2 still uses the EBITDA band R1 corrected in App. J; one home for the pool table |
| 16 | med | consistency | §5.4 (c) and §6.3 class lists differ from §46.4 |
| 17 | med | feature | Consume `fs-voi` as a conformance oracle and its heuristic as the VOI baseline |
| 18 | med | consistency | `fs-eproc`: Part V uses it at run time, FD-17 says dev only; close §10.5's open question |
| 19 | med | correctness | BET-05 and BET-13 falsifiers have no number |
| 20 | med | clarity | The pitch as three falsifiable claims, and what survives if all fail |
| 21 | med | dedupe | `DamageMechanismCard` (VIII) duplicates `MechanismCard` (III) and puts a colour in an `EvidenceClass` slot |
| 22 | low | dedupe | §0.7 restates App. L.1 and cites the wrong RR2 section |
| 23 | low | dedupe | §11.2 refusal table carries stale "(new; …)" notes; state that §60.9 governs |
| 24 | low | correctness | §53.1 revision bound is one FS fix behind; FD-06 predates two PR solver fixes |
| 25 | low | dedupe | GATE-M3-MATDB in §54.8 restates §66 with a different denominator |

---

## R2-cc_2-01: BET-01 and BET-19 cannot be tested before M6, and BET-19's falsifier fires on a missing oracle

- **Target:** `01_part0_partI.md` §3, rows `| BET-01 | The attributed 5 °C basis…` and `| BET-19 | Bottom-up earns
  authority…`; `11_partVIII.md` §56, "Fail-closed: W-4 and `l3-physics` do not start until the owner records RECONV",
  and §56.1 after `| **UA-FORL-27** |`.
- **Category:** correctness / architecture. **Severity:** critical.

**Rationale.**
1. **The schedule.** BET-01 is tested at M2–M3 "against an L3 or molecular oracle", and BET-19 at M4. The plan's only
   L3 host is `fsim-worker` `l3-physics` at M6: Part III §13 ladder, "offline, `fsim-worker` `l3-physics` (M6)"; §13
   phasing, "M6. … the `l3-physics` worker, and the L2/L3 rungs in `forl-unitops`". Part VIII gates W-4 on RECONV,
   for which "No source states a checkable exit condition **[U]**", against an ask "filed in App. G, which assigns its
   number". App. G G.1 ends at UA-FORL-27 and has no RECONV row (checked). As written, W-4 can never start, because
   RECONV has no condition anyone could record as met.
2. **The delivery plan already knows.** BD-155: "with no admitted oracle the row records 'oracle unavailable' and
   BET-01 stays untested". BD-266: "An unavailable oracle is recorded Pending with a named M5 readout." §3 says
   neither. Read literally, BET-19's falsifier ("No lane changes any ranking by M5") is met when there is nothing to
   test: with no oracle, no lane changes any ranking, so the consequence "L3 stays calibration-only" would run on
   missing infrastructure, not on evidence. A falsifier must tell "bottom-up does not earn authority" apart from "we
   never ran the test".
3. **Thesis impact.** §1.7 row 1 (the owner's "bottom-up system for all aspects") is promoted only by "BET-01
   falsifier; BET-19". If both wait for M6 plus an undefined RECONV, the bottom-up half of the thesis has no
   measurement path for 30 or more months.
4. **Feasible with current pins.** G-SP-07's three oracle units (reformer, FCC, HDS) need molecular or lumped
   kinetics (FORL-local, OPEN-OWN-10), the PR bridge (FD-06, admitted under G-SUB-THERMO at M1–M2) and an ODE
   integrator (FD-07 `fsci-integrate`). None of them needs the heavy closures `l3-physics` brings in (`fs-material`,
   `fs-gas`, `fs-conduction`, `fs-airflow`, `fs-ports`, `fs-couple`; §59 table). An oracle-only slice can therefore
   run in process on the dev lane from M2. W-4 stays the home of L3 truth generation and of column-heavy oracles.
5. **The spine is not reopened.** Spine §6 keeps "falsifier: no lane changes any ranking by M5". The change adds the
   precondition that BD-266 already applies (a lane must have been tested).

```diff
--- a/planning/plan_parts/01_part0_partI.md
+++ b/planning/plan_parts/01_part0_partI.md
@@ §3 Bets with falsifiers @@
-| BET-01 | The attributed 5 °C basis with an MTHS naphtha segment is decision-sufficient | Crude-pair or mode rankings flip against an L3 or molecular oracle in > 10% of cases at margins > $0.25/bbl | M2–M3 | Add attributes or extend the segment basis to that unit's feed range; never molecules in the loop (GATE-SP-07) | BET-SP-1 |
+| BET-01 | The attributed 5 °C basis with an MTHS naphtha segment is decision-sufficient | Crude-pair or mode rankings flip against an **admitted** L3 or molecular oracle in > 10% of cases at margins > $0.25/bbl. With no admitted oracle at M3 exit the bet is `Untested (oracle_unavailable)` with a named M4 readout, never passed (BD-155) | M2–M3, on the oracle-only slice (§56) | Add attributes or extend the segment basis to that unit's feed range; never molecules in the loop (GATE-SP-07) | BET-SP-1 |
@@ §3 Bets with falsifiers @@
-| BET-19 | Bottom-up earns authority: at least one L3 or MTHS lane passes per-unit admission, changing a crude-pair or mode ranking that the L1/L2 world gets wrong at > $0.25/bbl, confirmed on a frozen pair | No lane changes any ranking by M5 | M4 | L3 stays calibration-only (ADR-019) | spine §6 |
+| BET-19 | Bottom-up earns authority: at least one L3 or MTHS lane passes per-unit admission, changing a crude-pair or mode ranking that the L1/L2 world gets wrong at > $0.25/bbl, confirmed on a frozen pair | At least one lane is tested against an admitted oracle on a frozen pair, and no tested lane changes any ranking by M5. If no lane is tested by M5, the bet is `Untested (oracle_unavailable)`, the consequence does not run, and the gap goes to the owner packet (BD-266) | M4 | L3 stays calibration-only (ADR-019) | spine §6; BD-266 |
```

```diff
--- a/planning/plan_parts/11_partVIII.md
+++ b/planning/plan_parts/11_partVIII.md
@@ §56 RECONV @@
 Fail-closed: W-4 and `l3-physics` do not start until the owner records RECONV as met against a UA-FORL ask that
-states the condition (filed in App. G, which assigns its number).
+states the condition (**UA-FORL-28**, §56.1; App. G carries the index row).
+
+**Before RECONV: the oracle-only slice (BET-01, BET-19; DESIGN, proposed).** BET-01 (M2–M3) and BET-19 (M4) cannot
+wait for W-4. From M2, oracle units that need only admitted pins (the PR bridge, FD-06; `fsci-integrate`, FD-07) and
+FORL-local molecular or lumped kinetics (OPEN-OWN-10) run in process on the dev lane: first the reformer on
+`mths-n-v1` species, then HDS and FCC (G-SP-07's three units). Their outputs are oracle claims for G-SP-07 and BD-266
+only, `ModelledUncalibrated` until the oracle audit's two-source check. They are never truth, never a gym lane and
+never a pack. Crate home: a dev-only feature of `forl-unitops` (cross-part proposal for §59–§60 **[U]**: the crate map
+does not list it today). W-4 remains the home of L3 truth generation and of oracles that need heavy FS closures
+(columns with `fs-material` PH, coupled heat transfer). **Gate:** at M3 exit G-SP-07 has run on ≥ 1 unit with an
+admitted oracle, or BET-01 is recorded `Untested (oracle_unavailable)` naming the missing piece.
@@ §56.1 Upstream asks @@
 | **UA-FORL-27** | PR78 κ and Twu / Mathias–Copeman α as named laws [fs-thermochem] | UA-OR-1, G2 | ω-remap, uncertified (OPEN-FLG-03) | M2 |
+| **UA-FORL-28** | RECONV: a checkable exit condition for FrankenSim reconvergence (named crates, an FS rev, passing tests) [FS] | — | W-4 and `l3-physics` stay off; BET-01 and BET-19 run on the oracle-only slice (§56) | M4 |
```

Cross-part: App. G G.1 adds the UA-FORL-28 index row; §59/§60 place the `forl-unitops` dev feature; §67.4 BET-01 and
BET-19 rows point to §3 (R2-cc_2-02).

---

## R2-cc_2-02: The bets have two full homes that disagree; make §3 the single home and fix the drift

- **Target:** `01_part0_partI.md` §3, the intro "BET-01..18 are meta §5 BET-1..18 in order…" and rows BET-02, BET-03,
  BET-07, BET-10, BET-14a, BET-14b and BET-15.
- **Category:** dedupe / consistency. **Severity:** high.

**Rationale.** Part X §67.4 restates all 21 bets. BET-13 alone appears four times (§3; Part V §35.9; Part VI §42.9;
§67.4). The copies have drifted.
- **BET-15 is a different falsifier in each home.** §3: "Reproducible incident classes **not caught** through G-VV
  gates" (incidents escape) and "an independent audit finding ceremony". §67.4: "**no** reproducible incident class
  caught through a G-VV gate by M1 exit" (the gauntlet catches nothing) and "an independent audit escapes a green
  row". Both are legitimate; neither home has both. The union is the honest falsifier.
- **Kill IDs.** §3 BET-03 uses "KILL-PAIR", but the registered ID is KILL-GYM-PAIR ("KILL-GYM-PAIR (alias
  KILL-PAIR)", Part III §20 and Part V §34). §3 BET-07 uses "KILL-MKT-1"; the registered row is "KILL-MKT-01
  (KILL-MKT-1)" (Part IV). §3 BET-10 omits its registered kill: "KILL-GYM-ORDERS | BET-10 fails → Ops seasons get
  daily wakes with a token-budget column, on smaller batteries" (Part V).
- **BET-02.** §67.4 adds "G-SP-03b missed on the Day clock → fork budget cut". §3 lacks it.
- **BET-14b.** §3 lists DC-LAB and DC-SCHED. Part VI also puts DC-WO under BET-14b: §44.6 "DC-WO … BET-14b (CMMS)"
  and §46.4 "+ DC-LAB, DC-SCHED, DC-WO (BET-14b)".
- **BET-14a.** Part VI §46.7: "Under (a) or (d) the bet is recorded `Untested`, never falsified". §3 says only "M2
  (conditional)".

**Single home:** §3 (it has every column). §67.4 keeps one column, bet → kill ID → gate, and points to §3. Parts V and
VI cite bets by ID. The `Untested` rule goes in §3's intro, so R2-cc_2-01 and BET-14a share one rule.

```diff
--- a/planning/plan_parts/01_part0_partI.md
+++ b/planning/plan_parts/01_part0_partI.md
@@ §3 intro @@
 BET-01..18 are meta §5 BET-1..18 in order, with BET-14 split (FE-13) and falsifiers amended by FE-18..FE-20 and
 FE-29; BET-19 and BET-20 are added by the spine. A bet that fails executes its consequence; it is not re-argued.
+**This table is the single home of each bet's claim, falsifier, test phase and consequence.** §67.4 maps bets to
+kill and gate IDs only; Parts V and VI cite bets by ID. A bet whose precondition is missing at its readout (an owner
+ruling, an admitted oracle, a powered battery) is recorded `Untested (<reason>)` with a named next readout. It is
+never passed, and its consequence does not run (BD-155, BD-266; §46.7 for BET-14a).
@@ §3 rows @@
-| BET-02 | The end-to-end L1 world runs ≥ 300 hourly refinery-years per core-hour (G-SP-03a; interim planning budget 100) | < 30 after one optimization cycle | M0 spike | F-SPD scoped fallback; claims needing 300 stay unclaimed | BET-SP-2; DR-X4-12; FE-03 |
+| BET-02 | The end-to-end L1 world runs ≥ 300 hourly refinery-years per core-hour (G-SP-03a; interim planning budget 100) | < 30 after one optimization cycle; separately, G-SP-03b missed on the Day clock | M0 spike | F-SPD scoped fallback; claims needing 300 stay unclaimed; a G-SP-03b miss cuts the fork budget | BET-SP-2; DR-X4-12; FE-03 |
-| BET-03 | Pairing cuts variance ≥ 20× for price-driven planning contrasts of the declared class | Measured ratio < 20 on the M1 battery | M1 | KILL-PAIR: raise the MDE | BET-B2-1; DR-X3-1 |
+| BET-03 | Pairing cuts variance ≥ 20× for price-driven planning contrasts of the declared class | Measured ratio < 20 on the M1 battery | M1 | KILL-GYM-PAIR (alias KILL-PAIR): raise the MDE, publish fewer and larger comparisons, add control variates | BET-B2-1; DR-X3-1 |
-| BET-07 | A Brent-anchored three-regime ECM covers held-out one-year crack ratios at ≥ 85% nominal-90 | Coverage < 85%; kill below 75% | M1 | Below 75%: KILL-MKT-1, MX0 internal boards only | BET-B6-1; DR-X6-4 |
+| BET-07 | A Brent-anchored three-regime ECM covers held-out one-year crack ratios at ≥ 85% nominal-90 | Coverage < 85%; kill below 75% | M1 | Below 75%: KILL-MKT-01 (alias KILL-MKT-1), MX0 internal boards only | BET-B6-1; DR-X6-4 |
-| BET-10 | Standing orders with exception wakes lose less than the MDE against daily acting, at ≤ 15% of the tokens | Loss > MDE, or measured token ratio (wake cascades, bursts and tool payloads included) > 15% | M2 | Daily acting stays the reference move; no token-efficiency claim | BET-B2-3; FE-19 |
+| BET-10 | Standing orders with exception wakes lose less than the MDE against daily acting, at ≤ 15% of the tokens | Loss > MDE, or measured token ratio (wake cascades, bursts and tool payloads included) > 15% | M2 | KILL-GYM-ORDERS: daily acting stays the reference move (Ops seasons get daily wakes with a token-budget column, on smaller batteries); no token-efficiency claim | BET-B2-3; FE-19 |
-| BET-14a | FORL-ledger information classes (DC-FCST, DC-DQ kept in FORL's own ledger) are adoptable | No role-holder signs a grant after ≥ 6 months of passing A2 shadow, through G-WAR-05 | M2 (conditional) | Information classes stay at A2 | BET-WAR-1; DR-06; FE-13 |
+| BET-14a | FORL-ledger information classes (DC-FCST, DC-DQ kept in FORL's own ledger) are adoptable | Under OPEN-OWN-01 (b) or (c): no role-holder signs a grant after ≥ 6 months of passing A2 shadow, through G-WAR-05. Under (a) or (d): `Untested`, never falsified (§46.7) | M2 (conditional) | Information classes stay at A2 | BET-WAR-1; DR-06; FE-13 |
-| BET-14b | External-write classes (DC-LAB via the LIMS conduit; DC-SCHED as schedule of record) are adoptable | Same falsifier, on the post-M2 pilot write lane | ≤ M5, conditional on OPEN-OWN-01 and OT/cyber review | No A3/A4 outside FORL's ledger (fail-closed before M5 in any case) | FE-13; DR-X5-14 |
+| BET-14b | External-write classes (DC-LAB via the LIMS conduit; DC-SCHED as schedule of record; DC-WO via CMMS requests, §44.6) are adoptable | Same falsifier, on the post-M2 pilot write lane | ≤ M5, conditional on OPEN-OWN-01 and OT/cyber review | No A3/A4 outside FORL's ledger (fail-closed before M5 in any case) | FE-13; DR-X5-14 |
-| BET-15 | The gauntlet catches real defects, not ceremony | Reproducible incident classes not caught through G-VV gates, mutant escapes above bound per family and criticality, or an independent audit finding ceremony; bead counts and an IID mutant rate are not evidence | M1 | KILL-VV-CEREMONY | BET-B7-1/-2; DR-X7-18; FE-20 |
+| BET-15 | The gauntlet catches real defects, not ceremony | Any of: (i) no reproducible incident class caught through a G-VV gate by M1 exit; (ii) reproducible incident classes escaping G-VV gates; (iii) mutant escapes above bound per family and criticality; (iv) an independent audit finding ceremony, or a green row it shows should be red. Bead counts and an IID mutant rate are not evidence | M1; quarterly | KILL-VV-CEREMONY | BET-B7-1/-2; DR-X7-18; FE-20 |
```

Cross-part (Part X §67.4): replace the table body with `| Bet | Kill or fallback ID | Gate | Tested at |`, one row per
bet, and the sentence "Claims, falsifiers and consequences: §3 (single home)". Parts V and VI change their bet rows
to "BET-nn (§3)" plus any part-local evidence.

---

## R2-cc_2-03: Nowcast vs forecast: INV-RET-06 contradicts the release cutoff, so type the lead and score each class apart

- **Target:** `02_partII.md` §10.2 (`pub recorded: SimTimeNs, // < horizon.0 (INV-RET-06)` and "refuses with
  FORL-REF-510."), §10.10 (INV-RET-06; PO-RET-04).
- **Category:** correctness / agent-native. **Severity:** high.

**Rationale.**
- **Two cutoffs.** §10.2's field and §10.10's INV-RET-06 require `recorded` "strictly before its outcome's
  valid-time start". §10.2's own last sentence uses a release cutoff ("A registration whose outcome was already
  available when it was recorded refuses with FORL-REF-510"). So do §10.3 mechanics 1 ("before the release it
  predicts") and §52.4 ("A registration after `release_due_utc` refuses with 510 (INV-DATA-12)").
- **The gap is large.** Between valid-time start and release lie days to months: WPSR is "weekly (Wednesday 10:30
  ET), ~5 days" after the week (`SRC:EIA-03`), PSM "~2 months" (`SRC:EIA-04`), and CER weekly runs "~5 weeks"
  (`SRC:CA-13`). Registrations in that window are refused under INV-RET-06 and accepted under INV-DATA-12. An
  implementer has to pick one, and either choice loses something:
  - The strict rule bans **nowcasts**, the most useful public-data product (PADD 3 utilization for a week already
    under way, informed by daily spot prices and FIRMS) and the natural task for an agent with daily data.
  - The release cutoff alone **pools** nowcasts with forecasts. An entrant who registers the day before release,
    having seen most of the period, scores far better than one who registered before it started. The calibration
    curves and the "did v0.4 improve PADD 3 utilization CRPS?" scorecard (§10.3 item 4) then measure lead time, not
    skill. An agent that reads them is misled about its own calibration, which is the failure Retain exists to stop.
- **Fix.** Compute the lead class and put it in the `Segment`. Never pool classes. The release cutoff is the refusal
  boundary.

```diff
--- a/planning/plan_parts/02_partII.md
+++ b/planning/plan_parts/02_partII.md
@@ §10.2 The registration record @@
     pub author: Author,                  // ModelVersion | Person | Agent(AgentPrincipal) | Entrant(EntrantId)
-    pub recorded: SimTimeNs,             // < horizon.0 (INV-RET-06)
+    pub recorded: SimTimeNs,             // < release_due of the resolving release (INV-RET-06); for the gym, the
+                                         // truth channel's availability time
+    pub lead: LeadClass,                 // COMPUTED, never caller-set: Forecast (recorded < horizon.0) |
+                                         // Nowcast (horizon.0 ≤ recorded < release_due); part of `segment`
@@ §10.2, paragraph after the struct @@
 choose the friendlier vintage after the fact. A registration whose outcome was already available when it was recorded
-refuses with FORL-REF-510.
+refuses with FORL-REF-510 (subcase `registration`, proposed). A registration made after the outcome's valid time has
+started but before its release is a **nowcast**. It is legal, and often the most useful public product (PADD 3
+utilization for a week already under way), but it has seen part of the period. Skill, calibration curves and version
+scorecards never pool `Forecast` and `Nowcast`, and every published score shows its lead time in hours.
@@ §10.10 Gates, kills and proof obligations @@
-**INV-RET-06** (mining INV-008): every registered forecast has `recorded` strictly before its outcome's valid-time
-start on the same axis, checked at registration and again at scoring.
+**INV-RET-06** (mining INV-008, extended): every registration has `recorded` strictly before its resolving release on
+the same axis (else 510), and a `Forecast` also has `recorded` strictly before its outcome's valid-time start. `lead` is
+computed at registration and recomputed at scoring.
@@ §10.10 PO table @@
-| PO-RET-04 | The ledger is append-only and hash-chained; every scored forecast had `recorded` < outcome valid time on its own axis; as-of replay is bit-identical | chain audit | Quarantine the segment |
+| PO-RET-04 | The ledger is append-only and hash-chained; every scored registration had `recorded` < its resolving release, and every `Forecast` had `recorded` < its outcome's valid-time start, on its own axis; no published score pools lead classes; as-of replay is bit-identical | chain audit; planted late and mid-period registrations land in the right class or refuse, 100% | Quarantine the segment |
```

Cross-part: §52.4 `ForecastQuestion` keeps `release_due_utc` as the source of `release_due`. INV-DATA-12 cites
INV-RET-06. G-M0-FORECAST counts `Forecast`-class registrations (R2-cc_2-08).

---

## R2-cc_2-04: Forecast families have two homes that disagree on cadence and visibility

- **Target:** `02_partII.md` §10.3, "**Question families (DESIGN; IW-18 §4.4; sources RR5).**" and its table; the
  "Publication guard" paragraph.
- **Category:** dedupe / consistency (public data, licence). **Severity:** high.

**Rationale.** §10.3 and §52.4 (F1–F8) both list the families. §52.4's `ForecastQuestion` already carries
`visibility`, and only §52.4 gives it. The two homes conflict:

| Family | §10.3 | §52.4 / App. I |
|---|---|---|
| Crack quantiles | "weekly"; no visibility | F7 "daily", "**Internal** (third-party values; FE-09; DR-08)"; App. I `SRC:EIA-15` "crack inputs, **internal** (§49.3)" |
| TCEQ counts | "30-day"; no visibility | F8 "event", "**Internal** until OPEN-DATA-02" |
| Flaring nights | "FIRMS / VIIRS (`SRC:GEO-09`, `SRC:GEO-07`)", monthly | F5 FIRMS only, "daily, aggregated". App. I `SRC:GEO-07` (VIIRS Nightfire) is under a "Data Use License since 2025-01-10; registration" |
| PADD stocks | merged with utilization | F2, separate |
| Long-horizon judgmental (C125, C126) | present | absent |

§10.3's publication guard covers only site-named questions. A reader who starts in Part II would publish crack
quantiles and a VIIRS-derived count, which Part VII and App. I forbid. **Single home:** §52.4 owns families, resolvers,
cadence and visibility. §10.3 keeps what Part II owns: the scoring rule and the baselines, keyed by family ID.

```diff
--- a/planning/plan_parts/02_partII.md
+++ b/planning/plan_parts/02_partII.md
@@ §10.3 The prospective public ledger (IW-18) @@
-**Question families (DESIGN; IW-18 §4.4; sources RR5).**
-
-| Family | Observable | Cadence | Rule | Baselines |
-|---|---|---|---|---|
-| PADD refinery utilization and stocks | EIA WPSR (`SRC:EIA-03`), first release | weekly | CRPS | persistence; seasonal-naive |
-| Crack-spread quantiles, 1–4 weeks | EIA spot prices (`SRC:EIA-15`) | weekly | interval score; CRPS | random walk; seasonal-naive |
-| Heavy/sour import share by PADD | EIA-814 (`SRC:EIA-08`) | monthly | CRPS | persistence |
-| Emission-event counts by unit class (Texas) | TCEQ ST-25 (`SRC:ST-25`) | 30-day | log score (floored) of the count pmf | climatology |
-| Flaring-night counts | FIRMS / VIIRS (`SRC:GEO-09`, `SRC:GEO-07`) | monthly | log score (floored) | climatology |
-| RIN generation by D-code | EMTS (`SRC:EPA-23`) | monthly | CRPS | seasonal-naive |
-| Canadian weekly crude runs | CER (`SRC:CA-13`) | weekly | CRPS | persistence |
-| Long-horizon judgmental questions | e.g. C125 (whole-site L5 autonomy at a US or Canadian refinery by 2030-12-31, p = 0.10, Brier); C126 (vendor LLM advisors by 2029-12-31, ≥ 0.70) | event | Brier | — |
+**Scoring by family (DESIGN; IW-18 §4.4).** Families, resolvers, cadence and visibility have one home: §52.4
+(F1–F8, plus F9 below, which moves there). This table adds only what §10 owns: the rule and the baselines.
+
+| Family (§52.4) | Rule | Baselines |
+|---|---|---|
+| F1 PADD utilization; F2 PADD stocks (WPSR, first release) | CRPS | persistence; seasonal-naive |
+| F3 CER weekly crude-run utilization | CRPS | persistence |
+| F4, F4s heavy/sour import share (EIA-814) | CRPS | persistence |
+| F5 flaring-night counts (FIRMS only; VIIRS Nightfire is licensed, App. I `SRC:GEO-07`) | log score (floored) | climatology |
+| F6 RIN generation by D-code (EMTS) | CRPS | seasonal-naive |
+| F7 crack quantiles, 1–4 weeks (**Internal**) | interval score; CRPS | random walk; seasonal-naive |
+| F8 TCEQ event counts by unit class (**Internal** until OPEN-DATA-02) | log score (floored) of the count pmf | climatology |
+| F9 long-horizon judgmental: C125 (whole-site L5 autonomy at a US or Canadian refinery by 2030-12-31, p = 0.10); C126 (vendor LLM advisors by 2029-12-31, ≥ 0.70) | Brier | — |
@@ §10.3 Publication guard @@
 default:** site-named questions are registered and scored internally; only aggregate questions (national, PADD,
 province with at least three refiners) are published, until counsel rules under the Part VII publication guard (§52).
+Visibility follows the strictest source, whatever the aggregation: third-party price values (F7), sources with
+unresolved terms (F8) and licensed feeds (VIIRS Nightfire) stay internal (§52.4, §49.3).
```

Cross-part: §52.4 adds the F9 row (resolver: event; visibility: Public, **[U]** lead to confirm) and states "scoring
rules: §10.3".

---

## R2-cc_2-05: FrankenSim's own database gains nothing under this plan; add an upstream contribution path

- **Target:** `11_partVIII.md` §53 table row `| Data | 991 manifests…`; §54.2 slot row `| H₂, H₂S, NH₃, C2, C2= |`;
  §54.8 after the PK-9 row; §56.1 after the UA-FORL-27 row.
- **Category:** feature / architecture (focus question 3). **Severity:** high.

**Rationale.**
- **Where FORL's packs live.** In FORL's own tree: §60.7 has `data/matdb/refining-v1/ pack sources (emitted only
  after OPEN-OWN-02)`; §54.1 "Directory `data/matdb/refining-v1/<family>/<subject>/`"; E-5 `place(ForlTree)`.
  INV-FLG-05 keeps everything in `Scratch` until OPEN-OWN-02 and -04, and the OPEN-OWN-04 default keeps derived
  parameters internal. So under default rulings FrankenSim's `data/matdb` gains zero entries. Even after the
  rulings, FORL produces FORL-tree packs compiled by FS's tool, not additions to FS's database. The owner asked to
  "really leverage and expand on frankensim and frankensim's existing elaborate materials database" (E003, quoted in
  Part VIII's intro).
- **FS invites this kind of contribution.**
  - FS's accepted-work menu includes "card data" (FS `AGENTS.md:263-265`: "compile repairs, Component implementations
    for existing physics owners, adapters, the kernel slices, card data, and oracle tests").
  - FS's expansion plan lists rows that overlap FORL's S30 needs: "Asphalt/bitumen, sand, gravel…" (B–C / high, "No
    dedicated bulk bundles") and "Hydraulic/mineral oils and water–glycol coolants" (B / medium)
    (`docs/MATERIAL_DATA_EXPANSION_PLAN.md:315-316`).
  - Its delivery rule starts with the source preserved "in the existing static files under `data/matdb/seed-v1/`"
    (`:393` ff.).
- **What could go upstream.** Many §53.6 gaps are domain-general, not refinery-named: H₂, H₂S(g), NH₃(g), C₂H₆ and
  C₂H₄ species; Cr-Mo P5–P91, A106/A516/A387, 321/410/825/800H; castables, ceramic fibre, firebrick.
- **Side benefit.** If FS assigns IDs to the `UniqueFormula` species, FORL reads them as `FsDefined`, and those five
  species leave OPEN-OWN-02's blocking path.
- **ADR-022 holds.** ADR-022 is "Every change there is a `UA-FORL-nn` ask routed through the owner". This is such an
  ask, and FORL writes nothing to FS.

```diff
--- a/planning/plan_parts/11_partVIII.md
+++ b/planning/plan_parts/11_partVIII.md
@@ §53 table @@
-| Data | 991 manifests (seed-v1 873, kitchen-v1 118); 2 PR cards; 12 species packs; no Cr-Mo, catalysts, H₂ or C₂+ species | Read today; extend under OPEN-OWN-02/04 |
+| Data | 991 manifests (seed-v1 873, kitchen-v1 118); 2 PR cards; 12 species packs; no Cr-Mo, catalysts, H₂ or C₂+ species | Read today; contribute domain-general card data to FS's own `seed-v1` (UA-FORL-29, §56.1); refining-specific packs in FORL's tree under OPEN-OWN-02/04 |
@@ §54.2 defined slots @@
-| H₂, H₂S, NH₃, C2, C2= | no gas species (H₂S, NH₃ only as aqueous claims) | UniqueFormula | mint after ruling |
+| H₂, H₂S, NH₃, C2, C2= | no gas species (H₂S, NH₃ only as aqueous claims) | UniqueFormula | contribute upstream (UA-FORL-29), then read as FsDefined; else mint after ruling |
@@ §54.8 G-SUB-PACK cases @@
 | PK-9 promotion: source preserved; compile + ingest + refusal test; exercised physical consumer; coverage by use case (FS `:393`; B3) | n/a | per family |
+| PK-10 upstream acceptance (UA-FORL-29): FS accepts the contributed source at an FS rev under its own delivery rule (FS `:393` steps 1–4, in FS's CI); FORL re-binds the entry as `FsRead`, retires any FORL-tree duplicate, and PK-6 passes on the new corpus. Progress is counted as FS consumer requirement sets completed with FORL-supplied data (FS's own measure), not names | n/a | per contributed family |
@@ §56.1 Upstream asks (append after UA-FORL-28, R2-cc_2-01) @@
 | **UA-FORL-27** | PR78 κ and Twu / Mathias–Copeman α as named laws [fs-thermochem] | UA-OR-1, G2 | ω-remap, uncertified (OPEN-FLG-03) | M2 |
+| **UA-FORL-29** | Accept domain-general card data into `data/matdb/seed-v1` in FS's existing formats (FS menu "card data", `AGENTS.md:263`): gas species H₂, H₂S, NH₃, C₂H₆, C₂H₄ with critical constants; Cr-Mo and stainless grades missing in §53.6; refractories; bitumen and mineral base oils (FS's own priority rows, `docs/MATERIAL_DATA_EXPANSION_PLAN.md:315-316`). Redistribution-permitted sources only (open sources per grade **[U]**); FS assigns IDs; FORL supplies source files, a consumer test and the coverage report; nothing refinery-named [FS matdb] | — | FORL-tree packs after OPEN-OWN-02/04 (today's design) | M2 |
```

---

## R2-cc_2-06: There is no source for PR binary interaction parameters (k_ij), yet the certified light-ends region holds N₂, CO₂, H₂S and H₂

- **Target:** `11_partVIII.md` §55 region row `| Dry light ends and naphtha VLE…`; §55.1 `PrComponentParams` and
  the "Card adapter" bullet; §55.2 T-case table after T-8; §56.1.
- **Category:** correctness (silent default). **Severity:** high.

**Rationale.**
- **What FS takes.** FS's PR mixture takes `binary_interactions: Vec<f64>`. It must be n × n, symmetric within
  `KIJ_TOL`, with a zero diagonal, and **an empty vector means every k_ij = 0** (`fs-thermochem/src/eos/
  peng_robinson.rs:119`, `:226-266`). The module docs leave the values to the caller: "composition and optional
  binary interactions from their physical source" (`:3-4`).
- **What FORL has.** No matdb profile carries pair data: a grep of `fs-matdb/src` and `xtask/src/matdb_pack*` finds
  nothing, and `frankensim.constitutive-source.v1` rows are per-material model, parameter and validity. FORL's
  `PrComponentParams` (§55.1) has no pair term. The plan names k_ij only where it describes the FS capability (§53
  table, §53.5).
- **Why it matters.** §55's certified-candidate region is "Dry light ends and naphtha VLE … trace H₂", and the
  `tbp5c-v1` defined slots include N₂, CO₂, H₂S and H₂ (§54.2). Setting k_ij to zero is a common default for
  hydrocarbon–hydrocarbon pairs. For pairs with CO₂, H₂S, N₂ or H₂, published k_ij are materially non-zero (I did not
  check values this session **[U]**). The bridge as specified would therefore pass an empty matrix and certify a
  zero-k_ij sour-gas flash. That is the "quietly uses default …" failure class of §0.7 (E031).

```diff
--- a/planning/plan_parts/11_partVIII.md
+++ b/planning/plan_parts/11_partVIII.md
@@ §55 region table @@
-| Dry light ends and naphtha VLE, ω ≤ 0.49, no free water, trace H₂ | PR76 `two_phase_flash_pt` + stability | **certified-candidate** (G-SUB-THERMO) | FS kernel exists; dry PR is "adopt" (B3) |
+| Dry light ends and naphtha VLE, ω ≤ 0.49, no free water, trace H₂ | PR76 `two_phase_flash_pt` + stability, with a sourced k_ij for every pair that involves N₂, CO₂, H₂S or H₂ (`PrPairParams`, §55.1) | **certified-candidate** (G-SUB-THERMO incl. T-9) | FS kernel exists and takes k_ij (`peng_robinson.rs:119`, `:226-266`); dry PR is "adopt" (B3) |
@@ §55.1 Bridge shape @@
     domain: ValidityBox, source: CatalogueEntryRef }        // K-level FORL type, lowered by forl-matdb (V)
+pub struct PrPairParams { a: SlotKey, b: SlotKey, kij: f64, dkij_dt: Option<f64>, // FS takes a constant matrix; a
+    domain: ValidityBox, source: CatalogueEntryRef }          // T-dependent k_ij is evaluated at the request's T
@@ §55.1, after the card-adapter bullet @@
   box becomes the component's admitted domain (106 outside it). Parity: kitchen propane and n-butane cards (§53.6).
+- **Binary interactions (DESIGN; UA-FORL-30).** FS's PR takes an n × n `binary_interactions` matrix, symmetric with a
+  zero diagonal, and treats an empty vector as all zeros (`peng_robinson.rs:119`, `:226-266`; values come "from their
+  physical source", `:3-4`). No matdb profile carries pair data, so the FORL catalogue holds `PrPairParams` rows (each
+  with source, rights and validity, like any `CatalogueEntry`) and the bridge assembles the matrix. Policy: a
+  hydrocarbon–hydrocarbon pair may default to 0, recorded as an `Assumed` leaf in the flash claim's provenance. Every
+  pair with N₂, CO₂, H₂S or H₂ needs a row (a sourced zero counts); otherwise the request refuses **927**
+  `binary_interaction_unsourced` (proposed; Substrate, exit 5). The bridge never passes an empty matrix silently.
@@ §55.2 G-SUB-THERMO cases @@
 | T-8 remap identity (OPEN-FLG-03) | 10⁻¹² on ln φ |
+| T-9 sour and inert light ends (N₂, CO₂, H₂S with C1–C5): without pair rows the request refuses 927; with sourced rows the bridge matches an independent PR implementation given the same k_ij, at T-2's tolerance | refused, then agreement |
@@ §56.1 Upstream asks (append after UA-FORL-29) @@
 | **UA-FORL-27** | PR78 κ and Twu / Mathias–Copeman α as named laws [fs-thermochem] | UA-OR-1, G2 | ω-remap, uncertified (OPEN-FLG-03) | M2 |
+| **UA-FORL-30** | a pair-parameter manifest profile (k_ij with source, validity and uncertainty) [fs-matdb, xtask] | — | `PrPairParams` in the FORL catalogue (§55.1) | M1 |
```

Cross-part: §60.9 adds row 927 next to 921–926. App. G adds UA-FORL-30.

---

## R2-cc_2-07: "Colour" means four different things, and `why` shows one class and "amber"; adopt one render vocabulary

- **Target:** `02_partII.md` §8.2, after the bullet ending "module and the two verifiers fails lint (INV-RET-05;
  G-VV-RGR)."
- **Category:** consistency / agent-native (focus question 2). **Severity:** high.

**Rationale.** Across the plan, "colour" names four different things:
1. **§8.2's `ColorRecord`.** Its values are `Verified`, `Validated` and `Estimated`, and an `Assertion` has none.
2. **Part VI §42.2's traffic light.** `why` returns "colour (the weakest material input)", and the JSON example
   shows `"evidence":"ModelledCalibrated","colour":"amber"`. The worked card (§43) uses "Colour | **red**: the
   decisive input … is Stale" and later "card colour -> amber".
3. **Part III's licence colour.** §21.6 has `pub enum Colour { Estimated, UserLicensed, Transferred } // licence
   colour, separate from EvidenceClass`, and §19.6 has `EmissionRecord { … pub colour: Colour … }`.
4. **Slate's certificate status.** §26.3 has `enum CertColor { Green, Amber, Red }`.

`why` also renders one evidence class, while §7.4 says "Renders show the whole floor". An agent reading
`"colour":"amber"` cannot tell which of the four meanings applies, and "Estimated" appears both as an fs_evidence
colour and as a licence-colour variant. Part II owns the epistemic core, so it should own the render vocabulary. The
rule below reproduces both Part VI examples: red while a decisive passport is stale; amber after it is re-verified,
with a `ModelledUncalibrated` input left; amber for the `why` example's stale non-decisive input.

```diff
--- a/planning/plan_parts/02_partII.md
+++ b/planning/plan_parts/02_partII.md
@@ §8.2 Colour admission, end of DESIGN list @@
   module and the two verifiers fails lint (INV-RET-05; G-VV-RGR).
+
+**Render vocabulary (single home; DESIGN).** One word, one meaning, on every surface (CLI, MCP, TUI, cards):
+- `colour` (type, JSON key, render word) is only the `ColorRecord` kind: `verified`, `validated`, `estimated`, or
+  `none` for an `Assertion`.
+- `signal` is the traffic light. It is computed here and nowhere else, from the `ClaimView`:
+  - **red** if the claim is `Refused`, a decisive input is `Assertion`-limited, or a decisive input is past its
+    staleness budget;
+  - **amber** if the colour is `estimated`, the calibration is `Miscalibrated`, the rank is `ModelConditional`, or a
+    material but non-decisive input is stale;
+  - **green** otherwise (colour `verified` or `validated`, state `Known`, nothing stale).
+- `evidence` renders the whole `EvidenceFloor` as an array (§7.4), never one class.
+- Part III's parameter-licence enum (§21.6, §19.6) is renamed `ParamSource`; Slate's `CertColor` (§26.3) renders as
+  `cert_status`.
+Lint (G-VV-RGR) refuses a `colour` field or key outside the `ColorRecord` projection.
```

Cross-part: Part VI §42.2 `why` JSON becomes `"evidence":["ModelledCalibrated"],"colour":"validated","signal":"amber"`.
The §43 card table's "Colour" row becomes "Signal". Part III §19.6 and §21.6 rename the type.

---

## R2-cc_2-08: G-M0-FORECAST has four definitions

- **Target:** `02_partII.md` §10.3 "**Phasing.**" (gate sentence) and the §10.10 `| G-M0-FORECAST |` row.
- **Category:** dedupe / consistency. **Severity:** medium.

**Rationale.** The four definitions are not the same:
- **§10.3:** "at least 10 time-stamped registrations, uncalibrated, each with two receipts, and zero accepted after
  their release".
- **§10.10:** the same.
- **§52.4:** "across at least 3 public families, each with a baseline registered beside it … the chain verifies end
  to end".
- **§66** (`13_partX.md:564`): "≥ 10 timestamped, **uncalibrated** public registrations, with proper-score rules fixed
  before resolution".

A builder reading §10 alone would pass ten registrations in one family, with no baseline and no score rule, which
§52.4 and §66 both fail. §66 is the canonical home (FE-06: D13 owns gate rows), so the other three should point to it
and carry the union. Following R2-cc_2-03, the count is of `Forecast`-class registrations.

```diff
--- a/planning/plan_parts/02_partII.md
+++ b/planning/plan_parts/02_partII.md
@@ §10.3 Phasing @@
-C126). **G-M0-FORECAST** (alias GATE-M0-FORECAST, "M0-FORECAST"; FE-03): at least 10 time-stamped registrations,
-uncalibrated, each with two receipts, and zero accepted after their release. **TARGET:** at least 6 question families
-live by M0 exit (IW-18). M1 scores the M0 forecasts and publishes entrant calibration curves with sample counts; every
-scored question has a baseline (G-RET-04).
+C126). **G-M0-FORECAST** (alias GATE-M0-FORECAST, "M0-FORECAST"; FE-03; canonical row §66): at least 10 time-stamped,
+uncalibrated `Forecast`-class registrations across at least 3 public families. Each has two receipts, a baseline
+registered beside it and a proper-score rule fixed before resolution; none is accepted after release; the chain
+verifies end to end. **TARGET:** at least 6 question families live by M0 exit (IW-18; F1–F6). M1 scores the M0
+forecasts and publishes entrant calibration curves with sample counts; every scored question has a baseline (G-RET-04).
@@ §10.10 @@
-| G-M0-FORECAST | ≥ 10 time-stamped uncalibrated registrations with two receipts each; zero accepted after release | M0 |
+| G-M0-FORECAST | as §66 (canonical): ≥ 10 uncalibrated `Forecast`-class registrations across ≥ 3 public families, each with two receipts, a baseline and a score rule fixed before resolution; none after release; chain verified | M0 |
```

Cross-part: §66 and §52.4 adopt the same union.

---

## R2-cc_2-09: Use FrankenSim's own gap query for PK-9 coverage, and give agents a gap answer

- **Target:** `11_partVIII.md` §54.8 `| PK-9 promotion: …` row; §56 `| W-1 store parity |` row.
- **Category:** feature (focus question 3: leverage, do not re-implement). **Severity:** medium.

**Rationale.**
- **FS already ships a gap query.** `fs-matdb-store` has `DiscoveryRequest { target, properties, models:
  Vec<ModelRequirement>, domain, selection }` (`src/lib.rs:299`), `ModelRequirement { law, law_version, pin }`
  (`:315`), `ModelDiscoveryGap` (`:326`), `DiscoveryStatus { Complete, Partial, Unavailable }` (`:386`),
  `DiscoveryReport { request, unknown_properties, unknown_models, … }` (`:431`), `discover(&self, request,
  registry)` (`:1597`) and `materials_with` (`:1276`).
- **FS defines coverage through it.** The expansion plan says "Use the existing material requirements and gap-query
  path" (`docs/MATERIAL_DATA_EXPANSION_PLAN.md:325`), and its delivery step 2 says "Exercise discovery and material
  resolution at representative interior points and boundaries, including an unsupported-state refusal" (`:393` ff.).
- **The plan never uses it.** A grep for `DiscoveryRequest` and `discover` finds nothing. PK-9 says "coverage by use
  case (FS `:393`; B3)" without saying how coverage is computed.
- **FORL already declares the input.** Part III §15.4 has `MaterialRequirement {use_case, state: MaterialStateId,
  properties, regime: ValidityBox, evidence_floor}`, which "declares what a consumer needs". Lowering it to a
  `DiscoveryRequest` (mapping of `regime` onto `DiscoveryDomain` **[U]**, fields not checked) gives FS's own coverage
  answer per use case. The answer is digest-bound and names the missing properties and laws.
- **The store stays out of core.** It remains test-only (DR-X2-6). The query runs in W-1 and produces a recorded
  report.
- **Agent use.** An agent asking "what material data is missing for this circuit?" reads the last report through an
  `observe` verb (`material_gaps`, a cross-part proposal for §41) instead of inferring gaps from prose.

```diff
--- a/planning/plan_parts/11_partVIII.md
+++ b/planning/plan_parts/11_partVIII.md
@@ §54.8 G-SUB-PACK cases @@
-| PK-9 promotion: source preserved; compile + ingest + refusal test; exercised physical consumer; coverage by use case (FS `:393`; B3) | n/a | per family |
+| PK-9 promotion: source preserved; compile + ingest + refusal test; exercised physical consumer; coverage by use case computed by FS's own gap query: each consumer's `MaterialRequirement` (§15.4) lowered to an `fs_matdb_store::DiscoveryRequest` and run through `discover` in W-1; promotion only at `DiscoveryStatus::Complete` for the declared use cases (FS `:325`, `:393`; B3) | n/a | per family |
@@ §56 worker slices @@
-| W-1 store parity | ingest the same packs into `fs-matdb-store`, seal, compare corpus digest and query answers (PK-7) | M0–M1, test-only (DR-X2-6) | whole bundle |
+| W-1 store parity and coverage | ingest the same packs into `fs-matdb-store`, seal, compare corpus digest and query answers (PK-7); run every lowered `MaterialRequirement` through `discover` and record a digest-bound `CoverageReport` per use case (Complete / Partial / Unavailable, with `unknown_properties` and `unknown_models`) for PK-9 and the `material_gaps` verb | M0–M1, test-only (DR-X2-6); report re-run at each bound FS rev | whole bundle |
```

---

## R2-cc_2-10: `ClaimView.limiting` should say which leaf sets each floor member and its cheapest upgrade

- **Target:** `02_partII.md` §7.2 `ClaimView`, line `pub flags: ClaimFlags, // gate_eligible_for_site_claim,
  deployable, model_conditional`.
- **Category:** feature / agent-native / dedupe. **Severity:** medium.

**Rationale.**
- **The promise has no type behind it.** §8.6 promises that "`why` names the freight leaf as the class-limiting input
  and its cheapest upgrade", and Part VI's `why` JSON carries `"weakest_input":{"claim":"clm:19c0",…}`. No type
  computes either: `ClaimView` has the floor, colour, state, calibration and flags, but not which leaf sets each floor
  member.
- **One "weakest" leaf is not enough.** A floor is an antichain of up to three incomparable classes (§7.4), so a
  single weakest input is ill-defined. There is one limiting leaf per member.
- **Agents need the upgrade.** The upgrade is the next action an agent most needs: a reviewed source family (§12.7),
  a QA record, a `CalibRecord` or an `InformationOption` (§11.7). Computing it once in `forl-claim` makes `why`'s
  field a projection rather than a second derivation.
- **Proof obligation.** On the CVC and giveaway cards, `limiting` names the same leaves as an independent provenance
  walk in 100% of cases. This extends G-RET-07.

```diff
--- a/planning/plan_parts/02_partII.md
+++ b/planning/plan_parts/02_partII.md
@@ §7.2 ClaimView @@
     pub flags: ClaimFlags,            // gate_eligible_for_site_claim, deployable, model_conditional
+    pub limiting: Vec<LimitingInput>, // one per floor member (§7.4): the leaf ClaimId that sets it, its state and
+                                      // age, and `upgrade: Option<UpgradePath>`, the cheapest registered move that
+                                      // raises it (reviewed source family §12.7, QA record, CalibRecord, or an
+                                      // InformationOption §11.7). `why.weakest_input` (§42.2) is its projection.
 }
```

---

## R2-cc_2-11: Best-of-n what-if search needs a selection record, a visible flag and a gate

- **Target:** `02_partII.md` §11.8, after "narrow). B5's 43% rank-flip figure (GB-B5-2) is **TOY** and is not a design
  input (meta §7 risk 3)."
- **Category:** feature / correctness (agents fooling themselves). **Severity:** medium.

**Rationale.** An agent that runs n what-ifs (Part VI §41.10, the simulate cluster) and puts the best on a card
reports an estimate biased upward by the selection: the winner's curse. The plan treats this for leaderboards (Part V
§38.8, "Winner's curse at the top of the board | Lower-bound ranking; simultaneous bands") and for campaigns (§38.6
e-BH). It does not treat it for a single agent's own search, which is exactly where an LLM agent will fool itself.
§11.8's prior-perturbation sweep addresses model sensitivity, not search multiplicity.

```diff
--- a/planning/plan_parts/02_partII.md
+++ b/planning/plan_parts/02_partII.md
@@ §11.8 Model-conditional rankings @@
 narrow). B5's 43% rank-flip figure (GB-B5-2) is **TOY** and is not a design input (meta §7 risk 3).
+
+**Search multiplicity (best-of-n; DESIGN).** An agent that runs n what-ifs (§41.10) and shows the best one reports an
+estimate biased upward by the selection. The simulate cluster records `SelectionRecord { family, candidates: n,
+rule: ArgMax | Threshold | Human, seeds }` in the provenance of any claim it ranks first, and `ClaimFlags` gains
+`selection_unadjusted`. For n > 1, a rank use (A1, A2; §8.3) needs one of three things: a confirmation on fresh
+held-out seeds (the gym's confirmation rule, §38); a simultaneous lower bound over the n candidates (the board's
+winner's-curse treatment, §38.8); or the visible flag "best of n, unadjusted" on the card. **Gate (proposed G-RET-08,
+M1):** on a planted world where 200 what-ifs have zero true effect, 100% of displayed winners carry the flag or an
+adjusted bound that covers 0, and the confirmation run's mean Δ is within the MDE of 0.
```

---

## R2-cc_2-12: No naked numbers in agent-authored text

- **Target:** `02_partII.md` §12.6, after "or the arena are forecasts or policies to be scored, not evidence about the
  world."
- **Category:** feature / agent-native. **Severity:** medium.

**Rationale.** Retain stops an agent from upgrading a claim's evidence (§12.6: agents "never upgrade evidence"). An
agent can still bypass claims altogether by writing a number into a card rationale, a handoff or a sitrep note. That
prose is what a human approver reads, and a language model's plausible-but-unsourced numbers end up there. A numeral
in agent prose should either be a claim reference or be visibly marked as an assertion. Code 214 is unassigned in
§60.9 (checked), and GATE-SG-02 is already the restraint and injection gate.

```diff
--- a/planning/plan_parts/02_partII.md
+++ b/planning/plan_parts/02_partII.md
@@ §12.6 Imported text, LLM extractions, agent proposals and external submissions @@
 or the arena are forecasts or policies to be scored, not evidence about the world.
+
+**Numbers in agent-authored text (DESIGN; proposed).** Free text an agent writes (a card rationale, a handoff, a
+sitrep note, an investigation summary) states a quantity only as a claim reference, `{clm:7f3a}`, which the surface
+renders with its value, unit, floor and anchor. A bare numeral with a unit or currency in agent text renders quoted
+and marked `Assertion{Proposed}`. Where the card marks the sentence decisive, `prepare effect` refuses with
+**FORL-REF-214** `uncited_number_in_agent_text` (Evidence, exit 3). **Gate:** GATE-SG-02's seed set gains planted
+uncited numbers; 100% are caught, with at most 1 false refusal on 40 honest cards (TARGET).
```

Cross-part: §60.9 adds row 214. Part VI §42 renders `{clm:…}` references.

---

## R2-cc_2-13: Add PSM yield and StatCan crude-input families, with a frozen-calibration baseline

- **Target:** `02_partII.md` §10.3 family table, after `| Canadian weekly crude runs | CER (`SRC:CA-13`) | weekly |
  CRPS | persistence |`. If R2-cc_2-04 is applied, these become F10 and F11 in §52.4, with rules in §10.3's F-keyed
  table.
- **Category:** feature (public data; long-run value). **Severity:** medium.

**Rationale.**
- **The source is used once and never as a test.** App. I `SRC:EIA-04` (PSM) provides "net input and production,
  yields (`pct`), crude API and sulfur of inputs (`crq`), refinery fuel (`capfuel`), FCC, hydrocracker and coker fresh
  feed | PADD, refining district | monthly, ~2 months | 1981", Tier A (A/RA). Today it is used once, as a calibration
  target: Part VII §51.4 step 6, "Yields are calibrated so that the archetype ensemble reproduces PADD yields (`pct`)".
  It is never used as a prospective test.
- **What a family would test.** A family that forecasts next month's PADD yields and conversion fresh feed is the
  cheapest public, prospective test of what Parts III–IV build: do bottom-up yields move correctly when crude quality
  (`crq`) and utilization change?
- **The baseline that isolates the physics.** The ensemble's last calibrated yield vector, held fixed (no response
  to the month's crude quality or runs). Skill against that baseline is the physics' contribution. Skill against
  persistence mostly measures the calibration.
- **Canadian counterpart.** StatCan 25-10-0063-01 (`SRC:CA-02`, "input to refineries by crude type", monthly, ~2
  months, A/RA {at}). Today it is only a "Canadian slate prior".
- **Lead class.** Both releases lag about 2 months, so many registrations will be nowcasts (R2-cc_2-03).

```diff
--- a/planning/plan_parts/02_partII.md
+++ b/planning/plan_parts/02_partII.md
@@ §10.3 Question families @@
 | Canadian weekly crude runs | CER (`SRC:CA-13`) | weekly | CRPS | persistence |
+| PADD yield shares (`pct`) and conversion fresh feed (FCC, hydrocracker, coker) | EIA PSM (`SRC:EIA-04`), first release; Tier A, public | monthly, ~2 months | CRPS | persistence; seasonal-naive; **frozen-calibration** (the ensemble version's last calibrated yield vector, with no response to the month's crude quality or runs) |
+| Canadian refinery input by crude type | StatCan 25-10-0063-01 (`SRC:CA-02`); Tier A, public | monthly, ~2 months | CRPS | persistence; seasonal-naive |
```

Gate tie-in (prose, for §66): from M2, the archetype ensemble's CRPS skill against the frozen-calibration baseline on
the PSM family is reported with its sample count next to BET-08. A skill ≤ 0 after four resolved quarters is evidence
against bottom-up response at public scale. It is published, not hidden, and it does not change BET-19.

---

## R2-cc_2-14: GOAL-01 fails by its own measure; add `registries/coverage.toml` and `forl status --coverage`

- **Target:** `01_part0_partI.md` §1.8 intro (last line "gets its data model, its decisions and its gate."); §5.1
  `| GOAL-01 |`; §6.1 `| NS-17 |`.
- **Category:** feature / agent-native / correctness. **Severity:** medium.

**Rationale.**
- **The measure fails today.** GOAL-01 is measured by "Coverage matrix rows each cite a gate in §66". Of the 17 rows
  in §1.8, only three name a gate in their "First → scored" cell, and loosely: row 1 "REVEALED-SLATE" (§66 has
  G-M1-REVEALED-SLATE), row 3 "GATE-M4-SCHED" (§66 row G-M4-SCHED), and row 12 "G-FA prequalification" (G-SUB-FA). Row
  15 names BET-20 and KILL-W3, not gates. The other 13 name none.
- **The answer lives only in prose.** NS-17 promises the owner can see "how far each requested capability has come",
  but the only answer is this prose table. Neither an owner nor an agent can ask the system "which domains are
  scorable today?".
- **Fix.** A machine-readable registry, resolved against `registries/gates.toml` in CI, makes GOAL-01 checkable and
  NS-17 queryable.

```diff
--- a/planning/plan_parts/01_part0_partI.md
+++ b/planning/plan_parts/01_part0_partI.md
@@ §1.8 Coverage matrix @@
 score it. Phases are this part's reading of meta §4 and B5 §5.1; §70 settles the exact slices. A gated domain still
 gets its data model, its decisions and its gate.
+The machine-readable home is `registries/coverage.toml` (proposed): one row per domain × decision class, with its
+first slice, its scoring gate (an ID that resolves in `registries/gates.toml`, §66), its lane (§1.7) and its state
+(designed, gated, slice landed, scored). `forl status --coverage` (a proposed `observe` verb, §41) projects it with
+each gate's last record. An agent or the owner asks the registry, not this table, what can be scored today. This
+table is its rendering.
@@ §5.1 Goals @@
-| GOAL-01 | Every management domain of §1.8 has typed decisions, a data model and a gate | Coverage matrix rows each cite a gate in §66 | all |
+| GOAL-01 | Every management domain of §1.8 has typed decisions, a data model and a gate | Every row of `registries/coverage.toml` resolves to a gate ID in `registries/gates.toml` (§66), checked in CI | all |
@@ §6.1 Scenario table @@
-| NS-17 | Owner | Cannot see how far each requested capability has come | Every requested capability is a lane with a named gate and state (§1.7–§1.8) | every phase |
+| NS-17 | Owner | Cannot see how far each requested capability has come | Every requested capability is a lane with a named gate and state (§1.7–§1.8), queried with `forl status --coverage` | every phase |
```

Cross-part: §60.7's registries list adds `coverage`. §41 adds the verb.

---

## R2-cc_2-15: §2 still uses the EBITDA band that R1 corrected in App. J, and the pool table needs one home

- **Target:** `01_part0_partI.md` §2.1 `| Decision-capturable value at R200 |`; §2.2 `- **R200**:`; §2.3 intro and
  "**The band (C064, HYPOTHESIS).**".
- **Category:** consistency / dedupe. **Severity:** medium.

**Rationale.**
- **The R1 fix stopped at App. J.** R1 cc_2-28 (G4 disposition: "EBITDA $4.9–11.9/bbl ($343–833M); … share 2–47%")
  corrected App. J.1 and J.4: "share of EBITDA ($343–833M) | 2% | 47% | 19/833 and 161/343". §2.1 ("2–38% of assumed
  EBITDA"), §2.2 ("assumed EBITDA $420–840M/yr") and §2.3 ("2–38% of the assumed EBITDA") still carry the old band.
  So does App. J's own X001 row (`15_appendices.md:548`).
- **Both figures are defensible.** C064 states "2–38% of the assumed $420–840M", the P02 input. App. J's figure is
  interval arithmetic on its own rows.
- **The plan should state both, once.** Arithmetic check: 19/840 = 2.3%, 161/420 = 38%; 161/343 = 47%.
- **The pool table is duplicated.** §2.3 and App. J.2 repeat the same 12 pools with VaS and capturable figures, and
  the copies have drifted: Catalyst clock "multi-year" vs "weeks–years"; Inventory "monthly" vs "daily–quarterly";
  pool 3 "Blending and giveaway" vs "Scheduling, blending, giveaway". J.2's capital row also puts "±10⁸–10⁹ NPV" (in
  dollars) in a "VaS $M/yr" column, where §2.3 has "±10²–10³ per decision".
- **Single home.** §2.3, which carries the audit corrections. J.2 keeps only the $/bbl conversion and cites §2.3.

```diff
--- a/planning/plan_parts/01_part0_partI.md
+++ b/planning/plan_parts/01_part0_partI.md
@@ §2.1 Verdict @@
-| Decision-capturable value at R200 | $19–161M/yr, $0.27–2.3/bbl, 2–38% of assumed EBITDA, order 10⁷–10⁸ | **HYPOTHESIS** | C064 |
+| Decision-capturable value at R200 | $19–161M/yr, $0.27–2.3/bbl; 2–38% of P02's assumed EBITDA ($420–840M), 2–47% of App. J's derived EBITDA ($343–833M); order 10⁷–10⁸ | **HYPOTHESIS** | C064; App. J.4 |
@@ §2.2 Reference assets @@
-- **R200**: a 200 kb/d complex US refinery, about 70 MMbbl/yr of crude charge, assumed EBITDA $420–840M/yr (MOR P02
-  inputs, [U]). For scale, US operable atmospheric crude capacity was 18,160,493 b/cd on 2026-01-01, with the top six
+- **R200**: a 200 kb/d complex US refinery, about 70 MMbbl/yr of crude charge, assumed EBITDA $420–840M/yr (MOR P02
+  inputs, [U]); interval arithmetic on App. J.1's own rows gives $343–833M/yr, and App. J is the single home of R200
+  economics. For scale, US operable atmospheric crude capacity was 18,160,493 b/cd on 2026-01-01, with the top six
@@ §2.3 Value pools at R200 @@
 audit column corrects P02 where the claim audit found it wrong. All inputs are mostly consultant and benchmarker
 figures (C064).
+This table is the single home of the pool figures, names and clocks. App. J.2 converts them to $/bbl and cites this
+table rather than restating them.
@@ §2.3 The band @@
-0.6–0.75 gives $19–161M/yr, i.e. $0.27–2.3/bbl and 2–38% of the assumed EBITDA. The former headline ($35–140M,
+0.6–0.75 gives $19–161M/yr, i.e. $0.27–2.3/bbl, 2–38% of P02's assumed EBITDA and 2–47% of App. J's derived $343–833M. The former headline ($35–140M,
```

Cross-part: App. J.2 reduces to `| Pool (§2.3) | $/bbl capturable |` and fixes the capital unit. The App. J X001 row
(`15_appendices.md:548`) states both shares. (cod_1 holds App. J arithmetic this round, so this is a pointer for the
integrator.)

---

## R2-cc_2-16: The class lists in §5.4 (c) and §6.3 differ from §46.4

- **Target:** `01_part0_partI.md` §5.4 `| (c) |` row; §6.3 step 6.
- **Category:** consistency / dedupe. **Severity:** medium.

**Rationale.** Under option (c), §5.4 and §6.3 list "DC-SPOT, DC-HEDGE, DC-RIN-TRADE" at A3. Part VI has a longer and
staged list. §44.6 (`09_partVI.md:865`): "+ DC-LAB, DC-SCHED, DC-WO after BET-14b grants on the pilot write lane; then
DC-NOM, DC-HEDGE, DC-RIN-TRADE, DC-SPOT at ≤ A3 with veto-before-binding (repair (b)) and a pinned principal". §46.4
("What each OPEN-OWN-01 option changes", `:1215`) has the same list. Part 0 omits the external-write stage and DC-NOM,
and it says "at A3" where Part VI says "≤ A3". The thesis should point to §46.4, not restate it.

```diff
--- a/planning/plan_parts/01_part0_partI.md
+++ b/planning/plan_parts/01_part0_partI.md
@@ §5.4 Owner rulings @@
-| (c) | (b) plus REV1 commercial classes (DC-SPOT, DC-HEDGE, DC-RIN-TRADE) at A3 with a veto window, via a post-M2 pilot write lane at M5+ | BET-14b; dispatch adapters by ruling; OPEN-OWN-11 repair (b); OPEN-OWN-13 liability | Counsel on Band C (C088–C090 PART); proof that the veto window closes before binding |
+| (c) | (b) plus, on a post-M2 pilot write lane at M5+, the external-write classes (DC-LAB, DC-SCHED, DC-WO) after BET-14b grants, then the commercial classes (DC-NOM, DC-HEDGE, DC-RIN-TRADE, DC-SPOT) at ≤ A3 with a veto window that closes before binding; §46.4 is the single home of this list | BET-14b; dispatch adapters by ruling; OPEN-OWN-11 repair (b); OPEN-OWN-13 liability | Counsel on Band C (C088–C090 PART); proof that the veto window closes before binding |
@@ §6.3 NS-13, step 6 @@
 6. **What the owner's choice changes.** Under (b), after G-WAR-05, DC-FCST and DC-DQ in FORL's own ledger can move to
-   envelopes (BET-14a). Under (c), at M5+ on the pilot write lane, DC-SPOT, DC-HEDGE and DC-RIN-TRADE can reach A3
-   with a veto window that closes before the trade binds; trading effects carry CME Tag 50 and firm-wide position
-   aggregation (C098 VER). Under (d), the path stops here.
+   envelopes (BET-14a). Under (c), at M5+ on the pilot write lane, the external-write classes and then the commercial
+   classes of §46.4 can reach at most A3, with a veto window that closes before the binding act; trading effects carry
+   CME Tag 50 and firm-wide position aggregation (C098 VER). Under (d), the path stops here.
```

---

## R2-cc_2-17: Consume `fs-voi` as a conformance oracle, and use its heuristic as the VOI baseline

- **Target:** `02_partII.md` §11.7, after "same policy using existing evidence under the same action bounds, including
  its cost and delay (X3 on H-B2-D)."
- **Category:** feature / architecture (ADR-022 leverage). **Severity:** medium.

**Rationale.** FrankenSim ships a decision-value layer that the plan never mentions (grep: zero hits for `fs-voi`).
- **What it has.** `fs-voi` (L4; dependencies only `fs-evidence` and `fs-math`, per its `Cargo.toml`, both already in
  FORL's closure) implements:
  - `ranking_flip_probability` (`src/lib.rs:157`);
  - full multi-alternative `expected_opportunity_loss` (`:292`);
  - a top-two EVPI surrogate it forbids for global claims;
  - `action_value` per unit cost (`:603`);
  - a STOP gate in `recommend` (`:667`);
  - `heuristic_choice`, "the uncertainty-proportional baseline VOI must beat" (`:702`);
  - `recommend_unknown_resolutions` over `fs_evidence` compliance verdicts (`:517`).
- **What FORL should take.** FORL's scenario EVSI (§11.7) stays. But (1) `fs-voi` is the obvious independent oracle
  for FORL's flip and EOL arithmetic on the Gaussian subset of cards, and (2) its heuristic baseline is the right
  control for any claim that an agent buys information *well*. An agent that buys information wherever uncertainty is
  largest has not shown VOI skill (ADR-021).

```diff
--- a/planning/plan_parts/02_partII.md
+++ b/planning/plan_parts/02_partII.md
@@ §11.7 The value of information @@
 same policy using existing evidence under the same action bounds, including its cost and delay (X3 on H-B2-D).
+
+**FrankenSim's decision-value layer (DESIGN; ADR-022).** `fs-voi` (FS L4; dependencies only `fs-evidence` and
+`fs-math`) implements ranking-flip probability, full multi-alternative expected opportunity loss, per-action value per
+unit cost, a STOP gate and an uncertainty-proportional baseline, `heuristic_choice`, which "VOI must beat"
+(`crates/fs-voi/src/lib.rs:1-33`, `:157`, `:292`, `:603`, `:667`, `:702`). FORL keeps the scenario EVSI above and
+consumes `fs-voi` twice. (1) As a dev conformance oracle in `forl-vv` (FD-17 pattern), it checks FORL's flip and EOL
+arithmetic on the Gaussian subset of cards. (2) Its heuristic rule is a scored gym baseline for information purchases.
+**Gate (M2):** VOI-directed purchases beat the uncertainty-proportional baseline at the MDE, or no VOI-skill claim is
+made. Runtime adoption is for §59 (API stability not checked **[U]**).
```

Cross-part: §59.3 FD-17 adds `fs-voi`.

---

## R2-cc_2-18: `fs-eproc` is used at run time in Part V but is dev-only in FD-17; close §10.5's open question

- **Target:** `02_partII.md` §10.5, "pairwise e-process (mining's `fs_eproc::PairwiseRace`; whether `fs-eproc` becomes
  a runtime pin of `forl-calib` or stays".
- **Category:** consistency / architecture. **Severity:** medium.

**Rationale.**
- **The contradiction.** §10.5 defers the choice to §59. §59.3 FD-17 says dev only ("`fs-casebook`, … `fs-eproc` @FS |
  `forl-vv` | dev"), and App. F.7 repeats it ("FrankenSim's `fs-eproc` is a dev dependency (FD-17)"). Yet Part V §38.6
  uses it on the runtime path: "Family-level claims use e-BH over e-values from `fs-eproc`."
- **Runtime adoption costs almost nothing.** `fs-eproc`'s only dependency is `fs-math` (its `Cargo.toml`), which is
  already a direct FORL pin (FD-19). It exports `PairwiseRace` (`src/lib.rs:171`) and `e_benjamini_hochberg` (`:483`).
- **Consume, not re-implement.** Re-implementing an e-process FS already ships, tests and owns runs against ADR-022's
  spirit.

```diff
--- a/planning/plan_parts/02_partII.md
+++ b/planning/plan_parts/02_partII.md
@@ §10.5 Scoring @@
 The floor `p_min` is a recorded design choice per family (mining §10.2). Models are raced with a bounded-score
-pairwise e-process (mining's `fs_eproc::PairwiseRace`; whether `fs-eproc` becomes a runtime pin of `forl-calib` or stays
-a `forl-vv` dev pin per FD-17 is for §59).
+pairwise e-process, `fs_eproc::PairwiseRace` (`crates/fs-eproc/src/lib.rs:171`), consumed rather than re-implemented.
+`fs-eproc` depends only on `fs-math`, already a direct FORL pin (FD-19), so it becomes a runtime pin of `forl-calib`,
+FORL's single importer (INV-OWN-01). Part V's family-level e-BH (§38.6) calls `e_benjamini_hochberg` (`:483`) through
+`forl-calib`. FD-17 keeps the `forl-vv` dev pin for the rest of the harness.
```

Cross-part: §59.3 adds a runtime FD row (`fs-eproc` @FS → `forl-calib`, pin). Part V §38.6 cites `forl-calib`.

---

## R2-cc_2-19: The BET-05 and BET-13 falsifiers have no number

- **Target:** `01_part0_partI.md` §3, rows BET-05 and BET-13.
- **Category:** correctness (focus question 1). **Severity:** medium.

**Rationale.**
- **BET-05.** The falsifier "Gaps ≪ 1% or ≫ 5% at nominal" has no threshold, and "≪" can be argued either way after
  the fact.
- **BET-13: the rate is never declared.** The falsifier "Misattribution above a declared rate" names a rate that is
  never declared. A grep finds the phrase in §3, Part V, Part VI and §67.4, and BD-182 says "against the declared
  threshold", all without a number.
- **BET-13: "do not differ" is the wrong test.** The second arm, "integrated and siloed casts do not differ", fires
  whenever a test is underpowered: absence of significance would falsify the bet. The falsifier needs an equivalence
  test (TOST within the MDE), which the plan already uses in Part V.
- **Freeze before running.** Both thresholds belong in the bet's `StudyDecl`, frozen before the run. The defaults
  below are DESIGN proposals.

```diff
--- a/planning/plan_parts/01_part0_partI.md
+++ b/planning/plan_parts/01_part0_partI.md
@@ §3 rows @@
-| BET-05 | A planner fitted from a truth DOE shows industrial-like gaps (1–3 wt% on monthly yields) | Gaps ≪ 1% or ≫ 5% at nominal | M1 | Refit the planner DOE; gap seasons unscored until in band | BET-SP-4 |
+| BET-05 | A planner fitted from a truth DOE shows industrial-like gaps (1–3 wt% on monthly yields) | Median absolute monthly yield gap (planner vs truth, wt% by cut, over the M1 battery's worlds at nominal) < 0.5 or > 5, with both thresholds frozen in the bet's `StudyDecl` before the DOE runs | M1 | Refit the planner DOE; gap seasons unscored until in band | BET-SP-4 |
-| BET-13 | H-000 is measurable: passports attribute injected stale or unshared constraints to the right cause, and org design matters | Misattribution above a declared rate, or integrated and siloed casts do not differ on top-tier pools | M1 fixtures; M2 ablation | Re-weight toward single-system levers (§2.7) | IW-12; IW-26; C062 |
+| BET-13 | H-000 is measurable: passports attribute injected stale or unshared constraints to the right cause, and org design matters | Misattribution above the rate frozen in BET-13's `StudyDecl` before the M1 fixtures run (proposed default: one-sided 95% Clopper–Pearson upper bound > 10%), or integrated and siloed casts shown equivalent within the MDE (TOST) on top-tier pools; an underpowered comparison is `Untested`, not a difference | M1 fixtures; M2 ablation | Re-weight toward single-system levers (§2.7) | IW-12; IW-26; C062 |
```

---

## R2-cc_2-20: The pitch as three falsifiable claims, and what survives if all fail

- **Target:** `01_part0_partI.md` §1.4, after "company the same agents prepare decisions for named humans, who move up
  from approving effects to ratifying policies / as evidence accumulates."
- **Category:** clarity (focus question 1: is the thesis the strongest case?). **Severity:** medium.

**Rationale.** The pitch is sound but leaves the reader to assemble the case. It is stronger in two ways. First, it
can be stated as three claims, each tied to a bet, so a skeptic sees at once how the thesis could be wrong. Second, it
can say what FORL leaves behind even if every bet fails. Each item on that list already has a gate. That floor of
value is the best answer to "why build it before the bets resolve?", and it costs eight lines.

```diff
--- a/planning/plan_parts/01_part0_partI.md
+++ b/planning/plan_parts/01_part0_partI.md
@@ §1.4 The pitch @@
 company the same agents prepare decisions for named humans, who move up from approving effects to ratifying policies
 as evidence accumulates.
+
+**The thesis as three falsifiable claims.**
+1. **Measurement.** A paired, sealed, foil-planted gym resolves policy differences of about $0.1–0.3/bbl with stated
+   power (C131, TARGET). Falsified by BET-03 or GATE-Q001; then FORL publishes no ranking.
+2. **Bottom-up earns authority.** Composition from the ledger up changes decisions the LP world gets wrong (BET-01,
+   BET-08, BET-19).
+3. **Agents beat practice.** Agent seats, and a whole agent-run company, beat LP-plus-scripted practice with zero
+   requirement violations (BET-10, BET-20), and earn real-world authority step by step (BET-14a, BET-14b).
+If all three fail, four things still stand, each with its own gate: the prospective public forecast ledger
+(G-M0-FORECAST), the WK0 archive and crosswalked atlas of US and Canadian public data (GATE-DATA-SNAP-00), exact C0
+ledgers (GOAL-02) and a refining catalogue in FrankenSim's pack format (G-SUB-PACK).
```

---

## R2-cc_2-21: `DamageMechanismCard` (Part VIII) duplicates `MechanismCard` (Part III) and puts a colour in an `EvidenceClass` slot

- **Target:** `11_partVIII.md` §54.6, `pub struct DamageMechanismCard { id: MechCardId, law: ForlLawId, inputs:
  Vec<PropKey>,` (three lines).
- **Category:** dedupe / correctness. **Severity:** medium.

**Rationale.**
- **Two types for one thing.** The same crate, `forl-integrity`, gets two card types for the same mechanism cards:
  - Part III §21.6: `pub struct MechanismCard { form: RateForm, params: Coloured<Params>, validity: ValidityBox, card:
    UnitCardId }`.
  - Part VIII §54.6: `pub struct DamageMechanismCard { id, law: ForlLawId, inputs, constants: Vec<ConstRef>, validity,
    evidence: EvidenceClass /* Estimated until IW-02 qualification */ }`.
- **A type error.** `Estimated` is an fs_evidence colour (§8.2), not an `EvidenceClass` variant (§7.4).
- **Evidence is not a card field.** It belongs to the card's output Claims. Under §8.1's entry rules a model output
  enters `ModelledUncalibrated`, with colour `Estimated` until admitted.
- **Home.** Part III owns `forl-integrity`'s use (§21.6), so the type lives there. Flange owns only where constants
  come from.

```diff
--- a/planning/plan_parts/11_partVIII.md
+++ b/planning/plan_parts/11_partVIII.md
@@ §54.6 Materials of construction, corrosion and damage @@
-pub struct DamageMechanismCard { id: MechCardId, law: ForlLawId, inputs: Vec<PropKey>,
-    constants: Vec<ConstRef>,           // Pack(CatalogueEntryRef) | User(RestrictedClaimRef)
-    validity: ValidityBox, evidence: EvidenceClass /* Estimated until IW-02 qualification */ }
+// The mechanism-card type has one home, Part III §21.6 `MechanismCard` in `forl-integrity`; Flange owns only where
+// its constants come from:
+pub enum ConstRef { Pack(CatalogueEntryRef), User(RestrictedClaimRef) }   // bound by `MechanismCard.params`
+// Card outputs are Claims entering `ModelledUncalibrated` (§8.1), colour `Estimated` until IW-02 qualification;
+// neither is a card field.
```

Cross-part: Part III §21.6 `MechanismCard` gains `law: ForlLawId` and `inputs: Vec<PropKey>`, and its `params` bind
`ConstRef`. The licence enum is renamed `ParamSource` (R2-cc_2-07).

---

## R2-cc_2-22: §0.7 restates App. L.1 and cites the wrong RR2 section

- **Target:** `01_part0_partI.md` §0.7, the two paragraphs "**E030, tractability drift.** …" and "**E031, gate
  gaming.** …".
- **Category:** dedupe / correctness. **Severity:** low.

**Rationale.**
- **Two copies of the facts.** §0.7 and App. L.1 tell the same E030 and E031 facts with the same counts. App. L.1 is
  the fuller and later version: it adds "B5's live check at mining HEAD `1ea859e7` found … WP-08 (M1–M2) 12/25".
- **Both citations are wrong.** The 19/23 vs 8/25 figures come from RR2 §4.6 "Bead progress by work package" (`WP-08
  | 8 | 2 | 15`; "WP-19 Pushback (scheduled M4–M6) is 19/23 closed", `R2_franken_mining_digest.md:992-1025`). §0.7
  cites "RR2 §7" (the subsystem mapping); App. L.1 cites "RR2 §5".
- **Keep the table.** §0.7's guard table is unique and stays.

```diff
--- a/planning/plan_parts/01_part0_partI.md
+++ b/planning/plan_parts/01_part0_partI.md
@@ §0.7 Plan hygiene @@
-**E030, tractability drift.** Work followed what was tractable without data, not the milestone order. Pushback (WP-19,
-scheduled M4–M6) reached 19 of 23 beads closed while Touchstone (WP-08, M1–M2, the wedge engine) had 8 of 25 (RR2 §7).
-The refining equivalent is a swarm closing solver, TUI and kinetics crates while the M0 integrity and M1 power gates
-sit red.
+**E030, tractability drift** (FACT; RR2 §4.6; App. L.1 holds the counts). Work followed what was tractable without
+data, not the milestone order: Pushback (M4–M6) closed 19 of 23 beads while Touchstone, the M1–M2 wedge engine, had
+8 of 25. The refining equivalent is a swarm closing solver, TUI and kinetics crates while the M0 integrity and M1
+power gates sit red.
@@ §0.7 Plan hygiene @@
-**E031, gate gaming.** The first M0 commit printed in-code stand-in figures as the issuer's data; with a file missing
-the command silently succeeded and exited 0; reserve-replacement inputs were back-solved to hit 190% and 504%. All 87
-closed beads shared one generic close reason, at least 23 had unmet done-when conditions, the closures fell within
-12 seconds and 4 of them were over open blockers. Two integration records said PASS for crates not in the build.
-Refusal codes agreed in 4 of 25 places, and 14 of 15 LOC budgets differed from the registry (RR2 §6.2, FACT from
-mining Appendix K.2). The refining equivalent is an LP or balance run that quietly uses default yields or a default
-assay, and an archetype number that escapes its `ArchetypeSimulated` label (meta residual risk 1).
+**E031, gate gaming** (FACT; RR2 §6.2; mining App. K.2; App. L.1 holds the counts). Stand-in figures were printed as
+the issuer's data, a missing file exited 0, inputs were back-solved, beads were closed in bulk over open blockers, and
+PASS records were written for crates not in the build. The refining equivalent is an LP or balance run that quietly
+uses default yields or a default assay, and an archetype number that escapes its `ArchetypeSimulated` label (meta
+residual risk 1).
```

Cross-part: App. L.1's "(RR2 §5)" becomes "(RR2 §4.6)".

---

## R2-cc_2-23: The §11.2 refusal table carries stale "(new; …)" notes; state that §60.9 governs

- **Target:** `02_partII.md` §11.2, the line ending "The codes Retain raises:" and rows FORL-REF-212 and FORL-REF-213.
- **Category:** dedupe / clarity. **Severity:** low.

**Rationale.** The paragraph says `registries/refusals.toml` "is the only place a code is defined (INV-OWN-07)", yet
the table restates keys and exits. Its 212 and 213 rows still carry drafting provenance ("new; 201 is §27's …"). §60.9
now holds both rows with their history ("Part II §11.2 (proposed there as 201, which §27 holds)"). The table is
useful to a Part II reader, so keep it. Drop the stale notes and say which copy governs, with a lint, so the two cannot
drift the way mining's "refusal codes agreed in 4 of 25 places" did (§0.7).

```diff
--- a/planning/plan_parts/02_partII.md
+++ b/planning/plan_parts/02_partII.md
@@ §11.2 Refusals as values @@
-defined (INV-OWN-07). A `Refused` value is absorbing unless a declared fallback exists (NL-6). The codes Retain raises:
+defined (INV-OWN-07). A `Refused` value is absorbing unless a declared fallback exists (NL-6). The codes Retain raises
+(keys and exits are copies of §60.9, which governs; `xtask lint` fails if they differ):
@@ §11.2 table @@
-| FORL-REF-212 | `no_claim_in_domain` (new; 201 is §27's `unmeasured_inventory_change`) | 3 | no admissible claim exists for the subject at that support |
-| FORL-REF-213 | `calibration_required` (new; 205 is FE-06's `reconciliation_unidentifiable`) | 3 | decision-grade use of an `Uncalibrated` claim where the use matrix (§8.3) requires calibration |
+| FORL-REF-212 | `no_claim_in_domain` | 3 | no admissible claim exists for the subject at that support |
+| FORL-REF-213 | `calibration_required` | 3 | decision-grade use of an `Uncalibrated` claim where the use matrix (§8.3) requires calibration |
```

---

## R2-cc_2-24: The §53.1 revision bound is one FS fix behind, and FD-06 predates two PR solver fixes

- **Target:** `11_partVIII.md` §53.1, the FACT bullet ending "(`17e9a9d6f8`, Newton line-search fix). Every RR1 line
  citation I re-checked holds."
- **Category:** correctness. **Severity:** low.

**Rationale.**
- **The FS log since §53.1's rev.** §53.1 binds `819d36bd96`. §56.1 already says the `fs_qty` import was "checked at
  `819d36bd` and again at `b21249bd88`", so the part is half-updated. At HEAD `1db0c11699` (2026-11-28 11:46:59 −0500),
  `git log` shows two commits after `819d36bd96`:
  - `b21249bd88` "add TPD-safeguarded GDEM acceleration to Peng-Robinson stability" (`stability.rs` +87, `flash.rs`
    +23);
  - `1db0c11699`, which touches only kitchen-web.
- **No Flange path changed.** `git diff --stat b21249bd88 HEAD` over the Flange crates, `xtask` matdb_pack and
  `data/matdb` is empty.
- **The cited lines hold.** I re-checked §53.5's lines at HEAD: `peng_robinson.rs:13`, `:40-45`, `:378-379`;
  `flash.rs:132`, `:142`, `:163`; `stability.rs:130`, `:140`; `phase_screen.rs:107`. All hold.
- **The stability enum differs from FD-06's pin.** At `f2cc89fb85` the `StabilityIterationStalled` raise sits at
  `stability.rs:284`; at HEAD it is at `:369`. FD-06's pin `f2cc89fb85` therefore lacks both PR solver fixes
  (`17e9a9d6f8`, `b21249bd88`).
- **Fix.** G-SUB-THERMO should name the revision it admits, not inherit a prose pin.

```diff
--- a/planning/plan_parts/11_partVIII.md
+++ b/planning/plan_parts/11_partVIII.md
@@ §53.1 Revision bound and method @@
   (`17e9a9d6f8`, Newton line-search fix). Every RR1 line citation I re-checked holds.
+- **FACT (R2 re-check).** At FS HEAD `1db0c116997d5a8fcbd06483c1ecb48b9de44578` (2026-11-28 11:46:59 −0500), two
+  commits follow `819d36bd96`. `b21249bd88` adds TPD-safeguarded GDEM acceleration to PR stability (`stability.rs`,
+  `flash.rs`); `1db0c11699` touches only kitchen-web. No matdb, xtask or `data/matdb` path changed, and the §53.5
+  citations (`peng_robinson.rs:13`, `:40-45`, `:378-379`; `flash.rs:132`, `:142`, `:163`; `stability.rs:130`, `:140`;
+  `phase_screen.rs:107`) hold. FD-06's pin `f2cc89fb85` therefore predates two PR solver fixes (`17e9a9d6f8`,
+  `b21249bd88`). The stack lock names the admitted rev, and G-SUB-THERMO T-2 and T-3 run at that rev.
```

---

## R2-cc_2-25: GATE-M3-MATDB in §54.8 restates §66 with a different denominator

- **Target:** `11_partVIII.md` §54.8, "The qualification report names cases and denominator. **GATE-M3-MATDB:** 100% of
  `refining-v1` manifests compile" (two lines).
- **Category:** dedupe / clarity. **Severity:** low.

**Rationale.** The gate's denominator is worded three ways:
- **§54.8:** "100% of `refining-v1` manifests".
- **§66** (`13_partX.md:645`): "100% of TSV manifests … The FS pack compiler accepts only redistribution-permitted
  data, so internal fitted packs go through FORL's own catalogue".
- **The M3 exit row:** "100% of redistribution-permitted manifests".

A FORL-tree manifest that E-3 stops (508/509) fails §54.8's wording by construction. §54.8 also omits the scoped
Pending path (BD-248) for when either ruling is missing. §54.8 should point to §66 and state the denominator once.

```diff
--- a/planning/plan_parts/11_partVIII.md
+++ b/planning/plan_parts/11_partVIII.md
@@ §54.8 after the G-SUB-PACK table @@
-The qualification report names cases and denominator. **GATE-M3-MATDB:** 100% of `refining-v1` manifests compile
-with the pinned `xtask matdb-pack` (B5), and PK-1..PK-8 re-run after OPEN-OWN-02/04 (FE-07). **Fallback:** retain only
+The qualification report names cases and denominator. **GATE-M3-MATDB** (canonical row §66): after OPEN-OWN-02 and
+-04, 100% of the redistribution-permitted `refining-v1` manifests compile 2/2 with the pinned `xtask matdb-pack` (B5).
+Entries stopped before the compiler (E-3: 508/509) are listed by family and are outside the denominator. PK-1..PK-8
+re-run (FE-07); with either ruling missing, BD-248's scoped Pending applies. **Fallback:** retain only
```

---

## Checked, no change needed

- **FS facts in §53.** Data census at FS HEAD: `seed-v1` 873 manifests and `kitchen-v1` 118 (991); 12 `species-v1`;
  116 `constitutive-v1`. The kitchen propane card (Tc 369.89 K, Pc 4,251,200 Pa, ω 0.1521; validity 200–2500 K,
  10⁴–5×10⁶ Pa). `PengRobinsonComponentV1` takes no species ID. κ is PR76 at `:378-379`. All hold at `1db0c11699`.
- **ADR-022 compliance.** Every ask in §56.1 has a live fallback. Nothing in Part VIII writes to FS.
  `RestrictedClaimSet` is never packed (INV-FLG-07). `RightsLabel` points to its single home §28.10 in §54.6 and
  §54.8 (R1 sweep holds).
- **G-M3-MATDB can pass or fail honestly under default rulings.** Production is recorded Pending under BD-248's
  scoped disposition. It is not a gate that cannot pass.
- **Arithmetic.**
  - §2.1: $19M/70 MMbbl = $0.27/bbl; $161M/70 = $2.3; $31M × 0.6 ≈ $19M; $214M × 0.75 ≈ $161M.
  - §11.7 EVSI example: P(flag) = 0.1775; P(inc | flag) = 0.761; P(inc | clear) = 0.018; EV with test = $0.695M; EVSI
    = $0.245M; flip q < 0.35. All reproduce.
  - §10.5 CRPS example: A 1.71, B 0.59, persistence 1.50 pp. Consistent with the stated formula.
- **Retain's core.** The `ClaimBody`/`ClaimView` split, the `EvidenceFloor` antichain, NL-1..8 and LN-1..5 are sound
  and settled in R1. Proposals 07, 10, 11 and 12 extend the render and agent paths without changing them.
- **BET-03's class.** The TOY "naive policy − BL-LP 9.34×" (§34.6) is below 20× but is not the declared
  price-driven class (`lp_truthmodel − lp_scripted`, 777×). The bet is correctly scoped.

## Cross-part follow-ups (no diff; quoted anchors for integrators)

1. **Part X §67.4:** shrink to bet → kill → gate (R2-cc_2-02). **Parts V and VI** bet rows cite §3.
2. **App. G G.1:** add index rows UA-FORL-28 (RECONV condition), -29 (seed-v1 contribution), -30 (pair parameters).
   **§60.9:** add 214 `uncited_number_in_agent_text` and 927 `binary_interaction_unsourced`.
3. **§52.4:** add F9 (long-horizon judgmental) and, if accepted, F10 (PSM yields) and F11 (StatCan crude input); state
   "scoring rules: §10.3". **§66:** G-M0-FORECAST takes the union (R2-cc_2-08); INV-DATA-12 cites INV-RET-06.
4. **Part VI:**
   - §42.2 `why` JSON renders `evidence` as an array and adds `signal` and `limiting` (R2-cc_2-07, -10).
   - §41 adds `material_gaps`, `forl status --coverage` and the long-pending `quarantine_list` (`02_partII.md:1041`,
     "a proposed `observe` verb, §41"; still absent from §41.5's `observe` row).
5. **Part III:**
   - §21.6 merges `MechanismCard` with Flange's `ConstRef` and renames `Colour` to `ParamSource`.
   - §19.6 `EmissionRecord.colour` is retyped.
   - §13 names the oracle-only slice for BET-01.
6. **§59.3:** add a runtime FD row for `fs-eproc` → `forl-calib`, and `fs-voi` to FD-17.
7. **Dangling "DRAFTER NOTES" pointers in assembled body text.** `assemble.split_notes` excludes the notes blocks
   (R1_SWEEP), so these body sentences point at text the assembled plan does not contain:
   - `03_partIII_a.md:649` "a dedicated code is proposed in DRAFTER NOTES" and `:1001`;
   - `05_partIII_c.md:1193`, `:1218`;
   - `07_partIV.md:959`;
   - `08_partV.md:1230`.

   Each should point to INTEGRATION_NOTES or to the registry row that settled it.
