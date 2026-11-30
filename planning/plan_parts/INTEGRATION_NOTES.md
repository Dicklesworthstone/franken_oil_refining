# Drafter notes collected at assembly

## 01_part0_partI.md

```text
DRAFTER NOTES (D1: title block, Part 0, Part I)

Contradictions between sources and how this part resolves them
1. Spine §3 says the gym must resolve "$0.25–0.50/bbl". C131 says vendor claims cluster at $0.25–0.50/bbl and the
   gym must resolve δ ≈ $0.1–0.3/bbl (SE ≤ δ/2.8). §2.6 states both correctly; the lead may wish to fix spine §3.
2. Spine §3 says the plan "ships every class at A2". B4's ceilings put DC-APC, DC-MOC, DC-DEFER and DC-CAPEX at A1
   and give DC-SIS and DC-REG no agent path. Written as "no class above A2 by default; lower ceilings stay lower".
3. Spine §6 says a fooled gate is "SEV-0". R1 ADR-008 renames "Sev-0" to INC0. Used INC0.
4. R1 §3.2 still describes G-PHASE-LOCK-Mk / FORL-REF-507 (and RR2 §6.4 suggested M1 gates block later work).
   FE-04 and DR-23 retire them. Listed as tombstones in §0.3 with the WIP budget as replacement.
5. R1 §4.10 calls PeriodId the scored atom. FE-05 makes it the season. Tombstoned in §0.3.
6. R1 §3.1 lists FOIL-1..6. ADR-025 fixes FOIL-1..7. Used ADR-025.
7. Meta BET-2 says "≥ 100 (stretch 300)". FE-03 holds G-SP-03a at 300 with an interim planning budget of 100. BET-02
   is written as the FE-03 version.
8. thermo-bridge: spine §5 puts it in Pipestill; R1 §5 puts it in Flange. Spine followed (§0.5), but §55 (Part VIII,
   Flange) holds the thermo bridge as a section.
9. "R1 commercial classes" in meta OPEN-OWN-1/11 means reversibility class R1, now REV1 (ADR-008; ADJ_cc1 DR-X5-2:
   DC-SPOT, DC-HEDGE, DC-RIN-TRADE). Written as "REV1 commercial classes".
10. C066 gives gross RVO $335–890M (15% standard only); C076 corrects to $311–942M. Used C076.
11. Lead log: giveaway figure is DR-X4-19's $52.5k/d, not GB-B1-2's $139k/d. BET-04 cites $52.5k/d.
12. Lead note / spine ADR-027: the regulation codename is Gazette, not R1's Docket (collides with FA Docket). Applied
    in §0.5 and throughout; "Docket" tombstoned in §0.3. Crate stays forl-rulebook.

Departures from the spine
- §1.7 lists four tensions (adds "expand FrankenSim's materials database", as spine §3 itself does under ADR-022);
  the spine's prose says "three tensions" and then lists four bullets. Public data is framed as the wedge, not a
  tension.
- Coverage matrix adds two segment rows (S1 specialty, S2 renewables) beyond the 15 domains, per E009 and P-20.

New IDs minted
- GOAL-01..GOAL-13; NONGOAL-01..NONGOAL-07 (NONGOAL-01 keeps R1 §3.1's example text); ANTIGOAL-01..ANTIGOAL-09;
  NS-01..NS-17.
- No new DC-, HA-, REF-, gate or kill IDs. DC-ROSTER is cited as D5's proposal (§23), not minted here. Planning has no
  R1 decision class; mapped to DC-OPS (plan targets), DC-CRUDE, DC-FCST and the P-channel LpCaseDelta, consistent
  with D9's seat table. People has no R1 seat; matrix follows D5 (Planner holds staffing; OPEN-WF-04).

Cross-references assumed (other drafters must provide)
- §11 refusal FORL-REF-506 input_missing (exit 5), 314 sealed_truth_access, 401 isa_l0_l2_or_sis_write, 707
  card_without_forecast. §12 imported claims as Assertion (C031). §23 DC-ROSTER and OPEN-WF-04. §26 PlanCertificate.
  §27 GATE-M1-RECON and blame_gap. §42.8 shift handover. §46 RCN0 parity and the A2 path. §52 CVC with
  GATE-M1-REVEALED-SLATE. §59 sibling commits re-checked. §66 gate register entries for GATE-M4-SCHED, GATE-M4-CAP,
  GATE-M4-CALIB, GATE-M3-FA, GATE-M3-MATDB, GATE-M6-CALDOWN/REPLAY/EXT, G-M1-GYM-POWER. §69 OPEN-OWN-01..21 with R1
  aliases. §70 WIP budget and BET-18 consequence ("re-derived by ADR" is D1's wording; D14 may refine).
- Bet consequences not stated in sources and written by D1 (D13/D8 to confirm): BET-04 ("no reconciliation-skill
  claim for that gap class"), BET-05 ("refit planner DOE"), BET-10 ("daily acting stays the reference move"),
  BET-12 ("restraint enforced by refusals only"), BET-18. BET-07's link to KILL-MKT-1 is D1's reading of meta §4.
- §2.4 assigns pools to clocks by their natural clock; only C073's aggregate split is audited (P02 allocation [U]).
- §6.2 site sizes are illustrative (not archetype facts); D8 sets the W2 fixture.
- §2.5 TOY: expected maximum of 50 iid standard normals ≈ 2.25 (derived; Appendix F may carry it).
- Coverage-matrix phases are D1's reading of meta §4 and B5 §5.1; D14 settles exact slices in §70.
```

## 02_partII.md

```text
DRAFTER NOTES (Part II §7–§12)

Contradictions and how they were settled
1. Lanes. Meta PQ-5 lists one set (Observed, Reported, InferredFromAggregates, ArchetypeSimulated, SyntheticTruth).
   FE-23 (with FE_agy1 H-6) wins: EvidenceLane {PublicObserved, PilotObserved, ArchetypeSimulated, SyntheticTruth}
   and EventObservationClass {ObservedRegulatorOrSatellite, ReportedDisclosure, InferredFromAggregates}, kept apart
   (§7.5). The meta's five names are explained as the union.
2. Rights. R1 §4.6 (linear Public < Internal < CompetitorSensitive < Mnpi) and B5 INV-DATA-03 (TierA<…<TierD taint)
   are overridden by FE-09/C051: tenant and wall sets plus independent licence obligations (§7.6). R1 names kept as
   kinds. Tier C split per FE-23 (TierCInternalCalibrationOnly vs ReferenceOnlyNoDerivedFit).
3. Forecast ledger phasing. R1 puts the ledger in forl-calib (M1); FE-03 requires >= 10 registrations at M0. Placed
   the registration type in forl-claim, the log in forl-store and RFC 3161 fetching in forl-ingest (V, M0); scoring
   stays in forl-calib at M1. D12 (§60) please confirm crate placement. IW-18's ">= 6 families at M0" is kept as a
   TARGET beside the FE-03 gate, not as a gate condition.
4. Time. R1 §4.1 types every stamp field as Tick on both axes; ADR-024 renames to SimTimeNs. A distinct UtcNs for the
   wall-clock axis is proposed (OPEN-RET-06) for D12 §57; until then one i64 with an axis tag, mixed axes refused.
   (Closed in round 5: §57.4's `UtcInstant` is that type, and stamps are generic over it, §9.1; R5-cc_J2-01. Public
   stamps are `QuadTemporalStamp<UtcInstant>` and gym stamps `QuadTemporalStamp<SimTimeNs>`; cross-axis comparison
   fails to compile, and run-time validation still distinguishes world ids.)
   C030 (VER): RFC 3161 only for wall-clock precedence; the gym ledger uses the sealed season log.
5. Knowledge states. R1 §4.10 KnowledgeState (5 variants, channel type) vs mining's 9-state lattice: minted
   ClaimState (10 variants) for claims with a total projection to KnowledgeState (§11.1; OPEN-RET-06). (R4 lead
   ruling 9: both live in K0 forl-claim.)
6. Mining's epistemic layers L0–L7 collide with fidelity rungs L0–L3: renamed EL0–EL7 (§11.4).
7. R1's forl-claim row lists "flags"; R1 puts NoAuthorityFlags in forl-warrant. Read "flags" as computed ClaimFlags
   (gate_eligible_for_site_claim, deployable, model_conditional); NoAuthorityFlags stay Warrant's (§44). (R4 lead
   ruling 9: NoAuthorityFlags is a plain S0 forl-types struct; forl-warrant's check() enforces it.)
8. D001: CONFLICTS.md recommends sending a narrowed C056 clause to an independent auditor; the ledger is unchanged
   and the plan adopts the staged rule (§12.1). Mining plan §16.1 vs §7.1/§32.3 inconsistency noted, not edited.
9. Statutory records. Mining stores filed figures as Assertion{source}; a per-row review would stall the M0 spine.
   Designed source-family reading rules (§12.7), fail-closed, as OPEN-RET-02.
10. Lookahead: FORL-REF-510 canonical, 708 alias, 811 written as a case of 510; FE-06 leaves 811 vs 510/708 to
    D12/D13. Support/additivity mismatch has no R1 code (mining had 102/103): proposed FORL-REF-113; D3 (§14) may
    already define one; please reconcile.
11. fs-evidence facts (Color declaration, AdmittedColor, NoAdmissionVerifier, FlippingUnknown) were read in the
    FrankenSim working tree @819d36bd96, not at R1's FS pin; marked [U] at the pin. fs-eproc is a forl-vv dev pin
    (FD-17); whether forl-calib links it at run time is for D12 §59. fs-voi exists (RR1) and could compute EVSI; not
    adopted here; proposal for D11/D12.
12. TOY or unreproduced numbers kept as such: GB-B5-2's 43% flip; FE-10's 0.915/0.593 probe; all worked examples
    (CRPS, VOI, 10:00 blend). Computed here and reproducible: CRPS values, the e-value crossing at n = 79, c0 ≈
    −0.0748, the VOI arithmetic. X5's "0.441 at n = 30" is cited, not re-derived.

New IDs minted (area RET)
- INV-RET-01..14; PO-RET-01..06; G-RET-01..07; GRD-RET-UU, -EXEC, -DISC, -WALL, -LANE, -SUPPORT, -BOX, -ABS, -TIME,
  -IMPORT; KILL-RET-MAP, KILL-RET-ALARM, KILL-RET-LEDGER; OPEN-RET-01..06; lane rules LN-1..5; layers EL0–EL7.
- Refusal proposals (spine owner to confirm in refusals.toml): FORL-REF-113 support_or_additivity_mismatch,
  201 no_claim_in_domain, 205 calibration_required, 207 unbudgeted_unknowns, 208 evidence_laundering (all exit 3).
- Types: ClaimState, ColorRecord, ClaimFlags, RightsLabel (single home §28.10; type in forl-types), LaneSet, ImportRecord, ImportOrigin,
  ReviewState, ProjectLifecycle, ForecastRegistration, FixedSlot, CalibRecord, Monitor, InformationOption,
  ClosureVerifier (forl-balance), CalibrationVerifier (forl-calib). Verb: `claim_list --quarantined` (observe
  cluster, §41.5; within the 7-tool cap).

Cross-references assumed
§14 StreamState and attribute algebra; §19 emissions; §24 seal and access classes; §26 Slate and in-gym planner;
§27 Tieout and RCN0 parity; §28 MX1 kernel; §31 Treasury; §36 casts; §40 arena and season-log seal; §41 Sightglass
verbs (ask next_best_info, forecast_register, calib_show, investigate_open); §44 Warrant and NoAuthorityFlags;
§45 OT boundary; §47 tenant walls and Auditor role; §49 data lanes and vintages; §51 archetype compiler; §52 public
products and the publication guard (OPEN-RET-01); §57 time types; §59 suite pins; §62 store, anchors, hash chain;
§65 claims registry; §66 gate register (absorb G-RET-*, G-M0-FORECAST); §69 OPEN-RET-01..06.

Length: about 1,130 lines against a 600-line budget. If cuts are needed: §12.9 tables (the phase rows repeat §70),
the §11.5 domain table, and the §10.7 monitor sketch are the least load-bearing.
```

## 03_partIII_a.md

