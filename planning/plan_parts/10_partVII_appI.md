# PART VII — FENCELINE: PUBLIC DATA AND THE REFINERY ATLAS

Fenceline is FORL's public-data subsystem: `forl-src` (S1, WK0), `forl-ingest`, `forl-crosswalk` and `forl-public`
(V, M0), and `forl-geo-sa` (V, M2) (R1 §1.2, §5). Its main consumers are `forl-archetype` (E, M1, Shadow Refinery),
the hindcast library in `forl-public`, the forecast ledger in `forl-calib`, Gazette (`forl-rulebook`), `forl-emissions`
(ADR-023), Contango (`forl-market`, `forl-calib-market`) and Netback (`forl-contract`). Part VII answers the owner's
request for **free, detailed data on US and Canadian refining assets from government, regulators and other bodies**.
§48 and Appendix I list the sources. §49–§52 say how FORL ingests, joins, compiles and publishes them without turning
an inference into a fact (E031; meta P-03, P-04, P-11).

**Part verdict.**

| Question | Answer | Label | Basis |
|---|---|---|---|
| Can free public data seed a realistic US and Canadian fleet? | Yes, at the process-type level: capacity by unit kind per site, unit configuration as of 2010, emission units as of 2023, imported crude quality by site | **FACT** | RR5 §1 item 1; `SRC:EIA-06`, `SRC:EPA-21`, `SRC:EPA-17`, `SRC:EIA-08` |
| Can it calibrate operating behaviour? | Only at the regional level: PADD weekly and monthly balances, three CER regions, provinces, California statewide | **FACT** | RR5 §1, §10 limit 1 |
| Can it observe one refinery operating? | No. Some unit events are visible, unevenly. Throughput, yields, LP state, tanks, contracts and costs are not | **FACT** | RR5 §10; C014 (PARTIALLY_SUPPORTED) |
| Is the record stable? | No. 2025–26 removed or froze GHGRP, TRI, RMP, HIFLD, EIA Atlas layers, EIA-782 and NYMEX series; more is at risk | **FACT** | E105; RR5 §1.1 |
| What FORL builds on it | A dated refinery atlas (crosswalk), archetype-compiler inputs, a 28-event hindcast library (plus four wave-3 candidates, HC-29 to HC-32, pending their trails; DR-G), a prospective forecast ledger, rule and emissions parameters | **DESIGN** | meta PQ-5; DR-X1-6 |
| What FORL never does with it | present an archetype output as a plant fact; promote `InferredFromAggregates` to observed; ship restricted bytes; publish inferred current operating facts about a named real refinery | **DESIGN** (INV-DATA-01..12; 05 retired) | E031; C081 (VERIFIED); C109 (PARTIALLY_SUPPORTED); FE-09; FE-24 |

## 48. The free public record of US and Canadian refining: every agency and source family (FERC, DOE/EIA, EPA, OSHA, CSB, PHMSA, STB, SEC, CFTC, Census/USITC, state agencies such as CARB/TCEQ/BAAQMD; CER, ECCC/NPRI/GHGRP-Canada, StatCan, NRCan, provincial regulators), what each holds at what grain and cadence, licence, and what FORL uses it for

### 48.1 Summary: which free source answers which question

The catalogue holds 242 rows: EIA 30, other US federal 42, EPA 35, states and districts 45, Canada 47, assays 15,
Mexico and international 10, geospatial and satellite 18 (RR5 CSV; Appendix I). Each row is cited as `SRC:<id>`
(R1 §3.1). The table gives the best free source for each question a refinery analyst, planner or diligence team asks.

| Question | Best free sources | Grain | Cadence · latency · history | Rights (§49.3) | FORL consumer |
|---|---|---|---|---|---|
| Which refineries exist, where, and who owns them? | EIA-820 per-refinery file `SRC:EIA-06`; EPA FRS `SRC:EPA-01`/`-03`; SEC EDGAR `SRC:FED-42`; CEC list `SRC:ST-03`; CFA, NRCan and CER rosters `SRC:CA-46`, `-21`, `-19` | site; program record; legal entity | annual (as of 1 Jan, ~6 months, from 1994); FRS continuous; EDGAR same day | A; A; A; C (terms pending); C, C, B-at | `forl-crosswalk` (§50) |
| What process units does each site have? | EIA-820 (34 product lines × 7 supply measures); 2011 ICR `SRC:EPA-21`/`-22`; 2023 NEI `SRC:EPA-17`; TCEQ STARS `SRC:ST-26`; GHGRP C/P `SRC:EPA-12` | site × unit kind; process unit (CY2010); emission unit × SCC | annual; one-time; triennial (~2.5–3 years); annual (~13 months); annual to RY2023 | A; A; A; C (terms pending); A | `forl-archetype` (§51) |
| Which foreign crude does each site import? | EIA-814 company-level imports `SRC:EIA-08` | importer × processing site × port × origin, with API and sulfur | monthly, ~2 months, from 1986 | A | archetype slate prior; CVC falsifier; forecast ledger; hindcasts |
| How hard is each region running? | WPSR `SRC:EIA-03`; PSM `SRC:EIA-04`; CER weekly runs `SRC:CA-13`; StatCan `SRC:CA-01`/`-02`; CEC Fuels Watch `SRC:ST-01` | PADD; 3 Canadian regions; province; California statewide | weekly (~5 days, 1982+); monthly (~2 months, 1981+); weekly (~5 weeks, 1990+); monthly (~2 months); weekly (~5 days, 2005+) | A; A; A; A; C (terms pending) | hindcasts; forecast ledger; archetype calibration |
| When does a unit upset or flare? | TCEQ events `SRC:ST-25`; SCAQMD FENS `SRC:ST-21`; BAAQMD flares `SRC:ST-17`/`-18`; NRC `SRC:FED-26`; FIRMS `SRC:GEO-09`; VIIRS Nightfire `SRC:GEO-07` | unit (FIN/EPN); flare; report; pixel | ~24 h (2003+); ≤ 1 h unplanned; 90–120 days; days (1990+); ≤ 3 h; nightly | C (terms pending) ×3; A; A; C | reliability priors (IW-23); hindcasts; forecast ledger |
| What annual per-site activity proxies exist? | GHGRP Subpart MM `SRC:EPA-13` (to RY2023); EIA-923 refinery CHP `SRC:EIA-19` (26 plants monthly); CAMPD `SRC:EPA-29` (~12 facilities hourly); AER ST39 `SRC:CA-28` (upgraders monthly); TRI production ratio `SRC:EPA-15` | site | annual; monthly; hourly; monthly; annual | A; A; A; C; A | archetype calibration, lane `InferredFromAggregates` |
| What does logistics cost? | FERC Form 6 and Page 700 `SRC:FED-02`..`-05`; eTariff `SRC:FED-06`; index `SRC:FED-01`; PHMSA `SRC:FED-08`..`-10`; CER throughput, apportionment and tolls `SRC:CA-11`, `-12`, `-15`; STB `SRC:FED-24`/`-25` | carrier; tariff record; operator × state; key point; railroad | annual or quarterly; as filed; monthly; weekly | A | Netback; logistics; IMP-1 inputs |
| What are prices and credits? | EIA spot `SRC:EIA-15` (third-party values); RAC `SRC:EIA-10`; RINs `SRC:EPA-23`/`-24`; LCFS `SRC:ST-10`/`-11`; CFTC COT `SRC:FED-40`; NRCan rack `SRC:CA-22` | hub; PADD; national; program | daily; monthly; weekly or monthly | C; A; A; C (terms pending); A; C | Contango (EIA-derived factors internal, DR-08); Gazette |
| What does each site report to regulators? | ECHO and ICIS-Air `SRC:EPA-04`/`-05`; CEDRI `SRC:EPA-19`; benzene fenceline `SRC:EPA-20`; GHGRP, TRI, NEI; CARB MRR `SRC:ST-15`; NPRI and GHGRP-Canada `SRC:CA-23`/`-24`; Québec register `SRC:CA-40` | facility; facility × substance | weekly; quarterly; annual | A; A; A; C (terms pending); A; B-at | Gazette; `forl-emissions`; permit register (IW-24) |
| What is each site's safety record? | OSHA `SRC:FED-12`/`-13`; CSB `SRC:FED-14`; PHMSA incidents `SRC:FED-09`; CER incidents `SRC:CA-17`; RMP `SRC:EPA-31` (offline) | inspection; investigation; incident | daily; 1–3+ years after the event; continuous | A | IW-23 priors (CSB for mechanisms and challenge generation only, never an occurrence rate; FE-40); IW-04 drill scenarios; hindcasts |
| What is each crude's quality? | DOE SPR `SRC:ASY-12`; NOAA ADIOS `SRC:ASY-13`; COA `SRC:ASY-15`; ECCC `SRC:ASY-14`; ANP `SRC:ASY-09`; crudemonitor `SRC:CA-45` (internal) | sample; grade; batch | periodic; static; batch (~2–3 per month) | A; A; B-at; A; A; C | assay Layer A and Layer B (§48.13) |

**FACT (RR5 §1).** The public record seeds the fleet at the process-type level and calibrates it at the regional
level. No North American government publishes per-refinery runs, yields or unit status. The CEC removed even its
north/south split in 2026 (RR5 §1.1).

### 48.2 How to read §48 and Appendix I

- **Verification legend (carried from RR5 §0).** `verified_on` is `2026-11-27` when the row was confirmed in RR5's
  session and `unverified` when it rests on memory. `verification_method` is one of `api-call`, `fetched-page`,
  `search-snippet` (weaker) or `memory-unverified`. Appendix I prints these as **API**, **PAGE**, **SNIP**, **SNIP·U**
  and **MEM·U**. The CSV counts are 78 API, 112 PAGE, 24 SNIP, 15 SNIP·U and 13 MEM·U: 214 verified, 28 unverified.
  RR5's summary line ("39 search-snippet") counts verified and unverified snippets together (E104). Any statement here
  that rests on a ·U row is **[U]**.
- **Priority** (RR5 §0): P0 is the first-build ingest set (36 rows), P1 the second wave (139), P2 context (67). P0 is
  not M0-core: M0-core is the ~10 families that close the crosswalk and feed M1 (DR-X1-6; §49.8).
- **Status** is the CSV `status_2026` on 2026-11-27: active 186, active-redefined 16, delayed 4, suspended 8,
  discontinued 6, archived 10, unknown 12 (RR5 §0).
- **Rights** is Part VII's committed classification, written `tier/right {obligations}` (§49.3). It is **DESIGN** pending
  counsel (OPEN-DATA-01, OPEN-OWN-04).
- **FORL consumer** codes are defined in the Appendix I legend.
- **Regeneration.** Once G-DATA-RIGHTS-01 (a) holds, in-tree `xtask gen-appendix-i` generates Appendix I and
  §48's Grain, Cadence, From and Status cells (see the Appendix I header). Until then the current plan cells
  are authoritative.
- **Labels.** What a dataset holds, its grain, cadence and status are **FACT** as RR5 recorded them on 2026-11-27,
  with that row's verification code. Tiers, consumers, phases and gates are **DESIGN**.

### 48.3 US federal: DOE and EIA

EIA is the backbone: the only official per-refinery configuration census and the only refinery-attributed crude-slate
signal. Its terms: "US federal public domain; free; cite EIA per Copyright & Reuse policy; API ToS requires free key".
The spot (`SRC:EIA-15`), futures (`SRC:EIA-16`) and natural gas price (`SRC:EIA-28`) rows instead carry values
"third-party licensed (LSEG/Refinitiv historically); check redistribution" (RR5 CSV).

| ID | Holds | Grain | Cadence · lag | From | Status | Ver | FORL use |
|---|---|---|---|---|---|---|---|
| `SRC:EIA-06` | EIA-820 per-refinery capacity: CDU b/cd and b/sd (operating vs idle), vacuum, coking, FCC, hydrocracking, reforming, hydrotreating, alkylation, isomerization, SDA, H₂, sulfur, product capacities. Columns: CORPORATION, SURVEY, PERIOD, COMPANY_NAME, RDIST_LABEL, STATE_NAME, SITE, PADD, PRODUCT, SUPPLY, QUANTITY; **no numeric site ID** | site (130; 124 with CDU) | annual, as of 1 Jan; ~6 months | 1994 (no 1996/1998 surveys) | active | PAGE | crosswalk seed; archetype unit vector |
| `SRC:EIA-07` | EIA-820 PADD/state tables: receipts by transport mode, fuel consumed; Tables 11–13 list refineries by name | PADD, state | annual | 1982 | active | PAGE | archetype utilities and receipts priors |
| `SRC:EIA-08` | EIA-814 company-level imports: RPT_PERIOD, PROD_NAME, PORT, country, QUANTITY (kbbl), SULFUR, APIGRAVITY, PCOMP_RNAM, `PCOMP_SITEID`, PCOMP_PADD | importer × processing site × port × origin | monthly, ~2 months | 1986 | active | PAGE | crosswalk (site ID); slate prior; CVC falsifier; hindcasts HC-13/-24 |
| `SRC:EIA-03` | WPSR: crude and gross inputs, operable capacity, utilization, production, stocks, imports and exports, product supplied, days of supply. Consolidated `wpsr.csv`/`wpsr.json` from 2026-06-10 | PADD, national | weekly (Wednesday 10:30 ET), ~5 days | 1982-08-20 | active | PAGE | hindcast targets; forecast ledger; regional calibration |
| `SRC:EIA-04` | PSM: net input and production, yields (`pct`), crude API and sulfur of inputs (`crq`), refinery fuel (`capfuel`), FCC, hydrocracker and coker fresh feed | PADD, refining district | monthly, ~2 months | 1981 | active | PAGE | PADD yield calibration; domestic slate remainder |
| `SRC:EIA-05` | PSA annual (EIA-810..819 final) | aggregate | annual, ~8 months | 1981 | active | PAGE | revised annual targets |
| `SRC:EIA-09` | Crude imports by origin × destination × grade (API v2 `crude-oil-imports`) | origin × destination (refinery, port, PADD, state) | monthly, ~2 months | 2009-01 | active | — | CVC grade-level falsifier |
| `SRC:EIA-10`, `-11` | Refiner acquisition cost; first-purchase and landed costs by stream | aggregate; stream, API band, country | monthly, ~3 months | 1974 [U]; 1970s–1983 [U] | active | — | Contango crude-cost calibration |
| `SRC:EIA-13` | Movements by pipeline, tanker/barge and rail between PADDs | PADD pair × product × mode | monthly, ~2 months | 1981 | active | — | inter-PADD hindcast outputs |
| `SRC:EIA-15` | Daily spot: WTI (`RWTC`), Brent (`RBRTE`), NYH/USGC/LA gasoline, ULSD, jet | benchmark point | daily, 1–2 days | 1986-01-02 | active-redefined (WPSR dropped its spot tables) | — | crack inputs, **internal** (§49.3) |
| `SRC:EIA-17` | Weekly retail gasoline (grade × conventional/reformulated) and on-highway diesel, $/gal (EIA-878, EIA-888; route `/v2/petroleum/pri/gnd`); US, PADD, sub-PADD, 9–10 states and about 10 cities. Not refinery-gate prices; no station-level data | aggregate by grade, formulation, sulfur | weekly (Monday price), 1 day; released on Tuesdays in Nov 2026, not verified as permanent | 1990-08-20 | active | API | Contango retail price and rack-to-retail margin context; hindcasts; Internal forecast family F7r (§52.4; OPEN-OWN-04) |
| `SRC:EIA-12`, `-16` | EIA-782A/B/C and EIA-821 rack/wholesale series; NYMEX futures | aggregate; contract month | frozen | 1983 | discontinued; futures absent after 2024-04-05 | — | history only |
| `SRC:EIA-19`, `-20` | EIA-923 refinery-sited CHP: fuel burned (natural gas, still gas, petcoke) and MWh; EIA-860 plant and generator with coordinates | plant (ORIS) × prime mover × fuel | monthly, ~2 months; annual | 2001 | active | — | observed activity proxy (26 plants); coordinates (44 plants) |
| `SRC:EIA-21` | Biofuels capacity incl. renewable diesel and SAF (19 RD/other plants, 324 Mb/d on 2026-01-01) | plant (no numeric ID) | annual | 2011/2021 | active-redefined | — | `RenewableDiesel` role intervals |
| `SRC:EIA-29` | Working and shell storage capacity by facility type | aggregate | annual (was semiannual) | 2011 | suspended (EIA-830 on standby, last 2024-05) | — | tankage priors (stale) |
| `SRC:EIA-25`, `-26` | Energy Atlas refinery, terminal, pipeline layers; PADD polygons | point, line; polygon | annual (refineries) | — | EIA-25 suspended: refinery layers withdrawn (`499 Token Required`) | — | geometry from mirrors only |
| `SRC:EIA-27`, `-30` | *Today in Energy* narratives; refinery outage reports | article; outage | daily; semiannual (historical) | 2011 | active; EIA-30 archived (legacy URL 404) | — | hindcast narratives as `Reported` |

Verification codes for these rows are in Appendix I; a dash means "see Appendix I".

**Access (FACT, RR5 §3.1; CSV).** API v2 (`apiVersion 2.1.14`) routes `/v2/petroleum/{sum|pri|crd|pnp|move|stoc|cons}`
with `pnp/wiup`, `pct`, `crq`, `cap1`, `capchg`, `capprod`, `caprec`, `capfuel`, `pri/rac2` and `move/ptb|pipe|tb|rail`.
JSON returns at most 5,000 rows per call. `DEMO_KEY` allows 10 calls an hour; the bulk `PET.zip` needs no key. The
refcap file is `refcap26.xlsx` (archives `refcap94`..`refcap05` and Previous Issues); EIA-814 is `import.xlsx` monthly,
with annual archives `impa{yy}d.xlsx` back to 1986.

**Pitfalls (FACT, RR5 §8.1).** The EIA site ID is numeric (227 Joliet, 335 Bayway/Linden, 353 Bradford, 434 Premcor
Port Arthur, 507 Motiva Port Arthur, 308 Toledo) but is **not in `refcap26.xlsx`**. EIA-814 carries placeholder
processors such as 2378 "UNKNOWN PROCESSOR-IL", and Canadian pipeline crude often lands there. There is no grade name
or price, and domestic crude is absent.

**DOE beyond EIA.** SPR inventory and site detail `SRC:FED-29`: 273.5 MMbbl on 2026-11-20, a low-buffer state
variable. SPR sales and exchanges `SRC:FED-30`; the Northeast Gasoline Supply Reserve was sold in 2024. CESER
hurricane situation reports `SRC:FED-31` give refinery shut and restart timelines per storm, but none were issued after
2024 (WK0 corpus 7). DOE SPR assays `SRC:ASY-12`. NETL/OpenEI hosts the COA database `SRC:ASY-15`.

### 48.4 FERC: oil pipelines

All FERC rows are "US government work", but ferc.gov blocks automated clients (403). RR5 reached the data through
Catalyst Cooperative's PUDL and Zenodo. PUDL's own outputs are "CC-BY-4.0 code/data per Catalyst (check)"
(`SRC:FED-02`).

| ID | Holds | Grain | Cadence · lag | From | FORL use |
|---|---|---|---|---|---|
| `SRC:FED-01` | Oil pipeline index: PPI-FG − 0.55% for 2026-07-01..2031-06-30 (RM26-6-000, 195 FERC ¶ 61,062, issued 2026-04-24, 4–1); multiplier 1.014290 for 2026-07-01..2027-06-30 at the six decimals of FERC's index page (EDR CD-22; §29.4); the notice's seventh digit (1.0142904, RM93-11-000) is [U] until it is re-read | industry-wide | five-year level; annual multiplier published mid-May | 1995 | tariff escalation path (Netback); Gazette |
| `SRC:FED-02` | Form 6 and 6-Q XBRL: carrier financials, revenues, throughput, miles; FERC CID (e.g. C000118) | carrier | annual (18 April deadline); quarterly 6-Q | XBRL from 2021 | carrier stress; logistics cost |
| `SRC:FED-03` | Form 6 Page 700 cost of service: O&M, depreciation, interstate revenue, barrels and barrel-miles | carrier | annual, ~4–6 months | 1994 | USD/bbl and USD/bbl-mile cost curves |
| `SRC:FED-04` | Pages 600/600a/602: barrels received and delivered by state of origin and product; trunk and gathering miles | carrier | annual | 2000 (DBF); 2021 (XBRL) | synthetic network topology |
| `SRC:FED-05` | Zenodo archive of Form 6 DBF 2000–2021 and XBRL 2021–2025 (`other-pd`) | carrier | archived on change | 2000 | reproducible vintage mirror |
| `SRC:FED-06` | eTariff viewer: tariff records, effective dates, origin, destination, rate (cents/bbl); no bulk API found | tariff record | continuous | 2010 | route-level delivered cost |
| `SRC:FED-07` | eLibrary dockets, filings, orders | filing | continuous | 1980s | Gazette rule editions |

**Limits (FACT).** No intrastate pipelines, no refinery-level supply and no confidential contract rates. The carrier
boundary is not a route. There is **no official PHMSA OPID ↔ FERC CID crosswalk** (E112; RR5 §8.1).

### 48.5 PHMSA, OSHA, CSB and the National Response Center

| ID | Holds | Grain | Cadence · lag | From | Status | FORL use |
|---|---|---|---|---|---|---|
| `SRC:FED-08` | PHMSA hazardous-liquid annual reports: OPERATOR_ID, commodity, inter/intra, state, HCA miles, barrel-miles | operator × commodity × state | annual (due 15 June), ~5 months | 2004 | active; site 403 to bots, PUDL Zenodo mirror 24244208 | network size priors; OPID for crosswalk |
| `SRC:FED-09` | Incidents: REPORT_NUMBER, OPID, datetime, commodity, barrels released and recovered, cause, lat/long, costs | incident × OPID | continuous (30-day reports), ~1–2 months | 1986 (consistent) | active | corridor-disruption priors; HC-04, -09, -25 |
| `SRC:FED-10` | Operator list (OPID, status) and enforcement cases, penalties | operator; case | continuous, weeks | 2002 | active | OPID master; compliance history |
| `SRC:FED-11` | NPMS viewer (GIS data restricted) | segment | annual submissions | 1999 | viewer only | not ingested |
| `SRC:FED-12` | OSHA inspections, violations, accidents via DOL API v4 (key): `activity_nr`, establishment, NAICS 324110, PSM standard 1910.119 citations, penalties | inspection | daily, days | 1970s | active-redefined; key mandatory | reliability and PSM priors (IW-23); `forl-workforce` |
| `SRC:FED-13` | OSHA Severe Injury Reports and ITA (Form 300A) | event; establishment-year | periodic; annual (~1 year) | 2015/2016 | active | workforce safety base rates |
| `SRC:FED-14` | **CSB** completed investigations, reports and recommendation status (HTML and PDF; no CSV or API) | investigation; recommendation | event-driven, 1–3+ years after the incident | 1998 | active; FY2027 elimination proposed; board at 2 of 5 | IW-04 drill scenarios; IW-23 mechanism and challenge priors, never an occurrence denominator (FE-40; EDR C02); HC-01, -05, -11, -14; **WK0 corpus 6** |
| `SRC:FED-26` | USCG National Response Center reports: SEQNOS, time received, responsible company, incident type and cause, location, lat/long, fire, evacuation, material | report × material | annual files, current year refreshed ~weekly (CY26.xlsx updated 2026-11-23); days | 1990 | active | national event stream (`ObservedRegulatorOrSatellite`); joined by company and coordinates |

**Limits (FACT).** OSHA has no stable establishment ID, so matching is by name and address. NRC reports are initial,
unverified caller reports with no facility ID. PHMSA excludes in-plant refinery releases. CSB is a small sample (RR5
CSV).

### 48.6 Trade, waterways, rail and freight: Census, USITC, USACE, BTS/FHWA, STB, NOAA/BOEM, MARAD

| ID | Holds | Grain | Cadence · lag | From | Status | FORL use |
|---|---|---|---|---|---|---|
| `SRC:FED-15` | Census International Trade API (key mandatory since 2026-05-12): HS 2709/2710 by country and port or district | HS × country × port | monthly, ~35 days | 2013 (API) | active-redefined | product trade hindcasts; Contango |
| `SRC:FED-16`, `-17` | USA Trade Online (free login); USITC DataWeb | HS10 × country × port × state; HTS10 × district | monthly, ~35 days | 2002; 1989 | unverified rows | same; [U] |
| `SRC:FED-18`..`-20` | USACE waterborne commerce and principal ports; docks layer (successor to Master Docks Plus); lock data (LPMS) and link tonnages | port, waterway; dock; lock | annual (~12–20 months); continuous; near real time and annual | 1990s; current; 2000s | active | marine logistics priors; refinery docks (`UsaceNavUnit`) |
| `SRC:FED-21`..`-23` | FAF6 benchmark (released 2026-07-31, base 2022); Commodity Flow Survey 2022; NTAD petroleum layers | O-D × SCTG × mode; shipment; facility and link | 5-yearly plus annual estimates; 5-yearly; irregular | 1997; 1993 | FAF active-redefined; others active | regional freight priors; geometry |
| `SRC:FED-24` | STB Public Use Waybill Sample 2024 (posted 2026-04-30, 68 MB): STCC 1311 crude and 29 petroleum products, carloads, tons, BEA O-D, masked revenue | sampled waybill | annual, ~16 months | 1984 | active | crude-by-rail hindcast HC-06 |
| `SRC:FED-25` | **STB EP 724** rail service data: train speed, terminal dwell, cars online, unit-train metrics for crude and ethanol. Weekly Class I XLSX plus a consolidated "All Class I" workbook (through 2026-11-18), moving to the STB open-data portal | Class I railroad | weekly, ~1 week | 2014 | active-redefined; **consolidated spreadsheet ends 2026-12-31** | rail congestion signals; **WK0 corpus 10** |
| `SRC:FED-27` | MarineCadastre AIS: daily point CSV, 2024–2025 monthly GeoParquet tracks, transit counts | vessel position (MMSI) | annual release, ~4 months | 2009 | active; no live feed | marine hindcasts; no cargo grade (RR5 §10 limit 13) |
| `SRC:FED-28` | Jones Act fleet lists and waiver records (waiver episodes 2017, 2022) | vessel | periodic; ad hoc | 2000s | unknown (not verifiable in RR5's session) | transport control in the revealed-slate test (FE-33) [U] |

### 48.7 Weather, hazards, prices, labour, markets and corporate filings

| ID | Holds | Grain | Cadence · lag | From | FORL use |
|---|---|---|---|---|---|
| `SRC:FED-32`..`-34` | NOAA HURDAT2; Storm Events database; GHCN-Daily and degree days | storm × 6-hourly fix; event; station-day | annual reanalysis (~6–9 months); monthly refresh; daily | 1851; 1950; 1763 | exogenous paths for weather hindcasts (HC-02, -03, -10, -18, -19, -21) |
| `SRC:FED-35` | USGS sulfur (Mineral Commodity Summaries, Yearbook) | national, state | annual | 1900s | sulfur netback context |
| `SRC:FED-36` | BLS PPI: `PCU324110324110`, `WPUFD49207` (PPI-FG, the FERC index base) | index | monthly, ~2 weeks, revised at 4 months | 1985; 1926 | Contango deflators; FERC index check |
| `SRC:FED-37` | BLS CES (`CEU3232411001`), QCEW, OEWS for NAICS 324110 | industry × area | monthly; quarterly | 1990; 1975 | `forl-workforce` labour priors |
| `SRC:FED-38` | Federal Reserve G.17 industrial production and capacity utilization (via FRED, key; some series third-party restricted) | industry index | monthly | 1972 | context |
| `SRC:FED-39` | FHWA motor fuel by state | state | monthly, ~3–6 months | 1990s | demand calibration [U] |
| `SRC:FED-40` | CFTC Commitments of Traders, SODA API, contract codes `067651`, `111659`, `022651` | contract market × report date | weekly (Tuesday data, Friday release) | 1986; 2006 | Contango positioning context |
| `SRC:FED-41` | CME/NYMEX futures (CME restricts scraping and redistribution) | contract month | daily | 1983 | internal only (Tier C) [U] |
| `SRC:FED-42` | **SEC EDGAR**: `submissions`, `companyfacts`, `frames`, full-text search, nightly bulk. CIKs: MPC 0001510295, VLO 0001035002, PSX 0001534701, PBF 0001534504, DINO 0001915657, DK 0001694426, CVI 0001376139, PARR 0000821483, CLMT 0002013745, CVX 0000093410, XOM 0002115436 (ExxonMobil Holdings Corp, new) and 0000034088 | company (CIK) × filing | continuous, same day | 1993; XBRL 2009 | ownership by 8-K closing; disclosures as `Reported`; per-refinery data where issuers publish it |

**FACT (C014, PARTIALLY_SUPPORTED; E114 note).** Some issuers publish per-refinery quarterly data. Par Pacific's
Q4/FY2025 release gives throughput, yield slate, adjusted gross margin per barrel and production cost per barrel for
Hawaii, Montana, Washington and Wyoming. Valero gives throughput by region and opex per barrel. The E114 audit note that
no refiner publishes site-level data is therefore overbroad. Refinery throughput is mostly in filing text and exhibits,
not XBRL (RR5 CSV `SRC:FED-42`). EDGAR fair access requires a declared User-Agent and at most 10 requests a second
(memory, [U]).

### 48.8 EPA

EPA rows are "US federal work; public domain (17 USC 105)". FRS is the identity **hub** (E112).

| Family | IDs | Holds | Grain | Cadence · lag | From | Status | FORL use |
|---|---|---|---|---|---|---|---|
| Identity | `SRC:EPA-01`..`-03` | FRS national combined CSV (732 MB; weekly ECHO mirror), REST services, program-record tables (`frs.frs_program_facility`, `frs.frs_naics`): REGISTRY_ID (12 digits starting "110"), program acronym and ID, NAICS per program record, coordinates | facility × program interest | continuous | FRS 2000s | active | crosswalk hub (§50) |
| Compliance | `SRC:EPA-04`..`-09` | ECHO Exporter (392 MB, ~130 columns, one row per FRS registry), ICIS-Air (64 MB), ICIS-NPDES DMRs, RCRAInfo, FE&C cases, ECHO web services | facility; permit × outfall; case | weekly, ~1 week | 1970s–2014 by system | active | Gazette compliance history; screening; 534 active NAICS-324110 rows vs ~130 refineries (E112) |
| Emissions roll-up | `SRC:EPA-10` | ECHO combined air emissions (NEI, GHGRP, TRI, CAMD by facility-year) | facility × pollutant × year | weekly | ~2008 | active (inherits the GHGRP stop) | `forl-emissions` checks |
| GHGRP | `SRC:EPA-11`..`-14` | Subpart Y (129 NAICS-324110 facilities in RY2023), C (combustion by unit and fuel), P (hydrogen), **MM (CO₂ in products supplied: a strong annual throughput proxy, e.g. Wood River 47.09 Mt CO₂ in 2023)**; summary spreadsheets and parent-company file. Envirofacts tables need the schema prefix (`ghg.y_subpart_level_information`, `ghg.mm_subpart_level_information`, `ghg.p_subpart_level_info`, `ghg.pub_dim_facility`) | facility-year; unit × fuel | annual, ~18 months | RY2010 | **frozen at RY2023**; RY2024 unpublished (EIP FOIA, ~Mar 2026); RY2025 due 2027-03-10; reconsideration not final; D.C. Cir. No. 26-1096 | archetype calibration; crosswalk validation; `forl-emissions`; **WK0 corpus 2** |
| TRI | `SRC:EPA-15`, `-16` | Basic files (~100 fields): TRIFD (15 characters, e.g. 62084SHLLLRTE11), FRS ID, chemical, releases and transfers, production ratio | facility × chemical × year | annual | 1987 | latest RY2024 (2025_US returns 404); TRI Explorer offline | activity index; benzene and H₂S releases; **WK0 corpus 3** |
| NEI | `SRC:EPA-17`, `-18` | 2023 NEI facility-process by SCC (421 MB zip, July 2026; SMOKE flat file): EIS facility (e.g. 7940411), unit, process, SCC (e.g. 30600201 FCC), pollutant, stack parameters | emission unit × process × pollutant | triennial (2017, 2020, 2023), ~2.5–3 years | 1990s | active (2023 released) | archetype unit list (2023 vintage); **WK0 corpus 4** |
| Rule reports | `SRC:EPA-19`, `-20` | CEDRI/WebFIRE reports filtered by part 60/62/63 subpart (CC, UUU, Ja); refinery benzene fenceline (Method 325A/B): 2-week samples, rolling 26-period Δc vs the 9 µg/m³ action level | report × subpart; monitor × period | as submitted; quarterly (~2–5 months) | ~2012; 2018 Q1 | active | Gazette; event corroboration (not emissions mass) |
| Engineering | `SRC:EPA-21`, `-22` | **2011 Petroleum Refinery ICR**: Component 1 `.accdb` (59.5 MB; docket EPA-HQ-OAR-2010-0682-0075): unit ID and type, capacity and 2010 throughput, FCC feed and resid capacity, regenerator type, coke burn, coker capacity, heater MMBtu/hr, controls; Components 2–4 emissions, distillation feed analysis, source tests. Some fields CBI | refinery × process unit (CY2010) | one-time; collected 2011, posted 2016 | 2010 | archived (static) | archetype unit parameters (§51); **WK0 corpus 1** |
| Fuels | `SRC:EPA-23`..`-28` | EMTS RIN generation by D-code; RIN prices and volumes; SRE decisions (175 petitions from 38 refineries on 2025-08-22); RFS Set 2 RVOs (70% reallocation; eRINs removed); OTAQREG registrations; fuel trends | national; petition; company × facility | monthly; weekly; on decision | 2010; 2013 | active (dashboards, no REST API) | Gazette RFS arithmetic; forecast ledger (monthly RIN generation) |
| Markets and ambient | `SRC:EPA-29`, `-30` | CAMPD hourly CEMS (api.data.gov key; ~12 facilities tagged Petroleum Refinery in 2024, facility IDs 88xxxx); AQS ambient monitors | unit × hour; monitor × sample | quarterly submission of hourly values | 1995; 1957+ | active | observed activity for a handful of boilers |
| Risk and rules | `SRC:EPA-31`..`-35` | RMP plan data (Public Data Tool offline; OCA access limited by statute, CSISSFRRA); Envirofacts general API; National Petroleum Refinery Initiative settlements; regulations.gov dockets (key); GHGRP reconsideration tracker | facility × process; case; docket | varies | 1999; 2000 | RMP suspended | Gazette; IW-24 obligation register |

**Name collision.** `SRC:EPA-33` "NPRI" is EPA's National Petroleum Refinery Initiative, not Canada's National Pollutant
Release Inventory (`SRC:CA-23`). `forl-src` stores both under their `SRC:` IDs and never under the bare acronym.

### 48.9 US states and regional air districts

**Terms (FACT, RR5 CSV).** California's CEC rows are "CA public record; free; CEC asks citation incl. last-updated and
retrieval date". CARB and district rows say "public data; free". Most other state rows say "US state public record;
free; no explicit licence stated". Operator-run fenceline sites say "terms vary". RR5 records no public-domain or CC
BY terms for any of these rows, and a citation request is not a licence. Under the lead's ruling they are therefore
internal (TIER-C, `tu`) until counsel rules (OPEN-DATA-02, §49.3). FORL ingests them and, once a `UseGrant` with the
needed action (`Analyze` or `Fit`) is recorded for the row (§49.3, §49.8, §49.9), uses them internally: they feed
hindcasts, reliability priors, the crosswalk census and internal forecast questions. Without that grant a row is
quarantine-captured only {Fetch, Retain}, and an analysis read refuses 508 `use_grant_missing` (§49.3 rule 2; §49.8).
The CEC list `SRC:ST-03` is one such row: until its `Analyze` grant it is quarantine-only {Fetch, Retain} (§50.4), so
it is neither a census input nor a hindcast input (HC-27 stays `Pending`, BD-313). They reach a public product once a
row's terms are confirmed as public domain or CC BY. The first counsel read should cover TCEQ `SRC:ST-25`, CEC
`SRC:ST-01`/`-03`, SCAQMD `SRC:ST-21` and BAAQMD `SRC:ST-17`, because the unit-event monitor waits on them (§52.6).

| State or district | IDs | Holds | Grain | Cadence · latency | FORL use |
|---|---|---|---|---|---|
| California CEC | `SRC:ST-01`..`-09` | Weekly Fuels Watch: crude inputs, production, stocks by product, **statewide only since 2026** (PRC 25364), from 2005-01-07. SB 1322 / SB X1-2 margin tables, monthly from 2023-01. Refinery list (11 refineries, 1,338,171 b/d on 2026-07-08, Benicia and P66 LA removed). Crude supply sources (2025: 483.8 MMbbl). DPMO reports. Maximum-margin penalty deprioritised ≥ 5 years (2025-08-29). AB X2-1 maintenance and turnaround reports confidential, rulemaking at workshop stage (2026-11-09) | statewide; refinery list | weekly (~5 days); monthly (≤ 45 days); event | HC-27; forecast ledger; isolated-market hindcasts; census for the crosswalk (the refinery list `ST-03` feeds HC-27 and the census only once `Analyze` is granted, §50.4); **WK0 corpus 8** (historical north/south split) |
| CARB | `SRC:ST-10`..`-15` | LCFS dashboard and monthly credit transfer reports (PDF); certified pathways and carbon intensities; Cap-and-Invest (renamed) auctions and compliance data; MRR facility and entity emissions (to 2024) | program; pathway; facility (ARB ID) | monthly; quarterly; annual (~10–11 months) | Gazette credit costs; `forl-emissions` (MRR continues after GHGRP froze) |
| BAAQMD | `SRC:ST-17`..`-20` | Reg 12 Rule 11 daily per-flare vent-gas volumes and CH₄/NMHC/SO₂ (about 18 flares at 5 refineries), as graphs; Rule 12 causal reports; Rule 12-15 fenceline plans; plant-number-keyed inventories | flare × day; event; facility | monthly with a 90–120-day lag; ≤ 60 days; annual | upset fingerprints; IW-23 |
| SCAQMD | `SRC:ST-21`..`-24` | Rule 1118 FENS: flare events at 7 refineries, 3 H₂ plants and 1 sulfur plant (30 flares), planned ≥ 24 h ahead, unplanned within about an hour; quarterly and annual flare reports; Rule 1180 fenceline; FIND and AER | flare event; facility | near real time; quarterly; annual | near-real-time event stream; forecast ledger |
| Fenceline networks | `SRC:ST-16`, `-19`, `-23`, `-36` | Real-time community and fenceline monitors (minutes) in California and at Suncor Commerce City (HB21-1189) | monitor | minutes | corroboration only; never source attribution |
| Texas TCEQ | `SRC:ST-25`..`-28` | **Air Emission Event Reports**: incident number, RN, CN, event type, start and end, process unit, FIN, EPN, contaminant, estimated pounds, from 2003-01-31; search, Excel export, hourly RSS, **no bulk dump**. STARS point-source inventory by FIN/EPN/SCC (per-year XLSX, e.g. 2024 at 55 MB). Central Registry RN/CN. AutoGC hourly VOC | incident × unit × FIN/EPN; emission point; site | ~24 h initial report; annual (~13 months); hourly | the best public near-real-time unit-upset signal; Texas holds roughly 30% of US capacity (RR5 §1); IW-23; HC-10, -19; forecast ledger (30-day event counts) |
| Texas RRC | `SRC:ST-29` | Production Data Query, T-4 pipeline permits, GIS | lease, field, operator; pipeline | monthly (~2–3 months) | upstream context |
| Louisiana LDEQ | `SRC:ST-30`, `-31` | ERIC annual certified emissions; EDMS documents incl. unauthorized-discharge follow-up reports (written report due 7 days after) | facility (AI number) | annual; continuous | `forl-emissions`; event corroboration |
| Washington, Oregon | `SRC:ST-32`..`-35` | WA Clean Fuel Standard and CCA auctions; WA refinery price transparency (no enacted law, status unknown); OR Clean Fuels Program | program aggregate | monthly; quarterly | Gazette credit costs |
| Delaware, Michigan, Indiana, Illinois, Pennsylvania, New Jersey, Minnesota, others | `SRC:ST-37`..`-44` | DERNS release notifications; MiEnviro and MAERS; IDEM Virtual File Cabinet (BP Whiting); Illinois Document Explorer; PA AES/eFACTS; NJDEP DataMiner; MPCA point-source inventory; other refinery states (not checked, [U]) | facility documents and inventories | varies | state IDs for the crosswalk; IW-24 permit register |
| Tax and quality | `SRC:ST-45` | State motor-fuel tax gallons and fuel-quality surveys (not checked, [U]) | state | monthly | demand context |

### 48.10 Canada: federal (StatCan, CER, NRCan, ECCC)

**Terms (FACT).** StatCan rows carry the Statistics Canada Open Licence (free reuse including commercial, with
attribution). CER and ECCC rows carry the Open Government Licence – Canada (commercial reuse with attribution). CER's
Market Snapshots carry Crown copyright with reproduction permitted with attribution. NRCan's Energy Fact Book is Crown
copyright with non-commercial reproduction typical (terms unverified), and its price data come from Kalibrate (RR5 CSV).

| ID | Holds | Grain | Cadence · lag | From | Status | FORL use |
|---|---|---|---|---|---|---|
| `SRC:CA-01` | StatCan 25-10-0081-01 petroleum products supply and disposition: 31 products × 11 lines, incl. upgraders and terminals | province | monthly, ~2 months | 2019-01 | current (P0) | regional hindcasts and calibration |
| `SRC:CA-02` | StatCan 25-10-0063-01 crude oil and equivalent: input to refineries by crude type, refinery inventories | province | monthly, ~2 months | 2016-01 | current (P0) | Canadian slate prior |
| `SRC:CA-03` | Legacy tables 25-10-0041..0044 and 25-10-0014 | province | frozen | 1956-01 | discontinued (terminated) | history; **WK0 corpus 9** |
| `SRC:CA-04`..`-10` | Movements by mode and transporter inventories; retail prices; road-fuel sales; RESD and consolidated energy statistics; renewable-fuel plants; industry economics (GDP, ASM, 16-10-0109 utilization **delayed**); CIMT trade (HS 2709, 2710) | province; NAICS; HS | monthly to annual | 1979–2020 by table | current | hindcasts; context |
| `SRC:CA-11` | CER pipeline throughput and capacity (Guide BB): key point, direction, trade type, product, throughput, nameplate and available capacity, for Enbridge Mainline, Trans Mountain, Keystone, Cochin, Southern Lights, Line 9 and others | pipeline × key point | monthly (oil), released quarterly; ~2–3 months | 2006/2007 | active | egress constraints; HC-12, -22 |
| `SRC:CA-12` | Oil pipeline apportionment: original and accepted nominations, apportionment % | pipeline × key point | monthly, ~2 months | 2006-01 | active | DC-NOM priors; HC-12 |
| `SRC:CA-13` | **CER weekly refinery crude runs** and % of capacity | 3 regions | weekly (file updated monthly), ~5 weeks | 1990-01 | active | the Canadian counterpart of WPSR utilization; forecast ledger |
| `SRC:CA-14`..`-17` | Crude exports by destination and type, crude by rail, product exports; tolls; Pipeline Profiles and financials; incidents (2,039 records, INCyyyy-nnn) and conditions | crude type × destination (PADD); path × service; system; incident | monthly; as needed; quarterly | 1985–2015 by file | active | Contango; Netback; reliability |
| `SRC:CA-18`, `-19` | Canada's Energy Future 2026 (no refinery-runs file); Market Snapshots and *Canada's Pipeline System 2026* (16 operating refineries, up to 1.9 MMb/d) | scenario; narrative | irregular | — | active | context; roster cross-check |
| `SRC:CA-20` | NACEI North American refinery and upgrader capacity layer | facility | static | 2017-08 vintage | archived (frozen) | Canadian geometry baseline |
| `SRC:CA-21`, `-22` | NRCan Energy Fact Book (14 refineries at 1,837 kb/d plus 2 asphalt plants and 1 lube plant = 1,907 kb/d); daily retail and rack prices by city | facility counts; product × city | annual; daily (1 day) | — | active | roster cross-check once `Analyze` is granted (`CA-21` is quarantine-only until then, §50.4); rack-price context (internal) |
| `SRC:CA-23` | **NPRI** single-year facility data: NPRI ID, NAICS 324110, substance, releases by medium | facility × substance | annual, ~11 months (2025 data posted 2026-11-26) | 1993 | active | crosswalk; `forl-emissions` |
| `SRC:CA-24` | **GHGRP-Canada** facility emissions: G-number, "Facility NPRI ID", Business Number, DUNS, gases (20,685 rows; 18 NAICS-324110 facilities) | facility-year | annual, ~16 months (2024 posted 2026-05) | 2004 | active (continues after the US froze) | crosswalk (direct NPRI link); carbon cost |
| `SRC:CA-25`..`-27` | Clean Fuel Regulations credit market and Fuels Information Regulations; ECCC crude-oil property database (frozen 2021); OBPS (fuel charge $0 since 2025-04-01, OBPS continues) | national; sample; program | quarterly; static; annual | 2023; 1980s–2020; 2019 | active; CA-26 archived | Gazette; assay Layer A (CA-26 = `SRC:ASY-14`) |

### 48.11 Canada: provinces, industry and the roster

| Province or body | IDs | Holds | Grain · cadence | Terms | FORL use |
|---|---|---|---|---|---|
| Alberta AER | `SRC:CA-28`..`-31` | **ST39** mineable oil-sands plant statistics (oil sands mined, bitumen, SCO, diluent, coke, sulphur, electricity, inventories per plant) and ST53; ST3 monthly supply and disposition; ST98 outlook; ST60 batteries | plant monthly (~3 months; online 2017+); province | AER copyright plus disclaimer | the only public plant-level monthly upgrader series in North America; HC-08 |
| Petrinex (AB, SK) | `SRC:CA-32`, `-35` | Volumetric, facility infrastructure and licence data (AB + type + 7-digit facility IDs) | facility, well · monthly | non-commercial; commercial use needs consent | internal context only, under a non-commercial `UseGrant`; a commercial fit needs a recorded consent grant (§49.3; FE-37; EDR CD-03) |
| Government of Alberta | `SRC:CA-33`, `-34` | Bitumen Valuation Methodology inputs (WCS, diluent, transport, quality); TIER sector compliance | monthly; annual | OGL-Alberta | WCS valuation (Contango); Gazette |
| British Columbia | `SRC:CA-36`, `-37` | BC LCFS credit market; Burnaby permit and BC facility GHG reports (unverified) | monthly; annual | Crown (unverified); OGL-BC catalogue | Gazette |
| Ontario | `SRC:CA-38`, `-39` | EPS aggregated compliance; spills and ECAs | annual | OGL-Ontario | Gazette; reliability |
| Québec | `SRC:CA-40`, `-41` | RDOCECA GHG register with `NUM_SAGO` (Valero Lévis 52670411; Suncor Montréal 51474831); SPEDE/WCI auctions | establishment-year; quarterly | CC BY 4.0 | crosswalk; `forl-emissions`; Gazette |
| Atlantic boards | `SRC:CA-42`..`-44` | NB EUB, NS Energy Board (formerly UARB) and NL PUB weekly maximum prices | product × zone · weekly | Crown (unverified) | a hindcast target for the Irving Saint John supply region (RR5 §5) |
| crudemonitor.ca (CCQMP) | `SRC:CA-45` | Batch crude quality for 70 streams (63 crudes, 7 condensates) since 2005 (WCS from 2005-01): density, S, TAN, MCR, salt, metals, light ends, SimDist | batch, ~2–3 a month | **not open**: "commercial exploitation strictly forbidden"; free for personal or internal company use | assay Layer B: internal crude-quality drift |
| Canadian Fuels Association; CAPP | `SRC:CA-46`, `-47` | Refinery roster with company-published capacities (Nov 2025, 1,928 kb/d); CAPP forecast and refining decks | refinery · ~annual | copyright, no open licence | crosswalk census input (internal) once `Analyze` is granted; quarantine-only until then (§50.4) |

**Canadian roster (FACT, RR5 §5; CFA map, Nov 2025, kb/d).** AB: Strathcona (Imperial) 200, Edmonton (Suncor) 146,
Scotford (Shell) 114, Sturgeon (North West Redwater) 80, Lloydminster asphalt (Cenovus) 30. SK: Regina (Federated
Co-op) 130, Moose Jaw asphalt (Gibson) 22. BC: Burnaby (Sunoco LP) 55, Prince George (Tidewater) 12. ON: Sarnia
(Imperial) 121, Nanticoke (Imperial) 112, Corunna (Shell) 85, Sarnia (Suncor) 85, Mississauga lubricants (Petro-Canada
Lubricants) 16. QC: Jean-Gaulin, Lévis (Valero) 265, Montréal (Suncor) 137. NB: Saint John (Irving) 318. Total 1,928.

**The sources disagree (FACT).** NRCan gives 14 refineries at 1,837 kb/d plus 2 asphalt plants (54) and 1 lube plant
(16), for 17 facilities and 1,907 kb/d. Its Québec total is 372 against CFA's 402, and Saskatchewan 135 against 130.
CER gives 16 operating refineries and up to 1.9 MMb/d. Come By Chance (NL) is now Braya Renewable Fuels, a
renewable-diesel plant. The upgraders (CER Market Snapshot 2022, kb/d) are Suncor Upgraders 1 and 2 (357), Syncrude
Mildred Lake (350), Shell Scotford (320), CNRL Horizon (250), Lloydminster Bi-Provincial (81.5) and NewGrade Regina
(49), about 1,408 in total. ST39 still lists a Nexen Long Lake upgrader in 2026, which CER excluded after its 2016 fire.
**DESIGN.** FORL stores every capacity as a `DatedCapacityTuple` and never as one number (§50.2).

**Canadian gaps (FACT, RR5 §5).** No per-refinery runs. No Enbridge Mainline nomination detail beyond CER monthly
apportionment. Suppressed StatCan cells where a province has one or two refiners: NL and NB refinery gasoline production
in 25-10-0081, and Saskatchewan refinery input in 25-10-0063. Metro Vancouver and Ontario ECA unit-level permit data
was not verified.

### 48.12 US and Canadian grain summary: what is observable, at which level, how fast

| Level | Static or slowly changing (seed) | Periodic operating data (calibrate) | Events (hindcast and alerts) |
|---|---|---|---|
| Process unit | ICR 2010 `SRC:EPA-21`; NEI 2023 SCC `SRC:EPA-17`; TCEQ FIN/EPN `SRC:ST-26`; GHGRP C to 2023 `SRC:EPA-12`; EIA-860 generators `SRC:EIA-20` | CAMPD hourly CEMS for a handful of boilers `SRC:EPA-29`; BAAQMD daily per-flare volumes (90–120-day lag) `SRC:ST-17` | TCEQ (~24 h) `SRC:ST-25`; FENS (≤ 1 h unplanned) `SRC:ST-21`; BAAQMD causal reports (≤ 60 days) `SRC:ST-18`; CSB `SRC:FED-14` |
| Refinery or facility | EIA-820 `SRC:EIA-06`; FRS `SRC:EPA-01`; CEC list `SRC:ST-03`; CFA and NRCan rosters `SRC:CA-46`, `-21` | EIA-814 (monthly) `SRC:EIA-08`; EIA-923 CHP (monthly) `SRC:EIA-19`; AER ST39 (monthly) `SRC:CA-28`; PEMEX BDI `SRC:INT-01`; annual GHGRP, TRI, NPRI, MRR, RDOCECA | NRC (days) `SRC:FED-26`; Delaware DERNS `SRC:ST-37`; LDEQ EDMS `SRC:ST-31`; SEC 8-K `SRC:FED-42`; fenceline monitors (concentrations, not sources) |
| Region or market | PADD boundaries `SRC:EIA-26`; FAF6 `SRC:FED-21` | WPSR `SRC:EIA-03`; PSM `SRC:EIA-04`; CER weekly runs `SRC:CA-13`; StatCan `SRC:CA-01`, `-02`; Fuels Watch `SRC:ST-01`; JODI `SRC:INT-05` | weekly balances react within 1–2 reports |
| Corridor or logistics | FERC Form 6 and Page 700; PHMSA miles by OPID; USACE docks; CER key points | CER throughput and apportionment `SRC:CA-11`, `-12`; EIA PADD movements `SRC:EIA-13`; waterborne commerce; waybill; AIS | PHMSA and CER incidents `SRC:FED-09`, `SRC:CA-17` |
| Independent observation | OSM footprints and tanks `SRC:GEO-04`; HIFLD Aug-2025 snapshot `SRC:GEO-02` | Sentinel-5P NO₂/SO₂ monthly means `SRC:GEO-12` | VIIRS Nightfire `SRC:GEO-07`; FIRMS `SRC:GEO-09`; Sentinel-2 and Landsat SWIR (5–8 days) `SRC:GEO-10`, `-13`; EMIT and Carbon Mapper plumes `SRC:GEO-14`, `-15` |

Source: RR5 §4, with FORL source IDs. **DESIGN rule (RR5 §4; INV-DATA-04).** Store observed, reported and inferred
events in three separate classes and never merge them (§49.5).

### 48.13 Crude assays: an open Layer A and an internal Layer B

| Publisher | ID | Count | Licence (FACT, RR5 §6) | Class (FE-23) | FORL use |
|---|---|---|---|---|---|
| DOE SPR | `SRC:ASY-12` | 16 XLS (4 sites × sweet/sour + PIANO), 2021–2026 vintages | US federal work (licence wording from memory) | TIER-A | Layer A redistributable seed, after BD-375's P0 rights determination (§49.3 rule 2) |
| NOAA ADIOS | `SRC:ASY-13` | 1,460 records (1,079 crude, 53 condensate, 110 distillate, 66 resid, 49 refinery intermediate, 16 bitumen blend) | NOAA public domain; some records derive from ECCC (OGL) and ExxonMobil | TIER-A per record; ExxonMobil-derived records TIER-C | Layer A priors, filtered by per-record provenance |
| COA (US Bureau of Mines via NETL/OpenEI) | `SRC:ASY-15` | 9,076 analyses, 1920–1983 | CC BY 4.0 | TIER-B-attribution (DR-X1-17): publishable with the notice | property-distribution priors |
| ECCC | `SRC:ASY-14` (= `SRC:CA-26`) | 124 records, frozen 2021 | OGL-Canada | TIER-A | Canadian dilbit and heavy priors |
| ANP Brazil | `SRC:ASY-09` | ~79 streams (2026) | federal public document; attribute ANP (memory) | TIER-A [U] | redistributable seed with attribution |
| ExxonMobil, bp, Equinor | `SRC:ASY-01`..`-03` | 42 / 36 / 46 | all rights reserved / "informational only" / © Equinor, "guidance only" | `TierCInternalCalibrationOnly` | Layer B: never packed or redistributed (FE-23); enters an internal fit only under a `UseGrant` with `Fit` (§49.3; FE-37). Until written permission is recorded, quarantine capture only |
| TotalEnergies | `SRC:ASY-04` | 58 | **prohibits copying or redistribution, direct or derived** | `ReferenceOnlyNoDerivedFit` | reference only, never fitted (refusal 509); P2 |
| crudemonitor | `SRC:CA-45` | 70 streams, batch time series | non-commercial; internal use allowed | `TierCInternalCalibrationOnly` | Layer B variability calibration, only under a non-commercial `UseGrant` with `Fit` (§49.3) |
| Chevron, Shell, ConocoPhillips; PEMEX; ADNOC, Aramco | `SRC:ASY-05`, `-08`, `-07` | none public; press figures; headline specs only | — | none | gap; synthetic time-varying blends |

**DESIGN (RR5 §6, as amended by FE-09 and FE-23).** Layer A ships: an open assay core fitted to SPR, ADIOS (filtered),
ECCC and ANP. It predicts TBP yields and cut properties from API, S, TAN and origin family, with uncertainty, and
generates *named-synthetic* crudes ("USGC Medium Sour A"). COA enters Layer A fits, and any public product derived
from it carries the COA attribution notice (TIER-B-attribution; DR-X1-17 as ruled). A pack that bundles COA rows still
waits for OPEN-OWN-04, like every pack (FE-17). Layer B is never redistributed: it calibrates and scores Layer A, and
it enters internal fits only under an affirmative `UseGrant` that grants `Fit` for the tenant and purpose (FE-23;
FE-37; §49.3; EDR CD-03). "Internal only" is an output restriction, not a permission, so the M0 permission requests
below are on the path of any Layer B fit. Outside the quarantine store FORL keeps URLs, sample dates and hashes, never
the files; quarantine capture {`Fetch`, `Retain`} for rights review only is allowed (§49.3 rule 2), and those bytes are
never analysed or redistributed. Only aggregate error metrics and model outputs leave. B5's BET-WDG-06 target (< 5% cut-yield RMSE on held-out Tier-C assays) is a **TARGET**; it was
never measured. **Action at M0:** request written permission from Equinor and bp, and approach CCQMP/ITSC about a data
licence (RR5 §6).

### 48.14 Mexico and international context

| ID | Holds | Grain · cadence | Terms | FORL use |
|---|---|---|---|---|
| `SRC:INT-01` | PEMEX BDI: monthly runs by refinery (Cadereyta, Madero, Minatitlán, Salamanca, …), exports | refinery · monthly (~4–6 weeks) | pemex.com terms | the heavy-crude supplier side; Contango |
| `SRC:INT-02`, `-03` | SENER SIE (registration); CNH SIH (CNH abolished, portals down) | refinery, product; field | Mexican government public information | context; archive |
| `SRC:INT-04`..`-09` | IEA OMR and free datasets (mixed CC BY / CC BY-NC-SA / non-CC); JODI-Oil (M-2); OPEC annual and monthly; Baker Hughes rig count; Energy Institute Statistical Review | country · monthly to annual | mixed; mostly unverified reuse | global balance context |
| `SRC:INT-10` | Argus and Platts assessments; national-oil-company OSPs | grade · daily | proprietary; OSP facts from press usable as facts | Contango internal only |

### 48.15 Geospatial, satellite and grid

| ID | What it sees at a refinery | Resolution · revisit · latency | Terms | FORL use |
|---|---|---|---|---|
| `SRC:GEO-01`, `-02` | HIFLD Open refineries, POL terminals, pipelines; shut 2025-08-26; frozen copies at DataLumos, a Brown University Globus endpoint and HIFLD Next | point, line · frozen Aug 2025 | mostly public domain, check per layer | geometry baseline; **WK0 corpus 5** |
| `SRC:GEO-04` | OpenStreetMap refinery and tank footprints (Overpass, Geofabrik) | object · minutes | **ODbL 1.0** (share-alike on derived databases) | `forl-geo-sa` isolated store only |
| `SRC:GEO-05` | Global Energy Monitor oil infrastructure tracker | pipeline project · ~annual | CC BY unless noted, some BY-SA | logistics context |
| `SRC:GEO-07` | **VIIRS Nightfire** nightly hot sources (flares at a 1,600–2,000 K signature): temperature, radiant heat | ~750 m (memory) · nightly · ~next day | Data Use License since 2025-01-10; registration | best flare-activity signal; flares within ~1 km merge |
| `SRC:GEO-08` | VNF annual flare catalogue | flare site-year | CC BY-NC 4.0; **excludes refinery flares** (on request) | internal only |
| `SRC:GEO-09` | **NASA FIRMS** thermal anomalies (VIIRS 375 m on NOAA-20/21 only since SNPP ceased 2026-11-02; MODIS 1 km until Terra ends 2026-12-01) | pixel · NRT ≤ 3 h, RT ≤ 30 min | NASA open data, free map key | lowest-latency open signal; NRT does not label static industrial sources |
| `SRC:GEO-10`..`-14` | Sentinel-2 SWIR (20 m, ~5 days); Sentinel-1 SAR (tankers through cloud); Sentinel-5P NO₂/SO₂; Landsat 8/9 SWIR (30 m); NASA EMIT CH₄/CO₂ plumes (60 m, v2 2026-02-05) | as listed | Copernicus free, full and open; US public domain | event confirmation; logistics corroboration |
| `SRC:GEO-15`, `-16`, `-18` | Carbon Mapper plumes (non-commercial since 2026-01-13); MethaneSAT (lost 2025-06-20); PurpleAir (ToS, not open) | sparse; none; minutes | non-commercial; none; ToS | internal only; none; internal only |
| `SRC:GEO-19`..`-21` | EIA-930 hourly grid; ERCOT; CAISO, PJM, MISO | balancing area, node · hourly | public; ISO terms (memory) | separate grid failure from refinery failure in HC-19 |

**FACT (RR5 §7, §10 limit 14).** Satellites cannot measure throughput. They see heat and plumes at hundreds of metres,
depend on cloud and night, and now have fewer overpasses after the loss of S-NPP and Terra. **DESIGN (RR5 §7).**
`forl-geo-sa` builds an **independent activity index** per site at M2. It counts VNF detections and sums radiant heat
inside the FRS footprint, counts FIRMS NRT detections, and merges in the TCEQ, SCAQMD and NRC event streams. It is
calibrated on known outages in the hindcast library (Harvey, Uri, Benicia idling, the Phillips 66 LA closure) and
reported as an observation with stated detection limits, never as throughput. Under §49.3's monotone join an index
with any internal component (VIIRS Nightfire `GEO-07`, the state rows) is internal; the public index (forl-public
`geo-sa`) is computed from the publishable components only (FIRMS `GEO-09`, NRC `FED-26`, EMIT `GEO-14`) and lists
them, and the full index stays internal until OPEN-DATA-02 rules.

### 48.16 What no public source provides, and what FORL does about each

| # | Missing in public data (FACT, RR5 §10) | FORL handling (DESIGN) | Refusal or label |
|---|---|---|---|
| 1 | Per-refinery throughput, utilization or unit status in real time | archetype state is `ArchetypeSimulated`; proxies are `InferredFromAggregates` | 202 `not_observable_in_public_lane` in observed mode |
| 2 | Yields, slates, blend recipes, LP models, shadow prices | declared priors in `DeclaredAssumptions` (§51); PADD yields calibrate only | `gate_eligible_for_site_claim=false` |
| 3 | Domestic crude slates by refinery (EIA-814 is imports only, dated by customs entry, and not charge) | domestic crude and charge inferred jointly with inventories by the stock-and-flow observation model (§51.4; FE-37; EDR CD-01), with PSM `crq` and CER flows as aggregate constraints | `InferredFromAggregates` |
| 4 | Site tank inventories and working storage | tankage priors from stale EIA-830 vintages, flagged `Stale` | `KnowledgeState::Stale` |
| 5 | Transaction prices and differentials | EIA hubs internal (DR-08); Argus/Platts never ingested as bytes | 508 on promotion |
| 6 | Contracts (committed shipper volumes, supply, offtake, utilities, intermediation) | synthetic contracts in Netback; tariffs public | `Assumed` |
| 7 | Maintenance and turnarounds (CEC AB X2-1 data confidential) | reliability priors from TCEQ and PHMSA (IW-23) as `Reported`/`Transferred`, with exposure denominators; CSB for mechanisms and challenge generation only (FE-40; EDR C02) | never `Measured` |
| 8 | Engineering-grade pipeline GIS (NPMS restricted, HIFLD shut, Atlas withdrawn) | archives plus OSM in `forl-geo-sa` | ShareAlike isolation |
| 9 | Timely emissions inventories (GHGRP to RY2023, TRI to RY2024, NEI triennial) | Canada (GHGRP to 2024, NPRI to 2025), CARB MRR and RDOCECA continue | vintage-stamped |
| 10 | Product quality by refinery | specification-driven synthetic quality | `Assumed` |
| 11 | Free, redistributable assays for most traded grades | named-synthetic crudes from Layer A | 112 `bare_grade_name` |
| 12 | Cost structure by refinery | company-level SEC data only; site cost `Assumed` with bands | declared |
| 13 | Vessel movements with cargo | AIS annual without cargo grade | `InferredFromAggregates` |
| 14 | Satellite throughput | activity index with detection limits only | never throughput |

**DESIGN consequence (RR5 §10; C014).** Every synthetic refinery carries declared assumptions for yields, unit limits,
costs, contracts, tankage and crude slate. These are calibrated so that regional aggregates and observed events
reproduce, and never presented as facts about a real plant.

### 48.17 The disappearance register (E105; meta risk 8)

| Source | 2025–26 change (FACT, RR5 §1.1, verified 2026-11-27) | Consequence (DESIGN) | Archive |
|---|---|---|---|
| EPA GHGRP Y/P/MM/C | latest RY2023; RY2024 unpublished (EIP FOIA ~Mar 2026); RY2025 deadline 2027-03-10; reconsideration not final; D.C. Cir. No. 26-1096 | 2010–2023 is a closed calibration panel; continue from GHGRP-Canada, CARB MRR, RDOCECA | WK0-02 |
| EPA TRI | latest RY2024; no RY2025 preliminary set; TRI Explorer offline | annual release panel ends at 2024 | WK0-03 |
| EPA RMP | Public Data Tool offline (91 FR 8970); reading rooms or FOIA only | no offsite-consequence feed | — |
| HIFLD Open | shut 2025-08-26; frozen copies at DataLumos and HIFLD Next | official US geometry is archive-only; coordinates from FRS, GHGRP, TRI, EIA-860 | WK0-05 |
| EIA Energy Atlas | refinery, terminal, pipeline and SPR layers withdrawn (`499 Token Required`) | site coordinates from FRS and archives | WK0-05 |
| EIA-782A/B/C, EIA-821; NYMEX on EIA | discontinued (last data 2021–22); futures absent after 2024-04-05; WPSR spot and retail tables dropped | no public rack or wholesale series; futures need a separate legal source | WK0+ candidate: EIA-782A/B/C and EIA-821 only (§49.7); availability [U] |
| EIA-830 storage | standby since 2024-05 | tankage priors are stale | — |
| Census, DOL, Fed | keys mandatory (Census since 2026-05-12; DOL v4); Fed Data Download Program retiring 2027-03-31 / 2027-07-01 | key management in `forl-ingest` | — |
| DOE | SPR 273.5 MMbbl; NGSR sold; no hurricane SitReps after 2024 | recent hurricanes lack DOE trails | WK0-07 |
| STB | consolidated EP 724 spreadsheet ends **2026-12-31** | weekly rail series moves to a new portal | **WK0-10** |
| CSB | FY2026 ~$14M; FY2027 elimination proposed; board at 2 of 5 | the report pipeline may stop | **WK0-06** |
| California | Fuels Watch statewide only (PRC 25364); maximum-margin penalty deprioritised; AB X2-1 data confidential | the most observable state, less so than in 2025 | WK0-08 |
| Canada | legacy StatCan tables terminated; NACEI frozen at 2017; 16-10-0109 delayed; ECCC oil database frozen 2021 | use current tables; NACEI is a 2017 snapshot | WK0-09 |
| Mexico | CNH abolished (DOF 2024-12-20; CNE law DOF 2025-03-18) | heavy-crude supplier data from PEMEX BDI only | — |
| Satellites | VNF behind a licence since 2025-01-10; SNPP ceased 2026-11-02; Terra ends 2026-12-01; MethaneSAT lost; Carbon Mapper non-commercial | fewer overpasses; licence-gated flare data | — |

**DESIGN (meta risk 8).** Design M0 so that losing a source narrows the product without breaking it. Each consumer
declares which `SRC:` rows it needs and which it can lose. `forl-src` computes the **degradation set** of every product
when a row turns `Gone`, and a product with an essential row gone refuses with 506 (`input_missing_or_unreadable`,
reason `SourceGone`). It never falls back silently to an older vintage (INV-DATA-02).

### 48.18 Decision classes, seats and phases served by the public record

| Decision class (R1) | Seat | Public sources that inform it | Note |
|---|---|---|---|
| DC-CRUDE | CrudeTrader, Planner | EIA-814, PSM `crq`, Layer-A assays, CER apportionment, crudemonitor (internal) | the crude-valuation card (CVC, alias "D2", §52.2) |
| DC-FCST, DC-DQ | Planner, Controller | WPSR, PSM, CER runs, Fuels Watch, TCEQ, FIRMS; the crosswalk review queue | forecast ledger (§52.4); data quality stays in FORL's ledger (FE-13) |
| DC-NOM | Logistics | CER apportionment and throughput, FERC eTariff, PHMSA incidents | DC-NOM-AFFIDAVIT is never informed by public inference alone (FE-14) |
| DC-RIN-TRADE, DC-RIN-RETIRE | ProductMarketer, Controller | EMTS, RIN prices, SRE decisions, RVOs | Gazette arithmetic; no compliance claim |
| DC-ENV-REPORT | Hse, Controller | GHGRP, TRI, NEI, NPRI, MRR, CEDRI | `regulatory_compliance_claim=false` always |
| DC-CAT-TA, DC-DEFER | Reliability | TCEQ, BAAQMD, SCAQMD, OSHA, PHMSA base rates, each with its exposure denominator and reporting regime; CSB for mechanisms and challenge generation only, never a base rate (FE-40; EDR C02) | priors only (IW-23) |
| DC-CAPEX | CapitalAllocator | EIA-820 history, ICR, SEC filings, the crosswalk lifecycle | diligence only, `ArchetypeSimulated` |
| DC-SPOT, DC-HEDGE | CrudeTrader, ProductMarketer | EIA spot (internal), CFTC COT, RAC | EIA-derived factors internal (DR-08, FE-09) |

§49.10 gives phases per crate. The public record is calendar-bound: archive, forecast and blind-vintage work are exempt
from the WIP budget (FE-04).

## 49. Ingest, licence tiers, WK0 archival and vintages

### 49.1 Verdict

| Item | Decision | Label | Basis |
|---|---|---|---|
| Catalogue | One committed `SourceCatalogRow` per `SRC:<id>` in `registries/sources.toml`, with tier, right, obligations and classifier version; Appendix I counts are regenerated from it in CI | **DESIGN** | DR-X1-17; X1 L4 (B5's 205/22/15 is UNVERIFIABLE) |
| Rights model | Not a lattice: independent licence obligations plus tenant and wall *sets*, with monotone derivation and count/absence tests | **DESIGN** (binding) | FE-09; C051 (PARTIALLY_SUPPORTED); C091 (VERIFIED) |
| Two internal classes | `TierCInternalCalibrationOnly` is an output restriction: never packed or redistributed. It is not a permission, and a TIER-C row enters an internal fit only under an affirmative `UseGrant` that grants `Fit` for that tenant and purpose. `ReferenceOnlyNoDerivedFit` (e.g. `SRC:ASY-04`) is never fitted | **DESIGN** (binding) | FE-23; FE-37; EDR CD-03 |
| Use rights (FE-37) | Every action on public bytes (`Fetch`, `Retain`, `Analyze`, `Fit`, `RedistributeRaw`, `RedistributeDerived`) needs an affirmative, scoped `UseGrant`. Unknown terms permit only quarantine capture (`Fetch` and `Retain` into the quarantine store). Canonical home: §49.3 | **DESIGN** (binding) | FE-37; EDR CD-03; EDR-14 item 2 |
| Public promotion | Tier A; Tier B-attribution with its notices carried in the `RightsLabel`; Tier B-share-alike only into a product released under the same licence, otherwise internal. Rows with unverified terms (`tu`, including the state and district rows) stay internal until counsel (OPEN-DATA-02) | **DESIGN** (binding) | DR-X1-17; lead ruling on the scope of FE-09 |
| Market factors | Tier-A rights only for EIA-derived market factors and for Contango/M1 market acceptance. Factors calibrated from EIA price series stay internal | **DESIGN** (binding) | FE-09 as scoped (Codex FE F9); DR-08; OPEN-R1-08 |
| WK0 | Ten corpora to a named durable content-addressed store, BLAKE3 locators committed, before any M0 code. EP 724 before 2026-12-31 | **DESIGN** | meta PQ-5; B5 §4.2; DR-X1-18 |
| Vintages | Every observation carries a `QuadTemporalStamp`. A query at decision time *t* sees only an `ObservedPayload` whose availability interval ends at or before *t*, or it refuses with 510. A `ReconstructedLatest` value is admitted only to exploratory retrospective analysis and never to an as-known confirmation gate (§49.6) | **DESIGN** | INV-DATA-01; E024; FE-37; EDR CD-02 |
| M0 scope | M0-core (~10 families) is gated. M0-extended runs in parallel and is not gated | **DESIGN** | DR-X1-6 |
| M0 fidelity | G-M0-FIDELITY passes at ≥ 90% blind plus reader parity; 80–< 90% means repair and retest; < 80% or two reviewers finding no lift fires KILL-M0-1 | **DESIGN** (binding) | FE-04 |

### 49.2 The source catalogue

```rust
// forl-src (S1, WK0). One row per SRC:<id>; registries/sources.toml is the only writer.
pub struct SourceCatalogRow {
    source_id: SourceId,                 // "SRC:EIA-06"; strict string, never the bare R5 id (R1 §3.1)
    family: SourceFamily,                // Eia | FedOther | Epa | StateOrDistrict | Canada | Assay | Intl | Geo
    publisher: String,
    form_or_series: Option<String>,      // "EIA-820", "Subpart MM", "25-10-0081-01"
    grain: Grain,                        // Unit | Site | Company | Carrier | Operator | Padd | Province | Region
                                         // | National | Pixel | Sample | Document
    cadence: Cadence,                    // Weekly{weekday, time_utc} | Monthly | Annual{as_of} | Triennial | Event | Static
    publication_lag: LagDecl,            // nominal and upper bound; drives reconstructed availability (§49.6)
    history_start: Option<DateDecl>,
    access: AccessDecl,                  // route template, key requirement, rate limit, bot blocking, mirrors
    tier: LicenceTier,                   // A, B-attribution, B-share-alike, C, REF, D: lane routing only, never the whole rights state
    redistribution: RedistributionRight,
    obligations: BTreeSet<LicenceObligation>,
    terms_snapshot: Option<Digest32>,    // BLAKE3 of the terms page captured at WK0 or first fetch
    status_2026: SourceHealth,           // Active | ActiveRedefined | Delayed | Suspended | Discontinued | Archived
                                         // | Unknown | Gone{last_seen, mirror}
    verification: VerificationStamp,     // {verified_on: Option<Date>, method: ApiCall|FetchedPage|SearchSnippet|MemoryUnverified}
    priority: Priority,                  // P0 | P1 | P2 (RR5 §0)
    m0_core: bool,                       // DR-X1-6
    archive: Option<ArchiveSnapshotId>,  // WK0 corpus, if any
    licensed_standard: Option<LicensedStandardRef>,
    consumers: BTreeSet<ConsumerId>,     // XW AC AS HC FL GZ EM CT NB RL GS WF PP CVC CX (Appendix I legend)
    essential_for: BTreeSet<ProductId>,  // a Gone row degrades exactly these (§48.17)
    classifier: ClassifierVersion,       // "D10-v2"; a change bumps the version and re-runs G-DATA-RIGHTS-01
}
```

`registries/sources.toml` starts as a mechanical import of the RR5 CSV (242 rows; columns copied, never retyped).
The rights and consumer columns are D10-v2 (§49.3). A source with no catalogue row cannot be fetched: `forl-ingest` refuses
with 508 (`licence_taint`, reason `UncataloguedSource`; INV-DATA-06). The verification stamp is carried, not upgraded.
A ·U row stays `unverified` until `forl-ingest` fetches it live. At that point the row gets a new stamp with method
`api-call` or `fetched-page` and the fetch receipt digest. B5's OPEN-WDG-08 stands: the 11 unverified P1 rows
`SRC:FED-16`, `-39`, `-41`, `SRC:ST-06`, `-07`, `-20`, `-22`, `-24`, `-33`, `-37` and `SRC:GEO-20` stay out of M0
ingest until they are live-verified.

**Proposed catalogue additions (R2-agy_1-14, partly applied; DESIGN proposal, all [U]).** Part IV's OPEN-REG-01
asks Part VII to add RR5 rows for the sanctions lists, and INV-DATA-06 refuses any fetch without a catalogue row, so
these sources are blocked until they have one. They are **not** Appendix I rows and not in the 242-row counts:
Appendix I is a mechanical copy of the RR5 CSV, and a row enters only when the CSV gains it with a live-verified
route, terms page and cadence at WK0. Candidates, with the consumer that needs each:
- the US Treasury OFAC sanctions lists (SDN and consolidated) for INV-REG-04 screening and the CVC's
  ownership-licence-OFAC baseline (§52.2; consumers GZ, CVC);
- the Global Affairs Canada consolidated autonomous sanctions list for the Canadian screen (GZ);
- the eCFR point-in-time (versioner) service for 40 CFR Parts 60, 63, 70, 80, 98 and 1090, for Gazette's
  bitemporal `RuleEdition` dates (GZ);
- Argonne's GREET life-cycle carbon-intensity model, for 45Z and LCFS/CFR pathway inputs (GZ, EM), expected `tu`
  until its licence is read;
- the EIP FOIA RY2024 GHGRP package (P1 S1 G01-8), captured at WK0 inside WK0-02 as the quarantine-only sub-manifest
  `local:EIP-FOIA-RY2024` (obligation `tu`; `Fetch` and `Retain` only, §49.3 rule 2) and never ingested until its row
  exists (INV-DATA-06), for the GHGRP panel's RY2024 year (GZ, EM, AC). The next free EPA id is `SRC:EPA-36`
  (`SRC:EPA-35` is the GHGRP reconsideration row).
The reviewer proposed ids `SRC:FED-43`, `-44`, `-45` and `SRC:CA-48`; ids are assigned when the CSV rows are added,
and until then the OFAC baseline stays conditional exactly as §52.2 states.

**Further proposed additions (DR-G; `reviews/DR_GEMINI_REVIEW.md`; DESIGN proposal, all [U]).** Same rule: none is an
Appendix I row until the CSV gains it with a live-verified route, terms page and cadence, and unknown terms allow
quarantine capture only (`Fetch`, `Retain`; §49.3 rule 2):
- the Cato Institute Jones Act waiver tracker and Balsa Research's Jones Act Index and tanker tracker, for
  OPEN-CON-02 and HC-30 (consumers CT, GZ);
- the EPA national fuel-waiver pages and governors' letters (CAA §211(c)(4)(C)), for the waiver editions of §30.6 and
  HC-29 (GZ); check the tier against the existing EPA rows;
- DOE's SPR inventory-by-site and emergency-exchange pages, for HC-32, if the existing SPR rows do not already carry
  inventory by site (CX, GS);
- Crudemonitor's one-year-average assay pages for WCS, SSP, SYN and AWB, if the existing Canadian rows do not
  already carry them (AS, CVC);
- a public anchor for molten-sulfur and petcoke prices beyond USGS's annual summary, for §28.4's byproduct family; the
  monthly series named in the report (Tampa sulfur, USGC calcined coke) are paid feeds, so absent a public series the
  monthly path stays `Elicited` (CT).
One cadence note on an existing row: TCEQ's emission-event feed (`SRC:ST-25`) is reported to update hourly within the
24-hour initial-report rule [U], so the cadence watchdog (G-DATA-CADENCE-01) polls it hourly once its terms are
cleared, and its latency entry in §48 distinguishes the feed's update interval from the reporting deadline.

### 49.3 Rights: obligations, tenants and walls, not a ladder

**Why not a ladder (FE-09; C051).** Mining's single chain Public < Internal < Venture < Mnpi cannot represent licences.
Licences are several independent obligations:
- attribution (COA, CC BY);
- non-commercial use (crudemonitor);
- internal only (Equinor, ExxonMobil and bp libraries);
- no derived redistribution (TotalEnergies);
- share-alike (OSM, some IEA data).

Share-alike can make a combination **unpublishable**, not merely more restricted, and licences have no
disclosure-driven de-taint. A linear taint order also cannot assign a mixed-tenant result to either tenant (FE-09).

```rust
// forl-src (S1). LicenceTier routes a row to a lane; RightsLabel (type in forl-types, S0; single home §28.10) is what
// every derived artifact in every layer carries. LicenceObligation's single home is here: forl-src keeps the full
// records (keyed by the LicenceObligationId a label carries), the catalogue and the obligation-aware derivation
// (lead ruling, R1). The FE-23 classes are LicenceTier values; in a label they appear as
// obligations: a REF row carries NoFit, a TIER-C row (and anything fitted from it, rule 2) NoRawRedistribution and
// NoDerivedRedistribution.
pub enum LicenceTier { TierA, TierBAttribution, TierBShareAlike, TierCInternalCalibrationOnly,
    ReferenceOnlyNoDerivedFit, TierD }                                       // DR-X1-17 split; FE-23 classes
pub enum RedistributionRight { RedistributableWithAttribution, FetchAtRunOnlyNoBundle, ShareAlikeIsolatedStore,
    InternalMetricsOnlyNoBytes, ReferenceOnlyNoDerivedFit, PrivateNoEgress }                            // R1 §4.6
pub enum LicenceObligation {                    // one record per LicenceObligationId (forl-types)
    Attribution(NoticeId), ShareAlike(LicenceId), NonCommercial, NoRawRedistribution, NoDerivedRedistribution,
    NoFit, ThirdPartyValues(OwnerId), CopyrightNoOpenLicence, TermsUnverified, StatutoryAccessLimit(StatuteRef),
    KeyRequired(KeyRef),
}
// `RightsLabel` has one definition: §28.10 (Part IV; FE-09: sets, not a linear lattice; D7's name and fields
// `tenants`, `walls`, `licences`). Part VII does not re-declare it. Part VII extends it with one field, carried in
// §28.10's struct:
//     sources: BTreeSet<SourceId>,   // provenance: notices, count tests, takedown scope
// Fenceline reading of Part IV's fields: CompetitorSensitive(tenant) is a `tenants` member, not a level; Mnpi(wall)
// is a `walls` member; `licences` take the union under derivation (INV-DATA-07).
// forl-src's extension trait over forl-types::RightsLabel (Rust keeps inherent impls in the defining crate, so the
// struct carries only the catalogue-free `union`, §28.10); §47.2 and Part VIII refer here.
pub trait RightsOps {
    /// Monotone: every obligation, tenant and wall of every input survives (INV-DATA-07).
    fn derive(kind: DerivationKind, inputs: &[&RightsLabel]) -> Result<RightsLabel, Refusal>;
    /// Confidentiality (R1 §4.6) is a *view* computed from tenants and walls, never stored separately.
    fn confidentiality_view(&self) -> Confidentiality;
    /// S0 arguments only (§60.2: no K or V type in an S1 signature). `LaneTag` is the S0 tag of the claim's lanes and
    /// whether the product presents them as observed; `GuardCheck` is an S0 trait. The K and V owners adapt:
    /// forl-claim maps `EvidenceLane` to `LaneTag`, and forl-public's `PublicationGuard` implements `GuardCheck`.
    fn publishable_public(&self, lane: LaneTag, guard: &dyn GuardCheck) -> Verdict;   // §49.3, §52.5
}
impl RightsOps for RightsLabel { /* resolves each LicenceObligationId against the forl-src catalogue */ }
```

**Derivation rules (DESIGN).**
1. `kind = Fit` with any input carrying `NoFit` refuses with 509 (`derived_redistribution_prohibited`). This is the
   `SRC:ASY-04` case: reference only, never fitted (FE-23).
2. A `TierCInternalCalibrationOnly` input may enter an internal fit only when an affirmative `UseGrant` grants
   `Fit` for that tenant, source, vintage and purpose (FE-37; below). The tier is an output restriction and never a
   permission. The fitted parameters inherit `NoRawRedistribution` and `NoDerivedRedistribution`. They are therefore
   internal (DR-08 for EIA-derived factors) and never enter a pack (508 on packing). Without the grant, the fit
   refuses (§60.9 key `use_grant_missing` or `use_action_not_granted`, 508 subcases).
3. `ShareAlike(L)` combined with `ShareAlike(L′ ≠ L)`, `NoRawRedistribution`, `NonCommercial`, `ThirdPartyValues` or
   `CopyrightNoOpenLicence` makes the result **Unpublishable**. Publication of an Unpublishable artifact refuses with
   508. OSM-derived databases therefore live only in `forl-geo-sa`'s isolated store (`ShareAlikeIsolatedStore`), unless
   the product is itself released under ODbL (rule 5).
4. Two or more tenants make the result egress-free: no tenant may see it. It can be used only under a counsel-approved
   policy object (C091 (iii)).
5. **Public promotion (DR-X1-17, as ruled by the lead).** `publishable_public` requires:
   - every source is `TierA` or `TierBAttribution`, or is `TierBShareAlike` with licence *L* and the product itself is
     released under *L*;
   - the licences are a subset of {`Attribution`, `KeyRequired`, and `ShareAlike(L)` in that last case}. Anything
     carrying `TermsUnverified`, `NonCommercial`, `ThirdPartyValues`, `CopyrightNoOpenLicence`,
     `StatutoryAccessLimit`, `NoRawRedistribution` or `NoDerivedRedistribution` stays internal;
   - every `Attribution(NoticeId)` in the label is rendered on the product, in the publisher's requested form (for
     example the CEC's last-updated and retrieval dates, once its rows are cleared);
   - there are no tenants and no walls;
   - the lane is not `ArchetypeSimulated` presented as observed;
   - the publication guard passes (§52.5);
   - every input has a `UseGrant` that grants `RedistributeDerived` (or `RedistributeRaw` for raw bytes) for the
     product's purpose and territory (FE-37; EDR-14 item 2). Rule 5 decides what a label lets out, and the grant
     decides whether the action is permitted at all.
6. **Market factors (FE-09, scoped).** Tier-A rights only apply to EIA-derived market factors and to Contango/M1
   market acceptance. Market factors calibrated from any EIA price series are internal at M1 whatever their tier
   (DR-08; DR-X6-5), and a Contango M1 acceptance run admits Tier-A inputs only. DR-X6-5's cheapest test (read the EIA
   spot table footnote or the API v2 metadata for `RWTC`) is the counsel input. OPEN-R1-08's stricter default
   (EIA-derived factors are TIER-C) wins until then. Public market-factor promotion uses Tier-A rights only; every
   other public product follows rule 5; and every fit or publication of a factor also needs its `UseGrant`
   (EDR-14 item 2; §28.4 consumes this).

**The committed tier column (D10-v2; Appendix I).** The classifier reads `licence_terms` in the RR5 CSV and applies
fail-closed rules:
- US federal public domain, StatCan Open Licence, OGL-Canada, OGL-Alberta, OGL-Ontario and Copernicus become TIER-A,
  carrying `Attribution` where the licence requires it (RR5 §11.4).
- Attribution-only terms become **TIER-B-attribution** `RedistributableWithAttribution` (DR-X1-17). These are CC BY 4.0
  (COA `SRC:ASY-15`; Québec `SRC:CA-40`, `-41`; GEM `SRC:GEO-05`) and the CER's "Crown copyright; reproduction permitted
  with attribution" (`SRC:CA-19`). They are publishable in FORL public products, with the attribution carried as an
  obligation in the `RightsLabel`. GEM also carries `tu`: its tracker says "CC BY 4.0 unless noted (some CC BY-SA)"
  but the page footer says "All Rights Reserved", so each download file's own licence decides (OPEN-DATA-01).
- ODbL (`SRC:GEO-04`) becomes **TIER-B-share-alike** `ShareAlikeIsolatedStore`. It is publishable only in a derived
  product released under ODbL; otherwise it is internal, in `forl-geo-sa`'s isolated store.
- Everything else that is not open becomes `TierCInternalCalibrationOnly`. That is an output restriction: the row is
  never packed or redistributed (FE-23). It grants nothing (FE-37; EDR CD-03). Whether a row may be fetched, retained,
  analysed or fitted is decided per action by its recorded `UseGrant`s (below). A row with unknown terms, or with
  known terms that grant no affirmative use, gets only the quarantine-capture grant (`Fetch` and `Retain`). This
  covers:
  - third-party values on a federal page (EIA spot, futures and Henry Hub `SRC:EIA-15`, `-16`, `-28`);
  - copyright with no open licence (AER `SRC:CA-28`..`-31`; ECCC OBPS `SRC:CA-27`; CFA and CAPP; OPEC);
  - restrictive or unverified terms (VNF's data use licence; NPMS GIS; RMP's statutory OCA limit; PEMEX, SENER, CNH,
    JODI, Baker Hughes, the Energy Institute, ERCOT and the ISOs);
  - **state and district rows** (below);
  - vendor assays, crudemonitor, Petrinex, CME, Argus/Platts, non-commercial satellite products and PurpleAir.
- `SRC:ASY-04` becomes `ReferenceOnlyNoDerivedFit`.

**State and district rows (lead ruling; OPEN-DATA-02).** A row whose terms are unknown defaults to internal until
counsel rules. A row whose terms are known to be public domain or CC BY is not blocked. RR5 records neither for any of
the 45 state and district rows: the CEC says "CA public record; free; CEC asks citation", CARB and the districts say
"public data; free", and the rest say "no explicit licence stated". All 45 are therefore TIER-C with `tu`. A citation
request is not a licence. As soon as counsel or a captured terms page shows a row is public domain or CC BY, that row
moves to TIER-A or TIER-B-attribution, the classifier version bumps, and G-DATA-RIGHTS-01 re-runs.

**D10-v1 → D10-v2.** The change follows the lead's ruling that FE-09's Tier-A-only rule covers market factors only.
- The five former TIER-B rows with attribution-only terms become B-attribution: the four CC BY rows, and `SRC:CA-19`,
  whose `tu` is dropped because the CER terms are recorded on a fetched page.
- `SRC:GEO-04` becomes B-share-alike.
- The other 69 former TIER-B rows become TIER-C. Each keeps its right, normally `FetchAtRunOnlyNoBundle`.
- `SRC:EPA-31`'s obligation becomes `StatutoryAccessLimit` (`sl`) in place of `cp`.

| Count (D10-v2) | TIER-A | TIER-B-attribution | TIER-B-share-alike | TIER-C | REF | none (no data) | Terms unverified (`tu`) |
|---|---|---|---|---|---|---|---|
| All 242 rows | 142 | 5 | 1 | 88 | 1 | 5 | 72 |
| 36 P0 rows | 26 | 0 | 0 | 10 | 0 | 0 | — |

**Comparison (FACT about the sources).** B5 reported 205/22/15. That figure is UNVERIFIABLE: no tier column existed
and the classifier was not saved (X1 L4). X1's keyword pass gave 169/59/14. The difference from D10-v2 is mostly the
45 state and district rows: B5 put the CA and TX records in Tier A, while D10-v2 holds them internal until counsel rules.
The ten P0 TIER-C rows are:
- `SRC:EIA-15` (third-party values);
- `SRC:ST-01`, `-02`, `-11`, `-25` (state records, terms unknown);
- `SRC:CA-28` (AER copyright);
- `SRC:GEO-07` (VNF data use licence);
- `SRC:CA-45`, `SRC:ASY-01` and `SRC:ASY-03` (Tier C in B5 as well).

**Lanes (R1 §4.6; B5 §4.1 amended).**

| Lane | Rights admitted | Permitted use | Wall |
|---|---|---|---|
| LANE-PUB-A | TIER-A | redistributable packs, Layer-A assays, fixtures, public products (with notices); the only lane for Contango/M1 market acceptance (FE-09) | publication guard (§52.5) |
| LANE-PUB-B | TIER-B in two halves: B-attribution (`RedistributableWithAttribution`) and B-share-alike (`ShareAlikeIsolatedStore`) | B-attribution: public products with the notice rendered, plus internal fits. B-share-alike: the isolated store, internal fits, and public products only under the same licence | 508 on a missing notice or a share-alike mix (derivation rule 3); packs wait for OPEN-OWN-04 |
| LANE-CAL-C | `TierCInternalCalibrationOnly` (incl. unknown-terms rows, `tu`); `ReferenceOnlyNoDerivedFit` | internal fits (TIER-C) only under a `UseGrant` with `Fit` for the tenant and purpose; quarantine capture only for `tu` rows and rows without a grant; fetch at run (`FetchAtRunOnlyNoBundle`) where the terms allow; reference reading (REF); only aggregate error metrics and URL+hash locators leave | 508 on packing or publication; 509 on fitting REF |
| LANE-SYNTH | synthetic truth | gym, CI, fixtures; always `lane=synthetic`, `gate_eligible_for_real_site=false` | 314 on sealed truth access |
| LANE-PILOT | TIER-D (M2+), incl. user-supplied licensed tables (API MPMS 11.1, API 581, ASTM D2270/D4737) | air-gapped on-premises only | `PrivateNoEgress`; licensed standards never bundled (OPEN-OWN-04) |

**Owner ruling (OPEN-OWN-04, U12; a durable-output blocker per FE-17).** Default: Tier B is fetched at run time,
Tier C is internal, open equations ship with user-table hooks, and derived parameters stay internal (DR-08). Part VII reads
"fetched at run time" as applying to raw Tier-B bytes in shipped packs and fixtures. Before the ruling, no pack that
bundles Tier-B bytes and nothing derived from a TIER-C row ships. Public products built from TIER-A and
TIER-B-attribution rows (with notices), and from B-share-alike rows only under the same licence, do ship under the
lead's ruling on DR-X1-17.

**Affirmative use grants (DESIGN; FE-37; canonical home of `UseGrant` and `UseAction`; EDR CD-03).**

*Why a restriction is not a permission.* "We will not redistribute it" grants no right to use, store, fit or use
commercially. Petrinex is the plan's own example. §48.11 records its terms as non-commercial, with commercial use
needing consent (the review's source for those terms is
[Petrinex, Terms of Use](https://www.petrinex.ca/terms); EDR CD-03). Under such terms an internal calibration used
commercially breaches the restriction even though no bytes leave the tenant. Five things are different dimensions,
and FORL keeps them apart:

- statutory access limits;
- contractual use restrictions;
- copyright;
- share-alike;
- tenant confidentiality.

The monotone `RightsLabel` (§28.10) stays the output restriction. The permission is a separate, affirmative,
scoped record.

```rust
// forl-src (S1). One decision per action; the RightsLabel says what may leave, the UseGrant whether the act is allowed.
pub enum UseAction { Fetch, Retain, Analyze, Fit, RedistributeRaw, RedistributeDerived }
pub enum UsePurpose { Commercial, NonCommercial, Research, Regulatory }
pub enum GrantBasis { PublicDomain(StatuteRef), OpenLicence(LicenceId), PublishedTerms { snapshot: Digest32 },
    Contract(Digest32), WrittenConsent(Digest32), CounselOpinion(Digest32), QuarantineCapture }
pub struct ArtifactScope { series: BTreeSet<SeriesId>, vintages: VintageRange,
    artifact_type: ArtifactType /* Bytes | Compilation | FactTuple: the legal object the grant covers */ }
pub struct UseGrant { id: UseGrantId, grantee: TenantId, source: SourceId, scope: ArtifactScope,
    actions: BTreeSet<UseAction>, purposes: BTreeSet<UsePurpose>, valid: (UtcInstant, Option<UtcInstant>),
    territory: TerritorySet, conditions: BTreeSet<LicenceObligationId>, basis: GrantBasis,
    evidence: Vec<Digest32>, revocability: Revocability /* Irrevocable | RevocableOnNotice | AtWill */ }
pub enum UseDecision { Permit { grant: UseGrantId, output: RightsLabel /* conditions joined, INV-DATA-07 */ },
    Refuse { key: RefusalKey } }
fn use_decision(grants: &[UseGrant], tenant: TenantId, src: SourceId, v: VintageId, a: UseAction,
    p: UsePurpose, at: UtcInstant) -> UseDecision;
```

1. **Per action.** Every fetch, retain, analysis, fit and redistribution calls `use_decision`. If no grant covers
   the tenant, source and vintage, it refuses (§60.9 key `use_grant_missing`). If a grant exists but lacks the
   action or the purpose, or the act falls outside its interval or territory, it refuses (§60.9 key
   `use_action_not_granted`). Both keys are 508 subcases.
2. **Quarantine capture is the default.** A row carrying `TermsUnverified`, or whose captured terms grant nothing
   affirmative, gets exactly one grant: basis `QuarantineCapture`, actions {`Fetch`, `Retain`}. The bytes go only to
   the quarantine store (WK0 preservation and rights review), and only the rights-review role reads them: the grant's
   `grantee` is the quarantine store's rights-review principal, never an analysis tenant. Any other tenant's `Analyze`
   or `Fit` on the row therefore refuses `use_grant_missing` (rule 1; §49.8), and the rights-review principal's own
   `Analyze` or `Fit` refuses `use_action_not_granted`. `Analyze` and `Fit` wait for a recorded grant. This rule now
   covers the 72 `tu` rows, including the 45 state and district rows of OPEN-DATA-02.
   - *P0 rights determination (lead ruling at EDR close; OPEN-DATA-02; EDR CD-03).* Five P0 rows carry unknown
     terms: `SRC:ST-01`, `-02`, `-11`, `-25` and the Layer-A assay row `SRC:ASY-12`. A WK0 bead, "P0 rights
     determination (OPEN-DATA-02)" (BD-375), decides each row by recording either a `UseGrant` from evidence (rule 3)
     or a statutory basis, such as US federal public domain under 17 U.S.C. §105 (`GrantBasis::PublicDomain`). WK0
     archival is unaffected, because the quarantine grant already covers `Fetch` and `Retain`. Until a row is
     determined, every M0 consumer of it uses its declared fallback and never analyzes or fits that row.
3. **Grants come only from evidence.** The classifier writes standing grants from the following bases:
   - *Public domain and open licences:* all six actions, every purpose and every tenant, carrying the licence's
     conditions (`Attribution`, `ShareAlike(L)`).
   - *A captured terms page:* exactly the actions and purposes the page permits. For Petrinex that is `Fetch`,
     `Retain`, `Analyze` and `Fit` for `NonCommercial` and `Research`. A commercial use needs a `WrittenConsent`
     grant.
   - *A contract, a written consent or a counsel opinion:* exactly what that document grants, to the tenant it
     names. A grant for one tenant is never borrowed by another, and a multi-tenant derivation needs every tenant's
     grant.
4. **A restriction stays a restriction.** `TierCInternalCalibrationOnly`, `NoRawRedistribution` and an
   `InternalOnly` view are output restrictions on what a permitted act may emit. A `Permit` returns that output label,
   and a non-commercial grant permits a fit only for a qualifying purpose.
5. **Facts are not tainted wholesale.** A grant records its legal basis and the artifact type it covers. Whether a
   given factual tuple is unprotected in a jurisdiction is a counsel ruling **[U]**. Counsel can record a `FactTuple`
   grant without weakening the byte-level label's monotonicity (INV-DATA-07).
6. **Revocation needs a legal basis.** A changed terms page (514 `source_terms_changed`) has three effects:
   - it suspends new grants derived from `PublishedTerms`;
   - it opens a rights review;
   - it leaves `Irrevocable`, `Contract` and `WrittenConsent` grants standing until a recorded legal basis revokes
     them.

   A footer change never retroactively revokes a valid irrevocable grant.

*Fixtures (G-DATA-RIGHTS-01 (i), §49.8).*

- The same Petrinex input passes an authorized non-commercial analysis and refuses a commercial fit with
  `use_action_not_granted`. An explicit commercial `WrittenConsent` grant then admits the fit.
- A source that allows reading but forbids model training does not inherit `Fit`.
- A grant for tenant A refuses for tenant B.
- A footer change leaves an irrevocable grant standing.
- A `tu` row admits only `Fetch` and `Retain`.
- *Honest control:* a TIER-A federal row permits all six actions with no refusal.

### 49.4 The ingest pipeline

```rust
// forl-ingest (V, M0). Bytes in, typed observations out; S0 code never touches the network (FE-02).
// Public data lives on TimeAxis::Utc, so every instant below is a UtcInstant (§57.4; §9.1; R5-cc_J2-01).
pub struct FetchReceipt { source_id: SourceId, route: String, fetched_utc: UtcInstant,
    http_status: u16, byte_len: u64, bytes: Digest32, mirror: Option<MirrorId>, key_ref: Option<KeyRef>,
    terms_snapshot: Digest32 }
pub struct Vintage { vintage_id: VintageId, source_id: SourceId,
    release_label: String,             // identity of the release that contains these exact bytes (§49.6)
    available_at: UtcInstant, availability_basis: AvailabilityBasis, // PublisherTimestamp | ReleaseCalendar
                                                                   // | FirstFetch | Reconstructed{lag_upper}
    receipts: Vec<Digest32>,           // fetch receipts plus the release-to-payload evidence (§49.6)
    parser: ParserId /* name@semver + commit */, supersedes: Option<VintageId>,
    payload: PayloadKind,              // ObservedPayload | ReconstructedLatest (FE-37; §49.6; EDR CD-02)
    availability: AvailabilityInterval /* [earliest, latest] with its basis; available_at == latest (§49.6) */ }
pub struct PublicObservation { source_id: SourceId, vintage: VintageId, stamp: QuadTemporalStamp<UtcInstant>,
    subject: SubjectRef,               // SiteUid | UnitId | LegalEntityId | Padd | Province | Region | Corridor | Pixel
    key: PropKey, value: KnowledgeState, lane: EvidenceLane, // K0 forl-claim's KnowledgeState (§24.4; lead ruling R4-9)
    event_class: Option<EventObservationClass>, evidence: EvidenceClass, rights: RightsLabel }
// A public observation is never `Pending`: that variant's `expected_at` is world time, and an unreleased vintage is
// not visible at all (510). The expected next release is `IngestSchedule.expected_next_utc` (R5-agy_1-03).
pub struct IngestSchedule { source_id: SourceId, cadence: Cadence /* from the catalogue row */,
    calendar: CalendarId,               // US and Canadian federal holidays, registries/calendars.toml (R2)
    expected_next_utc: UtcInstant, grace_window: SimDurationNs, health: SourceHealth /* §49.2 */ }
```

**Steps (DESIGN).**
1. **Fetch** through the route in `AccessDecl`, with the key from `forl-ingest`'s key store. Keys or registrations are
   needed for EIA, Census, DOL API v4, BLS v2, FRED, api.data.gov (CAMPD), regulations.gov, NASA FIRMS plus Earthdata,
   VNF, Copernicus Data Space, USA Trade Online and USITC DataWeb (RR5 §11.5).
2. **Mirror on block.** ferc.gov, phmsa.dot.gov, osha.gov, bts.gov, highways.dot.gov and opec.org block automated
   clients (RR5 §0). `forl-ingest` uses the official mirror, open-data portal, API or a third-party mirror such as PUDL
   or Zenodo. It records `mirror` in the receipt, and the mirror's own terms join the `RightsLabel`: PUDL outputs carry
   `Attribution` (CC-BY-4.0, "check").
3. **Parse** with a schema-versioned parser. Unknown or missing columns refuse with 902 (`input_schema_unsupported`,
   exit 5). There is no silent fallback (INV-DATA-02).
4. **Strict-string identifiers.** FRS REGISTRY_ID, CIK, OPID, NPDES, GHGRP and NPRI IDs parse from text cells only. A
   cell that holds `1.10041E+11`, a float, or an ID that lost its leading zeros refuses with 511
   (`identifier_not_strict_string`, exit 5; R1 §4.1). Excel exports are re-read from the original CSV or XML where one
   exists.
5. **Stamp and lane.** Every value gets a `QuadTemporalStamp`, a lane, an event class where applicable, an evidence
   class and the row's `RightsLabel`.
6. **Store** in `forl-store`'s append-only CAS. A tampered blob refuses with 505 (exit 8). A missing registered blob
   refuses with 506 (exit 5). Wrong catalogue, wrong digest and missing input are distinct codes, and the
   catalogue-changed refusal FE-06 adds (915 `forl_catalogue_changed`, exit 6, Part IX: the request names a source
   catalogue or matdb manifest other than the admitted one) is distinct from 502 (`stale_anchor`). A changed terms
   page is not 915: it is 514 `source_terms_changed` (Rights, exit 7, `forl-src`; new, §49.9).
7. **Watch the cadence (R2-agy_1-16).** Each catalogued row has an `IngestSchedule` derived from its cadence,
   publication lag and holiday calendar. A release that arrives within `grace_window` of its holiday-adjusted
   expected time is on time (WPSR moves from Wednesday after a federal holiday, §49.6). A transient HTTP failure is
   retried and logged, not a health change. A release missing past `grace_window` sets the row's `SourceHealth` to
   `Delayed`, tags the series that depend on it `Stale` in `KnowledgeState`, and raises a wake or sitrep delta for
   their consumers. A `Gone` row computes its degradation set (§48.17). This is how a silent stop, such as GHGRP's
   missing RY2024 or EIA-830's standby, becomes visible instead of looking like a slow week. Gate:
   G-DATA-CADENCE-01 (§49.8).

### 49.5 Lanes, event classes and evidence classes

FE-23 keeps two enums. `EvidenceLane` = {`PublicObserved`, `ArchetypeSimulated`, `SyntheticTruth`, `PilotObserved`}
says where a value came from. `EventObservationClass` = {`ObservedRegulatorOrSatellite`, `ReportedDisclosure`,
`InferredFromAggregates`} says how a public or pilot event is known. The meta's merged list ("Observed, Reported,
InferredFromAggregates, ArchetypeSimulated, SyntheticTruth") is a reading aid, not a type.

| Source kind | `EvidenceLane` | `EventObservationClass` | `EvidenceClass` (E023) | Example |
|---|---|---|---|---|
| Regulator record of a site event | PublicObserved | ObservedRegulatorOrSatellite | Measured or Derived per field (self-reported pounds are Derived) | TCEQ FIN/EPN event `SRC:ST-25` |
| Satellite detection | PublicObserved | ObservedRegulatorOrSatellite | Measured, with detection limits | FIRMS pixel `SRC:GEO-09` |
| Company or press statement | PublicObserved | ReportedDisclosure | Assertion for announcements (C137); Derived for reported actuals | 8-K, earnings release `SRC:FED-42` |
| Aggregate-based posterior about a site | PublicObserved | InferredFromAggregates | ModelledCalibrated or ModelledUncalibrated | outage posterior from WPSR and CER runs |
| Compiled archetype state | ArchetypeSimulated | — | ModelledUncalibrated, Assumed | `CompiledArchetype` (§51) |
| Sealed world truth | SyntheticTruth | — | per world | gym worlds |

**INV-DATA-04 (B5, kept).** Lanes and event classes never promote. A query for unobserved site operations in observed
mode refuses with 202 (`not_observable_in_public_lane`) and suggests `--lane=archetype`. **C137 (VERIFIED).** An
announcement is an `Assertion` and stays one until a regulator, satellite or reported-actual record shows it happened.
The CVR–Marathon purchase of St. Paul Park (105 kb/d) and Mandan (72 kb/d), announced 2026-11-03 at about $4.2B, is a
pending `OwnershipSlice` with evidence class `Assertion`, not an ownership change (RR5 §9; E063).

### 49.6 Vintages and the lookahead rule

**FACT (RR5 §4, §11.3).** EIA, StatCan, CER, BLS and the Fed revise data. WPSR weekly values are estimates that PSM
revises.

```rust
// Public data is stamped on the UTC axis: QuadTemporalStamp<UtcInstant> (type home §57.4; §9.1). ADR-024's
// SimTimeNs is world time only; R1 writes Tick.
fn as_known_at(source: SourceId, key: PropKey, t_dec: UtcInstant) -> Result<PublicObservation, Refusal>;
// returns the latest vintage with available <= t_dec; any read with available > t_dec refuses with 510.
// A gym or hindcast caller passes its declared UTC cutoff (713 `hindcast_without_cutoff` if none is declared);
// world time is never converted into a UTC instant (§9.1).
```

**Availability basis (DESIGN; R5-cod_1-01).** `available` belongs to the exact payload vintage, not to its valid
period. It is the publisher's timestamp for the release that contains those bytes when that is provable, for example
the WPSR release at Wednesday 10:30 ET or a file `Last-Modified` captured at fetch. Otherwise it is the release
calendar's date for that identified release. Historical vintages FORL did not capture live get
`Reconstructed{lag_upper}` only with evidence tying the bytes to an identified archived release and a lag bound for
that release. A publication lag bounds the date of the release it describes; it cannot date bytes taken from a later
correction of the same period. When the release that contains the bytes cannot be established, `available` is the
first verified fetch (`FirstFetch`). A latest-value download never stands in for a missing first or intermediate
vintage. The vintage records the release identity and its evidence (`release_label`, `receipts`, §49.4). This fails
closed, because a value can only become visible later than it truly was, never earlier. **FACT:** EIA's Petroleum
Supply Monthly carries preliminary data, and the Petroleum Supply Annual, Vol. 2 replaces it with final monthly data
([EIA, Petroleum Supply Monthly](https://www.eia.gov/petroleum/supply/monthly/), checked 2026-11-28).

- **Why the period-plus-lag rule leaked (TOY, DER).** A valid period ends 2025-01-31 and the catalogue lag bound is
  60 days, so the old rule stamped the cell 2025-04-01. At a 2025-05-11 cutoff it then admitted a value first
  published in a revision on 2025-06-30, which passes the local timestamp test and violates §9.4–§9.5.
- **Witness (G-M0-INTEGRITY, §49.8).** The TOY's January period with a preliminary April release and a June
  revision. A cutoff between the two releases (2025-05-11) reads the April value when it is archived. A read of the revised bytes at that
  cutoff refuses with 510. The planted fixture puts the June bytes under the April release label. Its payload digest
  does not match the April release's evidence, so it never receives April availability and the read refuses with 510.
  A fetch that holds only the June value cannot resolve the April vintage.

**Observed payloads and reconstructed latest values are different types (DESIGN; FE-37; EDR CD-02).** The rule above
already fails closed. Round 5 dated the payload, not the period, and falls back to `FirstFetch` (R5-cod_1-01). This
paragraph makes the remaining distinctions typed and states how each type may be admitted.

```rust
// forl-ingest (V). Payload vintage is separate from the observation period it describes.
pub enum PayloadKind {
    ObservedPayload { evidence: AvailabilityEvidence },   // live capture, or an archived release tied to these bytes
    ReconstructedLatest { fetched: UtcInstant,            // a later download standing for an uncaptured vintage
                          revision_bound: Option<RevisionBound> } } // bounded-value reconstruction, if declared
pub struct AvailabilityInterval { earliest: UtcInstant, latest: UtcInstant, basis: AvailabilityBasis }
pub enum SelectionMode { PubliclyAvailableAtTime /* what the public could read then */,
                         RecordedBySystem /* what FORL itself captured then */ }
```

- **Confirmation reads.** An as-known confirmation read, including every hindcast gate (§52.3) and the forecast
  ledger (§52.4), admits only an `ObservedPayload` whose `availability.latest ≤ t_dec`. A `ReconstructedLatest`
  value in such a read refuses (§60.9 key `vintage_not_observed`, a 510 subcase).
- **An interval, not a false instant.** An unknown release time is never replaced by a falsely precise one. The
  vintage stores the interval its evidence supports, and admission uses the interval's late end, which fails closed.
  A release calendar can say when a release normally happened. It cannot prove what that release contained.
- **Exploratory reads.** `as_known_at_exploratory` may return a `ReconstructedLatest` value for retrospective
  analysis. The value carries its label, and its uncertainty includes subsequent revisions (the `revision_bound`, or
  the series' declared revision envelope). Its output is `gate_eligible = false` and can never be promoted into an
  as-known claim.
- **Selection mode.** Every replay declares a `SelectionMode`. `PubliclyAvailableAtTime` needs archived-release evidence.
  `RecordedBySystem` needs FORL's own `FetchReceipt`. §9's as-known-at contract (its home) uses the same mode
  for the same replay, and a mismatch refuses with 510.
- **FX-EDR-17 (known answer).** A 2017 value was first published as 100 and revised in 2019 to 80.
  - With the 2017 vintage archived, a 2017 decision reads the `ObservedPayload` 100.
  - "Latest file plus lag" would assign 80 at a 2017 date. That is lookahead, and it is refused.
  - With no 2017 vintage, the confirmation read refuses `vintage_not_observed`. The exploratory read returns
    `ReconstructedLatest` 80 with revision uncertainty, labelled and never dated 2017.

  A release-calendar estimate never admits the 2019 value in 2017.
- **Further fixtures (G-M0-INTEGRITY, §49.8).** Each of these has its own fixture:
  - a holiday shift (the WPSR case above);
  - an embargo time: available at the embargo lift, not at the file timestamp;
  - a corrected release file: a new digest, so a new vintage that supersedes;
  - an unchanged-content republication: the same digest keeps the earliest evidenced release, never the republish
    date.

  EIA states that its company-level import downloads include final revisions (review source
  [EIA company-level imports](https://www.eia.gov/petroleum/imports/companylevel/); EDR CD-02). Those downloads are
  therefore `ReconstructedLatest` for any earlier period that FORL did not capture live.

**Worked example (DESIGN, EIA archived release dates; R5-cod_1-10).** A Harvey hindcast decision on 2017-09-01 (HC-10)
may read PADD 3 utilization for the week ending 2017-08-25 (96.0%), released Wednesday 2017-08-30. The week ending
2017-09-01 (63.4%) was released on Thursday 2017-09-07, in the week of Labor Day (2017-09-04). A read of that vintage
at the cutoff refuses with 510. The PSM monthly revision for August is later still. A hindcast without a declared
cutoff refuses with 713 (`hindcast_without_cutoff`). A rule edition announced after the decision refuses with 510
(subcase `rule_edition`; 811 is its alias and is never reissued). FACT: release dates and values from EIA's archived
releases ([2017-08-30](https://www.eia.gov/petroleum/supply/weekly/archive/2017/2017_08_30/wpsr_2017_08_30.php),
[2017-09-07](https://www.eia.gov/petroleum/supply/weekly/archive/2017/2017_09_07/wpsr_2017_09_07.php)) and the
[PADD 3 utilization series](https://www.eia.gov/dnav/pet/hist/LeafHandler.ashx?f=w&n=pet&s=w_na_yup_r30_per), checked
2026-11-28.

### 49.7 WK0: the archive of disappearing corpora

**DESIGN (B5 §4.2; meta PQ-5; DR-X1-18).** Before any M0 code, snapshot and BLAKE3-manifest ten vulnerable corpora into
immutable content-addressed storage. Only URL, UTC time and BLAKE3 locators are committed, in
`registries/archive_snapshots.toml` (B5 proposal); no bulk bytes go into git. The corpora are captured in deadline
order:

| Order | WK0 # | Corpus | `SRC:` | Why now (FACT, RR5) | Known size |
|---|---|---|---|---|---|
| 1 | 10 | STB EP 724 consolidated "All Class I" workbook plus weekly per-carrier files | `FED-25` | consolidated spreadsheet ends **2026-12-31**; series moving to a new portal | — |
| 2 | 6 | Full CSB refinery report corpus: HTML pages, PDF reports, recommendations table and status-change PDFs (scrape; no CSV or API) | `FED-14` | FY2027 elimination proposed; board at 2 of 5 | — |
| 3 | 8 | CEC Fuels Watch historical workbook retaining the north/south split | `ST-01` | split removed under PRC 25364; the workbook link resolves to the current file | — |
| 4 | 2 | GHGRP Subparts Y, C, P, MM 2010–2023 plus the EIP FOIA RY2024 package | `EPA-11`..`-14` | reconsideration proposal not final; no RY2024 from EPA | — |
| 5 | 5 | HIFLD Aug-2025 DataLumos archive (the 415-layer snapshot): refinery, POL-terminal and pipeline layer data plus the full layer inventory and schemas; EIA Atlas mirrors discovered at capture under BD-008's query, vintage, terms and lineage protocol | `GEO-02`, `EIA-25` | HIFLD shut 2025-08-26; Atlas layers withdrawn; copies are third-party | — |
| 6 | 1 | 2011 Petroleum Refinery ICR Components 1–4 `.accdb`, plus a deterministic WK0 extraction to canonical UTF-8 CSV (R2) | `EPA-21`, `-22` | the last public unit-level engineering snapshot (RR5 §10 limit 2) | Component 1: 59.5 MB |
| 7 | 3 | TRI through RY2024 | `EPA-15` | TRI Explorer offline; RY2025 not published | — |
| 8 | 4 | 2023 NEI point facility-process files and SMOKE flat file | `EPA-17` | fresh unit inventory; triennial cadence | facility-process zip: 421 MB |
| 9 | 7 | DOE CESER hurricane situation reports | `FED-31` | none after 2024 | — |
| 10 | 9 | StatCan terminated legacy tables; ECCC 2021 oil database; DOE SPR assays; COA | `CA-03`, `CA-26`, `ASY-12`, `ASY-15` | terminated or frozen | — |

**The ICR's Access files (DESIGN; R2-agy_1-16).** Component 1 is a Microsoft Access `.accdb` (Jet/ACE binary).
Pure-Rust readers for it are scarce and unvetted, and linking a C Access driver into the core workspace breaks
dependency hygiene (§60.5). So WK0 extracts the tables offline with a pinned extractor run in `xtask archive`
(outside the core workspace), writes canonical UTF-8 CSV with a fixed column order and number format, and checks the
output against a second, independent extractor. Both the raw `.accdb` and every extracted CSV are BLAKE3-hashed into
`archive_snapshots.toml`; M0's `forl-ingest` parses only the verified CSVs. Whether an open-source extractor reads
these ACE files completely is **[U]** until the WK0 run; a table the two extractors disagree on is listed and
re-extracted, never guessed.

**Timing (DESIGN; ADR-018 calendar is indicative).** Today is 2026-11-27. WK0 is weeks 0–2, so corpus 10's deadline
falls inside WK0 only if WK0 starts by mid-December. EP 724 is therefore captured first, on day one, by whoever is
available, and the CSB corpus second (its FY2027 elimination is proposed, so it can go at any time). Both capture
tasks sit at the front of WK0 and wait on no decision. All ten captures are calendar-bound work and exempt from the
WIP budget (FE-04).

```rust
// forl-src, xtask archive (WK0)
pub struct ArchiveSnapshot {
    snapshot_id: ArchiveSnapshotId,     // "WK0-01".."WK0-10"
    source_ids: Vec<SourceId>, url: String, retrieved_utc: UtcInstant,
    files: Vec<ArchivedFile>,           // {path, byte_len, blake3: Digest32, part}; `part` names the source or sub-manifest
    parts: Vec<ArchivePart>,            // one per source and sub-manifest: {part, manifest, terms_snapshot, status}
    manifest: Digest32,                 // BLAKE3 over the canonical, sorted union of every part's file list
    terms_snapshot: Digest32,           // terms page at capture (one source), else BLAKE3 over the parts' terms
    stores: Vec<StoreLocator>,          // >= 2 independent durable stores (OPEN-DATA-03)
    status: SnapshotStatus,             // Captured | Partial{missing} | SourceGone{last_seen, mirror: Option<MirrorId>}
}
```

**One row per WK0 # (P1 S1 G01-8, G01-9).** `source_ids` lists every source the corpus spans (WK0-01, WK0-02, WK0-05
and WK0-09 span several). Each source, and each sub-manifest inside one such as WK0-02's quarantine-only
`local:EIP-FOIA-RY2024`, keeps its own sub-manifest digest, terms digest and status in `parts`; `manifest` is the
BLAKE3 over the canonical sorted union; the row's `status` is `Captured` only when every part is; otherwise a
multi-part row is `Partial{missing}` naming every non-`Captured` part, and a one-part row takes its part's status. Arm
00a and the `SOURCE_GONE` count are evaluated per part. A second row for a WK0 #, a file whose `part` is not in
`parts`, or a row whose `status` disagrees with its parts is refused at load with 902 `registry_load_rejected` (exit
5), raised by forl-registry's typed parse of `archive_snapshots.toml` and relayed by the loader.

**G-DATA-SNAP-00 (WK0 exit; B5 GATE-DATA-SNAP-00 amended; split into capture and durability in R1).** Capture is
calendar-bound and irreversible if missed; durability can be repaired at any time after capture, so the two are
separate arms.
- **00a (capture; per corpus, in deadline order; never waits on a decision).** The snapshot, part by part (the
  row rules above), is `Captured`, or `SourceGone` with a mirror, in at least one operator-owned, non-scratch,
  content-addressed copy, and its manifest
  digest and terms snapshot are committed. EP 724 is captured by a DESIGN target of 2026-12-20, eleven days before
  its 2026-12-31 end; CSB follows.
- **00b (durability; WK0 exit).** All 10 snapshots pass 00a. Each manifest re-hashes to the committed digest on a
  second machine, from each of ≥ 2 independent durable stores (OPEN-DATA-03's ruled stores, or its default). Scratch
  storage never counts, because it is wiped (DR-X1-18).
- No bytes are in git.

**Kill and fallback (meta §4).** A dead URL logs `SOURCE_GONE` plus the mirror; FORL never fabricates a copy. A corpus
with neither a live URL nor a mirror is recorded as lost, and its consumers' degradation sets (§48.17) are computed and
published in the M0 report.

**OPEN-DATA-03 (durable store; owner-routed: owner packet, Part X §69.6; ruling requested by 2026-12-15).** The meta
requires a *named* durable store, but no store is named. **Fail-closed default, which lets WK0 close:** two
independent, operator-owned, non-scratch copies on different media, one held off-site, both listed in
`archive_snapshots.toml` with their locators; 00b passes on them. The ruling decides only *which* stores. When it
names others, the snapshots are copied there and re-hashed, and the M0 report records the move. Capture (00a) never
waits for the ruling, and no default may use a scratch volume.

**WK0+ candidates (DESIGN proposal; outside the gate, ungated M0-extended).**
- EIA-820 archives 1994–2025 (`SRC:EIA-06`) and EIA-814 annual files 1986–2025 (`SRC:EIA-08`).
- EIA-782A/B/C and EIA-821 history from 1983 (`SRC:EIA-12`), frozen and the only public rack and wholesale price
  history identified in this catalogue (§48.17). Coverage and availability are **[U]** until fetched. Keep
  manifests and terms snapshots under the WK0 archive pattern, outside the 10-corpus exit denominator
  (R3-cc_C-20).
- The PHMSA PUDL Zenodo mirror 24244208 (`SRC:FED-08`) and the FERC Form 6 Zenodo record 20579944 (`SRC:FED-05`).
- PUWS 2024 (`SRC:FED-24`).
- NRC CY90–CY26 workbooks (`SRC:FED-26`).
- TCEQ STARS per-year XLSX (`SRC:ST-26`).
- AER ST39 archives 2017–2025 (`SRC:CA-28`).
- The terms page of every catalogue row, which gives the rights classification its provenance.
- crudemonitor (`SRC:CA-45`), in an internal-only snapshot: its terms allow internal company use.

### 49.8 M0-core, M0-extended and the M0 data gates

**M0-core (DR-X1-6; meta PQ-5).** These are the sources that close the crosswalk and feed the M1 compiler:

| Family | `SRC:` | Role |
|---|---|---|
| EIA-820, EIA-814 | `EIA-06`, `EIA-07`, `EIA-08` | site seed; unit vector; site IDs; import slate |
| EPA FRS | `EPA-01`, `EPA-03` | identity hub |
| GHGRP Y/P (+ MM for the sanity check) | `EPA-11`, `EPA-12`, `EPA-13` | anchor IDs; H₂ and combustion; throughput proxy |
| NEI 2023 | `EPA-17` | 2023 unit vintage |
| ICR 2011 | `EPA-21`, `EPA-22` | unit parameters |
| EDGAR | `FED-42` | legal entities; ownership by 8-K closing |
| CER, ECCC, NPRI | `CA-11`, `CA-13`, `CA-23`, `CA-24` | Canadian join and regional runs |
| Open assays | `ASY-12`, `ASY-13`, `ASY-14` (Tier A; `ASY-12` is internal until its `tu` clears from the terms page captured with WK0-09 (§49.7 deadline order 10), decided by BD-375, §49.3 rule 2); `ASY-15` (COA, Tier B-attribution; packs wait for OPEN-OWN-04) | Layer A |
| Independent census inputs | `EPA-15` (TRI), `CA-19` (CER roster); `ST-03` (CEC list), `CA-46`, `CA-21` (rosters) only once `Analyze` is granted (quarantine-only and excluded until then; P1 G04-I1) | the crosswalk census check (§50.4) |

**M0-extended** covers the remaining P0 rows in RR5 §11.1 order, then P1 as capacity allows. It runs in parallel and
is not gated. The forecast-ledger inputs (WPSR `SRC:EIA-03`, CER runs `SRC:CA-13`, TCEQ `SRC:ST-25`, FIRMS
`SRC:GEO-09`, EMTS `SRC:EPA-23`, EIA spot `SRC:EIA-15` internal) are calendar-bound and exempt from the WIP budget
(FE-04).

**G-M0-FIDELITY (blind vintage; FE-04).**
1. Freeze the M0-core parsers at commit *P*, and freeze an independent reader *R* written without access to *P*'s code
   (a different agent family is preferred, [U] on availability).
2. Reader parity: *P* and *R* agree on 100% of cells in the frozen fixtures.
3. Blind ingest with *P* unchanged, in two mandatory strata, because several M0-core families publish nothing during
   M0 (the ICR is a 2010 snapshot, GHGRP has no RY2024 from EPA, NEI is triennial, the open assays are static):
   - **3a (families that publish during M0):** the **first post-freeze release** of each, for example the next
     EIA-814 monthly file, CER weekly runs file, FRS refresh and EDGAR filings, and NPRI, GHGRP-Canada or the next
     EIA-820 edition if one falls in M0;
   - **3b (every M0-core family; P1 S2 G04 I17):** a **digest-sealed blind holdout**: a pinned partition (a withheld
     state, year or sample partition) for static, frozen or off-cycle families, and a withheld prior vintage (for
     example a prior EIA-820 edition or EIA-814 month) for families that publish during M0, sealed by digest before
     parser authoring starts and never read by *P*'s author. **Default pinned partitions (R2-agy_1-16;
     DESIGN):** ICR `EPA-21`/`-22`, 20% of refineries by sealed hash of the FRS or site id; NEI `EPA-17`, 20% of
     states; GHGRP `EPA-11`..`-13`, reporting years 2022–2023 held out from RY2010–2021 authoring; open assays
     `ASY-12`..`-15`, 20% of sample ids by sealed hash. The registration may substitute an equivalent partition
     before authoring starts. R1 let a family with no usable holdout be scored on fixtures only; with these defaults
     every static M0-core family has one, so that waiver is withdrawn: a family whose pinned partition proves
     unusable (for example too few records) is reported as a stratum-3b gap, and G-M0-FIDELITY does not pass while
     any M0-core family lacks a 3b score. The census inputs that *P*'s parsers author (`EPA-15`, `CA-19`) are
     M0-core families sealed before authoring (BD-345); a census input excluded by its rights default (no `Analyze`
     grant, §50.4) is not parsed by *P* and is reported as excluded by rights, not as a stratum-3b gap.
4. Align cells by frozen release, record key and column key. A family's fidelity = (correctly matched cells) /
   (adjudicated expected cells after step 5's exclusions + extra cells *P* produced). A duplicate copy of a cell counts
   as one extra occurrence, and a missing expected cell is a miss. So an output that exists only in *P* lowers the
   score instead of escaping the denominator (R5-cod_1-05). Report the expected, matched, missing, mismatched,
   excluded and extra counts. Fidelity = the mean over all M0-core families, 3a and 3b, with the 3a sub-score reported
   separately so that neither stratum hides misses in the other. Each family has equal weight, so one large table
   cannot carry the score. Negative control (DER): a blind control with 100 correct expected cells and 20 planted
   extra cells scores 100/120 = 83.33%, inside the 80–< 90% repair band below.
5. Each cell is adjudicated against the published file. A 902 or 511 refusal where the publisher's schema or
   identifier format really changed is a **correct refusal** (INV-DATA-02): it is excluded from the denominator and
   reported. A refusal on an unchanged schema is a miss. A cell both *P* and *R* refuse is adjudicated by hand. A
   family whose correct refusals exceed 50% of its cells is reported `Drifted` and repaired, not scored. Liveness: one
   seeded schema drift per family (a renamed and a reordered column) must refuse 902. A silent wrong identifier fails
   G-M0-INTEGRITY outright.

Pass at ≥ 90% plus reader parity. 80–< 90% means repair and retest on the next release, or a scoped transition that
drops the failing family. **KILL-M0-1** fires on < 80%, or when two external reviewers (M&A, strategy or credit
analysts; DR-X1-9) judge "no lift over EIA/EDGAR". Public delivery then narrows to fixtures.

**G-M0-INTEGRITY (B5, renumbered to R1 codes).** Tamper refuses with 505. A missing file refuses with 506. A Tier-C
byte in a pack refuses with 508. Fitting a REF row refuses with 509. A float-corrupted ID refuses with 511. Lookahead
refuses with 510, including §49.6's revision witness: at a cutoff between a preliminary release and its revision, the
archived preliminary value reads and the revised bytes refuse 510, and revised bytes planted under the earlier
release label never receive that release's availability (R5-cod_1-01). Leaf-perturbation tests pass at 100%.
**Amended for EDR CD-02 (FE-37).** The gate also runs FX-EDR-17 and the holiday-shift, embargo, corrected-file and
unchanged-republication fixtures (§49.6). *Planted defect:* a `ReconstructedLatest` value offered to a confirmation
read must refuse `vintage_not_observed`. *Honest control:* the archived `ObservedPayload` 100 must read at the 2017
decision, and the exploratory read must return the labelled 80 with `gate_eligible = false`.

**G-DATA-RIGHTS-01 (new, M0).**
- (a) Every `SRC:` row in `registries/sources.toml` has a tier, a right, obligations and a classifier version, and
  Appendix I's rows and counts, and the §48 Grain / Cadence / From / Status cells, regenerate byte-identically from the
  registry. At M0 the catalogue generator (`xtask gen-appendix-i`, BD-296, ported from the session seed script over
  `planning/research/R5_public_data_catalog.csv`) owns regeneration. Its
  built-in rights map encodes D10-v1, which predates the D10-v2 revision; Appendix I's hand-edited D10-v2 cells are
  authoritative (recounted in R1: totals match). **No regeneration runs until the CSV, or the registry it feeds,
  carries the D10-v2 tier, right and obligations of every row**, and the first regeneration must reproduce the current
  rights cells and counts exactly.
- (b) A property test over random derivation DAGs shows `RightsLabel::derive` is monotone in obligations, tenants and
  walls.
- (c) Every share-alike conflict listed in derivation rule 3 yields Unpublishable.
- (d) Count and absence probes: a public artifact's digest is identical whether or not any tenant's or wall's data
  exist in the store (C091).
- (e) A mixed-tenant artifact has zero egress.
- (f) Seeded public artifacts: one built from a B-attribution row renders every notice, or refuses with 508. One mixing
  B-share-alike data outside a same-licence release refuses with 508. One touching any `tu`, TIER-C or REF row refuses
  with 508. A Contango M1 acceptance run with a non-Tier-A input refuses with 508.
- (g) **Tier–obligation consistency.** Lane admission reads tier *and* obligations: a `TierA` or `TierBAttribution` row
  that carries a blocking obligation (`tu`, `3p`, `nc`, `cp`, `sl`, `nd`) is treated as LANE-CAL-C (internal) until
  the obligation clears, and the classifier lists these rows. The committed tier records the expected licence class
  and is not demoted, so the counts stand. A federal page carrying third-party values (`SRC:FED-38` via FRED,
  `SRC:EPA-34` comments) splits by per-series or per-record provenance, as `SRC:ASY-13` does. Seeded test: a pack or
  public artifact built from an A row still carrying `tu` refuses with 508.
- (h) **Consumer-tag consistency (R2-agy_1-15).** The `PP` consumer tag marks a row that a §52.6 product uses at its
  stated phase. It is forbidden on a TIER-C, REF or no-data row and on any row carrying a blocking obligation (`tu`,
  `3p`, `nc`, `cp`, `sl`, `nd`); and every `SRC:` id that §52.6's product table names as a source at its current
  phase carries it (ids that the table or its notes name as internal, or as joining after a ruling, do not). A state
  or district row that §52.6 says joins after OPEN-DATA-02 gains `PP` when counsel clears it, in the same change that
  moves its tier. CI checks
  both directions on every regeneration. R2 applied the check by hand: `PP` came off `SRC:ST-01`, `-02`, `-17`,
  `-21`, `-25` (C/`tu`) and went on `SRC:EIA-04`, `SRC:EPA-01`, `-11`, `-24`, `SRC:CA-23`, `-24`, `-25`, `-40`,
  `-41` and `SRC:GEO-09`, which §52.6 names.
- (i) **Affirmative use grants (FE-37; EDR CD-03).** Every action on every row goes through `use_decision` (§49.3).
  - *Planted defects:*
    - a commercial fit of Petrinex data without consent refuses `use_action_not_granted`;
    - a read-only source offered to `Fit` refuses;
    - tenant B borrowing tenant A's grant refuses;
    - an `Analyze` on a `tu` row refuses `use_grant_missing`.
  - *Honest controls:*
    - a non-commercial Petrinex analysis passes;
    - an explicit commercial consent grant admits the commercial fit;
    - a TIER-A federal row passes all six actions;
    - a footer change leaves an irrevocable grant standing.

**G-DATA-CADENCE-01 (new, M0; R2-agy_1-16).** On seeded calendars: a holiday-shifted WPSR release does not raise
`Delayed`; a release missing past its `grace_window` sets `Delayed` and tags every dependent series `Stale` within
one schedule tick; a transient 5xx followed by success changes no health state; a seeded `Gone` row publishes its
degradation set. Two directions, so a watchdog that never fires and one that always fires both fail.

### 49.9 Invariants, refusals and failure modes

| ID | Invariant | Refusal (R1 §3.5) |
|---|---|---|
| INV-DATA-01 | No read with `available > t_dec` | 510, exit 3 |
| INV-DATA-02 | No silent fallback on a missing, tampered or schema-drifted registered input | 506 (5), 505 (8), 902 (5) |
| INV-DATA-03 | Rights travel with data (amended by FE-09: obligations and tenant and wall sets, not a linear taint) | 508, 509 (7) |
| INV-DATA-04 | Lanes and event classes never promote | 202 (3) |
| INV-DATA-05 | *Retired.* The B5 phase lock (507) is replaced by the WIP budget (FE-04; DR-23) | — |
| INV-DATA-06 (new) | No fetch without a committed catalogue row | 508, reason `UncataloguedSource` |
| INV-DATA-07 (new) | `RightsLabel::derive` is monotone; licences have no de-taint | 508 |
| INV-DATA-08 (new) | Public promotion uses only publishable rights: TIER-A; TIER-B-attribution with notices; TIER-B-share-alike only under the same licence; never `tu`, TIER-C or REF. EIA-derived market factors and Contango/M1 market acceptance use TIER-A only (FE-09) | 508 |
| INV-DATA-09 (new) | The publication guard holds on every public artifact (§52.5; FE-24) | 513 `publication_guard_refused` (Rights, exit 7; accepted by the lead) |
| INV-DATA-10 (new) | The crosswalk abstains on ambiguous identity; it never picks an anchor below the margin (§50.4) | — (review queue) |
| INV-DATA-11 (new) | Archetype outputs carry `gate_eligible_for_site_claim=false` and never appear in observed views (E031) | 202 |
| INV-DATA-12 (new) | A ledger entry is immutable and time-stamped strictly before the pinned cutoff and first availability (§52.4, INV-RET-06) | 510 on late entry |
| INV-DATA-13 (new; FE-37; EDR CD-03) | Every `Fetch`, `Retain`, `Analyze`, `Fit`, `RedistributeRaw` and `RedistributeDerived` has an affirmative `UseGrant` for the tenant, source, vintage, action and purpose; unknown terms admit only quarantine capture | 508 subcases `use_grant_missing`, `use_action_not_granted` (§60.9 keys) |
| INV-DATA-14 (new; FE-37; EDR CD-02) | A confirmation read admits only an `ObservedPayload` whose availability interval ends at or before `t_dec`; a `ReconstructedLatest` value is exploratory only | 510 subcase `vintage_not_observed` (§60.9 key) |

| Failure mode | Detection | Response |
|---|---|---|
| Publisher changes a schema silently (mining's Q3 506 case; PM-3) | 902 on unknown columns; blind-vintage fidelity drop | repair the parser; the old vintage is kept |
| Excel corrupts IDs (`1.10041E+11`, lost zeros in CIK, OPID, NPDES) | strict-string parse | 511; re-read the CSV or XML |
| A third-party mirror differs from the original | digest mismatch between mirror and original when both exist | both kept with provenance; the original wins |
| Terms change (for example VNF in 2025, Carbon Mapper in 2026) | terms-page digest change at fetch | 514 `source_terms_changed` (new; Rights, exit 7, `forl-src`; one code, one cause, FE-06): downstream use of the source refuses until it is re-classified; G-DATA-RIGHTS-01 re-runs |
| A source disappears | `Gone` status at fetch | degradation set computed; products narrow (§48.17) |
| A publisher silently stops releasing | `IngestSchedule` misses past `grace_window` (§49.4 step 7) | `Delayed`; dependent series `Stale`; consumers woken; G-DATA-CADENCE-01 |
| A Tier-C byte leaks into a pack | pack linter on `RightsLabel` | 508; takedown scope from `sources` |
| Hindcast sees the future | `as_known_at` | 510; 713 without a cutoff |
| A latest-value download stands in for an uncaptured vintage | `PayloadKind` typing (§49.6) | `vintage_not_observed`; exploratory read only (EDR CD-02) |
| "Internal only" read as permission to fit or use commercially | `use_decision` per action (§49.3) | `use_grant_missing` / `use_action_not_granted` (EDR CD-03) |
| The catalogue drifts from the CSV | CI regenerates Appendix I | G-DATA-RIGHTS-01(a) fails |

### 49.10 Phases

| Phase | Fenceline ships | Gate |
|---|---|---|
| WK0 | `forl-src` catalogue import (242 rows, D10-v2 rights); `xtask archive`; ten corpora; terms snapshots; the P0 rights determination for `ST-01`, `-02`, `-11`, `-25` and `ASY-12` (BD-375, OPEN-DATA-02; §49.3 rule 2); forecast-ledger skeleton (§52.4); key store | G-DATA-SNAP-00 |
| M0 | `forl-ingest` M0-core parsers with strict IDs and vintages, and the holiday-aware cadence watchdog; `forl-crosswalk` (§50); `forl-public` site table and series; licence firewall; M0-FORECAST registrations | G-M0-CROSSWALK, G-M0-FIDELITY, G-M0-INTEGRITY, G-DATA-CADENCE-01, G-DATA-RIGHTS-01, G-DATA-GUARD-01, G-M0-FORECAST |
| M1 | archetype inputs and reconciliation overlays in `forl-public`; Wave-1 hindcasts; `forl-calib` calibration scoring of the M0 registrations | §51–§52 gates |
| M2 / M2′ | `forl-geo-sa` (activity index; OSM isolated store); Wave-2 hindcasts; fleet-wide crosswalk as a public data product (DR-10) | G-M2PUB-* |
| M3+ | Wave-3 and the live queue; `ModelConditional` becomes gating under G-GYM-08 (INT-cc2-10) | — |

## 50. The crosswalk and the refinery atlas

### 50.1 Verdict

| Item | Decision | Label | Basis |
|---|---|---|---|
| Identity | An internal `SiteUid` (`SITE-nnnnnn`) per physical site. It is never reused and survives closure or conversion. Owners, roles and capacities are dated intervals on it | **DESIGN** | R1 §4.7; B5 §4.3 |
| Hub | EPA FRS REGISTRY_ID: a 3 km spatial match plus name, picking the anchor that carries both GHGRP and TRI IDs | **FACT** (RR5 §8.2) / **DESIGN** (scoring) | E112 |
| External IDs | Strict strings with validity intervals, source and confidence. Join GHGRP on `facility_id`, never `eggrt_facility_id` | **DESIGN** | R1 §4.1, §4.7 |
| Ambiguity | Abstain: an ambiguous identity goes to a review queue and no anchor is guessed | **DESIGN** (INV-DATA-10) | meta PQ-5 |
| Gate | ≥ 98% of the 124 US CDU sites and 100% of the Canadian set matched, 0 float-ID corruption, **checked against an independent census** (under the rights default the Canadian census shares its sources with the seed and is reported as not independent, §50.4) | **DESIGN** | B5 GATE-M0-CROSSWALK; DR-X1-18 |
| Atlas | The fleet-wide crosswalk is a public data product, not a set of qualified worlds | **DESIGN** (OPEN, DR-10) | meta PQ-6; C134 (PARTIALLY_SUPPORTED) |

### 50.2 Schema

```rust
// forl-crosswalk (V, M0; fnx pinned per R1 §1.2). Names per R1 §4.7.
pub struct PhysicalSite {
    site_uid: SiteUid,                          // SITE-nnnnnn; never reused
    canonical_name: String, country: CountryCode, region: RegionCode,   // PADD n | province
    location: Option<GeoPoint>,                 // WGS84, with its own source and as_of (§50.9)
    role_history: Vec<SiteRoleInterval>,        // Refinery | Upgrader | RenewableDiesel | Terminal | Idle | Closed
    capacities: Vec<DatedCapacityTuple>,        // {unit_kind, bcd, bsd, source_id, as_of}; never one number
    ownership_history: Vec<OwnershipSlice>,
    external_ids: Vec<ExternalIdLink>,
    shared_complex: Option<SharedBoundaryNote>, // e.g. a refinery-chemical complex sharing one GHGRP id
}
pub struct ExternalIdLink { system: IdSystem, id: StrictString, valid_from: Option<Date>, valid_to: Option<Date>,
    source: SourceId, confidence: MatchConfidence, review: ReviewState /* Auto | Reviewed{by, at} | Disputed */ }
pub struct MatchConfidence { method: MatchMethod, evidence: NonEmpty<EvidenceRef>, /* … */ } // method and evidence
                                            // are required by type: every link records both (§72.7 BD-070)
pub struct SiteRoleInterval { role: SiteRole, from: Date, to: Option<Date>, evidence: EvidenceClass /* Assertion until done */ }
pub struct OwnershipSlice { entity: LegalEntityId /* LE-nnnnnn */, share: Option<Ratio>, from: Date, to: Option<Date>,
    basis: OwnershipBasis /* Sec8kClosing | GhgrpParent | EiaCorporation | Announced */, evidence: EvidenceClass }
pub struct ReviewItem { item_id: ReviewItemId, site: Option<SiteUid>, candidates: Vec<(ExternalIdLink, f64)>,
    reason: ReviewReason, opened: UtcInstant, decision_class: DecisionClassId /* DC-DQ */ }
pub enum ReviewReason { AmbiguousAnchor, NoAnchor, CensusUnmatched, MmBandOutlier, SharedBoundary, NpriIdZero,
    PlaceholderProcessor, OwnerNameStale, LifecycleConflict, CapacitySourceDisagreement }
```

`IdSystem` lists exactly R1 §4.7's systems:
- `EiaSiteId`, `EiaRefcapKey`, `EiaPlantCode`;
- `EpaFrsRegistryId`, `EpaGhgrpFacilityId`, `EpaTri`, `EpaEis`, `EpaIcisAir`, `EpaNpdes`, `EpaRcra`, `EpaCamd`,
  `EpaOtaqreg`, `EpaCedri`;
- `StateId{agency}`;
- `SecCik`;
- `PhmsaOpid`, `FercCid`, `CerKey`, `UsaceNavUnit`;
- `EcccNpriId`, `EcccGhgrpId`, `AerFacilityId`, `QuebecSago`, `Duns`.

**Format rules (FACT, RR5 §8.1; checked at parse).**

| System | Format | Example (RR5) | Pitfall |
|---|---|---|---|
| `EiaSiteId` | numeric | 227 Joliet; 335 Bayway/Linden; 434 Premcor Port Arthur; 507 Motiva Port Arthur | not in `refcap26.xlsx`; placeholder 2378 "UNKNOWN PROCESSOR-IL" |
| `EiaRefcapKey` | COMPANY_NAME + SITE + STATE_NAME (+ CORPORATION) | — | names change with ownership |
| `EpaFrsRegistryId` | 12 digits starting "110" | 110041962873 (Wood River) | several IDs per site; scientific notation `1.10041E+11` in exports |
| `EpaGhgrpFacilityId` | 7 digits, 100xxxx | 1007518 | `facility_id`, not `eggrt_facility_id`; Baytown-type shared boundaries |
| `EpaTri` | 15 characters (ZIP + name + street code) | 62084SHLLLRTE11 | embeds the historical owner's name |
| `EpaEis` | numeric | 7940411 | unit IDs not stable across NEI cycles |
| `EpaIcisAir` / AFS | IL000119090AAA / 1711900104 | — | AFS frozen since 2014-10-17 |
| `EpaCamd` | numeric; 88xxxx = non-utility | 880067 | few refineries covered |
| `StateId{TCEQ}` | RN + 9 digits; CN; FIN/EPN; account (e.g. 918058B) | — | unit IDs are state-specific |
| `SecCik` | 10 digits, zero-padded | MPC 0001510295; XOM 0002115436 and 0000034088 | leading zeros; private operators (Koch/Flint Hills, Motiva, CITGO's parent) lack a CIK or have limited filings |
| `PhmsaOpid` / `FercCid` | numeric / C000118 | — | no official crosswalk |
| `EcccGhgrpId` / `EcccNpriId` | G1xxxx / numeric | Irving G10247 / 4101 | NPRI ID 0 on some rows (Syncrude G10187) |
| `AerFacilityId` | AB + type code + 7 digits | ABOS0144578 (Sturgeon); ABOS0077192 (Scotford upgrader) | not in GHGRP; Petrinex non-commercial terms |
| `QuebecSago` | 8 digits | Valero Lévis 52670411; Suncor Montréal 51474831 | no NPRI field |

### 50.3 The US join

**DESIGN, after RR5 §8.2 with FORL's scoring and abstention.**

1. **Seed.** Create one `PhysicalSite` per EIA-820 natural key (`SRC:EIA-06`: 130 sites, 124 with CDU,
   18,160,493 b/cd as of 2026-01-01). Store `EiaRefcapKey` with `valid_from`/`valid_to` and every historical name from
   the 1994–2025 archives.
2. **EIA site ID.** Match EIA-814 processors (`SRC:EIA-08`, `PCOMP_SITEID`, `PCOMP_RNAM`, state) to sites by name and
   state. Placeholder processors (2378 "UNKNOWN PROCESSOR-IL" and the like) never attach to a site. Their volumes stay at
   state level as `InferredFromAggregates` input.
3. **Coordinates.** Take coordinates from FRS, GHGRP and TRI records. EIA-860 plant coordinates (`SRC:EIA-20`) are
   for CHP plants and never define the refinery. The HIFLD Aug-2025 snapshot and Atlas mirrors (`SRC:GEO-02`,
   `SRC:EIA-25`) are used for cross-checking only.
4. **FRS anchor.** Take candidates `c` from FRS records with any 3241xx NAICS within 3 km. Score each one:
   `s(c) = 0.4·max(0, 1 − d/3 km) + 0.3·J(name_c, aliases) + 0.3·A(c)`, where `J` is the token Jaccard similarity on
   normalised names and `A = 1` if the record carries both a GHGRP (E-GGRT) and a TRI ID, 0.5 if it carries one, and 0
   if it carries neither. Accept the top candidate if `s₁ ≥ 0.70` and `s₁ − s₂ ≥ 0.15`. Otherwise abstain and open a
   `ReviewItem{AmbiguousAnchor}`. The weights and thresholds are **DESIGN placeholders**, fitted at M0 on a hand-labelled
   fit set of 30 sites and then frozen. A second, disjoint held-out set of ≥ 30 sites, labelled blind to the fitted
   weights, plus ≥ 20 seeded decoys (same-name or adjacent non-refinery FRS records), is used only by the gate.
5. **Fan out** from the anchor's `frs_program_facility` rows to EIS/NEI, ICIS-Air, NPDES, RCRA, CAMD, OTAQREG, CEDRI and
   state IDs (TCEQ RN/CN, LDEQ AI, CARB, BAAQMD, SCAQMD). Secondary FRS IDs become aliases. State IDs missing from FRS
   (coverage is uneven; CARB and BAAQMD not confirmed, RR5 §8.1) are matched by name and location, at lower confidence.
6. **Legal entities.** Map EIA `CORPORATION` and the GHGRP parent-company file (`SRC:EPA-14`) to SEC CIKs
   (`SRC:FED-42`), with shares and effective dates taken from **8-K closing dates, not announcement dates**. A pending
   deal is an `OwnershipSlice{basis: Announced, evidence: Assertion}` (C137).
7. **Logistics links.** Link sites to eTariff origin and destination points (`SRC:FED-06`), CER key points
   (`SRC:CA-11`), PHMSA OPIDs (`SRC:FED-08`) and USACE docks (`SRC:FED-19`). FORL keeps a manual OPID ↔ FERC CID ↔ CER
   company table, because no official crosswalk exists (E112).

**Worked example (FACT inputs, DESIGN steps).** Wood River (IL) anchors on FRS 110041962873 (RR5 §8.1). Its owner names
over time are Equilon/Shell, ConocoPhillips, WRB Refining and Phillips 66 (RR5 §8.2 pitfalls). All four are stored as
`EiaRefcapKey` and TRI-name aliases with intervals, and the site keeps one `SiteUid`. RR5 gives MM CO₂ in products of
47.09 Mt for Wood River in 2023, and its Envirofacts route examples use GHGRP `facility_id` 1007518. That this ID is
Wood River's is **[U]** until step 5 confirms it from the anchor record.

### 50.4 Validation, the independent census and the gate

**Checks (DESIGN, after RR5 §8.2 step 3).**
- Every operating refinery should report GHGRP Subpart Y (129 NAICS-324110 facilities in RY2023) and appear in TRI. A
  missing one opens `ReviewItem{NoAnchor}`.
- NAICS over-inclusion is filtered: ECHO lists 534 active NAICS-324110 rows against about 130 refineries (E112). A
  candidate counts as a refinery only if it has a CDU in EIA-820, a Subpart Y report, or a listing in the census below.
- Shared boundaries (Baytown, Port Arthur) get a `SharedBoundaryNote`. GHGRP totals at a shared ID are never
  attributed to the refinery alone.
- **Subpart MM sanity band (OPEN-DATA-04).** Compute `r = CO₂_MM / (CDU_bcd × 365)` in t CO₂ per barrel of calendar-day
  capacity. RR5 gives "roughly 0.4 t CO₂ per bbl of product" as "a sanity band to flag mismatches, not a model". B5's
  `[0.20, 0.70]` band is B5's own choice (X1 L21). Fail-closed default: values outside `[0.20, 0.70]` open
  `ReviewItem{MmBandOutlier}`, nothing is corrected automatically, and the band never feeds a fit. **TOY arithmetic:**
  300,000 b/cd × 365 × 0.4 t/bbl = 43.8 Mt, so a 300 kb/d site reporting 10 Mt would be flagged.

**The independent census (DR-X1-18).** The seed is EIA-820, so the census must come from other programs:
- GHGRP Subpart Y RY2023 (EPA, 129 facilities);
- TRI RY2024;
- the CEC list (11 California refineries at 1,338,171 b/d, 2026-07-08);
- the CFA, NRCan and CER Canadian rosters.

A census input needs an `Analyze` grant (FE-37). Until one is granted for the CEC list (`ST-03`) and the rosters
`CA-46` and `CA-21` (owner item; P1 G04-I1/Q1), those three are quarantine-only {Fetch, Retain} and are not census
inputs. The census then comes from the granted inputs (GHGRP Subpart Y, TRI `EPA-15`, the CER roster `CA-19`, ECCC
GHGRP-Canada and NPRI), and the census record names the inputs used and those excluded. Under the default (no
`Analyze` grant on `CA-46` or `CA-21`), the Canadian census uses the same sources as the Canadian seed (§50.5): a
confirmation from a source shared with the seed is labelled `SharedWithSeed`, is never counted or reported as an
independent confirmation, and the census record and the G-M0-CROSSWALK report state that the Canadian census is not
independent of the seed.

Every census entry must end in exactly one state: `Matched(SiteUid)`, `NotARefinery(reason)`, `Closed(SiteUid, date)`,
`SharedBoundary(SiteUid)`, or `Open(ReviewItem)`. Every seed site must also be confirmed by at least one census source,
or carry a typed reason (for example, an idle site with no GHGRP report).

**G-M0-CROSSWALK (M0; B5 GATE-M0-CROSSWALK amended).**
- (a) ≥ 98% of the 124 US CDU sites, so at most 2 unmatched, are matched to an FRS anchor carrying GHGRP and TRI IDs;
  a typed exception is recorded, signed and listed but is not a match: the arm passes only on matched counts (§66.3).
- (b) 100% of the Canadian set (17 refineries, 6 upgraders and Come By Chance as `RenewableDiesel`) is matched to
  GHGRP-Canada/NPRI or `NUM_SAGO` IDs (AER IDs only once the owner rules on AER/Petrinex rights, §50.5); a typed
  exception (`NoFederalReportingId{reason, checked_sources}`) signed off by the data steward (Controller seat, §50.8)
  is recorded, signed and listed in the M0 report but is not a match: the arm passes only on matched counts (§66.3)
  (Come By Chance's current NPRI/GHGRP-Canada reporting is **[U]**).
- (c) There is no float-ID corruption: 511 fires on every seeded corrupt fixture and no corrupt ID is stored.
- (d) Every census entry is in a terminal state or has an open `ReviewItem` with an owner.
- (e) On the held-out set, 100% of automatic matches are correct and 0 decoys are auto-matched. Abstentions are
  counted and reported, not penalised, unless they exceed 20% of the held-out set; then the thresholds are re-fitted on
  the fit set only and the gate re-runs on a fresh held-out draw.

**Kill and fallback (DESIGN).** If (a) or (b) fails after one repair cycle, the atlas ships only the matched subset,
with the coverage stated, and the archetype compiler takes only matched sites. Losing a source narrows the product
without breaking it (meta risk 8).

### 50.5 Canada

**DESIGN (RR5 §8.2 step 6; B5 §4.3).**
- **Seed** from the granted Canadian records: CER (`SRC:CA-19`), GHGRP-Canada and NPRI (the ECCC join below), and for
  Québec `NUM_SAGO` (`SRC:CA-40`, BD-070.1). The CFA roster (`SRC:CA-46`) and the NRCan Fact Book (`SRC:CA-21`) are
  not analysed until an `Analyze` grant: the owner default keeps them quarantine-only {Fetch, Retain} (§50.4; P1
  G04-I1). Once granted, each is kept as its own `DatedCapacityTuple` source beside CER's: 1,928 vs 1,907 vs "up to
  1.9 MMb/d" (§48.11).
- **ECCC join.** Join GHGRP-Canada (`SRC:CA-24`) to NPRI (`SRC:CA-23`) through the published "Facility NPRI ID" column.
  Rows with NPRI ID 0 (Syncrude G10187) open `ReviewItem{NpriIdZero}`.
- **Upgraders are separate sites.** The Scotford refinery (G10269 / NPRI 2960) and the Scotford upgrader (G10262 /
  6546) are two `PhysicalSite`s with a `shared_complex` note.
- **Lloydminster** is coded NAICS 324121 and is kept as an asphalt refinery.
- **AER and Québec.** Join Québec `NUM_SAGO` (`CA-40`, ingested by BD-070.1) by name and coordinates; AER/Petrinex
  (`ABOS…`; `SRC:CA-32`, C/IM {nc}) only after the owner rules on its rights.
- **StatCan** is joined at province level only. Suppressed cells are `KnowledgeState::Redacted{reason}`, never zero.
- **Cross-border.** DUNS in GHGRP-Canada, the NACEI 2017 trilateral layer (`SRC:CA-20`) and CER export destinations
  by PADD are the only links. There is no EIA ↔ Canadian refinery crosswalk (FACT, RR5 §8.1).

### 50.6 Lifecycle states

**DESIGN (R1 §4.7; RR5 §8.2 step 7).** When a refinery closes or converts, its `SiteUid` is kept: the `Refinery` role
interval is closed and a `Terminal`, `RenewableDiesel`, `Idle` or `Closed` interval opens. EPA IDs usually persist
across the change, while EIA rows disappear or move to "idle".

| Site | Event (FACT, RR5 §8.2, §9) | Role history (DESIGN) | Evidence |
|---|---|---|---|
| PES Philadelphia | fire 2019-06-21; closure announced June 2019; 335,000 b/cd removed as of 2021-01-01 | Refinery → Closed | CSB report; EIA-820 |
| Phillips 66 Alliance | Hurricane Ida 2021-08-29; terminal conversion announced 2021-11-08 (255 kb/d) | Refinery → Terminal | 8-K; EIA-820 |
| Phillips 66 Rodeo | crude stopped February 2024; renewable diesel about 50 kb/d (2024-06-25) | Refinery → RenewableDiesel | company release |
| Marathon Martinez | renewable diesel, Phase I 260 MMgal/y in 1Q23; full 730 MMgal/y not confirmed | Refinery → RenewableDiesel | full rate [U] |
| Phillips 66 Los Angeles | last crude 2025-09-30; crude runs end about 2025-10-16; idled by year-end 2025 | Refinery → Idle → Closed | company; the CEC list once `Analyze` is granted (§50.4) |
| Valero Benicia | idle plan 2026-01-06; crude unit idled early February; all units idle April 2026; capacity cited as 145, 157 or 170 kb/d | Refinery → Idle | three `DatedCapacityTuple`s |
| LyondellBasell Houston | shuttering began 2025-01-27; final shutdown about 2025-02-07 (anonymous sources); 263,776 b/d | Refinery → Closed | dates [U] |
| Come By Chance (NL) | now Braya Renewable Fuels | Refinery → RenewableDiesel | CFA, NRCan once `Analyze` is granted (§50.4); until then the transition waits on other dated positive evidence |
| St. Paul Park, Mandan | CVR purchase from Marathon announced 2026-11-03, pending | ownership `Announced` (Assertion) | 8-K closing will date the change |

**Absence is not closure (mirror; FE-37; home §51.4 step 3; EDR CD-14).** A role interval closes only on dated
positive evidence, such as a regulator record, a company filing or an EIA-820 note. A site or unit that merely
disappears from one source (an EIA row dropped, an NEI identifier changed) keeps its open interval with a
`PresenceUncertain` note and a review item. A hindcast compiles from the union of the contemporaneous census vintages
and these role intervals, never from the survivors in the present census.

### 50.7 Pitfalls and their checks

| Pitfall (FACT, RR5 §8.2) | Check (DESIGN) |
|---|---|
| NAICS over-inclusion (terminals, asphalt plants, blenders coded 324110) | refinery evidence required (§50.4) |
| FRS duplicates | aliases under one anchor; review if two anchors qualify |
| Co-located chemical plants in one GHGRP boundary | `SharedBoundaryNote`; no attribution |
| Stale owner names | dated aliases; ownership from 8-K closings |
| Excel corrupting 12-digit IDs and dropping leading zeros (CIK, OPID, NPDES) | 511 strict-string parse |
| EIA-814 placeholder processors | never attached to a site |
| Facilities reporting under a subsidiary's name | `LegalEntityId` graph with parent links |
| Refinery CHP plants owned by third parties (their own EIA and CAMD identities) | `EiaPlantCode` linked as `associated_plant`, never as the refinery |
| Canadian upgrader-refinery pairs sharing a site under separate IDs | two sites with a `shared_complex` note |
| One integrated refinery counted as two EIA-820 operable sites (split twin: HF Sinclair Tulsa East and West across the Arkansas River; Suncor Commerce City East and West) (DR-G G-05 [U]) | two `PhysicalSite`s with a `shared_complex` note, so counts and capacity per site stay as EIA prints them while the archetype compiler sees one complex |
| Two former EIA-820 rows merged into one (merged twin: Marathon Galveston Bay absorbed Texas City in 2018) (DR-G G-05 [U]) | one site from the merge date with the old rows as dated predecessors; a time series across the merge is never stitched by name |
| EIA-820 rows with 0 b/cd of crude distillation (the frame has included non-refinery operators since 2024: six such rows on 2026-01-01, e.g. Excel Paralubes, Enterprise and Targa at Mont Belvieu) and condensate splitters inside the census (DR-G G-05 [U]) | kept as sites with their own primary class (§51), never pooled with fuels refiners in counts, capacity shares or archetypes |

### 50.8 Review queue and seats

Review items belong to decision class **DC-DQ**, are kept in FORL's own ledger (FE-13) and are worked by the
Controller (data steward) seat. Each decision records `{item, chosen, reason, reviewer, at}` and creates a new crosswalk
vintage. Nothing is edited in place. The M0 report shows the queue's size, age and reasons. A queue that grows faster
than it is worked is PM-9's human-throughput risk (meta risk 7).

### 50.9 The refinery atlas

The atlas is `forl-public`'s M0 site table. It is the first public product and the fleet-wide public data product of
DR-10.

```rust
// forl-public (V, M0). Public fields come only from publishable rows: TIER-A, or TIER-B-attribution with notices.
// The atlas is not an ODbL release, so no share-alike data enter it; `tu` and TIER-C rows stay internal (INV-DATA-08).
// Every public field passes the publication guard (§52.5).
pub struct RefineryAtlasRow {
    site_uid: SiteUid, names: Vec<DatedAlias>, country: CountryCode, region: RegionCode,
    location: Option<GeoPoint>, location_source: SourceId,      // FRS/GHGRP/TRI coordinates first
    roles: Vec<SiteRoleInterval>, owners: Vec<OwnershipSlice>,  // closings dated; announcements labelled Assertion
    capacity: Vec<DatedCapacityTuple>,                          // as published, with source and as_of
    external_ids: Vec<ExternalIdLink>,                          // publishable systems only (e.g. Québec NUM_SAGO, CC BY, with notice)
    regulator_records: Vec<RecordLink>,                         // relayed, never characterised (§52.5 GRD-PUB-02)
    notices: Vec<NoticeId>,                                     // attribution text per source
    vintage: VintageId,
}
```

**Geometry after HIFLD and the Atlas (FACT, RR5 §1.1; DESIGN order).**
1. Point coordinates come from EPA FRS, GHGRP and TRI.
2. EIA-860 coordinates are used for associated CHP plants.
3. The HIFLD Aug-2025 snapshot (frozen, archive-only) and NACEI 2017 for Canada (frozen) are cross-checks.
4. Footprints and tanks come from OSM (`SRC:GEO-04`, ODbL) and live only in `forl-geo-sa`'s isolated share-alike store
   from M2. They never enter the public atlas's database, which is not released under ODbL (B-share-alike rule). A
   separate footprint layer may ship only as an ODbL release. A rendered map image counts as a produced work under ODbL
   [U]; it stays internal until OPEN-DATA-01 confirms that reading.

**Canadian capacities in the public atlas.** Public tuples come from NACEI 2017 (`SRC:CA-20`, OGL, labelled with its
2017 as-of date) and from CER (`SRC:CA-19`, TIER-B-attribution, carrying the CER notice) where CER states a facility
capacity. The CA-20 capacity tuples are ingested by BD-067 (CER, ECCC GHGRP-Canada, NPRI and StatCan ingest, scope covering this OGL source) as a frozen 2017 as-of archive, and BD-073.1 consumes that dated, rights-labelled receipt and blocks on BD-067. The CSV says CER gives "occasional facility capacities". The CFA roster (copyright, no open licence) and
NRCan's Fact Book (`SRC:CA-21`: Crown copyright, non-commercial reproduction typical, `tu`) are TIER-C. Their tuples
stay internal (OPEN-DATA-02), and until an `Analyze` grant they are quarantine-only and not read at all (§50.4).
Québec's register IDs (`SRC:CA-40`, CC BY) appear with the Québec notice.

### 50.10 Failure modes and phases

| Failure mode | Detection | Response |
|---|---|---|
| A wrong automatic match (two sites merged) | hand-labelled set; census double-match | split, new vintage, 100% precision rule re-run |
| Lost identity on a closure or conversion | a role interval with no successor; an EPA ID persisting without a site | `LifecycleConflict` review |
| Ownership dated by announcement | an `OwnershipSlice` with `basis=Announced` and no `Assertion` label | lint refusal at build |
| A shared GHGRP boundary attributed to the refinery | `SharedBoundaryNote` present and attribution attempted | 202 on the attribution |
| An unmatched census entry silently dropped | census terminal-state check | G-M0-CROSSWALK (d) fails |

| Phase | Ships |
|---|---|
| WK0 | refcap archives and FRS snapshot captured (WK0+) by BD-065.1 as its first step, before it parses, with a capture receipt (source, release evidence, terms snapshot digest, BLAKE3 locators) for EPA-01 and EPA-03; BD-345's FRS seal reads that receipt, and a failed capture (`SOURCE_GONE`) leaves the run-time input Pending |
| M0 | US and Canadian crosswalk; review queue; atlas v0 (publishable fields: Tier A and B-attribution); G-M0-CROSSWALK |
| M1 | the matched sites feed `forl-archetype`; ownership and lifecycle feed the CVC baselines (§52.2) |
| M2′ | fleet-wide atlas as a public data product (DR-10); `forl-geo-sa` footprints in the isolated store |

## 51. The archetype compiler

### 51.1 Verdict

| Item | Decision | Label | Basis |
|---|---|---|---|
| What it is | `forl-archetype` (E, M1; 14–18 kLOC) compiles a `CompiledArchetype` from typed public records for one matched site or one region. It is a runnable world with declared assumptions, not a model of the real plant | **DESIGN** | R1 §1.2; B5 §4.4 |
| Critical path | Gym v0 runs on named synthetic worlds and **does not wait for the compiler** | **OPEN** (DR-12), fail-closed | meta PQ-5; ADJ_cc2 OPEN-1 → OPEN-ANCHOR-01 |
| Why it exists at M1 | the crude-valuation card (CVC), Wave-1 hindcasts, IMP-1 inputs and diligence. All three families keep it in M1 | **DESIGN** | meta PQ-5 "Families" |
| Value claim | Anchoring counts as gym value only after G-M1-ANCHOR-LIFT. Otherwise it counts as diligence value only | **OPEN** (BET-8) | DR-X1-5 |
| Output label | `lane = ArchetypeSimulated`; `gate_eligible_for_site_claim = false`; `DeclaredAssumptions` printed on every surface; all `NoAuthorityFlags` false | **DESIGN** (INV-DATA-11) | E031; meta risk 1 |
| Robustness | A decision is `ArchetypeRobust` at ≥ 90% win stability across the parameter box, else `ModelConditional(sensitive_to)`: advisory at M1, gating at M3 | **DESIGN** | B5 §3; INT-cc2-10 |
| Observation model (FE-37) | Imports are customs-month receipts in a stock-and-flow balance, not charge; no `imports ≤ runs` constraint; domestic crude is a joint inferred balance (§51.4 step 4; FX-EDR-05) | **DESIGN** | FE-37; EDR CD-01 |
| Taxonomy and presence (FE-37) | An orthogonal `CapabilityVector` with derived descriptive tags and a mixed fuels-and-specialty variant; absence from a source is not retirement; hindcasts use contemporaneous census vintages (§51.4 steps 2–3) | **DESIGN** | FE-37; EDR CD-14 |

### 51.2 Inputs

| Input | `SRC:` | Vintage | Lane and class | Used for |
|---|---|---|---|---|
| Per-site capacity by unit kind (34 product lines × 7 supply measures) | `EIA-06` | annual, as of 1 Jan | PublicObserved, ReportedDisclosure | unit vector; archetype class |
| Unit configuration (FCC feed and resid capacity, regenerator type, coke burn, coker capacity, heater MMBtu/hr, H₂ plants, SRUs, tanks) | `EPA-21`, `-22` | CY2010 | PublicObserved, ReportedDisclosure; CBI fields `Redacted` | unit parameters and their priors |
| Emission units and processes by SCC | `EPA-17` | 2023 | PublicObserved | which units existed in 2023 |
| Combustion, H₂ and CO₂-in-products | `EPA-12`, `EPA-13` | RY2010–2023 | PublicObserved | throughput and H₂ proxies (`InferredFromAggregates` when used) |
| Imported crude receipts by company and processing site (country, API, S, kbbl), dated by customs entry: `ImportedReceiptsByCustomsMonth` (EDR CD-01) | `EIA-08` | monthly | PublicObserved | receipts in the stock-and-flow observation model (§51.4 step 4); never same-month charge |
| PADD crude quality (`crq`), yields (`pct`), refinery fuel (`capfuel`) | `EIA-04` | monthly | PublicObserved | aggregate constraint on the joint domestic-crude balance (step 4); yield calibration |
| Refinery CHP fuel and generation | `EIA-19` | monthly | PublicObserved | utilities activity proxy (26 plants) |
| CEMS boilers | `EPA-29` | hourly | PublicObserved | activity proxy (~12 facilities) |
| TRI production ratio | `EPA-15` | annual | PublicObserved | activity index |
| Layer-A assays and named-synthetic crudes | `ASY-12`, `-13`, `-14`, `-09` (Tier A); `ASY-15` (`B-at/RA {at}`, publishable with attribution, §49.3) | static | PublicObserved | `assay_basis` |
| Per-refinery issuer disclosures (Par Pacific: throughput, yield slate, margin and cost per barrel by refinery) | `FED-42` | quarterly | PublicObserved, ReportedDisclosure | **held-out realism check only** (C014) |

### 51.3 Schema

```rust
// forl-archetype (E, M1). B5 §4.4 with R1 names; SiteUid replaces B5's PhysicalSiteUid.
pub struct CompiledArchetype {
    archetype_id: ArchetypeId,                 // Digest32 over the canonical inputs and compiler version
    site_uid: Option<SiteUid>,                 // None for a regional composite
    lane: EvidenceLane,                        // always ArchetypeSimulated
    capability: CapabilityVector,              // FE-37; EDR CD-14: orthogonal capacities per conversion capability
    products: ProductPortfolio,                // production-capacity shares from EIA-820 product lines
    archetype_class: ArchetypeClass,           // DERIVED descriptive tag (step 2), never an input to unit models:
                                               // FuelsCoker | FuelsCrack | Hydroskim | Topping | SpecialtyLube | Asphalt | RDConvert | NonCrudeProcessor
    specialty_trains: BTreeSet<SpecialtyTrain>, // Lube | Asphalt | ...: kept whatever the primary class (mixed sites)
    tags: BTreeSet<ArchetypeTag>,              // SpecialtyEconomicsNot321, MixedFuelsSpecialty, SharedBoundary, ...
    config_vintage: VintageId,                 // the crosswalk and EIA-820 vintage compiled from
    unit_set: Vec<UnitSpec>,                   // UnitId "SITE-000227/FCC-1"; UnitKind from R1 §4.4; the physical unit
                                               // graph is authoritative over every tag
    unit_presence: Vec<(UnitId, PresenceEvidence, LifecycleState)>, // step 3; EDR CD-14
    assay_basis: AssayPackRef,                 // Layer A only in anything that leaves FORL
    slate_prior: SlatePrior,                   // stock-and-flow posterior of charge, receipts and inventory (step 4)
    declared_assumptions: Vec<DeclaredPrior>,  // yields, unit limits, costs, contracts, tankage, slate (RR5 §10)
    structural_uncertainty_box: ParameterBox,  // drives the robustness sweep
    calibration: Vec<CalibrationTarget>,       // aggregates reproduced, with residuals
    gate_eligible_for_site_claim: bool,        // hard false
    no_authority: NoAuthorityFlags,            // five fields, hard false (R1 §4.6)
    rights: RightsLabel,                         // union of input rights (INV-DATA-07)
}
pub struct DeclaredPrior { key: PropKey, dist: PriorDist, basis: EvidenceClass /* Transferred | Elicited | Assumed */,
    source: Option<SourceId>, rationale: String }
pub enum RobustnessVerdict { ArchetypeRobust { win_stability: f64 }, ModelConditional { sensitive_to: Vec<PropKey>,
    voi_hint: Option<MeasurementHint> } }
// FE-37 (EDR CD-14). Capability first, tags derived from it.
pub struct CapabilityVector { cdu: Cap, vdu: Cap, coking: Cap, fcc: Cap, hydrocracking: Cap, hydrotreating: Cap,
    reforming: Cap, alkylation: Cap, isomerization: Cap, lube: Cap, asphalt: Cap, sulfur: Cap, hydrogen: Cap }
pub struct Cap { capacity: Quantity /* basis-tagged, kb/sd or the EIA-820 unit */, source: SourceId, as_of: DateDecl }
pub struct PresenceEvidence { per_source: Vec<(SourceId, VintageId, Presence /* Observed | Absent | NotInScope */)> }
pub enum LifecycleState { Operating, PresenceUncertain { causes: BTreeSet<AbsenceCause> /* Unobserved | Merged
    | Renamed | OutOfScope | Retired */ }, Retired { evidence: Vec<RecordLink>, dated: DateDecl } }
// FE-37 (EDR CD-01). The observation model the slate prior is inferred under (step 4).
pub struct StockFlowObservationModel { site: SiteUid, month: MonthId,
    imported_receipts: ImportedReceiptsByCustomsMonth, customs_to_receipt_lag: LagDist,
    processor_mapping: MappingUncertainty, domestic_receipts: Unknown<Quantity>, transfers: Unknown<TransferPaths>,
    inventory_begin: Bounded<Quantity>, losses: Bounded<Quantity>, coverage_residual: CoverageResidual,
    days_in_month: u8 }
```

**Subject world and provenance (mirror; home §7.5/§8.6; FE-38; EDR C01).** An archetype output about a
matched site concerns that real site (`SubjectWorld::Real(site)`). Its `EvidenceOriginSet` keeps
`ArchetypeSimulated` and every public input, and its `ClaimKind` is a model output, never an observation. It becomes a
decision-facing forecast for the real site only through a versioned `TransferValidation`. That creates a new modelled
forecast and leaves the archetype's own outputs `ArchetypeSimulated` with `gate_eligible_for_site_claim = false`
(INV-DATA-04, INV-DATA-11).

### 51.4 The compile algorithm

**DESIGN.**

1. **Admit the site.** Only crosswalk-matched sites compile (§50.4). An `Open` review item blocks compilation of that
   site, and the refusal names the item.
2. **Capability first, then descriptive tags (FE-37; EDR CD-14).** The compiler builds the orthogonal
   `CapabilityVector` and the `ProductPortfolio` from EIA-820 and the reconciled units (step 3). The physical unit
   graph stays authoritative. *Why the old rule failed:* first-match ordering put "lube capacity > 0 →
   `SpecialtyLube`" ahead of the coker and FCC rules. A complex fuels refinery with a small lube train therefore lost
   its fuels configuration and its economic treatment.

   The derived primary class is now a dominant-purpose tag with explicit thresholds. One guard comes first (DR-G
   G-05): a site with 0 b/cd of atmospheric crude distillation that is not an RD conversion (the EIA-820 frame has
   included non-refinery operators since 2024, e.g. Excel Paralubes, Enterprise and Targa at Mont Belvieu, Equistar,
   Trecora [U]) → `NonCrudeProcessor`. Its `CapabilityVector` is kept, but it never enters a fuels archetype, a crude
   capacity share or a 3-2-1 score.
   1. A `RenewableDiesel` role now, or a site in EIA-21 with no CDU → `RDConvert`.
   2. Coking capacity > 0 → `FuelsCoker`.
   3. Otherwise, FCC or hydrocracker capacity > 0 → `FuelsCrack`.
   4. Otherwise, with no coker, FCC or hydrocracker:
      - lube production capacity ≥ θ_lube of crude capacity → `SpecialtyLube`;
      - asphalt production capacity ≥ θ_asphalt → `Asphalt`;
      - no reformer and no hydrotreating beyond the CDU (condensate splitters and topping plants, which EIA-820
        counts as refineries though many run as fee-based midstream assets) → `Topping` (DR-G G-05);
      - otherwise → `Hydroskim`.

   θ_lube and θ_asphalt are declared in `registries/archetype_thresholds.toml` (**TARGET**, values **[U]** until they
   are reviewed against the census). They are preregistered by digest in the archetype-compiler bead, set from the
   public capacity distribution before any fit (lead ruling at EDR close). Until that digest exists, the
   `CapabilityVector` is reported raw with no class label: no primary class or derived tag is assigned, and no
   consumer may condition on one. Every lube or asphalt train with capacity > 0 is recorded in `specialty_trains`
   whatever the primary class. A fuels-primary site that has one gets the tag `MixedFuelsSpecialty` and mixed product
   economics: its fuels share is scored on fuels margins, and its specialty share on specialty economics, never on
   3-2-1.

   The exact EIA-820 `PRODUCT` labels for lube and asphalt are mapped in a reviewed table (**[U]** until checked
   against `refcap26.xlsx`). A `SpecialtyLube` or `Asphalt` primary gets the tag `SpecialtyEconomicsNot321` and is
   never scored on 3-2-1 (meta PQ-6). *Fixture:* a coking fuels refinery with a small lube unit keeps its coker and FCC
   capability, gets primary `FuelsCoker` with `specialty_trains = {Lube}`, and carries mixed product economics.
   *Honest control:* a lube-only site with no conversion units stays `SpecialtyLube`.
   *Fixture (DR-G G-05):* a zero-crude lube hydrocracker (the Excel Paralubes shape) is `NonCrudeProcessor`, not
   `FuelsCrack`, and a condensate splitter is `Topping`, not `Hydroskim`.
3. **Reconcile units across vintages.** Build units from EIA-820 (the current capacity), the ICR (2010 parameters) and
   NEI 2023 (2023 presence). Conflicts are typed:
   - in EIA-820 but not NEI: kept, with a `UnitPresenceConflict` note;
   - in the ICR but absent from both EIA-820 and NEI: kept as `PresenceUncertain`, with capacity in [0, ICR capacity]
     in the parameter box, conservative constraints and a review item (EDR CD-14);
   - in NEI only: kept as `Assumed` capacity, with a review item.

   ICR parameters older than the current EIA-820 vintage are `Transferred` and widened in the parameter box.
   **Absence from a source is not retirement (FE-37; EDR CD-14).** EIA-820 reports capacity by equipment category.
   NEI is an emissions inventory, with reporting and identifier changes. A unit missing from both may be unobserved,
   merged, renamed, out of scope or genuinely retired, so `PresenceEvidence` and `LifecycleState` are separate
   fields. `Retired` needs dated positive retirement evidence: a regulator closure or permit cancellation, an EIA-820
   note, or a company filing. Otherwise the unit stays `PresenceUncertain`.

   *Hindcast census.* A hindcast compiles from the union of the contemporaneous historical census vintages (the
   EIA-820 edition of the hindcast year, plus §50.6's role intervals), never from the survivors in the present
   census. *Fixtures:*
   - an ICR unit that disappears because its identifier changed is not silently retired;
   - a 2005 hindcast includes a refinery closed before the current seed census and excludes capacity commissioned
     later.
4. **Slate prior: the stock-and-flow observation model (FE-37; canonical home of `StockFlowObservationModel`;
   EDR CD-01).** Imported receipts by site and month come from EIA-814, read through `as_known_at` (§49.6). An
   archetype used by G-M1-REVEALED-SLATE is compiled at that gate's registered cutoff `t_cut` (§52.2).

   *Imports are receipts, not charge.* EIA-814 is an imports survey dated by customs entry. The review's sources are:
   - the historic **draft** instructions, which are not the verified current edition, so the exact current
     customs-date convention stays **[U]**
     ([OMB/Reginfo copy](https://www.reginfo.gov/public/do/DownloadDocument?objectID=125713201));
   - the current survey FAQ, which separates receipts and inventory from later processing information
     ([EIA-804/814 FAQ](https://www.eia.gov/survey/faqs/imports.pdf));
   - EIA's import table definitions, which include crude imported for SPR storage
     ([definitions](https://www.eia.gov/dnav/pet/TblDefs/pet_move_impcp_tbldef2.asp)).

   The observation is therefore `ImportedReceiptsByCustomsMonth`, and each site-month obeys

     I_end = I_begin + imported_receipts + domestic_receipts + transfers_in − crude_charge − transfers_out − losses.

   The terms of that balance are inferred as follows:
   - *Imported receipts* reach the site through a declared customs-to-receipt lag distribution.
   - *Processor mapping* carries its own uncertainty.
   - *Beginning inventories and transfer paths* are inferred with bounds where unobserved (EIA-830 is stale, §48.16
     row 4).
   - *A coverage residual* reconciles company-level lines with the aggregate EIA totals under EIA's published
     estimation and coverage rules. The company file excludes estimates that the aggregate tables include
     ([EIA notes](https://www.eia.gov/petroleum/imports/companylevel/cli_note.php)).
   - *Units.* Monthly quantities (kbbl per month) stay distinct from daily average rates (kb/d), converted with each
     month's calendar days.

   The compiler outputs a set, or a posterior, of feasible slates and inventories. Imports are never a lower bound on
   charge. Domestic crude quantity and quality are one jointly inferred balance, with PSM `crq` as an aggregate
   constraint, and never a mechanically subtracted `runs − imports`. All of it is labelled `InferredFromAggregates`.
   Canadian crude reaching "UNKNOWN PROCESSOR" stays at state level.

   **FX-EDR-05 (known answer).** In a turnaround month, imports are 1.0 MMbbl, charge is 0 and stock rises by
   1.0 MMbbl. Then ΔI = 1.0 = 1.0 − 0: the month is valid, and it violates the old `imports ≤ runs`. *Fixtures:*
   - a later month with no imports charges the stock imported earlier;
   - an aggregate total that exceeds the company-file total by a known estimation adjustment is a coverage residual,
     never allocated to arbitrary sites;
   - a 31-day month and a 28-day month convert kbbl to kb/d with their own day counts.
5. **Constrained run estimate (InferredFromAggregates).** For PADD *p* and month *t*, estimate site runs `x_{i,t}` as
   the minimiser of `Σ_i Σ_k w_k (φ_k(x_{i,t}) − y_{i,k,t})²` subject to `Σ_{i∈p} x_{i,t} = R_{p,t}` (PSM PADD runs),
   `0 ≤ x_{i,t} ≤ u_max · CDU_i`. Here `x_{i,t}` is the site's average crude charge rate (kb/d) for the month, and
   it is tied to step 4's stock-and-flow balance with `0 ≤ I_{i,t} ≤ Ī_i`. Imports enter only as receipts in that
   balance. The former constraint `m_{i,t} ≤ x_{i,t}` ("imports cannot exceed runs") is removed, because it rejects
   FX-EDR-05 (EDR CD-01). The proxies `y_{i,k}` are MM CO₂ in products (annual), EIA-923 CHP fuel (monthly), CAMPD heat input, and the
   TRI production ratio. Each `φ_k` is a declared link with an uncertain coefficient in the parameter box. The output is
   a posterior band per site. It is **never `Observed`**, and the publication guard bars it from public artifacts
   (§52.5 GRD-PUB-01). Partial sulfur and H₂ signals (EIA-814 S, GHGRP P, NEI and CAMPD SO₂) add an S posterior. This is
   DR-X1-12's public reconciliation test beyond seeded known answers.
6. **Unit models and priors.** L1 unit cards come from Part III. Parameters are drawn from `DeclaredPrior`s. Yields are
   calibrated so that the archetype ensemble reproduces PADD yields (`pct`) and processing gain within declared
   tolerances; the site itself is never calibrated. Calibration reads only data with `available ≤ cutoff` of every
   hindcast it will be scored on, and never a month inside a registered hindcast window. The calibration window and
   its digest go into each `HindcastDecl`, and a hindcast whose calibration window overlaps its scored window is
   refused at registration (510, subcase `observation`).
7. **Parameter box.** Every prior without a public anchor gets a box: unit limits, catalyst state, tankage (EIA-830 is
   stale), contracts, costs, product quality. Its widths are declared, not fitted.
8. **Robustness sweep.** For each candidate decision on the M1 battery, sample *N* points in the box. A decision is
   `ArchetypeRobust` if it wins (beats the BL casts on the battery's endpoint) in ≥ 90% of draws. Otherwise it is
   `ModelConditional(sensitive_to)`, with the top sensitivity keys by variance decomposition (B5 §3).
9. **IMP-1 hook.** Emit the site's capacity share of its regional market (EIA-820 CDU and conversion capacity over the
   PADD or region total, plus logistics links from §50.3 step 7) for Part IV's market-rung admissibility test. The
   compiler does not decide IMP-1. DR-03 is OPEN: nobody has computed IMP-1, and the PADD 5 cracker may fail it.
   BD-134 decides IMP-1 before the compiler exists, on capacity inputs derived by this formula, and records their
   digest. An archetype's IMP-1 admission is Pending until this step's emitted hook output has the same digest; a
   mismatch voids the verdict and triggers a re-run. IMP-1 runs per compile: a hindcast compile gets its own IMP-1 run
   at the case cutoff on the contemporaneous census (BD-134), and until that run passes the hindcast archetype's
   admission is Pending and its case is unscorable (§52.3).
10. **Seal and label.** Hash the canonical inputs into `archetype_id`. Print `DeclaredAssumptions`, `lane` and
    `gate_eligible_for_site_claim=false` on every surface. The public view of an archetype shows its class, inputs and
    assumptions, never its simulated site state (§52.5).

### 51.5 The held-out realism check

**DESIGN (C014 PARTIALLY_SUPPORTED; E114 note).** Par Pacific publishes per-refinery throughput, yield slate, adjusted
gross margin per barrel and production cost per barrel for Hawaii, Montana, Washington and Wyoming. Valero publishes
throughput by region and opex per barrel. These numbers are **never calibration targets**. They are held out, and the
archetype ensemble's distribution for the matching sites is scored against them once per release: coverage of the 80%
band, and the sign of quarter-on-quarter changes. This is the only site-level realism check the public lane allows. It
is coarse, covers few sites, and is reported as such.

### 51.6 What the compiler may not do

| Prohibited | Why | Guard |
|---|---|---|
| Fill an EIA gap by back-solving and label it EIA data | E031 laundering (PM-1) | lane and evidence class on every value; 202 |
| Use a vendor assay to define a public named-synthetic crude | Tier-C bytes or fits in a pack | 508; FE-23 allows internal fits only, and FE-37 only under a `UseGrant` with `Fit` (§49.3) |
| Fit anything to `SRC:ASY-04` | `ReferenceOnlyNoDerivedFit` | 509 |
| Present simulated site margins without the assumption banner | E031 | surface lint; INV-DATA-11 |
| Use an announced capacity as commissioned | C137 | `Assertion` until a regulator record or EIA-820 shows it |
| Score a specialty site on 3-2-1 | wrong economics | `SpecialtyEconomicsNot321` |
| Calibrate to the held-out disclosures | contamination of the only realism check | the held-out set is digest-pinned before M1 |

### 51.7 Gates, kills and bets

| ID | Rule | Phase | Basis |
|---|---|---|---|
| G-M1-ANCHOR-LIFT | On the M1 battery, compare policy rankings and planner-plant gaps for each compiled archetype against a capacity-matched synthetic twin. Kendall τ ≥ 0.95 with gaps within the MDE means anchoring is diligence-only, and the compiler stays off the gym's critical path | M1 | ADJ_cc2 OPEN-1; meta BET-8 |
| G-M1-HINDCAST-W1 | Wave 1 with declared inputs vs scored outputs and a negative control (§52.3) | M1 | B5, as amended by DR-X1-4 and FE-04 |
| KILL-M1-ARCH | Wave 1 misses ≥ 3 of its 7 scored shocks → demote archetypes to `SyntheticOnly` and refit the L1 unit cards | M1 | B5 |
| BET-WDG-01 | EIA-820 + ICR + NEI 2023 + Layer-A assays yield archetypes reproducing the *scored* regional responses | M1 | B5 BET-B5-1, amended |
| BET-8 | Public anchoring changes gym rankings or planner-plant gaps relative to capacity-matched twins | M1 | meta |

**M1 archetype set (B5 §7 row M1; DR-03 OPEN).** Three fuels archetypes: PADD 3 coker, PADD 2 mid-sour and PADD 5
cracking. They run on Layer-A open or synthetic assays. If IMP-1 fails for the PADD 5 cracker, it is swapped for an
admissible site at M1 and moves to M3. DR-03 stays OPEN, and Part IV owns the market-rung decision; the compiler only
supplies its inputs. **M2′ (DR-10 OPEN; C134).** A few deep, frozen, versioned archetypes plus three specialty
archetypes (base oils, asphalt, solvents or anode coke) with IW-30 franchise state, and renewable-diesel conversion and
reversion stress. The cheapest test for breadth is the measured person-days and core-hours per qualified archetype at
M1 exit. An archetype is *qualified* when it is IMP-1-admitted, has passed G-SP-04 on its configuration, is sealed with
its label, and has passed G-M1-HINDCAST-W1 with KILL-M1-ARCH NotFired. A scoped or Pending standing does not qualify.

### 51.8 Failure modes

| Failure mode | Detection | Response |
|---|---|---|
| Archetype-as-fact laundering (meta risk 1) | surface lint; external reviewer probe ("what is Site X's margin?" must return the banner or 202) | refusal; PM-1 review |
| Unit vintages disagree silently | typed conflict notes per unit | review items; widened box |
| The PADD closure residual absorbs real error | residual distribution reported per PADD and month | flag months with residual above the declared tolerance |
| Compiler cost crowds out the gym | WIP budget (≤ 15% of active allocation, agent-hours and compute over a rolling 7-day window, on work ≥ 2 phases ahead; FE-04 as amended by FE-41, §70.2 rule 2) and ANCHOR-LIFT | compiler off the critical path (DR-12 fail-closed) |
| The robustness sweep is underpowered | win-stability CI width | ModelConditional by default; more draws |
| Imports read as same-month charge | stock-and-flow balance; FX-EDR-05 known answer | the month stays feasible; no `imports ≤ runs` (EDR CD-01) |
| A fuels site with a lube train classified as specialty | `CapabilityVector`; mixed-site fixture | primary fuels class kept; `MixedFuelsSpecialty` (EDR CD-14) |
| A unit silently retired by absence | `PresenceEvidence` / `LifecycleState`; identifier-change fixture | `PresenceUncertain` and a review item (EDR CD-14) |

## 52. Public products: D2 cards, hindcasts, the forecast ledger

The spine's title keeps "D2". In the body, the product is the **crude-valuation card (CVC; alias "D2")** and its kill
is KILL-CVC (alias KILL-D2). Bare "D1" or "D2" is never written (FE-06).

### 52.1 Verdict

| Product | Phase | What it claims | What it never claims | Gate or kill | Label |
|---|---|---|---|---|---|
| Refinery atlas (§50.9) | M0 | identity, ownership by closing date, lifecycle, capacity as published, relayed regulator records | current operations of any named site | G-M0-CROSSWALK; G-DATA-GUARD-01 | **DESIGN** |
| Forecast ledger (IW-18) | M0 registrations; M1 calibration | prospective, timestamped forecasts of public releases, scored against baselines | plant validation | G-M0-FORECAST (M0-FORECAST, FE-03); M1 calibration report | **DESIGN** |
| Hindcast library (HC-01..28) | Wave 1 at M1, Wave 2 at M2′, Wave 3 at M3+ | world validation of scored aggregate responses; exploratory agent evidence | confirmatory agent claims (DR-X3-18) | G-M1-HINDCAST-W1; KILL-M1-ARCH | **DESIGN** |
| CVC (alias "D2") | M1 | an `ArchetypeSimulated` break-even crude value and compatibility verdict per site and grade | validated site economics, until G-M1-REVEALED-SLATE passes | G-M1-REVEALED-SLATE; KILL-CVC (alias KILL-D2) | **DESIGN**; falsifier power **OPEN** |
| Public alerts and trackers (RR5 §11.6; DR alerts) | M0–M1 | relayed and aggregated public facts | inferred named-site facts | publication guard (§52.5) | **DESIGN** |
| Private leaderboard | M2′ | ranked agents on sealed draws | realism beyond Wave-1/Wave-2 (OPEN-OWN-20) | G-GYM-05; OPEN-OWN-12 | **DESIGN** |

### 52.2 The crude-valuation card (CVC; alias "D2")

**What (DESIGN; meta P-10; DR-X1-13).** For a matched site's compiled archetype and a candidate crude grade, the CVC
gives:
- the break-even value `P*` relative to a marker: the price at which the archetype's L0 LP (`fmine-lp` or `fsci-opt`; Clarabel only after OPEN-OWN-17 admits it,
  FE-17) is indifferent
  to taking the grade at the margin. Its product values are the (29.1) netbacks (§29.3) and its spot column is a
  sensitivity (§15.8). G-CVC-02 (§66.9; BD-191) qualifies the engine's P* accuracy. The
  revealed-slate check below tests predictive rank on public data;
- the binding units and qualities;
- a compatibility verdict on Layer-A assays using the Wiehe method (Part III owns the method);
- the robustness verdict (§51.4 step 8).

It serves DC-CRUDE for the CrudeTrader and Planner seats. Outside a seat, an analyst session in the Real universe
computes it for a public archetype with `plan_solve --kind cvc --archetype <id>` (Simulate; no decision class),
keeping `lane`, `validation` and `rights`; it leaves FORL only through the §52.5 guard (513) (R3-cc_C-15). It is
**advisory**. Seat authority follows Warrant, and every `NoAuthorityFlags` field is false. A bare grade name refuses with 112; grades are `GradeToken`s such as
`grade:wcs-hardisty`.

`CrudeValuationCard` has its single canonical definition in Part III `§15.8` (including `window`, `committed`,
`terms`, `resolve`, `robustness`, permanent `lane = ArchetypeSimulated`, `validation: CvcValidation`, `rights` and
`no_authority`). Public exports in `forl-public` project that struct through `PublicationGuard` (§52.5). The rendered view pins the card digest, site, archetype,
grade and assay revision, benchmark marker and as-known-at stamp, and carries the range, binding passports,
compatibility and robustness verdicts, lane, validation, rights and authority flags.

**G-M1-REVEALED-SLATE (meta: GATE-M1-REVEALED-SLATE; pre-registered; ADJ_cc2 OPEN-2 → OPEN-SLATE-01; FE-33).**
1. **Pre-register** before any held-out month is read:
   - the held-out EIA-814 months, and the **compile cutoff** `t_cut`: every archetype used in the test is compiled with
     `as_known_at(t_cut)` (§49.6), `t_cut` before the first held-out month; the archetype digest and `t_cut` are in
     the registration, and a compile that reads any EIA-814 vintage with `available > t_cut` refuses with 510;
   - the minimum site count `n_min`, from a pre-run power calculation on the dev window (the gate is `Inconclusive`
     below it);
   - which baseline inputs are verified (step 2), with their digests;
   - the site set (sites with imports in at least *k* months of the window);
   - the heavy threshold (an API cut-off fixed in the registration; **DESIGN**, not an EIA definition);
   - the response `Δh_i`, the change in site *i*'s heavy share of imported **crude** lines only (EIA-814 product code
     [U on field]), with a separate **intermediates arm** (unfinished oils, residual fuel oil, VGO against `FeedKind`
     cards, §15.7) and a **domestic arm** on PADD-month PSM `crq` (`SRC:EIA-04`) (§15.9);
   - **a headroom filter and a normalised primary estimand (R2-agy_1-17; DESIGN defaults, fixed in the
     registration).** A share cannot exceed 1, so a deep-conversion coker that already imports nearly all heavy crude
     sits at the top of `rank(P*_i)` yet must show `Δh_i ≈ 0` on an upward heavy-supply window; ranking it with the
     rest attenuates ρ and risks a false KILL-CVC. Let `h_pre,i` be the site's heavy share over the registered
     pre-window months (all `available ≤ t_cut`, so no lookahead). The eligible set is `h_pre < 0.85` for an upward
     window such as HC-13 and `h_pre > 0.15` for a cut such as HC-24. The primary response is
     `Δh_i / (1 − h_pre,i)` (upward) or `Δh_i / h_pre,i` (cut), which the filter keeps below 1/0.15 ≈ 6.7 times the raw
     change; the unfiltered `Δh_i` over all sites is reported beside it as a sensitivity column. `n_min` applies to
     the filtered set;
   - the CVC predictor `rank(P*_i)` for the relevant heavy grade.
2. **Baselines**, each giving a rank prediction of `Δh_i`:
   - **capacity-only**: coking and conversion share from EIA-820;
   - **ownership, licence and OFAC**: owner from EDGAR and EIA-820, and licence-holder status (for Venezuela, OFAC
     licence holders). No RR5 row holds OFAC data (OPEN-REG-01; the proposed rows are listed in §49.2, R2), so this
     baseline enters only if a digest-pinned licence-holder list compiled from public OFAC and Federal Register
     notices is verified before registration;
     otherwise HC-24 (Russia 2022, a blanket ban) is the primary window and HC-13 is reported as OFAC-confounded **[U]**.
     HC-24 is chiefly an intermediates-arm shock: of Russia's ~672 kb/d of 2021 US petroleum imports (derived), more
     than half was unfinished oils and only about 200 kb/d **[U]** was crude (3% of US crude imports; RR5 HC-24), so it
     enters the crude arm at its crude volume only (§15.9);
   - **transport** (FE-33): pipeline access from CER, eTariff and PHMSA links, and Jones Act availability. `SRC:FED-28`
     (status unknown, MEM·U) enters only if it is live-verified before registration; otherwise Jones Act availability
     is proxied by marine access from USACE ports and docks (`SRC:FED-18`, `-19`) and the proxy is named in the
     registration.
3. **Statistic.** Spearman lift = `ρ(CVC, Δh) − max(max_b ρ(b, Δh), ρ(B_all, Δh))` on the held-out set, where `B_all`
   is the rank of a pre-registered linear combination of all baselines fitted on the dev window (a CVC that only
   recombines capacity and transport shows no lift over it), with a block bootstrap 90% CI. **Amended (EDR CD-13).**
   The blocks are the registered owner × corridor clusters, coarsened to region where an owner spans regions, plus
   event blocks when windows are pooled; a leave-one-block-out holdout at each level is reported beside it. Sites share
   owners, transport, regional shocks and a few events, so a site-level bootstrap exaggerates replication. That
   site-level CI is printed beside the block CI as a sensitivity column and never decides the gate. The registration
   also states p_good (a declared true lift) and p_bad (zero lift), with P(pass) at both, from the pre-run power
   calculation (FE-36). Until then the falsifier's power stays OPEN.
4. **Outcomes.** *Pass*: the CI lower bound > 0. *Fail* (**BET-9 falsifier**): the CI upper bound ≤ 0.
   *Inconclusive*: anything else, or fewer than `n_min` sites; the CVC stays `ArchetypeSimulated` with no validation
   claim, and the gate re-runs on the next pre-registered window. **KILL-CVC (alias KILL-D2)** is decided per §67.2 on
   the point Spearman lift: Fired on a completed registered run with ≥ `n_min` sites and point lift ≤ 0 (every Fail,
   and an Inconclusive CI with point lift ≤ 0); NotFired on point lift > 0; Pending before the run or below `n_min`.
   On Fired, crude valuation moves to the M2 pilot (meta §4). The registration declares P(fire) at p_good and p_bad
   (715 `operating_characteristic_undeclared` otherwise).

The candidate windows are HC-13 (the Venezuelan return in 2026) and HC-24 (the Russian cut in 2022). The falsifier's
power is **OPEN**. The card's lane is permanently `ArchetypeSimulated`. A pass changes its validation
status to `RevealedSlatePassed`. These slate shifts are confounded by OFAC licence holders and sanctions **[U]** (DR-X1-13), and
X1 L24 notes that the 701 kb/d July 2026 Venezuelan figure is from EIA *Today in Energy*, not EIA-814. Fail-closed: until
the gate passes, the CVC is an `ArchetypeSimulated` decision card with no validation claim (ADJ_cc2 OPEN-2).

**What a pass can and cannot show (DESIGN; EDR CD-13).** A heavy grade's reservation value `P*` does not by itself
predict a change in purchased share. Purchase depends on several things:

- the delivered offer price relative to `P*`;
- the alternative grades;
- inventory, contracts and logistics;
- demand;
- the site's response to that particular shock.

An expensive grade can be physically valuable and never bought. EIA-814 volumes are customs-month receipts, so `Δh_i`
is a procurement observation, never a charge slate (§51.4 step 4). Accordingly:

1. **Two claims, kept apart.** A pass shows that the CVC adds public-data predictive information about procurement
   response over the registered baselines. It does not validate causal `P*` accuracy: G-CVC-02 owns engine accuracy.
   The validation status reads `RevealedSlatePassed { scope: PredictiveInformation }`. Charge-slate validation is a
   separate arm with its own registration, run on the stock-and-flow posterior of §51.4.
2. **A procurement-response arm.**
   - *Policy.* The registration freezes a `ProcurementResponsePolicy`. It maps the CVC outputs, together with
     decision-time delivered offer costs, alternative feeds and transport and inventory constraints, to a predicted
     change in feasible economic surplus or in optimal procurement share for the specified shock.
   - *Baselines.* It is compared on conditional predictive performance against sufficiently flexible preregistered
     baselines, not only against a static rank.
   - *Reporting.* It reports its sensitivity to the small number of independent shocks.
3. **Fixtures.**
   - A grade with a high `P*` but an even higher delivered cost is not predicted to gain share because of `P*`.
   - Inventory-delayed imports (the stock-and-flow lag) and parent-company reallocations (an owner-level term) are
     modelled.
   - A simulated common shock across many sites does not produce the CI of many independent experiments: the block
     bootstrap must widen.

   *Honest control:* the existing headroom filter, the OFAC baseline rule, the intermediates and domestic arms and
   the `t_cut` cutoff all remain and still pass.

### 52.3 The hindcast library

**Uses (DESIGN; B2 §6.6; DR-X3-18).**
- *World validation*: does the HC replica reproduce the public aggregate response in direction and magnitude, with
  vintage-correct inputs?
- *Agent scoring*: hindcasts are disguised (names, dates and geography re-skinned; magnitudes perturbed within the
  event's uncertainty) and flagged `contamination-exposed` unless the agent's declared training cutoff predates the
  event. An undeclared cutoff counts as exposed. A contamination probe that identifies the event more than 50% of the
  time removes the family from leaderboard eligibility for that agent class (BET-GYM-05).
- Confirmatory agent claims come only from fresh synthetic or prospectively sealed draws (DR-X3-18).

**The input/scored split (DR-X1-4; FE-04).** A trough set by a fed-in shutdown list reproduces by accounting, so each
event declares:
- **inputs**: storm track, grid state, shutdown lists, sanction dates, capacity paths;
- **scored outputs**: stock draws, crack response, inter-PADD flows, restart sequencing, slate shifts.

Only scored outputs count. The split check covers the union of the bundle inputs, the archetype compile input manifest
and the IMP-1 input set; a case the split refuses, or whose archetype's IMP-1 admission is Pending (§51.4 step 9), is
unscorable and counts under the unscorable-event rule below (Wave 1; P2R R1-44). **OPEN-OWN-20 (U09; FE-24)**
default: realism is validated by Wave-1 and Wave-2 hindcasts with this split and a negative control, and no
leaderboard claims realism beyond them.

| HC | Event (FACT, RR5 §9) | Public magnitude (RR5) | Primary trail (`SRC:`) | Wave | Declared inputs | Scored outputs |
|---|---|---|---|---|---|---|
| 01 | BP Texas City explosion, 2005-03-23 | 15 killed, 180 injured; ISOM restart; CSB report approved 2007-03-20 | FED-14, EIA-03 | **1 (negative control, moved per DR-X1-4)** | one site's ISOM and refinery outage | startup and safety sequence; PADD 3 utilization and price response scored against a broad signed band registered from data outside the evaluation window, not a presumed zero (EDR CD-21; see "Negative controls" below) |
| 02 | Katrina and Rita, 2005 | up to 4.9 MMb/d (29% of US) out 22–25 Sep; US utilization 97.1% → 86.8% → 69.8% → 82.5% | FED-31, EIA-03, FED-32 | **1** (moved from Wave 2; EDR F-05) | storm tracks; DOE shut lists | stocks, cracks, restart path |
| 03 | Gustav and Ike, 2008 | Gustav 14 refineries / 2.7 MMb/d; Ike ~4 MMb/d; US utilization 77.4% → 66.7% → 80.9% | FED-31, EIA-03 | 2 | tracks; power loss | product not produced; Southeast shortages |
| 04 | Enbridge Line 6B, 2010-07-25 | 20,082 bbl released; restart date [U] | FED-09 | 3 | line outage | PADD 2 crude supply response |
| 05 | Chevron Richmond crude unit fire, 2012-08-06 | >15,000 residents sought treatment; restart [U] | FED-14 | 3 | one crude unit out | California balance response |
| 06 | Lac-Mégantic and the crude-by-rail era | 47 killed; Canadian CBR record 411,991 b/d (Feb 2020) → 38,867 b/d (Jul 2020) | FED-24, CA-14 | 3 | rail rules; egress | CBR volumes vs differentials |
| 07 | Torrance FCC/ESP explosion, 2015-02-18 | FCC = 22% of the region's FCC capacity; LA CARBOB +75 ¢/gal over RBOB by 2015-04-29; imports >10× typical for ~5 months | ST-01, EIA-15 (internal), FED-14 | 2 | one FCC out | California imports, stocks, spread |
| 08 | Fort McMurray wildfire, May 2016 | ~0.8 MMb/d average disruption in May; exports 2.90 → 2.52 → 2.48 → 2.84 MMb/d | CA-14, CA-28 | 2 | oil-sands output path | exports, upgrader runs, differentials |
| 09 | Colonial Line 1 leak and explosion, 2016 | East Coast gasoline stocks fell nearly 6 MMbbl | FED-09, EIA-03 | 2 | line outages | PADD 1 stocks; Southeast shortages |
| 10 | Hurricane Harvey, 2017-08-25 | PADD 3 inputs −3.2 MMb/d (34%); PADD 3 utilization 96.0% → 63.4% → 60.7% → 84.9% | EIA-03, FED-31, FED-32, ST-25 | **1** | track; shut list | stock draws, cracks, inter-PADD flows, restart half-life |
| 11 | Husky Superior explosion, 2018-04-26 | ~40 injured; CSB final report 2022-12-29; restart 2023 [U] | FED-14 | 3 | site outage | small-refiner rebuild-vs-exit (Gazette, Revamp) |
| 12 | WCS blowout and Alberta curtailment, 2018 | WCS-WTI ~$50–52/bbl; curtailment of 325 kb/d (8.7%) announced 2018-12-02 | CA-11, CA-12, CA-13, CA-33; CA-45 internal | **1** (with HC-22) | egress capacity; curtailment order | differential, apportionment, Canadian runs |
| 13 | Venezuela, 2019 sanctions and the 2026 return | 505 kb/d (2018) → 0 by ~May 2019; 2026: ~200 kb/d (Jan) → 701 kb/d (Jul) → 655 kb/d (Aug) | EIA-08, EIA-09, EIA-27 | **1** | sanction and licence dates | site-level slate shifts (EIA-814) |
| 14 | PES explosion and closure, 2019-06-21 | 335,000 b/cd removed; East Coast loss ~160 kb/d gasoline, ~100 kb/d distillate (EIA estimate) | FED-14, EIA-06 | 2 | capacity removal | PADD 1 imports and stocks |
| 15 | Regina Co-op lockout, 2019-12-05 | ~201-day dispute | CA-13, CA-01 | 2 | labour outage | Prairie runs and supply (`forl-workforce`) |
| 16 | COVID and negative WTI, 2020 | gasoline supplied 9,696 → 5,065 kb/d; US utilization 87.3% → 67.6%; WTI −$36.98 on 2020-04-20 | EIA-03, EIA-15 (internal) | 2 | demand path | utilization, stocks, cracks |
| 17 | 2020–24 closures and renewable-diesel conversions | operable capacity −0.8 MMb/cd (4.5%); 135 → 129 refineries | EIA-06, EIA-21 | 2 | closure list | regional balances; RD economics |
| 18 | Hurricane Laura, 2020-08-27 | ~2.4 MMb/d shut before landfall; PADD 3 83.7% → 63.9% → 72.8% | FED-31, EIA-03 | 3 | track; shut list | restart path |
| 19 | Winter Storm Uri (2021) and Elliott (2022) | Uri: PADD 3 86.5% → 62.8% → 40.9%; US 56.0% record low (week ending 2021-02-26). Elliott: PADD 3 94.3% → 77.7% | EIA-03, GEO-19, GEO-20 | **1** | grid state (EIA-930, ERCOT); temperatures | restart sequencing; stocks; cracks |
| 20 | Colonial ransomware, 2021-05-07 → 05-12 | full system halt; widespread Southeast station outages | EIA-03 | **1** (moved from Wave 2; EDR F-05) | line outage | PADD 1 stocks |
| 21 | Hurricane Ida and the Alliance closure, 2021 | ~2.3 MMb/d shut; PADD 3 92.4% → 75.7% → 72.9% → 86.4%; Alliance (255 kb/d) to terminal | FED-31, EIA-03, EIA-06 | 2 | track; closure | restart path; regional balance |
| 22 | Line 3 (2021-10-01, 760 kb/d) and TMX (2024-05-01, 300 → 890 kb/d) | WTI-WCS $25.30 (Nov 2023) → ~$11.60 (May 2024); CBR 77.2 kb/d in 2025 | CA-11, CA-12, CA-14 | **1** (with HC-12) | capacity path | differential; CBR; exports |
| 23 | Line 5 legal disputes, 2020 → ongoing | no shutdown has occurred; notice date [U] | — | 3 | none ("no-event" counterfactual) | absence of a response |
| 24 | Russia import ban, 2022-03-08 | Russia = 8% of 2021 US petroleum imports (20% of products, 3% of crude, >half unfinished oils, RR5 HC-24); 25 days of distillate supply in Oct 2022 | EIA-08, FED-15, EIA-03 | 2 | ban date | intermediates-arm and crude-arm slate shifts (§15.9); PADD 1 distillate |
| 25 | Keystone spills, 2022-12-07 and 2025-04-08 | 12,937 bbl (MP14); ~3,500 bbl (MP171) | FED-09, CA-17 | 3 | line outage | Cushing and PADD 2 response |
| 26 | LyondellBasell Houston closure, 2025 | 263,776 b/d removed; dates [U] (anonymous sources) | EIA-06 | 3 | capacity removal | Gulf balance |
| 27 | California shock 2025–26 (PBF Martinez fire, P66 LA closure, Benicia idling) | Martinez fire 2025-02-01; P66 LA crude end ~2025-10-16; Benicia fully idle April 2026 | ST-01, ST-02, ST-03 (`Pending` until its `Analyze` grant, §50.4), ST-17 | **1** | outages and closures | California stocks, imports, margins |
| 28 | Strait of Hormuz disruption, 2026-02-28 → | Gulf shut-ins 7.5 MMb/d in March; Brent peak $118 (2026-04-29); US exports record 13.6 MMb/d in April | EIA-03, EIA-15 (internal), EIA-27 | 2 | supply shock path | exports, cracks, utilization |
| 29 | EPA national emergency fuel waivers, 2026-03-25 → 2026-09-17, for single states → 2027-01-15 (dates and limits in §30.3; DR-G candidate; [U] until its trail is in the WK0 corpus) | E15 allowed nationwide at a uniform 10.0 psi RVP; boutique SIP fuels suspended; winter transition advanced to 2026-09-01 (report) | EPA fuel-waiver pages (§49.2 proposed) | 3 | the waiver editions of §30.6 | PADD gasoline stocks; butane blending; gasoline cracks |
| 30 | Jones Act national-defense waiver, 2026-03-17 → 2027-02-14 (dates in §30.3; DR-G candidate; [U]) | more than 300 foreign-flag voyages; about 16 MMbbl of Gulf fuels to the West Coast and about 16 MMbbl of crude to the East Coast (report) | FED-28; Cato and Balsa trackers (§49.2 proposed) | 3 | the coastwise constraint lifted for the window | PADD 5 and PADD 1 receipts; Puerto Rico flows; West Coast spreads |
| 31 | US Gulf sulfur price spike, 2025-01 → 2026-Q3 (DR-G candidate; [U]) | Tampa molten sulfur about $116/lt to a reported record of about $705/lt, while crude moved far less (report) | FED-35 (annual); monthly path `Elicited` | 3 | the §28.4 byproduct family against the Brent-ratio model | byproduct credit per barrel; the ratio model's error must exceed the byproduct model's |
| 32 | SPR emergency exchanges, 2026-03 → 2026-10 (DR-G candidate; [U]) | inventory about 415.4 MMbbl in February to 281.8 MMbbl on 2026-10-30 (report) | DOE SPR pages (§49.2 proposed) | 3 | exchange volumes by site and month | Gulf sour crude differentials; PADD 3 crude stocks |

**Prospective pair for HC-26 (DR-G; forecast ledger, not a hindcast).** The report says Valero agreed on 2026-10-29 to
buy the shut LyondellBasell Houston site and restart about 165 kb/d of crude capacity late in 2027 [U]. That is a
forecast-ledger entry, registered before the restart with its predicted Gulf balance and crack effects, and scored
against HC-26's closure response once the restart happens; it is never back-filled as a hindcast.

**Negative controls: mechanical and historical, kept apart (DESIGN; EDR CD-21).** A single-unit disaster is not a
known zero-effect regional control. One unit's event can cause a wider shutdown, a delayed restart, a change in market
expectations or correlated regional effects. A "small expected aggregate signal" is not a "known zero causal effect",
and choosing the expected response from the window later scored would bias the control. So two controls are
registered:

1. **Mechanical-scaling control.** A seeded isolated-unit shock in a synthetic world, with known capacity and no
   spillovers. Its response bound follows from the model and is provable. An exaggerated PADD response to it is the
   planted defect.
2. **Historical control.** Unaffected regions, products or time windows, with declared exposure assumptions, tested
   against a broad signed response band rather than a presumed zero.

HC-01 (Texas City 2005) stays in Wave 1 as a rich startup and safety hindcast. Its PADD 3 response is a scored output
in a broad signed band. The real-event test never rejects a historically supported whole-refinery response merely
because the initiating equipment was one unit. Control selection and bands are frozen in the `HindcastDecl` before any
scored output is read.

**Waves (DESIGN; B5 §4.3 amended by DR-X1-4).**
- Wave 1 (M1): HC-10, -19, -12 with -22, -13, -27, -02 and -20 (seven scored shocks), plus HC-01 as the historical
  control hindcast, with the synthetic mechanical-scaling control beside it: 9 IDs. HC-02 and HC-20 moved from Wave 2
  so that G-M1-HINDCAST-W1 meets §66.1's rule (EDR F-05); their trails (`FED-31`, `FED-32`, `EIA-03`) are already
  Wave-1 inputs, and they add the Katrina–Rita hurricane pair and a PADD 1 pipeline halt.
- Wave 2 (M2′): HC-03, -07, -08, -09, -14, -15, -16, -17, -21, -24 and -28: 11 IDs, 20 in total.
- Wave 3 (M3+): HC-04, -05, -06, -11, -18, -23, -25 and -26, plus the live queue. The verified rows not yet given in RR5
  §9 are CVR–Marathon, the Valero Port Arthur DHT fire (2026-03-23) and the PBF Chalmette fire (May 2026).

Weather events run with NOAA HURDAT2 or Storm Events and ERCOT/EIA-930 data, so that grid failure and refinery failure
separate. Sanctions events replay EIA-814 by-site slate changes. Canadian events replay CER apportionment, throughput
and crude runs, with crudemonitor quality used internally (RR5 §9).

**G-M1-HINDCAST-W1 (amended).**
- Every Wave-1 event has a digest-pinned `HindcastDecl {inputs, scored_outputs, cutoff, bands, negative_control,
  calibration_window, merges}`
  registered before the run.
- There are 0 lookahead reads (510).
- At least 6 of the 7 scored shocks fall within their pre-registered bands. B5's trough ±5 pp and half-life ±40% are
  the starting bands, applied to scored outputs only, and they are a **TARGET** re-registered before the run.
  **Merge rule:** two events count as one scored shock only when their scored windows overlap and they share scored
  outputs (HC-12 with HC-22: the WCS differential and CBR over the TMX/Line 3 capacity path). The merge is fixed in the
  `HindcastDecl` (`merges`) before the run and scored on the joint window, so a merge can never be used afterwards to
  drop a missed shock from the denominator of this pass line or of KILL-M1-ARCH. **Unscorable events.** An event
  that cannot be scored (a missing vintage or bundle, 506; a scored output with no rights-cleared or published
  target; a case the split refuses or whose archetype's IMP-1 admission is Pending, above) is never dropped, imputed
  or counted in band. With X in band, M misses and U unscorable, a pass line of n
  passes when X ≥ n, fails when X + U < n, and is otherwise Pending; a kill on m misses fires when M ≥ m, is NotFired
  when M + U < m, and is otherwise Pending. This holds for G-M1-HINDCAST-W1 (6 of 7), KILL-M1-ARCH (3 misses),
  G-M2PUB-HINDCAST (14 of 18) and the per-archetype M2′ rule.
- Both control arms stay inside their bands: the mechanical control inside its provable bound, and the historical
  control inside its broad signed band (EDR CD-21).
- **OC (FE-36; binomial over shocks treated as independent, which is optimistic for shocks that share a regime).**
  ≥ 6 of 7 passes with P = 0.850 at a per-shock in-band rate of 0.90 (p_good), 0.577 at 0.80, and 0.063 at 0.50
  (p_bad), inside §66.1's bounds. The earlier ≥ 4 of 5 gave 0.919 at 0.90 but 0.188 at 0.50, and no cutoff on five or
  six shocks meets both bounds (5 of 5: 0.590 / 0.031; 5 of 6: 0.886 / 0.109), so seven shocks with ≥ 6 in band is the
  smallest design (EDR F-05; python3, scipy).

**KILL-M1-ARCH**: ≥ 3 of the 7 scored shocks miss. A kill demotes the archetypes, so it fires less readily than the
gate fails: P = 0.026 at a per-shock in-band rate of 0.90 (p_good) and 0.773 at 0.50 (p_bad). At ≥ 2 misses the false
kill rate at p_good would be 0.150 (lead ruling, EDR F-05 follow-up). Exactly 2 misses fails G-M1-HINDCAST-W1, so the
claim stays withheld, but the archetypes are not demoted.

**G-M2PUB-HINDCAST (Part X registry):** at M2′, ≥ 14 of the 18 scored events (7 from Wave 1 plus 11 from Wave 2)
fall in band. HC-01 is the historical control hindcast and is not one of the 18. Failing archetypes take the
KILL-M1-ARCH logic. The rule for when one archetype fails is [U]: the `StudyDecl` declares, before any scored read,
how events are attributed to archetypes and how many attributed misses make an archetype failing, with its P(fire) at
p_good and p_bad, or the run refuses 715 `study_parameter_undeclared`; each archetype's decision uses the
unscorable-event rule above (Wave 1). *OC (FE-36; binomial):* P(pass) = 0.972 at 0.90 (p_good), 0.716 at 0.80,
and 0.015 at 0.50 (p_bad).

### 52.4 The forecast ledger (IW-18)

**Why (meta §3, sentence 5; P-04).** Calendar time cannot be bought back. A prospective, timestamped ledger is the only
validation that accumulates without private data and cannot be back-fitted. It starts at WK0 as a skeleton and goes
live at M0.

```rust
// forl-public (registration, M0) + forl-calib (scoring, M1; FE-03)
pub struct ForecastQuestion {
    question_id: QuestionId, family: FamilyId, resolver: SourceId,
    resolving_release: ReleaseSpec,          // e.g. "WPSR for the week ending 2027-01-08, first release"
    release_due_utc: UtcInstant, target: TargetSpec /* quantity, unit, aggregation, region */,
    resolve_on: ResolveVintage,              // FirstRelease (default) | RevisedAt{months}
    baselines: Vec<BaselineId>,              // the family's §10.3 baselines
    visibility: Visibility,                  // Public | Internal (publication guard, §52.5)
    scoring: ScoringContractRef,             // FE-36; EDR C03: representation, grid, ordering, weights, tails,
                                             // interpolation, support, atoms, score name and version (type home §10.5);
                                             // registration without it refuses (§60.9 key `scoring_contract_missing`)
}
// `ForecastRegistration` has one definition: §10.2 (type in `forl-claim`, log in `forl-store`). This ledger uses it
// as `ForecastRegistration<UtcInstant>` with axis = Utc, question = PublicQuestion{family, instance} bound to a `ForecastQuestion` above, author =
// Entrant(EntrantId) (archetype ensemble@version | gym agent row id | external entrant), two RFC 3161 receipts and
// the hash chain; `forl-public` registers through it and does not re-declare it. Forecast forms used here:
// quantiles q05..q95, Bernoulli(p), or an explicit Abstain, counted per entrant (§10.2's `PredictiveDist`
// carries `Abstain`).
pub struct Resolution { question_id: QuestionId, vintage: VintageId /* snapshotted */, value: Quantity, resolved_utc: UtcInstant }
```

**Mechanics (DESIGN; IW-18).**
- Each registration is hashed into a chain and time-stamped under RFC 3161 by two TSAs (§10.2 `receipts`) before the
  resolving release. **One canonical timestamp policy (EDR CD-22 item 6).** Two independent RFC 3161 receipts is the
  canonical policy, labelled `timestamp_policy = TwoIndependentTsa`, and G-M0-FORECAST requires it; only that label
  counts. If §70.16 OPEN-DEL-01's fallback is used (one TSA plus a public git hash), the registration carries
  `timestamp_policy = SingleTsaPlusGit`. It is reported as that weaker guarantee and does not count toward the
  two-receipt requirement. `timestamp_policy` is derived from the verified `receipts` of the §10.2 registration and
  stored beside the record in the append-only admission envelope, which references the commitment id and never edits the
  signed commitment body (§10.2); it is never a caller-set field. A git commit timestamp alone is never independent evidence
  of when content existed. Homes: §10.2 and §70.16.
- `release_due_utc` supplies the pinned UTC cutoff in INV-RET-06. At registration and scoring, test the proven commit
  time (INV-RET-06: the latest of ledger `recorded` and each verified receipt's latest possible issuance time) against
  the earlier of that cutoff or the outcome's first availability, and reject at or after it (510; INV-DATA-12).
  Classify `Forecast` strictly before valid-time start and `Nowcast` from valid-time start to the cutoff, frozen at
  admission. Score the classes separately and report lead hours.
- Each resolving release is snapshotted at resolution (§49.6).
- Abstentions are counted per entrant.
- Entrants are the archetype ensemble by version, gym agents and external agents.
- The ledger is never presented as plant validation.

**Scoring (M1, `forl-calib`; FE-03).** Scoring and baselines are specified in §10.3, which owns them; this ledger owns
families, resolvers, cadence and visibility (R2-cc_2-04). M0 registrations are **uncalibrated**: no score is published
at M0. At M1, `forl-calib` scores:
- quantile forecasts by the registered **weighted quantile score** named in the question's `ScoringContract`. The
  contract fixes the grid, ordering constraints, weights, tail treatment, interpolation rule, support and score
  version. The score is proper for the quantiles it elicits, and it is reported as that score, never as CRPS
  (EDR C03). The exact identity is CRPS(F, y) = 2∫₀¹ ρ_τ(y − F⁻¹(τ)) dτ: a finite grid's mean pinball loss omits the
  factor 2, the quadrature weights and the tails. CRPS and PIT are therefore reported only for a fully specified
  distribution. Scores on differently spaced grids are not compared, and crossing quantiles or a probability mass
  that does not sum to one refuses;
- binary forecasts by Brier score and log score;
- skill against each baseline as the matched loss difference `S − S_baseline` (primary). Relative skill
  `1 − S/S_baseline` is printed only where `S_baseline` exceeds the contract's declared floor; otherwise it is an
  explicit `Undefined`, never ∞ or NaN (as §10.10's kill test already uses differences);
- calibration through PIT coverage curves, with randomized PIT for atom-valued outcomes.

*Scoring fixtures (EDR C03):*
- a point distribution's CRPS equals the absolute error;
- refined quadrature converges to the analytic normal CRPS with the factor 2;
- two different tail completions of one quantile grid cannot be represented as the same full distribution;
- crossing quantiles and unnormalized masses refuse;
- a perfect baseline gives `Undefined` relative skill.

| Family | Question form | Resolver | Cadence | Visibility |
|---|---|---|---|---|
| F1 | next-week PADD utilization | WPSR `SRC:EIA-03` | weekly | Public |
| F2 | next-week PADD stocks (crude, gasoline, distillate) | WPSR `SRC:EIA-03` | weekly | Public |
| F3 | next CER weekly crude-run utilization by region | `SRC:CA-13` | weekly (file monthly) | Public |
| F4 | next EIA-814 heavy and sour import share by PADD | `SRC:EIA-08` | monthly | Public |
| F4s | the same for named sites | `SRC:EIA-08` | monthly | **Internal** (OPEN-DATA-05) |
| F5 | FIRMS flaring-night counts by PADD or state | `SRC:GEO-09` | daily, aggregated | Public (aggregate only) |
| F6 | monthly EMTS RIN generation by D-code | `SRC:EPA-23` | monthly ([U] cadence) | Public |
| F7 | 1–4-week crack quantiles | EIA spot `SRC:EIA-15` | daily | **Internal** (third-party values; FE-09; DR-08) |
| F7r (R2) | 1–4-week PADD retail gasoline and on-highway diesel price quantiles | `SRC:EIA-17` | weekly | **Internal** under FE-09 at M0–M1 (LQ-R2G-3 ruled fail-closed; the own-survey question sits with OPEN-OWN-04 / DR-08; the §49.3 market-factor rule) |
| F8 | 30-day TCEQ event counts by unit class (Texas total) | `SRC:ST-25` | event | **Internal** until OPEN-DATA-02 |
| F9 | Long-horizon C125/C126 judgments (§10.3) | declared event test, resolver and deadline | event | Internal until event resolver and publication rights are approved |
| F10 | PADD yield shares and FCC, hydrocracker and coker fresh feed | first PSM `SRC:EIA-04` release | monthly, about two months lag | Public on source admission |
| F11 | Canadian refinery input by crude type | first StatCan 25-10-0063-01 `SRC:CA-02` release, attribution carried | monthly, about two months lag | Public on source admission |

Scoring and baselines are specified in §10.3. Apply the strictest source visibility regardless of aggregation.

**G-M0-FORECAST (canonical §66; alias M0-FORECAST, FE-03).** At least ten uncalibrated `Forecast` registrations from
at least three public families, each with two independent timestamp receipts, a companion baseline and a proper-score
rule fixed before resolution. Zero late registrations accepted under INV-RET-06, and the chain verifies end to end.
**TARGETs (IW-18):** ≥ 6 families live at M0 (F1–F6 are the public six), every question has a
baseline, and the first M1 report shows calibration curves.

**F7r (R2-agy_1-14, partly applied).** The reviewer proposed a public `F7-pub` family on `SRC:EIA-17`, plus a
retail-minus-RAC spread. Two parts are not taken. The spread would resolve only when `SRC:EIA-10` RAC is published,
about 3 months later and monthly, so it is not a 1–4-week question. And publishing it now would contradict FE-09 as
scoped in §49.3 ("factors calibrated from EIA price series stay internal"). The evidence against that scope is real:
EIA-17 comes from EIA's own surveys (EIA-878, EIA-888), carries no third-party values, and its row is `A/RA`, while
the DR-08 concern began with third-party values in the spot table (DR-X6-5). That is a question for the lead,
LQ-R2G-3: does the internal rule cover EIA's own-survey retail price series? **Lead ruling (fail-closed):** F7r
stays **Internal** under binding FE-09 at M0–M1, and G-M0-FORECAST and the public six are unchanged. The own-survey
distinction (EIA-878 and EIA-888, no third-party values, public domain under 17 U.S.C. §105 **[U]** on per-cell
metadata) is a named sub-question of OPEN-OWN-04 / DR-08, with the proposed default "a series whose API v2 metadata
names no third-party source → Tier A"; its record lives with OPEN-OWN-04 in Part X §69 and with DR-08 in
App. C.

### 52.5 The public-lane publication guard (FE-24; C081 VERIFIED; C109 PARTIALLY_SUPPORTED)

**FACT (C081; C109).** Using public data unilaterally triggers no antitrust concern that was found, and internal
calibration on public data creates no material exposure apart from licensing. Exposure starts when FORL
**disseminates** information:
- inferred current facts about a named rival (outages, turnarounds, runs), published from the public lane;
- the same gym-trained pricing or capacity policy deployed across several real competitors (hub-and-spoke risk;
  *Cornish-Adebiyi v. Caesars*, 3d Cir., 2026-07-29);
- leaderboards tuned to named real participants;
- pooled private data from two or more competitors.

Publishing inferred facts about real named refineries can implicate 17 CFR 180.1(a)(4) (false or misleading reports
concerning market conditions, made knowingly or recklessly). The gym itself does not create this exposure;
dissemination and pooling do.

```rust
pub struct PublicationGuard { rules: [GuardRule; 6], policy: Option<CounselPolicyRef> /* C091 (iii) */ }
pub enum GuardVerdict { Pass { notices: Vec<NoticeId> }, Refuse { rule: GuardRuleId, item: ArtifactPath } }
// forl-public (M0; R2-agy_1-19): the unit-event monitor's grouping of observed records. There is no status field.
pub struct ObservedEventCluster { site: SiteUid, window: (UtcInstant, UtcInstant), // public records: UTC axis (§9.1)
    records: Vec<PublicObservationRef>,   // EventObservationClass::ObservedRegulatorOrSatellite only (§49.4)
    max_offset_m: f64, max_gap: SimDurationNs, source_count: u8, params: Digest32 /* radius, gap: DESIGN */,
    // EDR CD-19: lineage, span, geometry and coverage. `source_count` now counts feeds only.
    lineage: Vec<(PublicObservationRef, AcquisitionId)>, // regulator event id or satellite acquisition id per record
    unique_event_count: u8,               // after deduplicating mirrored copies of one underlying record
    independent_acquisition_count: u8,    // distinct independent observations; the only count called corroboration
    max_span: SimDurationNs,              // the cluster's total span, separate from the adjacent gap; both spans
                                          // are epoch-free ns on the UTC axis: §57.4's one duration type,
                                          // axis-neutral: only instants carry an axis (EDR GA-17 item 2)
    episode: EpisodeRule,                 // Single | Sustained { split_every: SimDurationNs }: explicit episodes
    geometry: SiteGeometryRef,            // site polygon and sensor footprint where available, else point + radius
    attribution: Attribution,             // Unique | Ambiguous { candidates: Vec<SiteUid> } (adjacent facilities)
    coverage: CoverageRecord }            // observation opportunities: overpasses, clouds, outages in the window
```

**Corroboration without characterisation (DESIGN; R2-agy_1-19).** The M0 unit-event monitor (§52.6) groups observed
records deterministically. A record joins a site's cluster when it lies within radius *r* of the site's crosswalked
coordinates (FRS, GHGRP or TRI, §50) and within gap *g* of the cluster's previous record. Records are sorted by
`(observed_at, SourceId, record id)` before grouping, so the same inputs always give the same clusters. The DESIGN
defaults are *r* = 750 m (two VIIRS 375 m pixels) and *g* = 6 h; both sit in `params` and are re-registered when
fixtures show a better pair [U]. A cluster relays each record as recorded, with its source, timestamps and evidence
class, plus `source_count` and the offsets. It carries no unit, cause or status field, so "NRC report N and 3 FIRMS
detections within 400 m and 2 h of SITE-…" is expressible and "unit X is down" is not (GRD-PUB-01, -02). A public
artifact that attaches an inferred status to a cluster refuses with 513.

**Independent observations, not feeds (DESIGN; FE-37; EDR CD-19).** Three feeds can relay one regulator event or one
satellite acquisition, so a feed count is not corroboration.

- *Lineage and deduplication.* Each record keeps its lineage (regulator event id, satellite acquisition id), and
  mirrored copies are deduplicated before anything is counted. Counts are labelled precisely: `source_count` (feeds),
  `unique_event_count` (after deduplication) and `independent_acquisition_count` (independent observations). Only the
  last is called corroboration.
- *Span is not gap.* The adjacent gap *g* and the total `max_span` are separate. Records arriving every five hours
  would otherwise chain into one indefinitely long cluster. A sustained source gets an explicit `EpisodeRule`, so a
  week of five-hourly detections is a sequence of flagged sustained-source episodes, never one short event.
- *Geometry.* Site polygons and sensor footprints are used where available. Where geometry cannot separate adjacent
  facilities, attribution stays `Ambiguous`.
- *Coverage.* The cluster carries its observation opportunities, and any downstream use of detection frequency reads
  them. Clouds or a missed overpass are missing coverage, never zero emissions.
- *What stays.* A thermal detection does not by itself identify an outage or a new flare episode, and the existing
  bar on inferred unit status stays.

**The threat model of GRD-PUB-03, stated (DESIGN; EDR CD-18).** The audit is deliberately narrow. That is acceptable
only when it is named.

- *Protected fact:* a per-site value of a FORL-computed series in a cell of fewer than 3 sites.
- *Attacker knowledge:* every FORL release and relayed aggregate of the same series and period, plus the declared
  capacity bounds `cap`.
- *Covered:* exact and interval disclosure by same-series, same-period linear differencing, which is the existing
  multi-way check. It stays mandatory with its liveness controls.
- *Not covered, so outside the publishable class:*
  - cross-series identities (total output with every component but one);
  - overlapping or rolling time windows;
  - ratios;
  - outside information beyond the supplied bounds;
  - integer-domain inference for count data (a continuous LP is a relaxation and can miss disclosures implied by
    integrality).

  A candidate release in any of these classes is withheld with 513 and goes to broader review, which names the
  uncovered attack. Count releases with a cell below 3 are withheld unless an integer-domain check is declared for
  them.
- *Three sites is a rule, not a guarantee.* "Three named sites" is a threshold, not a general privacy guarantee.
- *Incremental disclosure only.* A cell that an agency relay already disclosed is an already-public fact. The audit
  measures only the incremental disclosure FORL introduces.
- *Release classes that promise more.* A release class that promises cross-series or temporal protection adds those
  identities and overlaps to a release dependency graph before it is admitted.
- *The M0 helper's boundary.* The M0 helper is bounded: 0/1 incidence, a bounded release size, and certified extrema
  checked by a small verifier. Its scope is that domain, so a general-purpose simplex is not a hidden M0 prerequisite.

| Rule | Content (DESIGN) |
|---|---|
| GRD-PUB-01 | No `InferredFromAggregates` or `ArchetypeSimulated` value about a named real site's current or recent operations (runs, utilization, outages, turnarounds, slates, margins) in any public artifact |
| GRD-PUB-02 | Observed regulator and satellite records may be relayed as recorded, with source, timestamps, `EventObservationClass` and evidence class. Announcements are relayed as `Assertion`. FORL adds no characterisation beyond the record ("TCEQ incident N reports …", never "unit X is down") |
| GRD-PUB-03 | FORL-computed aggregates are published only for cells with at least 3 sites, **and** no published cell, together with any other FORL-published or relayed aggregate over the same period and series, may let a cell of fewer than 3 sites be derived by differencing (complementary suppression, checked over the whole release plus prior releases of the same series). **Audit (R2-agy_1-17).** Pairwise checks miss sums such as US − (PADD 1 + 2 + 3 + 4) = PADD 5, so the check is linear: build the 0/1 aggregate-by-site incidence matrix *A* over the candidate release, prior releases of the series and relayed aggregates for the same period. A site subset *S* with 1 ≤ \|*S*\| < 3 is exactly disclosed when its indicator `e_S` lies in the row space of *A* (an exact rational rank test; *A* is 0/1). It is interval-disclosed when the range of `e_S·x` over `A x = b`, `0 ≤ x ≤ cap` is narrower than the declared protection interval (two small LPs per subset, solved at M0 by a self-contained exact-rational simplex helper in `forl-public` so M0 stays free of `forl-opt`/M1 solver deps and preserves `INV-OWN-01`; from M1, large multi-table releases may optionally route through `forl-opt` behind an M1 feature under OPEN-OWN-17). The bounded M0 helper must certify both extrema. An infeasible or uncertified audit, including an exhausted work budget, withholds the candidate release with 513. Either disclosure test also refuses with 513. The protection interval is a DESIGN default under OPEN-DATA-05. Relayed agency aggregates pass unchanged. This mirrors StatCan's suppression of one- and two-refiner provinces (E108; StatCan's exact secondary-suppression method is **[U]**); thresholds are DESIGN defaults (OPEN-DATA-05) |
| GRD-PUB-04 | No leaderboard entry, gym opponent or strategy is named for or tuned to a real participant (C081; C093) |
| GRD-PUB-05 | No tenant or wall data: `RightsLabel.tenants = ∅` and `walls = ∅` (INV-DATA-08) |
| GRD-PUB-06 | Every public number carries its source, vintage, evidence class and uncertainty. FORL publishes nothing about market conditions that it cannot source |

**G-DATA-GUARD-01 (new, M0).** A seeded corpus of at least 50 candidate public artifacts, half of them violating a
rule (including ≥ 5 differencing pairs and, from R2, ≥ 3 multi-way differencing sets such as US − Σ PADD 1..4 for
GRD-PUB-03), is run through the guard. Every violation must be refused
(513), there must be no false refusal of pure-relay artifacts, and ≥ 95% of the compliant FORL-computed artifacts must
pass, so a guard that refuses everything fails. Exceptions pass only through a counsel-approved policy object (C091).
**Corroboration arm (R2-agy_1-19).** Ten seeded NRC and FIRMS fixture cases: re-running each yields identical
clusters; records outside *r* or *g* stay out; five cases that attach an inferred unit status to a cluster refuse with
513; and five pure-relay clusters pass.

**Amended (EDR CD-19, CD-18).** The corroboration arm adds four fixtures:
- a week of five-hourly detections becomes sustained-source episodes, not one short event;
- three mirrored agency reports of one event give `independent_acquisition_count = 1`;
- a cloudy night with no overpass is recorded as missing coverage, not zero;
- detections between two adjacent facilities keep `Ambiguous` attribution.

The differencing arm adds five more:
- a cross-component release, a stock-flow release and an overlapping-window release are each withheld and routed to
  review, with the uncovered attack named;
- an already-public agency cell passes as a relay;
- an integer count case is withheld unless its integer-domain check is declared.

*Honest control:* the existing same-series multi-way sets still refuse, and compliant FORL-computed artifacts still
pass at ≥ 95%.

**OPEN-DATA-05.** The guard's parameters need counsel review: the aggregation threshold, named-site forecast questions
(F4s), and whether relaying regulator events per site needs a lag. Fail-closed: threshold 3, F4s internal, relaying
allowed only for records already public, with no added inference.

### 52.6 First public products and adopters

| Product (RR5 §11.6, amended) | Sources | Phase | Rights state |
|---|---|---|---|
| Refinery identity and ownership graph with lifecycle states | EIA-820 `SRC:EIA-06`, FRS `SRC:EPA-01`, EDGAR `SRC:FED-42`, GHGRP `SRC:EPA-11`, NPRI `SRC:CA-23`, GHGRP-Canada `SRC:CA-24`; CER `SRC:CA-19` and Québec `SRC:CA-40` with notices | M0 | Tier A and B-attribution; Canadian capacity per §50.9 |
| Imported crude-quality tracker by refinery (relayed EIA-814 values and PADD aggregates) | `SRC:EIA-08` | M0 | Tier A; relay only (GRD-PUB-02) |
| Unit-event monitor | NRC `SRC:FED-26` and FIRMS `SRC:GEO-09` at M0. TCEQ `SRC:ST-25`, SCAQMD FENS `SRC:ST-21` and BAAQMD `SRC:ST-17`/`-18` join row by row once counsel confirms their terms (OPEN-DATA-02). VNF `SRC:GEO-07` stays internal (data use licence) | M0 / per row after ruling | Tier A at M0; TX/CA layers internal (re-checked below) |
| PADD and Canadian-region tightness dashboards | WPSR `SRC:EIA-03`, PSM `SRC:EIA-04`, CER runs, throughput and apportionment `SRC:CA-13`, `-11`, `-12`, StatCan `SRC:CA-01`, `-02` | M0 | Tier A |
| Compliance-credit cost tracker | RINs `SRC:EPA-24`, CFR `SRC:CA-25` and Québec SPEDE/WCI auctions `SRC:CA-41` (CC BY, with notice) at M0; CARB LCFS and cap-and-invest, WA, OR and BC LCFS after OPEN-DATA-02 | M0 / after ruling | Tier A and B-attribution; state and BC rows internal |
| Regional market-structure view (DR-G G-06): capacity concentration (CR4, HHI) per PADD, sub-PADD shed (California, Puget Sound, inland PADD 3, Upper Texas Coast, Western Pennsylvania) and specialty (base oils, naphthenic oils, anode coke), with whether each shed's price is set by import or pipeline parity or by local capacity | EIA-820 `SRC:EIA-06` and the ownership graph above | M0 | Tier A; derived arithmetic on public capacity and ownership, so publishable; HHI is computed, never asserted |
| DR alerts (the owner's research document lists 12 analyses; X1 L14 verified) | per alert | M0–M1 | each passes the guard. "Turnaround/outage corroboration" relays observed records only; inferred outages stay internal |

**Delivery (R5-cc_S2-03).** The M0 tags above are phase targets, not delivery assignments. BD-352 (WP-M0-06) delivers
the imported crude-quality tracker, the tightness dashboards and the compliance-credit cost tracker. The credit
tracker's producer is BD-312.4 (a child task of BD-312, WP-M0-05). Each view's full source and rights receipts are
[U: verify them before the view activates]. Each product's activation is recorded when its named producer and
approved inputs exist; the NRC ingest, the observed monitor and their downstream consumers already have owners
(Part XI).

**TX/CA unit-event monitor, re-checked under the lead's rights ruling.** The ruling unblocks known public-domain and
CC BY sources. It does not unblock unknown terms. The monitor's state layers are:
- TCEQ `SRC:ST-25`: "US state public record; free; no explicit licence stated";
- SCAQMD `SRC:ST-21`..`-24` and BAAQMD `SRC:ST-17`..`-20`: "District public data; free";
- the CEC and CARB rows: "public record; free; CEC asks citation" and "public data; free";
- the operator fenceline sites `SRC:ST-16`, `-19`: "terms vary".

None of these is public domain or CC BY as RR5 records it, so all stay internal. The M0 public monitor therefore
relays NRC reports and FIRMS detections, which are Tier A, under GRD-PUB-02. BD-352 builds the M0 product views (ruling 27), and BD-375 records the P0 rights determinations for `ST-01`, `ST-02`, `ST-11`, `ST-25` and `ASY-12` (OPEN-DATA-02; FE-37). Internally, the full TX/CA stream feeds
reliability priors, hindcasts and the internal F8 question family.

**Cheapest unblock.** Capture the terms pages of TCEQ, SCAQMD, BAAQMD and the CEC (four pages) and send them to
counsel first. BD-342 owns the WK0 OPEN-DATA-02 packet of 45 Tier-C terms rows, with their source IDs, dated
terms snapshots and digests, affected products and per-row defaults. Record delivery and a decide-by date before
the corresponding public activation. An unanswered row stays internal. Each cleared row updates its rights and
public-product tags together and joins the monitor with its required notice: the last-updated and retrieval dates
for the CEC and a source citation for the others.

**Adopters (DR-X1-9).** M&A, strategy and credit analysts at M1. Small and specialty refiners come through the public
product, then M2′; the owner's research document names "public-market intelligence" among the high-ROI tools for
20–80 kb/d refiners (X1 L17). **Measure at M0:** count the external users who cite a FORL product in a recorded
decision. This is the H-B5-A adoption measure (DR-X1-10). G-M2PUB-USE (Part X) asks for at least 2 external analysts,
acquirers or small refiners adopting a FORL product by M2′.

### 52.7 Private leaderboard and phases

**OPEN-OWN-12** default: a private board, the confirmation seed root held server-side, and a public dev lane only
(G-GYM-05). Wave-2 hindcasts and the private leaderboard with a server-side seal ship at M2′ (meta §4).

| Phase | §52 ships | Gate |
|---|---|---|
| WK0 | ledger skeleton: question schema, hash chain, RFC 3161 client (crate [U]; verifier admission as in §10.2); the imprint hash algorithm is declared in the registration format before the first registration and recorded per registration | — |
| M0 | atlas v0; public families F1–F6; ≥ 10 registrations; guard; first trackers | G-M0-FORECAST, G-DATA-GUARD-01 |
| M1 | calibration scoring and the first report; CVC with REVEALED-SLATE; Wave 1 | G-M1-REVEALED-SLATE, G-M1-HINDCAST-W1, G-M1-ANCHOR-LIFT |
| M2′ | Wave 2; private leaderboard; activity index (geo-sa); fleet atlas | G-M2PUB-HINDCAST, G-M2PUB-LEADER, G-M2PUB-USE, G-GYM-05 |
| M3+ | Wave 3 and the live queue | — |

## Appendix I · Public data source catalogue

Appendix I lists every row of RR5's catalogue (`planning/research/R5_public_data_catalog.csv`: 242 rows, checked
2026-11-27). This is the owner's requested list of free, detailed US and Canadian data on refining assets.
- **Copied mechanically by a script:** ID, Dataset (form or series), Publisher, Grain, Cadence · lag, From, Status, P
  and Ver. Cells are cut at a word boundary, and "…" marks a cut. The CSV stays authoritative for full text: the URL and
  API or download route, key fields, what the source answers and cannot answer, and the licence wording.
- **Part VII's committed DESIGN classification:** Rights and FORL (classifier D10-v2, §49.3). D10-v2 applies the lead's
  ruling on DR-X1-17: B-attribution, B-share-alike, and unknown-terms rows internal. These cells were edited by hand
  from the D10-v1 output (the v1 → v2 mapping is in §49.3) and are authoritative.
- **Regeneration path.** At M0 `xtask gen-appendix-i` (BD-296, ported from the session seed script over
  `planning/research/R5_public_data_catalog.csv`) writes these rows and counts. The seed script's built-in rights map
  is D10-v1. **Before any regeneration the
  CSV (or `registries/sources.toml`) must carry the D10-v2 tier, right and obligations of every row**, and the output
  must reproduce this appendix's rights cells and counts exactly. At M0 the generator moves in-tree as `xtask
  gen-appendix-i`, and CI regenerates this appendix from `registries/sources.toml` (G-DATA-RIGHTS-01 (a)).

**Legend.**
- **Ver**, from RR5 §0 `verified_on` and `verification_method`:
  - **API**: checked by an API call on 2026-11-27.
  - **PAGE**: checked by a fetched page.
  - **SNIP**: checked from a search snippet (weaker).
  - **SNIP·U**: a search snippet, unverified.
  - **MEM·U**: from memory, unverified.
  - Rows marked ·U are **[U]** wherever this plan relies on them.
- **P**: P0 is the first-build ingest set, P1 the second wave, P2 context or niche (RR5 §0). P0 is not M0-core (§49.8).
- **Status**: the head of the CSV `status_2026` field. Read the CSV for the full status note.
- **Rights** is written `tier/right {obligations}`.
  - Tier: **A**; **B-at** = TIER-B-attribution; **B-sa** = TIER-B-share-alike; **C** =
    `TierCInternalCalibrationOnly`, which includes the unknown-terms rows marked `tu`; **REF** =
    `ReferenceOnlyNoDerivedFit`; **—** = no data exists.
  - Right: **RA** `RedistributableWithAttribution`, **FR** `FetchAtRunOnlyNoBundle`, **SA** `ShareAlikeIsolatedStore`,
    **IM** `InternalMetricsOnlyNoBytes`, **RO** `ReferenceOnlyNoDerivedFit`.
  - Obligations: **at** attribution or citation; **k** key, registration or login; **3p** third-party values inside;
    **nc** non-commercial; **sa** share-alike; **cp** copyright with no open licence; **sl** statutory access limit;
    **tu** terms unverified; **nd** no derived redistribution.
  - **Publishable** in FORL public products: A; B-at with the notice rendered; B-sa only in a product released under
    the same licence. `tu` blocks publication until the terms are confirmed. State, district and unverified Crown rows
    are C/`tu` pending OPEN-DATA-02. EIA-derived market factors and Contango/M1 market acceptance use A only (FE-09).
  - **Rights restrict output; they do not permit use (FE-37; EDR CD-03).** The Rights cell says what a result built
    from the row may emit. Whether FORL may fetch, retain, analyse, fit or redistribute the row is decided per action by
    its recorded `UseGrant`s (§49.3). A row with `tu`, or with terms that grant nothing affirmative, admits only
    quarantine capture (`Fetch`, `Retain`). The grants live in `registries/sources.toml` beside the row and are not
    an Appendix I column.
- **FORL** consumer codes:
  - **XW**: `forl-crosswalk` and the atlas (§50);
  - **AC**: `forl-archetype` (§51);
  - **AS**: assay layers, written AS(A) for Layer A, AS(B) for Layer B and AS(ref) for reference only (§48.13);
  - **HC**: the hindcast library (§52.3);
  - **FL**: the forecast ledger (§52.4);
  - **CVC**: the crude-valuation card and its revealed-slate falsifier (§52.2);
  - **GZ**: Gazette (`forl-rulebook`; codename Docket before ADR-027);
  - **EM**: `forl-emissions`;
  - **CT**: Contango (`forl-market`, `forl-calib-market`);
  - **NB**: Netback and logistics (`forl-contract`);
  - **RL**: reliability and event priors (IW-23);
  - **GS**: `forl-geo-sa`;
  - **WF**: `forl-workforce`;
  - **PP**: public product (§52.6). Never on a C, REF or blocking-obligation row, and on every source §52.6's table
    names at its current phase (G-DATA-RIGHTS-01 (h); R2 moved it off five C/`tu` state rows and onto ten rows);
  - **CX**: context only.

**Counts (CSV for verification and priority; D10-v2 for rights).**

| Family | Rows | P0 | Verified (non-·U) | A | B-at | B-sa | C | REF | No data |
|---|---|---|---|---|---|---|---|---|---|
| EIA | 30 | 8 | 30 | 27 | 0 | 0 | 3 | 0 | 0 |
| Other US federal | 42 | 2 | 37 | 40 | 0 | 0 | 2 | 0 | 0 |
| EPA | 35 | 8 | 34 | 34 | 0 | 0 | 1 | 0 | 0 |
| US states and districts | 45 | 4 | 29 | 0 | 0 | 0 | 45 | 0 | 0 |
| Canada | 47 | 8 | 45 | 28 | 3 | 0 | 16 | 0 | 0 |
| Crude assays | 15 | 4 | 15 | 4 | 1 | 0 | 5 | 1 | 4 |
| Mexico and international | 10 | 0 | 10 | 0 | 0 | 0 | 10 | 0 | 0 |
| Geospatial, satellite, grid | 18 | 2 | 14 | 9 | 1 | 1 | 6 | 0 | 1 |
| **Total** | **242** | **36** | **214** | **142** | **5** | **1** | **88** | **1** | **5** |

The five B-at rows are `SRC:CA-19`, `SRC:CA-40`, `SRC:CA-41`, `SRC:ASY-15` and `SRC:GEO-05`; the B-sa row is
`SRC:GEO-04`. The 72 `tu` rows split as follows:
- 63 C rows, 45 of them the state and district rows (OPEN-DATA-02);
- 7 A rows: `SRC:EIA-25`, `SRC:FED-06`, `SRC:CA-37`, `SRC:ASY-09`, `SRC:ASY-12`, `SRC:GEO-01` and `-02`, where the
  open grant is expected but a component's terms are not yet confirmed;
- `SRC:GEO-05` (B-at);
- `SRC:GEO-16` (no data).

A `tu` row is publishable only after its captured terms page shows an open grant. **WK0/M0 action (R1).** These eight
rows (the seven A rows and `SRC:GEO-05`) get their terms pages captured with the WK0 snapshots, DOE SPR `SRC:ASY-12`
first because Layer A and the CVC rest on it (WK0-09, §49.7 deadline order 10, already captures it). `SRC:ASY-12` and `SRC:FED-06` are expected
to be US federal works (17 U.S.C. § 105), **[U]** until captured. The two A rows carrying `3p`, `SRC:FED-38` (G.17 via
FRED) and `SRC:EPA-34` (Regulations.gov comments), are filtered per series or per record, as `SRC:ASY-13` is; a
filtered-out series or record is TIER-C. Until then each of these rows is internal (G-DATA-RIGHTS-01 (g)). The
committed tiers are unchanged, so the counts above stand.

The verification totals are 78 API, 112 PAGE, 24 SNIP, 15 SNIP·U and 13 MEM·U. RR5 removed four duplicate rows (GEO-03
= EIA-25, GEO-06 = CA-20, GEO-17 = FED-27, ASY-11 = CA-45), so those IDs do not appear. RR5's numbering also skips
ASY-11, GEO-03, GEO-06 and GEO-17 for this reason. `SRC:ASY-14` and `SRC:CA-26` are the same ECCC database, catalogued
once as an assay source and once as a Canadian federal source.

**I.1 US federal: EIA (DOE)** (30 rows)

| ID | Dataset (form or series) | Publisher | Grain | Cadence · lag | From | Status | P | Ver | Rights | FORL |
|---|---|---|---|---|---|---|---|---|---|---|
| `SRC:EIA-01` | EIA Open Data API v2 (petroleum tree) | EIA | series (product x process x area) | weekly/monthly/annual/daily… · same as source release | 1920-01 (sum/snd)… | active | P0 | API | A/RA {at,k} | AC HC FL CT |
| `SRC:EIA-02` | EIA bulk download files (PET.zip; PET_IMPORTS.zip; STEO.zip… (bulk manifest) | EIA | series | PET updated with each… · same day as release | full history per… | active | P0 | PAGE | A/RA {at} | AC HC FL CT |
| `SRC:EIA-03` | Weekly Petroleum Status Report (WPSR) incl. weekly refinery… | EIA | aggregate (no company/facility) | weekly (Wed 10:30 ET… · ~5 days after week… | 1982-08-20 (sndw)… | active | P0 | PAGE | A/RA {at,k} | HC FL PP |
| `SRC:EIA-04` | Petroleum Supply Monthly (PSM): refinery net input, net… | EIA | aggregate | monthly (last business day) · ~2 months (Aug-2026 data… | 1981 for most… | active | P0 | PAGE | A/RA {at,k} | AC HC FL PP |
| `SRC:EIA-05` | Petroleum Supply Annual (PSA) Volume 1 (EIA-810 to EIA-819 (final annual)) | EIA | aggregate | annual · ~8 months (2025 data… | 1981 (annual… | active | P1 | PAGE | A/RA {at,k} | AC HC |
| `SRC:EIA-06` | Refinery Capacity Report - capacity by individual refinery… (EIA-820 (Annual Refinery Report)) | EIA | refinery site (124 with CDU; 130 incl.… | annual (as of Jan 1) · ~6 months (Jan-1-2026… | 1994 per-refinery… | active | P0 | PAGE | A/RA {at,k} | XW AC PP |
| `SRC:EIA-07` | Refinery Capacity Report - PADD/state tables (receipts by… (EIA-820) | EIA | aggregate; Tables 11-13 list refineries by… | annual · receipts/fuel for prior… | 1982 (capacity)… | active | P1 | PAGE | A/RA {at,k} | XW AC |
| `SRC:EIA-08` | Company Level Imports (EIA-814 monthly importer-level file) (EIA-814 (Monthly Imports Report)) | EIA | importer x processing company/site x port x… | monthly · ~2 months (Aug-2026 data… | 1986 | active | P0 | PAGE | A/RA {at,k} | XW AC HC FL PP CVC |
| `SRC:EIA-09` | Crude oil imports by origin/destination/grade (Crude Import… (EIA-814 derived) | EIA | origin x destination (refinery/port/PADD/stat… | monthly · ~2 months | 2009-01 | active | P1 | PAGE | A/RA {at,k} | HC CVC |
| `SRC:EIA-10` | Refiner Acquisition Cost of Crude Oil | EIA | aggregate (domestic, imported, composite) | monthly; annual · ~3 months (monthly… | 1974 (US monthly)… | active | P0 | PAGE | A/RA {at,k} | CT HC |
| `SRC:EIA-11` | Domestic crude first purchase prices and imported crude… (EIA-182; EIA-856) | EIA | crude stream / API-gravity band / country | monthly; annual · ~3 months (release… | 1970s-1983 by… | active | P1 | PAGE | A/RA {at,k} | CT HC |
| `SRC:EIA-12` | Refiner product prices/volumes and prime supplier sales… | EIA | aggregate by product/sales type | monthly (historical) · n/a (frozen) | 1983 (782A); prime… | discontinued | P2 | PAGE | A/RA {at,k} | CT |
| `SRC:EIA-13` | Movements between PADDs by pipeline, tanker/barge and rail… | EIA | PADD-pair x product x mode | monthly; annual · ~2 months (release… | 1981 (pipeline/tb)… | active | P1 | PAGE | A/RA {at,k} | AC HC |
| `SRC:EIA-14` | Liquids pipeline projects tracker (EIA analysis (no form)) | EIA | pipeline project | irregular (~annual) · n/a | unverified | active | P2 | PAGE | A/RA {at,k} | NB |
| `SRC:EIA-15` | Spot prices: crude oil and products (WTI, Brent, NYH/USGC/LA… (third-party (not an EIA survey)) | EIA | benchmark price point | daily · 1-2 days per WPSR… | 1986-01-02 (WTI) | active-redefined | P0 | PAGE | C/FR {3p,at} | CT FL |
| `SRC:EIA-16` | NYMEX futures prices (crude, RBOB, heating oil, propane) (third-party (CME)) | EIA | contract month 1-4 | daily (historical) · n/a (frozen) | 1983 (crude) | discontinued | P2 | API | C/FR {3p,at} | CT |
| `SRC:EIA-17` | Weekly retail gasoline and on-highway diesel prices (Gasoline… (EIA-878; EIA-888) | EIA | aggregate by grade/formulation/sulfur | weekly (Monday price) · 1 day (2026-11-23 prices… | 1990-08-20 | active | P1 | API | A/RA {at,k} | CT HC FL |
| `SRC:EIA-18` | Heating Oil and Propane Update (weekly residential and… | EIA | aggregate | weekly Oct-Mar only · ~2 days (release… | 1990 (approx.) | active | P2 | PAGE | A/RA {at,k} | CT |
| `SRC:EIA-19` | EIA-923 Power Plant Operations - refinery-sited… | EIA | plant x prime mover x fuel (Plant Id) | monthly (monthly… · ~2 months (Sep-2026 data… | 2001 (EIA-906/920… | active | P1 | PAGE | A/RA {at,k} | XW HC EM |
| `SRC:EIA-20` | EIA-860 / EIA-860M generator and plant inventory (refinery… (EIA-860; EIA-860M) | EIA | plant (Plant Code) and generator | annual (860); monthly (860M) · final 2025 released… | 2001 (860), 2015… | active | P1 | PAGE | A/RA {at,k} | XW |
| `SRC:EIA-21` | U.S. Biofuels Plant Production Capacity Report (ethanol… (EIA-819 (EIA-22M discontinued)) | EIA | plant (Entity, Facility) annual; national… | annual (plant list)… · Jan-1-2026 list released… | ethanol 2011… | active-redefined | P1 | PAGE | A/RA {at,k} | XW AC |
| `SRC:EIA-22` | Short-Term Energy Outlook (STEO) (STEO model output) | EIA | aggregate series | monthly · n/a (forecast; Nov-2026… | archived vintages… | active | P1 | PAGE | A/RA {at,k} | FL CX |
| `SRC:EIA-23` | Annual Energy Outlook 2026 (incl. Liquid Fuels Market Module… (AEO2026 / NEMS LFMM) | EIA | aggregate | annual (no AEO2024) · released 2026-04-08… | AEO2014+ in bulk | active-redefined | P2 | PAGE | A/RA {at,k} | CX |
| `SRC:EIA-24` | International Energy Outlook (IEO) (IEO / WEPS+) | EIA | aggregate | irregular (biennial target) · n/a | IEO2017+ in bulk | unknown | P2 | PAGE | A/RA {at,k} | CX |
| `SRC:EIA-25` | U.S. Energy Atlas petroleum infrastructure layers (refineries… (EIA-820 / EIA-815 derived GIS) | EIA | facility point / pipeline line | annual (refineries, from… · n/a | n/a | suspended | P1 | API | A/RA {at,tu} | XW |
| `SRC:EIA-26` | PADD and PADD-subdistrict boundary layers (GIS) | EIA | polygon | static · n/a | n/a | active | P2 | PAGE | A/RA {at,k} | XW |
| `SRC:EIA-27` | Today in Energy (daily analysis articles) | EIA | article (event narrative) | ~daily business days · same day | 2011 | active | P2 | PAGE | A/RA {at,k} | HC |
| `SRC:EIA-28` | Natural gas prices incl. Henry Hub spot and industrial prices… | EIA | hub / state aggregate | daily (spot); monthly… · spot ~1 week; industrial… | 1997-01-07 (HH spot) | active | P1 | PAGE | C/FR {3p,at} | CT |
| `SRC:EIA-29` | Working and Net Available Shell Storage Capacity (refineries… | EIA | aggregate by facility type and product | annual (was semiannual) · n/a | 2011 (report)… | suspended | P2 | PAGE | A/RA {at,k} | AC |
| `SRC:EIA-30` | Refinery outage analysis reports (planned/unplanned outage… (EIA analysis (no form)) | EIA | refinery unit outages (from third-party data) | semiannual (historical) · n/a | ~2011 - unverified | archived | P2 | PAGE | A/RA {at,k} | HC RL |

**I.2 US federal: FERC, PHMSA, OSHA, CSB, Census/USITC, USACE, BTS, STB, USCG, NOAA, DOE, BLS, Fed, FHWA, CFTC, CME, SEC** (42 rows)

| ID | Dataset (form or series) | Publisher | Grain | Cadence · lag | From | Status | P | Ver | Rights | FORL |
|---|---|---|---|---|---|---|---|---|---|---|
| `SRC:FED-01` | Oil pipeline index (five-year review, 2026-2031) | FERC | industry-wide index | five-year level… · multiplier published… | 1995 (indexing… | active | P1 | PAGE | A/RA | NB GZ |
| `SRC:FED-02` | Form 6 and Form 6-Q XBRL filings (eCollection) | FERC | oil pipeline carrier (respondent) | annual (Apr 18 deadline)… · annual ~4 months after… | XBRL from report… | active | P1 | API | A/RA {at} | NB |
| `SRC:FED-03` | Form 6 Page 700 - Annual cost of service based analysis schedule | FERC | oil pipeline carrier | annual · ~4-6 months | 1994 (Order 571)… | active | P1 | API | A/RA {at} | NB |
| `SRC:FED-04` | Form 6 Pages 600/600a/602 - statistics of operations and miles… | FERC | oil pipeline carrier | annual · ~4-6 months | 2000 (DBF); 2021… | active | P1 | API | A/RA {at} | NB |
| `SRC:FED-05` | Form 6 raw archive incl. historical Visual FoxPro/DBF | Catalyst Cooperative… | oil pipeline carrier | archived on change · n/a | 2000 | active | P1 | API | A/RA | NB |
| `SRC:FED-06` | eTariff Public Viewer (oil pipeline tariffs) | FERC | pipeline tariff record/section | continuous (as filed) · same day | 2010 (eTariff… | active | P1 | SNIP | A/RA {tu} | NB |
| `SRC:FED-07` | eLibrary (dockets, filings, orders) (IS/OR/RM dockets) | FERC | filing/document | continuous · same day | 1980s (scanned)… | active | P2 | PAGE | A/RA | GZ NB |
| `SRC:FED-08` | Hazardous liquid pipeline annual report data 2010-present… (PHMSA F 7000-1.1 (rev 4-2023)) | PHMSA | operator (OPID) x commodity x inter/intra x… | annual (due June 15) · ~5 months; 2025 reports… | 2004 (1970s for… | active | P1 | PAGE | A/RA | XW NB |
| `SRC:FED-09` | Pipeline incident/accident data and flagged files (hazardous… | PHMSA | incident report (REPORT_NUMBER) x OPID | continuous (reports due 30… · ~1-2 months | 1970s (HL 1986+… | active | P1 | SNIP | A/RA | HC RL |
| `SRC:FED-10` | Operator list and enforcement transparency data | PHMSA | operator; enforcement case | continuous · weeks | 2002 (enforcement) | active | P1 | API | A/RA | RL GZ |
| `SRC:FED-11` | National Pipeline Mapping System (NPMS) Public Map Viewer | PHMSA | pipeline segment (viewer only) | continuous (annual… · ~1 year | 1999 | active | P2 | SNIP | C/FR {cp} | XW |
| `SRC:FED-12` | OSHA enforcement data (inspections, violations, accidents) via… | DOL OSHA | inspection (activity_nr) / establishment… | daily · days (case closes later) | 1970s (OSHA IMIS) | active-redefined | P1 | API | A/RA {k} | RL WF |
| `SRC:FED-13` | Severe Injury Reports and Injury Tracking Application (Form… | DOL OSHA | event (SIR); establishment-year (ITA) | periodic (SIR); annual (ITA) · months; ITA ~1 year | 2015 (SIR); 2016… | active | P2 | SNIP | A/RA | RL WF |
| `SRC:FED-14` | Completed investigations, reports and recommendations status | CSB | investigation; recommendation | event-driven · reports 1-3+ years after… | 1998 | active | P1 | PAGE | A/RA | RL HC |
| `SRC:FED-15` | International Trade API (imports/exports by HS, country, port… | US Census Bureau | HS commodity x country x port/district | monthly · ~35 days (Sep 2026 out… | 2013 (API); older… | active-redefined | P1 | API | A/RA {k} | CT HC |
| `SRC:FED-16` | USA Trade Online (Port-level HS10 trade database) | US Census Bureau | HS10 x country x port x state | monthly · ~35 days | 2002 (HS) | active | P1 | MEM·U | A/RA {k} | CT HC |
| `SRC:FED-17` | DataWeb (US trade by HTS, tariffs) (DataWeb API) | USITC | HTS10 x country x district | monthly · ~35 days | 1989 | active | P2 | SNIP | A/RA {k} | CT HC |
| `SRC:FED-18` | Waterborne Commerce public data and Principal Ports | USACE IWR Waterborne… | port; waterway; commodity group | annual · ~12-20 months (domestic… | 1990s (public… | active | P1 | API | A/RA | NB |
| `SRC:FED-19` | Navigation Facilities (Docks) - successor to Master Docks Plus (Docks layer) | USACE Navigation Data… | dock/facility | continuous · n/a (last edit 2026-11-19) | n/a (current… | active | P1 | API | A/RA | XW NB |
| `SRC:FED-20` | Lock data (LPMS public), Locks layer, Link tonnages | USACE Navigation Data… | lock chamber; waterway link | near-real-time (LPMS)… · hours (LPMS); ~2 years… | 2000s | active | P2 | API | A/RA | NB |
| `SRC:FED-21` | Freight Analysis Framework (FAF6 benchmark; FAF5.7.1 annual) (FAF6 (2022 base); FAF5.7.1) | ORNL | OD flow x SCTG commodity x mode | benchmark 5-yearly; annual… · ~1.5-2 years | 1997 (FAF); FAF5… | active-redefined | P1 | SNIP | A/RA | NB |
| `SRC:FED-22` | Commodity Flow Survey 2022 (CFS 2022) | Census / BTS | shipment (PUF) / aggregates | every 5 years · ~2-3 years | 1993 | active | P2 | MEM·U | A/RA | NB |
| `SRC:FED-23` | National Transportation Atlas Database (NTAD)… | BTS | facility; network link | irregular · varies | varies | active | P1 | API | A/RA | XW NB |
| `SRC:FED-24` | Public Use Carload Waybill Sample (PUWS) (PUWS (49 CFR 1244)) | Surface Transportation… | sampled waybill | annual · ~16 months | 1984 (online 2008+… | active | P1 | PAGE | A/RA | NB |
| `SRC:FED-25` | EP 724 rail service performance data (Docket EP 724) | Surface Transportation… | Class I railroad | weekly · ~1 week | 2014 | active-redefined | P2 | PAGE | A/RA | NB HC |
| `SRC:FED-26` | NRC incident report downloads (annual workbooks) | USCG National Response… | report (SEQNOS) x material | annual files, current year… · days to weeks | 1990 | active | P0 | PAGE | A/RA | RL HC PP |
| `SRC:FED-27` | MarineCadastre AIS vessel traffic | NOAA Office for Coastal… | vessel position (MMSI) | annual release of daily… · ~4 months after year end… | 2009 | active | P1 | SNIP | A/RA | NB HC |
| `SRC:FED-28` | US-flag (Jones Act) fleet lists and Jones Act waiver records | MARAD; CBP/DHS | vessel | periodic (fleet); ad hoc… · months | 2000s | unknown | P2 | MEM·U | A/RA | NB |
| `SRC:FED-29` | Strategic Petroleum Reserve inventory and site detail (SPR Quick Facts) | DOE Hydrocarbons and… | SPR site (4) | irregular page updates… · days | 1977 | active-redefined | P1 | PAGE | A/RA | CT HC |
| `SRC:FED-30` | SPR sales, exchanges, release history, distribution brochure… | DOE HGEO / Office of… | sale/exchange event; site | event-driven · days | 1985 | active | P1 | PAGE | A/RA | CT HC |
| `SRC:FED-31` | Energy emergency hurricane Situation Reports (Hurricane situation reports) | DOE CESER | event report | event-driven (daily during… · same day | 2017 online (older… | active but stale | P1 | PAGE | A/RA | HC |
| `SRC:FED-32` | HURDAT2 best tracks and NHC GIS archive (HURDAT2 Atlantic and NE/NC Pacific) | NOAA NHC | storm x 6-hourly fix | annual reanalysis · ~6-9 months after season | 1851 | active | P1 | PAGE | A/RA | HC |
| `SRC:FED-33` | Storm Events Database bulk CSV | NOAA NCEI | event | monthly refresh · ~2-4 months | 1950 | active | P2 | PAGE | A/RA | HC |
| `SRC:FED-34` | GHCN-Daily station data and degree days (GHCN-Daily; CPC HDD/CDD) | NOAA NCEI / CPC | station-day | daily · 1-2 days | 1763 (varies) | active | P2 | PAGE | A/RA | HC |
| `SRC:FED-35` | Mineral Commodity Summaries 2026 and Minerals Yearbook: sulfur (MCS 2026 sulfur; MYB sulfur) | USGS | national; state; plant counts | annual · MCS ~1 month; MYB ~2 years | 1900s | active | P2 | PAGE | A/RA | CX |
| `SRC:FED-36` | Producer Price Indexes for refined products | BLS | industry/product index | monthly · ~2 weeks; revised 4 months | 1985 (PCU 324110)… | active | P1 | API | A/RA {k} | CT WF |
| `SRC:FED-37` | CES, QCEW and OEWS for petroleum refineries (NAICS 324110) | BLS | industry x area (QCEW county/state/MSA) | monthly (CES); quarterly… · CES ~1-2 months; QCEW… | 1990 (CES); 1975… | active | P1 | API | A/RA | WF |
| `SRC:FED-38` | G.17 Industrial Production and Capacity Utilization… | Federal Reserve Board… | industry index | monthly · ~mid-month for prior month | 1972 (CU)… | active-redefined | P1 | PAGE | A/RA {at,k,3p} | CX |
| `SRC:FED-39` | Monthly Motor Fuel Reported by States and Highway Statistics… | FHWA | state | monthly (MMFR); annual… · ~3-6 months; annual ~1-2… | 1990s | active-redefined | P1 | MEM·U | A/RA | CT |
| `SRC:FED-40` | Commitments of Traders (Socrata public reporting) | CFTC | contract market x report date | weekly (Tuesday data… · 3 days | 1986 (legacy)… | active | P1 | API | A/RA | CT |
| `SRC:FED-41` | NYMEX settlement prices (CL, RB, HO) (CL WTI; RB RBOB; HO NY Harbor ULSD) | CME Group (NYMEX); EIA… | contract month | daily · same day (CME, delayed… | 1983 (CL) | unknown | P1 | MEM·U | C/IM {3p} | CT |
| `SRC:FED-42` | EDGAR APIs (submissions, companyfacts, frames) and full-text… (data.sec.gov; efts.sec.gov) | SEC | company (CIK) x filing | continuous · same day | 1993 (EDGAR); XBRL… | active | P0 | API | A/RA {k} | XW HC PP |

**I.3 US federal: EPA** (35 rows)

| ID | Dataset (form or series) | Publisher | Grain | Cadence · lag | From | Status | P | Ver | Rights | FORL |
|---|---|---|---|---|---|---|---|---|---|---|
| `SRC:EPA-01` | Facility Registry Service national combined CSV download (FRS (national_combined.zip)) | EPA OMS / FRS | facility (REGISTRY_ID) x program interest | continuous refresh; ECHO… · days-weeks | ~1990s records… | active | P0 | PAGE | A/RA | XW PP |
| `SRC:EPA-02` | FRS REST query services | EPA OMS / FRS | facility | live · near-real-time | n/a | active | P1 | API | A/RA | XW |
| `SRC:EPA-03` | FRS program-interest and NAICS tables via Envirofacts | EPA OMS / Envirofacts | program record (acronym+ID) per registry | FRS refresh · days-weeks | n/a | active | P0 | API | A/RA | XW |
| `SRC:EPA-04` | ECHO Exporter (all-facility compliance summary) (echo_exporter.zip) | EPA OECA / ECHO | facility (FRS registry) one row, ~130 columns | weekly · ~1 week | rolling 3-5 yr… | active | P0 | PAGE | A/RA | XW GZ RL |
| `SRC:EPA-05` | ICIS-Air national download (air permits, inspections… | EPA OECA / ECHO | air facility; program/subpart; compliance… | weekly · ~1 week | ICIS-Air 2014 (AFS… | active | P1 | PAGE | A/RA | GZ RL |
| `SRC:EPA-06` | ICIS-NPDES permits, limits and DMRs (effluent monitoring) | EPA OECA / ECHO | permit x outfall x parameter x monitoring… | weekly (FY2023+); monthly… · 1-3 months after period | pre-FY2009 | active | P2 | PAGE | A/RA | GZ |
| `SRC:EPA-07` | RCRAInfo national download (hazardous waste handlers… (rcra_downloads.zip) | EPA OECA / ECHO | handler (EPA ID) x evaluation/violation/enfor… | weekly · ~1 week | 1980s | active | P2 | PAGE | A/RA | GZ |
| `SRC:EPA-08` | ICIS Federal Enforcement & Compliance (FE&C) case data (case_downloads.zip) | EPA OECA / ECHO | enforcement case x facility x milestone | weekly · ~1 week after entry | 1970s-1990s | active | P1 | PAGE | A/RA | GZ |
| `SRC:EPA-09` | ECHO web services (REST) for facility, air, water, RCRA, case… | EPA OECA / ECHO | facility; detailed facility report | live (weekly data refresh) · ~1 week | n/a | active | P1 | API | A/RA | GZ |
| `SRC:EPA-10` | ECHO combined air emissions (NEI, GHGRP, TRI, CAMD by… (POLL_RPT_COMBINED_EMISSIONS.zip) | EPA OECA / ECHO | facility x pollutant x year x source program | weekly · follows source programs | ~2008+ (varies by… | active | P1 | PAGE | A/RA | EM |
| `SRC:EPA-11` | GHGRP Subpart Y petroleum refineries (Envirofacts GHG tables /… | EPA OAP / GHGRP | facility-year by gas; unit-level detail… | annual · normally ~18 months… | RY2010 | suspended | P0 | API | A/RA | XW EM AC PP |
| `SRC:EPA-12` | GHGRP Subpart C combustion by unit and fuel; Subpart P… | EPA OAP / GHGRP | combustion unit (or aggregated group) x fuel… | annual · ~18 months; stopped… | RY2010 | suspended | P1 | API | A/RA | EM AC |
| `SRC:EPA-13` | GHGRP Subpart MM suppliers of petroleum products (refiners… | EPA OAP / GHGRP | refinery-year (reporter_type… | annual · ~18 months; stopped… | RY2010 | suspended | P0 | API | A/RA | XW EM AC |
| `SRC:EPA-14` | GHGRP data summary spreadsheets and parent-company file | EPA OAP / GHGRP | facility-year totals by sector/subpart… | annual (frozen) · RY2023 posted 2024-10 | RY2010 | suspended | P1 | PAGE | A/RA | XW EM |
| `SRC:EPA-15` | TRI Basic Data Files (and Basic Plus) | EPA OCSPP / TRI | facility x chemical x year | annual (+ revisions) · prelim ~1 month after… | 1987 | delayed | P1 | API | A/RA | XW EM |
| `SRC:EPA-16` | TRI preliminary dataset, National Analysis and Envirofacts TRI… | EPA OCSPP / TRI | facility x chemical | annual · prelim normally Jul-Oct… | 1987 | delayed | P2 | PAGE | A/RA | EM |
| `SRC:EPA-17` | 2023 National Emissions Inventory point sources… (2023 NEI; EIS) | EPA OAQPS / EIAG | facility x emission unit x process (SCC) x… | triennial (2017, 2020, 2023) · ~2.5-3 yr (2023 NEI… | 1990s NEI; EIS-era… | active | P0 | PAGE | A/RA | AC EM |
| `SRC:EPA-18` | NEI 2020/2017 and intermediate-year point data from EIS | EPA OAQPS / EIAG | facility x unit x process x pollutant | triennial full; annual for… · 2-3 yr | 2008 (EIS) | unknown | P2 | MEM·U | A/RA | AC EM |
| `SRC:EPA-19` | WebFIRE report search (CEDRI-submitted compliance reports, ERT… (CEDRI; WebFIRE esearch2) | EPA OAQPS | report x facility x subpart | continuous as reports… · days-months (CBI review) | ~2012 (CEDRI) | active | P1 | PAGE | A/RA | GZ RL |
| `SRC:EPA-20` | Refinery benzene fenceline monitoring data (Method 325A/B) and… | EPA OAQPS | refinery x monitor x 2-week sampling period… | quarterly (due Feb 14/May… · ~2-5 months | 2018 Q1 sampling… | active | P1 | PAGE | A/RA | GZ RL |
| `SRC:EPA-21` | 2011 Petroleum Refinery ICR Component 1 (processes and… | EPA OAQPS / SPPD | refinery x process unit (plus heaters… | one-time (CY2010 data) · collected 2011; posted… | 2010 | archived | P0 | API | A/RA | AC |
| `SRC:EPA-22` | 2011 Refinery ICR Components 2-4 (emissions inventory… | EPA OAQPS / SPPD | refinery x emission point x pollutant; crude… | one-time · posted 2014-2016 | 2010 | archived | P1 | PAGE | A/RA | AC |
| `SRC:EPA-23` | RFS RIN generation, production and feedstock (EMTS public data) | EMTS | national by D-code x fuel type x producer… | monthly · ~1 month | 2010 | active | P1 | PAGE | A/RA | GZ FL |
| `SRC:EPA-24` | RIN trades and prices; available RINs; RIN use… | EMTS | national weekly volume-weighted price by… | weekly prices; monthly… · ~1 month | 2010 | active | P0 | PAGE | A/RA | GZ CT PP |
| `SRC:EPA-25` | RFS small refinery exemption (SRE) data and decision actions | EPA OTAQ / RFS | petition x compliance year (SRE-3 for… | on decision · at decision | 2013 compliance year | active | P1 | PAGE | A/RA | GZ |
| `SRC:EPA-26` | RFS volume standards and RVOs (Set 2: 2026-2027 final rule) | EPA OTAQ / RFS | national standard by category and year | per rulemaking · n/a | 2010 | active | P1 | PAGE | A/RA | GZ |
| `SRC:EPA-27` | Registered companies and facilities in EPA fuel programs (Part… | EPA OTAQ / Fuels Programs | company ID x facility ID x business activity | daily · 1 day | current list… | active | P1 | API | A/RA | XW |
| `SRC:EPA-28` | Gasoline properties over time (Fuel Trends Reports)… | EPA OTAQ / Fuels Programs | national/PADD averages by year and gasoline… | irregular; Fuel Trends… · years | 1995 | archived | P2 | PAGE | A/RA | AC CX |
| `SRC:EPA-29` | CAMPD emissions and facility attributes (hourly CEMS) | EPA OAP / Clean Air… | unit x hour (heat input, SO2, NOx, CO2… | quarterly submissions… · ~1-2 months after quarter | 1995 (ARP); NOx… | active | P1 | API | A/RA {k} | XW RL EM |
| `SRC:EPA-30` | Air Quality System (AQS) Data API (ambient monitors incl. SO2… (AQS API v2) | EPA OAQPS / AQS | monitor x sample (hourly/24-hr) x parameter | continuous; agencies… · weeks to ~6 months | 1957+ (varies) | active | P2 | API | A/RA {k} | RL |
| `SRC:EPA-31` | Risk Management Program (RMP) plan information | EPA OLEM / OEM | facility x covered process x chemical | 5-yr plan resubmissions · n/a | 1999 | suspended | P2 | PAGE | C/FR {sl} | GZ RL |
| `SRC:EPA-32` | Envirofacts Data Service API (efservice) - general access… (data.epa.gov/efservice) | EPA OMS / Envirofacts | per table | per source program · per source program | per program | active | P1 | API | A/RA | XW |
| `SRC:EPA-33` | National Petroleum Refinery Initiative (NPRI) settlements and… (NPRI consent decrees (2000-)) | EPA OECA | company settlement x covered refineries | static archive + new cases · at lodging/entry | 2000 | archived/active | P1 | PAGE | A/RA | GZ |
| `SRC:EPA-34` | Regulations.gov API v4 (EPA refinery rulemaking dockets) | GSA eRulemaking… | docket document / comment | live · days | ~2000s | active | P2 | API | A/RA {k,3p} | GZ |
| `SRC:EPA-35` | GHGRP reconsideration rulemaking and RY2025 deadline actions… | EPA OAP / Federal Register | rule action | event · n/a | 2009 (Part 98) | delayed | P1 | PAGE | A/RA | GZ EM |

**I.4 US states and air districts** (45 rows)

| ID | Dataset (form or series) | Publisher | Grain | Cadence · lag | From | Status | P | Ver | Rights | FORL |
|---|---|---|---|---|---|---|---|---|---|---|
| `SRC:ST-01` | Weekly Fuels Watch (refinery inputs, production, stocks) | CEC | Statewide aggregate of all CA refineries (no… | weekly · ~5 days (week ending… | 2005-01-07 | active-redefined | P0 | API | C/FR {at,tu} | HC FL |
| `SRC:ST-02` | SB 1322 / SB X1-2 refiner cost disclosure data tables (gross… | CEC (Petroleum data… | Statewide volume-weighted; two anonymised… | monthly · <=45 days after month… | 2023-01 (net… | active | P0 | API | C/FR {at,tu} | HC CT |
| `SRC:ST-03` | California's Oil Refineries (capacity list) | CEC Energy Almanac | Refinery | irregular (as-of date) · n/a | as of 2026-07-08… | active | P1 | PAGE | C/FR {at,tu} | XW |
| `SRC:ST-04` | Annual (and monthly) Oil Supply Sources to California Refineries (PIIRA) | CEC Energy Almanac | Statewide aggregate | annual (monthly companion) · ~2-3 months after year end | 1982 | active | P1 | PAGE | C/FR {at,tu} | AC HC |
| `SRC:ST-05` | Foreign Sources of Crude Oil Imports to California (by country) (PIIRA) | CEC Energy Almanac | Statewide aggregate by origin country | annual · ~3 months | unknown (multi-year… | active | P1 | SNIP | C/FR {at,tu} | AC HC |
| `SRC:ST-06` | Estimated Gasoline Price Breakdown and Margins | CEC | Statewide average | monthly (formerly weekly) · ~2 months (Jan 2026… | unknown | active-redefined | P1 | SNIP·U | C/FR {at,tu} | CT |
| `SRC:ST-07` | DPMO annual report, market updates and consumer advisories (SB X1-2 (PRC 25350 et seq.)) | DPMO | Market-level narrative; aggregated refiner… | annual report + ad hoc… · annual report ~10 months… | 2024 (DPMO created… | active | P1 | SNIP·U | C/FR {at,tu} | CT |
| `SRC:ST-08` | SB X1-2 maximum gross gasoline refining margin and penalty… (Docket 23-SB-02; PRC 25355.5) | CEC | Policy parameter (no dataset) | event · n/a | 2023-03 (SB X1-2) | suspended | P1 | PAGE | C/FR {at,tu} | GZ |
| `SRC:ST-09` | AB X2-1 resupply planning, minimum inventory and… | CEC | Refiner filings confidential; only… | event · n/a | 2024-10 (AB X2-1) | delayed | P1 | PAGE | C/FR {at,tu} | GZ |
| `SRC:ST-10` | LCFS Data Dashboard (incl. quarterly credit/deficit summaries) (LCFS (17 CCR 95480)) | CARB | Program aggregate by fuel type | monthly price; quarterly… · ~1-3 months (page… | 2011 | active | P1 | API | C/FR {at,tu} | GZ CT |
| `SRC:ST-11` | Monthly LCFS Credit Transfer Activity Reports | CARB | Program aggregate | monthly · ~4-6 weeks (Aug 2026… | c.2013 (memory) | active | P0 | API | C/FR {at,tu} | GZ CT |
| `SRC:ST-12` | LCFS current certified fuel pathways / carbon intensities (LCFS pathways) | CARB | Fuel pathway (applicant facility) | irregular (frequent) · days-weeks | 2011 | active | P1 | API | C/FR {at,tu} | GZ |
| `SRC:ST-13` | Cap-and-Invest (formerly Cap-and-Trade) joint auction notices… (17 CCR 95800 et seq.) | CARB | Market aggregate | quarterly (Feb/May/Aug/Nov) · ~7 days results; ~4… | 2012-11 | active-redefined | P1 | PAGE | C/FR {at,tu} | GZ CT |
| `SRC:ST-14` | Cap-and-Invest program data (compliance instrument report… (17 CCR 95800 et seq.) | CARB | Entity/facility (allocation, compliance… | quarterly/annual · months | 2013 | active | P1 | PAGE | C/FR {at,tu} | GZ EM |
| `SRC:ST-15` | Mandatory GHG Reporting (MRR) annual facility and entity… (17 CCR 95100 (MRR)) | CARB | Facility and supplier entity (ARB ID) | annual · ~10-11 months (2024 data… | 2008 | active | P1 | PAGE | C/FR {at,tu} | EM XW |
| `SRC:ST-16` | Refinery Real-Time Community and Fenceline Monitoring… (Refinery air monitoring program) | CARB (with air districts) | Refinery fenceline path/point monitors and… | real-time (minutes) · near-real-time | c.2019-2020… | active | P1 | PAGE | C/IM {tu} | RL |
| `SRC:ST-17` | Refinery Flare Monitoring data (Reg 12 Rule 11 monthly reports) (Reg 12-11) | BAAQMD | Flare (about 18 flares at 5 refineries) | monthly (daily values) · ~90-120 days (30-day… | 2019 online… | active | P1 | PAGE | C/FR {at,tu} | RL HC |
| `SRC:ST-18` | Flare Causal Analysis Reports (Reg 12 Rule 12) (Reg 12-12) | BAAQMD | Reportable flaring event per refinery/flare | event · <=60 days after end of… | 2019 online | active | P1 | PAGE | C/FR {at,tu} | RL |
| `SRC:ST-19` | Rule 12-15 refinery fenceline monitoring plans and public data… (Reg 12-15) | BAAQMD | Refinery fenceline open-path (UV-DOAS, FTIR… | real-time (minutes) · near-real-time | c.2013 (Richmond)… | active | P1 | PAGE | C/IM {tu} | RL |
| `SRC:ST-20` | Emission inventory tools and facility toxics (plant-number… (Reg 12-15 refinery EI; AB 2588) | BAAQMD | Facility (plant/site number, e.g. B2758) | annual · 1-2 years | varies | active | P1 | SNIP·U | C/FR {at,tu} | AC EM |
| `SRC:ST-21` | Rule 1118 Flare Event Notification System (FENS) public portal… (Rule 1118 (amended 2024-04-05)) | SCAQMD | Flare event at 7 refineries, 3 H2 plants, 1… | event, near-real-time · planned: >=24h before… | unknown (FENS… | active | P1 | API | C/FR {at,tu} | RL FL |
| `SRC:ST-22` | Rule 1118 quarterly flare emission reports and annual flare… | SCAQMD | Flare and facility | quarterly; annual · <=30 days after quarter… | 1998 (annual… | active | P1 | SNIP·U | C/FR {at,tu} | RL |
| `SRC:ST-23` | Rule 1180 / 1180.1 refinery fenceline and community air… | SCAQMD | Refinery fenceline and community stations | real-time (minutes) · near-real-time; history… | c.2019-2020 | active | P1 | PAGE | C/FR {at,tu} | RL |
| `SRC:ST-24` | FIND facility information and Annual Emission Reporting (AER)… (AER program) | SCAQMD | Facility; equipment/permit unit | annual emissions; weekly… · ~1 year for AER | FY2000-01 (AER) | active | P1 | SNIP·U | C/FR {at,tu} | AC EM |
| `SRC:ST-25` | Air Emission Event Report Database (emissions events and… | TCEQ | Incident x process unit x FIN/EPN x… | event (continuous) · ~24h initial report… | 2003-01-31 | active | P0 | API | C/FR {at,tu} | RL HC FL |
| `SRC:ST-26` | Point Source Emissions Inventory (STARS) annual data (30 TAC 101.10) | TCEQ | Emission point (EPN) x facility/unit (FIN) x… | annual · ~13 months (RY2024… | RY2014 site… | active | P1 | API | C/FR {at,tu} | AC EM |
| `SRC:ST-27` | Central Registry (Regulated Entity RN / Customer CN) | TCEQ | Regulated entity (site) and customer (company) | continuous · days | c.2000s | active | P1 | API | C/FR {at,tu} | XW |
| `SRC:ST-28` | Automated Gas Chromatograph (AutoGC) hourly VOC monitoring (TAMIS / monops) | TCEQ | Ambient monitoring site (AQS ID) | hourly · near-real-time… | c.1990s (site-depen… | active | P1 | PAGE | C/FR {at,tu} | RL |
| `SRC:ST-29` | RRC datasets: Production Data Query, bulk downloads, T-4… (PDQ; T-4) | RRC | Lease/field/operator; pipeline system | monthly (PDQ) · ~2-3 months | 1993-01 (PDQ) | active | P2 | SNIP·U | C/FR {at,tu} | CX |
| `SRC:ST-30` | ERIC Annual Certified Emissions public data sets (LAC 33:III.919 (ERIC)) | LDEQ | Facility (Agency Interest) x pollutant | annual (files refreshed… · ~1 year | 1991 | active | P1 | PAGE | C/FR {at,tu} | AC EM |
| `SRC:ST-31` | EDMS document search (permits, incident follow-up reports… (LAC 33:I.3923-3925) | LDEQ | Facility (AI) documents; permits list… | continuous · written discharge report… | c.1990s scans | active | P1 | API | C/FR {at,tu} | GZ XW |
| `SRC:ST-32` | Clean Fuel Standard data and reports (monthly credit… (WAC 173-424) | Washington Dept. of… | Program aggregate | monthly; quarterly · monthly by end of… | 2023 | active | P1 | PAGE | C/FR {at,tu} | GZ CT |
| `SRC:ST-33` | Climate Commitment Act cap-and-invest auction results (RCW 70A.65) | Washington Dept. of… | Market aggregate | quarterly · ~7 days | 2023-02 | active | P1 | SNIP·U | C/FR {at,tu} | GZ CT |
| `SRC:ST-34` | Refinery and fuel price transparency reporting (status check) | Washington Legislature /… | n/a | n/a · n/a | n/a | unknown | P2 | PAGE | C/FR {at,tu} | GZ |
| `SRC:ST-35` | Clean Fuels Program monthly credit transfer report and… (OAR 340-253; HB 2017) | Oregon DEQ | Program aggregate (transfer-level detail… | monthly; quarterly · ~2 days monthly (Oct… | 2016 | active | P1 | API | C/FR {at,tu} | GZ CT |
| `SRC:ST-36` | HB21-1189 fenceline monitoring - Suncor Commerce City refinery (HB21-1189 (Air Toxics); Reg 30) | Colorado CDPHE APCD /… | Refinery fenceline monitors | real-time · near-real-time | c.2023 | active | P1 | API | C/IM {tu} | RL |
| `SRC:ST-37` | Delaware Environmental Release Notification System (DERNS) (7 Del. C. ch. 60 release reporting) | Delaware DNREC | Release event at facility (incl. Delaware… | event · near-real-time (operator… | unknown | active | P1 | SNIP·U | C/FR {at,tu} | RL |
| `SRC:ST-38` | MiEnviro Portal (permits, inspections, violation notices) and… | Michigan EGLE | Facility (SRN) documents | continuous docs; annual… · varies | varies | active | P2 | SNIP·U | C/FR {at,tu} | GZ XW |
| `SRC:ST-39` | Virtual File Cabinet (VFC) and air permits for BP Whiting (Source ID 089-00453) | Indiana IDEM | Facility documents (emission statements… | continuous · varies | varies | active | P2 | SNIP·U | C/FR {at,tu} | GZ XW |
| `SRC:ST-40` | Document Explorer and Annual Emission Reports (ICEMAN) (35 IAC 254) | Illinois EPA | Facility documents | continuous; AER annual… · varies | varies | active | P2 | SNIP·U | C/FR {at,tu} | GZ XW |
| `SRC:ST-41` | Air Emission Reports (AES) and Air Emissions Program… (25 Pa. Code 135.3) | Pennsylvania DEP | Facility and source (unit) | annual · ~1 year | 1990 (inventories) | active | P2 | SNIP·U | C/FR {at,tu} | AC EM |
| `SRC:ST-42` | NJDEP DataMiner (multi-media reports incl. air emission… (N.J.A.C. 7:27-21) | New Jersey DEP | Facility (PI number) | varies · varies | varies | active | P2 | SNIP·U | C/FR {at,tu} | GZ XW |
| `SRC:ST-43` | Permitted facility air emissions data (annual point-source… (Minn. R. 7019.3000 (CEDR)) | Minnesota PCA | Facility x SCC x pollutant | annual · ~1 year | c.2000s | active | P2 | SNIP·U | C/FR {at,tu} | AC EM |
| `SRC:ST-44` | Combined: state permit/document repositories and annual… (Title V permits; state EI rules) | Other refinery-state… | Facility | annual EI; continuous… · varies | varies | unknown | P2 | MEM·U | C/FR {at,tu} | GZ XW |
| `SRC:ST-45` | Combined: state motor fuel tax gallon reports and fuel quality… | State revenue/tax… | State aggregate | monthly (tax) / periodic… · 1-3 months | varies | unknown | P2 | MEM·U | C/FR {at,tu} | CT |

**I.5 Canada: federal, provincial, industry** (47 rows)

| ID | Dataset (form or series) | Publisher | Grain | Cadence · lag | From | Status | P | Ver | Rights | FORL |
|---|---|---|---|---|---|---|---|---|---|---|
| `SRC:CA-01` | Petroleum products by supply and disposition, monthly | Statistics Canada | 31 products x 11 supply/disposition lines… | monthly · ~2 months (Aug-2026… | 2019-01 | active | P0 | API | A/RA {at} | AC HC PP |
| `SRC:CA-02` | Supply and disposition of crude oil and equivalent (monthly) (Table 25-10-0063-01) | Statistics Canada | 35 lines: production by type (light/medium… | monthly · ~2 months (Aug-2026… | 2016-01 | active | P0 | API | A/RA {at} | AC HC FL PP |
| `SRC:CA-03` | Legacy refinery/crude tables (terminated or archived) | Statistics Canada | product/crude supply-disposition lines… | monthly (frozen) · n/a | 1956-01 | discontinued | P1 | API | A/RA {at} | HC |
| `SRC:CA-04` | Crude oil & petroleum products movements by mode, and… | Statistics Canada | 2 product groups (crude & equivalents… | monthly · ~2 months (Sep-2026… | 2020-01 | active | P1 | API | A/RA {at} | AC HC |
| `SRC:CA-05` | Monthly average retail prices for gasoline and fuel oil, by… (Table 18-10-0001-01) | Statistics Canada | regular/premium gasoline, diesel, household… | monthly · ~1.5 months (Oct-2026… | 1979-01 | active | P1 | API | A/RA {at} | CT |
| `SRC:CA-06` | Sales of fuel used for road motor vehicles, annual (Table 23-10-0066-01) | Statistics Canada | gross/net sales of gasoline, diesel, LPG… | annual · ~9 months (2025 released… | 1987 | active | P2 | API | A/RA {at} | CT |
| `SRC:CA-07` | Report on Energy Supply and Demand (RESD) and Consolidated… | Statistics Canada | energy balance lines incl. refinery own use… | annual (0029/0030/0085)… · ~10 months (2025… | 1995 (0029); 2020… | active | P1 | API | A/RA {at} | AC HC |
| `SRC:CA-08` | Renewable fuel plant statistics, supply and disposition, monthly | Statistics Canada | feedstocks (grains, veg oils, other), fuel… | monthly · ~2 months | 2020-01 | active | P2 | API | A/RA {at} | AC HC |
| `SRC:CA-09` | Refining industry economics (GDP, ASM, capacity utilization… | Statistics Canada | NAICS industry (324110 in GDP & ASM; 324… | monthly / quarterly / annual · GDP ~2 mo; ASM ~1 yr; CU… | 1997 (GDP); 2012… | active | P1 | API | A/RA {at} | CX |
| `SRC:CA-10` | Canadian International Merchandise Trade (CIMT) database +… | Statistics Canada | HS commodity (HS 2709 crude, 2710 RPP… | monthly · ~5 weeks (Sep-2026 in… | 1990 (12-10-0099)… | active | P1 | API | A/RA {at} | CT HC |
| `SRC:CA-11` | Pipeline Throughput and Capacity Data (Guide BB) | Canada Energy Regulator | pipeline x key point x direction x trade… | monthly (oil), daily… · ~2-3 months (Sep-2026… | 2006 (TM); 2007… | active | P0 | API | A/RA {at} | NB HC PP |
| `SRC:CA-12` | Oil Pipeline Apportionment | Canada Energy Regulator | pipeline system or line segment (e.g.… | monthly · ~2 months | 2006-01 (TM); 2007… | active | P1 | API | A/RA {at} | NB HC PP |
| `SRC:CA-13` | Refinery Crude Runs in Canada (weekly crude runs and % of… | Canada Energy Regulator | regional refinery aggregate | weekly (file updated… · ~5 weeks (week ending… | 1990-01 | active | P0 | API | A/RA {at} | HC FL PP |
| `SRC:CA-14` | Energy export statistics: crude by destination/type, crude by… | Canada Energy Regulator | crude type (light, medium, heavy)… | monthly (+annual) · ~3 months (Aug-2026… | 1985-06 (crude… | active | P1 | API | A/RA {at} | CT HC |
| `SRC:CA-15` | Major Canadian Natural Gas and Oil Pipeline Tolls | Canada Energy Regulator | path x service (FT/IT) x product x tariff… | as needed (per tariff… · weeks | ~2014 (Enbridge… | active | P1 | API | A/RA {at} | NB |
| `SRC:CA-16` | Pipeline Profiles, Key Attributes, Financial Information… | Canada Energy Regulator | pipeline system (26 systems in attributes)… | as needed / quarterly… · quarter | varies (financials… | active | P1 | API | A/RA {at} | NB |
| `SRC:CA-17` | Pipeline Incident Data (comprehensive) + Conditions, O&M… | Canada Energy Regulator | incident (2,039 records); condition per… | quarterly refresh (CKAN… · ~1 month (latest… | 2008-01 | active | P1 | API | A/RA {at} | RL |
| `SRC:CA-18` | Canada's Energy Future 2026 (EF2026) projections to 2050 | Canada Energy Regulator | scenario x fuel x sector x year | irregular (~annual-biennial) · n/a | projections from… | active | P1 | API | A/RA {at} | CX |
| `SRC:CA-19` | Market Snapshots; Canada's Pipeline System 2026 (RPP chapter)… (Web reports) | Canada Energy Regulator | refinery/region narrative; occasional… | irregular (weekly-monthly… · n/a | snapshots ~2010s… | active | P2 | PAGE | B-at/RA {at} | XW PP |
| `SRC:CA-20` | North American Crude Oil Refinery and Upgrader Capacity; NACEI… | NACEI | facility (refinery, upgrader, asphalt… | static · n/a | 2017-08 vintage | archived | P2 | API | A/RA {at} | XW |
| `SRC:CA-21` | Energy Fact Book (2025-2026 edition; Spring 2026 update) | Natural Resources Canada… | refinery counts and capacity by type… | annual (+spring update) · ~5 months | annual editions | active | P1 | PAGE | C/IM {nc,tu} | XW |
| `SRC:CA-22` | Daily average retail and wholesale (rack) fuel prices by city | Natural Resources Canada | product (regular/mid/premium gasoline… | daily (weekly/monthly/annua… · 1 day (data to 2026-11-27) | rack ~2001-2004… | active | P1 | PAGE | C/IM {3p,tu} | CT |
| `SRC:CA-23` | National Pollutant Release Inventory (NPRI) single-year… | Environment and Climate… | facility x substance (releases to… | annual · ~11 months (2025 data… | 1993 (program… | active | P0 | API | A/RA {at} | XW EM PP |
| `SRC:CA-24` | Greenhouse Gas Reporting Program (GHGRP) facility GHG emissions | Environment and Climate… | facility-year (20,685 rows; 18 NAICS 324110… | annual · ~16 months (2024 posted… | 2004 | active | P0 | API | A/RA {at} | XW EM PP |
| `SRC:CA-25` | Clean Fuel Regulations credit market reporting; CI… | Environment and Climate… | national aggregates (credits… | quarterly (credit market)… · ~1-2 quarters | 2023 (CFR complianc… | active | P1 | API | A/RA {at} | GZ CT PP |
| `SRC:CA-26` | Environment Canada Crude Oil and Petroleum Product Database | ESTS | oil sample (crudes incl. Canadian… | static · n/a | samples from… | archived | P1 | API | A/RA {at} | AS |
| `SRC:CA-27` | Federal Output-Based Pricing System (OBPS) | Environment and Climate… | program rules; output-based standards | annual compliance · n/a | 2019 | active | P2 | PAGE | C/FR {cp} | GZ |
| `SRC:CA-28` | ST39 Alberta Mineable Oil Sands Plant Statistics (monthly) +… (ST39; ST53) | Alberta Energy Regulator | plant (AER facility ID e.g., ABOS0077192… | monthly · ST39 3 months (Aug-2026… | ST39 online… | active | P0 | PAGE | C/FR {cp} | XW HC RL |
| `SRC:CA-29` | ST3 Alberta Energy Resource Industries Monthly Statistics | Alberta Energy Regulator | province-level supply & disposition (crude… | monthly · 1 month (listed… | decades (archive) | active | P1 | PAGE | C/FR {cp} | HC |
| `SRC:CA-30` | ST98 Alberta Energy Outlook (2026 edition) (ST98-2026) | Alberta Energy Regulator | province aggregates; upgrading and refinery… | annual · released 2026-09-29 | 2016 editions online | active | P1 | PAGE | C/FR {cp} | CX |
| `SRC:CA-31` | ST60 batteries flaring/venting/production (monthly) and ST60B… | Alberta Energy Regulator | crude oil & bitumen battery | monthly (ST60); annual… · 1 month (ST60, 2026-11-26) | unverified | active | P2 | PAGE | C/FR {cp} | CX |
| `SRC:CA-32` | Alberta Public Data: Conventional Volumetric, Facility… | Petrinex (Government of… | facility and well (facility ID: AB + type +… | monthly volumetrics; daily… · ~1-2 months | unverified… | active | P1 | PAGE | C/IM {nc} | CX |
| `SRC:CA-33` | Bitumen Valuation Methodology (BVM) components; oil sands… | Government of Alberta… | monthly BVM inputs (WCS, diluent, transport… | monthly (compiled annually) · ~1 month | 2017 | active | P1 | API | A/RA {at} | CT |
| `SRC:CA-34` | Alberta industrial greenhouse gas compliance (TIER) annual… (TIER Regulation compliance report) | Government of Alberta… | sector aggregates (oil sands, refining, etc.) | annual · ~8 months (2025 results… | 2007 (SGER history… | active | P2 | API | A/RA {at} | GZ |
| `SRC:CA-35` | Saskatchewan Public Data (volumetric and infrastructure) +… (Petrinex SPD) | Petrinex (Saskatchewan… | facility/well (SK facility IDs) | monthly · ~1-2 months | unverified | active | P2 | PAGE | C/IM {nc} | CX |
| `SRC:CA-36` | BC Low Carbon Fuel Standard (Low Carbon Fuels Act) credit… | BC Ministry of Energy… | monthly transfers (volume, value, avg… | monthly · ~1 month (October-2026… | 2015 | active | P1 | PAGE | C/FR {tu} | GZ CT |
| `SRC:CA-37` | Burnaby refinery air permit and emissions; BC industrial… | Metro Vancouver / BC… | facility | annual · unverified | unverified | unknown | P2 | MEM·U | A/RA {at,tu} | GZ |
| `SRC:CA-38` | Emissions Performance Standards (EPS) program aggregated… (O. Reg. 241/19 EPS) | Ontario Ministry of the… | aggregated facility compliance (sector level) | annual · ~19 months (2024 posted… | 2022 | active | P2 | API | A/RA {at} | GZ |
| `SRC:CA-39` | Environmental Occurrences and Spills (Spills Action Centre)… | Ontario MECP | spill occurrence; approval (ECA number) | annual · ~7 months (2025 posted… | 2003 | active | P2 | API | A/RA {at} | RL |
| `SRC:CA-40` | Registre des emissions de gaz a effet de serre (mandatory… (RDOCECA registry) | MELCCFP (Quebec… | establishment-year (Valero Jean-Gaulin… | annual · ~11 months (2025 data… | 2012 (file)… | active | P1 | API | B-at/RA {at} | XW EM PP |
| `SRC:CA-41` | SPEDE (Quebec cap-and-trade, WCI) auction results and statistics (SPEDE auctions) | MELCCFP | auction (current and advance vintages) | quarterly · days | 2014 (joint… | active | P1 | API | B-at/RA {at} | GZ CT PP |
| `SRC:CA-42` | Weekly maximum petroleum product prices (Petroleum Products Pricing Act) | New Brunswick Energy and… | product (regular/mid/premium gasoline, ULSD… | weekly (effective… · same week | unverified | active | P2 | PAGE | C/FR {cp,tu} | HC CT |
| `SRC:CA-43` | Gasoline and diesel price regulation - historical prices (NSEB gasoline & diesel pricing) | Nova Scotia Energy Board… | product by zone | weekly (Fridays) +… · same week | multi-year archive | active-redefined | P2 | PAGE | C/FR {cp,tu} | HC CT |
| `SRC:CA-44` | Maximum petroleum prices by zone; Braya Come By Chance… (Petroleum Products Act pricing) | Newfoundland and… | product by zone | weekly (plus interrupters) · same week | unverified | active | P2 | PAGE | C/FR {cp,tu} | HC CT |
| `SRC:CA-45` | Canadian Crude Quality Monitoring Program (crudemonitor.ca) | Crude Quality Inc. for… | crude stream/batch (70 streams: 63 crudes +… | ~2-3 samples/month per… · days (WCS sample… | 2005-01 (WCS) | active | P0 | PAGE | C/IM {nc} | AS HC |
| `SRC:CA-46` | Refineries map (Canada's Refining Sector) and biofuels map | Canadian Fuels Association | refinery (name, owner, capacity kb/d)… | ~annual · n/a | 2025 edition… | active | P1 | PAGE | C/FR {cp} | XW |
| `SRC:CA-47` | CAPP Crude Oil Forecast; Canadian Refining Industry and… | CAPP | industry aggregates; refinery list | annual / ad hoc · n/a | multi-year | unknown | P2 | SNIP·U | C/FR {cp} | CX |

**I.6 Crude assays** (15 rows)

| ID | Dataset (form or series) | Publisher | Grain | Cadence · lag | From | Status | P | Ver | Rights | FORL |
|---|---|---|---|---|---|---|---|---|---|---|
| `SRC:ASY-01` | Crude oil assay library (Crude Summary Report per grade) | ExxonMobil (Crude Trading) | crude grade (42 listed) | ad hoc re-assays… · n/a (sample-to-publish… | current versions… | active | P0 | PAGE | C/IM {cp} | AS(B) |
| `SRC:ASY-02` | Crude assays (per-crude assay XLS) | bp Trading & Shipping | crude grade (36 listed) | ad hoc (sample dates… · n/a | oldest current… | active | P1 | PAGE | C/IM {cp} | AS(B) |
| `SRC:ASY-03` | Crude oil and condensate assays | Equinor ASA | crude/condensate grade (46: 43 crude + 3… | ad hoc; several updates/yr… · n/a | current versions… | active | P0 | PAGE | C/IM {cp} | AS(B) |
| `SRC:ASY-04` | Crude assays (per-crude xlsx + pdf) | TOTSA | crude grade (58: Africa 21; Asia 7; Europe… | ad hoc (some entries dated… · n/a | current versions… | active | P2 | PAGE | REF/RO {cp,nd} | AS(ref) |
| `SRC:ASY-05` | Public crude assay libraries (not found) | Chevron; Shell… | n/a | n/a · n/a | n/a | unknown | P2 | SNIP | — (no data) | — |
| `SRC:ASY-06` | Marketing crude/condensate data sheets (per-grade PDF) | Woodside Energy (incl.… | grade (few; e.g. Pyrenees) | ad hoc · n/a | Pyrenees sheet… | unknown | P2 | SNIP | C/IM {tu} | AS(B) |
| `SRC:ASY-07` | NOC grade pages (no public assays) (grade product pages) | ADNOC; Saudi Aramco | grade (Murban; Das; Upper Zakum; Umm Lulu… | n/a · n/a | n/a | active | P1 | SNIP | — (no data) | — |
| `SRC:ASY-08` | Export crude quality (Maya; Istmo; Olmeca) | PEMEX / PMI Comercio… | export blend | n/a · n/a | 1990s (OGJ assays) | active-redefined | P1 | SNIP | — (no data) | — |
| `SRC:ASY-09` | Especificação Técnica das Correntes de Petróleo | ANP (Agência Nacional do… | crude stream (~79 in 2026 file) with field… | annual + revisions · 2026 file created… | 2019 (files seen… | active | P1 | PAGE | A/RA {at,tu} | AS(A) CVC |
| `SRC:ASY-10` | Crude Characteristics Booklet; Quality Pooling Specification… (pipeline quality specs) | Enbridge; Cenovus/MEG/Sun… | pipeline commodity/stream (CDB; WCS; AWB etc.) | ad hoc · n/a | n/a | active | P1 | SNIP | C/IM {tu} | AS(B) |
| `SRC:ASY-12` | SPR crude oil assays (sweet/sour by site) + PIANO (SPR assay files) | US DOE Strategic… | SPR stream (4 sites x sweet/sour + PIANO) | periodic (2021-2026… · n/a | 2018 archive pages… | active | P0 | PAGE | A/RA {tu} | AS(A) CVC |
| `SRC:ASY-13` | ADIOS Oil Database (oil records (AD/NO/EC/EX ids)) | NOAA OR&R (Emergency… | oil sample (1,460: 1,079 crude; 53… | irregular · n/a | legacy ADIOS… | active | P0 | API | A/RA {at} | AS(A) CVC |
| `SRC:ASY-14` | ECCC Crude Oil and Petroleum Product Database | Environment and Climate… | oil sample (124 EC records also in ADIOS) | as needed · n/a | 2021-01-22 release | archived | P1 | API | A/RA {at} | AS(A) CVC |
| `SRC:ASY-15` | Crude Oil Analysis (COA) Database (OpenEI submission 178) | US DOE NETL / USBM (via… | crude sample (9,076 analyses) | static · n/a | 1920-1983 samples | archived | P1 | PAGE | B-at/RA {at} | AS(A) CVC |
| `SRC:ASY-16` | Open assay compilations (search result) | Kaggle; Zenodo… | n/a | n/a · n/a | n/a | unknown | P2 | SNIP | — (no data) | — |

**I.7 Mexico, international, market** (10 rows)

| ID | Dataset (form or series) | Publisher | Grain | Cadence · lag | From | Status | P | Ver | Rights | FORL |
|---|---|---|---|---|---|---|---|---|---|---|
| `SRC:INT-01` | Base de Datos Institucional (BDI) | PEMEX | refinery (Cadereyta; Madero; Minatitlán… | monthly · ~4-6 weeks per posted… | 1990s (memory) | active | P1 | PAGE | C/FR {tu} | CT HC |
| `SRC:INT-02` | Sistema de Información Energética (SIE) (SIE series) | SENER | refinery; product; price series (memory) | monthly · 1-2 months (memory) | 1990s (memory) | active-redefined | P1 | PAGE | C/FR {k,tu} | CX |
| `SRC:INT-03` | CNH Sistema de Información de Hidrocarburos (SIH) (producción por campo) | CNH (extinct) ->… | field; operator | monthly (legacy) · n/a | legacy | discontinued | P1 | PAGE | C/FR {tu} | CX |
| `SRC:INT-04` | Oil Market Report (free highlights) + IEA free datasets | International Energy… | country/region | monthly (OMR) · ~2 weeks after month… | varies | active | P1 | SNIP | C/IM {nc,sa} | CX |
| `SRC:INT-05` | JODI-Oil World Database (Extended primary/secondary oil) | JODI (IEF + partners) | country flow x product | monthly (~20th) · M-2 (19-Nov-2026 update… | 2002-01 | active | P1 | PAGE | C/FR {at,tu} | CT CX |
| `SRC:INT-06` | Annual Statistical Bulletin 2026 (61st ed.) (ASB) | OPEC Secretariat | country; OPEC member refinery/location… | annual · Apr (data to end-2025) | 1960s (memory) | active | P1 | SNIP | C/FR {cp,tu} | CT CX |
| `SRC:INT-07` | Monthly Oil Market Report (MOMR) | OPEC Secretariat | region/country | monthly · mid-month | 1990s (memory) | active | P2 | SNIP | C/FR {cp,tu} | CT CX |
| `SRC:INT-08` | Rig Count (North America weekly; International monthly) (rig count) | Baker Hughes | rig counts by basin/state/trajectory; by… | weekly (Fri noon CT)… · same day | 1940s US (memory)… | active | P2 | SNIP | C/FR {tu} | CX |
| `SRC:INT-09` | Statistical Review of World Energy 2026 (75th ed.) (consolidated dataset) | Energy Institute (with… | country | annual · ~6 months (June) | 1965 | active | P1 | SNIP | C/FR {tu} | CX |
| `SRC:INT-10` | Public price assessments and official selling prices (OSPs; free price pages) | Argus; S&P Global… | grade price/differential | daily (assessments)… · same day (paid) | n/a | active | P2 | SNIP | C/IM {3p} | CT |

**I.8 Geospatial, satellite and grid** (18 rows)

| ID | Dataset (form or series) | Publisher | Grain | Cadence · lag | From | Status | P | Ver | Rights | FORL |
|---|---|---|---|---|---|---|---|---|---|---|
| `SRC:GEO-01` | HIFLD Open (petroleum refineries; POL terminals; pipelines) (HIFLD Open layers) | DHS CISA HIFLD | facility point / pipeline line | irregular (legacy) · n/a | 2010s | discontinued | P1 | API | A/RA {tu} | XW |
| `SRC:GEO-02` | HIFLD Open final snapshot archives (415-layer Aug-2025 snapshot) | Data Rescue Project /… | facility/line | frozen · n/a | snapshot 2025-08 | archived | P1 | PAGE | A/RA {tu} | XW |
| `SRC:GEO-04` | OSM oil infrastructure tags | OpenStreetMap… | object (way/node/relation) | continuous · minutes | 2004 | active | P1 | API | B-sa/SA {at,sa} | GS XW |
| `SRC:GEO-05` | Global Oil Infrastructure Tracker (GOIT) | Global Energy Monitor | pipeline project | ~annual releases · n/a | n/a | active | P1 | PAGE | B-at/RA {at,tu} | NB XW |
| `SRC:GEO-07` | VIIRS Nightfire (VNF) nightly detections (VNF V4.0) | Earth Observation Group… | hot-source detection (~750 m M-band pixel… | nightly · ~next day (memory) | 2012 (V2.1 archive) | active | P0 | PAGE | C/FR {at,k} | GS RL FL |
| `SRC:GEO-08` | Annual Global Gas Flaring site catalog (MYC25Q4) + Global Gas… | EOG Payne Institute… | flare site-year | annual · ~6 months | 2012-03 | active | P1 | PAGE | C/IM {nc} | GS |
| `SRC:GEO-09` | FIRMS active fire / thermal anomalies (VIIRS 375 m; MODIS 1 km) (VNP14IMG/VJ114IMG; MCD14) | NASA LANCE FIRMS | hotspot pixel | multiple passes/day · NRT <=3 h; RT <=30 min… | 2000 (MODIS); 2012… | active | P0 | PAGE | A/RA {at,k} | GS RL FL PP |
| `SRC:GEO-10` | Sentinel-2 MSI via Copernicus Data Space Ecosystem (S2 L1C/L2A) | ESA / EU Copernicus | 10/20/60 m pixel | ~5-day revisit (memory) · hours (memory) | 2015 | active | P1 | SNIP | A/RA {at} | GS |
| `SRC:GEO-11` | Sentinel-1 C-band SAR (IW GRD) (S1 GRD) | ESA / EU Copernicus | ~10 m pixel (memory) | 6-12 day revisit (memory) · hours (memory) | 2014 | active | P2 | MEM·U | A/RA {at} | GS |
| `SRC:GEO-12` | Sentinel-5P TROPOMI NO2/SO2/CH4/CO (S5P L2) | ESA / EU Copernicus… | ~7x7 km at launch (5.5x3.5 km since 2019… | daily · NRT ~3 h (memory) | 2018 | active | P2 | PAGE | A/RA {at} | GS |
| `SRC:GEO-13` | Landsat 8/9 OLI/TIRS Collection 2 (L8/L9 C2 L1/L2) | USGS / NASA | 30 m (SWIR); 100 m TIRS | 16 days each; 8 days… · hours-days | 2013 (L8) | active | P2 | MEM·U | A/RA | GS |
| `SRC:GEO-14` | EMIT L2B CH4 and CO2 plume complexes (V002) (EMITL2BCH4PLM; EMITL2BCO2PLM) | NASA JPL / LP DAAC | plume complex (60 m) | opportunistic ISS passes · days-weeks (manual review) | 2022-08 | active | P1 | SNIP | A/RA | GS |
| `SRC:GEO-15` | Carbon Mapper data portal (Tanager-1; EMIT; airborne) (plumes; sources) | Carbon Mapper (with… | plume/source | tasked/irregular · days-weeks | 2016 airborne… | active | P1 | PAGE | C/IM {nc,sa} | GS |
| `SRC:GEO-16` | MethaneSAT (MethaneSAT L3/L4) | EDF / MethaneSAT LLC | basin area | none (lost) · n/a | 2024 | discontinued | P2 | SNIP | — (no data) {tu} | — |
| `SRC:GEO-18` | PurpleAir sensor API (API v1) | PurpleAir | sensor | real-time (2-min - memory) · minutes | 2016 (memory) | active | P2 | SNIP | C/IM {3p} | GS |
| `SRC:GEO-19` | Hourly Electric Grid Monitor (Form EIA-930) | US EIA | balancing authority / region | hourly · ~1 day | 2015-07 (memory) | active | P1 | API | A/RA | HC |
| `SRC:GEO-20` | ERCOT public data portal + Public API (public reports) | ERCOT | resource/zone | 5-min to daily · minutes-days (60-day… | 2010s | active | P1 | MEM·U | C/FR {tu} | HC |
| `SRC:GEO-21` | ISO/RTO public market data (OASIS; Data Miner 2; market reports) | CAISO; PJM; MISO | node/zone | 5-min to hourly · minutes-days | 2000s | active | P2 | MEM·U | C/FR {at,tu} | HC |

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
