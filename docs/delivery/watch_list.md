# Watch list: the "already answered" check (BD-019, P-24)

FORL's novelty claim is narrow: sealed, typed-evidence, cross-clock scoring of agents (C114 PART). A bounded public search
on 2026-11-27 found no system that does all of it (C119 VER). That is absence after a bounded search, not proof, and
incumbents ship LLM advisors fast (C126 HYP). This file lists the closest systems, what each claims (as an `Assertion`, K.4
L1: an announcement is not a deployment), the date checked, and the re-check rule every milestone-exit bead follows.
Coverage columns P1, P2 and P3 are those of Appendix K.1 and K.2 (`Y`, `P`, `N` or `[U]`). Vendor statements are `[U]`
until independently verified. The pages are stored outside git; this file keeps URL, UTC and BLAKE3 only.

## Fire condition (App. K.5)

The list **fires** when one public or licensable system, with public or licensable documentation, shows all three of:
(1) a sealed scoring contract spanning operations, commercial **and** capital decisions; (2) a multi-unit, assay-driven
refinery model; and (3) uncertainty on its outputs. `sealed_scoring_contract` is true only when one sealed scoring
contract of that system is evidenced (claim plus source) in each of the three `contract_domains`; a contract covering
fewer domains leaves it false (X2 #21). An announcement alone is recorded as an `Assertion` and does not fire. The verdict
is `fires` only when all three flags are true.

**Response if it fires (fail-closed).** OPEN-OWN-07 holds (coexist and parity-test); an ADR, numbered by the lead, records
whether FORL adopts, parity-tests or differentiates; section 1's novelty claim narrows to what remains unoccupied. Until
that ADR, no FORL text claims novelty for any property the system shows. A firing list triggers an ADR, never a kill, and
this file decides no gate.

## Re-check procedure

Every milestone-exit bead re-checks this list and records its own readout: BD-280 (WK0 exit), BD-104 (M0), BD-213, BD-235,
BD-242, BD-259, BD-268, BD-274 and BD-288 (M6). Each re-check:

1. Re-runs each entry's `queries` (and the C126 incumbent-advisor question for AspenTech, Honeywell, AVEVA and
   Yokogawa/KBC) with a new `cutoff_utc`; adds new queries beside the old ones so the next check is a diff.
2. Re-fetches each page, stores the bytes outside git, and records the page's URL, UTC, HTTP status and BLAKE3 in the entry. A
   changed digest is noted in the entry; a page that disappears keeps its last digest and is marked `stale`, never deleted.
3. Updates claims as `Assertion`s with their source, and the coverage cells only on documented evidence.
4. Sets the three fire-condition flags and `contract_domains` evidence, and the verdict by the rule above.
5. Appends a readout row {phase, checked_utc, entries_digest, verdict, adr_ref?}. The measured verdict does not block the
   exit (section 70.17: "a recorded readout"); only a firing list opens an ADR.
6. Runs `python3 scripts/delivery/watch_list.py check` and `verify-pages`; both must pass.

## The five watch items

### Honeywell Forge Plant Cognition

A launch announcement; an announcement is not a deployment (L1). No sealed scoring contract, assay-driven multi-unit model documentation or typed uncertainty is in the captured text (keyword scan: 'sealed', 'scoring', 'uncertaint', 'assay' have zero hits).