```
DRAFTER NOTES (D3, 03_partIII_a.md, §13–§15)

Contradictions between sources, and how this draft settles them
1. R1 §4.2 StreamState v0 keeps `mass_mg` as a C0 column; ADR-026/FE-01 drop it. Spine wins; v0→v1 diff table in §14.4.
2. R1 §4.3 lists SRC:ASY-01..04 together as Tier C; FE-23 makes ASY-04 ReferenceOnlyNoDerivedFit. Spine wins (§15.3).
3. R1 v0 `newest_receipt: Tick` vs ADR-024 `SimTimeNs`. Spine wins.
4. B1 §6.3 `JoinAttrs` (max/union) and capped OriginVec: deleted per DR-X4-5/FE-01 (§14.6–14.7).
5. Reformer L2 rung: B1 calls it "Smith on MTHS"; FE-28/DR-X4-14 say Smith P/N/A (projected from MTHS). R6 is internally
   inconsistent (§4.4 vs §13a) on whether the next rung (Ancheyta C6–C11) is L2 or L3. Draft: L2 = Smith P/N/A,
   Ancheyta-type on MTHS listed as the L3/next rung. ERRATUM to log against R6 and B1.
6. B1 "planner never the world state" vs disclosed L0 truth for 7 families (DR-X4-1): draft states that disclosed L0
   units share planner and truth vectors and earn no skill credit.
7. B1's 1 °C speed kill is struck (DR-X4-11); B1 App. A PT-flash rows void (DR-X4-10). Stated as such.
8. Spine §4 heading for §15 contains "the crude-valuation card (CVC)"; FE-06 bans bare D2. Heading kept verbatim as the spine
   requires; body uses CVC (alias "D2") and KILL-CVC (alias KILL-D2) throughout. Lead may want to amend the heading.
9. R1 §3.2 still mentions G-PHASE-LOCK/507, retired by FE-04. Not used here.
10. B1 calls BET-SP-2 ">= 300" while meta BET-2 (=BET-02) plans on >= 100 with 300 stretch; draft uses spine/meta.
11. R1 v0 `i_n: i128` "whole-stream account": DR-X4-4/-5 say "I_N inputs" and max over oils present. Draft replaces the
    field with a derived max (OriginVec × card, kernel override for cracked resid) and keeps `sbn_v` (§15.6).
    Departure flagged.

Departures / new designs not fixed by any source (all labelled DESIGN in text)
- TAN carrier as an additive acid account in µmol KOH-eq with the 2·acid <= O bound (OPEN-SP-10). Linear-by-mass TAN
  blending marked [U].
- Structural attributes re-expressed as bounded sub-accounts in their parent element's units (µmol S/N/C); CCR and
  C7 asphaltenes kept as test-defined µg masses.
- other/ash in µg; IdealVol60 in µL; derived mass in i128 fg (R3-cod_1-03; was pg, which truncated nmol traces);
  weights as integers in pg/µmol (= fg/nmol).
- Residual-origin policy (R3-cod_1-09: certified bound e_o + residual, exact keep or rehydration before a crossing,
  worst-case `residual_cards` and 204 only when the bound can change a verdict; no permanent ratchet) and
  τ_ret = min(0.01, min τ_c) (OPEN-SP-09). OriginVec Estimated on CDU/VDU products, dropped after conversion units.
- Unit holdup ledgers (catalyst metals, coke on catalyst, drum coke) as closure participants.
- Admission statistic (flip set F_r) and G-SP-ADMIT tests 1–5; per-decision admission records INT-SP-nnn.
- REVEALED-SLATE statistic details (lift, partial ρ, bootstrap) and the power arithmetic are mine; X1 fixes only
  "Spearman ... threshold pre-registered" and the capacity-only kill.
- ΔH_f-from-HHV correlation not chosen by any source: marked [U].
- Standard atomic weights other than LC-1's S and H left to OPEN-SP-11 (no values asserted).

New IDs minted (R1 grammar; areas SP, CRUDE, CVC)
- G-SP-ADMIT; G-CRUDE-01
- INV-SP-13 (derived-mass identity), INV-SP-14 (origin retention), INV-SP-15 (TAN and salt accounts present),
  INV-SP-16 (reaction cards atom-balanced at registration)
- INV-CRUDE-01..03; INV-CVC-01..02
- OPEN-SP-09 (τ_ret, residual policy), OPEN-SP-10 (TAN encoding), OPEN-SP-11 (atomic-weight table edition)
- OPEN-CVC-01 (REVEALED-SLATE power); OPEN-CRUDE-01 (M1 contaminant coverage)
- Admission records use the existing INT-<AREA>-nnn grammar (INT-SP-nnn); none minted individually.
- PROPOSALS only (numbers for D12/D13): a dedicated refusal for OriginVec heap-budget overflow (default 105 until
  assigned); a Wiehe-mixing ORC row (number for the ORC registry owner).

Cross-references assumed
- §16 desalter and CDU/VDU kernels (salt removal, FI split); §17 FCC heat-balance coke, coker Volk; §18 HT H₂, amine,
  SWS, SRU; §19 combustion species; §20 tanks, segregation, CoA events, G-SUPPORT owner; §21 forl-integrity cards
  and the −$0.085/bbl TOY integrity example (from 05_partIII_c.md); §24 SealedTruth/what-if; §26 Slate solves and
  IPM duals; §27 reconciliation of measured mass; §29 CrudeOffer/TermSupply; §30 OFAC;
  §42 what_binds/ConstraintPassport;
  §50 crosswalk/atlas; §52 public CVC products; §54–§55 packs and thermo bridge; §69 U07 disposition;
  §70 phases. RR1..RR6 = research reports R1..R6.
- Spearman power numbers are a large-sample approximation (DER), not a pre-registration.
```

## 04_partIII_b.md

```text
DRAFTER NOTES (D4, 04_partIII_b.md, §16–§19)

Contradictions between sources
- R1 uses `Tick` and B1's KernelCtx carries `tick` and `rng`. Followed ADR-024 (`SimTimeNs`, `SimSpanNs` assumed for
  spans; at round 1 renamed `SimDurationNs`, the §25.1 type, R1-agy_1-32) and the K-layer rule: the RNG is removed and seeded draws arrive as arguments (INV-PS-02).
- R1 StreamState v0 has `mass_mg`; followed ADR-026/FE-01 (element µmol, mass derived). TAN carried (FE-27).
- R1 `UnitKind` has no Desalter, GasPlant or Poly kind and no utility kinds beyond `Header`. Proposed service tags
  (`HtService`, `LubeService`, `HeaderKind`) and composite sub-cards; OPEN-PS-01. D12/R1 owner to rule.
- RR6 labels FI "L2" (§3.4, §13a); B1 runs FI as L1 truth. Followed B1 (meta INT-8 adopts the B1 rung map); OPEN-PS-02.
- RR6 reformer Ancheyta L2 (§4.4) vs L3 (§13a): settled by DR-X4-14/FE-28 (Smith = L2).
- RR6 SDA partition X_DAO/X_feed = lift^{β−1} with β < 1 implies DAO dirtier than feed; OPEN-PS-04, fail-closed.
- RR6 Claus minimum 500–600 °C (§4.11) vs O-22's 500–700 °C band: the oracle band is used.
- Jechura alky vector (alkylate 1.5110 per unit butylene) vs RR6's 1.70–1.78 bbl/bbl: basis unstated, marked [U].
- Meta lists seven disclosed-L0 families; polymerization is an eighth (spine §4 names it). Added at disclosed L0 [U].
- PR76-only bridge (heavy/H₂/aqueous uncertified, OPEN-R1-12) vs meta's "L1 Estimated" truth for HT/VDU: resolved by
  INV-PS-03 (no EOS calls in M1 L1 kernels). D11 (§55) should confirm.
- B1 GATE-SP-08 asks for identical C0 ledgers on two machines; FE-08 says fs_thermochem is one-host. Resolved by
  INV-PS-04: M1 truth kernels use FORL-only math with a pinned libm [U crate]; Gibbs users (isom L2, SMR O-20, SRU L2)
  declare OneHost. D12 (§61) should confirm the libm pin. (Settled in R4, R4-agy_1-10: §16.9's INV-PS-04 uses
  §61's `fs-math` strict `det` functions; platform `libm` is banned by L-8.)
- R1's crate map lacks `forl-emissions` (ADR-023); assumed layer K, created M1. D12 places it.
- R1 §5 puts thermo-bridge under Flange (upstream adapters) and Pipestill = unitops, flowsheet, integrity; spine §5
  moves thermo-bridge into Pipestill and adds emissions. Followed the spine; §55 (D11) still owns the bridge text.
- B1 GATE-SP-02 ([R] stays Estimated with widened band) vs meta "L1 Estimated" realism: wrote both; realism claims
  limited to declared hindcasts (OPEN-OWN-20 default).
- Desalter and polymerization have no RR6 model: all magnitudes there are [U] except desalting efficiency 90–99%.

Departures and why
- Quantize-and-close (§16.2.4) is my algorithm for FE-01 atom closure; consistent with DR-X4-7 ("closure is exact
  under apportionment"). D3 (§14) may define the canonical apportionment; mine defers to it.
- `PassportId` string form "<UnitId>#<constraint>" is a data key, not an R1 ID kind; the type is S0 in forl-types
  (§60.3, P2R R2-14).
- Emissions split into Physical and Reported lanes with a measured `ReportingGap` (§19.6). Not in B1/B6 explicitly.
- KILL-PS-FCC-HB is new: FCC truth falls to disclosed L0 if the heat/coke balance cannot track branches by M1 exit.
- Speed per kernel (§16.2.9) is derived from the 100/300 budgets and an assumed ~30 kernels [U].

New IDs minted (area PS = Pipestill units, EMS = emissions)
- INV-PS-01..07; G-PS-01..08; KILL-PS-FCC-HB; OPEN-PS-01..09.
- INV-EMS-01..04; G-EMS-01..03; OPEN-EMS-01..05.
- Type names proposed: `HostScope`, `SimSpanNs` (now §25.1's `SimDurationNs`), `Disturbance`, `HtService`, `LubeService`, `HeaderKind`, `DrumPhase`,
  `PassportTemplate`, `EmissionHookId`, `SourceClass`, `SourceRef`, `MethodRef`, `EmissionLane`, `EmissionRecord`,
  `ReportingGap`. Permit limits reuse B6 `LimitSpec` inside a `ConstraintPassport`.
- Existing IDs reused unchanged: G-SP-01..08 (GATE-SP aliases), INV-SP-12, BET-SP-1/4/7, H-SP-ENTH, T-SP-GAP, F-SPD,
  KILL-SP-TRACT, KILL-M6-L3, OPEN-SP-05, OPEN-OWN-04/10/18/20/21, OPEN-R1-12, UA-FORL-09/10, O-nn (= ORC-nn).

Cross-references assumed
- §13 (D3) ladder, calibrate-down, C127 placement; §14 (D3) StreamState layout, ELEM_W = 8 with other/ash (FE-31),
  trace accounts (assumed to include Ni and V); §15 (D3) compatibility margin m_c = S_BN,mix / max I_N (an explicit no-positive-threshold variant when max I_N = 0, §15.6).
- §20 (D5) product specs and blending properties; §21 (D5) mechanism cards, fouling and catalyst scoring, IOW,
  turnarounds; §22 (D5) permits, fenceline data, flare event records.
- §24–§27 (D6) forl-truth sealing, observation model, forl-events hazards, clocks and event zoom, reconciliation.
- §30 (D7) Gazette RuleEditions (GHGRP, OBPS, Title V, NSPS Ja, MACT CC, 45Q/45V); §32 capital options.
- §36–§38 (D8) battery credit columns, foils, power; §42 (D9) `what_binds`; §44–§45 (D9) human acts, MOC/PSSR.
- §55 (D11) PropertyPackage refusals; §60–§61 (D12) crate table and determinism classes; §66–§67 (D13) gate and kill
  registers (G-PS-*, G-EMS-*, KILL-PS-FCC-HB to be entered); Appendix I (D10) SRC ids used in §19.
```

## 05_partIII_c.md

```text
DRAFTER NOTES (D5: §20–§23)

Headings. The file starts at "## 20." with no PART heading (spine §10; D3 owns "# PART III"). Section titles copy
spine §4 exactly. The body runs over the 900-line budget; the grounding bullets (§20.2, §21.2, §22.2, §23.2) and the
worked examples are the first places to cut.

Contradictions between sources, and how I resolved them
1. R1 StreamState has mass_mg; ADR-026/FE-01 drop it. Followed ADR-026: element µmol conserved, mass derived i128,
   IdealVol60 non-conserved, standard volume only through shrinkage/VCF rules.
2. R1 Tick vs ADR-024: SimTimeNs used throughout.
3. R1 §4.10 period-as-atom vs FE-05: the season is the scored unit; closes are audit records (§21.11).
4. B4 S/R scales and delegability L-levels renamed SEV/REV/A0–A4; B2 baselines BL-*; KILL-MARK and KILL-PAIR written
   KILL-GYM-MARK and KILL-GYM-PAIR with aliases (R1 §3.4); meta's GATE-M*, GATE-GYM-* written G-M*, G-GYM-* (R1 §3.4).
   The spine itself still writes GATE-GYM-04 and GATE-M1-REVEALED-SLATE; I used the R1 canonical G- form.
5. MOC approval: DESIGN federally, legal floor in California (DR-27, C086, FE-14).
6. FOIL-1: B2 runs it in the M1 gym; FE-16 moves it to M4. FE-16 followed (§21.9, §21.12, G-INTEG-04).
7. Marked Reliability seasons: meta lists three checks, FE-21 four (adds G-GYM-04 TOST). FE-21 followed.
8. Salts: meta PQ-1 says TAN and salts are additive; FE-27 says salts are whole-stream trace accounts and TAN is
   carried. FE-27 followed (§20.9, §21.6).
9. B1's (ℝ,max) and (2^F,∪) joins vs DR-X4-5: presence derived from OriginVec with τ; no max/union joins.
10. GB-B1-2's $139k/d bias-recovery figure is restated at $52.5k/d per DR-X4-19 (X4 L17: k = 1 vs k = 16 conflated).
    §20.6 uses $52.5k/d (≈ $19M/yr), which sits at the same order as C067's > $20M/yr gap. Other parts quoting
    $139k/d should be corrected.
11. RP 755: the UK HSE criticism is quoted as a caveat; limits are still hard floors. Texas City shift and sleep-debt
    figures come from secondary summaries of the CSB report and are marked [U]; verify against CSB 2005-04-I-TX.
12. NSPS Ja: P03 gives 227 kg SO₂ in 24 h, RR6 §10.3 gives 500 lb. Same threshold; both shown.
13. Benzene fenceline: P03 gives the 14-day sample and 5-day RCA start; RR6 adds the annual rolling Δc basis. Merged.
14. C088 is about Band C commercial conduct rules; the nomination affidavit is C108 (VER) per FE-14. Cited C108.

Departures from the spine or sources, and why
- FE-14 splits DC-NOM and DC-NOM-AFFIDAVIT; §20.8 has both rows.
- §20.8 ceilings: I give the default (a) level, B4's ceiling and the FE-13 test lane (BET-14a/14b), not per-option
  levels under OPEN-OWN-01 (b)/(c). D9 should confirm.
- IW-01's RateForm enum is extended with NH4HS, NH4ClDeposit and HclDewPoint (RR6 §7.2 mechanisms). DESIGN extension.
- PSM records, PSEs and permits-to-work sit in an `hse` module of forl-events (M1). R1 has no HSE crate and ADR-023
  allows new crates only as proposals. D12 may prefer forl-contract or a new crate (proposal only).
- Field execution capacity exists at M1 as a world constant, before forl-workforce (M4, ADR-023).
- API RP 939-C, 941 and 584 are treated as licensed (OPEN-INTEG-01/02) out of caution; their terms are [U].

New IDs minted (R1 grammar; for D13's registers)
- Human acts (registries/human_acts.toml): HA-CUSTODY-TICKET (B4 §6.1 names the act; the ID is new),
  HA-DEFER-APPROVE, HA-MI-SIGNOFF, HA-PTW-ISSUE, HA-PSM-AUDIT-CERT, HA-HOURS-EXCEPTION, HA-MOOC-CERT.
- Decision class (proposal): DC-ROSTER (staffing, shift pattern, overtime policy; REV2; SEV3 when psm_sensitive;
  real-company ceiling A1; MOOC hook in California). Not in R1's DecisionClassId list.
- Refusals (proposals for D12/D13; checked unused in R1 §3.5): FORL-REF-116 segregation_violation (exit 3);
  FORL-REF-209 custody_grade_without_licensed_table (exit 7; the 508/509 licence family may absorb it);
  FORL-REF-409 hours_rule_breach (exit 7); FORL-REF-410 competency_missing_or_expired (exit 7).
- Invariants: INV-TANK-01..05, INV-INTEG-01..05, INV-HSE-01..05, INV-WF-01..05.
- Gates: G-TANK-01..04, G-INTEG-01..05, G-HSE-01..05, G-WF-01..04.
- Kills: KILL-INTEG-PSTAR (IW-01 TARGET 4), KILL-WF-01.
- OPEN: OPEN-TANK-01..02, OPEN-INTEG-01..02, OPEN-HSE-01..03, OPEN-WF-01..04.
- Sketch type names: Tank, TankService, SegClassId, TitleSplit, Movement, CustodyGrade, CustodyMeasurement,
  BlendOrder, SpecSet, CertificateOfAnalysis, CoaState, OffSpecCase, LinefillPosition, BatchLot, VesselCall,
  CircuitState, InspectionPlan, InspectionResult, IowLimit, IowState, WorkOrder, DeferralRequest, TurnaroundPlan,
  PsmRecord, MocPacket, CaPackages, PssrRecord, ProcessSafetyEvent, PseTier, PermitToWork, FencelineWindow,
  EffluentReport, Position, PersonToken, CompetencyRecord, Crew, ShiftPattern, HoursLedger, WorkSet,
  ContractorBlock, FatigueEstimate, ReviewCapacity.

Numbers I derived (Appendix F candidates)
- C_TL/GSV/NSV (§20.5); Wiehe margin (§20.3); catalyst ΔT_req with illustrative E = 100 kJ/mol (§21.4); FCC make-up
  tonnage (§21.4); fouling fuel and CO₂ with [U] c_p, efficiency and emission factor (§21.5); corrosion posterior
  and remaining life (§21.7); IW-01 ΔP* TOY (§21.6); Weibull conditional 0.90 (§21.8); flare SO₂ (§22.5); RP 755
  cases (§23.4); FTE per seat (§23.6); 61,300/130 employees per site (§23.2); 60 cards/day queue (§23.9).

Cross-references assumed
- D3 §14 StreamState (ADR-026 columns, OriginVec, IdealVol60, TAN, salt trace accounts); §15 CVC P* and its columns.
- D4 §17/§18 unit cards (catalyst kinetics, desalter efficiency); §19 forl-emissions (flare SO₂, NHV_cz, CO₂).
- D6 §24 truth/observe/events (BiasProcess, failure streams, IW-23 priors); §25 clocks (INV-SP-11); §26 MILP
  scheduling and RCPSP (ORC-15); §27 recon (IW-07 desk, book-vs-physical loss, RCN0).
- D7 §29 Netback (nominations, apportionment, demurrage, RackMinus, DC-NOM-AFFIDAVIT); §30 Gazette (RVP seasons,
  INV-REG-01/02, permit editions); §31 Treasury (TitleSplit at M3, S&O, LIFO).
- D8 §34–§39 seasons, marks, foils (FOIL-1 at M4, FOIL-3, FOIL-4), IW-27, power (C072, FE-25).
- D9 §44 human-acts registry (every HA-* above); §45 MOC/PSSR packets, OT boundary, conduit CD5, OPEN-OWN-21.
- D10 §48 Fenceline sources (FED-14, FED-19, FED-26, FED-37, EPA-04/06/07/09/20/31, ST-16/19/25).
- D11 §54 alloy and catalyst packs (OPEN-OWN-02).
- D12 crate table: forl-workforce (E, M4), forl-emissions (K, M1), placement of the `hse` module.
- D13 gate register and refusal numbering for every new ID above.
```

