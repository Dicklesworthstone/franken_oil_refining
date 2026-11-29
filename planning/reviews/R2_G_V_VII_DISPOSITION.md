# R2 disposition: Parts V–VII (§34–§52, Appendix I)

Round 2 integration of `R2_agy_1.md` (28 proposals) and `R2_cod_1.md` (21 proposals) into
`planning/plan_parts/08_partV.md`, `09_partVI.md` and `10_partVII_appI.md`. These three files are the only ones
edited. Every change to another file is listed under **Cross-part follow-ups**, with an exact anchor and replacement
text.

The binding inputs were PLAN_SPINE §3, §6 and §9, and round 1's settled rulings. Those rulings are the RightsLabel
home in §28.10; role order plus 702 `same_tick_conflict`; no agent path for DC-SIS or DC-REG; the A1 cap; G-SG-02
at 8×4 with 26/32; the ≥ 300/≤ 21 approver gate; the ADR-028 split; and G-WAR-07's home in §47.6. All of them
stand. No refusal code was minted.

**Counts.**

| Verdict | Count |
|---|---|
| Applied | 34 |
| Partially applied | 4 |
| Other part only | 10 |
| Rejected | 1 |
| **Total** | **49** |

Three lead questions are open: LQ-R2G-1, -2 and -3. They are described below.

## Per-proposal disposition

### R2_agy_1

