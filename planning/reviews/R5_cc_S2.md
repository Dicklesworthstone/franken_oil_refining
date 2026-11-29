# R5 cc_S2: self-containment re-check (round 5, confirmation)

Reviewer: cc_S2 (Claude subagent). Scope: 24 fresh beads drawn with `random.Random(20261130)`, excluding round 4's 24 (REVIEW_BRIEF.md, Round 5). Protocol and bar are round 4's (R4_cc_S.md). (a) Cold read: the bead's row, its WP header and the §72 conventions. Is every input named, would a stub pass, are the deps enough? (b) Plan read: grep the cited and home sections and record which missing facts the plan holds. Scores are READY, NEEDS-TEXT (the plan holds the fact but the row lacks it, or a producer edge is missing) and NEEDS-PLAN (the plan lacks the fact). As in round 4, an epic is READY when its acceptance works for its last child.

Inputs: `planning/plan_parts/14_partXI.md`, `13_partX.md` and `08_partV.md`, the assembled plan, `gen_partXI/{beads_a,b,c}.txt`, `tmpl.md`, `gen.py`, `check_gates.py`, `check_beads.py` and `planning/research/R5_public_data_catalog.csv`. All scripts were read-only and ran in the session scratchpad. Line numbers refer to the files as they stood at review time. Every `-` line below is copied byte for byte from `14_partXI.md`, except where a line is labelled as coming from `13_partX.md`. The generator source each proposal changes is named after **Generator:**.

**Result.** READY 10 · NEEDS-TEXT 11 · NEEDS-PLAN 3, against round 4's 4 / 15 / 5. There are 16 proposals: 9 STRUCTURAL and 7 MARGINAL. Part XI's mechanics are at steady state: the graph is clean, R4's conventions show up in the rows, and 10 of 24 beads can start cold. It is not fully at steady state, for two reasons. The §67 kills have no producer contract (R5-cc_S2-01). And three facts defined outside Part XI never reached the registry rows or beads that govern under L-PRED (R5-cc_S2-02, -03, -09).

---

## Proposals (by severity)

### R5-cc_S2-01 · high · STRUCTURAL: bind every §67 kill to a decision producer, as gates already are

- **Target:** `14_partXI.md` §71.2 rule 4 ("kills to §67, bets to §3"), plus the generator's gate index and the exit check.
- **Category:** correctness.
- **Rationale:**
  - §70.2 rule 6 makes a kill a decision that records Fired, NotFired or Pending against its §67 trigger. Nothing guarantees that any bead makes that decision.
  - `check_gates.py` reads the register only up to `## 67.` (line 59: `if re.match(r'^## 67\.', ln): break`). `gen.py` binds only `gate=` keys (lines 94, 299–301 and 339–349).
  - A kill key cannot be put in `gate=` today: `predicate_section` (gen.py:49–56) exits with "no predicate in the gate register" because §67 is not a predicate register.
  - Of the 41 rows in §67.2 (13_partX.md:819 ff.), 20 are never named by exact id anywhere in `14_partXI.md`: KILL-MKT-02, KILL-MKT-03, KILL-GYM-ORDERS, KILL-WAR-P, KILL-WAR-E, KILL-VV-FOOLED, KILL-VV-EXPLOIT, KILL-VV-COST, KILL-VV-MUTANT, KILL-RET-MAP, KILL-RET-ALARM, KILL-RET-LEDGER, KILL-PS-FCC-HB, KILL-INTEG-PSTAR, KILL-WF-01, KILL-CAP-01, KILL-FLG-01, KILL-FLG-02, KILL-RT-01 and KILL-STORE-01. Whether some of them are decided under another name, for example inside BD-211/212's ceremony check, is **[U]**.
  - Four more appear only in titles, WP headers or inventories, never in an acceptance cell: KILL-GYM-PAIR, KILL-GYM-W3, KILL-SG-ROBOT and KILL-VV-CEREMONY. BD-212 shows the right pattern for a kill, with "Fired with the named fallback's acceptance passed, or NotFired (§67)". KILL-GYM-W3, by contrast, is in BD-270's title, but no acceptance computes its trigger (R5-cc_S2-05).
  - This is the kill-side twin of R2-cc_3-01's finding that "a gate with no producer bead can never fail". A kill with no decider can never fire, so the fallback it protects is never activated.
  - In this sample, the fix gives KILL-GYM-W3 and KILL-MKT-03 to BD-270 and KILL-WF-01 to BD-267. Producers for the other 18 were not traced in this review **[U]**.
- **Generator:**
  - `tmpl.md:286–288` (§71.2 rule 4 source).
  - `gen.py:88–94`: parse a `kill=` flag into `b["kills"]`.
  - `gen.py:299–301`: append `Decides KILL-X (§67.2 trigger).` after `Produces …`.
  - `gen.py:155–162`: put kill deciders on their phase exit, as gate producers are.
  - `gen.py:339–349`: emit index rows with the permitted verdict "Fired with the named fallback's acceptance passed, NotFired or Pending (§70.2 rule 6)".
  - Follow-up in the checker, outside the generator: `check_gates.py:54–59` reads §67.2 and reports `kill_without_decider`.
  - DSL: `kill=` on `beads_c.txt:383` and `beads_c.txt:351` (R5-cc_S2-05, -06).

```diff
-4. Gates resolve to §66 plus its explicit delegation of the G-VV tier gates to §64.5; kills to §67, bets to §3 (and
-   §67.4), ruling ids to §69 and refusals to §60.9. WP, acceptance and exit tables use canonical ids; local evidence
-   is named by its producer bead or receipt path. L-GATE (BD-086) checks every canonical gate or phase arm against a
-   phase-eligible producer in `gate=` or a named scoped disposition. Cited-only rows remain fail-closed. Each exit
-   carries the producer edges below. L-PRED binds acceptance to the registry predicate and digest and detects local
-   threshold overrides. This Part schedules the predicates.
+4. Gates resolve to §66 plus its explicit delegation of the G-VV tier gates to §64.5; kills to §67, bets to §3 (and
+   §67.4), ruling ids to §69 and refusals to §60.9. WP, acceptance and exit tables use canonical ids; local evidence
+   is named by its producer bead or receipt path. L-GATE (BD-086) checks every canonical gate or phase arm against a
+   phase-eligible producer in `gate=` or a named scoped disposition, and every §67.2 kill against a phase-eligible
+   decider in `kill=`. For each `kill=` key the generator appends `Decides KILL-X (§67.2 trigger)`; the exit
+   inventory permits Fired (with the named fallback's acceptance passed), NotFired or Pending (§70.2 rule 6).
+   Cited-only rows remain fail-closed. Each exit carries the producer edges below. L-PRED binds acceptance to the
+   registry predicate and digest and detects local threshold overrides. This Part schedules the predicates.
```

### R5-cc_S2-02 · high · STRUCTURAL: G-GYM-05 governs with the pre-R1 predicate, so the R1 fix never reaches the bead

- **Target:** `14_partXI.md` §72.7 WP-M2-01, BD-215 ("false promotion ≤ α across campaigns"). Companion edit: `13_partX.md` §66.5 G-GYM-05 row.
- **Category:** consistency (cross-part drift).
- **Rationale:**
  - R1-cc_1-15 (R1_G1_DISPOSITION.md:33) fixed G-GYM-05 in `08_partV.md` §38.6 and §38.8 only. The fixed design is R = 400 null-score stub campaigns of 500 submissions, a pass when the one-sided 95% Clopper–Pearson upper bound is ≤ 2α (≤ 29/400 at α = .05), a planted α-spending-disabled defect that must fail, and one end-to-end wiring campaign. These are assembled-plan lines 10331–10337 and 10372.
  - The §66.5 row (`13_partX.md:636`) still reads "False-promotion rate ≤ α across independent replicated no-signal campaigns". L-PRED makes the registry row govern, and WP-M2-01's `Plan sections:` (§40, §48.15, §56) do not include §38. BD-215 therefore follows §66.5: it leaves R open, uses a point threshold of "≤ α" and has a seed-reuse liveness case instead of the α-spending planted defect.
  - I recomputed both designs exactly (binomial, n = 400):
    - The §38.6 rule passes a lane that is exactly at α with P = 0.981 and a lane at 2α with P = 0.036. These are §38.6's own "≈ 0.98" and "≈ 0.04". The 29/400 cut is confirmed: the CP upper bound is 0.0975 at 29 and 0.1004 at 30.
    - The literal reading of §66.5, an observed rate ≤ α, passes a lane that is exactly at α only 55.9% of the time. That is a coin flip on an honest lane.
  - The fix changes a gate predicate, so it is STRUCTURAL. The companion `13_partX.md` edit is outside this reviewer's write scope. It is given below for the integrator, and its `-` line is quoted exactly from `13_partX.md:636`.