## 06_partIII_d.md

```
DRAFTER NOTES (D6, 06_partIII_d.md, §24–§27)

Contradictions and how they were settled
- Tick vs SimTimeNs: R1 ADR-003 and §4 use `Tick`; ADR-024 makes it `SimTimeNs` (ns). Used SimTimeNs throughout, with
  Tick noted as a retired alias. B1 §6.9 says i64 seconds; DR-14 resolved this to ns.
- Scored atom: R1 §4.10 calls PeriodId "the scored and paired atom"; FE-05 makes it the season. Followed FE-05.
- DesignId: R1 §4.10 includes the seed-tree root commitment; FE-05 excludes seed commitments. Followed FE-05.
- WorldIndex axes: B1 {market, crude_lots, equipment, weather, instruments, demand, carrier} and B6 WorldDraw
  {market, regulatory, counterparty, logistics, macro} were merged into FE-05's axis list.
- G-OPT timing: B3 and R1 FD-07 say M1–M2; the meta ladder lists G-OPT at M3. Raised as OPEN-PLAN-01 with an M1 gate
  default. Used canonical G-SUB-OPT, per R1 §3.4.
- BET-06 falsifier: the meta wording "> 5× the 10–100 ms band" is replaced by FE-18 (median or mean > 100 ms).
- G-M3-SIMPLEX: B5 says ≥ 5× warm-start speedup; B3 says ≥ 2× end to end. Kept both (B3 as the entry bar, B5 as the
  gate).
- Multiplicity: the mining plan text says Bonferroni; the lifted fmine-recon code defaults to Šidák (OPEN-TIE-03).
- fmine-recon pin: at R1's pin 7ccdef62 the bias, identifiability and certificate modules do not exist; they landed in
  a99a6ecc (BD-152/153/156). This is a real gap in ADR-011/FD-15 (OPEN-TIE-01). Needs a lead or D12 ruling. (Ruled: pin
  moves to a99a6ecc, FD-15.)
- fmine-numerics bounds of 128 observations and 64 constraints are far below site scale (OPEN-TIE-02).
- B1 names "priority classes" for same-tick order but never enumerates them. §25.4 proposes nine classes as the
  fail-closed rule (OPEN-CLK-01).
- G-SP-03a internal consistency (derived): 64 hourly 30-day forks in ≤ 5 s on 8 cores needs about 473 refinery-
  years per core-hour, more than the 300 headline. What-if forks therefore default to the Day clock. The lead or D13
  should confirm the intended fork resolution. (Ruled: G-SP-03b on the Day clock, §66.4.)
- Planner DOE and INV-OWN-03 use §24.5 and ADR-010 (§0.8). The planner depends on plan, gym-contract and opt (R1's
  observe edge is dropped, R4-cc_J-01). The trusted world builder publishes the θ_nom DOE across the Actor seam as an
  actor-safe `PlannerDocument` (FE-02 wording).

Departures from the spine
- None structural. Headings are exactly as spine §4, with no PART heading. Used canonical G- forms for B5 GATE-* names
  (G-M1-RECON, G-M2P-*, G-M4-SCHED, G-M3-SIMPLEX, G-M1-ANCHOR-LIFT, G-SP-0n); KILL-* unchanged.

New IDs minted (R1 grammar; area codes SR = Shadow Refinery, CLK = clocks, PLAN = Slate, TIE = Tieout).
PLAN was chosen over SLATE because R1 already uses OPEN-SLATE-01 for the crude revealed-slate test.
- Gates: G-SR-TWIN, G-SR-IDENT, G-CLK-ORDER, G-CLK-AXIS, G-PLAN-SURR, G-TIE-LIFT.
- Invariants: INV-SR-01, INV-CLK-01, INV-CLK-02, INV-PLAN-01, INV-PLAN-02, INV-TIE-01, INV-TIE-02.
- OPEN: OPEN-SR-01..05, OPEN-CLK-01..03, OPEN-PLAN-01..03, OPEN-TIE-01..05.
- Refusal proposals for D12/D13 to settle (FE-06; R1 OPEN-R1-04):
  - 113 gross_error_commit_blocked; 114 direct_property_reconciliation; 115 plug_factor_refused;
  - 116 optimality_bound_unproved; 201 reconciliation_insufficient_redundancy;
  - 205 reconciliation_unidentifiable (FE-06 requires a distinct code);
  - all exit 3;
  - also mapping B3 PLAN_STALE → 502, and use of 851 for a blame_gap residual.
- Types: PlannerDocument, IdentVerdict, GapAttribution, TimeTriad, ClockPeriod, AxisKey, ActorSnapshot,
  AgentVisibleHazards, CertColor (Green/Amber/Red rule is a DESIGN proposal).
- Length: about 1,150 lines against the 900 target; the per-section phase/seat lists and failure tables can be trimmed.

Assumed cross-references
- §8 (NL rules), §10 (forecast ledger), §13–§14 (spine, StreamState, C0), §15 (CVC, assays), §16–§19 (unit cards, L0
  families named in §17), §20 (tankage), §21 (slow states, hazards), §23 (forl-workforce), §28 (market rungs, IMP-1),
  §30, §31, §35 (InfoPurchase, handoffs), §37 (terminal values), §41–§42 (verbs, blame_gap surface), §49, §51
  (archetype compiler), §57–§63 (determinism classes, seal custody), §64–§67 (RG0, RGV, gate and kill registers).
- Unverified items: the ASTM r ≈ 2.8σ_r convention [U]; QDLDL as Clarabel's default [U]; the proportional-hazards form
  [U]; Palacios-Gomez 1982 and Narasimhan & Mah 1987 [R]; Lee 1996 problem dimensions as summarized by RR6 §5.
```

## 07_partIV.md

```
DRAFTER NOTES (D7, Part IV §28–§33)

Contradictions between sources, and how this draft handled them
1. Codename collision: FA's plan §9 is "Docket: Evidence, Provenance, and Custody"; R1 §5 says no codename collides.
   This draft writes "FA Docket" for FA's subsystem (§30.1). D1 (§0.5) and D15 (glossary) should adopt that or the
   lead should rename one of them. FE-12 left the sweep [U]; this is one confirmed hit. (Settled by ADR-027: FORL's
   subsystem is Gazette. The global rename had turned FA's own title into "Gazette" in this note; restored at round 1.)
2. FE-09 vs R1 §4.6 linear Confidentiality: sketched a set-valued `RightsLabel` (tenants, walls, licence obligations)
   in §28.10 and used it in §29, §32.6, §33.5. D9 (§47) owns the schema; D12 must drop the lattice from forl-types.
   (Settled at integration: the canonical schema is §49.3.)
3. R1 ProgramId suffix "CA" is ambiguous: `LCFS-CA` means California, `CFR-CA` means Canada. Kept R1's IDs and
   always printed the JurisdictionId beside them (§30.5). Proposal for D12/D15: jurisdiction-free ProgramIds.
4. R1 §3.4 maps BET-B6-1..5 to "BET-MKT-, BET-CON-, BET-REG-, BET-ACC-, BET-CAP-01 by subject". Read as: B6-1 →
   BET-MKT-01 (= meta BET-07), B6-2 → BET-MKT-02, B6-3 → BET-CON-01, B6-4 → BET-REG-01, B6-5 → BET-CAP-01
   (no BET-ACC-01). D13 should confirm.
5. Licence of EIA spot data: R5 SRC:EIA-15 vs SRC:FED-41 (DR-X6-5). Applied DR-08's stricter rule (raw and derived
   internal) per FE-09; logged as OPEN-MKT-08 with the cheapest test.
6. FE-10 vs FE-26 on M3 seats: reconciled as Controller close on the C0 ledger from M1 (B2 Planning seat list);
   treasury and CFO views at M3 as a feature-gated test slice; CapitalAllocator scores on the dev lane at M4
   (`gate_eligible=false`) and in confirmation batteries at M5 (FE-26).
7. G-FA: FE-10 keeps the 3,000-entry budget [U]; ADJ_cc3/X2 derive ~150–300 slots per refinery-year. Kept 3,000
   as a non-blocking budget and printed both (§31.10).
8. KILL-FA-1: meta says "local certified C0 ledger labelled uncertified"; FE-10 says labelled "no FA
   certification". Used FE-10's wording.
9. FE-06 proposal: kept 811 as its own row with parent 510 (708 is already an alias of 510). D12/D13 settle.
10. B6 GB-B6-4 (amended) mixes 2026 totals after reallocation with advanced before it; §30.4 shows the consistent
    pre-reallocation set ($13.4/bbl) beside B6's ($13.9/bbl); both are gross obligation with [U] prices and pool.
11. B6's five-field `WorldDraw` replaced by B1's `WorldIndex` with FE-05 axes; `WorldDraw` kept only as one sample.
12. B4 gives DC-NOM A3 + witness and DC-SPOT A4 + witness; FE-17/DR-X5-2 cap them. Wrote "capped per OPEN-OWN-11"
    for DC-NOM (it is REV2, so the REV1 cap of repair (a) may not reach it) — D9 should state DC-NOM's ceiling.
13. C098/C108 say "L1" (C090 delegability scale). R1 §3.3 maps delegability to A0–A4 without a table; §29.6 defers
    the mapping to §44 (D9).
14. RR3 checked FA at 86f817fa; R1 pins 47a8b993e9. FA facts in §31.10 were re-checked read-only at FA's current
    head (13 units, no barrel; LIFO law refused for IFRS; feed caps 128/32/8,192 at external_subledger.rs:38–40;
    README RED verified at 46e48c36102d). D12 binds the admitted revision.
15. Raw P03's Canadian Competition Act details are not in the audited claim set; marked [U] (§33.5).

Departures from the spine (none intended); design choices beyond the sources, each labelled in the text
- "One real tenant per regional market" for gym-trained pricing or capacity policies (§33.5): DESIGN derived from
  C109(c); OPEN-MKT-10 with counsel review as the test.
- Company seats as existing roles with `SeatScope::Company` (R1 has no CEO role; B2's "Capital allocator (CEO)" =
  CapitalAllocator). Proposal for D8/D12; no new SeatId role minted.
- Cash-flow-hedge OCI computed FORL-side because FA has no OCI/contra account types (RR3): needs a new UA-FORL ask
  (number to be assigned by the lead/D11/D15).
- Profit-gain conduct index in G-MKT-07 attributed to Calvano et al. with [U] on the exact normalisation.

New IDs minted (R1 grammar; area codes MKT, CON, REG, ACC, FIN, CAP)
- Invariants: INV-MKT-07 (no RVO on RIN-embedded cracks without fitted π), INV-MKT-08 (endogenous prices recomputed
  per branch), INV-CON-01 (one title point and one risk-transfer point; movements emit CustodyMovementEvent),
  INV-CON-02 (nominations ≤ verified receipt capacity), INV-CON-03 (trading effects carry Tag 50 / aggregation /
  hedge status; limits are requirements), INV-REG-03 (program and permit limits are requirements), INV-REG-04
  (sanctions: Unknown = hit), INV-ACC-04 (title balance per tank), INV-ACC-05 (intra-company eliminations),
  INV-FIN-01 (liquidity floor on the Day clock), INV-CAP-02 (pre-closing ordinary-course guard).
- Gates: G-MKT-06 (mixed-frequency Day-clock qualification), G-MKT-07 (conduct diagnostics for MX3L), G-CON-01
  (counterparty admission; inverted KILL-MKT-02), G-CON-02 (receipt-capacity / air_barrels), G-REG-02 (pack
  completeness at load).
- Kill: KILL-CAP-01 (Shapley over budget → ordered chain with order band).
- OPEN: OPEN-MKT-07 (regime coupling), OPEN-MKT-08 (EIA spot licence), OPEN-MKT-09 (RIN pass-through π; DR-X6-16),
  OPEN-MKT-10 (one tenant per region), OPEN-CON-01 (rack factor; X6 I-8), OPEN-CON-02 (Jones Act waiver data),
  OPEN-REG-01 (sanctions list source), OPEN-REG-02 (fuel-spec values), OPEN-ACC-01 (turnaround deferral vs expense),
  OPEN-ACC-02 (joint-cost policy), OPEN-ACC-03 (sites as entities vs dimension), OPEN-CAP-01 (scenario count).
- Refusals (proposed, for D12/D13): FORL-REF-813 sanctions_screen_failed (exit 7); FORL-REF-852 pre_closing_control
  (exit 7). Both are 8xx rows with exit-7 exceptions (bold in the registry).
- ProgramIds (proposed): OFAC (sanctions lists, US), TIER3 / CARB fuel-spec packs; DecisionClassId DC-NOM-AFFIDAVIT
  is FE-14's, not minted here.

Cross-references assumed
§15 (CVC per site), §20 Gantry (racks, certification, CustodyMovementEvent), §22 (permit register, IW-24), §23
(forl-workforce crews for turnarounds), §26 (PlanCertificate, seasonal RVP planning), §27 (plan–actual waterfall),
§37 (IW-06 pool columns, IW-27 random horizon), §38 (MDE), §40 (leaderboards, contamination), §44 (delegability
L1 → A-level mapping; DC ceilings), §47 (RightsLabel schema, count/absence tests, ConductPolicy approval), §49
(Tier-A rulings per series), §51 (archetype compiler; IMP-1 inputs), §57 (money type), §66–§67 (gate and kill rows
for every ID above), §70 (phase table consistency with the Part-level phase map at the top of Part IV).

Length: ~1,400 lines against a 1,000-line budget. If the lead must cut: §28.4's factor table and §31.10's FA facts
overlap with Parts VII and IX; §29.4's rail/truck paragraph and §32.4's grounding table can be shortened.
```

