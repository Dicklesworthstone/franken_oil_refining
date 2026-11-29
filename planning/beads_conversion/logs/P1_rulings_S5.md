# P1 rulings, slice S5 (G12 M3 books, packs and MX2; G13 M4 integrity, scheduling, capital, workforce and studio; G14 M5 company and market, M6 heavy physics)

Ruling agent: P1 S5. Inputs: `logs/stage2_G12.md`, `logs/stage2_G13.md`, `logs/stage2_G14.md`, `logs/P1_deferred.md`,
`logs/P1_lead_decisions.md`, `LEAD_INTEGRATION_LOG.md` (rows from "EDR round closed"; no applied lead erratum touches an
S5 item), and the live br beads. Plan facts were checked against `plan_parts/` and `PLAN_SPINE.md`.

- **Item ids.** Each numbered inconsistency in a log is `<group>-I<n>`. A group's "Open questions for the lead" are merged
  into the inconsistency they restate:
  - G12: Q1→I6, Q2→I5, Q3→I4, Q4→I10, Q5→I1, Q6→I18.
  - G13: Q1→I1 and I9, Q3→I8.
  - G14: Q1→I8, Q2→I11, Q3→I3, Q5→I7.
- **Distinct questions.** The questions that restate nothing keep a `Q` id: G13-Q2, G13-Q4 and G14-Q4.
- **Deferred items.** Each `P1_deferred.md` row is `D<n>` in file order. Six rows target G12–G14 beads. Three rows
  target G11 beads (BD-329, BD-242, BD-235), and no other slice marked them applied (S4 ran before the file existed), so
  this slice applied them too.
- **Labels in the beads.** Every bead edit carries the label "P1 ruling S5 <item>". The deferred items are labelled
  "P1 ruling S1 <item>, applied … by P1 slice S5".
- **Writes.** Every description and acceptance rewrite used `br update --if-unchanged <updated_at>`, retrying on
  conflict. The description files are `desc_p1/<ref>.md`; no other slice had written any of them.

## New refusal subcase keys (principle 2; no number minted; exit = family row's exit)

| Subcase key | Family row (§60.9) | Class | Exit | Raised by | Fix | Items |
|---|---|---|---|---|---|---|
| `trading_effect_tags_missing` | 821 `contract_incomplete` | Commercial | 3 | forl-contract (INV-CON-03 precheck) | `SupplyInput { field: trading_effect_tags }` | G14-I7 |
| `position_limit_exceeded` | 704 `hard_requirement_breach` | StudyLaw | 7 | forl-contract (INV-CON-03, post-effect aggregate) | `NarrowDomain` | G14-I7 |
| `w2_site_count_out_of_range` | 902 `input_schema_unsupported` | Substrate | 5 | forl-world `multi-site` manifest loader | `NarrowDomain` | G14-I7 |
| `hypothesis_coupling_outside_dev` | 213 `calibration_required` | Evidence | 3 | forl-workforce (battery load) | `SupplyInput { field: truth_coupling }` | G13-I1 |

The slice also uses keys that are already registered:

| Key | Use | Items |
|---|---|---|
| 715 `study_parameter_undeclared` and 715 `operating_characteristic_undeclared` (S4 keys) | the material rank-flip threshold, the seed-noise band, f_min, G-INTEG-06 band levels, and their OCs | G12-I11, G13-I9 |
| 510 subcase `registration` | a parameter frozen after results were visible | G12-I11, G13-I9, G14-I6 |
| 601 `gate_run_scope_mismatch` (exit 8) | an earlier-phase kill record offered for a later scope; a G-M5-MARKET coverage gap | G12-I1, G13-I12, G14-I4 |
| 306 `reservation_conflict` (exit 6) | the FX-EDR-08 loser | G12-I19 |
| 508 `use_grant_missing` / `use_action_not_granted` (FE-37) | PSPLIB acts without a grant | G13-Q2 |
| 506 `input_missing_or_unreadable` (exit 5), naming the field | an empty W2 policy slot (`company_policies.<slot>`); a protocol without its method row (`test_method_id`); the PSPLIB subset (`psplib_j30_subset`); the oracle corpus (`oracle_corpus`); the archetype timing digest (`archetype_timing_digest`); unnamed or absent WK0 rows | G14-I7, G12-I6, G13-Q2, G12-I12, G13-I6, D3, D4 |