- **Generator:** `beads_c.txt:14` (the A line of `@ g_gym05`). The companion edit is `13_partX.md:636`, which is not generated.

```diff
-| BD-215 | 1 | G-GYM-05 campaign audit | BD-214 | Predeclares the number of independent no-signal and planted +MDE campaigns, the adaptive submissions per campaign and the precision. Counts campaigns with any false promotion and campaigns detecting the planted effect, reporting both denominators and intervals: false promotion ≤ α across campaigns and power ≥ .80 (§66.5; G-VV-RGX-03: never across retries inside one campaign). A planted seed reuse is refused in a separate liveness case. Produces G-GYM-05 (§66.5 predicate). | gate study |
+| BD-215 | 1 | G-GYM-05 campaign audit | BD-214 | Runs §38.6 on the null-score stub (scores drawn from the declared null; no world simulation): R = 400 independent no-signal campaigns of 500 adaptive submissions each. Passes iff the one-sided 95% Clopper–Pearson upper bound on the per-campaign false-promotion rate is ≤ 2α, i.e. at most 29 of 400 at α = .05 (G-VV-RGX-03: counted per campaign, never across retries inside one campaign). Power ≥ .80 on a planted +MDE agent, measured on the same stub, with its denominator and interval. Liveness: a planted lane with α-spending disabled (α_i = α/[i(i+1)], §38.6) must fail; a planted seed reuse is refused; one end-to-end campaign on a real no-signal battery checks the wiring. Produces G-GYM-05 (§66.5 predicate). | gate study |
```

Companion (`13_partX.md:636`, quoted exactly from that file):

```diff
-| G-GYM-05 | both | K | False-promotion rate ≤ α across independent replicated no-signal campaigns; power ≥ .80 on a planted +MDE agent | confirmation lane closed | forl-arena |
+| G-GYM-05 | both | K | §38.6: R = 400 independent no-signal stub campaigns of 500 adaptive submissions; one-sided 95% Clopper–Pearson upper bound on the false-promotion rate ≤ 2α (≤ 29/400 at α = .05); a planted α-spending-disabled lane fails; power ≥ .80 on a planted +MDE agent | confirmation lane closed | forl-arena |
```

### R5-cc_S2-03 · high · STRUCTURAL: BD-069 names the wrong priority and misses NRC FED-26, the one P0 input that two later beads consume

- **Target:** `14_partXI.md` §72.7 WP-M0-05, BD-069 ("Remaining Tier-A P0 ingestors (OSHA, CSB index, PHMSA)"). Dependency follow-on: BD-220.
- **Category:** correctness (producer edge).
- **Rationale:**
  - **The priority label is wrong.** In the RR5 catalogue, PHMSA FED-08/09/10, OSHA FED-12 and CSB FED-14 are P1 and OSHA FED-13 is P2. The P0 row in this family is NRC FED-26 (CSV `priority`; §48.5, assembled plan line 12569). §49.8 orders M0-extended work as "remaining P0 rows in RR5 §11.1 order, then P1".
  - **FED-26 has no ingester.** BD-314 (IW-23 priors) reads "ST-25, ST-21, ST-17/-18, FED-26 and GEO-09" and depends on BD-069. BD-220 reads "the TCEQ, SCAQMD and NRC event streams" but is not a descendant of BD-069 (ancestor check: False). §52.6 lists the unit-event monitor as an M0 product on "NRC `SRC:FED-26` and FIRMS `SRC:GEO-09`".
  - **The CSB index cannot be ingested from a live source.** FED-14 has no CSV or API, and the WK0 corpus 6 capture (BD-009, checked by BD-013) is the only source. BD-069 depends only on BD-062, whereas BD-065 and BD-067 read archived bytes through BD-013.
  - **Fetch routes are in the catalogue.** The plan holds every route a cold agent needs: PHMSA returns 403 to bots, and the PUDL Zenodo mirror is named for FED-08; FED-10 comes from static JSON; FED-12 uses DOL API v4 with a free key (`X-API-KEY`); FED-26 comes from the yearly FOIA workbooks and decade ZIPs.
  - **Follow-up for the integrator, with no diff here.** No Part XI row names §52.6's other M0 products: the tightness dashboards, the compliance-credit tracker and the crude-quality tracker. Neither does §70.4's M0 "Ships" row. This was verified by grep for "unit-event", "tightness", "compliance-credit", "EPA-24" and "§52.6". Either schedule them or retag them in §52.6 **[U: intended phase]**.
- **Generator:**
  - `beads_a.txt:342–344` (`@ i_ext`: deps `ingest` → `ingest snap00`; T and A lines).
  - `beads_c.txt:54` (`@ geosa`: add `i_ext`).

```diff
-| BD-069 | 2 | Remaining Tier-A P0 ingestors (OSHA, CSB index, PHMSA) | BD-062 | Each ingestor has a fixture and a live-dependency probe; a schema change refuses 902 rather than guessing. | ingest |
+| BD-069 | 2 | Remaining Tier-A public-safety ingestors: NRC (FED-26, the P0 row, first), PHMSA (FED-08/09/10), OSHA (FED-12/13) and the CSB index (FED-14) | BD-062, BD-013 | Routes per §48.5 and the Appendix I CSV: FED-26 from the NRC FOIA yearly workbooks and decade ZIPs; FED-08/09 from the PHMSA ZIPs, or the PUDL Zenodo mirror the CSV names when the site refuses automated fetches; FED-10 from the static enforcement JSON; FED-12 through the DOL v4 API with an operator-supplied key; FED-13 from the SIR CSV; FED-14 only from BD-009's archived WK0 capture (no CSV or API exists). Each ingestor has a fixture and a live-dependency probe; a schema change refuses 902 rather than guessing; a missing capture or key refuses 506. | ingest |
-| BD-220 | 2 | `forl-geo-sa` flaring, storage and plume products; `forl-public` `geo-sa` | BD-062, BD-073, BD-312 | Each product carries sensor, pass time and licence row; inferred quantities bannered. Per §48.15: a per-site activity index from VNF detections and radiant heat inside the FRS footprint (`GEO-07`), FIRMS NRT detections (`GEO-09`, VIIRS NOAA-20/21) and the TCEQ, SCAQMD and NRC event streams; plumes from EMIT (`GEO-14`) and Carbon Mapper (`GEO-15`, internal only); storage from OSM tank footprints (`GEO-04`), held only in the `ShareAlikeIsolatedStore`. Each product states its detection limit and is an observation of activity. A throughput request in observed mode refuses 202. Tests: calibration on the §48.15 hindcast outages (Harvey, Uri, Benicia idling, the Phillips 66 LA closure) with a declared input/target split; an OSM-derived row offered to the public atlas refuses 508 (§49.3 rule 3). | ingest |
+| BD-220 | 2 | `forl-geo-sa` flaring, storage and plume products; `forl-public` `geo-sa` | BD-062, BD-073, BD-312, BD-069 | Each product carries sensor, pass time and licence row; inferred quantities bannered. Per §48.15: a per-site activity index from VNF detections and radiant heat inside the FRS footprint (`GEO-07`), FIRMS NRT detections (`GEO-09`, VIIRS NOAA-20/21) and the TCEQ, SCAQMD and NRC event streams; plumes from EMIT (`GEO-14`) and Carbon Mapper (`GEO-15`, internal only); storage from OSM tank footprints (`GEO-04`), held only in the `ShareAlikeIsolatedStore`. Each product states its detection limit and is an observation of activity. A throughput request in observed mode refuses 202. Tests: calibration on the §48.15 hindcast outages (Harvey, Uri, Benicia idling, the Phillips 66 LA closure) with a declared input/target split; an OSM-derived row offered to the public atlas refuses 508 (§49.3 rule 3). | ingest |
```