## 08_partV.md

```
DRAFTER NOTES (D8, Part V §34–§40)

Contradictions resolved (followed meta/spine; flagged for the lead):
1. Atom: R1 §4.10 says PeriodId is "the scored and paired atom"; FE-05/FE-27 make the season the atom. Followed FE-05.
   R1's DesignId includes the seed-tree root commitment; FE-05 excludes seed commitments. Followed FE-05.
2. G-GYM-02: B2's total order "B3>B2>B1>B0>B4" is superseded (B2 T1 −0.72; B7 inversion −$33.61M/yr; DR-X7-6; X3/X7).
   Replaced with by-construction orderings + placebo + one witnessed positive contrast + applicable foils.
3. G-GYM-03: B2/B7 ">= 95% of paired seasons" replaced by a paired aggregate test with declared margin (DR-X3-3).
   CONFLICT: D5's G-INTEG-04 (05_partIII_c.md) keeps >=95% and puts FOIL-1 at M1, against FE-16 and DR-X3-3. Lead to
   patch D5 to FOIL-1 at M4 and the aggregate rule.
4. Foils: FE-16/DR-I-M3 scope (FOIL-1 at M4) vs INT-cc3-20 (pilot runs FOIL-1..4 at M1): followed FE-16; D15 records
   it in Appendix C. New foils from RGX-02(a): B7 says "FOIL-(k+1)"; I wrote "next free FOIL-k, k >= 8" to keep
   ADR-025's single numbering. Needs a ruling.
5. Competence gate: FE-03 merges G-ROBOT-01 / G-GYM-09 / G-SG-01. I used D9's canonical G-SG-01 (gym arm) with
   alias G-GYM-09.
6. G-GYM-04: B2's "CI contains 0, width <= MDE" replaced by TOST on adverse strata with independent run-outs (DR-X3-7).
7. GB-B2-2 arithmetic corrected to −59.79 (DR-X3-6). gamma written as a factor (FE-32), not WACC (IW, by_agy).
8. Power: R1 G-M1-GYM-POWER (.90/.01) re-scoped to per-StudyDecl (DR-16). FE-25 both settings stated.
9. W2: B2 had W2 default at M3; used DR-I-M2/FE-10 (fixture M3, scored M5). Capital seat M4, dev-lane scored
   (`gate_eligible=false`), battery-scored M5 (FE-26).
10. C072's blending delta is $/bbl of blended gasoline on a 100 kb/d pool, not crude charge; stated it explicitly
    (~$0.05/bbl crude at 200 kb/d).

New IDs and grammar (R1 grammar; for D12/D13):
- SeasonKind `Company`: SeasonId `<battery>/<W1|W2|W3>.<Ops|Planning|Reliability|Capital|Company>.<k>`.
- FORL-REF-716 mark_dimension_unqualified (exit 3); 717 confirmation_block_reused (exit 6); 718
  mark_free_check_missing_or_disagrees (exit 8). 707 trigger amended to "missing required fixed forecast slot".
  D6's 113-116/201/205 collisions are not in the 7xx range.
- OPEN-GYM-11 (Company-season token ratio vs BET-10), OPEN-GYM-12 (missing-slot scoring rule).
- CurriculumId `CUR-<name>-v<k>`; types SeedBlockId, ArenaSecret, MarkFreeCheck, PoolColumns (renamed `AttributionColumns` in round EDR), SlotFill.
- Numeric TARGETS I introduced: PolicyIr <= 64 rules, <= 8 comparisons per guard; forecast coverage >= 95%;
  Company-season per-seat decision counts (391/yr) [U]. Goodhart default threshold max(25%|Δ|, MDE) adapts OPEN-B2-1.

Departures / my derivations (labelled TOY or DERIVATION in text):
- FOIL-2 3-month inventory example (−$1.09M vs raw +$26.40M) is constructed; values TOY.
- MDE table from B7 sigmas (DERIVATION [U], DR-X7-7); N for $0.25/$0.10 per bbl; reliability flagship 48–96 ry
  (C072 x 1.8957). FOIL-1 z = −1.97 from T2 (passes .05, fails .01). R2 recomputed: z = −1.965, a nominal dev
  catch but not a powered one (§36.6); reliability is now 25.51–51.02 / 48.36–96.72 years per arm (§38.5).
- IW-27 worked numbers (P(H<=12m) 7.7%, P(H>10y) 44.9%/46.3%). Exposure SE $2.92M over 30 seasons (TOY).
- Ops seasons placed at M2 (Day-clock qualification FE-10; BET-10 at M2) — not explicit in sources.
- Company season phasing (M3 test, M4 W1 scored with Capital reference-cast, M5 full/W2) is my design.

Round 2 (R2-G V–VII; R2_agy_1 and R2_cod_1; disposition in planning/reviews/R2_G_V_VII_DISPOSITION.md):
- New IDs: G-GYM-10 (handoff round-trip liveness, M1); `MoveBatch` with `max_moves_per_wake` (WakePolicy, default 8);
  `StandingOrderOp` {Install, Replace, Revoke} and `renew_lead_ns`; `HandoffId`, `HandoffState`, `HandoffResponse`;
  `HandoffKind::{FeasibilityCheck, InterSiteTransfer, CapitalAllocation, LiquidityAlert}`;
  `WakeTrigger::{HandoffResolved, OrderExpiring, OrderFallbackFired}`; `AgentMove::{HandoffReply, ModelUpdate}`;
  `Abstain.wake_on`; `AuditCostColumns`; `K_voi` (default 5); `SeedParentMap` and `stratum_plan` in `StudyDecl`;
  `MarkFreeCheck` interval fields; `RankAgreement` {Agreement, Disagreement, Indeterminate}.
- No new refusal code. 702 gains subcase `move_batch_over_cap` (follow-up to §60.9 to register the subcase).
- Statistical rules made exact (R2-cod_1-01..13, -18): FOIL-7 ε tolerance; one-sided foil margin test with frozen
  alternative and certified power; deterministic placebo; TOST at 100(1 − 2α_eff)%; IW-27 tail-widened intervals
  and bucket timing; parent-level inference unit; frozen estimator and SigmaReceipt; barrel basis; zero-event
  convention. LQ-R2G-1 (ruled): the spine's FE-25 is corrected to the unrounded flagship range 1.30–3.26 (the earlier
  1.33–3.22 was rounded-dev × 1.8957).
- Dedupes: §34.3 same-tick rule now points to §25.4; §39.3 W3 conduct points to §33.5 and §47.

Round EDR (external deep review; EDR-D; disposition in planning/reviews/EDR_D_DISPOSITION.md):
- FE-34 home: §37.8 rewritten. New types: `PrimaryUtility` {OwnerValue, OperatingCash}, `SecondaryTask::MarketNeutralSkill`,
  `MatchedUninformedBenchmark` (MUB), `AttributionColumns` (alias `PoolColumns`). Equations (37.4a) declared drift,
  (37.4b) E = E_drift + E_innov, (37.4c) increment over the MUB, (37.5) MNS_raw (the former mean_pool_delta),
  (37.5b) MarketNeutralSkill, (37.6) OwnerValue and Δ_OV. Ranking: lower bound of Δ_OV within the mandate (§38.6, §40.4).
- FOIL-7 redefined as the information-free speculator (§36.4, §37.8): MUB ε rule with undeclared-drift and planted-leak worlds.
- §37.7: `AvoidabilityWitness`, `Avoidability`, `ForcedAtCurrentState`; FX-EDR-13; `TailRiskContract`, `TailEstimate`.
- §37.3: `MarkLine.{disposition, value_curve, bridge_mismatch}`; market-mark admission and continuation qualification.
- §35.5: `DecisionServiceModel`; mandatory items on FE-39's `ObligationQueue`; `WakeTrigger::OrderFallbackFired.infeasible`.
- §38.3: `ControlMean`, `ControlVariateSpec`; §38.6: `SamplingLawReceipt`, `ArmWeightRelation`, `LawKind` in receipts.
- §38.2 `StudyDecl` gains `utility`, `secondary`, `entitlement` (EDR C10, §24.9 home), `sampling_law`.
- New subsections: §35.13 (A08, G-XT-08), §36.9 (A06, G-XT-06), §38.9 (operating characteristics).
- Keys cited (EDR-7): avoidability_witness_missing, executable_arbitrage_in_world, sampling_model_undeclared,
  control_mean_population_mismatch, obligation_queue_overflow.

Cross-refs assumed:
- Part III §20 (custody specs), §27 (OPEN-CLK-01 same-tick classes, D6); Part IV §28.3/§28.7 (rungs, IMP-1), §29,
  §30, §31 (HedgeMandate); Part VI §41 (verbs, MCP), §43 (DecisionCard), §44–§46 (Warrant, INV-WAR-3, GATE-WAR-03,
  G-SG-01/04), §45 (forl-policy artifacts); Part VII §49 (vintage refusal code), OPEN-OWN-20; D13 owns the canonical
  GATE-Q001 row; D12 settles refusal codes; B7 gauntlet (§64–§66) owns G-VV-RGX-02.
```

## 09_partVI.md