```toml
item = "Honeywell Forge Plant Cognition"
checked_utc = "2026-11-30T17:35:20Z"
verdict = "does not fire"

[search]
scope = "Public web search (one run) and the two captured announcement pages; no vendor documentation page for a scoring contract was found."
queries = ["Honeywell Forge Plant Cognition agents Omniverse digital twin Dangote"]
cutoff_utc = "2026-11-30T17:36:43Z"

[coverage]
P1 = "P"
P2 = "P"
P3 = "N"
note = "K.2: P1 P, P2 P(-) (agents plus twin, no scoring contract), P3 N. Recorded as P for P2 with the minus noted here."

[fire_condition]
sealed_scoring_contract = false
multi_unit_assay_model = false
output_uncertainty = false

[fire_condition.contract_domains]
operations = ""
commercial = ""
capital = ""

[[claims]]
text = "Honeywell launched Forge Plant Cognition, launching first at Dangote's Lekki refinery in Nigeria (October 2026 per the page URL; the plan records 2026-10-27)."
source_url = "https://hydrocarbonprocessing.com/news/2026/10/honeywell-technologies-launches-forge-plant-cognition-with-dangote-built-with-nvidia-ai-and-dell-technologies-capabilities/"
source_kind = "announcement"
status = "Assertion"
deployment = false

[[claims]]
text = "The announcement says NVIDIA Omniverse libraries help create a digital twin of the plant 'for simulation-based training and planning' and that NVIDIA Nemotron-based agents interpret operational data; no scoring contract, outcome audit or output uncertainty is described in the captured text."
source_url = "https://www.engineering.com/honeywell-launches-ai-platform-for-refinery-operations/"
source_kind = "announcement"
status = "Assertion"
deployment = false

[[pages]]
url = "https://hydrocarbonprocessing.com/news/2026/10/honeywell-technologies-launches-forge-plant-cognition-with-dangote-built-with-nvidia-ai-and-dell-technologies-capabilities/"
utc = "2026-11-30T17:35:19Z"
http_status = 200
blake3 = "2fbda37f400ec068b59b999a527460ba4e69673efb840005e982bc3ae77b8fbb"
stale = false

[[pages]]
url = "https://www.engineering.com/honeywell-launches-ai-platform-for-refinery-operations/"
utc = "2026-11-30T17:35:20Z"
http_status = 200
blake3 = "0af80ec333e3b7f8012b5f3062feaa6a9fd2e54c1a8f2d7b9eeae236717bbdf0"
stale = false
```

### AspenTech AVA over Unified PIMS

A vendor product page for an advisor; no 'agent simulation environment' or sealed evaluation appears (keyword scan: zero hits for 'sealed', 'scoring', 'simulation', 'uncertaint'). The LP model is multi-unit and assay-driven (K.2 P1 Y), which is why that flag is true; the scoring contract and output uncertainty flags are false.

```toml
item = "AspenTech AVA over Unified PIMS"
checked_utc = "2026-11-30T17:35:20Z"
verdict = "does not fire"

[search]
scope = "Public web search (one run) and the captured AspenTech product page."
queries = ["AspenTech AVA LLM advisor Unified PIMS refinery planning"]
cutoff_utc = "2026-11-30T17:36:43Z"

[coverage]
P1 = "Y"
P2 = "N"
P3 = "P"
note = "K.2: P1 Y as a licensed portfolio (Unified PIMS), P2 N (AVA is an LLM advisor), P3 P (Monte Carlo only in Fidelis)."

[fire_condition]
sealed_scoring_contract = false
multi_unit_assay_model = true
output_uncertainty = false

[fire_condition.contract_domains]
operations = ""
commercial = ""
capital = ""

[[claims]]
text = "AspenTech describes AVA with AUP as natural-language industrial AI for production planning, built on LP model economics and refinery constraints, which explains marginal values and constraint impacts across single-site and multisite planning models."
source_url = "https://www.aspentech.com/en/products/msc/industrial-ai-for-planning-aspen-virtual-advisor-ava-for-unified-pims-aup"
source_kind = "vendor_page"
status = "Assertion"
deployment = false

[[pages]]
url = "https://www.aspentech.com/en/products/msc/industrial-ai-for-planning-aspen-virtual-advisor-ava-for-unified-pims-aup"
utc = "2026-11-30T17:35:20Z"
http_status = 200
blake3 = "aa1518be0cbbc051b90986baf73614e6cd96941c1f0cc23d94e43dd448255863"
stale = false
```

### BCG agentic optimizer