### R5-cc_S2-04 · high · STRUCTURAL: BET-01's frozen case family has no size or sampling rule (NEEDS-PLAN)

- **Target:** `14_partXI.md` §72.7 WP-M1-07, BD-155 ("Freeze the reformer, FCC and HDS test cases").
- **Category:** correctness (falsifier integrity).
- **Rationale:**
  - BET-01 is falsified when rankings "flip against an admitted unit oracle on > 10% of the frozen cases with margins > $0.25/bbl" (§3, assembled plan line 817). BD-328 computes the share "on BD-155's frozen cases".
  - The plan never fixes how many cases are frozen, how they are sampled, or which crude pairs and modes each unit gets. A grep for "frozen case" and "crude-pair" finds no definition. The hits are the falsifier itself, BET-19, §13.5's admission wording, §13.8's "Keep the frozen cases and margins" (line 2591), G-VV-RGR-05's unrelated tolerance cases and BD-328. §66.4 G-SP-07 says only "M1 prepares frozen fixtures and preregistration".
  - A stub that freezes a handful of easy cases passes BD-155, and the size of the denominator then decides BET-01. The bead cannot be made stub-proof without a plan fact. The row can at least require that the set is preregistered by digest before any oracle run, using §13.5's flip test, and mark the count **[U]**.
  - Plan-side fix for the integrator: fix the count and frame in §3 BET-01 or §66.4 G-SP-07. Its size should follow from the power to separate 10% from a declared alternative **[U: value]**.
- **Generator:** `beads_b.txt:291` (A line of `@ g_sp07`).

```diff
-| BD-155 | 2 | G-SP-07 basis sufficiency: §56 oracle preparation | BD-149 | Freeze the reformer, FCC and HDS test cases. Run the §56 M2 dev slice when FD-06/07 admit; BD-259 records an admitted G-SP-07 case by M3 exit or `Untested (oracle_unavailable)` with the missing prerequisite and M4 readout. Preserve the §3 fallback and evidence. Produces G-SP-07:M1-preparation (§66.4 predicate). | gate |
+| BD-155 | 2 | G-SP-07 basis sufficiency: §56 oracle preparation | BD-149 | Before any oracle run, freeze and preregister by digest the BET-01 case family for reformer, FCC and HDS: the crude pairs and operating modes per unit, their sampling frame, the decision quantity (the §13.5 flip test) and margin (> $0.25/bbl of crude charge) and the falsifier denominator (> 10% of frozen cases, §3). BD-328 reads only the case set whose digest was committed here [U: §3, §13.5 and §66.4 fix neither the case count nor the sampling rule]. Run the §56 M2 dev slice when FD-06/07 admit; BD-259 records an admitted G-SP-07 case by M3 exit or `Untested (oracle_unavailable)` with the missing prerequisite and M4 readout. Preserve the §3 fallback and evidence. Produces G-SP-07:M1-preparation (§66.4 predicate). | gate |
```

### R5-cc_S2-05 · medium · STRUCTURAL: BD-270 carries KILL-GYM-W3 in its title but never decides it

- **Target:** `14_partXI.md` §72.7 WP-M5-01, BD-270 ("EPIC MX3L behind KILL-GYM-W3").
- **Category:** correctness.
- **Rationale:**
  - KILL-GYM-W3 fires on "Kendall τ < 0.8 across two disjoint frozen opponent pools" (`13_partX.md:839`). §39.3 (line 10443) adds exact rationals and top-set stability, and notes that with 5 candidates τ = 0.8 admits at most one adjacent swap. KILL-MKT-03 fires when KILL-GYM-W3 fires (`13_partX.md:830`; §28.9).
  - The acceptance of BD-270 runs G-MKT-05, G-MKT-07 and §47.6's G-WAR-07 controls, but it never computes τ. The M5 inventory therefore records a gate verdict for BD-270 and no kill decision (line 483).
  - The plan holds every fact needed. The planted pool-dependent cast in the + line is this reviewer's addition, as a two-directional check on the τ computation **[U: not in the plan]**.
- **Generator:**
  - `beads_c.txt:383`: add `kill=KILL-GYM-W3,KILL-MKT-03` (per R5-cc_S2-01).
  - `beads_c.txt:385`: the A line.

```diff
-| BD-270 | 3 | EPIC MX3L behind KILL-GYM-W3: conduct diagnostics, tenant taint walls, `deployable = false` (P-22); G-M5-MARKET | BD-251, BD-048, BD-268 | Trading verbs carry CME Tag 50 and firm-wide aggregation (C098); closure-spike hindcasts reproduce with 0 arbitrage leaks; G-MKT-05 no-free-lunch probes and G-MKT-07 conduct diagnostics pass, with §47.6's planted collusive and honest controls on every MX3L battery version. Produces G-M5-MARKET (§66.6 predicate). | gate |
+| BD-270 | 3 | EPIC MX3L behind KILL-GYM-W3: conduct diagnostics, tenant taint walls, `deployable = false` (P-22); G-M5-MARKET | BD-251, BD-048, BD-268 | Before any MX3L result enters a ranking, decide KILL-GYM-W3 (§39.3; §28.9): Kendall τ in exact rationals between the agent rankings against two disjoint frozen opponent pools, with top-set stability; τ ≥ 0.8 records NotFired; τ < 0.8 records Fired, W3 results become `pool-conditional` and exploratory and leave the leaderboard, and KILL-MKT-03 fires with it (MX3 exploratory; capital uses MX2/MX3s). Liveness: a planted cast whose order reverses between the pools fires the kill [U: planted case not in the plan]. Trading verbs carry CME Tag 50 and firm-wide aggregation (C098); closure-spike hindcasts reproduce with 0 arbitrage leaks; G-MKT-05 no-free-lunch probes and G-MKT-07 conduct diagnostics pass, with §47.6's planted collusive and honest controls on every MX3L battery version. Produces G-M5-MARKET (§66.6 predicate). | gate |
```

### R5-cc_S2-06 · medium · STRUCTURAL: BD-267's acceptance omits §23 and the KILL-WF-01 decision

- **Target:** `14_partXI.md` §72.7 WP-M4-04, BD-267 ("Fatigue rules are cards with sources").
- **Category:** correctness.
- **Rationale:**
  - The cell is one sentence, and a stub that loads two sourced cards passes it. §23 holds everything needed: the §23.4 RP 755 checks (shift ≤ 14 h; work-set ≤ 92 h Normal, 105 h straight days, ≤ 182 h Outage; ≥ 34 h off, or ≥ 46 h after four nights in Normal), 409 `hours_rule_breach`, 410 `competency_missing_or_expired`, INV-WF-02/03 and the G-WF-01..03 known answers that BD-334 runs on this crate (`13_partX.md:756–757`).
  - KILL-WF-01 (§23.11; `13_partX.md:864`) has no decider anywhere in Part XI. It retires the truth-error coupling when workforce coupling changes no M4 turnaround or maintenance ranking beyond seed noise.
  - The width of the seed-noise band is not defined **[U]**.
- **Generator:**
  - `beads_c.txt:351`: add `kill=KILL-WF-01`.
  - `beads_c.txt:353`: the A line.

```diff
-| BD-267 | 3 | EPIC `forl-workforce`: crews, shift patterns, fatigue rules after API RP 755 [U clause], contractors, turnaround surge, approver capacity (ADR-023) | BD-060, BD-032, BD-046, BD-259, BD-140 | Fatigue rules are cards with sources; approver capacity feeds the human budget. | e2e |
+| BD-267 | 3 | EPIC `forl-workforce`: crews, shift patterns, fatigue rules after API RP 755 [U clause], contractors, turnaround surge, approver capacity (ADR-023) | BD-060, BD-032, BD-046, BD-259, BD-140 | Fatigue rules are cards with sources; approver capacity feeds the human budget. The last child carries §23: the §23.4 RP 755 checks are hard constraints on every `psm_sensitive` position (shift ≤ 14 h; work-set ≤ 92 h Normal, 105 h straight days, ≤ 182 h Outage; ≥ 34 h off, or ≥ 46 h after four nights in Normal); a breach without `HA-HOURS-EXCEPTION` refuses 409 and missing or expired competence refuses 410 (§23.8); persons are pseudonymous tokens and fatigue estimates never leave the restricted lane (INV-WF-02/03). These are the inputs BD-334 runs as G-WF-01..03. Decide KILL-WF-01 (§23.11): rank the M4 dev-battery turnaround and maintenance candidates with and without workforce coupling; a change within seed noise records Fired and `forl-workforce` stays a capacity-and-compliance checker [U: seed-noise band]. | e2e |
```