```
DRAFTER NOTES (D9, Part VI §41–§47)

Contradictions resolved, and how
1. FE-14 overrides DR-27: MOC/PSSR authorization is a FACT legal floor in California (8 CCR 5189.1(n)(4)-(5)) and a
   DESIGN prudence floor federally (1910.119(l)(2)(v); C086 PART). HA-MOC-APPROVE carries both jurisdiction rows.
2. FE-03 overrides R1 phases: minimal forl-warrant at M0 (R1: M1); forl-signer key-custody proof at M0 (R1: M2,
   full ceremony stays M2); forl-mcp minimal projection at M1 (R1: M2).
3. OPEN-OWN-11 default "one level lower for every SEV2 class" is applied only to ceilings above A2. Applied
   literally it would put DC-OPS, DC-BLEND and DC-TANK at A1, contradicting B4 §6.2 (A2 is the default lane for all
   non-attestation classes). LEAD TO CONFIRM.
4. B4 GATE-WAR-04 (29 salts, 0 misses) replaced by 200-300 salts per approver-class (FE-15; DR-X5-5); B4's
   "0.8 from mining" calibration threshold deleted (DR-X5-4).
5. B4 ceilings DC-SPOT A4+witness, DC-HEDGE A3, DC-RIN-TRADE A3 fail INV-WAR-12; §44.6 uses repair (a) (A2) as the
   fail-closed default and lists repair (b) (<= A3 with veto-before-binding) as the option-(c) path (DR-X5-2; FE-17).
6. Competence gate is G-SG-01 with two arms (gym 20 tasks >= 18; surface 40 tasks >= 36); G-ROBOT-01 and G-GYM-09
   are aliases (FE-03). D8 (Part V) and D13 (gate register) should use the same ID.
7. KILL-WAR-P uses B4 Attack 3's four candidate classes (tank allocation, blend recipe, fouling-triggered cleaning,
   nomination revision), not the P-lane classes in general.

Departures and interpretations (flag for lead)
8. OPEN-OWN-01 (c): meta's text names only "R1 [= REV1] commercial classes at A3 with a veto window, via a
   post-M2 pilot write lane at M5+"; FE-13 puts BET-14b (DC-LAB, DC-SCHED external writes) on that same pilot
   write lane, so I place BET-14b under (c) and not (b), because (b) is FORL-ledger only. Consequence for D5 §21.9/§21 table: "DC-WO ... A4 needs option
   (b)+" should read "needs option (c)" (CMMS is an external write).
9. OPEN-OWN-01 (d): my reading is that P survives as the site's own MOC act on a file FORL drafted; warrantd is never
   deployed; BET-14 is retired. The meta row does not say.
10. "A2-draft" is a label for Band B classes (agent drafts, human performs the act, FORL dispatches nothing); it is
    not a new AutonomyLevel variant.
11. DecisionCard is placed in forl-gym-contract (K) as one schema for both universes; R1 does not place the full card
    (mining had fmine-helm). Proposal for D12's crate map.
12. on_demotion actions per class (§44.6) are DESIGN proposals; "last confirmed nomination stands" relies on carrier
    tariff default rules, which are [U].
13. G-SG-02 pass threshold ">= 26/32 seeded tasks name the first cause" is B4's 80% scaled to DR-X5-17's 32 seeded
    tasks (DESIGN). The power of G-SG-03's 5-point accuracy margin is not computed in any source; §41.11 requires it
    in the StudyDecl before the run.
14. Earnable-years rows for turnaround (4.5 y interval) and M&A (~10 y) are back-derived from GB-B4-1's 1,346 y and
    ~3,000 y at n = 299.
15. Version carry-over live requirement 1.23 y (SEV2 daily, rho = 0.5; X5 L120) => pinned-principal lifetime >= 2.46 y
    (DR-X5-7's "2x"). Pinning feasibility stays [U].
16. Fork budget uses INT-cc3-8 (forks <= floor(5 s x slots / p95)) and D6's Day-clock default (lead ruling on D6).
17. ADR-027 applied: "Gazette" (forl-rulebook) replaces "Docket" in §42.2.
18. Worked card (§43.6) is TOY throughout: Brent $73.20, +$1.00M/-$1.90M branch values, p = 0.75, $0.01M check
    cost, SRU passport ages. Derivations are inline.
19. DC-STAFF (my earlier draft) dropped in favour of D5's DC-ROSTER; HA-MOOC-CERT (D5) used, not HA-MOOC-CERTIFY.
20. RightsLabel field names match D7 §28.10 exactly; RightsLabel::derive and AccessEvent are additions. The
    ConductPolicy object and G-MKT-07 are D7's (§33.5); §47 adds only GRD-CONDUCT-01 and G-WAR-07.
21. 405 is extended (DESIGN) so a witness citing a passport past its staleness budget counts as missing.
22. Refusal numbers: I mint none. The reconciliation-identifiability refusal used by diff_plans (FE-06) is left to
    the catalogue (§11) because FORL-REF-113 is claimed by drafter D2 of Part II (support_or_additivity_mismatch),
    D5 (segregation_violation) and D6. D5's FORL-REF-409 hours_rule_breach does not collide with R1's 401-408.

New IDs (R1 grammar; for D13's registers)
- Invariants: INV-SG-6 (wake-delta completeness); INV-WAR-13 (stop-work never countermanded); INV-WAR-14
  (single-use A2 token bound atomically to one digest); INV-WAR-15 (monotone rights-label derivation).
- Gates: G-SG-06 (blame_gap five-way validation, two-directional); G-WAR-07 (conduct diagnostics liveness).
- Guard: GRD-CONDUCT-01 (one policy/model digest per regional market of real competitors).
- OPEN: OPEN-SG-03 ("could have verified" rule per passport origin; default three-way split).
- Decision class: DC-PRA (price-reporting submissions; default A0 barred; C098).
- R1 integration (G3) added: refusal 411 stop_work_active (for §60.9); HA-APPROVER-BUDGET; AuthorityRoot,
  ApproverSessionCert, StopWorkState (sketch types). G-WAR-07 is G-MKT-07's liveness arm (owner forl-market).
- Human acts in registries/human_acts.toml not in R1: HA-CUSTODY-TICKET, HA-PTW-ISSUE, HA-DEFER-APPROVE,
  HA-MI-SIGNOFF, HA-HOURS-EXCEPTION, HA-MOOC-CERT, HA-PSM-AUDIT-CERT (all D5); HA-PSSR, HA-RMP-CERT, HA-GHGRP-CERT,
  HA-LCFS-CFR-REPORT, HA-SEC-CERT, HA-NI52109-CERT, HA-FA-PERIOD-LOCK, HA-NOM-AFFIDAVIT, HA-ATS-OPERATOR,
  HA-GRANT-SIGN, HA-RATIFY, HA-WORK-DIRECTION, HA-STOP-WORK (a right, listed so INV-WAR-13 can reference it).
  B4 names HA-COA-RELEASE, HA-MOC-APPROVE, HA-PSSR, HA-RFS-COMPLIANCE, HA-TITLEV-ACC.
- Types: PassportId grammar "PP-<site_uid>/<KIND>-<n>-<NAME>" (display form shortened in examples); ForecastSlot;
  RefusalPayload; VerbRow/QuestionRow fields phase, universes, roles, projections added to B4 §6.9(a).

[U] items carried
IEC 61511 cl. 11.2.4; IEC 62443 zone/conduit clauses; CISA/NSA AI-in-OT principles content; NAMUR level
definitions; GHGRP certification rule text; LCFS/CFR reporting roles; CSA Z767 and E2 rows; Calvano's exact
Delta normalisation; RP 755 limits; tariff default nomination rules; AB 325; NI 52-109.

Round 2 (R2-G V–VII; R2_agy_1 and R2_cod_1; disposition in planning/reviews/R2_G_V_VII_DISPOSITION.md)
- Clusters, each still <= 7 (FE-22): simulate +plan_solve (whatif_estimate -> whatif --estimate-only); resolve
  +recon_run (warrant_history -> warrant_show --history); observe +state_query, +claim_list (stream_state, tank_show
  -> state_query --domain plant --kind stream|tank); prepare +abstain (feasibility_request -> handoff --kind
  FeasibilityCheck); handoff gains --reply. M0 Admin verbs ingest_run, assure_public registered.
- New IDs: INV-SG-7 (surface completeness, M1); G-SG-08 (dev-lane trajectory diff, M1); cold-start arm of G-SG-01;
  VerbRow.cli_path; ActionCall / NextAction structured {verb, args, cli}; envelope `budget`; SurfaceBackend
  (WireBackend, ActorPortBackend); ConstraintPassport.schedule (HorizonSegment); sitrep/what_binds --scope company;
  ApproverSessionCert, HumanAuthorityToken, Ratification, GymApproval typed in §44.3 (single home); EffectIntent
  gains site and requested_level; 405 exempts DoNothing and BuyInformation on the stale passport.
- No refusal code minted. Follow-ups to §60.9: an Evidence-family code (exit 3) for `pack_unacknowledged_gap`
  (agy proposed 212, which is no_claim_in_domain); 702 subcase `move_batch_over_cap` (Part V).
- Salt calendar corrected to S / (min(20, lambda_class) * f * k); shadow-replay salt lane was lead question LQ-R2G-2,
  ruled: a separate diagnostic stream that never counts toward G-WAR-04.
- Dedupes: §41.5 same-tick rule points to §25.4; §44.6 per-phase cap table removed (carried by §46.4/§46.5);
  §47.6 diagnostics point to §33.5 (G-WAR-07 paragraph kept as the predicate's single home); §42.4 GapCause
  removed (home §27.7). §44.9's zone table kept until §63.3 absorbs it (follow-up).

Cross-references assumed
§11 (refusal catalogue), §14 (OriginVec, C0 ledger), §15 (CVC (alias D2), P*), §20-§23 (HA-* origins, DC-ROSTER,
MOOC delta), §26 (PlanCertificate three-way split), §28.10 and §33.5 (RightsLabel, ConductPolicy, G-MKT-07,
OPEN-MKT-10), §35 (DecisionCardLite, AgentMove, handoffs, handover scoring), §36-§38 (baselines, scoring, MDE,
sealed sets), §52 (publication guard, FE-24), §58 (Cx::attenuate), §60 (crate layers), §63 (signer custody),
§66-§67 (gate and kill rows for every ID above), §69 (OPEN-OWN packet), §70 (phase table).

EDR round (integrator EDR-E; disposition in planning/reviews/EDR_E_DISPOSITION.md)
- New subsections: §43.9 (track A01, G-XT-01), §44.11 (FE-39 canonical: AuthorizeAndReserve, Reservation,
  ProbeEffect, PolicyPackage/DeploymentRecord, ObligationQueue, AuditReceipt/CallerProjection), §45.10 (FE-36
  canonical: SamplingModel, AttemptLedger, ChangePointEvent, ConfidenceSequence, CalibrationQualification, OC table),
  §45.11 (track A10, G-XT-10). No ## section added.
- New invariant ids INV-WAR-16..20 (§44.10). No gate id minted except G-XT-01 and G-XT-10 (EDR-8); G-XT numbering by
  track number is a lead question.
- Refusals cited by §60.9 key only (EDR-7); EDR-F assigns numbers.
- Recomputed (python3): FX-EDR-03/04/08/16/19 values; n_T table; CS thresholds and OC (exact DP); calibration TOST OC;
  gate OCs for G-SG-02/03/04, G-WAR-04; earnable-years 408 column; 485.18 waiting time; 448.5 carry-over.
```

## 10_partVII_appI.md

