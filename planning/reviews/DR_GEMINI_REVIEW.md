# Review of the Gemini deep-research report against the plan and beads

**Date:** 2026-12-02. **Reviewer:** lead (Claude). **Status:** integrated on 2026-12-02 at the owner's request (see
"Dispositions" at the end). Plan parts 03, 04, 05, 06, 07, 10 and 14 were edited and the plan reassembled.
`check_beads` (377 beads, 0 cycles) and `check_gates` (exit 0) pass. Fourteen beads gained acceptance items, and
BD-133 and BD-111 also have comments.

**Report reviewed:** `deep-research-result-gemini.md` (repository root, untracked), "The United States Petroleum Refining
Industry: Physical Systems, Commercial Mechanics, Financial Economics, Regulatory Architecture, Public Data, and
Optimization", stated as of 2026-11-30. 1,111 lines, 849,495 bytes, SHA-256
`8880aa0229fb5120b1b82021bb52369976b6e34351f6ce173f624612eb463d16`. Read in full: the prose (sections 1–26, lines 1–749),
the 263-entry works-cited list (lines 750–1037) and all 38 embedded images (decoded; five charts that render as captions
and 33 formulas).

**Plan compared:** the live parts `planning/plan_parts/01`–`15` at commit `57c6ad3` (assembled plan 26,326 lines),
`registries/sources.toml` (242 rows) and the bead export.

## Verdict

The report is a broad, well-organized industry primer and mostly confirms the plan. Measured by searching the plan for
about 50 of the report's topics, the plan already covers nearly all of them, usually in more depth and with
sourced facts. Examples:
- EIA-814 import parcels and their processing refineries;
- the 2026-01-01 EIA-820 census (18,160,493 b/cd);
- Wiehe compatibility and asphaltene stability;
- SRU and hydrogen shadow prices;
- benzene fenceline, FERC eTariff and the PPI-FG − 0.55% index;
- RFS Set 2 and the 70% SRE reallocation;
- 45Z's non-North-American feedstock exclusion;
- the GHGRP RY2025 deadline, the Hormuz shock (HC-28) and the California closures (HC-27);
- `Exchange` contracts with ASC 845 classification, supply-and-offtake intermediation, and LIFO/LCM.

What the report adds is a short list of real gaps (G-01 to G-08) and one structural modelling error (G-01). It also
adds candidate hindcast events (H-01 to H-05), candidate catalogue rows (S-01 to S-06), two consistency fixtures (F-01,
F-02) and product ideas for the pilot track (P-01 to P-03).

**Evidence class.** The report cites mostly secondary web sources: aggregator blogs, Scribd uploads, vendor pages and
law-firm notes, alongside some primary EIA, EPA, FERC and SEC pages. Its 2026 figures are therefore `[U]` here until a
primary source is read. Where it agrees with the plan, that raises confidence but not authority class. The report and
the plan's earlier deep-research input are both model-written syntheses of overlapping web material, so their agreement
counts once, and no `[U]` in the plan is upgraded on the strength of this report.

## Findings that change the plan

### G-01 (high) Sulfur and fuel petcoke are not crude-ratio products

- **Report** (lines 402, 416–417, 459, 672): sulfur is a "100% involuntary environmental output". It is priced against
  phosphate-fertilizer demand: Tampa molten sulfur went from $116/lt (2025-01) to $310 (Q4 2025), a record $705 (Q3 2026)
  and $615 (Q4 2026), and was negative-netback at remote sites at $46/t in 2024. Fuel coke is "100% incidental supply",
  priced to clear against coal and freight parity "regardless of crude cost". Anode and needle coke are separate,
  qualified products at 5–15x fuel coke. Byproduct credits swing coking margins by $1.50–4.00/bbl, and the report's
  heavy-crude breakeven moves from $5.30 to $3.24/bbl on the sulfur credit alone.