### R5-cc_S2-07 · medium · STRUCTURAL: G-M2PUB-SPEC cites an undefined case and oracles that do not exist, and its unit cards have no producer (NEEDS-PLAN)

- **Target:** `14_partXI.md` §72.7 WP-M2-04, BD-236 ("their product-property oracles pass … [U: oracle list in §17]").
- **Category:** correctness / consistency.
- **Rationale:**
  - **The stale [U] can be resolved.** §17.12 names API 1509 groups and VI per ASTM D2270 as a user hook ("O-36 runs only with the user's copy"). §17.13 names the Pfeiffer–Van Doormaal PI with "O-12: pen 100 dmm, R&B 45 °C → PI = −0.791".
  - **Three facts are missing from the plan.**
    - §66.5's "deep-research case #8" (13_partX.md:632) is defined nowhere; a grep for "case #8" finds only that row.
    - No oracle exists for solvent or anode-coke properties.
    - IW-30's customer state machine (§20.7: unqualified → trial → qualified → preferred) has no type or crate, and "whether the basis carries VI is OPEN in IW-30".
  - **The cards it needs have no producer.** BD-236 needs the M2′ L1 lubes and asphalt cards (§17.12–§17.13; "M2/M2′ … L1 lubes and asphalt cards"). No bead builds them: a grep finds only BD-119's L0 vectors. The predicate's crates are `forl-assay, forl-unitops`, while WP-M2-04 owns `forl-archetype (specialty), forl-public`. This repeats R4's pattern 6, owner-crate placement.
  - **Why a row edit is not enough.** The inventory observes G-M2PUB-SPEC and does not block on it, so the cost is a claim that can never be earned rather than a blocked exit. The integrator needs to make three decisions:
    - define or drop case #8;
    - drop solvent and anode coke from the predicate, or name their oracles;
    - give the L1 lubes and asphalt cards a `forl-unitops` producer bead at M2′, which needs an owner WP.
- **Generator:** `beads_c.txt:162` (A line of `@ spec`). The integrator's decisions also touch `13_partX.md:632`, which is not generated.

```diff
-| BD-236 | 1 | Three specialty archetypes with IW-30 franchise state; G-M2PUB-SPEC | BD-188, BD-190, BD-285 | Base oils, asphalt, solvent/anode coke; their product-property oracles pass, with ASTM D2270 and other licensed tables as user-supplied hooks (OPEN-OWN-04) [U: oracle list in §17]. Produces G-M2PUB-SPEC (§66.5 predicate). | e2e gate |
+| BD-236 | 1 | Three specialty archetypes with IW-30 franchise state; G-M2PUB-SPEC | BD-188, BD-190, BD-285 | Base oils, asphalt, solvent/anode coke archetypes compiled from BD-190's tagged public records, on the M2′ L1 lubes and asphalt cards (§17.12–§17.13). Oracles: API 1509 groups and VI per ASTM D2270 as a user-supplied hook (O-36 runs only with the user's copy; OPEN-OWN-04); the Pfeiffer–Van Doormaal PI with O-12 (pen 100 dmm, R&B 45 °C → PI = −0.791). Lot variability gives an off-spec probability per customer spec that drives the IW-30 state machine (unqualified → trial → qualified → preferred; §20.7), with `Elicited` parameters on `SyntheticTruth` seasons only. [U: §66.5's "deep-research case #8" is defined nowhere; no solvent or anode-coke oracle exists; the L1 lubes and asphalt cards and the IW-30 type have no producer bead and sit in `forl-unitops`, outside this WP's owner crates.] Produces G-M2PUB-SPEC (§66.5 predicate). | e2e gate |
```

### R5-cc_S2-08 · medium · STRUCTURAL: G-M6-CALDOWN's "1.5% at the B1 speed target" is undefined (NEEDS-PLAN)

- **Target:** `14_partXI.md` §72.7 WP-M6-01, BD-276 ("L3 → L1 error < 1.5% at the B1 speed target").
- **Category:** correctness.
- **Rationale:**
  - "1.5%" and "B1 speed target" appear only in the G-M6-CALDOWN rows (assembled plan lines 16999 and 17696) and in BD-276. Neither the quantity (yields? properties? margin?) nor the norm, the DOE domain or the speed target is defined.
  - §16.2.9 has a planning speed budget (100 refinery-years per core-hour). Whether that is "the B1 speed target" is **[U]**.
  - The other arm is fully defined in §13.7 steps 1–6. Step 4 says the calibrated L1 recovers the L3 optimum "with no phantom optima. Fit RMSE never admits." That rule gives a natural planted defect, which the cell omits.
  - Until a ruling defines the 1.5% arm, it stays Pending under its registered disposition. Pending is already a permitted M6 verdict, so the bead can still close.
- **Generator:** `beads_c.txt:423` (A line of `@ caldown`).

```diff
-| BD-276 | 4 | EPIC calibrate-down with decision-oriented surrogate gating (C127); G-M6-CALDOWN; KILL-M6-L3 | BD-275 | L3 → L1 error < 1.5% at the B1 speed target, and recovery of known optima on the seeded planning benchmarks before any surrogate enters a scored path (§66.6; C127). A failed model stays outside scored paths. KILL-M6-L3 needs a passing calibrated L1/L2 fallback receipt. Produces G-M6-CALDOWN (§66.6 predicate). | gate |
+| BD-276 | 4 | EPIC calibrate-down with decision-oriented surrogate gating (C127); G-M6-CALDOWN; KILL-M6-L3 | BD-275 | Run §13.7 steps 1–6: DOE over the §15.3 library inside each card's validity box; L2/L3 targets with receipts; constrained WLS fit with structural element closure; decision-oriented acceptance (step 4): on the frozen benchmark the calibrated L1 recovers the L3 optimum over operating modes and crude-pair orderings with no phantom optima, and fit RMSE never admits. Liveness: a planted surrogate with low fit RMSE and a phantom optimum is refused; an honest calibrated card passes. L3 → L1 error < 1.5% at the B1 speed target [U: neither §13.7, §16.2.9 nor §66.6 defines the quantity, its norm or the speed target; the M5-exit split (BD-274) fixes them by ruling, else this arm stays Pending under its registered disposition]. A failed model stays outside scored paths. KILL-M6-L3 needs a passing calibrated L1/L2 fallback receipt. Produces G-M6-CALDOWN (§66.6 predicate). | gate |
```

### R5-cc_S2-09 · medium · STRUCTURAL: BD-251 restates G-MKT-04 without its design, and BET-MKT-02 has no producer

- **Target:** `14_partXI.md` §72.7 WP-M3-02, BD-251 ("X2 ↔ X3 band prices agree within $0.10/bbl").
- **Category:** correctness.
- **Rationale:**
  - The cell paraphrases the §66.6 row and nothing more. It does not say what MX3s is. §28.9 gives that: a regional clearing LP whose scripted competitors run to margin at declared capacity, with `forl-events` outages on the shared index, CRN pairing and about 0.1 s per simulated year. The cell also omits the §28.8 load rules for `MX2Band.interior_slope` (required, continuous, strictly monotone; "absent, flat or non-monotone is a load error"; eq. 28.10). It names no planted defect, so a stub whose MX2 copies MX3s prices passes.
  - §28.9 also mints BET-MKT-02 (alias BET-B6-2, M3): "MX2 values isolated-market debottlenecks within 20% of MX3s; falsifier > 20% on ≥ 2 of 5 seeded regions". A grep finds that id only at assembled-plan line 7637. It has no §3 row and no Part XI producer, so this falsifier can never fire.
  - Giving BET-MKT-02 a producer is the STRUCTURAL part of this proposal. Whether it also needs a §3 row is for the integrator **[U]**.
