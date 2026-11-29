# P3R errata applied, integrator I3 (Parts 0–VIII and the appendices; spine untouched)

Inputs: `P3R_errata_R1.md`, `P3R_errata_R2.md`, `P3R_errata_R3.md` and `P3R_errata_lead.md` (L-E1, L-E2; lead decisions
P3-L4, P3-L5). Backups: `planning/plan_parts/.bak_pre_dref/<file>.pre_P3R` for 01, 04, 05, 06, 07, 08, 09, 10, 11 and 15.
No P3R row's first § is in 02, 03 or `PLAN_SPINE.md`. §24.2 (other than L-E2), §29.8 and §51.7 are cited in the rulings, but
no erratum row targets them (R2-39 "No change"; request row 56 is a bead change). No row conflicts with the binding
P1/P2R work. R1 E15 refines the P2R R2 29 adapt of §16.4 and follows the LEAD_INTEGRATION_LOG note ("Polley (2002) is
Re^−0.8 at wall temperature").

| Row | Status | File:line | Note |
|---|---|---|---|
| L-E1 §49.3 rule 2 | apply | 10_partVII_appI.md:703 | The grantee is the rights-review principal; another tenant gets `use_grant_missing` and the principal gets `use_action_not_granted`. Rewrapped. §7.6, §8.3, §28.4, §49.8, §49.9, §60.9 and spine FE-37 checked: consistent. |
| L-E2 §24.2 `PlantWorld.events` | apply | 06_partIII_d.md:45 | Comment as given; the `//` column is kept. Grep: no other plan text says forl-events owns `EventQueue`. §25.4 class 2 and §25.6 name forl-events only as the source of physical events, so no handoff is needed. |
| R1 E9 §44.10 INV-WAR-2 | apply | 09_partVI.md:1436 | Structural chain check (607), plus the signer verifier (§63.4). |
| R1 E10 §26.6 step 6 | apply | 06_partIII_d.md:1122 | forl-opt runs steps 1–5, and forl-verify checks only digests and scope. §26.1 is consistent. |
| R1 E15 §16.4 Polley | apply | 04_partIII_b.md:279 | Polley form and [U] note as given, rewrapped with the formula kept on one line. §21.5 FACT and §15.6 are consistent. |
| R1 E16 §54.1 `method-card` | apply | 11_partVIII.md:238 | Grammar line added, aligned with the `;` column. No other family list exists. |
| R1 E17 §54.9 `MethodPackRow` | apply | 11_partVIII.md:536 | Comments as given, wrapped onto continuation comment lines under the `//` column. |
| R1 E19 §54.9 Phase | apply | 11_partVIII.md:562 | §20.13 item 7 is consistent. |
| R2 E2 §25.3 step 4 | apply | 06_partIII_d.md:571 | §14.7 and F.1 are consistent. |
| R2 E7 §35.4 critical triggers | apply | 08_partV.md:454 | §35.10 and BD-161 are consistent. |
| R2 E8 §40.7 Reward | apply | 08_partV.md:2374 | The `PrimaryUtility` variants are checked against §37.8. |
| R2 E10 §24.6 BET-04 | apply | 06_partIII_d.md:206 | Consistency: the §3 BET-04 falsifier cell (01_part0_partI.md:959) now carries the same three states. BD-219 is handed off. |
| R2 E13 §48.9 | adapt | 10_partVII_appI.md:211 | Named the subcase under P3-L4: "an analysis read refuses 508 `use_grant_missing` (§49.3 rule 2; §49.8)". Every `tu` row is now quarantine-only, so "`ST-03` is the exception" became "`ST-03` is one such row". Rewrapped. |
| R2 E14 §50.4 census | adapt | 10_partVII_appI.md:1309 | "the G-XWALK report" became "the G-M0-CROSSWALK report", because no G-XWALK gate exists. Consistency: §50.1's gate row (:1189) adds "(under the rights default the Canadian census shares its sources with the seed and is reported as not independent, §50.4)". §66.3 is handed off. |
| R2 E16 §48.15 activity index | apply | 10_partVII_appI.md:359 | BD-220 is handed off. |
| R2 E22 §28.6 G-MKT-02 | adapt | 07_partIV.md:287 | Recomputed: the quoted Šidák bands (1.73–98.27% at K = 3, 1.04–98.96% at K = 5) give a family-wise pass of 0.90, not 0.80. Wrote "the Šidák band that keeps the family-wise pass at 0.90 is 1.73–98.27% at K = 3 and 1.04–98.96% at K = 5, and at 0.80 it is 3.58–96.42% and 2.18–97.82%". Consistency: Appendix F.4 (15_appendices.md:741) adds the family-wise rule. |
| R2 E23 §52.4 `timestamp_policy` | adapt | 10_partVII_appI.md:2006 | Sentence placed after "…two-receipt requirement." rather than straight after `SingleTsaPlusGit`, so that the next sentence's "It" still refers to the registration. Rewrapped. |
| R2 E27 §52.3 split | adapt | 10_partVII_appI.md:1867 | The plan has no "pre-cutoff split", and the rule it calls the "declared interval rule" is the unscorable-event rule. Wrote "The split check covers the union of the bundle inputs, the archetype compile input manifest and the IMP-1 input set; a case the split refuses, or whose archetype's IMP-1 admission is Pending (§51.4 step 9), is unscorable and counts under the unscorable-event rule below (Wave 1; P2R R1-44)". Consistency: the Wave-1 unscorable definition (:1946) adds both causes. |
| R2 E28 §51.4 step 9 | apply | 10_partVII_appI.md:1657 | |
| R3 E2 §26.5 DR-05 | apply | 06_partIII_d.md:1064 | §26.12, §69.6 and spine FE-18 are consistent. §61.1 and BD-249 belong to I2 and I1 (R3 E1, E3). |
| R3 E7 §31.6 BET-B6-5 | apply | 07_partIV.md:1679 | Rewrapped. |
| R3 E8 §32.7 BET-CAP-01 | apply | 07_partIV.md:2073 | Wrapped. The §32.8 M4 row is consistent. |
| R3 E14 §19.8 | apply | 04_partIII_b.md:1255 | I2 has added the 302 subcase `no_delegation_act` to §60.9. Consistency: §23.8 (05_partIII_c.md:1476) adds "a designee attempting one refuses 302 `scope_lacks_class` subcase `no_delegation_act` (§19.8, §60.9)". |
| R3 E18 §41.5 `run_replay` | apply | 09_partVI.md:175 | |
| R3 E19 §44.11 `ObligationQueue` | apply | 09_partVI.md:1500 | Wrapped as three comment lines. The §60.3 deps were checked (forl-cli, forl-warrantd and forl-arena have `store`; forl-warrant and forl-gym do not). BD-158 is handed off. |

Consistency edit for another integrator's row: §28.6 G-MKT-02 moment arm (07_partIV.md:287) adds "the MC multiplier z
declared with the number K of checked cells, §66.4", matching I2's R2 E18.

Handoffs (`P3R_errata_handoff.md`, 4 consistency rows): BD-219 (R2 E10), BD-220 (R2 E16), BD-158 (R3 E19) and §66.3
G-M0-CROSSWALK wording (R2 E14). The §0.8 and spine ADR-023 phrase "emissions from flowsheet state" (R1 E18) was left
unchanged: it does not contradict "port states passed in by the composer", and a spine edit would need a ruling.
