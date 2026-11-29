# R1 G4 disposition — Parts IX, X and the appendices (files 12, 13, 15)

Integrator: Claude (round 1, group G4). Inputs: `R1_cc_2.md` (all 31), `R1_agy_1.md` (the 12/13/15 portions),
`R1_cc_1.md` -02/-03/-04/-22 and `R1_cc_3.md` -01/-02/-03/-15/-17/-23/-27, plus the lead's post-review edits and the
G4 rulings (ADR-028; FE-17 fail-closed; G-SP-08 one-host; G-SP-03a/b; G-SG-01 canonical; spine §3 ceilings; RR1..RR6).
Edited only `12_partIX.md`, `13_partX.md`, `15_appendices.md`. Backups: `plan_parts/.bak_pre_dref/*.pre_R1`.
Every number below that a proposal disputed was recomputed before the change (binomial OC curves, 26/32, H overflow,
CRN ratio, J.1/J.3/J.4/J.6, the §60.3 LOC sum by script over all 67 rows).

## Dispositions

### R1_cc_2 (31)

| Id | Sev | Verdict | Reason | Sections touched |
|---|---|---|---|---|
| cc_2-01 | crit | applied | RG0-06 to M1, RG0-07 split into M0/M1 arms, G-WAR-01 INV-WAR-3 arm at M1, G-WAR-02 "interactive presence step"; INV-VV-06 now holds | §64.5, §64.12, §66.3 |
| cc_2-02 | high | applied | FE-17: admitted cold backend everywhere; KILL-M3-SOLVER keeps the M1 backend (lead wording); spike (b) times every candidate backend | §64.2, §64.5, §66.3, §66.6, §67.2, §67.4, §68.2, §69.5, C.1, L.3 |
| cc_2-03 | high | applied | OPEN-OWN-17 Blocks scoped (Clarabel, durable FD-21 signing, seed-root minting, Clarabel re-run); does not block G-SUB-OPT at M1, G-WAR-02, G-SEC-01; cost of fail-closed named in §69.4 | §69.2, §69.4, FD-21 (§59.3) |
| cc_2-04 | high | partially applied | Receipt single home §62.6 (merged fields incl. `schema`, `EligibilityScope`, `profile`, `scope`); §64.8 struct → pointer; verifier root single home §63.4. The §64.8 C0–C4 table is kept (its Gate column has no §61.5 counterpart) with "§61.5 governs" | §62.6, §63.4, §64.8 |
| cc_2-05 | high | applied | 507 retired, 205/915/919/607 cited from §60.9; RG5-03 accepts only 607 | §64.5, §66.4, §69.6, §69.7, F.8 |
| cc_2-06 | high | applied | G.2 is an index of §59.3: a99a6eccb5 pin, FD-18..20 numbered, FD-21 added; FD-08/-09 mode corrected to "blocked" | G.2, F.8 |
| cc_2-07 | high | applied | Lane/observation enums un-swapped to §7.5/§49.5 | A.2 |
| cc_2-08 | med | applied | UA-FORL-20..27 added from §56.1, marked as index | G.1 |
| cc_2-09 | med | applied | 6/8 (PD-01..06) from the §64.6 matrix; 5/8 is drop-B | §64.1 |
| cc_2-10 | med | partially applied | G-M3-SIMPLEX → -P (P) + F; G-SUB-FA → P, -RECON (R), -PERF (F). G-WF split as G-WF-01 P and G-WF-02..03 K (coverage gaps are seeded known-answer tests, not parity) | §66.2, §66.6, §66.7, §66.9 |
| cc_2-11 | med | partially applied | G-GYM-06, G-SR-TWIN made aliases; G-INTEG-04, G-PS-06 alias rows; G-TIME-01 and G-SEC-01 trimmed to their unique clauses. G-NUM-01 left (overlap with RG5-01 unverified, [U] in the review) | §66.4, §66.7, §66.9 |
| cc_2-12 | med | applied | G-SUB-OPT at M1 on `fsci-opt`/`fmine-lp`; QDLDL only if Clarabel admitted; latency moved to spike (b) | §66.2 |
| cc_2-13 | med | applied | Thermo-bearing worlds one host, thermo-free cross-ISA (lead ruling; = Part I) | §61.6, §66.4 |
| cc_2-14 | med | applied | OPEN-TIME-01 is an alias of OPEN-CLK-01; nine-class order fills `priority.toml`, undeclared pair → 944 | §57.1, §57.8, §69.6 |
| cc_2-15 | med | applied (verified) | Lead's Gazette rename present in all three crate rows; no "Docket" left in 12/13/15 | §60.3 |
| cc_2-16 | med | partially applied | §66.9 pointers fixed (G-NUM-01 §61.6, G-STORE-01 §62.7, G-SEC-01/02 §63.9), §58.4 §61.7→§61.5, §58.7 §62.5→§62.3. "R1 §4.10" kept: R1 is the reconciliation document (spine §1), not RR1 | §58.4, §58.7, §66.9 |
| cc_2-17 | med | applied | Spine §3 ceilings: ≤ A2; four classes A1; DC-SIS/DC-REG no agent path | A.2, E.6 |
| cc_2-18 | med | applied | Stream key = (`DesignId`, `SeedBlockId`, axes); confirmation roots server-held | §61.5, A.2 |
| cc_2-19 | med | applied (own files) | Conduits renamed CD1–CD5; A.3 records why. 17 other-part occurrences listed below | §63.2, §63.3, §63.9, A.3 |
| cc_2-20 | med | applied | `gates`, `aliases`, gate tolerances, `forl-claims.json` in the tree; §65.4 no longer points at DRAFTER NOTES (that body string also made `dref_fix.py` treat half of Part X as notes; integrator then fixed the leftover "D6/D9/D11/D12" refs by hand) | §60.7, §65.4, §66.4, §66.6, §66.7, §69.2, §69.6, §69.7 |
| cc_2-21 | med | applied | "REV1 commercial classes" (A.3/ADR-008) | §69.2 (×2), §69.6 |
| cc_2-22 | med | applied | Trigger (≥ 2× projected) vs acceptance (≥ 5× measured) labelled | §61.1 |
| cc_2-23 | med | applied | One grammar in §60.9 (parses `G-SP-03a`, `KILL-CVC`, `G-DISC`, `G-M4-CALIB-MECH`; adds GRD-, INV- rules); §66.1 gives examples only | §60.9, §66.1 |
| cc_2-24 | low | applied | Script sum over 67 rows: 419–698 kLOC | §60.1, §60.3 |
| cc_2-25 | low | applied | 870 kg/m³, 12.8 wt% → 3.513×10¹⁵ µmol/d, 2,625 d, 7.19 yr; FE-31's 7.24 yr noted | F.2 |
| cc_2-26 | low | applied | (143.95/0.83)² = 30,079× | F.6 |
| cc_2-27 | low | applied | RR# citations; H.1 glosses "[V]/[R]/[D]" from RR6's own legend (RR6 lines 32–36) | A.1, F.8, F.10, F.11, G.1 (×3), H.1, §64.7 |
| cc_2-28 | low | applied | EBITDA $4.9–11.9/bbl ($343–833M); 308–392M RINs; share 2–47%; 350-day $21.0M. Also fixed J.6's stale sentence on the spine band (spine §3 now states both bands, C131) | J.1, J.3, J.4, J.6 |
| cc_2-29 | low | applied | Canonical `KILL-GYM-W3` (the review's "no alias declared" is wrong: §66.7 declares `KILL-W3`; canonical id used anyway) | A.2, App. B (×2) |
| cc_2-30 | low | applied | C.5 pointers §60.9/§66.1 and §61.6/§66.2; QDLDL conditional | C.5 |
| cc_2-31 | low | applied | Registry-lock condition single home §62.1, adds OPEN-R1-04 | §62.1, §69.4 |

### R1_agy_1 (12/13/15 portions)

| Id | Sev | Verdict | Reason | Sections touched |
|---|---|---|---|---|
| agy_1-05 | crit | partially applied | G-WAR-04 replaced by the FE-15 OC curve (cc_3-01 wording); RGX-01/G-GYM-02/-03 point at §36.5–§36.6. agy's "BL-LP > BL-RAND by construction" rejected: Part V §36.5 now states it is **not** one (cc_1-16) | §64.5, §66.4, §66.5 |
| agy_1-06 | crit | applied | Register row aligned with §49.8 as Part VII now states it (3a live release / 3b sealed holdout; correct refusals leave the denominator) | §66.3 |
| agy_1-07 | crit | partially applied | 12/15 portion: crate row and glossary name `SeatAgent`, single home §34.7. Trait merge itself is Parts III/V (done there) | §60.3, A.2 |
| agy_1-08 | crit | other part only | Diff targets 06 §26.6; §61.4 is cited as the correct side | — |
| agy_1-16 | high | applied (verified) | Part IX portion is the lead's Gazette rename | §60.3 |
| agy_1-17 | high | applied (12 portion) | §60.9 gains 212, 213, 852 and mapping rows (incl. §26.12 → 931–934); Parts II/III portions already applied by their integrators | §60.9 |
| agy_1-18 | high | applied | Same as cc_2-02; KILL-M3-SOLVER wording per lead ruling | §64.5, §67.2, L.3 |
| agy_1-19 | high | applied | G-SG-02 = 8 × 4 + 10 controls, ≥ 26/32 (recomputed 0.964/0.113); G-WAR-07 registered from §47.6, owner `forl-market` | §66.4, §66.9 |
| agy_1-20 | high | applied | = cc_2-07; notes that FE-23's parenthetical swaps the names (lead question 2) | A.2 |
| agy_1-22 | high | partially applied | G-M4-CALIB split per ADR-028 into -MECH (M4 exit) and -CLAIM (open, named fallback). Pooling 24 "series-instances" over ≥ 4 quarters rejected: ADR-028 says calibration is never asserted from fewer quarters. REVEALED-SLATE baselines are §52.2's (other part); register row records their data status | §66.4, §66.6, §66.7, §67.1, §69.6 |
| agy_1-25 | med | partially applied | §63.7's duplicate `Rights` struct replaced by a pointer. Home follows the lead log ("RightsLabel canonical home Part IV", §28.10) for the struct and §49.3 for `LicenceObligation`, not agy's §49.3-for-both (lead question 1). Also scoped Tier-A-only to EIA-derived factors (lead ruling on D10) in §63.7 and RISK-25 | §63.7, §68.2 |
| agy_1-26 | med | other part only | No 12/13/15 quote | — |
| agy_1-27 | med | other part only | Part IX is the correct side of all four mismatches; Part VIII already aligned | — |
| agy_1-28 | med | applied (12 portion) | `SlotPhase` 10 variants, single home §62.6; 58-byte key already here (Part IV aligned) | §62.6 |
| agy_1-29 | high | other part only | Targets Parts III/VI; 12/13 already split | — |
| agy_1-32 | low | applied (12/15 portion) | Pin fixed in F.8/G.2; `SimDurationNs` defined in §57.4 (time types' home) and `ClockDecl.phase` typed with it | §57.4, F.8, G.2 |

### R1_cc_1 and R1_cc_3 register/refusal items

| Id | Sev | Verdict | Reason | Sections touched |
|---|---|---|---|---|
| cc_1-02 | crit | applied | Verified against §36.5–§36.6 as now amended | §64.5, §66.4 |
| cc_1-03 | high | applied | 212/213 minted in §60.9 (free; Part II already adopted) | §60.9 |
| cc_1-04 | high | applied | 707 key `card_missing_required_fixed_slot` | §60.9 |
| cc_1-22 | low | applied | 811 = never-reissued alias of 510 (`rule_edition`) | §69.7 |
| cc_3-01 | crit | applied | 300/≤ 21: P = 0.951/0.558/0.046 at c = 0.95/0.93/0.90; 29/0 at 0.95 = 0.226 (recomputed) | §66.5 |
| cc_3-02 | high | applied | = agy_1-19 part 1; Part VI §41.11 verified | §66.4 |
| cc_3-03 | high | partially applied | G-WAR-07 registered as G-MKT-07's liveness arm, defined in §47.6 (verified), owner `forl-market`, fail → battery blocked; alias row. Part IV's §33.5 liveness clause and Part VI wording are other-part | §66.7, §66.9, Part X notes |
| cc_3-15 | med | applied | G-M5-AUTH mutation liveness per `check()` step (§44.3 verified); Part VI row already matches | §66.6 |
| cc_3-17 | med | applied | 513 owner `forl-src`; 514 `source_terms_changed` (Part VII already uses it); 902 owner adds `forl-ingest`; 915 covers source catalogue | §60.9 |
| cc_3-23 | med | applied | G-DATA-RIGHTS-01, G-DATA-GUARD-01 in §66.3; G-M0-INTEGRITY gains 509/510/511; GRD-PUB-01..06, GRD-CONDUCT-01 (owner [U]) in §66.9; OPEN-DATA-01..05 row | §66.3, §66.9, §69.6 |
| cc_3-27 | med | partially applied | `GATE-SP-08` now resolves: §66.7 alias family is every `GATE-<X>` (ADR-006). Part VIII text and RECONV (INT-9) [U] are other-part | §66.7 |

### Lead post-review edits (verified)

| Item | Result |
|---|---|
| Docket → Gazette (ADR-027) | present in 12 (3 rows); none left in 12/13/15 |
| `G-SP-03` → `G-SP-03a` (rate) | no bare rate citation left; split rows and the "bare = both" rule intact |
| §60.9 rows 513, 716, 717, 718 | present; 513 owner now settled |
| G-INTEG-04 §36.6 mean-difference rule | present in §66.9; now also an alias row of RGX-01's M4 arm |

**Totals: 58 handled — applied 44, partially applied 10, other part only 4, rejected 0** (rejected portions sit inside
partials: agy-05's BL-LP > BL-RAND ordering, agy-22's quarter pooling, cc_2-16's "R1 → RR1", agy-25's home choice).

Integrator-initiated (no proposal): `INV-WAR-0n` → `INV-WAR-n` in §67.2 KILL-WAR-E, §68 F14 and RISK-24; drafter ids
("D6", "D9", "D11", "D12") in the Part X body rewritten to part/section refs; Part X DRAFTER NOTES updated for G-WAR-07
and G-M4-CALIB.

## Lead questions

1. **`RightsLabel` home is split-brain right now.** `07_partIV.md` §28.10 comment: "RightsLabel is canonical in §49.3
   (… R1-agy_1-25)"; `10_partVII_appI.md` §49.3: "`RightsLabel` has one definition: §28.10 (Part IV …)". The lead log
   rules "canonical home Part IV". §63.7 follows the log; one of 07/10 must change.
2. **Spine FE-23** says `EventObservationClass` "keeps `PublicObserved` and `PilotObserved`"; §7.5, §49.5 and A.2 hold
   the reverse. Correct the spine parenthetical.
3. **Spine FE-17** still says "R1 commercial classes"; plan writes REV1 (ADR-008).
4. **OPEN-NUM-01** (§61.6) refuses inequality-active reconciliation cases with 931 `opt_not_converged`. That is the
   wrong cause; a dedicated code (or 205's sibling) may be wanted. Left as is.
5. **GRD-CONDUCT-01 owner crate** is not named in Part VI; registered as "tenant registry [U]".

## Cross-part follow-ups (not edited; anchors quoted from the live files)

| File | Exact anchor | Replacement |
|---|---|---|
| 09_partVI.md | `| G-WAR-01 | INV-WAR-1, -3, -5, -7 pass; registries load;` | `| G-WAR-01 | INV-WAR-1, -5, -7 pass at M0 (the INV-WAR-3 arm re-runs at M1, when forl-gym-contract exists; §60.4); registries load;` |
| 09_partVI.md | `plus refusals 707 (no forecast)` | `plus refusals 707 (a fixed forecast slot has no entry; §10.4)` |
| 14_partXI.md | `INV-WAR-01, -03, -05 and -07 green` | `INV-WAR-1, -5 and -7 green (INV-WAR-3 arm at M1)` |
| 14_partXI.md | `The INV-WAR-03 arm` | `The INV-WAR-3 arm` |
| 14_partXI.md | `G-M4-CALIB mechanics arm` / `G-M4-CALIB calibration-claim arm` | `G-M4-CALIB-MECH` / `G-M4-CALIB-CLAIM` (ids now in §66.6; a bare G-M4-CALIB means both) |
| 08_partV.md | `| 30,334× (σ_paired $0.83M vs $143.95M)` | `| 30,079× from the printed SDs (B7 states 30,334× from unrounded inputs; σ_paired $0.83M vs $143.95M)` |
| 06_partIII_d.md | `≥ 5× warm-start speedup against cold Clarabel` | `≥ 5× warm-start speedup against the admitted cold backend` |
| 07_partIV.md | `sanctions_screen_failed** (proposed; exit 7)` | `sanctions_screen_failed** (exit 7; §60.9)` |
| 07_partIV.md | `pre_closing_control**` + next line `(proposed; exit 7)` | `pre_closing_control**` + `(exit 7; §60.9)` |
| 07_partIV.md / 10_partVII_appI.md | see lead question 1 | one home for `RightsLabel` |
| 01_part0_partI.md | `data diode (conduit C1, Z-DMZ → Z-FORL)` | `data diode (conduit CD1, Z-DMZ → Z-FORL)` |
| 05_partIII_c.md | `export via conduit C5)` | `export via conduit CD5)` |
| 05_partIII_c.md | `(lane P, conduit C5;` | `(lane P, conduit CD5;` |
| 05_partIII_c.md | `OT boundary, conduit C5, OPEN-OWN-21` | `OT boundary, conduit CD5, OPEN-OWN-21` |
| 09_partVI.md | `no network beyond conduits C2/C3)` | `no network beyond conduits CD2/CD3)` |
| 09_partVI.md | `P channel and conduit C5;` | `P channel and conduit CD5;` |
| 09_partVI.md | `| yes, via conduit C5 |` | `| yes, via conduit CD5 |` |
| 09_partVI.md | `inbound only by C5 (human-carried file)` | `inbound only by CD5 (human-carried file)` |
| 09_partVI.md | `no network except C2 and C3 |` | `no network except CD2 and CD3 |` |
| 09_partVI.md | `human-carried, signed file (C5) |` | `human-carried, signed file (CD5) |` |
| 09_partVI.md | `relay or a data diode (conduit C1).` | `relay or a data diode (conduit CD1).` |
| 09_partVI.md | `- **Conduit C5.** A ratified policy for` | `- **Conduit CD5.** A ratified policy for` |
| 09_partVI.md | `| M2 (via C5) |` | `| M2 (via CD5) |` |
| 09_partVI.md | `loaded by humans via C5)` | `loaded by humans via CD5)` |
| 09_partVI.md | `P via C5; G-WAR-05 evaluated` | `P via CD5; G-WAR-05 evaluated` |
| 09_partVI.md | `(no C3 needed) | runs; C3 adapters enabled per class` | `(no CD3 needed) | runs; CD3 adapters enabled per class` |
| 11_partVIII.md | `M5–M6 after RECONV (INT-9)` | define RECONV with source and exit, or replace by a UA-FORL ask (cc_3-27; [U]) |
| PLAN_SPINE.md | FE-17 "R1 commercial classes"; FE-23 parenthetical | lead questions 2–3 |

Already handled by other integrators (checked live, no action): Part II 212/213 and 707; Part VII 514 and G-M0-FIDELITY
strata; Part IV FA key and `SlotPhase`; Part III §26.12 → 931–934 and §25.3 trait duplicate; Part VIII `forl-blend`,
`assay` feature, fs-ivl/fs-math; Part VI G-WAR-04 OC curve, G-SG-02 and G-M5-AUTH.

## Assemble check

```
$ cd planning/plan_parts && python3 assemble.py --check-only
12_partIX.md: 1412 lines, 1 notes block(s)
13_partX.md: 1081 lines, 1 notes block(s)
15_appendices.md: 1221 lines, 1 notes block(s)
appendix I: moved (373 lines) before Appendix J
renames: Docket→Gazette on 0 lines (10 lines kept for review); RightsSet→RightsLabel ×0
sections found 72; missing []; duplicates []; out-of-order []
appendices ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L']; missing []
parts ['# PART 0', '# PART I', … '# PART XI']
total lines 18366, bytes 1712826
```

Table column counts in all three files were checked by script (raw pipes, code spans included): no ragged rows.

## Agreement

**Wholeheartedly agree:** cc_2-01 (gates before slices), cc_2-02/-03 with agy-18 (FE-17 as written), cc_2-04 (one
receipt schema), cc_2-05/-06 (stale codes and pin), cc_2-07/agy-20, cc_2-13, cc_2-23, cc_3-01, cc_3-02, cc_1-02,
cc_3-17, cc_3-23, cc_2-28 (arithmetic reproduced).

**Somewhat agree:** cc_2-10 (split right, G-WF grouping differs), cc_2-11 (G-NUM-01 overlap unproven), cc_2-19 (right
fix, but 17 other-part edits), agy-05 (right target, one wrong ordering), agy-22 (split yes, pooling no), agy-25 (one
home yes, which home is the lead's), cc_3-03 (alias yes; Part IV's clause still to land), cc_2-29 (alias already existed).

**Disagree:** cc_2-16's "R1 §4.10 → RR1" (R1 is the reconciliation); agy-22's pooling of series-instances (ADR-028);
agy-05's "BL-LP > BL-RAND by construction" (Part V §36.5 rejects it).