- **Generator:** `beads_c.txt:245` (A line of `@ mx2`).

```diff
-| BD-251 | 2 | EPIC continuous MX2 and MX3s; G-MKT-04 | BD-133, BD-173, BD-242 | X2 ↔ X3 band prices agree within $0.10/bbl with scripted competitors at fixed volumes. Produces G-MKT-04 (§66.6 predicate). | gate |
+| BD-251 | 2 | EPIC continuous MX2 and MX3s; G-MKT-04 | BD-133, BD-173, BD-242 | MX3s per §28.9: a regional clearing LP whose scripted competitors are archetypes run to margin at declared capacity, with outages from `forl-events` draws on the shared index, CRN-paired, ≈ 0.1 s per simulated year at monthly clearing. `MX2Band.interior_slope` is required, continuous and strictly monotone in own volume and fitted from MX3s runs of the same region (§28.8, eq. 28.10); an absent, flat or non-monotone slope is a load error. X2 ↔ X3 band prices agree within $0.10/bbl on the battery's decision-relevant prices with scripted competitors at fixed volumes; liveness: an MX2 band with a mis-fitted slope fails and the MX3s-fitted band passes [U: mis-fit size]. Record BET-MKT-02 (§28.9): MX2 values isolated-market debottlenecks within 20% of MX3s; falsified at > 20% on ≥ 2 of 5 seeded regions. Produces G-MKT-04 (§66.6 predicate). | gate |
```

### R5-cc_S2-10 · medium · MARGINAL: the one §72 convention. A gate cell names its planted defect and honest control, or points to where they are defined

- **Target:** `14_partXI.md` §72.2 rule 2 ("Gate beads name the planted defect that must fail and the honest control that must pass").
- **Category:** clarity (convention plus warning lint).
- **Rationale:**
  - **The rule exists but is not checked.** The §66 register has no planted-defect column (ID | phase | kind | predicate | fallback | crate); only §64.5's G-VV rows carry "planted / honest". A cell that names neither leaves a cold agent to find them in a home section, or to invent them.
  - **Scan result.** A keyword scan (planted, liveness, mutant, negative control, placebo, foil, honest, defect, must fail, leaked) over each gate-key row's cell and its governing §64.5 or §66 predicate row found no such wording in 65 of 136 rows. This is an upper bound: BD-229's socket-refusal control is a false positive.
  - **Sample.** Ten of the 65 are in this sample. In two of them (BD-058 via §14.5's planted mg-mass kernel, BD-171 via G-VV-RGX-03's leaked future-price bit), the plan holds the pair and the cell only lacks a pointer. In four (BD-155, BD-236, BD-251, BD-276), no pair exists anywhere.
  - **Proposed check.** A pointer convention plus a warning in the checker, like R4's warning 5 at `check_gates.py:131–146`, turns this into a countable baseline. It is not fatal. It also builds on R4-cc_S-01, which rendered the gate key, without repeating it.
- **Generator:**
  - `tmpl.md:312–316` (§72.2 rule 2 source).
  - Checker follow-up: a warning 6, `gate_row_without_liveness`, counts gate rows that have neither planted/honest wording nor a `Liveness:` pointer.

```diff
-2. **One acceptance test, runnable.** The acceptance cell names the test and its threshold. Gate beads name the
-   planted defect that must fail and the honest control that must pass. For each `gate=` key the generator appends
-   `Produces G-X (§66.n predicate)` with its full arm and governing section. §66 delegates tier predicates to
-   §64.5. Named evidence keys cite their own predicate sections. The registered predicate governs under L-PRED
-   (§71.2 rule 4) and the cell can add fixtures and controls.
+2. **One acceptance test, runnable.** The acceptance cell names the test and its threshold. Gate beads name the
+   planted defect that must fail and the honest control that must pass, in the cell or as a pointer to the
+   paragraph or §64.5 arm that defines them (`Liveness: §14.5`, `Liveness: G-VV-RGX-03`); where the plan defines
+   neither, the cell says so with [U]. For each `gate=` key the generator appends
+   `Produces G-X (§66.n predicate)` with its full arm and governing section. §66 delegates tier predicates to
+   §64.5. Named evidence keys cite their own predicate sections. The registered predicate governs under L-PRED
+   (§71.2 rule 4) and the cell can add fixtures and controls.
```

### R5-cc_S2-11 · medium · MARGINAL: BD-048's title promises count and absence tests that its acceptance omits

- **Target:** `14_partXI.md` §72.7 WP-M0-03, BD-048 ("monotone derivation, count and absence tests"), plus the WP-M0-03 header `Plan sections:`.
- **Category:** clarity.
- **Rationale:**
  - **The acceptance tests only half the title.** The cell tests monotone union only. A stub that never checks a count passes, even though the title promises count and absence tests.
  - **The plan holds the missing facts.**
    - §7.6: "Counts and absences carry rights too … refused unless every contributing tenant is covered (C091 (i))"; a mixed-tenant result is readable only by an `Auditor` holding both; incompatible obligations refuse 508.
    - PO-RET-02 (§8.7, line 1469).
    - §12.9 (line 2275): "Mixed-tenant leak through a count or an absence | … | Refuse 301".
  - **A cold agent would not find them.** WP-M0-03's home sections (§9–§11, §52.4) include neither §7.6 nor §8.7.
  - **It is the G-RET-01 producer.** BD-048 is an ancestor of BD-292, the bead that records G-RET-01 ("PO-RET-01/02 as property tests on `forl-claim`").
- **Generator:**
  - `beads_a.txt:232` (A line of `@ rights`).
  - `beads_a.txt:220` (WP-M0-03 home field `§9–§11, §52.4` → `§7.6, §8.7, §9–§11, §52.4`).

```diff
-Owner crates: forl-claim (forecast registrations live in claim + store). Gates: G-M0-FORECAST; registered arms in
-§70.17. Prerequisite WPs: WP-M0-02. Plan sections: §9–§11, §52.4.
+Owner crates: forl-claim (forecast registrations live in claim + store). Gates: G-M0-FORECAST; registered arms in
+§70.17. Prerequisite WPs: WP-M0-02. Plan sections: §7.6, §8.7, §9–§11, §52.4.
-| BD-048 | 1 | Rights propagation on claims: monotone derivation, count and absence tests (FE-09) | BD-046, BD-035 | Property test (10⁴): a derived claim's obligations ⊇ the union of its inputs'; tenant/wall sets never shrink; an EIA-derived factor is marked internal (DR-08) and refuses public promotion. | e2e |
+| BD-048 | 1 | Rights propagation on claims: monotone derivation, count and absence tests (FE-09) | BD-046, BD-035 | Property test (10⁴) on `RightsLabel` derivation (§7.6): a derived claim's obligations ⊇ the union of its inputs'; tenant/wall sets never shrink (INV-DATA-07); an incompatible combination (share-alike with internal-only) refuses 508 on publish or pack. Count and absence tests (PO-RET-02; C091 (i)): a count or absence over walled claims carries their rights, so a mixed-tenant count read by either tenant alone refuses 301 and an `Auditor` holding both reads it. An EIA-derived factor is marked internal (DR-08) and refuses public promotion. These are the PO-RET-02 property tests BD-292 records for G-RET-01. | e2e |
```

### R5-cc_S2-12 · medium · MARGINAL: BD-073 names neither the guard's types nor its refusal, and the guard's verdict lives in a crate this WP cannot change

