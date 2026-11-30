# OPEN-DATA-02: state and district counsel packet (BD-342)

Rendered from `registries/open_data_02_rows.toml` by `scripts/counsel/open_data_02.py render`; do not edit by hand. Phase WK0. Roles only: counsel, the rights-review role, the delivery lead.

## 1. What this packet asks of counsel

Forty-five state and air-district rows (`SRC:ST-01`..`ST-45`) are TIER-C with `tu` (terms unverified). RR5 records neither public domain nor CC BY for any of them: the CEC says "CA public record; free; CEC asks citation", CARB and the districts say "public data; free", the rest say "no explicit licence stated". **A citation request is not a licence.** Until counsel rules, every row is internal: quarantine capture only (`UseGrant` basis `QuarantineCapture`, actions `Fetch` and `Retain`; the grantee is the quarantine store's rights-review principal, never an analysis tenant). `Analyze` and `Fit` wait for a recorded grant.

Counsel is asked, row by row, whether the terms make the row public domain or CC BY (with which attribution notice), and which `UseGrant` actions are cleared (`Analyze`, `Fit`, `RedistributeRaw`, `RedistributeDerived`). Each row is decided alone; a ruling never applies to a sibling row by analogy. Operator fenceline rows `ST-16` and `ST-19` ("terms vary") are listed, and decided per operator site if counsel requires. `BD-375` takes counsel's answer for `ST-01`, `ST-02`, `ST-11` and `ST-25`.

## 2. Delivery to counsel

**Status: pending. This needs the owner (the delivery lead, role); it is not done.** No packet has been sent to counsel, no counsel contact is recorded, and no receipt exists. When the delivery lead sends it, the receipt (role, UTC, packet BLAKE3, channel reference) is appended to `evidence/BD-342/delivery.jsonl` and a decide-by date is set for each row before its public activation. Until then nothing is decided, and silence past a decide-by decides nothing: the row stays internal.

## 3. Application rule

- A `Cleared` ruling is applied in ONE change record that moves the row's tier, right and obligations (`rights_current`) and its `PP` tag together. `PP` is added only if §52.6 names a public product for the row at the current phase; a cleared row with no §52.6 product gets no `PP`.
- `PP` on a row that still carries `tu` is refused (§49.8 (h)).
- A `Cleared` ruling needs a counsel opinion digest. A citation request in a terms page is not one.
- A cleared row's handoff to the monitor or tracker owner (BD-352 / BD-073) carries its notice: for a CEC row both the last-updated date and the retrieval date of the source; for every other cleared monitor input a source citation. Clearing the rights row never by itself authorises activation of the public product: with the notice missing the row stays inactive (internal) and is reported `Cleared-NoticeMissing`.
- Counsel clearing only some actions is recorded as exactly those actions (basis `CounselOpinion`); never widened.
- Terms digest drift at a later fetch is refusal 514 `source_terms_changed` until re-classified.

## 4. The 45 rows

Order: TCEQ, SCAQMD, BAAQMD and the CEC first (priority 1), then the rest in id order. Every row is currently `Pending`: default `internal; QuarantineCapture {Fetch, Retain} only`, no `PP`. The terms snapshot kind says what was captured: `terms_page` (the publisher's terms page), `dataset_page` (no usable terms page was reachable, so the row's own dataset page, where RR5 read the wording) or `capture_failure_record` (nothing usable was reachable; the record of the attempts is what is digested).

### 4.1 Priority 1: TCEQ, SCAQMD, BAAQMD, CEC

#### SRC:ST-25

- Publisher: Texas Commission on Environmental Quality (TCEQ)
- Dataset: Air Emission Event Report Database (emissions events and scheduled MSS)
- RR5 licence wording: US state public record; free; no explicit licence stated
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: terms_page, https://www.tceq.texas.gov/help/policies/disclaimer_policy.html, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `d7e25e2ab3829b443d34411db53b06a2fa569212a46832b7c3442c6b1ff7103a`
- Public products (§52.6): unit-event monitor
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the public activation of the unit-event monitor row for SRC:ST-25 (producer BD-352)
- Ruling: Pending

#### SRC:ST-26

- Publisher: TCEQ
- Dataset: Point Source Emissions Inventory (STARS) annual data
- RR5 licence wording: US state public record; free; no explicit licence stated
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: terms_page, https://www.tceq.texas.gov/help/policies/disclaimer_policy.html, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `d7e25e2ab3829b443d34411db53b06a2fa569212a46832b7c3442c6b1ff7103a`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-26: none is named in §52.6, so it stays internal
- Ruling: Pending

#### SRC:ST-27

- Publisher: TCEQ
- Dataset: Central Registry (Regulated Entity RN / Customer CN)
- RR5 licence wording: US state public record; free; no explicit licence stated
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: terms_page, https://www.tceq.texas.gov/help/policies/disclaimer_policy.html, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `d7e25e2ab3829b443d34411db53b06a2fa569212a46832b7c3442c6b1ff7103a`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-27: none is named in §52.6, so it stays internal
- Ruling: Pending

#### SRC:ST-28

- Publisher: TCEQ
- Dataset: Automated Gas Chromatograph (AutoGC) hourly VOC monitoring
- RR5 licence wording: US state public record; free; no explicit licence stated
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: terms_page, https://www.tceq.texas.gov/help/policies/disclaimer_policy.html, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `d7e25e2ab3829b443d34411db53b06a2fa569212a46832b7c3442c6b1ff7103a`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-28: none is named in §52.6, so it stays internal
- Ruling: Pending

#### SRC:ST-21

- Publisher: South Coast AQMD (SCAQMD)
- Dataset: Rule 1118 Flare Event Notification System (FENS) public portal and flare map
- RR5 licence wording: District public data; free
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: terms_page, https://www.aqmd.gov/nav/about/policies, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `a249af438f48cd0fa20fd2f6e535d300d8a2b0ea3de3ddbbda734bb3a28e1da6`
- Public products (§52.6): unit-event monitor
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the public activation of the unit-event monitor row for SRC:ST-21 (producer BD-352)
- Ruling: Pending

#### SRC:ST-22

- Publisher: SCAQMD
- Dataset: Rule 1118 quarterly flare emission reports and annual flare summary reports
- RR5 licence wording: District public data; free
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: terms_page, https://www.aqmd.gov/nav/about/policies, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `a249af438f48cd0fa20fd2f6e535d300d8a2b0ea3de3ddbbda734bb3a28e1da6`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-22: none is named in §52.6, so it stays internal
- Ruling: Pending

#### SRC:ST-23

- Publisher: SCAQMD
- Dataset: Rule 1180 / 1180.1 refinery fenceline and community air monitoring
- RR5 licence wording: District/operator data; free
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: terms_page, https://www.aqmd.gov/nav/about/policies, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `a249af438f48cd0fa20fd2f6e535d300d8a2b0ea3de3ddbbda734bb3a28e1da6`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-23: none is named in §52.6, so it stays internal
- Ruling: Pending

#### SRC:ST-24

- Publisher: SCAQMD
- Dataset: FIND facility information and Annual Emission Reporting (AER) public inquiry
- RR5 licence wording: District public data; free
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: terms_page, https://www.aqmd.gov/nav/about/policies, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `a249af438f48cd0fa20fd2f6e535d300d8a2b0ea3de3ddbbda734bb3a28e1da6`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-24: none is named in §52.6, so it stays internal
- Ruling: Pending

#### SRC:ST-17

- Publisher: Bay Area AQMD (BAAQMD)
- Dataset: Refinery Flare Monitoring data (Reg 12 Rule 11 monthly reports)
- RR5 licence wording: District public data; free
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: terms_page, https://www.baaqmd.gov/terms-of-use, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `d176d74afe9f29dda9c0175d9cbd5961657eb480b49217a7b0a62ed35c2b8bd2`
- Public products (§52.6): unit-event monitor
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the public activation of the unit-event monitor row for SRC:ST-17 (producer BD-352)
- Ruling: Pending

#### SRC:ST-18

- Publisher: BAAQMD
- Dataset: Flare Causal Analysis Reports (Reg 12 Rule 12)
- RR5 licence wording: District public data; free
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: terms_page, https://www.baaqmd.gov/terms-of-use, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `d176d74afe9f29dda9c0175d9cbd5961657eb480b49217a7b0a62ed35c2b8bd2`
- Public products (§52.6): unit-event monitor
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the public activation of the unit-event monitor row for SRC:ST-18 (producer BD-352)
- Ruling: Pending

#### SRC:ST-19

- Publisher: BAAQMD
- Dataset: Rule 12-15 refinery fenceline monitoring plans and public data websites
- RR5 licence wording: Operator websites; terms vary
- Rights (D10-v2): `C/IM {tu}`; current: `C/IM {tu}`; `PP`: no
- Terms snapshot: terms_page, https://www.baaqmd.gov/terms-of-use, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `d176d74afe9f29dda9c0175d9cbd5961657eb480b49217a7b0a62ed35c2b8bd2`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-19: none is named in §52.6, so it stays internal
- Ruling: Pending

#### SRC:ST-20

- Publisher: BAAQMD
- Dataset: Emission inventory tools and facility toxics (plant-number keyed)
- RR5 licence wording: District public data; free
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: terms_page, https://www.baaqmd.gov/terms-of-use, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `d176d74afe9f29dda9c0175d9cbd5961657eb480b49217a7b0a62ed35c2b8bd2`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-20: none is named in §52.6, so it stays internal
- Ruling: Pending

#### SRC:ST-01

- Publisher: California Energy Commission (CEC)
- Dataset: Weekly Fuels Watch (refinery inputs, production, stocks)
- RR5 licence wording: CA public record; free; CEC asks citation incl. last-updated and retrieval date
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: terms_page, https://www.energy.ca.gov/conditions-of-use, HTTP 200, captured 2026-11-30T17:30:25Z
- Terms snapshot BLAKE3: `952adf45b2f594e8c757a260955cf50d8bde0fbbd623acbdf1e4032675a11da5`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-01: none is named in §52.6, so it stays internal
- Ruling: Pending

#### SRC:ST-02

- Publisher: CEC (Petroleum data; DPMO uses)
- Dataset: SB 1322 / SB X1-2 refiner cost disclosure data tables (gross and net gasoline refining margin)
- RR5 licence wording: CA public record; free; CEC asks citation incl. last-updated and retrieval date
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: terms_page, https://www.energy.ca.gov/conditions-of-use, HTTP 200, captured 2026-11-30T17:30:25Z
- Terms snapshot BLAKE3: `952adf45b2f594e8c757a260955cf50d8bde0fbbd623acbdf1e4032675a11da5`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-02: none is named in §52.6, so it stays internal
- Ruling: Pending

#### SRC:ST-03

- Publisher: CEC Energy Almanac
- Dataset: California's Oil Refineries (capacity list)
- RR5 licence wording: CA public record; free; CEC asks citation incl. last-updated and retrieval date
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: terms_page, https://www.energy.ca.gov/conditions-of-use, HTTP 200, captured 2026-11-30T17:30:25Z
- Terms snapshot BLAKE3: `952adf45b2f594e8c757a260955cf50d8bde0fbbd623acbdf1e4032675a11da5`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-03: none is named in §52.6, so it stays internal
- Ruling: Pending

#### SRC:ST-04

- Publisher: CEC Energy Almanac
- Dataset: Annual (and monthly) Oil Supply Sources to California Refineries
- RR5 licence wording: CA public record; free; CEC asks citation incl. last-updated and retrieval date
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: terms_page, https://www.energy.ca.gov/conditions-of-use, HTTP 200, captured 2026-11-30T17:30:25Z
- Terms snapshot BLAKE3: `952adf45b2f594e8c757a260955cf50d8bde0fbbd623acbdf1e4032675a11da5`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-04: none is named in §52.6, so it stays internal
- Ruling: Pending

#### SRC:ST-05

- Publisher: CEC Energy Almanac
- Dataset: Foreign Sources of Crude Oil Imports to California (by country)
- RR5 licence wording: CA public record; free; CEC asks citation incl. last-updated and retrieval date
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: terms_page, https://www.energy.ca.gov/conditions-of-use, HTTP 200, captured 2026-11-30T17:30:25Z
- Terms snapshot BLAKE3: `952adf45b2f594e8c757a260955cf50d8bde0fbbd623acbdf1e4032675a11da5`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-05: none is named in §52.6, so it stays internal
- Ruling: Pending

#### SRC:ST-06

- Publisher: CEC
- Dataset: Estimated Gasoline Price Breakdown and Margins
- RR5 licence wording: CA public record; free; CEC asks citation incl. last-updated and retrieval date
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: terms_page, https://www.energy.ca.gov/conditions-of-use, HTTP 200, captured 2026-11-30T17:30:25Z
- Terms snapshot BLAKE3: `952adf45b2f594e8c757a260955cf50d8bde0fbbd623acbdf1e4032675a11da5`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-06: none is named in §52.6, so it stays internal
- Ruling: Pending

#### SRC:ST-07

- Publisher: CEC Division of Petroleum Market Oversight (DPMO)
- Dataset: DPMO annual report, market updates and consumer advisories
- RR5 licence wording: CA public record; free; CEC asks citation incl. last-updated and retrieval date
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: terms_page, https://www.energy.ca.gov/conditions-of-use, HTTP 200, captured 2026-11-30T17:30:25Z
- Terms snapshot BLAKE3: `952adf45b2f594e8c757a260955cf50d8bde0fbbd623acbdf1e4032675a11da5`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-07: none is named in §52.6, so it stays internal
- Ruling: Pending

#### SRC:ST-08

- Publisher: CEC
- Dataset: SB X1-2 maximum gross gasoline refining margin and penalty (policy status)
- RR5 licence wording: CA public record; free; CEC asks citation incl. last-updated and retrieval date
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: terms_page, https://www.energy.ca.gov/conditions-of-use, HTTP 200, captured 2026-11-30T17:30:25Z
- Terms snapshot BLAKE3: `952adf45b2f594e8c757a260955cf50d8bde0fbbd623acbdf1e4032675a11da5`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-08: none is named in §52.6, so it stays internal
- Ruling: Pending

#### SRC:ST-09

- Publisher: CEC
- Dataset: AB X2-1 resupply planning, minimum inventory and maintenance/turnaround reporting (rulemaking status)
- RR5 licence wording: CA public record; free; CEC asks citation incl. last-updated and retrieval date
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: terms_page, https://www.energy.ca.gov/conditions-of-use, HTTP 200, captured 2026-11-30T17:30:25Z
- Terms snapshot BLAKE3: `952adf45b2f594e8c757a260955cf50d8bde0fbbd623acbdf1e4032675a11da5`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-09: none is named in §52.6, so it stays internal
- Ruling: Pending

### 4.2 Priority 2: the rest, in id order

#### SRC:ST-10

- Publisher: California Air Resources Board (CARB)
- Dataset: LCFS Data Dashboard (incl. quarterly credit/deficit summaries)
- RR5 licence wording: CARB public data; free
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: dataset_page, https://ww2.arb.ca.gov/resources/documents/lcfs-data-dashboard, HTTP 200, captured 2026-11-30T17:30:25Z
- Terms snapshot BLAKE3: `46d55a15f8e8ba83e425507b35f69618106cd2891057b68121bb828bf5101f48`
- Public products (§52.6): compliance-credit cost tracker
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the public activation of the compliance-credit cost tracker row for SRC:ST-10 (producer BD-352 / BD-312.4)
- Ruling: Pending

#### SRC:ST-11

- Publisher: CARB
- Dataset: Monthly LCFS Credit Transfer Activity Reports
- RR5 licence wording: CARB public data; free
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: dataset_page, https://ww2.arb.ca.gov/resources/documents/monthly-lcfs-credit-transfer-activity-reports, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `510b451986a5847dfdf13f1cd78670deffc2fa2a6d3f1528fcd2d35d66b3b86c`
- Public products (§52.6): compliance-credit cost tracker
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the public activation of the compliance-credit cost tracker row for SRC:ST-11 (producer BD-352 / BD-312.4)
- Ruling: Pending

#### SRC:ST-12

- Publisher: CARB
- Dataset: LCFS current certified fuel pathways / carbon intensities
- RR5 licence wording: CARB public data; free
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: dataset_page, https://ww2.arb.ca.gov/resources/documents/lcfs-pathway-certified-carbon-intensities, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `536d319e83c529e34ee27dcdedf429568bb3364933c31c4e42f2646512886816`
- Public products (§52.6): compliance-credit cost tracker
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the public activation of the compliance-credit cost tracker row for SRC:ST-12 (producer BD-352 / BD-312.4)
- Ruling: Pending

#### SRC:ST-13

- Publisher: CARB
- Dataset: Cap-and-Invest (formerly Cap-and-Trade) joint auction notices and results (CA-Quebec)
- RR5 licence wording: CARB public data; free
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: dataset_page, https://ww2.arb.ca.gov/our-work/programs/cap-and-trade-program/auction-information/auction-notices-and-reports, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `bb12f36edcf6b4095b94938d5ce730fa74baf7dcaeb82046edb01850494af766`
- Public products (§52.6): compliance-credit cost tracker
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the public activation of the compliance-credit cost tracker row for SRC:ST-13 (producer BD-352 / BD-312.4)
- Ruling: Pending

#### SRC:ST-14

- Publisher: CARB
- Dataset: Cap-and-Invest program data (compliance instrument report, allowance allocation, compliance reports, market transfers)
- RR5 licence wording: CARB public data; free
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: dataset_page, https://ww2.arb.ca.gov/our-work/programs/cap-and-invest-program, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `6388aed45a1c694859f197630b52c37619cf23395262f4932b7c11760695d2bd`
- Public products (§52.6): compliance-credit cost tracker
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the public activation of the compliance-credit cost tracker row for SRC:ST-14 (producer BD-352 / BD-312.4)
- Ruling: Pending

#### SRC:ST-15

- Publisher: CARB
- Dataset: Mandatory GHG Reporting (MRR) annual facility and entity emissions
- RR5 licence wording: CARB public data; free
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: dataset_page, https://ww2.arb.ca.gov/mrr-data, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `4154094142aa0db9a79588c77e2255b66f28d95520b4d53cad12a807a3118c77`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-15: none is named in §52.6, so it stays internal
- Ruling: Pending

#### SRC:ST-16

- Publisher: CARB (with air districts)
- Dataset: Refinery Real-Time Community and Fenceline Monitoring directory (all CA refineries)
- RR5 licence wording: Operator-run websites; terms vary; no bulk API in most
- Rights (D10-v2): `C/IM {tu}`; current: `C/IM {tu}`; `PP`: no
- Terms snapshot: dataset_page, https://ww2.arb.ca.gov/our-work/programs/incident-air-monitoring/refinery-air-monitoring/refinery-real-time-community-and, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `49c3297a544e8895a1143d6e1679a9f6d3fb84e2440af429d5d9e4434263d35f`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-16: none is named in §52.6, so it stays internal
- Ruling: Pending

#### SRC:ST-29

- Publisher: Railroad Commission of Texas (RRC)
- Dataset: RRC datasets: Production Data Query, bulk downloads, T-4 pipeline permits and GIS
- RR5 licence wording: US state public record; free; no explicit licence stated
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: terms_page, https://www.rrc.texas.gov/site-policies/, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `735f6194f0c1c56250a33da4a19e36374cd78152d5dc455bf2605e5bcacdafee`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-29: none is named in §52.6, so it stays internal
- Ruling: Pending

#### SRC:ST-30

- Publisher: Louisiana DEQ (LDEQ)
- Dataset: ERIC Annual Certified Emissions public data sets
- RR5 licence wording: US state public record; free; no explicit licence stated
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: terms_page, https://www.deq.louisiana.gov/about-ldeq/privacy-page, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `d59681c5ea814392d40d60a8cca3cbd9b276faeab071ba2bea3f2ca1f61cbefb`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-30: none is named in §52.6, so it stays internal
- Ruling: Pending

#### SRC:ST-31

- Publisher: LDEQ
- Dataset: EDMS document search (permits, incident follow-up reports, enforcement) incl. SPOC unauthorized discharge notifications
- RR5 licence wording: US state public record; free; no explicit licence stated
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: terms_page, https://www.deq.louisiana.gov/about-ldeq/privacy-page, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `d59681c5ea814392d40d60a8cca3cbd9b276faeab071ba2bea3f2ca1f61cbefb`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-31: none is named in §52.6, so it stays internal
- Ruling: Pending

#### SRC:ST-32

- Publisher: Washington Dept. of Ecology
- Dataset: Clean Fuel Standard data and reports (monthly credit transactions, quarterly summaries)
- RR5 licence wording: US state public record; free; no explicit licence stated
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: terms_page, https://ecology.wa.gov/About-us/Accountability-transparency/Website-information/Copyright-information, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `38ce03aeeffc5e7e013c14e4547662908da9ff0b4ff99f5998f6e82d21a44245`
- Public products (§52.6): compliance-credit cost tracker
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the public activation of the compliance-credit cost tracker row for SRC:ST-32 (producer BD-352 / BD-312.4)
- Ruling: Pending

#### SRC:ST-33

- Publisher: Washington Dept. of Ecology
- Dataset: Climate Commitment Act cap-and-invest auction results
- RR5 licence wording: US state public record; free; no explicit licence stated
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: terms_page, https://ecology.wa.gov/About-us/Accountability-transparency/Website-information/Copyright-information, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `38ce03aeeffc5e7e013c14e4547662908da9ff0b4ff99f5998f6e82d21a44245`
- Public products (§52.6): compliance-credit cost tracker
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the public activation of the compliance-credit cost tracker row for SRC:ST-33 (producer BD-352 / BD-312.4)
- Ruling: Pending

#### SRC:ST-34

- Publisher: Washington Legislature / UTC (proposed)
- Dataset: Refinery and fuel price transparency reporting (status check)
- RR5 licence wording: US state public record; free; no explicit licence stated
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: dataset_page, https://lawfilesext.leg.wa.gov/biennium/2025-26/Pdf/Bills/Session%20Laws/House/2215-S2.SL.pdf, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `1c1f6e825b0384e88584efe6406f1b232c12731ba72b81f9dff6e1bb76c8b425`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-34: none is named in §52.6, so it stays internal
- Ruling: Pending

#### SRC:ST-35

- Publisher: Oregon DEQ
- Dataset: Clean Fuels Program monthly credit transfer report and quarterly data summaries
- RR5 licence wording: US state public record; free; no explicit licence stated
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: dataset_page, https://www.oregon.gov/deq/ghgp/cfp/pages/monthly-data.aspx, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `edf57974959f8ef47a65ed8e383978a1d4c2ed425a79743c5969a2ba339a7efe`
- Public products (§52.6): compliance-credit cost tracker
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the public activation of the compliance-credit cost tracker row for SRC:ST-35 (producer BD-352 / BD-312.4)
- Ruling: Pending

#### SRC:ST-36

- Publisher: Colorado CDPHE APCD / Suncor (operator)
- Dataset: HB21-1189 fenceline monitoring - Suncor Commerce City refinery
- RR5 licence wording: Operator website; CDPHE says it cannot validate accuracy
- Rights (D10-v2): `C/IM {tu}`; current: `C/IM {tu}`; `PP`: no
- Terms snapshot: terms_page, https://cdphe.colorado.gov/contact-us/privacy-notice, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `981cfa3faf6cb8a6030e7b8ef323e1119f1401bbba38ad23dffdcb39d44518fb`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-36: none is named in §52.6, so it stays internal
- Ruling: Pending

#### SRC:ST-37

- Publisher: Delaware DNREC
- Dataset: Delaware Environmental Release Notification System (DERNS)
- RR5 licence wording: US state public record; free; no explicit licence stated
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: terms_page, http://delaware.gov/help/privacy, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `da5e10f94b969fb6b3259b7471db06fd7e51c649434cc756034433b328e84fd9`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-37: none is named in §52.6, so it stays internal
- Ruling: Pending

#### SRC:ST-38

- Publisher: Michigan EGLE
- Dataset: MiEnviro Portal (permits, inspections, violation notices) and MAERS emissions
- RR5 licence wording: US state public record; free; no explicit licence stated
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: terms_page, https://www.michigan.gov/policies, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `c8696b5493eebcb8fe4d198aca4f9f09b0526607c900d0f50e777bc49a0ee323`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-38: none is named in §52.6, so it stays internal
- Ruling: Pending

#### SRC:ST-39

- Publisher: Indiana IDEM
- Dataset: Virtual File Cabinet (VFC) and air permits for BP Whiting
- RR5 licence wording: US state public record; free; no explicit licence stated
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: terms_page, https://www.in.gov/core/policies.html, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `53ce26a6a96a0d5ed2664626ac380ec8fd657fd123476dec693854474562db59`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-39: none is named in §52.6, so it stays internal
- Ruling: Pending

#### SRC:ST-40

- Publisher: Illinois EPA
- Dataset: Document Explorer and Annual Emission Reports (ICEMAN)
- RR5 licence wording: US state public record; free; no explicit licence stated
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: terms_page, https://epa.illinois.gov/policies-and-disclaimers.html, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `a1bcb8d76c14b43d89282bed9f5be76f8995c7d2b04351eb1b0bb724a458ef7f`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-40: none is named in §52.6, so it stays internal
- Ruling: Pending

#### SRC:ST-41

- Publisher: Pennsylvania DEP
- Dataset: Air Emission Reports (AES) and Air Emissions Program Facilities; eFACTS
- RR5 licence wording: US state public record; free; no explicit licence stated
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: terms_page, https://www.pa.gov/privacy-policy, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `34a24da354434a63779d4b62178739a33f815d50a78f18c36d67a53464040e5e`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-41: none is named in §52.6, so it stays internal
- Ruling: Pending

#### SRC:ST-42

- Publisher: New Jersey DEP
- Dataset: NJDEP DataMiner (multi-media reports incl. air emission statements, permits, enforcement)
- RR5 licence wording: US state public record; free; no explicit licence stated
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: capture_failure_record, https://www.nj.gov/nj/legal.html, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `095e4316f593435cb6dfa64c2f7d643924927581ec53de2f3518b6ad59bf8850`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-42: none is named in §52.6, so it stays internal
- Ruling: Pending

#### SRC:ST-43

- Publisher: Minnesota PCA
- Dataset: Permitted facility air emissions data (annual point-source inventory)
- RR5 licence wording: US state public record; free; no explicit licence stated
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: capture_failure_record, https://www.pca.state.mn.us/about-mpca/disclaimer, HTTP 200, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `81d02ec385583ca412af183c8976866057e4abe7bc47826602dc514ebe19fbf1`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-43: none is named in §52.6, so it stays internal
- Ruling: Pending

#### SRC:ST-44

- Publisher: Other refinery-state agencies (OK DEQ, KS KDHE, MT DEQ, UT DAQ, WY DEQ, NM NMED, HI DOH, AK DEC, WI DNR, OH EPA, KY, MS, AL, AR, TN, ND)
- Dataset: Combined: state permit/document repositories and annual emissions inventories
- RR5 licence wording: US state public record; free; no explicit licence stated
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: capture_failure_record, none: the catalogue gives no single URL for this combined row, HTTP 0, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `dd21dab9f656559356ecea17b8e3feca692e7bd60bbd9bbb60c21ebfca00bb54`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-44: none is named in §52.6, so it stays internal
- Ruling: Pending

#### SRC:ST-45

- Publisher: State revenue/tax departments and weights & measures programs
- Dataset: Combined: state motor fuel tax gallon reports and fuel quality surveys
- RR5 licence wording: US state public record; free; no explicit licence stated
- Rights (D10-v2): `C/FR {at,tu}`; current: `C/FR {at,tu}`; `PP`: no
- Terms snapshot: capture_failure_record, none: the catalogue gives no single URL for this combined row, HTTP 0, captured 2026-11-30T17:30:33Z
- Terms snapshot BLAKE3: `09173cbb1869361ba5d9f4bdb5596b190f911e02fe186c2e1569573ddd03ab1c`
- Public products (§52.6): none
- Fail-closed default: internal; QuarantineCapture {Fetch, Retain} only
- Decide-by: before the any public activation of SRC:ST-45: none is named in §52.6, so it stays internal
- Ruling: Pending