No licensable product and no outcome audit found; the page is unreachable to the capture so this entry is marked stale and must be re-read at the next check.

```toml
item = "BCG agentic optimizer"
checked_utc = "2026-11-30T17:35:21Z"
verdict = "does not fire"

[search]
scope = "Public web search (one run). The BCG publication page returned HTTP 403 to the capture, so it is recorded stale and was not read; claims rest on the search result summary and are weaker than a captured page."
queries = ["BCG agentic AI optimizer refinery planning agents"]
cutoff_utc = "2026-11-30T17:36:43Z"

[coverage]
P1 = "P"
P2 = "N"
P3 = "N"
note = "K.2 groups BCG with Imubit, Yokogawa FKDPP and Aramco hybrids as N-P / N / N; recorded at the upper bound P for P1."

[fire_condition]
sealed_scoring_contract = false
multi_unit_assay_model = false
output_uncertainty = false

[fire_condition.contract_domains]
operations = ""
commercial = ""
capital = ""

[[claims]]
text = "BCG's 2026 publication 'The AI-first refiner' (as summarised by a search result; page not captured, HTTP 403) describes helping a Latin American refiner build real-time refinery optimization with AI agents and reports savings over $80 million (client claim, unverified)."
source_url = "https://www.bcg.com/publications/2026/the-ai-first-refiner-faster-decisions-better-margins"
source_kind = "consultancy_publication"
status = "Assertion"
deployment = false

[[pages]]
url = "https://www.bcg.com/publications/2026/the-ai-first-refiner-faster-decisions-better-margins"
utc = "2026-11-30T17:35:21Z"
http_status = 403
blake3 = ""
stale = true
```

### Physics-free agent benchmarks (EnterpriseArena, YC-Bench, CEO-Bench, Vending-Bench)

All four remain business simulators with no plant physics or refinery content in the captured abstracts. Their 'uncertainty' is partial observability in the task, not typed uncertainty on outputs.

```toml
item = "Physics-free agent benchmarks (EnterpriseArena, YC-Bench, CEO-Bench, Vending-Bench)"
checked_utc = "2026-11-30T17:35:21Z"
verdict = "does not fire"

[search]
scope = "Public web search (one run) and the four captured arXiv abstract pages."
queries = ["EnterpriseArena YC-Bench CEO-Bench Vending-Bench long-horizon agent benchmark"]
cutoff_utc = "2026-11-30T17:36:43Z"

[coverage]
P1 = "N"
P2 = "P"
P3 = "N"
note = "K.2: P1 N (no physics), P2 P (long-horizon, capital), P3 N."

[fire_condition]
sealed_scoring_contract = false
multi_unit_assay_model = false
output_uncertainty = false

[fire_condition.contract_domains]
operations = ""
commercial = ""
capital = ""

[[claims]]
text = "EnterpriseArena (arXiv 2603.23638) is a 132-month CFO simulator for long-horizon resource allocation in a FinTech lending firm."
source_url = "https://arxiv.org/abs/2603.23638"
source_kind = "paper"
status = "Assertion"
deployment = false

[[claims]]
text = "YC-Bench (arXiv 2604.01212) has an agent run a simulated startup over a one-year horizon with employees, task contracts and profitability."
source_url = "https://arxiv.org/abs/2604.01212"
source_kind = "paper"
status = "Assertion"
deployment = false

[[claims]]
text = "CEO-Bench (arXiv 2606.18543) simulates operating a startup for 500 days."
source_url = "https://arxiv.org/abs/2606.18543"
source_kind = "paper"
status = "Assertion"
deployment = false

[[claims]]
text = "Vending-Bench (arXiv 2502.15840) tests an LLM agent operating a vending machine over long horizons."
source_url = "https://arxiv.org/abs/2502.15840"
source_kind = "paper"
status = "Assertion"
deployment = false

[[pages]]
url = "https://arxiv.org/abs/2603.23638"
utc = "2026-11-30T17:35:21Z"
http_status = 200
blake3 = "a977bbd5c71f1b1b5d5bdef419f60a68b8852b39489722ff64d323688de79105"
stale = false

[[pages]]
url = "https://arxiv.org/abs/2604.01212"
utc = "2026-11-30T17:35:21Z"
http_status = 200
blake3 = "57927a2ee187e80240f75fc35cb9610ba76ffeb5ed78e25290ad040e4bee43a1"
stale = false

[[pages]]
url = "https://arxiv.org/abs/2606.18543"
utc = "2026-11-30T17:35:21Z"
http_status = 200
blake3 = "c955b6b2f16645c4a699509dd1ee85a3a1b73bea0221a40e5a3b67330afd65c3"
stale = false

[[pages]]
url = "https://arxiv.org/abs/2502.15840"
utc = "2026-11-30T17:35:21Z"
http_status = 200
blake3 = "cd52366ba989466956337bb341f20f2a81db5f4118a037f61e6102edb55192ef"
stale = false
```