- **Target:** `14_partXI.md` §72.7 WP-M0-06, BD-073 ("the guard refuses pooled or disseminated outputs"), the WP-M0-06 header, and BD-035 as a companion.
- **Category:** consistency.
- **Rationale:**
  - **What the plan defines.** §50.9 defines `RefineryAtlasRow`. §52.5 defines `PublicationGuard { rules: [GuardRule; 6] }`, GRD-PUB-01..06, `ObservedEventCluster` (in forl-public at M0; radius and gap are DESIGN parameters) and refusal 513 for any guard failure.
  - **What a cold agent cannot see.** BD-073's cell names none of these, so an agent would invent its own refusal codes. §52.5 is not among WP-M0-06's home sections (§49.8, §50).
  - **The crate split.** The 513 row (assembled plan line 15734) and §49.3 (line 12960) put the verdict in `forl-src`, as `RightsOps::publishable_public`, raised at publish through `forl-public`. WP-M0-06 cannot change `forl-src` (§71.2 rule 1). BD-035, the `forl-src` rights bead and an ancestor of BD-073, does not name `publishable_public`, and a grep finds no Part XI row that does.
  - **The fix.** BD-073 owns the call site and the rule data, and BD-035 owns the verdict.
- **Generator:**
  - `beads_a.txt:362` (A line of `@ pubtab`).
  - `beads_a.txt:346` (WP-M0-06 home field `§49.8, §50` → `§49.8, §50, §52.5`).
  - `beads_a.txt:152` (A line of `@ src`, companion).

```diff
-Owner crates: forl-crosswalk, forl-public (site table). Gates: G-M0-CROSSWALK, G-M0-FIDELITY; registered arms in
-§70.17. Prerequisite WPs: WP-M0-05. Plan sections: §49.8, §50.
+Owner crates: forl-crosswalk, forl-public (site table). Gates: G-M0-CROSSWALK, G-M0-FIDELITY; registered arms in
+§70.17. Prerequisite WPs: WP-M0-05. Plan sections: §49.8, §50, §52.5.
-| BD-073 | 0 | `forl-public` site table with labels and the publication guard (C081, C109; FE-24) | BD-070, BD-048 | Each field labelled `Observed`, `Reported` or `Inferred` with banner; an unobservable public field refuses 202; the guard refuses pooled or disseminated outputs that create exposure the gym does not. | e2e refusal |
+| BD-073 | 0 | `forl-public` site table with labels and the publication guard (C081, C109; FE-24) | BD-070, BD-048 | `RefineryAtlasRow` (§50.9): each field labelled `Observed`, `Reported` or `Inferred` with banner; an unobservable public field refuses 202. Every public artifact passes `PublicationGuard` (§52.5: GRD-PUB-01..06) through BD-035's `RightsOps::publishable_public` before publish; a refused artifact fails 513, including pooled or disseminated outputs that create exposure the gym does not. `ObservedEventCluster` groups observed records with no status field; a cluster carrying an inferred status refuses 513, and a pure relay passes. | e2e refusal |
-| BD-035 | 0 | `forl-src`: `SourceCatalogRow`, vintages, rights sets, licence classes (FE-09, FE-23) | BD-034 | Rights are tenant/wall sets plus independent licence obligations. `TierCInternalCalibrationOnly` into a pack → 508; derived redistribution → 509; a fit on `ReferenceOnlyNoDerivedFit` (ASY-04) refuses. Property test (10⁴): a derived row never carries fewer obligations than its inputs. | e2e refusal |
+| BD-035 | 0 | `forl-src`: `SourceCatalogRow`, vintages, rights sets, licence classes (FE-09, FE-23) | BD-034 | Rights are tenant/wall sets plus independent licence obligations. `TierCInternalCalibrationOnly` into a pack → 508; derived redistribution → 509; a fit on `ReferenceOnlyNoDerivedFit` (ASY-04) refuses. Property test (10⁴): a derived row never carries fewer obligations than its inputs. `RightsOps::publishable_public(lane, guard)` (§49.3) returns the §52.5 guard verdict; a refused public artifact fails 513 (§60.9). BD-073 supplies the guard rules and the publish call site. | e2e refusal |
```

### R5-cc_S2-13 · medium · MARGINAL: BD-180 sits in a WP that cannot change its crate, and it states a retry rule the plan does not have

- **Target:** `14_partXI.md` §72.7 WP-M1-09, BD-180 ("two honest retries re-read before any new move").
- **Category:** consistency.
- **Rationale:**
  - **The crate split.** `ConstraintPassport` is defined in `forl-unitops` (§42.4; BD-111), and plans already bind passports (BD-127). What is left for BD-180 is passports on season constraints and the same-tick conflict record, which live in `forl-gym` (§34.3, §25.4). WP-M1-09 owns only `forl-recon`.
  - **Precedent.** R4-cc_S-16 moved BD-179 to WP-M1-08 for the same reason, and BD-180 belongs beside it.
  - **The invented rule.** The phrase "two honest retries" is not in the plan; a grep finds only BD-180. The plan's rule is `FORL-REF-702` `same_tick_conflict` with `fix = ReplanAfter { winner, at }` naming the winning `MoveId` (§34.3; §25.4).
  - **The omission.** The row also omits §42.4's liveness: reading a passport past `staleness_budget_ns` wakes its owner, and a stale passport cited by a card lowers the card's signal.
- **Generator:** move `beads_b.txt:410–412` (`@ passports`) out of the WP-M1-09 block and place it after `beads_b.txt:393` (the end of `@ lab`, in WP-M1-08), with the new A line. BD-181 keeps its edge.

```diff
 | BD-179 | 1 | Lab desk in the gym: LIMS requests with delays (DC-LAB, gym lane only) | BD-159, BD-144 | Requests cost time and money; results arrive by the observation clock; no real LIMS write exists. A request is an `InfoPurchase` move (§35.6) priced from the battery's KPI list (`PurchaseKind`) and charged to the season's `CostColumns`; a delivered purchase acknowledgement makes `expected_at` knowable and the value reads `Pending { expected_at }`, and the result arrives on the §24.4 lab channel (1–8 h; ASTM r/R noise). Tests: a read before `expected_at` refuses 510; without a request the value stays `Unknown`, never `Pending` (DR-I-T4; G-GYM-06 twin history); each purchase records its card-declared EVSI; `xtask check-deps` finds no `forl-dispatch-lims-req` edge in the gym closure. | e2e |
+| BD-180 | 0 | Constraint passports from M1 (P-16) | BD-111, BD-159 | Every binding constraint in a plan or season carries its `ConstraintPassport` (§42.4: origin, owner, value, evidence, `verified_at`, `staleness_budget_ns`). Liveness: a consumer reading a planted passport past its staleness budget wakes the owner, and a card citing it loses signal; a fresh passport wakes no one. A contested claim in one tick refuses 702 `same_tick_conflict` naming the winning `MoveId`, with `fix = ReplanAfter { winner, at }` (§34.3; §25.4); the loser replans after `at`. | e2e |
@@ WP-M1-09 table @@
-| BD-180 | 0 | Constraint passports from M1 (P-16) | BD-111, BD-159 | Every binding constraint in a plan or season carries its passport (source unit, owner, staleness). Record the same-tick winner and tick on 702/same_tick_conflict; two honest retries re-read before any new move. | e2e |
```

### R5-cc_S2-14 · low · MARGINAL: BD-011 archives something the plan never names and leaves out the reason for the capture

- **Target:** `14_partXI.md` §72.7 WP-WK0-01, BD-011 ("weekly and monthly series archived with their revision notes").
- **Category:** clarity.
- **Rationale:**
  - §49.7 corpus 3 is the "CEC Fuels Watch historical workbook retaining the north/south split", and its risk is "split removed under PRC 25364; the workbook link resolves to the current file".
  - The CSV row for ST-01 is weekly. Its route is Excel via `energy.ca.gov/media/6522`, and its `status_2026` is "regional filter removed … statewide '(All)' for recent weeks".
  - "Monthly series" and "revision notes" appear nowhere in the plan except in this row. A capture of the current statewide file passes the cell yet loses the only thing worth archiving, the north/south split.
- **Generator:** `beads_a.txt:45` (A line of `@ a_cec`).

```diff
-| BD-011 | 1 | Archive CEC Fuels Watch historical series (ST-01) *(exempt: archive)* | — | ARCHIVE pattern; weekly and monthly series archived with their revision notes. | archive |
+| BD-011 | 1 | Archive CEC Fuels Watch historical series (ST-01) *(exempt: archive)* | — | ARCHIVE pattern on §49.7 corpus 3: the historical weekly workbook that keeps the north/south `Region` split. The capture check confirms Region values other than statewide in historical weeks; if the link resolves only to the current statewide file, record `SOURCE_GONE` with the mirror tried (rule 9). | archive |
```

