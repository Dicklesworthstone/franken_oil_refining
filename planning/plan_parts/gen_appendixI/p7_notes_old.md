
```text
DRAFTER NOTES — D10 (Part VII §48–§52, Appendix I)

Sources read: spine (incl. §9 FE-01..FE-33 and §10 heading rule), meta, R1 §3/§4/§5, RR5 report and CSV, B5 in full,
X1, ADJ_cc2, ADJ_cc1 (DR-X6-5, DR-X3-18), B2 §6.6, MOR C005 C012-C015 C051 C064 C071 C072 C081 C091 C093 C109 C114
C119 C123 C127 C134 C137 and E103-E115, IW-18/23/24, disagreement register DR-03/08/10/12.

Contradictions and how they were handled
1. Brief path: planning/research/R5_public_data_catalog_us_canada.csv does not exist. The CSV used is
   planning/research/R5_public_data_catalog.csv (242 rows).
2. Tier counts. B5's 205/22/15 is UNVERIFIABLE (X1 L4), and X1's keyword pass gave 169/59/14. D10-v1 (committed per
   row in Appendix I, reproducible from the scratch generator) gives A 142 / B 75 / C 19 / REF 1 / no data 5. The
   difference comes mainly from the 45 state and district rows ("public record ... no explicit licence"), classified
   fail-closed as B/FR (OPEN-DATA-02). B5 put CA and TX records in Tier A.
3. FE-09 says "public promotion uses Tier-A rights only", while DR-X1-17 and the meta say "CC BY = attribution-only
   Tier B, redistributable with notice". I followed FE-09 strictly (fail-closed), so COA, Québec CC BY and PUDL outputs
   wait for OPEN-DATA-01 before public promotion. The asymmetry (OGL/StatCan attribution licences are Tier A, CC BY is
   Tier B) is inherited from RR5 §11.4 and the meta. Lead or counsel to settle.
4. FE-23 says "EventObservationClass (which keeps PublicObserved and PilotObserved)". Read literally, this conflicts
   with R1 §4.6, where those values belong to EvidenceLane. I kept EvidenceLane = {PublicObserved, ArchetypeSimulated,
   SyntheticTruth, PilotObserved} and EventObservationClass = {ObservedRegulatorOrSatellite, ReportedDisclosure,
   InferredFromAggregates} as separate enums (§49.5). Lead to confirm.
5. The meta says "Tier C never enters a fitter". FE-23 supersedes this: TierCInternalCalibrationOnly may enter
   internal fits; ReferenceOnlyNoDerivedFit (ASY-04) never does. R1 §4.3 "Public assays SRC:ASY-01..04, Tier C,
   internal calibration only" also conflicts (ASY-04 is REF per RR5 and FE-09). Suggest R1 rename that row "vendor
   assays".
6. EIA spot: DR-X6-5 (B6: raw internal, parameters allowed) vs OPEN-R1-08 (TIER-C). The stricter default and FE-09
   are used. Scope: I applied "EIA-derived factors internal" to every Contango factor calibrated from any EIA price
   series at M1. EIA volumes and capacities stay Tier A. Lead to confirm the scope.
7. Subpart MM band: B5's [0.20, 0.70] is B5's own; RR5 gives ~0.4 t/bbl as a flag-only sanity band (X1 L21). Kept as
   flag-only (OPEN-DATA-04).
8. RR5's summary "39 search-snippet" = 24 verified + 15 unverified (E104). Appendix I prints SNIP vs SNIP·U.
9. E114's "no site-level data" is overbroad (Par Pacific, Valero; C014). Used only as a held-out realism check
   (§51.5).
10. HC-13's 701 kb/d is from EIA Today in Energy, not EIA-814 (X1 L24). B5's HC-01 "zero PADD 3 spike" is unverified
    and must be pre-registered from data.
11. Waves: moving HC-01 into Wave 1 (DR-X1-4) makes Wave 1 = 7 IDs (5 scored shocks + control). M2′ is then 20
    cumulative (B5 said 18), and Wave 3 has 8 IDs plus the live queue.
12. IW-18 families: crack quantiles (F7) are internal (FE-09/DR-08) and TCEQ counts (F8) are internal
    (OPEN-DATA-02). I added CER weekly runs (F3) so that 6 public families still exist at M0. Named-site EIA-814
    questions (F4s) are internal under the publication guard (FE-24; OPEN-DATA-05).
13. Heading §52 keeps the spine's exact title ("D2 cards") per §10. The body uses "crude-valuation card (CVC; alias
    'D2')" and KILL-CVC (alias KILL-D2) per FE-06. Lead may retitle in the spine.
14. Time type: SimTimeNs (ADR-024) in place of R1's Tick in QuadTemporalStamp.
15. B5 codes remapped to R1 §3.5: FREF-REF-108→510, -502→506, -505→505, -305/306→508/509, -506→511; 202 kept.
    INV-DATA-05 (phase lock, 507) is retired per FE-04/DR-23; INV-DATA-03 is amended per FE-09. B5 GATE-* are written
    G-* (R1 §3.4), e.g. G-M1-REVEALED-SLATE for meta's GATE-M1-REVEALED-SLATE; GATE-Q001 is untouched.
16. FE-33's transport control uses Jones Act data (SRC:FED-28), whose status is unknown in RR5 [U].
17. M1 archetype set: B5's PADD 5 cracker is subject to DR-03 (IMP-1 not computed); §51 supplies inputs only.

Departures from the spine
- Appendix I is in this file, as assigned. assemble.py concatenates numerically, so Appendix I lands between Part VII
  and Part VIII. The lead or D15 must move it under "# APPENDICES" (assemble.py does not reorder).
- §48's heading is the full spine §4 title (very long). It is used verbatim per §10.

New IDs minted (R1 grammar; area DATA unless noted)
- INV-DATA-06 (no fetch without a catalogue row), -07 (monotone RightsSet), -08 (Tier-A-only public promotion),
  -09 (publication guard), -10 (crosswalk abstention), -11 (archetype not shown as fact), -12 (forecast immutability
  and pre-release timestamp).
- G-DATA-RIGHTS-01 (M0 rights and count/absence tests); G-DATA-GUARD-01 (M0 guard corpus).
- OPEN-DATA-01 (D10-v1 classification; attribution-only Tier B publication; PUDL; rendered OSM maps),
  -02 (records with no explicit licence: states and districts, Crown copyright, CFA/CAPP, Canadian public capacities),
  -03 (named durable archive store), -04 (MM band), -05 (publication-guard parameters; named-site questions).
- GRD-PUB-01..06 (publication-guard rules).
- WK0-01..10 (snapshot IDs = B5 corpus numbers). F1..F8 and F4s are pass-local family labels.
- Proposed refusal code "publication_guard" (number to be assigned by Part IX / D12). The FE-06 catalogue-changed code
  is referenced, not numbered.
- Schema names proposed: SourceCatalogRow fields (consumers, essential_for, classifier, terms_snapshot), LicenceObligation,
  RightsSet, FetchReceipt, Vintage{availability_basis}, PublicObservation, ArchiveSnapshot, ReviewItem/ReviewReason,
  RefineryAtlasRow, DeclaredPrior, RobustnessVerdict, CrudeValuationCard, ForecastQuestion/Registration/Resolution,
  PublicationGuard. No new crates.

Cross-references assumed
- Part II: EvidenceLane, QuadTemporalStamp, EvidenceClass rules.
- Part III (D3/D4): assay pipeline, Wiehe compatibility, L1 unit cards.
- Part IV (D7): IMP-1, MX rungs, Contango factors, Netback tariffs.
- Part V (D8): disguised hindcasts, contamination probe, BL casts, G-GYM-05/08, leaderboard.
- Part VI (D9): seats, DC-NOM-AFFIDAVIT, NoAuthorityFlags.
- Part IX (D12): refusal numbers.
- Part X (D13): gate registry rows for the new G-DATA-*.
- Part XI (D14): a day-one WK0 bead for EP 724 and CSB.
- Appendix C (D15): conflicts 3, 4, 6, 12.

Scratch generator: <session-scratchpad>/
dbdd606a-b139-46c6-a40e-d9d431a3996e/scratchpad/appi/gen_appendix_i.py (the D10-v1 rights and consumer maps). Scratch
is wiped, so copy it into xtask at M0 if the classifier is adopted.
```