### Academic merger of 2503.22057-style planning with OperAItor-style scoring

The two works are separate and neither spans operations, commercial and capital decisions; no merger is released.

```toml
item = "Academic merger of 2503.22057-style planning with OperAItor-style scoring"
checked_utc = "2026-11-30T17:35:21Z"
verdict = "does not fire"

[search]
scope = "Public web search (one run) and the two captured arXiv abstract pages; no released merged environment or repository was found."
queries = ["OperAItor benchmark agents process operations; arXiv 2503.22057 refinery planning benchmark"]
cutoff_utc = "2026-11-30T17:36:43Z"

[coverage]
P1 = "P"
P2 = "P"
P3 = "N"
note = "K.2: 2503.22057 is P1 P (open refinery-petrochemical planning benchmark); OperAItor is P2 P (supervisory fault-management scoring on one chemical process). They are separate works; no merger found."

[fire_condition]
sealed_scoring_contract = false
multi_unit_assay_model = false
output_uncertainty = false

[fire_condition.contract_domains]
operations = ""
commercial = ""
capital = ""

[[claims]]
text = "arXiv 2503.22057 introduces an open-source, demand-driven benchmark for industrial-scale refinery-petrochemical production planning with transparent model formulations."
source_url = "https://arxiv.org/abs/2503.22057"
source_kind = "paper"
status = "Assertion"
deployment = false

[[claims]]
text = "arXiv 2611.05179 (OperAItor) is an open-source framework for developing and evaluating LLM agents for supervisory fault management on one dynamic reactor-distillation process."
source_url = "https://arxiv.org/abs/2611.05179"
source_kind = "paper"
status = "Assertion"
deployment = false

[[pages]]
url = "https://arxiv.org/abs/2503.22057"
utc = "2026-11-30T17:35:21Z"
http_status = 200
blake3 = "8313d74260ef0c667cad278ce98f2eb456025a9a9b4b5b25cdf94cdbeccfb801"
stale = false

[[pages]]
url = "https://arxiv.org/abs/2611.05179"
utc = "2026-11-30T17:35:21Z"
http_status = 200
blake3 = "d8830c9cac43bb2dad5f42685db5c3bc65bd4423c664feda48816edb94002809"
stale = false
```

## WK0 readout

First re-check, phase WK0. Search scope: one bounded public web search per item plus the captured pages above, cutoff
2026-11-30T17:36:43Z. Verdict: **does not fire** for all five items. This is absence after a bounded search, not proof; the BCG page could not
be read (HTTP 403) and is marked stale; the verdict does not block the WK0 exit and decides no gate or kill. The next
check is BD-104 at M0. Nothing here asserts that FORL's novelty holds beyond the check date.

```toml
[readout]
phase = "WK0"
checked_utc = "2026-11-30T17:36:43Z"
entries_digest = "2592f9e3a4bdc156fa4ac0546bb197d5099ecdffe8929c0cdae54e36e178065e"
verdict = "does not fire"
```