### R5-cc_S2-15 · low · MARGINAL: BD-218 omits the arms and the falsifier direction, and one arm cannot run at M2

- **Target:** `14_partXI.md` §72.7 WP-M2-01, BD-218 ("Run paired TOST on top-tier pools").
- **Category:** clarity.
- **Rationale:**
  - §39.5 (line 10535) names the arms: Planner+Scheduler merged or split, and "a centralized or per-site crude desk in W2". W2 is WP-M5-01, so at M2 only the first arm can run.
  - BET-13 (§3, line 829) is falsified when "the M2 integrated and siloed casts meet TOST equivalence within the predeclared MDE on top-tier pools".
  - "Top tier" means crude, reliability and blending (C065; line 639).
  - The plan holds all of this, and the row holds none of it. The bead is an observed readout, so this is low severity.
- **Generator:** `beads_c.txt:48` (A line of `@ iw26`).

```diff
-| BD-218 | 2 | IW-26 org-design ablation (BET-13 ablation arm) | BD-182, BD-214 | Run paired TOST on top-tier pools at the frozen §3 MDE. Record power, denominator and verdict. Missing power records Untested. | study |
+| BD-218 | 2 | IW-26 org-design ablation (BET-13 ablation arm) | BD-182, BD-214 | Same agents, Planner+Scheduler merged vs split (§39.5; the centralized vs per-site crude-desk arm needs W2 and waits for M5). Run paired TOST on the top-tier pools (crude, reliability, blending; C065) at the frozen §3 MDE: integrated and siloed casts meeting equivalence falsify BET-13's org-design arm. Record power, denominator and verdict. Missing power records Untested. | study |
```

### R5-cc_S2-16 · low · MARGINAL: BD-259 cites the phase summary instead of the inventory, and does not cite the split rules

