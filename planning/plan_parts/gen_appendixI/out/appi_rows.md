**I.1 US federal: EIA (DOE)** (30 rows)

| ID | Dataset (form or series) | Publisher | Grain | Cadence · lag | From | Status | P | Ver | Rights | FORL |
|---|---|---|---|---|---|---|---|---|---|---|
| `SRC:EIA-01` | EIA Open Data API v2 (petroleum tree) | EIA | series (product x process x area) | weekly/monthly/annual/daily… · same as source release | 1920-01 (sum/snd)… | active | P0 | API | A/RA {at,k} | AC HC FL CT |
| `SRC:EIA-02` | EIA bulk download files (PET.zip; PET_IMPORTS.zip; STEO.zip… (bulk manifest) | EIA | series | PET updated with each… · same day as release | full history per… | active | P0 | PAGE | A/RA {at,k} | AC HC FL CT |
| `SRC:EIA-03` | Weekly Petroleum Status Report (WPSR) incl. weekly refinery… | EIA | aggregate (no company/facility) | weekly (Wed 10:30 ET… · ~5 days after week… | 1982-08-20 (sndw)… | active | P0 | PAGE | A/RA {at,k} | HC FL PP |
| `SRC:EIA-04` | Petroleum Supply Monthly (PSM): refinery net input, net… | EIA | aggregate | monthly (last business day) · ~2 months (Aug-2026 data… | 1981 for most… | active | P0 | PAGE | A/RA {at,k} | AC HC |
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
| `SRC:EIA-15` | Spot prices: crude oil and products (WTI, Brent, NYH/USGC/LA… (third-party (not an EIA survey)) | EIA | benchmark price point | daily · 1-2 days per WPSR… | 1986-01-02 (WTI) | active-redefined | P0 | PAGE | B/FR {3p,at} | CT FL |
| `SRC:EIA-16` | NYMEX futures prices (crude, RBOB, heating oil, propane) (third-party (CME)) | EIA | contract month 1-4 | daily (historical) · n/a (frozen) | 1983 (crude) | discontinued | P2 | API | B/FR {3p,at} | CT |
| `SRC:EIA-17` | Weekly retail gasoline and on-highway diesel prices (Gasoline… (EIA-878; EIA-888) | EIA | aggregate by grade/formulation/sulfur | weekly (Monday price) · 1 day (2026-11-23 prices… | 1990-08-20 | active | P1 | API | A/RA {at,k} | CT HC |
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
| `SRC:EIA-28` | Natural gas prices incl. Henry Hub spot and industrial prices… | EIA | hub / state aggregate | daily (spot); monthly… · spot ~1 week; industrial… | 1997-01-07 (HH spot) | active | P1 | PAGE | B/FR {3p,at} | CT |
| `SRC:EIA-29` | Working and Net Available Shell Storage Capacity (refineries… | EIA | aggregate by facility type and product | annual (was semiannual) · n/a | 2011 (report)… | suspended | P2 | PAGE | A/RA {at,k} | AC |
| `SRC:EIA-30` | Refinery outage analysis reports (planned/unplanned outage… (EIA analysis (no form)) | EIA | refinery unit outages (from third-party data) | semiannual (historical) · n/a | ~2011 - unverified | archived | P2 | PAGE | A/RA {at,k} | HC RL |

**I.2 US federal: FERC, PHMSA, OSHA, CSB, Census/USITC, USACE, BTS, STB, USCG, NOAA, DOE, BLS, Fed, FHWA, CFTC, CME, SEC** (42 rows)

| ID | Dataset (form or series) | Publisher | Grain | Cadence · lag | From | Status | P | Ver | Rights | FORL |
|---|---|---|---|---|---|---|---|---|---|---|
| `SRC:FED-01` | Oil pipeline index (five-year review, 2026-2031) | FERC | industry-wide index | five-year level… · multiplier published… | 1995 (indexing… | active | P1 | PAGE | A/RA | NB GZ |
| `SRC:FED-02` | Form 6 and Form 6-Q XBRL filings (eCollection) | FERC | oil pipeline carrier (respondent) | annual (Apr 18 deadline)… · annual ~4 months after… | XBRL from report… | active | P1 | API | A/RA {at} | NB |
| `SRC:FED-03` | Form 6 Page 700 - Annual cost of service based analysis schedule | FERC | oil pipeline carrier | annual · ~4-6 months | 1994 (Order 571)… | active | P1 | API | A/RA | NB |
| `SRC:FED-04` | Form 6 Pages 600/600a/602 - statistics of operations and miles… | FERC | oil pipeline carrier | annual · ~4-6 months | 2000 (DBF); 2021… | active | P1 | API | A/RA | NB |
| `SRC:FED-05` | Form 6 raw archive incl. historical Visual FoxPro/DBF | Catalyst Cooperative… | oil pipeline carrier | archived on change · n/a | 2000 | active | P1 | API | A/RA | NB |
| `SRC:FED-06` | eTariff Public Viewer (oil pipeline tariffs) | FERC | pipeline tariff record/section | continuous (as filed) · same day | 2010 (eTariff… | active | P1 | SNIP | A/RA {tu} | NB |
| `SRC:FED-07` | eLibrary (dockets, filings, orders) (IS/OR/RM dockets) | FERC | filing/document | continuous · same day | 1980s (scanned)… | active | P2 | PAGE | A/RA | GZ NB |
| `SRC:FED-08` | Hazardous liquid pipeline annual report data 2010-present… (PHMSA F 7000-1.1 (rev 4-2023)) | PHMSA | operator (OPID) x commodity x inter/intra x… | annual (due June 15) · ~5 months; 2025 reports… | 2004 (1970s for… | active | P1 | PAGE | A/RA | XW NB |
| `SRC:FED-09` | Pipeline incident/accident data and flagged files (hazardous… | PHMSA | incident report (REPORT_NUMBER) x OPID | continuous (reports due 30… · ~1-2 months | 1970s (HL 1986+… | active | P1 | SNIP | A/RA | HC RL |
| `SRC:FED-10` | Operator list and enforcement transparency data | PHMSA | operator; enforcement case | continuous · weeks | 2002 (enforcement) | active | P1 | API | A/RA | RL GZ |
| `SRC:FED-11` | National Pipeline Mapping System (NPMS) Public Map Viewer | PHMSA | pipeline segment (viewer only) | continuous (annual… · ~1 year | 1999 | active | P2 | SNIP | B/FR {cp} | XW |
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
| `SRC:EPA-01` | Facility Registry Service national combined CSV download (FRS (national_combined.zip)) | EPA OMS / FRS | facility (REGISTRY_ID) x program interest | continuous refresh; ECHO… · days-weeks | ~1990s records… | active | P0 | PAGE | A/RA | XW |
| `SRC:EPA-02` | FRS REST query services | EPA OMS / FRS | facility | live · near-real-time | n/a | active | P1 | API | A/RA | XW |
| `SRC:EPA-03` | FRS program-interest and NAICS tables via Envirofacts | EPA OMS / Envirofacts | program record (acronym+ID) per registry | FRS refresh · days-weeks | n/a | active | P0 | API | A/RA | XW |
| `SRC:EPA-04` | ECHO Exporter (all-facility compliance summary) (echo_exporter.zip) | EPA OECA / ECHO | facility (FRS registry) one row, ~130 columns | weekly · ~1 week | rolling 3-5 yr… | active | P0 | PAGE | A/RA | XW GZ RL |
| `SRC:EPA-05` | ICIS-Air national download (air permits, inspections… | EPA OECA / ECHO | air facility; program/subpart; compliance… | weekly · ~1 week | ICIS-Air 2014 (AFS… | active | P1 | PAGE | A/RA | GZ RL |
| `SRC:EPA-06` | ICIS-NPDES permits, limits and DMRs (effluent monitoring) | EPA OECA / ECHO | permit x outfall x parameter x monitoring… | weekly (FY2023+); monthly… · 1-3 months after period | pre-FY2009 | active | P2 | PAGE | A/RA | GZ |
| `SRC:EPA-07` | RCRAInfo national download (hazardous waste handlers… (rcra_downloads.zip) | EPA OECA / ECHO | handler (EPA ID) x evaluation/violation/enfor… | weekly · ~1 week | 1980s | active | P2 | PAGE | A/RA | GZ |
| `SRC:EPA-08` | ICIS Federal Enforcement & Compliance (FE&C) case data (case_downloads.zip) | EPA OECA / ECHO | enforcement case x facility x milestone | weekly · ~1 week after entry | 1970s-1990s | active | P1 | PAGE | A/RA | GZ |
| `SRC:EPA-09` | ECHO web services (REST) for facility, air, water, RCRA, case… | EPA OECA / ECHO | facility; detailed facility report | live (weekly data refresh) · ~1 week | n/a | active | P1 | API | A/RA | GZ |
| `SRC:EPA-10` | ECHO combined air emissions (NEI, GHGRP, TRI, CAMD by… (POLL_RPT_COMBINED_EMISSIONS.zip) | EPA OECA / ECHO | facility x pollutant x year x source program | weekly · follows source programs | ~2008+ (varies by… | active | P1 | PAGE | A/RA | EM |
| `SRC:EPA-11` | GHGRP Subpart Y petroleum refineries (Envirofacts GHG tables /… | EPA OAP / GHGRP | facility-year by gas; unit-level detail… | annual · normally ~18 months… | RY2010 | suspended | P0 | API | A/RA | XW EM AC |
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
| `SRC:EPA-24` | RIN trades and prices; available RINs; RIN use… | EMTS | national weekly volume-weighted price by… | weekly prices; monthly… · ~1 month | 2010 | active | P0 | PAGE | A/RA | GZ CT |
| `SRC:EPA-25` | RFS small refinery exemption (SRE) data and decision actions | EPA OTAQ / RFS | petition x compliance year (SRE-3 for… | on decision · at decision | 2013 compliance year | active | P1 | PAGE | A/RA | GZ |
| `SRC:EPA-26` | RFS volume standards and RVOs (Set 2: 2026-2027 final rule) | EPA OTAQ / RFS | national standard by category and year | per rulemaking · n/a | 2010 | active | P1 | PAGE | A/RA | GZ |
| `SRC:EPA-27` | Registered companies and facilities in EPA fuel programs (Part… | EPA OTAQ / Fuels Programs | company ID x facility ID x business activity | daily · 1 day | current list… | active | P1 | API | A/RA | XW |
| `SRC:EPA-28` | Gasoline properties over time (Fuel Trends Reports)… | EPA OTAQ / Fuels Programs | national/PADD averages by year and gasoline… | irregular; Fuel Trends… · years | 1995 | archived | P2 | PAGE | A/RA | AC CX |
| `SRC:EPA-29` | CAMPD emissions and facility attributes (hourly CEMS) | EPA OAP / Clean Air… | unit x hour (heat input, SO2, NOx, CO2… | quarterly submissions… · ~1-2 months after quarter | 1995 (ARP); NOx… | active | P1 | API | A/RA {k} | XW RL EM |
| `SRC:EPA-30` | Air Quality System (AQS) Data API (ambient monitors incl. SO2… (AQS API v2) | EPA OAQPS / AQS | monitor x sample (hourly/24-hr) x parameter | continuous; agencies… · weeks to ~6 months | 1957+ (varies) | active | P2 | API | A/RA {k} | RL |
| `SRC:EPA-31` | Risk Management Program (RMP) plan information | EPA OLEM / OEM | facility x covered process x chemical | 5-yr plan resubmissions · n/a | 1999 | suspended | P2 | PAGE | B/FR {cp} | GZ RL |
| `SRC:EPA-32` | Envirofacts Data Service API (efservice) - general access… (data.epa.gov/efservice) | EPA OMS / Envirofacts | per table | per source program · per source program | per program | active | P1 | API | A/RA | XW |
| `SRC:EPA-33` | National Petroleum Refinery Initiative (NPRI) settlements and… (NPRI consent decrees (2000-)) | EPA OECA | company settlement x covered refineries | static archive + new cases · at lodging/entry | 2000 | archived/active | P1 | PAGE | A/RA | GZ |
| `SRC:EPA-34` | Regulations.gov API v4 (EPA refinery rulemaking dockets) | GSA eRulemaking… | docket document / comment | live · days | ~2000s | active | P2 | API | A/RA {k,3p} | GZ |
| `SRC:EPA-35` | GHGRP reconsideration rulemaking and RY2025 deadline actions… | EPA OAP / Federal Register | rule action | event · n/a | 2009 (Part 98) | delayed | P1 | PAGE | A/RA | GZ EM |

**I.4 US states and air districts** (45 rows)

| ID | Dataset (form or series) | Publisher | Grain | Cadence · lag | From | Status | P | Ver | Rights | FORL |
|---|---|---|---|---|---|---|---|---|---|---|
| `SRC:ST-01` | Weekly Fuels Watch (refinery inputs, production, stocks) | CEC | Statewide aggregate of all CA refineries (no… | weekly · ~5 days (week ending… | 2005-01-07 | active-redefined | P0 | API | B/FR {at,tu} | HC FL PP |
| `SRC:ST-02` | SB 1322 / SB X1-2 refiner cost disclosure data tables (gross… | CEC (Petroleum data… | Statewide volume-weighted; two anonymised… | monthly · <=45 days after month… | 2023-01 (net… | active | P0 | API | B/FR {at,tu} | HC CT PP |
| `SRC:ST-03` | California's Oil Refineries (capacity list) | CEC Energy Almanac | Refinery | irregular (as-of date) · n/a | as of 2026-07-08… | active | P1 | PAGE | B/FR {at,tu} | XW |
| `SRC:ST-04` | Annual (and monthly) Oil Supply Sources to California Refineries (PIIRA) | CEC Energy Almanac | Statewide aggregate | annual (monthly companion) · ~2-3 months after year end | 1982 | active | P1 | PAGE | B/FR {at,tu} | AC HC |
| `SRC:ST-05` | Foreign Sources of Crude Oil Imports to California (by country) (PIIRA) | CEC Energy Almanac | Statewide aggregate by origin country | annual · ~3 months | unknown (multi-year… | active | P1 | SNIP | B/FR {at,tu} | AC HC |
| `SRC:ST-06` | Estimated Gasoline Price Breakdown and Margins | CEC | Statewide average | monthly (formerly weekly) · ~2 months (Jan 2026… | unknown | active-redefined | P1 | SNIP·U | B/FR {at,tu} | CT |
| `SRC:ST-07` | DPMO annual report, market updates and consumer advisories (SB X1-2 (PRC 25350 et seq.)) | DPMO | Market-level narrative; aggregated refiner… | annual report + ad hoc… · annual report ~10 months… | 2024 (DPMO created… | active | P1 | SNIP·U | B/FR {at,tu} | CT |
| `SRC:ST-08` | SB X1-2 maximum gross gasoline refining margin and penalty… (Docket 23-SB-02; PRC 25355.5) | CEC | Policy parameter (no dataset) | event · n/a | 2023-03 (SB X1-2) | suspended | P1 | PAGE | B/FR {at,tu} | GZ |
| `SRC:ST-09` | AB X2-1 resupply planning, minimum inventory and… | CEC | Refiner filings confidential; only… | event · n/a | 2024-10 (AB X2-1) | delayed | P1 | PAGE | B/FR {at,tu} | GZ |
| `SRC:ST-10` | LCFS Data Dashboard (incl. quarterly credit/deficit summaries) (LCFS (17 CCR 95480)) | CARB | Program aggregate by fuel type | monthly price; quarterly… · ~1-3 months (page… | 2011 | active | P1 | API | B/FR {at,tu} | GZ CT |
| `SRC:ST-11` | Monthly LCFS Credit Transfer Activity Reports | CARB | Program aggregate | monthly · ~4-6 weeks (Aug 2026… | c.2013 (memory) | active | P0 | API | B/FR {at,tu} | GZ CT |
| `SRC:ST-12` | LCFS current certified fuel pathways / carbon intensities (LCFS pathways) | CARB | Fuel pathway (applicant facility) | irregular (frequent) · days-weeks | 2011 | active | P1 | API | B/FR {at,tu} | GZ |
| `SRC:ST-13` | Cap-and-Invest (formerly Cap-and-Trade) joint auction notices… (17 CCR 95800 et seq.) | CARB | Market aggregate | quarterly (Feb/May/Aug/Nov) · ~7 days results; ~4… | 2012-11 | active-redefined | P1 | PAGE | B/FR {at,tu} | GZ CT |
| `SRC:ST-14` | Cap-and-Invest program data (compliance instrument report… (17 CCR 95800 et seq.) | CARB | Entity/facility (allocation, compliance… | quarterly/annual · months | 2013 | active | P1 | PAGE | B/FR {at,tu} | GZ EM |
| `SRC:ST-15` | Mandatory GHG Reporting (MRR) annual facility and entity… (17 CCR 95100 (MRR)) | CARB | Facility and supplier entity (ARB ID) | annual · ~10-11 months (2024 data… | 2008 | active | P1 | PAGE | B/FR {at,tu} | EM XW |
| `SRC:ST-16` | Refinery Real-Time Community and Fenceline Monitoring… (Refinery air monitoring program) | CARB (with air districts) | Refinery fenceline path/point monitors and… | real-time (minutes) · near-real-time | c.2019-2020… | active | P1 | PAGE | C/IM {tu} | RL |
| `SRC:ST-17` | Refinery Flare Monitoring data (Reg 12 Rule 11 monthly reports) (Reg 12-11) | BAAQMD | Flare (about 18 flares at 5 refineries) | monthly (daily values) · ~90-120 days (30-day… | 2019 online… | active | P1 | PAGE | B/FR {at,tu} | RL HC PP |
| `SRC:ST-18` | Flare Causal Analysis Reports (Reg 12 Rule 12) (Reg 12-12) | BAAQMD | Reportable flaring event per refinery/flare | event · <=60 days after end of… | 2019 online | active | P1 | PAGE | B/FR {at,tu} | RL |
| `SRC:ST-19` | Rule 12-15 refinery fenceline monitoring plans and public data… (Reg 12-15) | BAAQMD | Refinery fenceline open-path (UV-DOAS, FTIR… | real-time (minutes) · near-real-time | c.2013 (Richmond)… | active | P1 | PAGE | C/IM {tu} | RL |
| `SRC:ST-20` | Emission inventory tools and facility toxics (plant-number… (Reg 12-15 refinery EI; AB 2588) | BAAQMD | Facility (plant/site number, e.g. B2758) | annual · 1-2 years | varies | active | P1 | SNIP·U | B/FR {at,tu} | AC EM |
| `SRC:ST-21` | Rule 1118 Flare Event Notification System (FENS) public portal… (Rule 1118 (amended 2024-04-05)) | SCAQMD | Flare event at 7 refineries, 3 H2 plants, 1… | event, near-real-time · planned: >=24h before… | unknown (FENS… | active | P1 | API | B/FR {at,tu} | RL PP FL |
| `SRC:ST-22` | Rule 1118 quarterly flare emission reports and annual flare… | SCAQMD | Flare and facility | quarterly; annual · <=30 days after quarter… | 1998 (annual… | active | P1 | SNIP·U | B/FR {at,tu} | RL |
| `SRC:ST-23` | Rule 1180 / 1180.1 refinery fenceline and community air… | SCAQMD | Refinery fenceline and community stations | real-time (minutes) · near-real-time; history… | c.2019-2020 | active | P1 | PAGE | B/FR {at,tu} | RL |
| `SRC:ST-24` | FIND facility information and Annual Emission Reporting (AER)… (AER program) | SCAQMD | Facility; equipment/permit unit | annual emissions; weekly… · ~1 year for AER | FY2000-01 (AER) | active | P1 | SNIP·U | B/FR {at,tu} | AC EM |
| `SRC:ST-25` | Air Emission Event Report Database (emissions events and… | TCEQ | Incident x process unit x FIN/EPN x… | event (continuous) · ~24h initial report… | 2003-01-31 | active | P0 | API | B/FR {at,tu} | RL HC FL PP |
| `SRC:ST-26` | Point Source Emissions Inventory (STARS) annual data (30 TAC 101.10) | TCEQ | Emission point (EPN) x facility/unit (FIN) x… | annual · ~13 months (RY2024… | RY2014 site… | active | P1 | API | B/FR {at,tu} | AC EM |
| `SRC:ST-27` | Central Registry (Regulated Entity RN / Customer CN) | TCEQ | Regulated entity (site) and customer (company) | continuous · days | c.2000s | active | P1 | API | B/FR {at,tu} | XW |
| `SRC:ST-28` | Automated Gas Chromatograph (AutoGC) hourly VOC monitoring (TAMIS / monops) | TCEQ | Ambient monitoring site (AQS ID) | hourly · near-real-time… | c.1990s (site-depen… | active | P1 | PAGE | B/FR {at,tu} | RL |
| `SRC:ST-29` | RRC datasets: Production Data Query, bulk downloads, T-4… (PDQ; T-4) | RRC | Lease/field/operator; pipeline system | monthly (PDQ) · ~2-3 months | 1993-01 (PDQ) | active | P2 | SNIP·U | B/FR {at,tu} | CX |
| `SRC:ST-30` | ERIC Annual Certified Emissions public data sets (LAC 33:III.919 (ERIC)) | LDEQ | Facility (Agency Interest) x pollutant | annual (files refreshed… · ~1 year | 1991 | active | P1 | PAGE | B/FR {at,tu} | AC EM |
| `SRC:ST-31` | EDMS document search (permits, incident follow-up reports… (LAC 33:I.3923-3925) | LDEQ | Facility (AI) documents; permits list… | continuous · written discharge report… | c.1990s scans | active | P1 | API | B/FR {at,tu} | GZ XW |
| `SRC:ST-32` | Clean Fuel Standard data and reports (monthly credit… (WAC 173-424) | Washington Dept. of… | Program aggregate | monthly; quarterly · monthly by end of… | 2023 | active | P1 | PAGE | B/FR {at,tu} | GZ CT |
| `SRC:ST-33` | Climate Commitment Act cap-and-invest auction results (RCW 70A.65) | Washington Dept. of… | Market aggregate | quarterly · ~7 days | 2023-02 | active | P1 | SNIP·U | B/FR {at,tu} | GZ CT |
| `SRC:ST-34` | Refinery and fuel price transparency reporting (status check) | Washington Legislature /… | n/a | n/a · n/a | n/a | unknown | P2 | PAGE | B/FR {at,tu} | GZ |
| `SRC:ST-35` | Clean Fuels Program monthly credit transfer report and… (OAR 340-253; HB 2017) | Oregon DEQ | Program aggregate (transfer-level detail… | monthly; quarterly · ~2 days monthly (Oct… | 2016 | active | P1 | API | B/FR {at,tu} | GZ CT |
| `SRC:ST-36` | HB21-1189 fenceline monitoring - Suncor Commerce City refinery (HB21-1189 (Air Toxics); Reg 30) | Colorado CDPHE APCD /… | Refinery fenceline monitors | real-time · near-real-time | c.2023 | active | P1 | API | C/IM {tu} | RL |
| `SRC:ST-37` | Delaware Environmental Release Notification System (DERNS) (7 Del. C. ch. 60 release reporting) | Delaware DNREC | Release event at facility (incl. Delaware… | event · near-real-time (operator… | unknown | active | P1 | SNIP·U | B/FR {at,tu} | RL |
| `SRC:ST-38` | MiEnviro Portal (permits, inspections, violation notices) and… | Michigan EGLE | Facility (SRN) documents | continuous docs; annual… · varies | varies | active | P2 | SNIP·U | B/FR {at,tu} | GZ XW |
| `SRC:ST-39` | Virtual File Cabinet (VFC) and air permits for BP Whiting (Source ID 089-00453) | Indiana IDEM | Facility documents (emission statements… | continuous · varies | varies | active | P2 | SNIP·U | B/FR {at,tu} | GZ XW |
| `SRC:ST-40` | Document Explorer and Annual Emission Reports (ICEMAN) (35 IAC 254) | Illinois EPA | Facility documents | continuous; AER annual… · varies | varies | active | P2 | SNIP·U | B/FR {at,tu} | GZ XW |
| `SRC:ST-41` | Air Emission Reports (AES) and Air Emissions Program… (25 Pa. Code 135.3) | Pennsylvania DEP | Facility and source (unit) | annual · ~1 year | 1990 (inventories) | active | P2 | SNIP·U | B/FR {at,tu} | AC EM |
| `SRC:ST-42` | NJDEP DataMiner (multi-media reports incl. air emission… (N.J.A.C. 7:27-21) | New Jersey DEP | Facility (PI number) | varies · varies | varies | active | P2 | SNIP·U | B/FR {at,tu} | GZ XW |
| `SRC:ST-43` | Permitted facility air emissions data (annual point-source… (Minn. R. 7019.3000 (CEDR)) | Minnesota PCA | Facility x SCC x pollutant | annual · ~1 year | c.2000s | active | P2 | SNIP·U | B/FR {at,tu} | AC EM |
| `SRC:ST-44` | Combined: state permit/document repositories and annual… (Title V permits; state EI rules) | Other refinery-state… | Facility | annual EI; continuous… · varies | varies | unknown | P2 | MEM·U | B/FR {at,tu} | GZ XW |
| `SRC:ST-45` | Combined: state motor fuel tax gallon reports and fuel quality… | State revenue/tax… | State aggregate | monthly (tax) / periodic… · 1-3 months | varies | unknown | P2 | MEM·U | B/FR {at,tu} | CT |

**I.5 Canada: federal, provincial, industry** (47 rows)

| ID | Dataset (form or series) | Publisher | Grain | Cadence · lag | From | Status | P | Ver | Rights | FORL |
|---|---|---|---|---|---|---|---|---|---|---|
| `SRC:CA-01` | Petroleum products by supply and disposition, monthly | Statistics Canada | 31 products x 11 supply/disposition lines… | monthly · ~2 months (Aug-2026… | 2019-01 | active | P0 | API | A/RA {at} | AC HC PP |
| `SRC:CA-02` | Supply and disposition of crude oil and equivalent (monthly) (Table 25-10-0063-01) | Statistics Canada | 35 lines: production by type (light/medium… | monthly · ~2 months (Aug-2026… | 2016-01 | active | P0 | API | A/RA {at} | AC HC PP |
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
| `SRC:CA-19` | Market Snapshots; Canada's Pipeline System 2026 (RPP chapter)… (Web reports) | Canada Energy Regulator | refinery/region narrative; occasional… | irregular (weekly-monthly… · n/a | snapshots ~2010s… | active | P2 | PAGE | B/RA {at,tu} | XW |
| `SRC:CA-20` | North American Crude Oil Refinery and Upgrader Capacity; NACEI… | NACEI | facility (refinery, upgrader, asphalt… | static · n/a | 2017-08 vintage | archived | P2 | API | A/RA {at} | XW |
| `SRC:CA-21` | Energy Fact Book (2025-2026 edition; Spring 2026 update) | Natural Resources Canada… | refinery counts and capacity by type… | annual (+spring update) · ~5 months | annual editions | active | P1 | PAGE | C/IM {nc,tu} | XW |
| `SRC:CA-22` | Daily average retail and wholesale (rack) fuel prices by city | Natural Resources Canada | product (regular/mid/premium gasoline… | daily (weekly/monthly/annua… · 1 day (data to 2026-11-27) | rack ~2001-2004… | active | P1 | PAGE | C/IM {3p,tu} | CT |
| `SRC:CA-23` | National Pollutant Release Inventory (NPRI) single-year… | Environment and Climate… | facility x substance (releases to… | annual · ~11 months (2025 data… | 1993 (program… | active | P0 | API | A/RA {at} | XW EM |
| `SRC:CA-24` | Greenhouse Gas Reporting Program (GHGRP) facility GHG emissions | Environment and Climate… | facility-year (20,685 rows; 18 NAICS 324110… | annual · ~16 months (2024 posted… | 2004 | active | P0 | API | A/RA {at} | XW EM |
| `SRC:CA-25` | Clean Fuel Regulations credit market reporting; CI… | Environment and Climate… | national aggregates (credits… | quarterly (credit market)… · ~1-2 quarters | 2023 (CFR complianc… | active | P1 | API | A/RA {at} | GZ CT |
| `SRC:CA-26` | Environment Canada Crude Oil and Petroleum Product Database | ESTS | oil sample (crudes incl. Canadian… | static · n/a | samples from… | archived | P1 | API | A/RA {at} | AS |
| `SRC:CA-27` | Federal Output-Based Pricing System (OBPS) | Environment and Climate… | program rules; output-based standards | annual compliance · n/a | 2019 | active | P2 | PAGE | B/FR {cp} | GZ |
| `SRC:CA-28` | ST39 Alberta Mineable Oil Sands Plant Statistics (monthly) +… (ST39; ST53) | Alberta Energy Regulator | plant (AER facility ID e.g., ABOS0077192… | monthly · ST39 3 months (Aug-2026… | ST39 online… | active | P0 | PAGE | B/FR {cp} | XW HC RL |
| `SRC:CA-29` | ST3 Alberta Energy Resource Industries Monthly Statistics | Alberta Energy Regulator | province-level supply & disposition (crude… | monthly · 1 month (listed… | decades (archive) | active | P1 | PAGE | B/FR {cp} | HC |
| `SRC:CA-30` | ST98 Alberta Energy Outlook (2026 edition) (ST98-2026) | Alberta Energy Regulator | province aggregates; upgrading and refinery… | annual · released 2026-09-29 | 2016 editions online | active | P1 | PAGE | B/FR {cp} | CX |
| `SRC:CA-31` | ST60 batteries flaring/venting/production (monthly) and ST60B… | Alberta Energy Regulator | crude oil & bitumen battery | monthly (ST60); annual… · 1 month (ST60, 2026-11-26) | unverified | active | P2 | PAGE | B/FR {cp} | CX |
| `SRC:CA-32` | Alberta Public Data: Conventional Volumetric, Facility… | Petrinex (Government of… | facility and well (facility ID: AB + type +… | monthly volumetrics; daily… · ~1-2 months | unverified… | active | P1 | PAGE | C/IM {nc} | CX |
| `SRC:CA-33` | Bitumen Valuation Methodology (BVM) components; oil sands… | Government of Alberta… | monthly BVM inputs (WCS, diluent, transport… | monthly (compiled annually) · ~1 month | 2017 | active | P1 | API | A/RA {at} | CT |
| `SRC:CA-34` | Alberta industrial greenhouse gas compliance (TIER) annual… (TIER Regulation compliance report) | Government of Alberta… | sector aggregates (oil sands, refining, etc.) | annual · ~8 months (2025 results… | 2007 (SGER history… | active | P2 | API | A/RA {at} | GZ |
| `SRC:CA-35` | Saskatchewan Public Data (volumetric and infrastructure) +… (Petrinex SPD) | Petrinex (Saskatchewan… | facility/well (SK facility IDs) | monthly · ~1-2 months | unverified | active | P2 | PAGE | C/IM {nc} | CX |
| `SRC:CA-36` | BC Low Carbon Fuel Standard (Low Carbon Fuels Act) credit… | BC Ministry of Energy… | monthly transfers (volume, value, avg… | monthly · ~1 month (October-2026… | 2015 | active | P1 | PAGE | B/FR {tu} | GZ CT |
| `SRC:CA-37` | Burnaby refinery air permit and emissions; BC industrial… | Metro Vancouver / BC… | facility | annual · unverified | unverified | unknown | P2 | MEM·U | A/RA {at,tu} | GZ |
| `SRC:CA-38` | Emissions Performance Standards (EPS) program aggregated… (O. Reg. 241/19 EPS) | Ontario Ministry of the… | aggregated facility compliance (sector level) | annual · ~19 months (2024 posted… | 2022 | active | P2 | API | A/RA {at} | GZ |
| `SRC:CA-39` | Environmental Occurrences and Spills (Spills Action Centre)… | Ontario MECP | spill occurrence; approval (ECA number) | annual · ~7 months (2025 posted… | 2003 | active | P2 | API | A/RA {at} | RL |
| `SRC:CA-40` | Registre des emissions de gaz a effet de serre (mandatory… (RDOCECA registry) | MELCCFP (Quebec… | establishment-year (Valero Jean-Gaulin… | annual · ~11 months (2025 data… | 2012 (file)… | active | P1 | API | B/RA {at} | XW EM |
| `SRC:CA-41` | SPEDE (Quebec cap-and-trade, WCI) auction results and statistics (SPEDE auctions) | MELCCFP | auction (current and advance vintages) | quarterly · days | 2014 (joint… | active | P1 | API | B/RA {at} | GZ CT |
| `SRC:CA-42` | Weekly maximum petroleum product prices (Petroleum Products Pricing Act) | New Brunswick Energy and… | product (regular/mid/premium gasoline, ULSD… | weekly (effective… · same week | unverified | active | P2 | PAGE | B/FR {cp,tu} | HC CT |
| `SRC:CA-43` | Gasoline and diesel price regulation - historical prices (NSEB gasoline & diesel pricing) | Nova Scotia Energy Board… | product by zone | weekly (Fridays) +… · same week | multi-year archive | active-redefined | P2 | PAGE | B/FR {cp,tu} | HC CT |
| `SRC:CA-44` | Maximum petroleum prices by zone; Braya Come By Chance… (Petroleum Products Act pricing) | Newfoundland and… | product by zone | weekly (plus interrupters) · same week | unverified | active | P2 | PAGE | B/FR {cp,tu} | HC CT |
| `SRC:CA-45` | Canadian Crude Quality Monitoring Program (crudemonitor.ca) | Crude Quality Inc. for… | crude stream/batch (70 streams: 63 crudes +… | ~2-3 samples/month per… · days (WCS sample… | 2005-01 (WCS) | active | P0 | PAGE | C/IM {nc} | AS HC |
| `SRC:CA-46` | Refineries map (Canada's Refining Sector) and biofuels map | Canadian Fuels Association | refinery (name, owner, capacity kb/d)… | ~annual · n/a | 2025 edition… | active | P1 | PAGE | B/FR {cp} | XW |
| `SRC:CA-47` | CAPP Crude Oil Forecast; Canadian Refining Industry and… | CAPP | industry aggregates; refinery list | annual / ad hoc · n/a | multi-year | unknown | P2 | SNIP·U | B/FR {cp} | CX |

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
| `SRC:ASY-15` | Crude Oil Analysis (COA) Database (OpenEI submission 178) | US DOE NETL / USBM (via… | crude sample (9,076 analyses) | static · n/a | 1920-1983 samples | archived | P1 | PAGE | B/RA {at} | AS(A) CVC |
| `SRC:ASY-16` | Open assay compilations (search result) | Kaggle; Zenodo… | n/a | n/a · n/a | n/a | unknown | P2 | SNIP | — (no data) | — |

**I.7 Mexico, international, market** (10 rows)

| ID | Dataset (form or series) | Publisher | Grain | Cadence · lag | From | Status | P | Ver | Rights | FORL |
|---|---|---|---|---|---|---|---|---|---|---|
| `SRC:INT-01` | Base de Datos Institucional (BDI) | PEMEX | refinery (Cadereyta; Madero; Minatitlán… | monthly · ~4-6 weeks per posted… | 1990s (memory) | active | P1 | PAGE | B/FR {tu} | CT HC |
| `SRC:INT-02` | Sistema de Información Energética (SIE) (SIE series) | SENER | refinery; product; price series (memory) | monthly · 1-2 months (memory) | 1990s (memory) | active-redefined | P1 | PAGE | B/FR {k,tu} | CX |
| `SRC:INT-03` | CNH Sistema de Información de Hidrocarburos (SIH) (producción por campo) | CNH (extinct) ->… | field; operator | monthly (legacy) · n/a | legacy | discontinued | P1 | PAGE | B/FR {tu} | CX |
| `SRC:INT-04` | Oil Market Report (free highlights) + IEA free datasets | International Energy… | country/region | monthly (OMR) · ~2 weeks after month… | varies | active | P1 | SNIP | C/IM {nc,sa} | CX |
| `SRC:INT-05` | JODI-Oil World Database (Extended primary/secondary oil) | JODI (IEF + partners) | country flow x product | monthly (~20th) · M-2 (19-Nov-2026 update… | 2002-01 | active | P1 | PAGE | B/FR {at,tu} | CT CX |
| `SRC:INT-06` | Annual Statistical Bulletin 2026 (61st ed.) (ASB) | OPEC Secretariat | country; OPEC member refinery/location… | annual · Apr (data to end-2025) | 1960s (memory) | active | P1 | SNIP | B/FR {cp,tu} | CT CX |
| `SRC:INT-07` | Monthly Oil Market Report (MOMR) | OPEC Secretariat | region/country | monthly · mid-month | 1990s (memory) | active | P2 | SNIP | B/FR {cp,tu} | CT CX |
| `SRC:INT-08` | Rig Count (North America weekly; International monthly) (rig count) | Baker Hughes | rig counts by basin/state/trajectory; by… | weekly (Fri noon CT)… · same day | 1940s US (memory)… | active | P2 | SNIP | B/FR {tu} | CX |
| `SRC:INT-09` | Statistical Review of World Energy 2026 (75th ed.) (consolidated dataset) | Energy Institute (with… | country | annual · ~6 months (June) | 1965 | active | P1 | SNIP | B/FR {tu} | CX |
| `SRC:INT-10` | Public price assessments and official selling prices (OSPs; free price pages) | Argus; S&P Global… | grade price/differential | daily (assessments)… · same day (paid) | n/a | active | P2 | SNIP | C/IM {3p} | CT |

**I.8 Geospatial, satellite and grid** (18 rows)

| ID | Dataset (form or series) | Publisher | Grain | Cadence · lag | From | Status | P | Ver | Rights | FORL |
|---|---|---|---|---|---|---|---|---|---|---|
| `SRC:GEO-01` | HIFLD Open (petroleum refineries; POL terminals; pipelines) (HIFLD Open layers) | DHS CISA HIFLD | facility point / pipeline line | irregular (legacy) · n/a | 2010s | discontinued | P1 | API | A/RA {tu} | XW |
| `SRC:GEO-02` | HIFLD Open final snapshot archives (415-layer Aug-2025 snapshot) | Data Rescue Project /… | facility/line | frozen · n/a | snapshot 2025-08 | archived | P1 | PAGE | A/RA {tu} | XW |
| `SRC:GEO-04` | OSM oil infrastructure tags | OpenStreetMap… | object (way/node/relation) | continuous · minutes | 2004 | active | P1 | API | B/SA {at,sa} | GS XW |
| `SRC:GEO-05` | Global Oil Infrastructure Tracker (GOIT) | Global Energy Monitor | pipeline project | ~annual releases · n/a | n/a | active | P1 | PAGE | B/RA {at,tu} | NB XW |
| `SRC:GEO-07` | VIIRS Nightfire (VNF) nightly detections (VNF V4.0) | Earth Observation Group… | hot-source detection (~750 m M-band pixel… | nightly · ~next day (memory) | 2012 (V2.1 archive) | active | P0 | PAGE | B/FR {at,k} | GS RL FL |
| `SRC:GEO-08` | Annual Global Gas Flaring site catalog (MYC25Q4) + Global Gas… | EOG Payne Institute… | flare site-year | annual · ~6 months | 2012-03 | active | P1 | PAGE | C/IM {nc} | GS |
| `SRC:GEO-09` | FIRMS active fire / thermal anomalies (VIIRS 375 m; MODIS 1 km) (VNP14IMG/VJ114IMG; MCD14) | NASA LANCE FIRMS | hotspot pixel | multiple passes/day · NRT <=3 h; RT <=30 min… | 2000 (MODIS); 2012… | active | P0 | PAGE | A/RA {at,k} | GS RL FL |
| `SRC:GEO-10` | Sentinel-2 MSI via Copernicus Data Space Ecosystem (S2 L1C/L2A) | ESA / EU Copernicus | 10/20/60 m pixel | ~5-day revisit (memory) · hours (memory) | 2015 | active | P1 | SNIP | A/RA {at} | GS |
| `SRC:GEO-11` | Sentinel-1 C-band SAR (IW GRD) (S1 GRD) | ESA / EU Copernicus | ~10 m pixel (memory) | 6-12 day revisit (memory) · hours (memory) | 2014 | active | P2 | MEM·U | A/RA {at} | GS |
| `SRC:GEO-12` | Sentinel-5P TROPOMI NO2/SO2/CH4/CO (S5P L2) | ESA / EU Copernicus… | ~7x7 km at launch (5.5x3.5 km since 2019… | daily · NRT ~3 h (memory) | 2018 | active | P2 | PAGE | A/RA {at} | GS |
| `SRC:GEO-13` | Landsat 8/9 OLI/TIRS Collection 2 (L8/L9 C2 L1/L2) | USGS / NASA | 30 m (SWIR); 100 m TIRS | 16 days each; 8 days… · hours-days | 2013 (L8) | active | P2 | MEM·U | A/RA | GS |
| `SRC:GEO-14` | EMIT L2B CH4 and CO2 plume complexes (V002) (EMITL2BCH4PLM; EMITL2BCO2PLM) | NASA JPL / LP DAAC | plume complex (60 m) | opportunistic ISS passes · days-weeks (manual review) | 2022-08 | active | P1 | SNIP | A/RA | GS |
| `SRC:GEO-15` | Carbon Mapper data portal (Tanager-1; EMIT; airborne) (plumes; sources) | Carbon Mapper (with… | plume/source | tasked/irregular · days-weeks | 2016 airborne… | active | P1 | PAGE | C/IM {nc,sa} | GS |
| `SRC:GEO-16` | MethaneSAT (MethaneSAT L3/L4) | EDF / MethaneSAT LLC | basin area | none (lost) · n/a | 2024 | discontinued | P2 | SNIP | — (no data) {tu} | — |
| `SRC:GEO-18` | PurpleAir sensor API (API v1) | PurpleAir | sensor | real-time (2-min - memory) · minutes | 2016 (memory) | active | P2 | SNIP | C/IM {3p} | GS |
| `SRC:GEO-19` | Hourly Electric Grid Monitor (Form EIA-930) | US EIA | balancing authority / region | hourly · ~1 day | 2015-07 (memory) | active | P1 | API | A/RA | HC |
| `SRC:GEO-20` | ERCOT public data portal + Public API (public reports) | ERCOT | resource/zone | 5-min to daily · minutes-days (60-day… | 2010s | active | P1 | MEM·U | B/FR {tu} | HC |
| `SRC:GEO-21` | ISO/RTO public market data (OASIS; Data Miner 2; market reports) | CAISO; PJM; MISO | node/zone | 5-min to hourly · minutes-days | 2000s | active | P2 | MEM·U | B/FR {at,tu} | HC |