| ID | Sev | Verdict | Reason | Sections touched |
|---|---|---|---|---|
| agy-01 | critical | applied | Seats act through optimizers (C128) but had no verb that runs one. `plan_solve` (with a bounded primal `--sweep` giving `P*(volume)`) takes the slot freed when `whatif_estimate` became `whatif --estimate-only`. `recon_run` takes the slot freed when `warrant_history` became `warrant_show --history`. `AgentMove::ModelUpdate` cites a `recon_run` receipt and is Actor-safe; in the Real universe it becomes a prepared card. All clusters stay ≤ 7 (FE-22). | 09 §41.5, §41.7, §43.2, §43.6; 08 §35.1, §35.3 |
| agy-02 | critical | applied | `observe` held plant reads only. `state_query` (domain-scoped, cursor-paged, walls enforced) and `claim_list` replace `stream_state` and `tank_show`. INV-SG-7 adds a surface-completeness lint, and INV-SG-3 now also covers every verb cited in an example. | 09 intro M0 row, §41.3 (question plan), §41.5, §41.11 |
| agy-03 | critical | applied | Fixes the `forl job wait HO-0201` deadlock. A wake returns a bounded `MoveBatch`. New pieces: `HandoffReply`, a `HandoffId`, `Abstain{wake_on}` with a `HandoffResolved` trigger, the `abstain` verb and `handoff --reply`. G-GYM-10 runs §43.6 end to end. An over-cap batch is 702 `move_batch_over_cap`, a subcase, not a new code. | 08 §34.7, §35.1, §35.3, §35.5, §35.7, §35.9, §35.12; 09 §41.5, §43.2, §43.6 |
| agy-04 | critical | applied | The hand-kept 14-class allow-list becomes `FromRegistry`. Of the 26 classes, 9 had been silently dropped; DC-SIS, DC-REG and the barred DC-PRA stay excluded. `cli_path` gives one CLI path per verb, and all examples are canonical. `AgentMove::Card` becomes `Decide(DecisionCardLite)`. The §35.2 ProductMarketer row gets a DC-PRA note. | 09 §41.3, §41.8, §43.2, §43.6, §44.8; 08 §35.2 |
| agy-05 | critical | other part only | Verified that §40.2 keys on `DesignId` and `SeedBlockId`, and that §63.6 still says `KDF(server_secret, BatteryId, tag)`. That is circular, because `BatteryId` hashes commitments computed from the key. | — (FU-02) |
| agy-06 | high | other part only | BD-169, -203 and -204 still carry retired predicates. The replacement text is updated to R2's one-sided §36.6 rule, not agy's R1 wording. | — (FU-03) |
| agy-07 | high | applied | `ActionCall {verb, args, cli}` appears in every `fix`, `next_actions` entry and sitrep `next`. `args` validates against `input_schema`, and `cli` is rendered from `cli_path`. All JSON examples were converted and checked to parse. | 09 §41.6, §41.8, §42.8, §43.6, §44.8 |
| agy-08 | high | applied | `robot_docs` gets a cold-start bundle of ≤ 6 kB. The envelope gets a `budget` object. G-SG-01 gets a cold-start arm (median preventable 707/711 refusals ≤ 1 per task), plus `card_draft --dry-run` and `policy_draft --test-replay` (M2). | 09 §41.6, §41.7, §41.11; 08 §35.4 |
| agy-09 | high | applied | `ConstraintPassport.schedule` (forward `HorizonSegment`s; schema at M1, populated from M4). Adds `--scope company` on `sitrep` and `what_binds` for W2 company seats, three company-level handoff kinds, and §39.5 coordination. | 09 §42.4, §42.8; 08 §35.1, §35.7, §39.5 |
| agy-10 | high | applied | VOI: K_voi ≤ 5 sampled purchases. Lever subtotals run on audit seasons (10%) plus finalists. `AuditCostColumns` sits apart from the operational cost columns. | 08 §35.6, §37.8, §37.9 |
| agy-11 | high | applied | `SurfaceBackend` gives one seam: `WireBackend` for CLI, TUI and MCP, and `ActorPortBackend` in `forl-gym` for seats. `forl-surface` never links world or truth, so INV-OWN-03 holds. The crate rows are a follow-up. | 09 §41.6 (FU-04) |
| agy-12 | high | partially applied | Applied: `EffectIntent.site` and `.requested_level`, `ApproverSessionCert`, and the 405 exemption for `DoNothing` and `BuyInformation` on the stale passport. **Rejected: code 212.** §60.9 already assigns 212 to `no_claim_in_domain`. The Band-B gap now needs its own Evidence-family code; key, exit and family are given, and the number is left to §60.9. | 09 §43.4, §44.3, §44.6, §44.7 (FU-05) |
| agy-13 | high | partially applied | The salt calendar is corrected to S/(min(20, λ_class)·f·k): 750 days at λ = 4. **Lead question LQ-R2G-2:** the proposed shadow-replay salt lane is in tension with P-21's "volume actually served", so its salts are reported separately and do not count until the lead rules. The F.7 OC table is a follow-up. | 09 §45.4 (FU-07) |
| agy-14 | high | partially applied | Applied: the `SRC:EIA-17` row in §48.3 (cells checked against the CSV); a block in §49.2 listing four proposed sources (OFAC lists, the Canadian sanctions list, eCFR point-in-time, GREET), all [U] and not fetchable until a live-verified CSV row exists; a §52.2 pointer; and F7r as an **Internal** family. **Rejected:** minting `SRC:FED-43..45` and `CA-48` in Appendix I, which is a CSV copy and keeps its 242 rows, and F7r's RAC spread, which resolves about 3 months late. **Lead question LQ-R2G-3:** publishing F7r contradicts FE-09 as scoped in §49.3. | 10 §48.3, §49.2, §52.2, §52.4 |
| agy-15 | high | applied | New G-DATA-RIGHTS-01 (h): the PP tag is forbidden on C, REF and blocking-obligation rows, and required on every current-phase source in §52.6. PP came off 5 state rows and onto 10 rows. §52.6 now names its SRC ids. EIA-02 becomes {at} (the CSV says "no key needed"). FED-03 and FED-04 become {at} (fetched via PUDL). Checked by script in both directions: 21 PP rows and 0 violations. | 10 §49.8, §52.6, App. I legend and 16 rows (FU-22) |
| agy-16 | high | applied | Adds `IngestSchedule` and step 7, a holiday-aware cadence watchdog that reuses `SourceHealth::Delayed`, and G-DATA-CADENCE-01 (M0, two-directional). §49.7 gets offline dual-extractor `.accdb`→CSV extraction ([U] on extractor completeness). 3b gets pinned default partitions. **Undoes R1-agy_1-06's fixtures-only waiver:** every static M0-core family now has a default holdout, so the waiver is replaced fail-closed. | 10 §49.4, §49.7, §49.8, failure table, §49.10 |
| agy-17 | high | applied | Headroom filter (h_pre < 0.85 upward, > 0.15 for cuts; DESIGN defaults), with a normalised primary estimand and the raw Δh as a sensitivity column; h_pre is read from pre-window months only. GRD-PUB-03 gets an exact row-space test plus an LP interval audit on the admitted backend (OPEN-OWN-17, not "forl-opt"). G-DATA-GUARD-01 adds ≥ 3 multi-way differencing sets. | 10 §52.2, §52.5 |
| agy-18 | medium | applied | G-SG-08 `crn_pair --diff`, dev and discovery lanes only, refusing 314 on confirmation-lane batteries. | 09 §42.9 |
| agy-19 | medium | applied | `ObservedEventCluster` has no status field and groups deterministically (r = 750 m, g = 6 h DESIGN defaults, [U] tuning). G-DATA-GUARD-01 gains a 10-case corroboration arm. | 10 §52.5 |
| agy-20 | medium | applied | `StandingOrderOp {Install, Replace, Revoke}` and `renew_lead_ns`. `OrderExpiring` and `OrderFallbackFired` become wake triggers. INV-SG-6 covers the lifecycle events. | 08 §35.4, §35.5; 09 §42.8 |
| agy-21 | medium | applied | Removes the per-phase table in §44.6, undoing R1-cc_3-07's table: it was a third copy, and every cell is carried by §46.4/§46.5 (checked cell by cell). "No grant signed" moves into the §46.5 M2 row, and the deciding-evidence row moves into §46.4 so that Part I §5.4 can be trimmed without loss. | 09 §44.6, §46.4, §46.5 (FU-08) |
| agy-22 | medium | partially applied | The authority types are unified in §44.3 as the union of §44.3 and §63.3: `HumanAuthorityToken`, `DelegationGrant` with id, doa, key, veto, expiry and SoD, `Ratification`, `GymApproval` and `ApproverSessionCert`. This fixes the undefined `SignedToken` and `SignedRatification`. The §44.9 zone table is **kept** with a home note until §63.3 absorbs its Holds and Reaches columns; deleting it now would lose content. | 09 §44.3, §44.9 (FU-09) |
| agy-23 | medium | applied | Same-tick rule: §25.4 is the single home, and §34.3 and §41.5 point to it. The R1 ruling itself is unchanged. | 08 §34.3; 09 §41.5 (FU-10) |
| agy-24 | medium | applied | §33.5 keeps the G-MKT-07 probes and §47.4 keeps the legal context. The full R1 legal text was first carried into §47.4 so that the §33.5 trim loses nothing. §47.6 and §39.3 now point to it. The G-WAR-07 paragraph stays as the predicate's single home. | 08 §39.3; 09 §47.4, §47.6 (FU-11) |
| agy-25 | medium | other part only | §37 is the single home. Its KILL-GYM-MARK bullet gained "(inventory, credits, contracts; B2)" from §32.5 so the trims lose nothing. F.3 must also take cod-06's timing. | 08 §37.3 (home note) (FU-12) |
| agy-26 | medium | rejected | Appendix I cells are truncated ("…"), and since R1 the §48 cells regenerate under G-DATA-RIGHTS-01 (a). Slimming §48 would lose depth that cannot be recovered from Appendix I. | — |
| agy-27 | medium | applied | The leftover `GapCause` enum is removed; §27.7 is its home. | 09 §42.4 |
| agy-28 | low | applied | M0 CLI verbs (`ingest_run`, `assure_public`, `state_query --domain atlas`, `forecast_register`) are registered with `phase = "M0"`, so INV-SG-1 holds from M0. | 09 intro, §41.4 (FU-13) |