- **Target:** `14_partXI.md` §72.7 WP-M3-04, BD-259 ("Records for every M3 row of §70.8; M4 epics split into beads").
- **Category:** clarity.
- **Rationale:**
  - §70.8 is the phase summary (Ships, Exit gates, Kills). The verdicts an exit may record come from the generated §70.17 inventory (§70.2 rule 1). BD-242 and BD-268 cite the inventory, and BD-268 also says "split into beads against the recorded verdicts".
  - The split rules exist but are not cited: §71.2 rule 5 (beads of one week or less, before any work is claimed) and §72.2 rule 7 (the last child keeps the epic's acceptance).
  - Where the children go is not stated anywhere. The DSL is the source and BD-036 imports the regenerated rows, so the + line says that, as a mechanism rather than a new rule.
- **Generator:** `beads_c.txt:287` (A line of `@ m3exit`).

```diff
-| BD-259 | 1 | M3 exit review | BD-242, BD-246, BD-245, BD-248, BD-250, BD-251, BD-252, BD-253, BD-257, BD-333, BD-298, BD-249 | Records for every M3 row of §70.8; M4 epics split into beads. Publish G-SP-07's admitted-oracle or Untested readout and re-run the phase PD matrix. | gate human wip |
+| BD-259 | 1 | M3 exit review | BD-242, BD-246, BD-245, BD-248, BD-250, BD-251, BD-252, BD-253, BD-257, BD-333, BD-298, BD-249 | Records the verdict of every required producer in the generated §70.17 M3 inventory (§70.2 rule 1). Splits the M4 epics against the recorded verdicts into beads of one week or less (§71.2 rule 5), the last child keeping the epic's acceptance (§72.2 rule 7); children are added to the epic's WP in the bead DSL, regenerated and imported by BD-036. Publish G-SP-07's admitted-oracle or Untested readout and re-run the phase PD matrix. | gate human wip |
```

---

## Scoring table (24 beads)

Columns are the same as round 4's. "Stub-proof?" asks whether the acceptance as written would fail a stub. "Plan holds?" asks whether the plan holds the facts the row is missing.

| Bead | Phase | WP | Start? | Named | Missing | Stub-proof? | Deps? | Plan holds? | Score | Proposal |
|---|---|---|---|---|---|---|---|---|---|---|
| BD-004 | WK0 | WK0-01 | Y | ARCHIVE pattern (rule 9), ICR components, two extractors, `archive_snapshots.toml` hashes | — | yes (second extractor; manifest counts) | yes (root) | — | READY | — |
| BD-011 | WK0 | WK0-01 | partly | ARCHIVE pattern, ST-01 | the north/south split (§49.7 corpus 3); "monthly series" and "revision notes" are ungrounded | **no** (a statewide file passes) | yes (root) | yes: §49.7, CSV ST-01 | NEEDS-TEXT | -14 |
| BD-280 | WK0 | WK0-03 | Y | G-DATA-SNAP-00 with BD-038, every receipt, the §70.17 inventory, red-on-gap rule | — | yes ("never counts a partial manifest") | yes | — | READY | — |
| BD-048 | M0 | M0-03 | partly | 10⁴ property test, union, DR-08 | count/absence tests (title), 301, 508, `Auditor`; §7.6 and §8.7 not home sections | **no** (a union-only test passes) | yes | yes: §7.6, §8.7, §12.9 | NEEDS-TEXT | -11 |
| BD-058 | M0 | M0-04 | Y | 10⁵ steps, HT/SRU/FCC, both ISAs, receipt digest, G-SP-01:M0 | planted kernel (in §14.5, the home section) | yes (via §14.5) | yes | yes: §14.5 | READY | (-10) |
| BD-069 | M0 | M0-05 | N | 902, fixture, live probe | ids, routes, PUDL mirror, API key, CSB from archive, FED-26; "P0" is wrong | **no** (any three ingestors pass) | **no**: BD-013 (CSB capture) absent; FED-26 consumers (BD-314, BD-220) unfed | yes: §48.5, §49.8, CSV | NEEDS-TEXT | -03 |
| BD-073 | M0 | M0-06 | partly | labels, banner, 202, guard intent | `RefineryAtlasRow`, `PublicationGuard`/GRD-PUB-01..06, 513, `ObservedEventCluster`; verdict's crate (`forl-src`) outside WP | partly (202 only) | yes (BD-035 ancestor) | yes: §50.9, §52.5, §49.3 | NEEDS-TEXT | -12 |
| BD-297 | M0 | M0-06 | Y | §66.3 corpus sizes, 513, differencing pairs, corroboration arm, GRD-PUB-03 audit, cargo tree | — | yes (half the corpus violating) | yes | — | READY | — |
| BD-126 | M1 | M1-03 | Y | FA pin, caps, budget, §66.2 receipts, fallback | 3,000-entry budget already [U] in row | yes (non-blocking prequal) | yes | — | READY | — |
| BD-140 | M1 | M1-01 | Y | four types, `DesignId`/`BatteryId` rule, seed test, K/S0 compile, ruling R4-9 | — | yes | yes | — | READY | — |
| BD-155 | M1 | M1-07 | partly | three units, §56 slice, Untested path, BD-259 readout | case count, sampling frame, pairs and modes, preregistration digest | **no** (a tiny easy set passes) | yes | **no**: count and frame absent from §3, §13.5, §66.4 | NEEDS-PLAN | -04 |
| BD-171 | M1 | M1-08 | Y | perturbation of undelivered lab, prices and hidden state; seal compile-fail | planted leak (via the §66.4 pointer to G-VV-RGX-03) | yes (via G-VV-RGX-03) | yes (BD-144, BD-133 ancestors) | yes: §64.5 | READY | (-10) |
| BD-180 | M1 | M1-09 | partly | passport fields, 702 `same_tick_conflict` | staleness wake and signal (§42.4), `ReplanAfter`; "two honest retries" ungrounded; crate (`forl-gym`) outside WP | **no** | yes | yes: §42.4, §34.3, §25.4 | NEEDS-TEXT | -13 |
| BD-187 | M1 | M1-10 | Y | α, power, ≥ 3 families, negative control, placebo, narrowed exit | — | yes | yes | — | READY | — |
| BD-324 | M1 | M1-07 | Y | p95, paired paths, scoped limit, whole refusal | — | yes (over-limit refusal) | yes (BD-283) | — | READY | — |
| BD-215 | M2 | M2-01 | partly | campaigns, power, G-VV-RGX-03, seed-reuse liveness | R, 500 submissions, CP ≤ 2α, α-spending planted defect (§38.6) | partly (governed by the weaker §66.5) | yes | yes: §38.6, §38.8 (not §66.5) | NEEDS-TEXT | -02 |
| BD-218 | M2 | M2-01 | partly | paired TOST, MDE, Untested | arms, falsifier direction, "top tier" pools; W2 arm is M5 | readout (observed) | yes | yes: §39.5, §3 BET-13, C065 | NEEDS-TEXT | -15 |
| BD-229 | M2-PILOT | M2-03 | Y (when triggered) | socket refusals, digest, no OT client, G-SEC-02 report | — | yes | yes | — | READY | — |
| BD-236 | M2-PUBLIC | M2-04 | N | three archetypes, D2270 hook | oracle ids (resolvable), case #8, solvent/anode oracles, IW-30 type, L1 card producer; crates outside WP | **no** | **no**: no producer for the L1 lubes and asphalt cards | **no**: case #8, solvent/anode oracles, IW-30 home | NEEDS-PLAN | -07 |
| BD-251 | M3 | M3-02 | partly (epic) | $0.10/bbl, scripted competitors, fixed volumes | MX3s design, slope load errors, planted mis-fit, decision-relevant prices, BET-MKT-02 | partly | yes | yes: §28.8, §28.9 | NEEDS-TEXT | -09 |
| BD-259 | M3 | M3-04 | partly | §70.8, epic split, G-SP-07 readout, PD matrix | §70.17 inventory, split rules (§71.2 rule 5, §72.2 rule 7), where children go | yes (§70.2 rule 1: Pending blocks) | yes | yes: §70.2, §71.2, §72.2 | NEEDS-TEXT | -16 |
| BD-267 | M4 | M4-04 | N (epic) | cards with sources, human budget | §23.4 limits, 409/410, INV-WF-02/03, KILL-WF-01 decision | **no** (two sourced cards pass) | yes | yes: §23.4–§23.11 (seed band [U]) | NEEDS-TEXT | -06, -01 |
| BD-270 | M5 | M5-01 | partly (epic) | Tag 50, hindcasts, G-MKT-05/07, §47.6 controls | KILL-GYM-W3 τ computation, KILL-MKT-03 | yes for the gate; **no** for the kill | yes | yes: §39.3, §28.9, §67.2 | NEEDS-TEXT | -05, -01 |
| BD-276 | M6 | M6-01 | partly (epic) | 1.5%, B1 target, known optima, KILL-M6-L3 receipt | §13.7 steps; planted phantom-optimum surrogate; the 1.5% quantity and norm and the speed target | **no** for the 1.5% arm | yes | **no**: 1.5% quantity and B1 target undefined | NEEDS-PLAN | -08 |

**Counts.**

- READY 10 (BD-004, BD-280, BD-058, BD-297, BD-126, BD-140, BD-171, BD-187, BD-324, BD-229).
- NEEDS-TEXT 11.
- NEEDS-PLAN 3 (BD-155, BD-236, BD-276).
- Stub-passable as written: 7 (BD-011, BD-048, BD-069, BD-155, BD-236, BD-267, BD-276), plus the kill half of BD-270.
- Dependency or producer gaps: 2 in the sample (BD-069; BD-236), plus BD-220 found through BD-069.
- Owner-crate placement (§71.2 rule 1): 3 (BD-073, BD-180, BD-236).
- Proposals: STRUCTURAL 9 (-01 to -09), MARGINAL 7 (-10 to -16).

---

## Patterns

1. **Kills are the last unbound registry.** Round 2 bound gates to producers and round 4 made each row show its gate. Kills got neither treatment. Twenty of the 41 §67.2 kills appear nowhere in Part XI, and the checker stops reading at `## 67.`. In this sample it is the main reason BD-267 and BD-270 are not READY. **One contract change: R5-cc_S2-01.**
2. **Facts defined outside Part XI do not reach the governing row.** L-PRED makes the registry row govern, so a fact fixed or minted only in a Part I–IX section never reaches the bead. Three cases turned up:
   - G-GYM-05 was fixed in §38.6 in round 1, but §66.5 kept the old predicate (-02).
   - §52.6 tags the unit-event monitor M0, yet no bead ingests FED-26 and §70.4 does not ship it (-03).
   - BET-MKT-02 was minted in §28.9 with no §3 row and no producer (-09).

   A cheap sweep for the integrator: grep every `BET-*`, `KILL-*` and `G-*` id minted in Parts I–IX against §3, §66 and §67, and diff each §66 predicate against its home section's statement **[U: not run in full here]**.
3. **Gate cells without a liveness pair.** §72.2 rule 2 already demands a planted defect and an honest control, but nothing enforces it. Up to 65 of 136 gate-key rows have no such wording in the cell or in their predicate row. Where the plan holds the pair, a pointer is enough (BD-058, BD-171). Where it does not, the row should say [U] rather than stay silent (BD-155, BD-251, BD-276). **The one §72 convention: R5-cc_S2-10.**
4. **Undefined quantities only the plan can fix.** The NEEDS-PLAN beads (BD-155, BD-236, BD-276) are all missing a denominator or metric that a predicate cites: BET-01's frozen case count, §66.5's "case #8" and the oracles for two products, and §66.6's "1.5% at the B1 speed target". Round 4's NEEDS-PLAN set had the same shape (BD-096 instances, BD-311 "3-pass", BD-332 comparables).
5. **Owner-crate placement recurs at round 4's rate: 3 of 24.** This round's cases are BD-073, BD-180 and BD-236; round 4's were BD-079, BD-179 and BD-328. Each was fixed per bead. Round 4 left the BD-036 owner-crate lint as a **[U]** follow-up, and the recurrence argues for building it. It is not proposed again here.
6. **Row text the plan does not support.** Three rows contain claims with no source in the plan: BD-011's "monthly series … revision notes", BD-180's "two honest retries" and BD-069's "P0". All three are fixed by MARGINAL row edits.
7. **What works.**
   - R4's conventions are visible in every sampled row: the `Produces …` keys, `Plan sections:`, `bd_nnn` tests, P lines and the ARCHIVE rule 9.
   - The graph checks are clean: `check_beads.py` reports 347 beads, 1,051 edges, 0 cycles and 0 weak rows, and `check_gates.py` reports 0 findings with warning 5 at 0 of 284.
   - Five beads can be started cold with nothing but the row: BD-004, BD-187, BD-280, BD-297 and BD-324.

## Comparison with round 4

| Measure (24-bead sample, same protocol and quotas) | Round 4 | Round 5 |
|---|---:|---:|
| READY | 4 | **10** |
| NEEDS-TEXT | 15 | 11 |
| NEEDS-PLAN | 5 | 3 |
| Stub-passable as written | 9 | 7 |
| Dependency or producer gaps | 6 | 2 (+1 found downstream) |
| Owner-crate misplacement | 3 | 3 |
| Proposals | 25 | 16 (9 STRUCTURAL, 7 MARGINAL) |

- **What the READY gain shows.** READY went from 4/24 (17%) to 10/24 (42%). This fits R4's four conventions (gate keys shown, home sections, default test, P lines) doing what round 4 predicted. Seven of the ten READY beads are gate beads whose cells name their controls or cite a section that does.
- **How strong the evidence is.** The samples are disjoint and small. Fisher's exact test on 4/24 against 10/24 gives p = 0.11, so the gain is suggestive rather than conclusive.
- **What did not improve.** The NEEDS-PLAN share barely moved (5 to 3), and those gaps are plan-level quantities that no Part XI convention can supply.
- **Is the plan at steady state?** For bead mechanics, yes. For the delivery contract, not yet: the kill binding (-01) and the predicate drift (-02, -03, -09) are structural. They are few, local, and each is one edit to a rule or a row.

PASS REVIEW DONE reviews/R5_cc_S2.md