```text
DRAFTER NOTES — D10 (Part VII §48–§52, Appendix I)

Sources read: spine (incl. §9 FE-01..FE-33 and §10 heading rule), meta, R1 §3/§4/§5, RR5 report and CSV, B5 in full,
X1, ADJ_cc2, by_cc distillation (DR-X3-18, DR-X6-5), B2 §6.6, MOR C005 C012-C015 C051 C064 C071 C072 C081 C091 C093
C109 C114 C119 C123 C127 C134 C137 and E103-E115, IW-18/23/24, disagreement register DR-03/08/10/12. For alignment
only, read without editing: LEAD_INTEGRATION_LOG (ADR-027, FE-17 ruling), Part IX refusal table, Part X gate registry.

Contradictions and how they were handled
1. Brief path: planning/research/R5_public_data_catalog_us_canada.csv does not exist. The CSV used is
   planning/research/R5_public_data_catalog.csv (242 rows).
2. Tier counts. B5's 205/22/15 is UNVERIFIABLE (X1 L4), and X1's keyword pass gave 169/59/14. D10-v2 (committed per
   row in Appendix I) gives A 142 / B-at 5 / B-sa 1 / C 88 / REF 1 / no data 5, with tu 72. The difference from B5 is
   mainly the 45 state and district rows, whose terms are unknown ("public record ... no explicit licence"); they are
   internal until counsel rules (OPEN-DATA-02). B5 put CA and TX records in Tier A.
3. RESOLVED by lead ruling (revision 2). FE-09's Tier-A-only rule is scoped to EIA-derived market factors and
   Contango/M1 market acceptance (Codex FE F9). DR-X1-17 governs everything else:
   - B-attribution (CC BY; CER attribution terms) is publishable with the notice carried in the RightsLabel.
   - B-share-alike is publishable only under the same licence; otherwise it is internal.
   - Unknown-terms state and district rows are internal until counsel; known public-domain or CC BY rows are not
     blocked.
   The changes in this file are: §49.1 verdict; §49.3 derivation rules 5 and 6, the classifier, counts and lanes, and
   the OPEN-OWN-04 reading; INV-DATA-08; G-DATA-RIGHTS-01 (f); §48.1, §48.9 and §48.13; §50.9 atlas; §52.6 products;
   and the Appendix I legend, counts and every rights cell (D10-v1 → D10-v2).
   - The TX/CA unit-event monitor was re-checked. RR5 records no public-domain or CC BY terms for TCEQ, SCAQMD,
     BAAQMD, CEC or CARB, so the state layers stay internal and the M0 public monitor is NRC plus FIRMS. Cheapest
     unblock: four terms pages to counsel.
   - The ruling newly unblocks Québec CC BY (atlas IDs, SPEDE auctions in the credit tracker), CER Market Snapshots
     capacities and COA-derived products.
   - OPEN-OWN-04's default "Tier B fetched at run time" is read as applying to raw Tier-B bytes in packs and fixtures,
     not to public products. Lead to confirm.
   - The scratch generator (gen_appendix_i.py) still encodes D10-v1. A full scratch volume (ENOSPC) prevented a
     rerun, so the D10-v2 cells were edited in place and counted by hand. The v1→v2 mapping is in §49.3. CI must
     encode D10-v2 when it imports the registry (G-DATA-RIGHTS-01 (a)).
4. FE-23 says "EventObservationClass (which keeps PublicObserved and PilotObserved)". Read literally, this conflicts
   with R1 §4.6, where those values belong to EvidenceLane. I kept EvidenceLane = {PublicObserved, ArchetypeSimulated,
   SyntheticTruth, PilotObserved} and EventObservationClass = {ObservedRegulatorOrSatellite, ReportedDisclosure,
   InferredFromAggregates} as separate enums (§49.5). Lead to confirm.
5. The meta says "Tier C never enters a fitter". FE-23 supersedes this: TierCInternalCalibrationOnly may enter
   internal fits; ReferenceOnlyNoDerivedFit (ASY-04) never does. R1 §4.3 "Public assays SRC:ASY-01..04, Tier C,
   internal calibration only" also conflicts (ASY-04 is REF per RR5 and FE-09). Suggest R1 rename that row "vendor
   assays".
6. EIA spot: DR-X6-5 (raw values internal, parameters allowed) vs OPEN-R1-08 (TIER-C). The stricter default and FE-09
   (as scoped by the lead) are used. EIA spot, futures and Henry Hub rows are TIER-C (third-party values). Every
   Contango factor calibrated from an EIA price series is internal at M1, and Contango/M1 market acceptance admits
   Tier-A inputs only. EIA volumes and capacities stay Tier A.
7. Subpart MM band: B5's [0.20, 0.70] is B5's own; RR5 gives ~0.4 t/bbl as a flag-only sanity band (X1 L21). Kept as
   flag-only (OPEN-DATA-04).
8. RR5's summary "39 search-snippet" = 24 verified + 15 unverified (E104). Appendix I prints SNIP vs SNIP·U.
9. E114's "no site-level data" is overbroad (Par Pacific, Valero; C014). Used only as a held-out realism check
   (§51.5).
10. HC-13's 701 kb/d is from EIA Today in Energy, not EIA-814 (X1 L24). B5's HC-01 "zero PADD 3 spike" is unverified
    and must be pre-registered from data.
11. Waves: with HC-01 moved into Wave 1 (DR-X1-4), Wave 1 has 7 IDs (5 scored shocks, HC-12 with HC-22 counted as one,
    plus the control). M2′ has 18 scored events (5 + 13), matching Part X G-M2PUB-HINDCAST "≥ 14/18"; HC-01 is not one
    of the 18. Wave 3 has 8 IDs plus the live queue.
12. IW-18 families: crack quantiles (F7) are internal (FE-09/DR-08) and TCEQ counts (F8) are internal
    (OPEN-DATA-02). I added CER weekly runs (F3) so that 6 public families still exist at M0. Named-site EIA-814
    questions (F4s) are internal under the publication guard (FE-24; OPEN-DATA-05).
13. Heading §52 keeps the spine's exact title ("D2 cards") per §10. The body uses "crude-valuation card (CVC; alias
    'D2')" and KILL-CVC (alias KILL-D2) per FE-06. Lead may retitle in the spine.
14. Time type: SimTimeNs (ADR-024) in place of R1's Tick in QuadTemporalStamp.
15. Refusal codes follow Part IX:
    - B5 FREF-REF-108→510, -502→506, -505→505, -305/306→508/509, -506→511; 202 kept.
    - Catalogue-changed = 915 (FE-06). Hindcast without cutoff = 713. A late rule edition = 510 subcase
      `rule_edition` (811 is an alias and is never written as a fresh code).
    - INV-DATA-05 (phase lock, 507) is retired per FE-04/DR-23; INV-DATA-03 is amended per FE-09.
    - B5 GATE-* are written G-* (R1 §3.4), e.g. G-M1-REVEALED-SLATE for meta's GATE-M1-REVEALED-SLATE.
16. ADR-027: "Docket" is written "Gazette" throughout this part (including consumer code GZ in Appendix I). The lead's
    global replace is therefore a no-op here, and it must SKIP three lines of this file: the Appendix I rows SRC:FED-25
    ("Docket EP 724", STB) and SRC:ST-08 ("Docket 23-SB-02", CEC), which are regulatory docket names copied from the
    CSV, and the GZ legend line ("codename Docket before ADR-027"). "eLibrary dockets" (FERC) is lowercase and safe.
17. FE-17: OPEN-OWN-17 is fail-closed, so the CVC's L0 LP runs on fmine-lp/fsci-opt. Clarabel is named only as
    "after OPEN-OWN-17 admits it" (§52.2).
18. Rights type name (lead ruling): `RightsLabel` (D7's name and fields `tenants, walls, licences`) is used throughout.
    D10 adds one field, `sources`, for notices, takedown scope and G-DATA-RIGHTS-01's absence tests. D11 (Part VIII)
    still writes `RightsLabel` and needs the same rename at integration.
19. FE-33's transport control uses Jones Act data (SRC:FED-28), whose status is unknown in RR5 [U].
20. M1 archetype set: B5's PADD 5 cracker is subject to DR-03 (IMP-1 not computed); §51 supplies inputs only.

Departures from the spine
- Appendix I is in this file, as assigned. assemble.py concatenates numerically, so Appendix I lands between Part VII
  and Part VIII. The lead or D15 must move it under "# APPENDICES" (assemble.py does not reorder).
- §48's heading is the full spine §4 title (very long). It is used verbatim per §10.

New IDs minted (R1 grammar; area DATA unless noted)
- INV-DATA-06 (no fetch without a catalogue row), -07 (monotone RightsLabel), -08 (publishable rights only; Tier A for
  EIA-derived market factors and Contango/M1 acceptance),
  -09 (publication guard), -10 (crosswalk abstention), -11 (archetype not shown as fact), -12 (forecast immutability
  and pre-release timestamp).
- G-DATA-RIGHTS-01 (M0 rights and count/absence tests); G-DATA-GUARD-01 (M0 guard corpus). Neither collides with
  Part X G-DATA-01..03 (pilot data). D13 should add registry rows for them.
- OPEN-DATA-01 (per-row review of the D10-v2 classification: GEM's conflicting footer, PUDL outputs, the IEA
  per-dataset split, ODbL produced works such as rendered maps). Attribution-only Tier B publication is no longer
  open: the lead ruled it publishable.
  -02 (unknown or unverified terms: state and district rows, unverified Crown copyright, the Canadian capacities that
  rest on them; known-copyright CFA/CAPP rows stay C unless permission is obtained),
  -03 (named durable archive store), -04 (MM band), -05 (publication-guard parameters; named-site questions).
- GRD-PUB-01..06 (publication-guard rules).
- WK0-01..10 (snapshot IDs = B5 corpus numbers). F1..F8 and F4s are pass-local family labels.
- Refusal 513 publication_guard_refused (Rights, exit 7): accepted by the lead; D12 to add it to the Part IX table.
- Schema names proposed: SourceCatalogRow fields (consumers, essential_for, classifier, terms_snapshot), LicenceObligation,
  RightsLabel, FetchReceipt, Vintage{availability_basis}, PublicObservation, ArchiveSnapshot, ReviewItem/ReviewReason,
  RefineryAtlasRow, DeclaredPrior, RobustnessVerdict, CrudeValuationCard, ForecastQuestion/Registration/Resolution,
  PublicationGuard. No new crates.
- Proposed file: registries/archive_snapshots.toml (WK0 manifests).

Round 2 (R2-G V-VII; disposition in planning/reviews/R2_G_V_VII_DISPOSITION.md)
- New IDs: G-DATA-CADENCE-01 (M0; holiday-aware cadence watchdog, §49.4 step 7, IngestSchedule); G-DATA-RIGHTS-01 (h)
  (PP consumer-tag consistency); ObservedEventCluster (forl-public, M0) and the corroboration arm of G-DATA-GUARD-01;
  F7r (internal forecast family on SRC:EIA-17); registries/calendars.toml (proposed).
- §48.3 gains the SRC:EIA-17 row (already an Appendix I row; no count changes: 242 rows stand).
- §49.2 lists four proposed catalogue additions (OFAC lists, Canadian sanctions list, eCFR point-in-time, GREET),
  all [U], none fetchable until a live-verified CSV row exists; no SRC id is assigned here.
- §49.7 ICR .accdb: offline dual-extractor WK0 step, [U] on extractor completeness. §49.8 3b: pinned default
  partitions; the fixtures-only waiver is withdrawn (fail-closed).
- §52.2: headroom filter and normalised primary estimand for G-M1-REVEALED-SLATE. §52.5: GRD-PUB-03 linear
  (row-space and LP interval) audit; G-DATA-GUARD-01 adds >= 3 multi-way differencing sets.
- Appendix I hand edits pending the generator follow-up: SRC:EIA-02 {at} (bulk needs no key); SRC:FED-03, -04
  {at} (fetched via PUDL); PP off ST-01, -02, -17, -21, -25 and on EIA-04, EPA-01, -11, -24, CA-23, -24, -25, -40,
  -41, GEO-09. A regeneration before gen_appendix_i.py carries these reverts them, and G-DATA-RIGHTS-01 (a)/(h)
  would then fail, which is the intended alarm.
- Lead question LQ-R2G-3: does FE-09/DR-08's internal rule cover EIA's own-survey retail prices (EIA-17)?
  Ruled (R2 lead): F7r stays Internal under FE-09; the own-survey distinction is an OPEN-OWN-04 / DR-08 sub-question.

Cross-references assumed
- Part II: EvidenceLane, QuadTemporalStamp, EvidenceClass rules.
- Part III: assay pipeline, Wiehe compatibility, L1 unit cards.
- Part IV: IMP-1, MX rungs, Contango factors, Netback tariffs, OFAC screen (813).
- Part V: disguised hindcasts, contamination probe, BL casts, G-GYM-05/08, leaderboard.
- Part VI: seats, DC-NOM-AFFIDAVIT, NoAuthorityFlags.
- Part IX: refusal numbers (513 accepted).
- Part X: gate registry rows for G-DATA-RIGHTS-01 and G-DATA-GUARD-01.
- Part XI: a day-one WK0 bead for EP 724 and CSB.
- Appendix C: conflicts 4 and 6 (3 and 18 are resolved by lead ruling).

The GHGRP 1007518 ↔ Wood River link is [U] (only FRS 110041962873 is a FACT in RR5 §8.1).

Generator: preserved in-tree at planning/plan_parts/gen_appendixI/gen_appendix_i.py (with fragments p1..p7). It
encodes the D10-v1 rights and consumer maps. Before reuse, the CSV must carry the D10-v2 tiers (§49.8 G-DATA-RIGHTS-01
(a)); copy it into xtask at M0.

EDR round (integrator EDR-E; disposition in planning/reviews/EDR_E_DISPOSITION.md)
- FE-37 canonical text: UseGrant/UseAction in §49.3 (paragraph block after the OPEN-OWN-04 ruling);
  ObservedPayload/ReconstructedLatest, AvailabilityInterval, SelectionMode and FX-EDR-17 in §49.6;
  StockFlowObservationModel and FX-EDR-05 in §51.4 step 4; CapabilityVector, PresenceEvidence and LifecycleState in
  §51.3-§51.4.
- New invariant ids INV-DATA-13, -14 (§49.9); G-DATA-RIGHTS-01 gains item (i); G-M0-INTEGRITY, G-M1-REVEALED-SLATE,
  G-M1-HINDCAST-W1, G-M2PUB-HINDCAST and G-DATA-GUARD-01 amended in place. No new gate id.
- FE-37 consequence flagged to the lead: the 72 tu rows (incl. P0 SRC:ST-01, -02, -11, -25 and the Tier-A Layer A
  assay row SRC:ASY-12) are now quarantine capture only until a UseGrant is recorded, so OPEN-DATA-02 and the
  ASY-12 terms check are on the M0 path for any analysis of those rows.
- Recomputed (python3): hindcast-gate OCs (4/5, 14/18); FX-EDR-05 balance.
```

## 11_partVIII.md

```text
DRAFTER NOTES (D11, Part VIII)

FS revision read: 819d36bd96a13087f08802f16c4de0148db36554 (HEAD, 2026-11-27 22:27:56 -0500). R1 pin f2cc89fb85 and
RR1 rev fa79f7eb05 are ancestors; in f2cc89fb85..HEAD only 17e9a9d6f8 touches a Flange leaf (fs-thermochem).

Contradictions and corrections
- R1 §4.11 "pack IDs are globally unique": FS checks duplicates only within one store or ingest bundle
  (fs-matdb-store CONTRACT :20-72; lib.rs:513, :1033). Per FE-07, global uniqueness is FORL policy (PK-6).
- Chemistry plan Part V treats pack IDs as identifier-restricted; at 819d36bd96 pack_id is require_text
  (xtask/src/matdb_pack.rs:1212-1219). FORL restricts itself to SpeciesId ∩ identifier (R-ST-1).
- xtask compiles only `redistribution permitted` (:1221-1235). With FE-23 and the OPEN-OWN-04 default (derived
  parameters internal), no fitted pseudo-component pack ships under defaults, even from Tier A. Meta M3 "refining-v1
  packs once U08 is ruled" also needs OPEN-OWN-04 (FE-17). Lead: amend the M3 row wording in §70-§72.
- B3 PseudoBinding.generated_id: SpeciesId dropped: PengRobinsonComponentV1 takes no species ID
  (peng_robinson.rs:40-45).
- R1 §4.2 lists C4= (lumped), C5=, C8 aromatics, coke and FAME/RD among defined species. Here they are
  IsomerClass::Lump, never SpeciesTokens. Lead/D3: should lumps be ComponentRef::Pseudo with a lump CutId?
- R-ST-4 is stricter than FE-07 (C4+): it also covers C3H6, C6H6, C7H8 and C2H6O.
- Spine §5 puts thermo-bridge under Pipestill; R1 under Flange. §55 specifies the bridge; Part III owns its use.
- IW-01 "alloy packs land with their consumer" vs B5/meta alloy packs at M3: compile at M3 (GATE-M3-MATDB),
  promote at M4 with forl-integrity (PK-9).
- B5 M2 "emit frefine- base-oil pack" retired: base oils are internal at M2′; packs only after OPEN-OWN-02/04.
- RR1 uses the old `fori-` prefix throughout; read as forl-. FS doc COMPREHENSIVE_PLAN_FOR_FRANKENSIM.md:387 is
  stale (UA-FORL-26). B3 ComponentRef names (SpeciesId, ReferenceStateId, CharacterizationId, GradeId,
  SpecificationId) are rendered with R1 names (SpeciesToken, StdStateId, CharMethodId, GradeToken, SpecId).
- Length: 651 lines against a 550 target; §53 is the checked inventory the owner asked for (E003).

New IDs (minted here; lead to ratify)
- INV-FLG-01..12 (01/02 restate INV-OWN-01/08 locally). KILL-FLG-01 (toolchain), KILL-FLG-02 (dry PR).
- OPEN-FLG-01 isomer spelling/timing; -02 RestrictedClaimSet in-process; -03 PR78 ω-remap; -04 FS IAPWS = IF97?;
  -05 store-parity layout.
- G-SUB-PACK cases PK-1..9; G-SUB-THERMO cases T-1..8; worker slices W-1..4; rules R-ST-1..6, E-1..5.
- Refusals (proposals for D12/D13 and §61): 915 forl_catalogue_changed (6); 916 species_crosswalk_unresolved (5);
  917 pseudo_bound_as_species (5); 918 fs_store_parity_divergence (8); 921-925 from B3's thermo strings; 926
  thermo_region_uncertified_on_qualified_path (3); FLASH_WORK_CAP → 903. If 92x is wrong for simulation-law
  refusals, re-home 921-925 into 1xx (113-117).
- Pack families refractory, property-method, damage-mechanism (beyond R1's four).
- Types: CatalogueEntry, EntryStatus, EmitRequest, EmittedPack, Destination, PlacedPack, RestrictedClaimSet,
  DamageMechanismCard, PropertyMethodCard, PcParams, PrComponentParams, ThermoScope, ThermoReplayMode, WorkerBinding,
  SpeciesCrosswalkRow, SpeciesOrigin, IsomerClass, FsSpeciesIdText.
- UA-FORL-20..27 (RR1 UA-OR-1/3/5/6/7/8 had no R1 number; 25-27 new). App. G should carry them.

Doubts
- The ω-remap is exact for the EOS algebra; whether FS treats it as an adapter or as semantic lifting (DR-X2-3) is
  OPEN-FLG-03 (default: uncertified only). The 0.49 < ω ≤ 1.5 box and 10⁻¹² tolerance are my DESIGN choices.
- RestrictedClaimSet relies on fs-matdb admitting any non-empty licence (lib.rs:751-762): my reading of code, not an
  FS statement (OPEN-FLG-02).
- Whether xtask output bytes depend on the checkout path is unknown; PK-2 tests it (UA-FORL-25 only if it fails).

Cross-references
- §14/§15 (basis, assays, characterisation, CVC); §18 (unit cards, lumps); §21 (integrity/RBI, alloy consumer); §59
  (crate table: forl-matdb, forl-thermo-bridge, forl-fsim-worker; FE-02 `assay` feature, no M0 edge to
  forl-assay); §61 (refusal registry 915-926); §62 (toolchain FE-08, FE-30); §66 (gates); §69 (OPEN-OWN-02/04,
  OPEN-FLG-*); App. G (UA register).
```