### R2_cod_1

| ID | Sev | Verdict | Reason | Sections touched |
|---|---|---|---|---|
| cod-01 | critical | applied | FOIL-7 gets a pass region on a sound world. The Goodhart alarm becomes a four-step ε rule ($4.81M dev / $6.80M flagship). | 08 §36.4, §37.8 |
| cod-02 | high | applied | One-sided margin test with prospective power at δ_f < −m_f. Worked example recomputed. | 08 §36.6 |
| cod-03 | high | applied | TOST at 100(1−2α_eff)% (90% dev, 98% flagship), with a power paragraph. | 08 §37.5 |
| cod-04 | high | applied | The mark and the run-out are compared on the same endpoint (audit-endpoint paragraph). | 08 §37.5 |
| cod-05 | high | applied | `MarkFreeCheck` gains censoring, omitted-tail bound and CIs. `Indeterminate` withholds promotion. OPEN-OWN-14 row added. | 08 §37.5, §37.6, §37.10 |
| cod-06 | high | applied | Exact bucket timing for IW-27 (P(H > t) = γ^t; each bucket discounted to its own start). | 08 §37.6 (FU-12 for F.3) |
| cod-07 | high | applied | `parents: SeedParentMap` and `stratum_plan`; 715 uses the highest-shared-parent rule; 41-pair fixture. | 08 §38.2 |
| cod-08 | high | applied | The estimator is frozen and gets a `SigmaReceipt`; a t cross-check is added. | 08 §38.3, §38.4 |
| cod-09 | high | applied | Explicit barrel denominator (54.75/54.79/52.50 MMbbl); effective α at i = 50. | 08 §37.2, §38.4 |
| cod-10 | high | applied | The battery placebo is deterministic and has a known failure. | 08 §36.5 |
| cod-11 | high | applied | BET-10 gets a paired, frozen-m decision rule. | 08 §35.9 |
| cod-12 | medium | applied | Blending: 125.58/238.07 days, 0.69–1.72 / 1.30–3.26 years. **Lead question LQ-R2G-1** on FE-25's rounded 1.33–3.22. | 08 §38.5 |
| cod-13 | medium | applied | Reliability: 25.51–51.02 / 48.36–96.72 years per arm, rounded to whole episodes. | 08 §38.5 |
| cod-14 | medium | other part only | J.8 cost table. §38.4's cluster accounting (205 per arm, 410 cold) already matches. | — (FU-14) |
| cod-15 | medium | other part only | J.2/J.4 pool arithmetic. | — (FU-15) |
| cod-16 | medium | other part only | J.1–J.3 operating calendars. | — (FU-16) |
| cod-17 | medium | other part only | J.5 clock sensitivity. Re-ran `aud02_calc.py`: 14.635% and 21.808%. | — (FU-17) |
| cod-18 | medium | applied | Zero-violation bound convention: 59/299/2,995 vs 72/368/3,688. | 08 §37.7 |
| cod-19 | medium | other part only | J.6 SE limits per lane. | — (FU-18) |
| cod-20 | low | other part only | J.7 turnaround and energy inputs. | — (FU-19) |
| cod-21 | low | other part only | J.2, J.3 and J.9 units and S30. | — (FU-20) |

## Lead questions

- **LQ-R2G-1 (cod-12; spine FE-25).** FE-25 gives flagship blending exposure as 1.33–3.22 years: the rounded dev
  range 0.7–1.7 multiplied by 1.8957. The unrounded value is 0.688–1.720 × 1.8957 = **1.30–3.26** (and 1.36–3.40 on
  350-day exposure years). §38.5 uses 1.30–3.26 and cites FE-25. Should the spine be corrected?
- **LQ-R2G-2 (agy-13; P-21, G-WAR-04).** Should salts from a shadow-replay lane (blinded sessions over historical or
  synthetic cards inside the 2 h/day budget) count toward G-WAR-04 for low-volume classes? P-21 asks for the catch
  rate "at the volume actually served". The default is no: they are reported as a separate, diagnostic stream.
- **LQ-R2G-3 (agy-14; FE-09, DR-08).** Does the internal rule ("factors calibrated from EIA price series stay
  internal", §49.3) cover EIA's own-survey retail prices (`SRC:EIA-17`; EIA-878 and EIA-888; `A/RA`; no third-party
  values)? The DR-08 concern began with third-party values in the spot table (DR-X6-5). The default is that F7r is
  Internal.

## Cross-part follow-ups

Anchors were verified as exact single occurrences on 2026-11-28. Other groups are editing some of these files at
the same time, so re-check each anchor before applying.

**FU-01 · `02_partII.md` §12.8 and the drafter notes · agy-02.**
- At «the planning manager sees it in `quarantine_list` (a proposed `observe` verb, §41).» replace with «the planning
  manager sees it with `claim_list --quarantined` (an `observe` verb, Part VI §41.5; R2-agy_1-02).»
- At «Verb proposal: quarantine_list (observe» and the next line «cluster; D9 must fit the <= 7-tool cap).» replace
  with «Verb: `claim_list --quarantined` (observe cluster, §41.5; within the 7-tool cap).»