- **Plan** (§28.4 factor set v1, `07_partIV.md`): "Product ratios | … HSFO, VLSFO, petcoke, sulfur, asphalt per hub |
  `LogRatioEcm` vs Brent, 12 monthly means per regime | EIA-15; sulfur FED-35 | … petcoke/asphalt sparse → `Elicited`".
  A log-ratio error-correction model against Brent builds in exactly the crude linkage that these two prices lack.
  The only sulfur source is USGS's annual summary (`SRC:FED-35`).
- **Proposed change:**
  - In §28.4, move sulfur and fuel petcoke out of the Brent-ratio family into a byproduct family, with exogenous
    drivers: phosphate-fertilizer and sulfuric-acid demand for sulfur; thermal coal and dry-bulk freight parity for
    fuel coke.
  - Keep anode and calcined coke as a separate, qualified product (vanadium and sulfur specification gates), never
    fungible with fuel coke.
  - Add a negative-netback regime for sulfur at landlocked sites.
- **Test:** a 2025–26 hindcast (H-03) in which the ratio model's error must exceed the byproduct model's.
- **Beads:** BD-133 (`forl-market` MX1 factor model). Also the netback consumers BD-138.2, whose (29.1) values coke and
  sulfur, and BD-243, whose margin waterfall carries byproduct credits.
- **Verification:** Tampa sulfur prices sit behind paid feeds (Green Markets, Argus). The public anchors are USGS
  (annual) and, for monthly series, an elicited band plus the `[U]` label.

### G-02 (high) Units have no minimum stable rate, and the gym has no shutdown and restart economics

- **Report** (lines 509, 664, 690–691):
  - Distillation trays "weep below ~60–65% turndown", and a cold shutdown and restart of a major complex costs
    $15–40M (flaring, purging, thermal-shock leaks).
  - 65–75% of short-run cash cost is fixed, so running at minimum stable rate while GAAP margin is negative is rational
    as long as gross margin covers variable cost (about $2.00–2.75/bbl).
  - Outage cascades are nonlinear. One of two SRU trains down forces a 38% crude cut, because acid gas may not be
    flared. An SMR outage shuts the hydrocracker and throttles ULSD.
- **Plan:** zero matches for turndown, minimum rate, weeping or flooding in the unit-operations part (`04_partIII_b.md`,
  §16–§19). §18.7 already routes an SRU trip's acid gas to the flare with "rate cuts on every sour unit", and the
  portfolio domain lists "idling and closure". Neither carries a minimum-rate floor or a restart cost.