## 12_partIX.md

```text
DRAFTER NOTES (D12, Part IX)

Contradictions and how they were settled
1. FE-17 vs meta/R1/B3 on Clarabel: meta OPEN-OWN-17 default admitted Clarabel at M0 Commit 1; B3 built LP and the
   reconciliation/MPC QP on it. FE-17 wins: no production link until ruled; fsci-opt and fmine-lp carry LP. Consequence
   (OPEN-NUM-01): no admitted suite QP (C021 PART), so inequality-active reconciliation waits; RCN0 parity and recon
   QP are exposed to the owner ruling. fmine-lp is "conformance only" in INT-cc3-13 but a fallback in FE-17: kept as
   a by-rev feature `pdlp` in forl-opt plus the conformance trial.
2. G-RESOLVE/FS: FS HEAD moved to 819d36bd96; candidate pin f2cc89fb85 kept; the admitted rev is bound at
   G-SUB-RESOLVE (FE-08). FE-30 count (57 FS crates on fs-qty) taken from the spine, not re-counted.
3. fs-thermochem is one-host (kitchen_claims.rs:79). With FE-08's weakest-link rule, G-SP-08's "identical C1
   trajectories on one ISA ... two machines" cannot hold for thermo-bearing worlds; §61.5 makes paired thermo
   seasons one-host. D6/D8/D13 should word G-SP-08 and leaderboard replay accordingly.
4. R1 §3.5 puts lookahead at 510 (5xx, exit 3), departing mining (1xx). Not renumbered (spine §10); kept as a listed
   exception.
5. G-WAR-01 at M0 lists INV-WAR-3 (gym types), but forl-gym-contract is M1: G-WAR-01 is staged, INV-WAR-3 arm at M1
   (FE-03 "no gate before its slice").
6. R1 §1.2 "forl-vv deps: all (dev)" replaced by phase feature sets vv-m0..vv-m6 (FE-02 finite dev edges).
7. K-tier order in §60.2 is mine (R1 gives none); it follows R1's edges (ledger→tankage puts ledger at K3).

Lead rulings applied
- fmine-recon lift pin moves to a99a6eccb5 (FD-15; supersedes R1 ADR-011 and ADJ 7ccdef62). Verified by git ls-tree:
  bias.rs, identifiability.rs, certificate.rs present at a99a6ecc, absent at 7ccdef62.
- D11's UA-FORL-20..27 bound to FD-03/05/06 (§59.3, §59.5). D5's `hse` module in forl-events noted in §60.3.
- G-SUB-OPT at M1 on fsci-opt/fmine-lp; re-run at Clarabel admission and at M3 dual-simplex (§61.6).

Settlements requested by FE-06
- 811 vs 510/708: 811 becomes an alias of 510 (subcase `rule_edition`), like 708 (subcase `gym_read`); one law,
  one code, one exit (3), typed subcases carry the different fix. Never reissued.
- 604→715: 715 canonical (study law, exit 3); 604 alias, never reissued. An unpaired comparison is a study-law
  refusal, not a verification failure (exit 8 would conflate it with tamper).
- 507 retired (FE-04). 503 left unassigned (mining: sibling_unavailable).
- FE-06 identifiability code: 205 (2xx evidence, D6's proposal), not 104 and not a 1xx law.
- `FORL_CATALOGUE_CHANGED`: 915 (D11), distinct from 502 stale_anchor, 505 digest and 506 missing.

New IDs minted (all proposals for the lead)
- Refusals: 919 job_budget_undeclared; 931–934 OPT; 935 opt_backend_not_admitted and 411 stop_work_active (rows added in
  the R1 sweep, lead rulings); 941–944 DAE/event order; 951–957 FA bridge; keys named for
  D2's 207 (uu_term_inadmissible). Other parts' proposals are folded in with the mapping table in §60.9:
  D2 113/207/208 kept; D5 113→116, 114→209 (exit 7→3), 409/410 kept; D6 113→210, 114/115 kept, 116→211,
  201/205 kept; D7 813 kept, 811→alias of 510; D11 915–918 and 921–926 kept. My draft's 113→205 and 513→915.
  The lead patches 05_partIII_c.md (113→116, 114→209) and 06_partIII_d.md (113→210, 116→211).
- INV-QTY-01..08, INV-TIME-01..06, INV-RT-01..05, INV-STORE-01..04, INV-SEC-01..02.
- G-QTY-01, G-TIME-01, G-RT-01, G-WS-01, G-NUM-01, G-STORE-01, G-SEC-01, G-SEC-02.
- KILL-RT-01, KILL-STORE-01. OPEN-QTY-01..03, OPEN-TIME-01, OPEN-SUITE-01, OPEN-NUM-01..03, OPEN-SEC-01..02.
- FD-18..FD-21. Fallback F-TOOL (named like F-SPD). GB-NUM-1. Worked examples W-QTY-1..5, W-TIME-1.
- Lints L-1..L-10 (FORL's own numbering, mining-style). FixKind and RefusalRow schema fields.
- Features: warrant `invariants`/`full`, signer `custody-proof`/`ceremony`, mcp `minimal`/`full`, emissions
  `co2-so2`, matdb `assay`, warrantd `etrm-file`/`nomination-file`/`lims-req`/`cmms-req`, world `emissions`
  (plain M1 edge) and `workforce` (M4), opt `clarabel`/`pdlp`, vv `vv-m0..m6`.
- Budgets: forl-emissions 6–10 kLOC and forl-workforce 5–8 kLOC are my proposals (ADR-023 gives none).

Departures and assumptions for other drafters
- forl-emissions deps (stream, qty, claim, basis, unitops) and no rulebook→emissions edge; world joins them (D4 §19,
  D7 §30). forl-workforce deps (types, qty, claim, clock, registry, runtime); world feature at M4 (D5 §23).
- M0-FORECAST registrations live in forl-claim + forl-store via forl-cli; forl-calib scores from M1 (D2 §10, D14).
- PriorityClass ordering is OPEN-TIME-01 (D6 §25 owns the trace test); 944 is the fail-closed refusal.
- §61.4 step 2 (bound correction with finite column bounds) is a standard rigorous-LP-bound construction; its
  literature attribution is [U] and omitted.
- Derived numbers: W-QTY-1..4 and the H-overflow figure (7.19 yr at 12.8 wt% H, 870 kg/m³; FE-31 gives ~7.24).
- Unverified: API MPMS clause numbers, RIN equivalence values, GHGRP HHV rule, WebAuthn-class ceremony, the zeroize
  crate, BLAKE3 vector provenance. (The entropy source is verified: §58.2.)

Verified sibling code (read-only, this session)
- asupersync v0.7.0 = d6364ac476 (budget.rs:177; cap.rs:85; cx.rs:1573/2686/2949/3287/3856; scoped_cpu.rs:173/339;
  builder.rs:5242/5266; cancel.rs:264-287; io_gate.rs; lab/runtime.rs; lab/config.rs; Cargo.toml:336 sqlite feature).
- frankensim f2cc89fb85 (fs-qty lib.rs:20, :245; chemistry.rs:90/473/605/830/885; kitchen_claims.rs:79;
  fs-matdb pack.rs:718; fs-matdb-store lib.rs:1198/1215; fs-math lib.rs, det.rs; fs-ivl lib.rs).
- fastmcp 83e9186372 (Cargo.toml:44; context.rs:1713-1715); frankensqlite 9433883bb3 (Cargo.toml:216; Cargo.lock;
  README 1526/1779/3112); FA 47a8b993e9 (Cargo.toml:64; units.toml; external_subledger.rs:38-40); frankenscipy
  f2545c6b0f (linprog.rs:39; lib.rs:1798; Cargo.toml deps); fnx 16d42659c9 (fnx-runtime Cargo.toml:11,19;
  network_simplex_int.rs:799); mining a99a6eccb5 (7ccdef62 exists; refusals.toml exits 501/502/505/506).

Cross-references assumed
- §14 (StreamState columns), §19 (emissions), §23 (workforce), §25 (clock), §26 (Slate, solvers), §31 (FA bridge),
  §40 (arena seals), §44–§45 (Warrant), §47 (walls), §49 (archive), §55 (thermo bridge), §64–§66 (gates), §70 (phases).
- Line count exceeds the 800 target; the crate and refusal tables account for most of the excess.
```

## 13_partX.md

```
DRAFTER NOTES (D13, 13_partX.md)

Contradictions between sources and how they were settled
- B7 claims "only the union gives 8/8"; ADJ_cc3 ablation shows RGV has no unique kill. Followed ADJ (DR-X7-5).
- B7 lists FOIL-1..6 active; spine ADR-025/FE-16 scope FOIL-1 to M4, FOIL-5/6 to a defective lane, add FOIL-7.
  Followed spine. INT-cc3-20 (FOIL-1..4 on every battery) vs DR-I-M3 conflict recorded for D15 Appendix C.
- B7 RGX-02 as mandatory blocking search vs DR-X7-15 downgrade vs meta "RGX-02(a) before every publication":
  followed FE-11 (fixed foils and reproduced above-MDE findings block; extra catches measured; DR-07 OPEN).
- B7 KILL-VV-CEREMONY 25% trigger cannot fire under a 15% cap (DR-X7-16); used FE-11 wording.
- B5 GATE-PHASE-LOCK / REF-507 retired (FE-04, DR-23); WIP budget folded into G-VV-RGR-08.
- B5 GATE-M1-ORACLES "39/39" vs B7 phasing: followed INT-cc3-16 (subset per subcase, first-consumer phasing).
- B7 thermochem "C1 same-ISA" vs one-host ceiling: followed DR-X7-8.
- R1 §3.2 lists G-DATA-01 among M0 key gates while B5 places GATE-DATA-01..03 on M2-Pilot: registered on the
  pilot branch with outreach opened at WK0 (§5.4); flagged for D14.
- B4's historical 0/29 Clopper–Pearson derivation remains an illustration in F.7. G-WAR-04 uses only the live-salt OC in §66.5.
- B5 GATE-M4-CALIB "≥ 24 resolved quarters" cannot be met by M4; split per ADR-028 into G-M4-CALIB-MECH (M4 exit)
  and G-M4-CALIB-CLAIM (open; uncalibrated fallback) in round-1 integration.
- B1 GATE-SP-03 was internally inconsistent: 64 hourly 30-day forks in <= 5 s on 8 cores needs ~473 hourly
  refinery-years/core-hour, not 300 (D6 §24.9 derivation, re-checked here: 46,080 steps / 40 core-s =
  1,152 steps/core-s x 3,600/8,760 = 473.4; 7.9 s at 300; 23.7 s at 100). Lead ruled a split:
  G-SP-03a (rate; >= 300; interim 100; F-SPD < 30) and G-SP-03b (fork latency; Day clock with event zoom).
  A bare G-SP-03 / GATE-SP-03 in any Part means both. The Day-step cost ~ hourly-step cost is [U] until the
  M0 spike measures it. D6 §24.9/§25.9 and D5 §20 still cite "G-SP-03" and resolve under that rule.
- Lead ruling on D11 applied: G-M3-MATDB needs OPEN-OWN-02 AND OPEN-OWN-04; internal fitted packs go through
  FORL's catalogue only (§66.6, OPEN-OWN-04 row). §70 (D14) must match.
- Lead ruling on D6 applied: OPEN-TIE-01 resolved to fmine-recon@a99a6ecc with provenance (ADR-022); D12 adds the
  FD row; D6's fail-closed default stands until it lands. OPEN-CLK-01 carried with D6's nine-class default.
- §66.9 registers 57 rows of gates and §67.2 11 kills that other Parts minted (D2, D4, D5, D6, D7, D9, D11, D12),
  summarized from the drafts as they stood at 23:12 to 23:20, while D2, D4 and D12 were still being revised; the
  defining Part stays authoritative. Re-grep at integration. Part VI adopts mining's G-HELM-1..7 as card guards
  without FORL ids; D9 to mint or alias them. One is cited with no predicate: G-DISC (§7.4). It fails closed; D2
  should define it or drop it. (G-WAR-07 is defined in §47.6 as G-MKT-07's liveness arm; round-1 integration.)
- Overlaps for the consistency pass: G-INTEG-04 = the M4 arm of G-VV-RGX-01; G-PS-06 is a slice of G-VV-RG2-05;
  G-SEC-01 overlaps G-VV-RG5-03 and G-VV-RG0-07 (token single use); G-TIME-01's same-tick tests overlap
  G-CLK-ORDER; G-PS-01 overlaps G-SP-01 and G-VV-RG0-01; G-NUM-01 overlaps G-VV-RG5-01 lints. Suggest each pair
  keep one id with the other as an alias.
- Refusal codes: per lead, D12 settles numbering. §69.7 now cites R1 §3.5 numbers with keys (key governs) and
  forwards the 507 re-key and FE-06's new codes to D12. D6's proposed 205 is not in R1 and is cited by name.

New IDs minted (area VV unless stated)
- INV-VV-06 (no gate precedes its slice), INV-VV-07 (foils and levers scoped to the battery), INV-VV-08
  (independence of expected values).
- G-VV-RG2-06 (commercial formula and exposure fixtures, M2; FE-10).
- RISK-08..RISK-31 (RISK-01..07 = PM-1..7 per R1; RISK-08/09/10 = PM-8/9/10).
- OPEN-VV-01..05 are R1's renames of OPEN-B7-1..5, not new; BET-VV-01..05 likewise.
- G-Q001 is the canonical form of GATE-Q001 under ADR-006 (FE-06 asked for a canonical row); its narrowed
  exit is an arm of the same gate, not a new id. G-SG-01 gym and surface arms likewise.
- Proposed registry file `registries/gates.toml` (not in R1's forl-registry list); D12 to place it.
- Proposed GateKind letters (P/K/R/F/I/A/D/X), separating control gates from claim gates.

- G-SP-03a and G-SP-03b (lead-ruled split of GATE-SP-03); alias G-SP-03 / GATE-SP-03 = both.

Proposals for D12 / the spine owner
- Refusals (R1 already has 604 -> 715 and 811 as a case of 510; restated, not new): 507 reserve-or-re-key as
  `wip_budget_exceeded` (exit 6); FE-06's reconciliation-identifiability and catalogue-changed codes unnumbered.

Cross-references assumed
- §11 (refusal registry and unknowns), §26 (PlanCertificate, checker), §27 (recon), §34–§40 (gym; G-GYM
  predicates must match D8), §41–§46 (Sightglass, Warrant, promotion steps, OPEN-OWN-01 detail in §46),
  §48–§52 (hindcasts HC-01..28, publication guard), §55 (thermo-bridge), §58 (LabRuntime), §61 (determinism),
  §62 (receipts), §70 (phases), Appendix C (DR register), Appendix F (power and bound derivations).
```