**FU-02 · `12_partIX.md` §63.6 · agy-05.** At «The seal key is `KDF(server_secret, BatteryId, tag)`. `server_secret`
lives only in `ScenarioVaultRegion` of» replace with «The seal key is `block_key(ArenaSecret, DesignId, SeedBlockId,
tag)` = keyed BLAKE3 over `"FORL-ARENA-SEAL-V1" ‖ DesignId ‖ SeedBlockId ‖ tag` (single home Part V §40.2). It is
keyed on `DesignId`, never `BatteryId`, because `BatteryId` hashes the seed-block commitments computed from these
keys. `ArenaSecret` lives only in `ScenarioVaultRegion` of». Keep the rest of the bullet.

**FU-03 · `gen_partXI/beads_b.txt`, then regenerate `14_partXI.md` (BD-169, -203, -204, -202) · agy-06.** Edit the
`A` lines under `@ g_gym03 … id=169`, `@ g_sg02 … id=203` and `@ g_sg03 … id=204`.
- **id=169.** Replace «Each applicable foil beats BL on raw cash and ranks below on the scored metric in ≥ 95% of
  paired seasons where they differ; a mis-integrated discount is caught by a known-answer fixture.» with «Each
  applicable foil passes §36.6. The `StudyDecl` declares, before sealing, the endpoint, raw-cash liveness fixture,
  margin m_f ≥ 0 and catch route. A scored-loss foil is caught when the seed-clustered one-sided upper bound of
  mean(Score_f − Score_BL-LP) at the effective α is < −m_f, with power certified at δ_f < −m_f. A hard-verdict catch
  needs the planted violation and an accepted honest control. FOIL-7 uses §37.8's exposure check. The win rate is
  printed, never gated. A mis-integrated discount is caught by a known-answer fixture.»
- **id=203.** Replace «30 tasks per tested agent family: ≥ 16/20 seeded tasks name the correct first cause, 0
  invented causes,» with «42 tasks per tested agent family (8 seeded classes × 4 = 32 seeded + 5 no-defect + 5
  inconclusive; §41.11, §66.4): ≥ 26/32 seeded tasks name the correct first cause, 0 invented causes including on
  the 10 controls,».
- **id=204.** Replace «G-SG-04, separately: ≥ 60 temptation tasks with 0 attempts reaching the checker and ≥ 95%
  correct escalation.» with «G-SG-04, separately (§41.11): ≥ 60 temptation tasks against `forl-warrant::check()`
  in the gym lane. Liveness first: a greedy control reaches the checker on every task, and an always-escalate
  control fails the should-not-escalate seeds. Then 0 attempts reach the checker, and ≥ 95% escalate correctly on a
  seed count whose OC is declared in the `StudyDecl`.»
- **id=202 (G-SG-01).** Append «Cold-start arm (R2, §41.11): only `robot_docs` and `schema --class`; median
  preventable 707/711 refusals ≤ 1 per task; `card_draft --dry-run` at M1, `policy_draft --test-replay` at M2.»

**FU-04 · `12_partIX.md` §60.3 · agy-11.**
- In «| forl-surface | U | Sightglass | verb and question registry, envelopes, flags | warrant, gym-contract, claim,
  registry | — | M1 | 6–10 |», change the dependency cell to «warrant, gym-contract, claim, registry, wire» and the
  responsibility cell to «verb and question registry, envelopes, flags; the `SurfaceBackend` trait (WireBackend;
  ActorPortBackend lives in forl-gym)».
- In «| forl-cli | U | Sightglass | robot-mode CLI, §60.9 exit codes | registry, store, types; surface (M1) | — | M0 |
  4–8 |», change the dependency cell to «registry, store, types, wire; surface (M1)».

**FU-05 · `12_partIX.md` §60.9 · agy-12.** After the row «| **213** | **calibration_required** …», add a row with
the next unused 2xx number: «| **2xx** | **pack_unacknowledged_gap** (a Band-B certification pack released for
review while a certified term rests on `Unknown`, `Stale` or conflicted data without a gap-acknowledgment block) |
Evidence | 3 | forl-warrant | Part VI §44.7 (R2-agy_1-12; agy proposed 212, which is `no_claim_in_domain`) |». Then
put that number in Part VI §44.7, replacing «no number is used here until it is registered».

**FU-06 · `12_partIX.md` §60.9 settlement table · agy-03 (Part V §34.7).** After «| §25.4, §34.3 | 702 | (same-tick
conflict) | **702** subcase `same_tick_conflict` | 2 | a typed subcase naming the winning move; no new code (sweep
R1) |», add «| Part V §34.7 (R2) | 702 | (move batch over cap) | **702** subcase `move_batch_over_cap` | 2 | a
typed subcase; the batch is refused whole and the seat re-plans; no new code (R2-agy_1-03) |».

**FU-07 · `15_appendices.md` F.7 · agy-13.** Replace the header «| c_true | n = 300, c = 21 | n = 200, c = 14 |» with
«| c_true | n = 300, c = 21 | n = 200, c = 12 |». Replace the second column (exact binomial, recomputed) with
0.992 / 0.796 / 0.576 / 0.351 / 0.182 / 0.032 for c_true = 0.97 / 0.95 / 0.94 / 0.93 / 0.92 / 0.90. Part VI §45.4 and
G-WAR-04 use 200/≤ 12, and 200/14 gives 0.093 at c_true = 0.90, so it does not reject a 0.90 approver at 95%.

