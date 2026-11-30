# X2 errata applied (single integrator)

Backups: `planning/plan_parts/.bak_pre_dref/<basename>.pre_X2` for every touched file. `14_partXI.md` regenerated, not hand-edited. Result: gen, check_beads (0 cycles, 0 later-phase), check_gates (promoted_failures False), assemble, export, check_br (0 errors), `br dep cycles` empty. Edge count unchanged at 1265.

| Id | Decision | Files | Old → new (brief) |
| --- | --- | --- | --- |
| X2-E1 | apply | gen_partXI/beads_a.txt (BD-011) | "Region values other than statewide" → both north and south Region categories recorded per week; one category or an unrecognized code is `Partial{missing}` |
| X2-E2 | apply | 02_partII.md §10.2; 10_partVII_appI.md §52.4 | added commitment-boundary paragraph (receipts sign a body without `receipts`, `lead`, `timestamp_policy`; append-only admission envelope); §52.4 now says the policy is stored in that envelope |
| X2-E3 | apply | 12_partIX.md §57.4, §60.9 (109 row, EDR keys, WK0 phase list, test bullet); beads_a.txt BD-030 | `FixedNs` strictly > 0 ns; new 109 subcase `non_positive_period` (forl-types, WK0, exit 3); "four" → "five" 109 subcases |
| X2-E4 | adapt | 10_partVII_appI.md §50.10 WK0 row; beads_a.txt BD-065 | named BD-065.1 (per X2-L1) as the WK0 capture producer with receipt (source, release evidence, terms digest, BLAKE3 locators); BD-345 reads it as a run-time input (no edge: BD-345 already blocks BD-065.1) |
| X2-E5 | adapt | 10_partVII_appI.md §50.9; beads_a.txt BD-067 | added "CA-20 tuples are ingested by BD-067 as a frozen 2017 archive; BD-073.1 consumes the dated, rights-labelled receipt and blocks on BD-067" (per X2-L2 choosing BD-067) |
| X2-E6 | apply | 11_partVIII.md E-5 | 509 now relayed from `forl-src::RightsOps` until OPEN-OWN-04; MatDB raises no local 509 |
| X2-E7 | apply | 12_partIX.md §62.7 | `stack_lock_preflight` lives in S0 `forl-wire`, re-exported by `forl-runtime`, called by the worker via Wire only |
| X2-E8 | adapt | 03_partIII_a.md §15.6; 04_partIII_b.md §15 mention | `Compatible/Marginal { margin: Ratio }` → `margin: CompatMargin` with `Ratio(Ratio) \| NoPositiveInsolubilityThreshold`, plus a paragraph for max I_N = 0 (explicit variant chosen to keep both cases typed) |
| X2-E9 | apply | 04_partIII_b.md §16 `UnitCard` and SMR card | `CrossHost` → `OneHost` until a measured cross-ISA comparison supports `CrossIsa` (§61.5 `HostScope`) |
| X2-E10 | apply | 12_partIX.md §58.4; beads_b.txt BD-140 | `DesignId` newtype homed in S0 `forl-types` (BD-029); BD-140 imports it and owns the hash |
| X2-E11 | apply | 12_partIX.md §60.9 801–804 row | Market classifies MX0 as replay and never raises 802; exit-7 payload checked in `forl-arena` / vv-m1 composition |
| X2-E12 | already | 13_partX.md §66.4 (X1 wording + latency receipt present); 03_partIII_a.md §13.9, tmpl.md §70.4 (derivation, X1 rate wording present); 06_partIII_d.md §24.9 | X1 row in LEAD_INTEGRATION_LOG applied "34,560/73 ≈ 473.42 (≥ 474 integral)" plus latency receipt; old text no longer exists. Only §24.9 lacked the receipt: added "with a same-scope hourly latency receipt (§66.4)". Not contradicted |
| X2-E13 | apply | 08_partV.md §34.7, §33.7 | `PeriodClose.marks: ClosingMarks, balances_ok` → `marks: MarkReceiptRef` (K-level reference; payload is E-layer `ClosingMarks`); `balances_ok` removed per the erratum's replacement; note on the K→E→K cycle |
| X2-E14 | apply | 06_partIII_d.md §27.7 | 2⁵ = 32 branches → 2^k coalitions (32 for five-way; toy k = 2); "32 branch KPIs" → "2^k" |
| X2-E15 | apply | 01_part0_partI.md BET-13 | straddle interval defined: two one-sided 95% Clopper–Pearson bounds, 0 at x = 0, 1 at x = n, convention in the StudyDecl |
| X2-E16 | apply | 08_partV.md §38.6 | exhausted budget defined as the lineage's frozen maximum confirmation submissions (α schedule unchanged) |
| X2-E17 | apply | 08_partV.md §38.2 `StudyDecl`; 12_partIX.md §60.3 forl-arena row | `Option<SamplingLawReceipt>` → `Option<SamplingLawReceiptRef>`; `ControlVariate` holds `ControlMeanRef`; arena resolves both |
| X2-E18 | apply | 12_partIX.md §60.9 EDR keys, M1 phase list | new subcase `render_anchor_mismatch` on registered 502 (forl-render, Integrity, exit 6, fix NarrowDomain or SupplyInput anchor); no new code |
| X2-E19 | adapt | 12_partIX.md §60.9 EDR keys | new subcase `admin_verb_not_in_projection` on registered 703 (exit 7); raised-by named as forl-surface (dispatch core, §41.6) and fix as `Fix::None` to use the CLI projection |
| X2-E20 | apply | 01_part0_partI.md BET-16 | readout now: no verified catch beyond fixed foils, or any false INC0; passes on at least one verified catch with zero false INC0 |
| X2-E21 | adapt | gen_partXI/beads_c.txt BD-330 | plan §72.7 sentence now follows §66.1 (installed-missing → Pending with class named; NotApplicable only when excluded). The br descriptions of BD-330/BD-330.1 already carry the §66.1 reading and were left unchanged |
| X2-E22 | apply | 09_partVI.md §45.9 G-WAR-06 row; beads_c.txt BD-257 | "sub-weekly classes" → "sub-weekly SEV1 classes" (matches §45.5) |
| X2-L1 | ruling applied | br BD-065.1 (forl-i-epa-1-r11w); plan E4 | BD-065.1 captures the FRS snapshot itself as its first step with a receipt; Pending rule kept for `SOURCE_GONE`; replaced the "no producer bead / lead item" text. No edge added |
| X2-L2 | ruling applied | br BD-073.1 (forl-pubtab-1-frvg), BD-067 (forl-i-ca-6je); plan E5; tmpl.md §72.2 br-only edge list | BD-067 (Canadian public-source ingest) takes CA-20; BD-073.1 blocks on it. Edge forl-pubtab-1-frvg → forl-i-ca-6je added (no cycle; both phase M0; `br dep cycles` empty); listed as a br-only edge in §72.2 |
| X2-L3 | ruling applied | br BD-159.3 (forl-gym-3-ok0f), BD-326 (forl-vvm1-j36o) | BD-159.3 closes on its own cases and a minimal in-crate composition; full vv-m1 drill and vault check read Pending until BD-326 and BD-183 exist. BD-326 gets an acceptance line and ruling: cannot pass until it records the drill as Pass. No edges |

Bead description edits kept every old non-empty line except those a ruling replaces (BD-065.1: four lines extended or replaced; BD-073.1: the "no plan bead lists a CA-20 ingest" line; BD-067: one scope line extended).