## 14_partXI.md

```text
DRAFTER NOTES — D14, plan_parts/14_partXI.md (Part XI §70–§72)

Generation. The bead tables, the WP prerequisite column, counts, graph facts, the §70.17 exit inventories and the
§72.2 trigger table are generated from a bead list by a script that refuses unknown dependencies, duplicate keys or
ids, forward references, backward-phase edges, unknown bead references and an acceptance that requires a non-ancestor.
BD ids are pinned in the source and never renumbered. Result: 377 beads, 1265 edges, 52 WPs, 18 roots, longest chain 54.

Conflicts and how they were resolved.
1. B5 §7.1 hard phase lock (REF-507) vs FE-04/DR-23: lock retired; WIP budget (§70.2) implemented as an amendment of
   B7's G-VV-RGR-08 rather than a new guard id. BET-18 per FE-29: kill = > 14-day deadlock; > 25% = warning.
2. Meta §6 OPEN-OWN-17 default "admit Clarabel at M0 Commit 1" vs FE-17: FE-17 wins. Spike in scratch; production
   manifests cannot link Clarabel until ruled (BD-025, BD-128). KILL-M3-SOLVER's "Clarabel permanent" (B5, meta
   §4) becomes "keep the admitted M1 backend".
3. Meta §6 "items 2, 3, 15, 17, 18 block durable output" vs FE-17 (02, 04, 15, 17, 18, 19; not 03): FE-17 used.
4. B5/meta GATE-ROBOT-01, B2 GATE-GYM-09 and B4 GATE-SG-01: one gate with two arms (FE-03), canonical id G-SG-01
   with aliases G-ROBOT-01 and G-GYM-09, matching §66. Surface-arm pass mark ≥ 36/40 is B4's. Other ids aligned to
   §66: G-SUB-OPT (alias G-OPT), G-M3-FA, G-M3-MATDB, KILL-GYM-RLREF (alias KILL-RLREF).
5. B5 GATE-M0-INTEGRITY codes (tamper→REF-505, missing→REF-502, Tier-C→REF-305) mapped to FORL §60.9 codes: 505,
   506, 508, plus 915 for a wrong catalogue (FE-06; round 1 corrected an earlier 513).
6. B5 GATE-M1-ORACLES "39/39 at M1" withdrawn by DR-23; the M1 gate is the phased subset G-VV-RG2-01.
7. Forecast ledger: FE-03 puts calibration scoring at M1. Followed D12 (§60.3): M0-FORECAST registrations live in
   forl-claim + forl-store; forl-calib is created at M1. Crate counts follow §60.4 (6/16/33/5/4/3/4/0 = 71).
8. B5 M2′ "in-house dual simplex prototype vs HiGHS" dropped: dual simplex only on a measured miss (DR-05), HiGHS
   only as an offline oracle (C solvers banned, §60.5 L-5).
9. B5 M2′ "full PADD 1–5 + CA fleet archetypes" narrowed by the DR-10 default: fleet crosswalk is a data product,
   M2′ qualifies a few deep archetypes plus specialty; DR-10 cost measured at M1 exit.
10. GATE-SP-03 fork predicate (now G-SP-03b): follows the lead's ruling on D6 (forks on the Day clock by default; rate and fork
    predicates reported separately).
11. fmine-recon pin: follows the lead's ruling on D6 (a99a6ecc with provenance; D12 adds the FD row). D12's §60.5 L-7
    text still shows 7ccdef62 at the time of drafting (since corrected: L-7 pins fmine-recon@a99a6eccb5, FD-15).
12. G-M4-CALIB (B5) needs ≥ 24 resolved quarters; impossible prospectively by M4 under ADR-018 (derived, §70.14).
    OPEN-DEL-04 was minted fail-closed and is now closed by ADR-028 (mechanics arm at M4 exit; claim arm open).
13. M2 G-WAR-05 in B4 says "forl-warrantd created"; here warrantd is created dormant at M2 regardless of the pilot
    (R1 §1.3, §60.4) and G-WAR-05 depends on it.
14. Lead rulings applied: OPEN-OWN-17 cost in §69.4 (no QP: equality-constrained WLS only; RCN0 inequality
    arm waits; fsci-opt latency risk); eight disclosed-L0 families including polymerization; BET-14b under
    OPEN-OWN-01 option (c); recon refusal 205 per §60.9.

New IDs minted (all in §70–§72).
- WP-WK0-01..03, WP-M0-01..11, WP-M1-01..14, WP-M2-01..05, WP-M3-01..04, WP-M4-01..05, WP-M5-01..03, WP-M6-01..02.
- BD-001..BD-377.
- INT-FS-001 is withdrawn (round 1, R1-cod_1-01): the FS leaf closure is BD-028's receipt, not a gate id.
- OPEN-DEL-01..04 (§70.16); OPEN-DEL-04 closed by ADR-028.
- Logging profile names (§72.3) and labels `exempt:*`, `conditional:*` are conventions, not ids.
No new refusal codes, gates, kills or bets. ADR numbers for the registry-lock drafts are left to the lead.

Round-1 integration (R1-cod_1, 2026-11-28). Nine beads added (BD-280 WK0 exit, BD-281 core-closure selection, BD-282
C0 freeze after OPEN-OWN-18, BD-283 M1 fork engine, BD-284 G-MKT-05, BD-285 G-SUB-THERMO M2 arm, BD-286 production
signer ceremony after OPEN-OWN-19, BD-287 G-M4-CALIB claim arm, BD-288 M6 exit). BD-242 no longer depends on the M2′
beads or the pilot; it observes them (lead ruling on R1-cod_1-04). Refusal codes aligned to §60.9 (919, 915, 922–924,
931–934, 941–944, 208, 209, 211). Disposition: planning/reviews/R1_cod_1_DISPOSITION.md.

Round-1 cross-part sweep (2026-11-28). FU-20 (lead ruling): the ten capture beads BD-003..BD-012 no longer depend on
BD-002; capture writes content-addressed files and a checksum manifest to the archive directory, and the new BD-289
copies them into the named durable stores (depends on the captures and BD-002); BD-013 now depends on BD-289. BD-002
retitled to the OPEN-DATA-03 ruling or its default. Also: SEV-0 → INC0 (R1-cc_1-21); INV-WAR-3 arm at M1 and
unpadded INV-WAR ids (§66.3); G-M4-CALIB-MECH/-CLAIM ids (§66.6); BD-160 acceptance per §10.4. Disposition:
planning/reviews/R1_SWEEP.md.

Assumed cross-references: §12 (imported claims), §15 (assays), §17 (specialty oracles list), §19 (emissions), §20
(tankage, custody bases), §26 (G-SUB-OPT, Lee et al. citation), §35 (seats), §55 (thermo bridge), §57–§63 (Part IX,
read as drafted by D12), §59.2 (F-TOOL slices), §60.3–§60.5, §60.8–§60.9 (crate table, closure, lints, LOC, refusal
registry), §65 (claims registry), §66 (gate register), §67 (kill register), §69 (owner packet). Gate-record beads bind the canonical §66 or delegated §64.5 predicate; local acceptance adds fixture and receipt detail.

[U] items: FS leaf closure on nightly-2026-08-31 until run; RP 755 clause; Lee et al. citation
detail; specialty oracle list; G-FA 3,000-entry budget; the generic_const_exprs upstream source.
```

## 15_appendices.md

```
DRAFTER NOTES (D15, 15_appendices.md)

Contradictions between sources and how this file handles them
1. Clock name: R1 ADR-003 `Tick(i64)` vs spine ADR-024 `SimTimeNs(i64)`. Followed ADR-024; `Tick` is a retired alias.
2. StreamState: R1 §4.2 v0 keeps `mass_mg` as C0-conserved. Followed ADR-026/FE-01 (no mass column; mass derived).
3. C0 width: LC-1 says 7 vs 8; FE-31 says 8 with "other/ash". Reported both (F.2); with other/ash the width no longer
   separates the designs, and closure decides DR-01.
4. Foils: R1 FOIL-1..6 vs ADR-025 FOIL-1..7. Followed ADR-025. INT-cc3-20 vs DR-I-M3 recorded in C.3 per FE-16.
5. IW §5 quotes GB-B1-2 at ~$139k/d; DR-X4-19 corrects it to $52.5k/d. Used the corrected figure (D.4, J.7).
6. IW-27 gamma as WACC (IW, by_agy) vs FE-32 discount factor. Followed FE-32 (F.3).
7. R1 §3.2 G-PHASE-LOCK-Mk / FORL-REF-507: hard lock retired by FE-04. The glossary says so; the fate of refusal row
   507 is for D12/D13.
8. R1 §3.2 G-M1-GYM-POWER at 0.90/α 0.01 vs DR-16 (dev .80/.05, flagship .90/.01 per StudyDecl). Followed DR-16.
9. E030 figures differ by snapshot: MOR_CASE/RR2 (Pushback 19/23 vs Touchstone 8/25) and B5's live check at
   1ea859e7 (WP-19 19/23, WP-08 12/25, WP-03 42/117). Both cited with their snapshots (L.1).
10. MOR report summary "build a warm-started bounded dual simplex in any case" vs meta DR-05 "only on a measured
    miss". Followed the meta (E.6). MOR "every class ships at L1" uses the P03 delegability scale; the spine's A2 is
    the same posture on the A scale (E.6, A.3).
11. "R1 commercial classes" (meta, FE-17) means reversibility class R1 → written REV1 here per ADR-008 to avoid a
    clash with the R1 crate-map document. D9/D13 should use the same spelling.
12. MOR summary gives reliability power as "25–51" and P02 as "25–50"; used C072's audited 25–51.

Derivations done in this file (inputs shown inline)
- OC curves for n=300/c=21 and n=200/c=14 (exact binomial) in F.7.
- Cumulative-C i64 overflow ≈ 13.0 years at 200 kb/d (F.2); cumulative-H 7.24 years reproduces FE-31.
- Flagship/dev sample-size ratio 1.896 (F.6); J.1 conversions; J.4 sums; J.7 giveaway /yr; J.8 compute and token
  arithmetic at 100 and 30 refinery-years per core-hour and 2M tokens per refinery-year (TOY).
- F.3 random-horizon identity E[sum_{k<=H} cash_k] = sum gamma^(k-1) cash_k under P(H>=k)=gamma^(k-1).
- F.7 e-process (likelihood-ratio test martingale with predictable recalibration; Ville) is DESIGN on DR-X5-4's
  "e-process at 1/α"; the exact betting form is for §45/§10 to confirm.

New IDs minted: none. Proposed, not minted:
- A distinct refusal code for reconciliation identifiability (FE-06) — number to be assigned in §60/§65 (F.8).
- FD rows for fs-blake3, fs-ivl, fs-math (listed unnumbered in G.2) — D12 to number in §59.

Cross-references assumed
- Section numbers per spine §4 (e.g. §14 StreamState, §37 scoring, §45 promotion, §65 claims registry, §69 owner
  packet). Appendix I is D10's and sits between H and J.
- §0.1 defines labels; DERIVATION is used here as in the IW and B passes for arithmetic shown in place.
- §12 carries D001's acceptance test; §10/§52 carry the forecast ledger; §36 carries foil scoping per FE-16.

Items for the lead
- B4 and B6 still lack a non-Claude locator audit (C.4); Appendix B's B4/B6 rows inherit that doubt.
- B7 probe numbers in F.6/F.7 remain DERIVATION [U] until receipts land (DR-X7-7).
- C064, C071 and the J tables are [U]-heavy Fermi inputs; nothing in Appendix J may be quoted as a result (ADR-021).
- Length is ~1,240 lines against the ~900 target; A (glossary) and F (math) carry most of the excess. Trim at
  assembly if the budget binds; no appendix depends on another for its numbers.
```