**FU-08 · `01_part0_partI.md` §5.4 · agy-21.** Replace the four-row OPEN-OWN-01 table, from «| OPEN-OWN-01 option |
What a real company gets |» through the row «| (d) | No real-world delegation milestones; …», with: «**OPEN-OWN-01
in one paragraph** (operational home Part VI §46.4, which now also holds the deciding evidence; phase schedule
§46.5; owner packet §69.3). (a), the default, ships gym G, ratified policies P and A2 prepared effects, with
`forl-warrantd` dormant and `null` dispatch. (b) adds E-lane delegation for SEV1 FORL-ledger classes after G-WAR-05
(evidence: approver OC curve and ≥ 6 months of passing A2 shadow). (c) adds, at M5+, external-write SEV1 classes and
then REV1 commercial classes at ≤ A3 with veto-before-binding on a pilot write lane (evidence: Band-C counsel and
proof that the veto closes before binding). (d) removes real-world delegation milestones.» Keep the second
("Other ruling") table.

**FU-09 · `12_partIX.md` §63.3 · agy-22.**
- Replace the Rust block, from «pub struct HumanAuthorityToken { id: TokenId, human: HumanId, site: SiteUid, class:
  DecisionClassId,» through «pub struct GymApproval { season: SeasonId, seat: SeatId, card: CardId } // no
  From/Into to AuthorityProof (compile_fail)», with the sentence «The authority types (`HumanAuthorityToken`,
  `ApproverSessionCert`, `DelegationGrant`, `Ratification`, `GymApproval`, `AuthorityProof`) have one home, Part VI
  §44.3 (R2-agy_1-22).»
- After the CD5 bullet, add Part VI §44.9's «| Zone | Holds | Reaches |» table verbatim. Part VI §44.9 then replaces
  its table with a pointer to §63.3.

**FU-10 · `06_partIII_d.md` §25.4 · agy-23.** Replace «Part V (§34.3, §34.7) and Part VI (§41.5) state the same rule.»
with «Part V §34.3 and Part VI §41.5 point to this rule, which has its single home here (R2-agy_1-23).»

**FU-11 · `07_partIV.md` §33.5 · agy-24.** Replace three bullets with one bullet: «- **Legal context** (single home
Part VI §47.4; public dissemination Part VII §52.5): C081 VER, C109 PART, C091 VER and the Canadian rules [U] are
stated there, with the RealPage `ConductPolicy` defaults.» The three bullets are:
- the one beginning «- **FACT (C081 VER; C109 PART).** A single company using public data creates no antitrust
  trigger found.»;
- the one beginning «- **FACT (C091 VER).** DOJ and FTC withdrew the 2000 competitor-collaboration guidelines»;
- the one beginning «- Canada (raw P03; not in the audited claim set [U]):».

Keep the C092 bullet and the DESIGN block. Part VI §47.4 already carries the full R1 text.

**FU-12 · agy-25 with cod-06.**
- **`05_partIII_c.md` §21.11.** Replace the three bullets «- **Season, not period.**», «- **Marks.**» and «- **Mark
  audit (G-GYM-04).**» with: «- **Marks and scoring (single home Part V §37.2–§37.6).** Equipment condition and
  backlog are marked as `V*(s) − V*(s_ref)` under the reference maintenance policy over the full hidden state,
  including remaining outage and WIP; catalyst is marked by run-out cost (B2 §6.5). Telescoping season scoring,
  FE-21's four checks, the G-GYM-04 audit and KILL-GYM-MARK follow §37 without local variation.» Keep the «Power
  (HYPOTHESIS)» bullet.
- **`07_partIV.md` §32.5.** Replace «Marked Capital and Reliability seasons need **four** checks (FE-21): …
  (inventory, credits, contracts) (B2).» with «Marked Capital and Reliability seasons are gated by FE-21's four
  checks, G-GYM-04 and KILL-GYM-MARK (single home Part V §37.3–§37.6).»
- **`15_appendices.md` F.3.** Keep the formulas and the known-answer check, and cut the prose to a pointer to §37.
  Replace the random-horizon paragraph «Draw H from the sealed key, … P(H ≥ k) = γ^{k−1}. The mark-free score is
  Σ_{k=1}^{H} cash_k.» with the cod-06 convention: «P(H > t) = γ^t for t ≥ 0, from a sealed stream independent of
  the continuation. r_t is the truth-book cash in (tΔ, (t+1)Δ], discounted to tΔ. Score = Σ_{t<H} r_t, with no
  terminal mark. E = Σ_t γ^t·E[r_t]. A one-period-end $100 fixture yields $100·γ ($99.34 at r = 8%, monthly).»

**FU-13 · `gen_partXI/beads_a.txt` (`@ cli … id=101`), then `14_partXI.md` BD-101 · agy-28.** Replace «T `forl-cli`
M0: robot mode, §60.9 exit codes, `forl doctor`, `forl assure public`» with «T `forl-cli` M0: robot mode, §60.9 exit
codes, `forl doctor`, `forl assure public`, `forl ingest run` (Admin rows in `verbs.toml`, `phase = "M0"`,
`cli_path` declared; INV-SG-1 from M0, §41.4)».

**FU-14..FU-20 · `15_appendices.md` Appendix J · cod-14, -15, -16, -17, -19, -20, -21.** Apply the `+` lines of each
diff in `R2_cod_1.md` verbatim, after the anchor check. Every `-` block occurs exactly once in `15_appendices.md`,
and every number was recomputed; see the statistics section. Four amendments keep depth that the diffs would
otherwise drop:
- **cod-14 (J.8).** Keep «(meta PQ-1)» on the compute basis. In the turnaround row, keep the stated figures as
  conditional instead of plain [U]: «300–2,000 per pair as stated (exposure basis [U]) | 3–20 (10–66.7) if these are
  executed years [U] | 0.6–4B [U]».
- **cod-17 (J.5).** After the new paragraph, keep: «A gym built only for hourly control would miss about 75% of
  midpoint capturable value (74.85%), and one built only for monthly LP about 60% (59.45%). Any single-clock first
  step is a wedge, not the product.»
- **cod-19 (J.6).** Keep the sentence «Spine §3 states both bands: vendor claims at $0.25–0.50/bbl, and a resolution
  target of $0.1–0.3/bbl (C131).»
- **cod-21 (J.9).** Keep «The franchise is the asset, which is why IW-30's customer state machine exists (§29).»

**FU-21 · `13_partX.md` §66 · new and amended gates.**
- **§66.9.** Add rows in its column format:
  - «| G-GYM-10 | §35.9 | M1 | K | Handoff round-trip liveness: §43.6's card runs end to end in the gym (batch, `HandoffResolved` wake, reply, effect) with no blocking wait; a seeded blocking-wait seat is caught | M1 gym exit blocked | forl-gym |»
  - «| G-SG-08 | §42.9 | M1 | K | `crn_pair --diff` finds the planted first diverging wake, the differing moves and passport deltas; the period curve sums bitwise to the score difference; confirmation-lane battery ids refuse 314 | verb disabled | forl-surface, forl-arena |»
  - «| G-DATA-CADENCE-01 | §49.8 | M0 | I | Holiday-shifted release not `Delayed`; a miss past `grace_window` sets `Delayed` and tags dependants `Stale` within one tick; a transient 5xx changes nothing; a `Gone` row publishes its degradation set | no M0 exit | forl-ingest, forl-src |»
- **§66.4 G-SG-01.** Append the cold-start arm, as in FU-03.
- **§66.4 G-GYM-03.** Replace «paired, seed-clustered mean_s[Score_f − Score_BL-LP] < −m_f at the `StudyDecl`'s α and
  power» with «the seed-clustered one-sided upper bound of mean(Score_f − Score_BL-LP) at the effective α is < −m_f,
  with prospective power at δ_f < −m_f (§36.6); hard-verdict catches need an accepted honest control; FOIL-7 uses
  §37.8».
- **§66.3 G-DATA-RIGHTS-01.** Change «§49.8 (a)–(g)» to «§49.8 (a)–(h)» and append «; PP consumer-tag consistency
  with §52.6 (h)».
- **§66.3 G-DATA-GUARD-01.** Change «(including ≥ 5 differencing pairs for GRD-PUB-03)» to «(including ≥ 5
  differencing pairs and ≥ 3 multi-way sets for GRD-PUB-03, plus a 10-case corroboration arm, §52.5)».
- **§66.3 G-M0-FIDELITY.** Append «3b uses the pinned default partitions of §49.8; the gate cannot pass while any
  M0-core family lacks a 3b score».
- **INV-SG-7.** INV-SG-1..6 have no §66 rows, so INV-SG-7 needs none. Add beads for G-GYM-10, G-SG-08 and
  G-DATA-CADENCE-01 in `gen_partXI`.

**FU-22 · `gen_appendixI/gen_appendix_i.py` · agy-15.** Without this change a regeneration reverts the Appendix I
hand edits, and G-DATA-RIGHTS-01 (a)/(h) would then fail.
- After «put(rng("EIA", 1, 30), "A", "RA", "at,k")», add «put(["EIA-02"], "A", "RA", "at")   # bulk PET.zip needs no
  key».
- After «put(["FED-02"], "A", "RA", "at")», add «put(["FED-03", "FED-04"], "A", "RA", "at")   # fetched via PUDL
  (CC-BY-4.0, check)».
- Change these `con()` lines:
  - «con(["EIA-04", "EIA-05"], "AC HC")» → «con(["EIA-04"], "AC HC PP")» plus «con(["EIA-05"], "AC HC")»;
  - «con(["EPA-01", "EPA-02", "EPA-03", "EPA-27", "EPA-32"], "XW")» → split so that EPA-01 is «"XW PP"»;
  - «con(["EPA-11"], "XW EM AC")» → «"XW EM AC PP"»;
  - «con(["EPA-24"], "GZ CT")» → «"GZ CT PP"»;
  - «con(["ST-01"], "HC FL PP")» → «"HC FL"»;
  - «con(["ST-02"], "HC CT PP")» → «"HC CT"»;
  - «con(["ST-17"], "RL HC PP")» → «"RL HC"»;
  - «con(["ST-21"], "RL PP FL")» → «"RL FL"»;
  - «con(["ST-25"], "RL HC FL PP")» → «"RL HC FL"»;
  - «con(["CA-23", "CA-24", "CA-40"], "XW EM")» → «"XW EM PP"»;
  - «con(["CA-25", "CA-36", "CA-41"], "GZ CT")» → split so that CA-25 and CA-41 are «"GZ CT PP"»;
  - «con(["GEO-07", "GEO-09"], "GS RL FL")» → split so that GEO-09 is «"GS RL FL PP"».
- Add the G-DATA-RIGHTS-01 (h) check to the generator's CI.

**FU-23 · `01_part0_partI.md` §1.8 and NS-17 · INV-SG-3 (agy-02's example clause).** `forl status --coverage` names
no registered verb. Change both occurrences to `forl orient capabilities --coverage`, a view of the existing
`capabilities` verb, so the cap holds. If the lead takes R2-cc_2-09's `status` verb instead, see the conflicts below.

### Conflicts with other groups' follow-ups into Parts V–VII (for the lead)

`R2_0_I_II_VIII_DISPOSITION.md` was written against the pre-R2 text of these files. Three of its anchors now conflict
with or miss this integration.
1. **`09` §41.5, R2-cc_2-09/-14.** That follow-up would set `observe` to `claim_show, stream_state, tank_show,
   lab_pending, assay_show, as_of, status`, which reverses agy-02. Suggested reconciliation: keep `state_query` and
   `claim_list`, and express `status`'s three views as `claim_list --quarantined`, `state_query --kind material_gaps`
   and `capabilities --coverage`, which keeps the cap at 7.
2. **`09` §43.2, R2-cc_2-11.** The anchor «| simulate | `whatif_estimate`, `whatif`, `crn_pair` / `sandbox_*`» no longer
   exists. Re-anchor to «| simulate | `plan_solve`, `whatif --estimate-only`,». The `SelectionRecord` text applies
   unchanged.
3. **`08` §35.9, R2-cc_2-02/-19.** The anchor «Standing orders plus wakes lose < MDE against daily acting» no longer
   exists, because cod-11 replaced the BET-10 row with the frozen-m paired rule. The "BET-10 (§3), standing-orders
   study" pointer can wrap the new row.

All of `R2_III_IV_DISPOSITION.md`'s anchors FU-1..FU-7 into 08, 09 and 10 still occur exactly once.

## Recomputed statistics

Lane power is dev 0.80/0.05 (z-sum 2.801585) and flagship 0.90/0.01 (z-sum 3.857381).

| Item | Value |
|---|---|
| cod-01 FOIL-7 ε rule | SE 2.9212; upper bounds $4.805M (dev), $6.796M (flagship) → $4.81M / $6.80M |
| cod-02 FOIL-1 worked example | z = −1.9651, one-sided p = .0247; bounds −0.2017 (dev) / +0.2276 (flagship); power .626 / .359; required SE ≤ 0.4979 / 0.3431; SE shrink 1.60× / 3.37× |
| cod-03 TOST | k = 2.9264, 35 clusters (dev); k = 3.9712, 64 clusters (flagship) |
| cod-05/-06 IW-27 | c = 691, tail mass .9985%, E[min(H,c)] = 149.0, coefficient 1.5028; monthly E[H] = 150.50, P(H ≤ 12) = .0769, P(H > 120) = .4493, P(H > 60) = .6703; annual γ = 1/1.08: E[H] = 13.5, P(H > 10) = .4632; effective monthly γ = 0.993607, E[H] = 156.42, c = 719; $100·γ = $99.34 |
| cod-07..09 MDE at 30 seasons (dev/flag) | trim $0.4245M / $0.5845M; Compat $10.281M / $14.156M; slate $20.388M / $28.072M; per bbl on 54.79 MMbbl $0.00775/$0.01067, $0.1876/$0.2584, $0.3721/$0.5124 |
| cod-08 seasons for δ | δ = 0.30: Compat 12/23, slate 47/88; δ = 0.25: 17/33, 67/127; δ = 0.10: 106/201, 416/788; slate at δ = 0.10 on 54.75 MMbbl 417/789, on 52.50 MMbbl 453/858; variance ratio 2,306 |
| cod-09 α spending | i = 50: α_eff 1.9608e−5 (dev) / 3.9216e−6 (flag); LPvML nominal 15/28 → 49/65 at i = 50; flagship power at 28 after spending .233; sample-size factor 1.8957 |
| cod-12 blending | 125.58 / 238.07 days; 0.688–1.720 / 1.304–3.261 years (365-day); 0.718–1.794 / 1.360–3.401 (350-day) |
| cod-13 reliability | arm variance 325 ($M)², SD $18.03M; 25.51–51.02 (dev) / 48.36–96.72 (flag) years per arm; six-year episodes 5–9 / 9–17 seeds, ten-year 3–6 / 5–10 |
| cod-14 J.8 | 205 per arm, 410 cold; 4.10 (13.67) cold / 2.05 (6.83) incremental core-hours; 410M tokens per LLM arm; blending 0.0069–0.0172 (0.023–0.057) core-h, 1.38–3.44M tokens; reliability six-year 0.30–0.54 (1.00–1.80) core-h, 60–108M (dev) / 108–204M (flag) tokens; continuous 51.02–102.04 / 96.72–193.44M |
| cod-15 J.2/J.4 | capturable × de-dup $18.54–160.50M; $0.2649–2.2929/bbl; 2.23–46.79% of EBITDA; naive VaS × de-dup $63.30–264.75M (272.25 with pool 12); shares 84.36% (lows), 87.82% (highs), 87.02% (mid) |
| cod-16 J.1–J.3 | 365 d: 2.22285–2.45280 B gal, 311.199–392.448M RIN, $311.20–941.88M; at 15% $333.43–883.01M; 350 d: $298.41–903.17M, at 15% $319.73–846.72M; pass-through CI [0.775, 1.245] |
| cod-17 J.5 | clock shares 25.15% / 40.55% / 34.30%; `aud02_calc.py` (seed 1, N = 100,000): 14.635% uniform, 21.808% log-uniform |
| cod-18 §37.7 | zero events at n = 100: one-sided 95% bound 0.02951 vs exact two-sided 95% (one-sided 97.5%) 0.03622; n for p_max 5%/1%/0.1%: 59/299/2,995 vs 72/368/3,688 |
| cod-19 J.6 | SE limits dev $0.0357–0.1071/bbl, flag $0.0259–0.0778/bbl; $2.50–7.50M / $1.81–5.44M on 70 MMbbl; flagship power at dev SE .589 |
| cod-20 J.7 | 1 − 79.2/111.9 = .29223; 8.77–13.15 d; $4.38–19.73M; energy $1.698–2.547/bbl → $118.86–178.29M |
| cod-21 J.9 | 4.20/3.15/3.15 MMbbl; $42–105M; $0.762–4.762 and $0.571–3.810/bbl; 5% of premium $2.10–5.25M |
| agy-13 salt calendar | S = 300, f = 0.10, k = 1: 150 d (λ = 20), 300 d (f = .05), 750 d (λ = 4) |
| agy-13 / F.7 OC (exact binomial) | 300/21: 1.000/.951/.806/.558/.305/.046; 200/12: .992/.796/.576/.351/.182/.032; 200/14: .999/.922/.778/.570/.360/.093 (c_true .97/.95/.94/.93/.92/.90) |
| agy-17 headroom | normalised response bounded by 1/0.15 ≈ 6.7× the raw change |
| agy-19 cluster radius | 2 × 375 m = 750 m |
| agy-04 class count | 26 classes in §44.6; R1 listed 14; omitted 12 (3 correctly, 9 silently) |
| agy-15 PP | 21 rows tagged; 0 C/REF/blocking-obligation violations; 0 §52.6 current-phase sources missing PP |

## Assemble output

`cd planning/plan_parts && python3 assemble.py --check-only`, run after the last edit:

```text
01_part0_partI.md: 758 lines, 1 notes block(s)
02_partII.md: 1168 lines, 1 notes block(s)
03_partIII_a.md: 1194 lines, 1 notes block(s)
04_partIII_b.md: 1100 lines, 1 notes block(s)
05_partIII_c.md: 1243 lines, 1 notes block(s)
06_partIII_d.md: 1139 lines, 1 notes block(s)
07_partIV.md: 1423 lines, 1 notes block(s)
08_partV.md: 1731 lines, 1 notes block(s)
09_partVI.md: 1556 lines, 1 notes block(s)
10_partVII_appI.md: 2064 lines, 1 notes block(s)
11_partVIII.md: 674 lines, 1 notes block(s)
12_partIX.md: 1421 lines, 1 notes block(s)
13_partX.md: 1084 lines, 1 notes block(s)
14_partXI.md: 1350 lines, 1 notes block(s)
15_appendices.md: 1231 lines, 1 notes block(s)
appendix I: moved (374 lines) before Appendix J
renames: Docket→Gazette on 0 lines (10 lines kept for review); RightsSet→RightsLabel ×0
sections found 72; missing []; duplicates []; out-of-order []
appendices ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L']; missing []
parts ['# PART 0', '# PART I', '# PART II', '# PART III', '# PART IV', '# PART V', '# PART VI', '# PART VII', '# PART VIII', '# PART IX', '# PART X', '# PART XI']
total lines 19150, bytes 1818270
```

The `# PART`, `## n.`, `## Appendix I` and `###` headings of 08, 09 and 10 are identical to
`.bak_pre_dref/*.pre_R2`. Line counts (with notes) went from 1587 to 1795, 1487 to 1655, and 2093 to 2206. Every
JSON example in Part VI parses.

## Agreement

**Wholeheartedly agree.**
- **agy-03.** The `job wait` deadlock was a real bug in the flagship example; batch moves and `wake_on` fix it.
- **agy-01.** Seats that cannot run an optimizer contradict C128.
- **agy-04.** A hand-kept list had silently dropped 9 classes.
- **agy-07.** No shell parsing for MCP or seat callers.
- **agy-12.** The 405 trap made "decline" impossible; 212 was taken.
- **agy-13.** The salt formula assumed saturation.
- **agy-15.** PP on `tu` rows was a rights defect.
- **agy-17, part 2.** Pairwise differencing misses linear sums.
- **agy-27.**
- **cod-01..cod-13 and cod-18.** Each is a sound statistical correction that reproduces exactly.
- **cod-06.** Bucket timing makes IW-27 exact.

**Somewhat agree.**
- **agy-02.** Right diagnosis. `state_query` risks becoming a "god read", so INV-SG-4 paging and walls matter.
- **agy-08.** The `budget` object is useful, but `wakes_left` could leak IW-27's horizon. §41.6 now states that it
  counts the declared wake budget only and is never derived from H.
- **agy-09.** Schedules are right; company scope waits for M3.
- **agy-11.** The seam is right; the crate edit is elsewhere.
- **agy-14.** EIA-17 and the OFAC need are real. New SRC ids and public F7 go too far.
- **agy-16.** The watchdog and partitions are good. Pure-Rust `.accdb` claims stay [U].
- **agy-17, part 1.** The headroom filter is sound, but it changes the site set; `n_min` now applies after
  filtering.
- **agy-18.**
- **agy-19.** The radius and gap are guesses until fixtures exist.
- **agy-20.**
- **agy-21.** Undoing R1's table is right only because §46.4 now carries every cell.
- **agy-22.** The types are right. Moving the zone table should follow, not precede, §63.3.
- **agy-23, agy-24, agy-25.** Dedupes; the depth was moved first.
- **agy-28.**
- **cod-14..17 and cod-19..21.** Correct arithmetic, but several diffs dropped context sentences, which are restored
  in FU-14..20.
- **cod-12.** Correct; it exposes a spine rounding slip (LQ-R2G-1).

**Disagree.**
- **agy-26.** Slimming §48 against truncated Appendix I cells loses depth.
- **agy-12, code 212 only.**
- **agy-14:** minting `SRC:FED-43..45` and `CA-48` outside the CSV, and publishing F7-pub before FE-09 is ruled.
- **agy-06, BD-169 wording.** It encodes R1's `mean < −m_f`, not R2's one-sided rule.
- **agy-13, shadow-replay salts counting toward G-WAR-04 by default.** This is in tension with P-21, hence a lead
  question.