## Operating characteristics (principle 5)

No S5 item states a full design (n, threshold, p_good and p_bad), so no OC could be computed. Each one stays [U] with the
fail-closed rule: the `StudyDecl` declares the OC before the run, or the run refuses 715
`operating_characteristic_undeclared`. This applies to:

| Decision | Bead |
|---|---|
| KILL-WF-01 seed-noise band decision | BD-267.4 |
| KILL-INTEG-PSTAR k/n < f_min | BD-351 |
| G-INTEG-06 band test | BD-315 |

## Rulings

| Item | Question | Ruling | Principle | Plan quote | Beads changed |
|---|---|---|---|---|---|
| G12-I1 (+Q5) | KILL-FA-01: is BD-126 or BD-245 the decider, and does BD-245 carry `kill:KILL-FA-01`? | BD-126 stays the decider of record and keeps the only `kill:KILL-FA-01` label. BD-245 carries the disposition (the fallback evidence and the blocker list). BD-245.2 writes a new record scoped to M3 and the candidate, which never overwrites the M1/M2 records. BD-259 reads only that record. An earlier-scope record offered for M3 refuses 601 `gate_run_scope_mismatch`, and with no M3 record the decision is Pending. Erratum to the §70.17 BD-245 row. | 1 | §70.17: "\| KILL-FA-01 \| M1 \| BD-126 \| Fired, NotFired or Pending (§70.2 rule 6) \|"; BD-245 row: "G-M3-FA and the KILL-FA-01 disposition" | BD-245.2 forl-faprod-2-bncd; BD-259 forl-m3exit-2smt |
| G12-I2 | The XT gates are "Pass" in the index but "observed" in the inventory | Observed at the M3 exit (ADR-029; §70.2 rule 12). "Pass" is the track's own admission condition. BD-259's note is now binding, and an erratum fixes the index rows. | 1 | M3 inventory: "observed: recorded if available, never blocks (FE-04)" | BD-259 forl-m3exit-2smt (note made binding) |
| G12-I3 | WP-M3-04 lists only "M3-03" as prerequisite | The bead graph governs. An erratum lists WP-M3-01, -02 and -03 as prerequisites and WP-M3-05 as observed. | 1 | §70.17: "Tables are generated from the bead graph" | — |
| G12-I4 (+Q3) | Should BD-254 be marked optional? | No. The plan never calls BD-254 optional, and marking it so would loosen a deliverable. It is a required M3 bead but not an exit prerequisite (not in the §70.17 inventory, not upstream of BD-259). Until it closes, no surface claims corpus search. BD-256 records BET-17 whenever it runs. BD-254 produces no gate, so it gets no inventory row. Errata amend the WP-M3-03 name and the §70.1 M3 row. | 8 | WP-M3-03 name: "BD-255/256/258 are optional public continuations and do not block BD-259" | BD-254 forl-search-w9f9 |
| G12-I5 (+Q2) | Should BD-355 block on BD-354 (§60.3 `lab` dep)? | Yes. §60.3 is the canonical home for crate deps. Edge BD-355 → BD-354 added: BD-354 is M1, the edge creates no cycle, and the pair was already reachable transitively. BD-355 now lists the full §60.3 row and checks it with `xtask lint deps`. A comment on BD-354 names the new consumer. Errata to §43.9 "crates crossed" and the §72.7 BD-355 deps. | 1, 3 | §60.3: "plan, opt, contract, tankage, ledger, warrant, claim, gym-contract, lab, calib, registry, runtime; treasury (M3)" | BD-355 forl-compilescaf-x3l8; BD-354 forl-labscaf-15vj (comment) |
| G12-I6 (+Q1) | What is "the full §20.13 protocol set"? Are CCR and MCR one card each? | The set is closed: D5191, D4737 Procedure A, D613, D6890, the CCR card and the MCR card. CCR and MCR are separate keys with one card each. No standard number or edition is invented. A card loads only with a `test_methods.toml` row naming standard, edition and domain, else 506 naming `test_method_id`, and that protocol stays Pending. Anything else needs a §20.13 amendment; an erratum enumerates the set. | 1, 6, 8 | BD-370 acceptance: "Extends BD-360's slice to the full §20.13 protocol set" | BD-370 forl-labfull-zlnz |
| G12-I7 | P-20 is defined only in App. D.3 | Confirmed: App. D.3 item 9 is the definition. | 1 | App. D.3 item 9: "Specialty archetypes first-class; chemistry boundary at base oils and asphalt" | — |
| G12-I8 | Does BD-247 decide KILL-GYM-SEAT? | Confirmed: BD-247 only stages the fixture, and BD-269 decides the kill at M5. | 1 | KILL-GYM-SEAT: "M5, fixture M3"; BD-247: "Stage the M5 co-player swap fixture" | — |
| G12-I9 | The G-M3-FA alias | Confirmed: the canonical key is G-M3-FA, and the alias is quoted only. | 1 | §66.6: "(= G-SUB-FA production)" | — |
| G12-I10 (+Q4) | Should BD-130 block BD-249? | The import already made BD-249 → BD-130 a blocking edge (trigger producer, §72.2 rule 6). BD-249.1, which resolves the trigger, now carries the same edge (BD-130 is M1; no cycle). Both beads' inputs are updated. Erratum adds BD-130 to the §72.7 BD-249 deps. | 3 | BD-249: "Split on the BD-097 miss once BD-129 closes, or on the BD-130 latency miss" | BD-249.1 forl-simplex-1-lcup (edge + text); BD-249 forl-simplex-t810 |
| G12-I11 | "Material" rank flip has no threshold | It stays [U]. The battery manifest declares it, frozen by digest before the sweep. Undeclared refuses 715 `study_parameter_undeclared` naming `material_rank_flip_threshold`, and a late threshold refuses 510 `registration`. Guidance only: 0 (any flip). Erratum to the §64.5 G-VV-RGX-05 row. | 6 | G-GYM-08 (as logged): a "material" rank flip, no global threshold stated | BD-252.2 forl-mcgate-2-cgvr |
| G12-I12 | G-M3-SIMPLEX-P and G-SG-05 name no planted case | Planted cases are binding, because §70.2 rule 5 requires a planted-defect and an honest-control result on every `GateRunRef`. G-M3-SIMPLEX-P: a wrong pivot tie order and a scaled-space certificate (must fail), and canonical ties with original-scale certificates (must pass). An undeclared corpus refuses 506 `oracle_corpus`. G-SG-05:M3: TUI exit or `fix` drift, a missing schema field and a forged island handle (must fail), and one registry digest (must pass). A run without these results is not recorded as the gate. Errata to the §66.6 G-M3-SIMPLEX-P and §66.4 G-SG-05 rows. | 8 | §70.2 rule 5: "Each gate result is an immutable, scoped `GateRunRef` (§66.1; FE-41): the planted-defect result, the honest-control result, …" | BD-249 forl-simplex-t810; BD-249.3 forl-simplex-3-2esq; BD-249.4 forl-simplex-4-nl1d; BD-253 forl-tui-lypb; BD-253.2 forl-tui-2-bq5s |
| G12-I13 | FA lacks BBL60, so the trigger currently holds | Confirmed as a FACT risk. No outcome is pre-decided, and the kill is decided on the production candidate (G12-I1). | 1 | §59.6: FA's unit registry has "no BBL60" | — |
| G12-I14 | §70.8 "Clarabel permanent" | FE-17 and §67.2 govern (Clarabel only if OPEN-OWN-17 admits it). Erratum to §70.8. | 1 | §70.8: "B5 and meta say "Clarabel permanent"" | — |
| G12-I15 | BET-WAR-3 vs BET-WAR-03 | One bet, with canonical id BET-WAR-03. Every record uses that id, and the title keeps the plan wording until the erratum to the §72.7 BD-257 title. | 1 | §66.6 and §45.5: "BET-WAR-03" | BD-257 forl-war06-l3hx |
| G12-I16 | §70.1 lists BD-243–BD-259 as M3 beads | The §70.17 inventory governs exit prerequisites. Erratum: §70.1 marks BD-247 and BD-254–BD-258 as not exit prerequisites. | 1 | §70.1: "BD-243–BD-259" | — |
| G12-I17 | The M3 PD denominator is not stated | Derived 7/7 (PD-01..06 and PD-08), labelled as derived in BD-259. S4's G11-I10 §64.6 erratum (explicit per-phase PD lines) covers it, and an erratum adds the M3 line. | 1 | §64.6 (no M3 line) | — |
| G12-I18 (+Q6) | Should BD-259 amend or re-split the M4 children? | Amend, never re-split (binding, no longer Guidance). The children of record are BD-260.1–.4, BD-263.1–.3, BD-264.1–.4, BD-267.1–.4, BD-347.1–.2 and BD-334.1–.3. The exit re-scopes, adds (next free k) or holds a child, and never deletes or recreates one. The acceptance-holding child stays last. The DSL keeps the same refs, so BD-036 creates no duplicates. | 1, 8 | BD-259: "Splits the M4 epics"; "each child is one week or less, and the last child keeps the epic's acceptance" | BD-259 forl-m3exit-2smt |
| G12-I19 | `reservation_conflict` has no number | It is 306 subcase `reservation_conflict` (Authority, exit 6; fix `ReplanAfter`), raised by forl-warrant on the CLI path and by forl-warrantd at M2, per the lead's §60.9 EDR key table. Erratum to the FX-EDR-08 text in Part VI. | 2 | §60.9 EDR key table: "`reservation_conflict` \| 306 cumulative envelope \| Authority \| **6** \| forl-warrant …" | BD-363 forl-xt06-hma3 |
| G13-I1 (+Q1 part 1) | Is dev-only `DevHypothesis` coupling an acceptable reading of OPEN-WF-01? | Yes, as the binding reading. No scored, sealed, confirmation, pilot or published path has coupling until validation. Coupling runs only on dev batteries for KILL-WF-01 and G-WF-03 liveness, and the flag is part of `DesignId`. A non-dev battery with `DevHypothesis` refuses 213 `hypothesis_coupling_outside_dev`. NotFired never validates the coupling. Errata to §23.10 and §23.12. | 1, 8 | §23.12: "hours rules hard; fatigue model diagnostic only, no truth coupling until validated"; §23.10: "error-hazard coupling in truth" | BD-267.2 forl-wf-2-pjxz; BD-267.4 forl-wf-4-7ahh; BD-334.2 forl-m4records-2-k61o |
| G13-I2 | ORC-15 values unstated | Confirmed: BD-263.3 reproduces the cited paper's values once they are pinned, and none is invented. | 6 | §70.9: "G-M4-SCHED (Lee et al. Examples 1–4 [U: citation detail in §26], mass < 1e-9)" | — |
| G13-I3 | MARKED-SEASON-CHECKS has no §66 key | It binds to the §66.6 "Marked-season checks" row and the §37.5 predicate. BD-262's M4 rerun record is binding. Erratum keys the §66.6 row. | 1 | produced "(§37.5 predicate)"; §66.6 row "Marked-season checks" | BD-262 forl-marks4-rsu3; BD-268 forl-m4exit-hqae |
| G13-I4 | W-4 has no §66 row; §56 places W-4 at M5–M6 | The M4 review records readiness only, and use stays at M5–M6. Erratum adds a W-4 readout row citing §56 RECONV. | 1 | §56.1 UA-FORL-28: "W-4 stays gated; BET-01/19 use the oracle-only slice \| M4" | BD-323 forl-reconvreview-esnt |
| G13-I5 | G-INTEG-04 is a pointer | Confirmed: no separate key; it runs inside BD-334.3's RGX-01 arm. | 1 | §66.9: "*Pointer to G-VV-RGX-01.*" | — |
| G13-I6 | Layering for composition (K cannot import E) | Composition sits in forl-world (E), and BD-347's placement is now binding: RCPSP in forl-plan `scheduling`, composition in forl-world `workforce`. §60.3 lists no `integrity` dep for forl-world, so the edge forl-world → forl-integrity (E→K, M4) must be declared in `registries/crates.toml` and pass `xtask lint deps`; erratum to §60.3. Archetype timing is read as a digest-pinned artifact with no crate edge (506 `archetype_timing_digest` on mismatch). | 1, 4 | §60.2 layering (K never imports E); §60.3 forl-world deps (no `integrity`, no `archetype`) | BD-260.3 forl-integ-3-yagw; BD-347.1 forl-studio-1-4n9p; BD-347.2 forl-studio-2-2rqi |
| G13-I7 | G-WF-04 phase: M1 vs M1/M4 | §66.9 governs (M1 warrant arm; M4 workforce arm), and BD-334.2 produces the M4 port. Erratum to the §23.11 row. | 1 | §66.9: "M1 (warrant arm); M4 (workforce arm)" | — |
| G13-I8 (+Q3) | Which ADR carries the W-4 disposition? | A new spine ADR, numbered at ruling time (ADR-029 exists, so ADR-030 or later; no number reserved), citing ADR-019 and ADR-022 and naming the receipt digest and FS revision. The RECONV / UA-FORL-28 row in `owner_rulings.toml` moves to `Ruled{adr}`, enforced by the §69.1 lint. Default until then: W-4 gated, oracle-only slice. Owner item. Erratum: §69.1 "after ADR-028". | 1, 7, 8 | §69.1: "A ruling is recorded as an ADR, continuing the spine's sequence after ADR-028" | BD-323 forl-reconvreview-esnt |
| G13-I9 (+Q1 part 2) | Who sets KILL-WF-01's seed-noise band? (Also f_min and the G-INTEG-06 band levels.) | The band is set by the KILL-WF-01 study registrant, the role owning BD-267.4, under §23.11's "decided by BD-267". It is frozen by digest before any replay, and a data-derived width is allowed only as a fully frozen procedure. Undeclared refuses 715 `study_parameter_undeclared`, late refuses 510 `registration`, and the OC is [U] (715 `operating_characteristic_undeclared`). The same rule applies to f_min (BD-351, where a replay before the freeze is now 510 `registration` rather than an unregistered check) and to the G-INTEG-06 band level and cross-class rule (BD-315). | 5, 6, 8 | §23.11: KILL-WF-01 ranks "with and without coupling", decided by BD-267; §67.2 KILL-INTEG-PSTAR: "less than the pre-declared fraction" | BD-267.4 forl-wf-4-7ahh; BD-351 forl-integ-pstar-1xu8; BD-315 forl-upsetplaus-hce5 |
| G13-I10 | M4 G-XT gates are "Pass" in the index | Observed (ADR-029; §70.2 rule 12). BD-268's note is now binding, and an erratum fixes the index rows. | 1 | "\| M4 \| G-XT-07 \| BD-364 \| Pass \|" vs "observed: recorded if available, never blocks (FE-04)" | BD-268 forl-m4exit-hqae |
| G13-I11 | PD-07 producer: BD-268 or BD-334? | The gate-to-producer index governs: BD-334.3 produces PD-07, and BD-268 records the 8/8 matrix. Erratum to the BD-298 row. | 1 | BD-298: "BD-268 adds PD-07 after the FOIL-1 slice" | — |
| G13-I12 | KILL-GYM-MARK: M2 decider, listed among M4 kills | BD-216 stays the decider of record. BD-262 writes new M4-scoped rerun records citing BD-216, and BD-268 reads only those. An M2 record offered for M4 refuses 601. | 1 | §70.17: "\| KILL-GYM-MARK \| M2 \| BD-216 \|"; §67.2: "M2/M4" | BD-262 forl-marks4-rsu3; BD-268 forl-m4exit-hqae |
| G13-I13 | G-TA-02's owner crate forl-archetype is not in WP-M4-04 | Confirmed: BD-347.2 depends on BD-188, and the archetype output is read as data (G13-I6). Erratum adds forl-archetype to the WP-M4-04 crates. | 4 | §66.6 G-TA-02 owner crates "forl-plan (scheduling), forl-integrity, forl-archetype" | BD-347.2 forl-studio-2-2rqi |
| G13-I14 | §67.2 rows have 4 cells under a 5-column header | Not a defect. The rows sit in the separate four-column table of kills minted in other Parts, and the defining Part (§23.11, §32.7, §21.13) is authoritative. BD-268 says so. | 1 | §67.2: "Kills minted in other Parts (the defining Part is authoritative)" | BD-268 forl-m4exit-hqae |
| G13-Q2 | Which PSPLIB J30 instances have cleared terms? | Owner item. Plan default applied: the external arm stays Pending, so G-TA-01 cannot Pass, studio outputs stay `ModelledUncalibrated` and DC-CAT-TA-TIME stays inactive. Every act needs a `UseGrant` (508 `use_grant_missing` / `use_action_not_granted`), and the subset is frozen by digest (506 `psplib_j30_subset`). | 6, 7 | §66.6 G-TA-01: "on a PSPLIB J30 subset with cleared instance terms [U]; keep the external arm pending if unavailable"; §21.10: "Until G-TA-01 passes, studio outputs are `ModelledUncalibrated` and `DC-CAT-TA-TIME` is inactive" | BD-347.1 forl-studio-1-4n9p |
| G13-Q4 | Should BD-334's children carry sibling edges? | No. None consumes another's output, so an edge would be no real need (principle 3). | 3 | §72.2 (edges for real dependencies) | — |
| G14-I1 | KILL-MKT-03 fallback: MX2 vs MX2/MX3s | §67.2 is the kill's canonical home: capital seasons use MX2 only. BD-270.5's note is binding. Erratum to §28.9. | 1 | §67.2: "Capital uses MX2 under §67.2"; §28.9: "MX2/MX3s" | BD-270.5 forl-mx3l-5-l42i |
| G14-I2 | KILL-M5-SCALE unit: §33.3 vs §66.6/§67.2 | §66.6/§67.2 govern ("< 2 deployment sites and < 3 teams"). Erratum to §33.3. | 1 | §67.2: "< 2 deployment sites and < 3 teams (G-M5-ADOPT's unit)" | BD-335 forl-adopt5-09pz (note) |
| G14-I3 (+Q3; = D1, D2) | Who decides KILL-M5-SCALE: BD-274 or BD-335? | BD-335 decides (the §70.17 decider), and BD-274 records the decision unchanged and never recomputes it. Errata to the BD-274 title wording and to §71.3, which moves KILL-M5-SCALE from WP-M5-02 to WP-M5-01. | 1 | §70.17: "\| KILL-M5-SCALE \| M5 \| BD-335 \| Fired, NotFired or Pending (§70.2 rule 6) \|"; §71.3 WP-M5-02 gates "G-M5-AUTH, BET-14b, KILL-M5-SCALE" | BD-274 forl-m5exit-hrww; BD-335 forl-adopt5-09pz |
| G14-I4 | G-MKT-05/07: BD-336 or BD-270? | BD-336 writes the canonical `GateRunRef`s, and BD-270.5 cites them as G-M5-MARKET arms. An edge BD-270.5 → BD-336 would deadlock (BD-336 blocks on the BD-270 epic), so this is a run-time input instead: BD-274 accepts G-M5-MARKET only when BD-336's records cover every MX3L battery-version digest, else 601. Stated in BD-270.5, BD-274 and BD-336. | 1, 3 | §70.10: G-M5-MARKET "its conduct arm is G-MKT-07 with §47.6 controls on every MX3L battery version" | BD-270.5 forl-mx3l-5-l42i; BD-274 forl-m5exit-hrww; BD-336 forl-m5records-iva3 (comment) |
| G14-I5 | Seat-swap value basis: B2-relative vs BL-LP-relative | §67.2 governs (BL-LP-relative), as BD-269.4 already does. Erratum to §33.3. | 1 | §67.2 KILL-GYM-SEAT (BL-LP-relative); §33.3: "B2-relative value" | — |
| G14-I6 | G-M5-ADOPT team eligibility has no rule | The rule is [U] and is not invented. It is frozen by digest before any team is counted (510 `registration` if late or absent), and without it the team arm, gate and kill are Pending. Owner item. | 6, 7 | §66.6: "eligible institutional/research teams" | BD-335 forl-adopt5-09pz |
| G14-I7 (+Q5) | Refusal codes for INV-CON-03 and the W2 site count | No code minted. INV-CON-03 refuses 821 `trading_effect_tags_missing` (exit 3) or 704 `position_limit_exceeded` (exit 7). A W2 site count outside 2–5 refuses 902 `w2_site_count_out_of_range` (exit 5), and an empty policy slot refuses 506 naming `company_policies.<slot>`. Erratum to the §60.9 key table. | 2 | §60.9: "\| 821 … \| contract_incomplete … \| Commercial \| 3 \|"; "\| 701–707 … hard_requirement_breach … \|"; "901–905 … input_schema_unsupported (5)" | BD-270.2 forl-mx3l-2-5389; BD-269.1 forl-w2-1-28hi |
| G14-I8 (+Q1) | Where does the OPEN-M6-01 record live? (The 1.5% metric and speed target are undefined.) | In BD-274 (the M5 split), written as the OPEN-M6-01 row of `registries/owner_rulings.toml` with deciding role, `decide_by = {bead: BD-274}`, default and deciding evidence. The ruling is an ADR. BD-276.4 reads only that row and its ADR, and is Pending under `Default`. No metric, norm, domain, speed target or limit is invented. Owner item: the deciding role and the terms. Erratum to the §69.6 OPEN-M6-01 row. | 1, 6, 7 | §66.6 G-M6-CALDOWN: "L3 → L1 error < 1.5% at the B1 speed target [U: quantity, norm, domain and speed target] … OPEN-M6-01, recorded as an OPEN decision at the M5 split"; §69.6: "the admitted L1/L2 path governs every claim meanwhile" | BD-274 forl-m5exit-hrww; BD-276.4 forl-caldown-4-spgs |
| G14-I9 | "The other B5 M6 models" are not enumerated | Exactly the §16.2.8 L2/L3 cells. A unit outside that table is not admitted or claimed at M6. Erratum to the §72.7 BD-275 acceptance. | 1, 8 | BD-275: "inside-out columns, 5–10-lump FCC and the other B5 M6 models" | BD-275 forl-l3-ln36 |
| G14-I10 | L2/L3 wording differs between §13.4 and §16.2.8 | §16.2.8 (the master table) governs. Erratum to §13.4. | 1 | §16.2.8 crude L2 "inside-out + side strippers" vs §13.4 "FI + pumparound balance, ~20 flashes at 40 lumps" | — (BD-275 note, G14-I9) |
| G14-I11 (+Q2) | BD-275 is missing from the M6 inventory | Edge BD-288 → BD-275 added (real need; no cycle; same phase), and BD-288 reads BD-275.4's admissions directly and checks them by digest. A comment on BD-275 names the consumer. Errata to the §70.17 M6 inventory row (with permitted verdict) and the §72.7 BD-288 deps. | 1, 3 | §70.17 M6 inventory (no BD-275 row); BD-276 consumes BD-275's receipts | BD-288 forl-m6exit-d6la (edge + text); BD-275 forl-l3-ln36 (comment + text) |
| G14-I12 | G-M6-REPLAY has no standalone row | Not a defect: §66.6 has the row "\| G-M6-REPLAY (= G-SUB-REPLAY at L3) \| M6 \| K \| …", and the §66.2 G-SUB-REPLAY row governs the `:M6` arm. BD-278 quotes both. No erratum. | 1 | §66.6: "(= G-SUB-REPLAY at L3)" | — |
| G14-I13 | §70.11 vs §67.2 "offline oracles" wording | Read together, strictly: when KILL-M6-L3 fires, neither L3 nor an external simulator feeds a scored or published path. Erratum aligns §70.11. | 8 | §70.11: "external simulators as offline oracles only"; §67.2: "offline oracles only" | BD-288 forl-m6exit-d6la |
| G14-I14 | GATE-M6-EXT vs G-M6-EXT naming | Not a defect: `GATE-<X>` is the registered alias of `G-<X>` (ADR-006), and the beads use the canonical §66 ids (G-M6-EXT, G-M6-CALDOWN). No erratum. | 1 | §66.1 grammar: "aliases: `GATE-<X>` ↔ `G-<X>` (ADR-006)" | — |
| G14-Q4 | Should the BD-271.3 → BD-273 edge stay? | Keep it. It is real reuse of the G-M5-AUTH harness: a conditional consumer blocking on a non-conditional producer, in the same phase, with no cycle. It never pulls BD-271 into the exit, and BD-271.3 stays held until its trigger. No change. | 3 | §72.2 rule 6 (conditional beads held) | — |
| D1 (S1 G01-33) | BD-274 records KILL-M5-SCALE as decided by BD-335 | Applied together with G14-I3. | 1 | as G14-I3 | BD-274 forl-m5exit-hrww |
| D2 (S1 G01-33, G01-Q11) | BD-335 decides KILL-M5-SCALE and names its WK0 rows | Decider applied with G14-I3. WK0 inputs named: the `owner_rulings.toml` row OPEN-OWN-03 and the cited G-M2P `gate_runs.toml` rows; no archive or forecast-index row is read. An unnamed or absent row refuses 506 before the run. | 1, 6 | BD-001: "`registries/owner_rulings.toml` with every default in force" | BD-335 forl-adopt5-09pz |
| D3 (S1 G01-Q11) | BD-329 names its WK0 rows | Applied (G11, not applied by any other slice): `owner_rulings.toml` rows OPEN-OWN-02 and OPEN-OWN-04 by id and digest; no archive row is read; unnamed or absent refuses 506. | 6 | as D2 | BD-329 forl-seedpk-xi3l |
| D4 (S1 G01-Q21) | BD-242's exit script name, then PHASE-M2 and PHASE-M2-PUBLIC | BD-242 already names `scripts/e2e/bd_242_m2_exit.sh`. Both phase epics now cite it as governing, and their Guidance lines are replaced. | 8 | §72.3 `e2e` profile | PHASE-M2 forl-phase-m2-mx8; PHASE-M2-PUBLIC forl-phase-m2-public-pgc |
| D5 (S1 G01-Q21) | BD-235's exit script name, then PHASE-M2-PILOT | BD-235 names `scripts/e2e/bd_235_m2_pilot_exit.sh`, and PHASE-M2-PILOT is updated. | 8 | as D4 | PHASE-M2-PILOT forl-phase-m2-pilot-7sq |
| D6 (S1 G01-Q21) | BD-259's exit script name, then PHASE-M3 | BD-259 names `scripts/e2e/bd_259_m3_exit.sh`, and PHASE-M3 is updated. | 8 | as D4 | PHASE-M3 forl-phase-m3-g7n |
| D7 (S1 G01-Q21) | BD-268's exit script name, then PHASE-M4 | BD-268 names `scripts/e2e/bd_268_m4_exit.sh`, and PHASE-M4 is updated. | 8 | as D4 | PHASE-M4 forl-phase-m4-xph |
| D8 (S1 G01-Q21) | BD-274's exit script name, then PHASE-M5 | BD-274 names `scripts/e2e/bd_274_m5_exit.sh`, and PHASE-M5 is updated. | 8 | as D4 | PHASE-M5 forl-phase-m5-erk |
| D9 (S1 G01-Q21) | BD-288's exit script name, then PHASE-M6 | BD-288 names `scripts/e2e/bd_288_m6_exit.sh`, and PHASE-M6 is updated. | 8 | as D4 | PHASE-M6 forl-phase-m6-5jr |

