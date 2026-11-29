
```text
DRAFTER NOTES — D10 (Part VII §48–§52, Appendix I)

Sources read: spine (incl. §9 FE-01..FE-33 and §10 heading rule), meta, R1 §3/§4/§5, RR5 report and CSV, B5 in full,
X1, ADJ_cc2, by_cc distillation (DR-X3-18, DR-X6-5), B2 §6.6, MOR C005 C012-C015 C051 C064 C071 C072 C081 C091 C093
C109 C114 C119 C123 C127 C134 C137 and E103-E115, IW-18/23/24, disagreement register DR-03/08/10/12. For alignment
only, read without editing: LEAD_INTEGRATION_LOG (ADR-027, FE-17 ruling), Part IX refusal table, Part X gate registry.

Contradictions and how they were handled
1. Brief path: planning/research/R5_public_data_catalog_us_canada.csv does not exist. The CSV used is
   planning/research/R5_public_data_catalog.csv (242 rows).
2. Tier counts. B5's 205/22/15 is UNVERIFIABLE (X1 L4), and X1's keyword pass gave 169/59/14. D10-v1 (committed per
   row in Appendix I, reproducible from the scratch generator) gives A 142 / B 75 / C 19 / REF 1 / no data 5. The
   difference comes mainly from the 45 state and district rows ("public record ... no explicit licence"), classified
   fail-closed as B/FR (OPEN-DATA-02). B5 put CA and TX records in Tier A. As a result the RR5 "TX/CA unit-event
   monitor" ships with NRC and FIRMS only until counsel reads about 30 state terms pages.
3. FE-09 says "public promotion uses Tier-A rights only", while DR-X1-17 and the meta say "CC BY = attribution-only
   Tier B, redistributable with notice". I followed FE-09 strictly (fail-closed), so COA, Québec CC BY and PUDL outputs
   wait for OPEN-DATA-01 before public promotion. They still enter internal fits. The asymmetry (OGL and StatCan
   attribution licences are Tier A, CC BY is Tier B) is inherited from RR5 §11.4 and the meta. Lead or counsel to
   settle.
4. FE-23 says "EventObservationClass (which keeps PublicObserved and PilotObserved)". Read literally, this conflicts
   with R1 §4.6, where those values belong to EvidenceLane. I kept EvidenceLane = {PublicObserved, ArchetypeSimulated,
   SyntheticTruth, PilotObserved} and EventObservationClass = {ObservedRegulatorOrSatellite, ReportedDisclosure,
   InferredFromAggregates} as separate enums (§49.5). Lead to confirm.
5. The meta says "Tier C never enters a fitter". FE-23 supersedes this: TierCInternalCalibrationOnly may enter
   internal fits; ReferenceOnlyNoDerivedFit (ASY-04) never does. R1 §4.3 "Public assays SRC:ASY-01..04, Tier C,
   internal calibration only" also conflicts (ASY-04 is REF per RR5 and FE-09). Suggest R1 rename that row "vendor
   assays".
6. EIA spot: DR-X6-5 (raw values internal, parameters allowed) vs OPEN-R1-08 (TIER-C). The stricter default and FE-09
   are used. Scope: I applied "EIA-derived factors internal" to every Contango factor calibrated from any EIA price
   series at M1. EIA volumes and capacities stay Tier A. Lead to confirm the scope.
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
18. Rights type name: this part uses `RightsSet {obligations, sources, tenants, walls}` (as D11 does). D7 calls the same
    shape `RightsLabel {tenants, walls, licences}`. D10 adds `sources` for G-DATA-RIGHTS-01's absence tests. Lead to
    pick one name at integration.
19. FE-33's transport control uses Jones Act data (SRC:FED-28), whose status is unknown in RR5 [U].
20. M1 archetype set: B5's PADD 5 cracker is subject to DR-03 (IMP-1 not computed); §51 supplies inputs only.

Departures from the spine
- Appendix I is in this file, as assigned. assemble.py concatenates numerically, so Appendix I lands between Part VII
  and Part VIII. The lead or D15 must move it under "# APPENDICES" (assemble.py does not reorder).
- §48's heading is the full spine §4 title (very long). It is used verbatim per §10.

New IDs minted (R1 grammar; area DATA unless noted)
- INV-DATA-06 (no fetch without a catalogue row), -07 (monotone RightsSet), -08 (Tier-A-only public promotion),
  -09 (publication guard), -10 (crosswalk abstention), -11 (archetype not shown as fact), -12 (forecast immutability
  and pre-release timestamp).
- G-DATA-RIGHTS-01 (M0 rights and count/absence tests); G-DATA-GUARD-01 (M0 guard corpus). Neither collides with
  Part X G-DATA-01..03 (pilot data). D13 should add registry rows for them.
- OPEN-DATA-01 (D10-v1 classification; attribution-only Tier B publication; PUDL; rendered OSM maps),
  -02 (records with no explicit licence: states and districts, Crown copyright, CFA/CAPP, Canadian public capacities),
  -03 (named durable archive store), -04 (MM band), -05 (publication-guard parameters; named-site questions).
- GRD-PUB-01..06 (publication-guard rules).
- WK0-01..10 (snapshot IDs = B5 corpus numbers). F1..F8 and F4s are pass-local family labels.
- Proposed refusal 513 publication_guard_refused (Rights, exit 7; next free Rights code after 512). D12 to confirm.
- Schema names proposed: SourceCatalogRow fields (consumers, essential_for, classifier, terms_snapshot), LicenceObligation,
  RightsSet, FetchReceipt, Vintage{availability_basis}, PublicObservation, ArchiveSnapshot, ReviewItem/ReviewReason,
  RefineryAtlasRow, DeclaredPrior, RobustnessVerdict, CrudeValuationCard, ForecastQuestion/Registration/Resolution,
  PublicationGuard. No new crates.
- Proposed file: registries/archive_snapshots.toml (WK0 manifests).

Cross-references assumed
- Part II: EvidenceLane, QuadTemporalStamp, EvidenceClass rules.
- Part III: assay pipeline, Wiehe compatibility, L1 unit cards.
- Part IV: IMP-1, MX rungs, Contango factors, Netback tariffs, OFAC screen (813).
- Part V: disguised hindcasts, contamination probe, BL casts, G-GYM-05/08, leaderboard.
- Part VI: seats, DC-NOM-AFFIDAVIT, NoAuthorityFlags.
- Part IX: refusal numbers (513 proposed).
- Part X: gate registry rows for G-DATA-RIGHTS-01 and G-DATA-GUARD-01.
- Part XI: a day-one WK0 bead for EP 724 and CSB.
- Appendix C: conflicts 3, 4, 6, 18.

The GHGRP 1007518 ↔ Wood River link is [U] (only FRS 110041962873 is a FACT in RR5 §8.1).

Scratch generator: <session-scratchpad>/
dbdd606a-b139-46c6-a40e-d9d431a3996e/scratchpad/appi/gen_appendix_i.py (the D10-v1 rights and consumer maps). Scratch
is wiped, so copy it into xtask at M0 if the classifier is adopted.
```