- **Proposed change:**
  - In §16.2, the unit contract shared by §16–§19, add a minimum stable throughput (and a minimum heater firing, with
    compressor surge where it applies) to `ConstraintPassport`. Below that floor the unit's state is `ShutDown` or
    `Unstable`, never a linear scale-down.
  - In the events and portfolio sections, give shutdown and restart a cost and a duration (an `Elicited` band,
    since only the report's $15–40M is offered) so that "run at minimum versus idle" is a scored decision.
  - Make the SRU-permit cascade (no acid-gas flaring outside an emergency window) an explicit coupling test.
- **Beads:** BD-111 (`UnitKernel`, `ConstraintPassport`); BD-275.2 and BD-275.3 (L2/L3 rungs); BD-146 (`forl-events`
  trips and turnarounds).

### G-03 (medium) The 2026 emergency fuel waivers are absent from the rulebook timeline

- **Report** (lines 429, 537, 408): EPA's Clean Air Act §211(c)(4)(C) emergency waivers ran from 2026-03-25, renewed
  every 20 days through 2026-10-20. They suspended boutique SIP fuels, allowed E15 nationwide at a uniform 10.0 psi RVP
  and moved the winter-gasoline transition up to 2026-09-01. The report says the extra butane blending "expanded
  physical supply without new distillation capacity".
- **Plan:** §30.3's 2025–26 table has Set 2, the FERC index and the GHGRP deadline, but no match for a fuel waiver. The
  §30.6 specification editions carry RVP "by season and area" without a waiver edition.
- **Proposed change:** add the waiver sequence as dated `RuleEdition`s (bitemporal; each renewal is its own edition)
  under §30.6. The primary source is EPA's fuel-waiver page and the governors' letters cited by the report (refs 28,
  72, 173–175). Feed them to the HC-28 hindcast as a declared input.
- **Beads:** BD-139.1 (`RuleEdition` model); BD-193 and BD-239 (hindcasts that consume HC-28).

### G-04 (medium) The 2026 Jones Act waiver answers OPEN-CON-02

- **Report** (lines 496, 540): a DHS national-defense Jones Act waiver ran 2026-03-17 to 2026-11-15, "the broadest
  since 1950". It covered more than 300 domestic voyages by foreign-flag tankers, about 16 MMbbl of Gulf fuels to the
  West Coast and about 16 MMbbl of US crude to East Coast refiners, and required pre-voyage MARAD surveys from
  2026-08-17. All 56 Jones Act tankers were employed (Balsa Research's Jones Act Index), at $86–91k a day against $8,952
  a day for an international MR.
- **Plan:** OPEN-CON-02 asks for the Jones Act waiver history as data, with `SRC:FED-28` status unknown.
- **Proposed change:** advance OPEN-CON-02 with the 2026 waiver as its first record. Candidate sources are S-01 and
  S-02. Model the waiver as a dated `RuleEdition` that lifts the coastwise constraint in the logistics layer. The
  Puerto Rico and West Coast flows give a scored response for H-02.
- **Beads:** BD-139.1; BD-138 (logistics and contract families); the OPEN-CON-02 owner in §29.

### G-05 (medium) Census edge cases for the archetype compiler and the identity graph

- **Report** (lines 15–16, 28, 158, 192–196, 609): since 2024 the EIA-820 frame includes non-refinery operators. Six of
  the 130 operable sites on 2026-01-01 report 0 b/cd of crude distillation: Excel Paralubes, Enterprise Mont Belvieu,
  Equistar Channelview, Pasadena Performance Products, Trecora Silsbee and Targa Mont Belvieu. Condensate splitters
  (Kinder Morgan Galena Park, Buckeye and ONEOK/Magellan Corpus Christi, Hartree Channelview) sit inside the census.
  Twin sites count as two operable refineries (HF Sinclair Tulsa East/West, Suncor Commerce City East/West), while
  Galveston Bay merged two rows into one in 2018.
- **Plan:** §51's archetype compiler classifies "capability-first" from EIA-820 with a preregistered θ. The plan has no
  match for zero-crude rows, splitters or topping plants in Part VII, and none for twin-site boundaries in §50.
- **Proposed change:**
  - In §51, give zero-crude-distillation rows and condensate splitters their own primary classes, so that neither a 0
    b/cd row nor a fee-based splitter is ever pooled with fuels refiners.
  - In §50.7 (pitfalls and their checks), add twin and merged-site boundary checks, with the four boundary kinds named
    in the report's crosswalk (exact refinery, co-located chemical plant, split twin, merged twin).
  - The co-located chemical-plant case matters for GHGRP intensity. The report's line 605 says Motiva Port Arthur's
    GHGRP id 1006891 is the chemical plant; verify that against FLIGHT.
- **Beads:** BD-188.1 (classification and θ); BD-070 (`PhysicalSite` crosswalk); BD-352 (identity and ownership graph
  view).

### G-06 (medium) Regional market structure is unmodelled

- **Report** (lines 60–66):
  - National concentration is low: CR4 49.0%, HHI 795.
  - Concentration is high in the regional sheds: California CR4 96.2% and HHI 2,857 after Benicia; the apparent PADD 1
    HHI of 2,885 has no local pricing power, because Colonial and imports set the harbour price.
  - It is higher still in specialties (base oils, naphthenic oils, anode coke).
  - Upper Texas Coast concentration (15 sites, 24.5% of US capacity) is a common-mode hazard: hurricanes, freezes,
    ship-channel fog and shared hydrogen and Colonial origins.
- **Plan:** no match for HHI, CR4 or concentration ratio. Hurricanes appear as events, not as a correlated regional
  shock.
- **Proposed change:**
  - A concentration view in the public products, computed from EIA-820 capacity and the ownership graph per PADD,
    sub-PADD shed and specialty. This is derived arithmetic on Tier A data, so it is publishable.
  - In the MX3 regional clearing model, record whether a shed is import-parity-bound or local-capacity-bound.
  - In scenarios, a common-mode Upper Texas Coast shock family.
- **Beads:** BD-352; BD-251.1 (MX3s regional clearing LP); BD-146 (events).

### G-07 (low) Regulatory timeline additions to §30.3

From report lines 352, 539, 558 and 560; each is `[U]` until read at its primary source:
- EPA's 2026-02-24 "Common Sense Approach" proposed RMP rule (EPA-HQ-OLEM-2025-0313), which would rescind STAA for
  existing facilities, RAGAGEP gap studies and backup power for monitors before the May 2027 compliance date. It changes
  the outlook for HF-alkylation conversions outside California and Washington.
- 45Z after OBBBA: the $1.75/gal SAF bonus is repealed after 2025-12-31, SAF and non-SAF are both capped at $1.00/gal,
  ILUC penalties are eliminated, and no negative CI is allowed except manure. The plan already has the window and the
  non-North-American feedstock exclusion.
- 45V: construction must start before 2028-01-01.

**Beads:** BD-139.1 (editions); BD-243 (tax credits, §31.8).

### G-08 (low) Commercial-timing conventions in the treasury cash bridge

- **Report** (lines 446–447): domestic pipeline crude settles on about the 20th of the month after delivery (about 35
  days of credit), while rack and pipeline product sales collect in 2–12 days. That is a supplier-financed float for
  pipeline-fed plants, and the reverse for waterborne coastal and island plants. The domestic pipeline trade month
  closes on the 25th.
- **Plan:** §31.12's cash bridge and §31.6's intraday-liquidity subcase exist, but crude and product payment terms are
  not stated as defaults.
- **Proposed change:** declared default payment terms per channel, as contract-family fields carrying `[U]`, so that the
  working-capital line of the margin waterfall (§31.9) is derived rather than assumed.
- **Beads:** BD-138.1 (contract families); BD-243.

## Candidate hindcast events (Appendix HC table, after HC-28)

Each follows the HC table's columns and is `[U]` until its primary trail is in the WK0 corpus:
- **H-01**: the EPA national fuel waivers, 2026-03-25 → 2026-10-20 (G-03). Declared input: the RVP and E15 editions.
  Scored: PADD gasoline stocks and butane blending.
- **H-02**: the DHS Jones Act waiver, 2026-03-17 → 2026-11-15 (G-04). Declared input: the coastwise constraint lifted.
  Scored: PADD 5 and PADD 1 receipts and the Puerto Rico flows.
- **H-03**: the Gulf sulfur price spike, 2025-01 → 2026-Q3 (G-01). Scored: the byproduct-model error against the
  ratio model.
- **H-04**: the SPR emergency exchanges of March–October 2026 (415.4 → 281.8 MMbbl by 2026-10-30, per the report).
  Primary source: DOE SPR inventory pages (S-06).
- **H-05**: Valero's agreement of 2026-10-29 to buy the shut Lyondell Houston site for a 2027 restart (prospective; it
  would enter the forecast ledger, not a hindcast). It pairs with HC-26.

**Beads:** BD-239 (wave-2 hindcasts); BD-270.4 (closure-spike hindcasts) for H-05's pairing with HC-26 and HC-27.

## Candidate catalogue rows (§49.2 "Proposed catalogue additions")

Under §49.2 a source enters `registries/sources.toml` only when the RR5 CSV gains a live-verified row (INV-DATA-06), so
these are proposals:
- **S-01**: the Cato Institute Jones Act Waiver Tracker (report ref 79). Terms unknown → `tu`, quarantine capture only.
- **S-02**: the Balsa Research Jones Act Index and Jones Act tanker tracker (refs 73, 183). Terms unknown.
- **S-03**: the EPA national fuel waiver pages and governors' letters (refs 28, 72, 173–175). US federal; check its tier
  against the plan's existing EPA rows.
- **S-04**: TCEQ STEERS's hourly RSS of emission events. This is a cadence note on the existing `SRC:ST-25` rather than
  a new row: the report says the feed updates hourly within the 24-hour initial-report rule. The cadence watchdog
  (G-DATA-CADENCE-01) should poll ST-25 hourly.
- **S-05**: Crudemonitor's 1-year-average assay pages for WCS, SSP, SYN and AWB (refs 85, 113, 119, 124), if not
  already in the CA rows; the plan has 62 CER/Crudemonitor mentions in Part VII, so check before adding.
- **S-06**: DOE's SPR inventory and emergency-exchange pages (refs 185–187), if the existing SPR rows do not already
  cover inventory by site.

**Beads:** BD-035 (catalogue); BD-375 (P0 rights determinations); BD-342 (the OPEN-DATA-02 terms packet).

## Consistency fixtures (tests, not facts)

These are illustrative figures from the report. They are fit for internal-consistency fixtures only; nothing in them is
a plant fact.

- **F-01, the 250 kb/d heavy-sour mass balance (report §6, lines 373–393).** I recomputed it.
  - Inputs: 79.6572 + 1.8110 + 0.7437 = 82.2119 M lb/d. Outputs: 82.2120 M lb/d, a closure error of 1 × 10⁻⁴ M lb from
    rounding.
  - Sulfur: 2.80 wt% × 79.6572 = 2.2304 M lb/d, of which 2.0520 is recovered (92.0%) and 6.8% sits in the coke (1.76 wt%
    S in coke). The remaining 1.2% is in slurry, LPG and products.
  - Hydrogen: 140 MMscfd × 0.005312 lb/scf = 0.7437 M lb/d.
  - Volume: 114.0% out against 103.6% in, a processing gain of 10.4%.
  - It is a ready planted-honest pair for `forl-balance`: honest as printed. The planted twin either drops the 9,000
    b/d of butanes, which breaks closure by 1.81 M lb/d, or books the processing gain as mass.
  - **Beads:** BD-056 (`forl-balance` closure audits).
- **F-02, the Wiehe compatibility pair (report §3, lines 283–288; images 8–15).** Blend A mixes 50/50 a component with
  S_BN 24, I_N 0 and one with S_BN 62, I_N 46. The mixture's S_BN is 43.0, below the maximum I_N of 46, so it is
  incompatible, even though its 31.50° API and 1.95 wt% S equal Blend B's (S_BN 58 > I_N 28, compatible).
  - It is a fixture for the compatibility check the plan already specifies; bulk API and sulfur must not decide
    compatibility.
  - **Beads:** BD-107 (contaminants and compatibility; the Wiehe oil-compatibility screen, §15).

## Product ideas for the pilot track (not plan changes)

From the report's ranked software opportunities (§23, lines 639–650). They need private OT data, so they belong to the
pilot packet (BD-016, OPEN-OWN-03), not to the public build:
- **P-01:** alarm-flood triage and a console co-pilot. The report cites the CSB's 3,712 alarms in 12 hours before the
  BP-Husky Toledo fire. It is read-only and advisory, consistent with the plan's rule of no write path to ISA L0–L2 or
  an SIS (refusal 401).
- **P-02:** turnaround scope and API 510/570 document retrieval with page citations.
- **P-03:** a permit-limit tracker with benzene fenceline plume attribution. The fenceline half uses public data the
  plan already catalogues.

The report's §26 list of ten facts that public data cannot verify reads as a ready data-request list for BD-016. It
includes monthly yield accounting, executed pipeline TSAs, API 510 inspection reports and blend-header certificate
logs.

## Confirmations (no change)

The report agrees with the plan on:
- the census;
- the RFS Set 2 dates and volumes;
- the FERC index;
- the GHGRP RY2025 deadline;
- 45Z's feedstock exclusion;
- the California closures;
- the Hormuz shock;
- the discontinued EIA-782 series;
- the NPMS viewer limits;
- EIA-814's split between processing company and importer;
- the SRU ceiling and hydrogen and coker shadow prices;
- intermediation;
- LIFO/LCM and turnaround-accounting differences;
- the `Exchange` contract family.

None of these changes, and none of the plan's `[U]` marks is lifted.

## Items not adopted

- The report's dollar benefits for each AI opportunity (lines 641–650) and its worked-example margins (lines 662–728)
  are illustrative model outputs with no stated derivations. They are not value-pool evidence and do not replace the
  plan's own value-pool table.
- The report's geopolitical narrative is unverified here: the "military intervention in early January 2026", the
  Gold Reserve $12.1B CITGO motion of 2026-11-30 and the AIS spoofing warning. These enter only through a primary
  source, for example the OFAC general licences for Venezuela, which the plan already tracks under sanctions.

## Proposed next step

An integration round in the plan's usual form:
1. lead dispositions on G-01 to G-08, H-01 to H-05 and S-01 to S-06;
2. edits to §16.2, §28.4, §30.3, §30.6, §31, §49.2, §50.7, §51 and §52.6 and the HC table;
3. reassembly, then `check_beads` and `check_gates`;
4. bead comments, or new child beads where a finding adds scope: G-01 under BD-133, G-02 under BD-111 and BD-146, G-06
   under BD-352.

G-01 and G-02 are the two worth doing even without a full round: one corrects a model family, and the other adds a
physical floor the gym currently lacks.

## Dispositions (integrated 2026-12-02)

Every finding was accepted. Where the plan already held part of a finding, the edit was narrowed to what was missing.

| Finding | Disposition | Plan edit | Bead acceptance item |
|---|---|---|---|
| G-01 | accepted | §28.4: the involuntary-byproduct family (`ByproductParity`, no Brent term; anode coke separate) and its rationale; §31.9's byproduct term reads it | BD-133, BD-243 |
| G-02 | accepted | §16.2.7: envelope floors (minimum stable throughput, heater firing, surge) and `ShutDown`/`Unstable` below them, with the planted 40% CDU; §18.7: the one-train SRU coupling test; §21.8: restart cost and duration and the outage cascade | BD-111, BD-146 |
| G-03 | accepted | §30.3: the fuel-waiver row; §30.6: waivers as editions, with renewals, `announced_at` and no retroactive lapse | BD-139.1 |
| G-04 | adapted | §30.3's existing 2026 Jones Act row (DR:274) gains dates and volumes; OPEN-CON-02 gains its first record and HC-30 | BD-139.1 |
| G-05 | adapted | §50.7 already handled co-located chemical plants (`SharedBoundaryNote`) and upgrader pairs; added split twins, merged twins and zero-crude rows. §51 gains `NonCrudeProcessor` (guard before rule 1) and `Topping` (before `Hydroskim`), with fixtures | BD-188.1, BD-070 |
| G-06 | accepted | §52.6: the regional market-structure view; §25.6: the common-mode regional hazard family with its planted fixture | BD-352, BD-146 |
| G-07 | adapted | §30.3 already had the RMP rollback proposal and 45V; added the 45Z post-OBBBA row only | BD-139.1 |
| G-08 | accepted | §29: `payment_terms` on Physical-family contracts with declared defaults; §31.9: working capital derived from them | BD-138.1, BD-243 |
| H-01 to H-04 | accepted as HC-29 to HC-32 | Appendix HC table, wave 3, candidates until their trails are in the corpus; the library count notes them | BD-239 |
| H-05 | accepted as a forecast-ledger entry | After the HC table: a prospective pair for HC-26, never back-filled as a hindcast | (forecast ledger; no new bead) |
| S-01 to S-06 | accepted as proposals | §49.2 "Further proposed additions", including the ST-25 hourly cadence note | BD-035 |
| F-01, F-02 | accepted | §13.2 (mass balance) and §15.6 (Wiehe pair) | BD-056, BD-107 |
| P-01 to P-03 and the §26 list | accepted for the pilot track | Part XI's BD-016 row | BD-016 |

This review earlier listed G-07's RMP item as missing. The plan calls it "RMP SCCAP rollback proposed (91 FR 8970)",
which my search terms missed. The plan already had it, so nothing was added for it.