## Structural changes (br)

- `br dep add forl-compilescaf-x3l8 forl-labscaf-15vj` (blocks): BD-355 → BD-354 (G12-I5).
- `br dep add forl-simplex-1-lcup forl-g-opt-ad32` (blocks): BD-249.1 → BD-130 (G12-I10).
- `br dep add forl-m6exit-d6la forl-l3-ln36` (blocks): BD-288 → BD-275 (G14-I11).
- Comments: BD-354 (G12-I5), BD-275 (G14-I11), BD-336 (G14-I4).
- No edge removed, no bead created, no bead deleted. `br dep cycles --json` was run after each edge and showed
  `count: 0` every time.

## Tally

- Items: 59 in total. Stage-2 items: G12 19, G13 16 and G14 15. Deferred items: D1–D9, 9 in all.
- All 59 items are resolved by a ruling.
- 4 items go to the owner list.
- The errata file has 39 rows.
- 43 beads changed, described below.
  - Plan beads and children with rewritten descriptions (34): BD-245.2, BD-249, BD-249.1, BD-249.3, BD-249.4, BD-252.2,
    BD-253, BD-253.2, BD-254, BD-257, BD-259, BD-260.3, BD-262, BD-267.2, BD-267.4, BD-268, BD-269.1, BD-270.2, BD-270.5,
    BD-274, BD-275, BD-276.4, BD-288, BD-315, BD-323, BD-329, BD-334.2, BD-335, BD-347.1, BD-347.2, BD-351, BD-355,
    BD-363, BD-370.
  - Phase epics (7): PHASE-M2, PHASE-M2-PUBLIC, PHASE-M2-PILOT, PHASE-M3, PHASE-M4, PHASE-M5, PHASE-M6.
  - Comment only (2): BD-354, BD-336.
  - Not counted: BD-130 gained only an inbound edge, and its own record is unchanged.
