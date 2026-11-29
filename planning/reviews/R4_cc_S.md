# R4 · cc_S · Self-containment check of 24 seeded beads

Reviewer: cc_S (Claude subagent), round 4. Scope: the 24 beads drawn by `random.Random(20261128)` with the
phase quotas of `reviews/REVIEW_BRIEF.md` §Round 4. Method: for each bead, (a) a cold read of its §72.7 row, its WP
header and the §72 conventions only, then (b) a plan read of the sections it cites or depends on, by grep of the
assembled plan (20,278 lines). Every `-` line below is copied verbatim from `planning/plan_parts/14_partXI.md` (the
build script asserted each one), and each proposal names the generator source it changes in `gen_partXI/`.

Tooling run (read-only): `python3 check_beads.py` printed `beads 347 edges 1024 … dups [] unknown_deps [] cycles 0
weak_acceptance []` and `deps_on_later_phase 0`. The graph is structurally clean. Ancestor sets were computed with
a scratch script over the §72.7 rows (`<session-scratchpad>/anc.py`).

**Result in one paragraph.** 4 of 24 beads are READY (BD-122, BD-228, BD-246, BD-347). 15 are NEEDS-TEXT: the plan
holds the missing fact but the row does not say it, or the row misses a producer edge. 5 are NEEDS-PLAN, where the
plan itself lacks the fact (BD-008, BD-096, BD-278, BD-311, BD-332). The graph is sound. The bead *text* is not yet
at steady state, and the gaps cluster: gate keys a row carries but never shows, rows with no home section, tests
with no name, and producer edges for inputs that the generator's prerequisite lint cannot see. Four §72
conventions (R4-cc_S-01, -09, -10, -23) close most of the pattern. The rest are row edits.

Proposal counts: **high 7, medium 16, low 2** (25). None is critical: no defect found would let a phase exit pass
falsely, because L-PRED (§71.2 rule 4) binds gate records to the §66 predicates even where a row is weaker.

---

## Proposals (by severity)


### R4-cc_S-01 · high · consistency/clarity · render each bead's gate keys in its row (convention)

**Target.** `14_partXI.md` §72.2 rule 2 («One acceptance test, runnable») and every §72.7 row with a `gate=` field.
Generator: `gen_partXI/tmpl.md:310–311` (rule text) and `gen_partXI/gen.py:238` (row renderer).

**Finding.** A bead's canonical gate and arm keys come from its DSL `gate=` field. `gen.py` prints them only in the
§70.17 gate-to-producer index and never in the bead's own row. Of the 297 `gate=` keys in `beads_{a,b,c}.txt`, 129
do not appear by id in their own row's title or acceptance. That is an upper bound, since an alias such as
"RGV-01/02" counts as absent. In the sample, BD-332 carries `G-EMS-03`, `G-VV-RGV-01:M2-PUBLIC` and
`G-VV-RGV-02:M2-PUBLIC`, but its row says only "M2′ exhaust and public plausibility records". BD-328 carries
`G-VV-RG2-05:M2`, and BD-278 carries `G-SUB-REPLAY:M6`. Under §71.2 rule 4, L-PRED binds a gate bead's acceptance
to the registry predicate of those keys. A cold reader does not see which predicate governs, nor that the predicate
outranks the cell. That rule sits in §71, outside the §72 conventions a bead's reader is given. Several sampled cells
are narrower than their §66 row: BD-273 has no mutant arm, BD-078 has no schema-drift liveness, BD-250 puts latency
inside the gate, and BD-311 is missing seeds and a definition. Printing the keys, and stating in §72 that the
predicate governs, fixes them all at once.

**Change.** In `gen.py:238`, render the acceptance cell as `esc(sub(b['acc'])) + (f" Gates: {', '.join(b['gates'])}."
if b['gates'] else "")`, and amend rule 2 in `tmpl.md:310–311`. Example row (R4-cc_S-19 rewrites the same row; apply
both):

```diff
--- planning/plan_parts/14_partXI.md · §72.2 rule 2
+++ proposed
-2. **One acceptance test, runnable.** The acceptance cell names the test and its threshold. Gate beads name the
-   planted defect that must fail and the honest control that must pass.
+2. **One acceptance test, runnable.** The acceptance cell names the test and its threshold. Gate beads name the
+   planted defect that must fail and the honest control that must pass. A bead that carries canonical gate or arm
+   keys ends its acceptance cell with `Gates: <keys>`, rendered by the generator from the bead's `gate=` field. The
+   §66 (or §64.5) predicate of each listed key governs: the cell may add fixtures and controls but never narrows it
+   (L-PRED, §71.2 rule 4).
```

```diff
--- planning/plan_parts/14_partXI.md · §72.7 WP-M2-04, BD-332 (example)
+++ proposed
-| BD-332 | 2 | M2′ exhaust and public plausibility records | BD-239, BD-238, BD-220, BD-304 | Execute §19.10's comparable-facility and source-class calibrated envelope with provenance and held-out confirmation. Run RGV-01/02 on the versioned fleet and HCW2 split; a biased emissions or lookahead fixture fails. Keep lane labels and withhold the failing claim. | gate study |
+| BD-332 | 2 | M2′ exhaust and public plausibility records | BD-239, BD-238, BD-220, BD-304 | Execute §19.10's comparable-facility and source-class calibrated envelope with provenance and held-out confirmation. Run RGV-01/02 on the versioned fleet and HCW2 split; a biased emissions or lookahead fixture fails. Keep lane labels and withhold the failing claim. Gates: G-EMS-03, G-VV-RGV-01:M2-PUBLIC, G-VV-RGV-02:M2-PUBLIC. | gate study |
```

### R4-cc_S-02 · high · correctness · `franken-stack.lock` has no producer bead, and nothing tests 901

**Bead.** BD-039 (generator `gen_partXI/beads_a.txt:178–180`, key `resolve`).

**Cold read.** BD-039 tells the agent to "bind" the toolchain and FS revision in a receipt, but names no file that
later builds are checked against. It also asks for "every path by which `fs-qty` is compiled". At M0, none of the
FORL crates that import FS leaves exist yet: `forl-qty` is BD-043, `forl-claim` BD-046 and `forl-matdb` BD-098,
all after BD-281. So the agent cannot tell which manifest to resolve.

**Plan read.** The plan holds both facts. §60.7 lists `franken-stack.lock` («exact revisions of every sibling and
island (FA pattern)»). §62.6 defines `stack_lock: Digest32, // Cargo.lock + franken-stack.lock + island locks`.
§53.1 says the admitted FS revision «is a stack-lock field, not a prose pin … drift refuses 901
(`stack_lock_mismatch`)». §62.7 step 1 refuses 901 on replay. Yet no §72.7 row names `franken-stack.lock`, and no
row tests 901; BD-041 only "files a stack-lock event". Every `forl.receipt.v1` carries a `stack_lock` digest over a
file that no bead writes.

**Change** (BD-039 writes the candidate lock; BD-281 commits the selected closure into it):

```diff
--- planning/plan_parts/14_partXI.md · §72.7 WP-M0-01, BD-039
+++ proposed
-| BD-039 | 0 | G-SUB-RESOLVE direct candidate and INT-AS-001: the toolchain, the FS revision and one asupersync id | BD-028, BD-025, BD-026 | Receipt binds `nightly-2026-08-31`, the FS revision and every path by which `fs-qty` is compiled (FE-30). Liveness: a second asupersync source fails INT-AS-001; a lockfile diff adding an `fs-qty` path re-opens the gate; the direct candidate gets a reproducible two-ISA Pass or Fail. BD-281 records the G-SUB-RESOLVE verdict and the selected closure once BD-040 is dispositioned. | receipt gate |
+| BD-039 | 0 | G-SUB-RESOLVE direct candidate and INT-AS-001: the toolchain, the FS revision and one asupersync id | BD-028, BD-025, BD-026 | Receipt binds `nightly-2026-08-31`, the FS revision and every path by which `fs-qty` is compiled (FE-30), read with `cargo tree -i fs-qty` over a resolution-probe manifest that declares the §59.3 FS pins (FD-03..FD-06, FD-18..FD-20, FD-22) at the candidate revision, because their FORL importers do not exist yet at M0. Writes `franken-stack.lock` (§60.7) with the 40-hex FS revision, the asupersync tag and checksum (FD-01) and every other sibling and island revision then pinned; BD-281 commits the selected closure into it. Liveness: a second asupersync source fails INT-AS-001; a lockfile diff adding an `fs-qty` path re-opens the gate; a receipt or `WorkRequest` whose `stack_lock` digest differs from the committed lock refuses 901 (`stack_lock_mismatch`, exit 8) before allocation (§62.6–§62.7); the direct candidate gets a reproducible two-ISA Pass or Fail. BD-281 records the G-SUB-RESOLVE verdict and the selected closure once BD-040 is dispositioned. | receipt gate |
```

### R4-cc_S-03 · high · correctness · the FS leaf closure omits the runtime pin `fs-eproc` (FD-22); name the revision rule, the ISAs and the command

**Bead.** BD-028 (generator `gen_partXI/beads_a.txt:122–124`, key `fsleaf`).

**Cold read.** The bead names seven crates "and the `fs-vvreg` dev pins". It does not say which crates "dev pins"
covers, where FrankenSim is checked out, how to build FS crates on FORL's toolchain while FS pins
`nightly-2026-07-06`, or what "both ISAs" means. A receipt listing only build success, with no tests run, would pass.

**Plan read.** FD-22 makes `fs-eproc` a «pinned runtime» dependency of `forl-calib`. §10.5 says «it becomes a runtime
pin of `forl-calib`». Round 2 moved it from dev to runtime (R2_IX_XI_DISPOSITION N-5), but neither §59.2's
admission list nor BD-028 was updated. `forl-calib` (M1) would then import an FS crate that was never admitted on
`nightly-2026-08-31`, against §59.2's admission rule («`nightly-2026-08-31` is admitted only when the **build and test** closure of every FS leaf FORL imports passes»). FD-17 names five dev
crates (`fs-casebook`, `fs-detaudit`, `fs-mms`, `fs-vvreg`, `fs-voi`). §59.2 gives the ISAs as «native arm64 and
x86-64». §53.1 notes that FD-06's `f2cc89fb85` «predates two PR solver fixes (`17e9a9d6f8`, `b21249bd88`)» in
`fs-thermochem`, which is in this closure. The plan names no checkout path for FrankenSim **[U]**. Companion edit:
§59.2's admission bullet in `12_partIX.md` needs the same list, which is outside this review's write scope.

```diff
--- planning/plan_parts/14_partXI.md · §72.7 WP-WK0-02, BD-028
+++ proposed
-| BD-028 | 0 | FS leaf-closure receipt: FrankenSim leaf build and test closure on `nightly-2026-08-31` | BD-021 | Builds and tests `fs-blake3`, `fs-math`, `fs-qty`, `fs-evidence`, `fs-ivl`, `fs-matdb`, `fs-thermochem` and the `fs-vvreg` dev pins at the candidate FS revision on both ISAs [U until run] (FE-08). The receipt binds the FS revision (f2cc89fb85 or an explicitly chosen later one) and lists the direct deps `fs-blake3`, `fs-math`, `fs-ivl`. Closes on a reproducible Pass or Fail receipt; Fail triggers BD-040, never a patch to FS (ADR-022). The receipt records separately whether the pinned hash leaf (`fs-blake3`) builds and passes its vectors in the core, because §59.2 names no hash fallback. | receipt e2e |
+| BD-028 | 0 | FS leaf-closure receipt: FrankenSim leaf build and test closure on `nightly-2026-08-31` | BD-021 | Builds and tests `fs-blake3`, `fs-math`, `fs-qty`, `fs-evidence`, `fs-ivl`, `fs-matdb`, `fs-thermochem`, the runtime pin `fs-eproc` (FD-22) and the FD-17 dev pins (`fs-casebook`, `fs-detaudit`, `fs-mms`, `fs-vvreg`, `fs-voi`) at the candidate FS revision on native arm64 and x86-64 [U until run] (FE-08), as `cargo +nightly-2026-08-31 test -p <crate>` per crate in a separate read-only FrankenSim checkout at that revision. The receipt binds the FS revision as 40 hex (f2cc89fb85 or an explicitly chosen later one; because f2cc89fb85 predates the `fs-thermochem` fixes 17e9a9d6f8 and b21249bd88 (§53.1), the FS HEAD at run time is also run when it differs), lists the direct deps `fs-blake3`, `fs-math`, `fs-ivl`, and records each crate's test count and exit code. Closes on a reproducible Pass or Fail receipt; Fail triggers BD-040, never a patch to FS (ADR-022). The receipt records separately whether the pinned hash leaf (`fs-blake3`) builds and passes its vectors in the core, because §59.2 names no hash fallback. | receipt e2e |
```

### R4-cc_S-04 · high · correctness · G-M0-FIDELITY's parity chain lacks two M0-core parsers, and "explained" differences could pass 100% parity

**Bead.** BD-075 (generator `gen_partXI/beads_a.txt:370–372`, key `reader`); it also affects BD-078.

**Cold read.** "Reader parity" on "the frozen vintage" does not say what is read (which families), what *P* is, or
where *R* lives. "every difference explained or fixed" lets an explained difference stand inside "100% parity", so
a stub that explains away every difference passes.

**Plan read.** §49.8 steps 1–2: «Freeze the M0-core parsers at commit *P*, and freeze an independent reader *R*
written without access to *P*'s code (a different agent family is preferred, [U] on availability)» and «*P* and *R*
agree on 100% of cells in the frozen fixtures». The M0-core table includes «EIA-820, EIA-814» and «Open assays». By
graph computation, BD-064 (EIA-814 ingest) and BD-068 (Tier-A assay ingest) are **not ancestors** of BD-075, BD-076
or BD-078, although «G-M0-FIDELITY does not pass while any M0-core family lacks a 3b score» and stratum 3a names «the
next EIA-814 monthly file». The ready-set selector can therefore offer the fidelity beads before two of the parsers
they score exist. BD-076 (`blind`, `beads_a.txt:374`), outside the sample, needs the same two edges.

```diff
--- planning/plan_parts/14_partXI.md · §72.7 WP-M0-06, BD-075
+++ proposed
-| BD-075 | 1 | Reader parity against an independent reference reader | BD-073 | 100% parity on the frozen vintage against a reader written outside the workspace by a different agent; every difference explained or fixed. | gate |
+| BD-075 | 1 | Reader parity against an independent reference reader | BD-073, BD-064, BD-068 | 100% parity on the frozen vintage against a reader written outside the workspace by a different agent; every difference is fixed in *P* or *R* and the run repeated, never explained away. Per §49.8 steps 1–2: freeze the M0-core parsers *P* (every §49.8 M0-core family: EIA-820 and EIA-814, FRS, GHGRP Y/P/MM, NEI 2023, ICR 2011, EDGAR, CER/ECCC/NPRI and the open assays) at a recorded commit, which BD-076's stratum 3a cites as the parser freeze. *R* is written without access to *P*'s code (a different agent family preferred, [U] on availability), is not a workspace member and records its source digest. Parity is cell by cell on every family's frozen fixtures. Liveness: a planted one-cell difference in one family's output fails parity; an honest run passes. | gate |
```

Generator: `@ reader | 1 | pubtab | gate | id=75` → `@ reader | 1 | pubtab i_eia814 i_assay | gate | id=75`; `i_eia814` (`beads_a.txt:316`) and `i_assay` (`:336`) are earlier and in M0, so the order and phase rules hold.


### R4-cc_S-05 · high · correctness · G-M5-AUTH row omits the mutant arm, so null dispatch passes trivially

**Bead.** BD-273 (generator `gen_partXI/beads_c.txt:402–404`, key `auth5`).

**Cold read.** "0 unauthorized effects and 0 wall breaches" on a **null** dispatch matrix is satisfied by a harness
that emits nothing. "Planted violations recorded" does not require that they be *caught*.

**Plan read.** §66.6 G-M5-AUTH: «0 unauthorized effects or wall breaches across 1,000 `LabRuntime` DPOR seeds
(seeds 0..999, §58.7 …), **and** liveness: for each `check()` step (§44.3), a mutant with that step removed yields ≥ 1
detected unauthorized effect or breach in the same seed set; a surviving mutant fails the gate». §44.3 orders the
steps from universe (309) to irreversibility (406).

```diff
--- planning/plan_parts/14_partXI.md · §72.7 WP-M5-02, BD-273
+++ proposed
-| BD-273 | 3 | G-M5-AUTH on null dispatch and on each routed configuration | BD-223, BD-270 | Runs the default null-dispatch matrix: 0 unauthorized effects and 0 wall breaches across 1,000 LabRuntime DPOR seeds, with positive controls and planted violations recorded. Any optional BD-271 build gets its own matrix before that build's routes are enabled. | gate authority |
+| BD-273 | 3 | G-M5-AUTH on null dispatch and on each routed configuration | BD-223, BD-270 | Runs the default null-dispatch matrix: 0 unauthorized effects and 0 wall breaches across 1,000 LabRuntime DPOR seeds (seeds 0..999, §58.7), with positive controls and planted violations recorded. Liveness (§66.6): effects are prepared through `check()` and dispatched to the null adapter; for each `check()` step of §44.3 (309 → 406) a mutant with that step removed must yield ≥ 1 detected unauthorized effect or breach in the same seed set, and a surviving mutant fails the gate. Any optional BD-271 build gets its own matrix, mutants included, before that build's routes are enabled. | gate authority |
```

### R4-cc_S-06 · high · correctness/clarity · BD-147 does not say what is fitted, from what, or how to tell it worked

**Bead.** BD-147 (generator `gen_partXI/beads_b.txt:214–216`, key `pmodel`); on the 51-bead longest chain (§72.5).

**Cold read.** "Planner model fitted only from observations" plus a compile-fail test on truth access. A model that
fits nothing passes both: it touches no truth and can "record" an empty BET-05 input. The model form, the fit
method, the oracle, and the input the planner side is allowed to read are all missing.

**Plan read.** §24.5 holds all of it. `PlannerModel { vectors: BTreeMap<UnitId, MultiBaseDeltaBase>, fitted_at:
FitPoint, receipt: FitReceipt }`. The fit pipeline is step 2, «The DOE table is published as a `PlannerDocument` on
an Actor channel», then step 3, «fits a multi-base delta-base model by least squares … with ORC-10 as its oracle (base
8.1 → 10.9)», then step 4 for stale refits from Actor observations, then step 5, the θ_nom / θ* commitment check
(INV-SP-12). The `PlannerDocument` is also an input, so the row's "reads `KnowledgeState` only" is too narrow. §24.6
gives the T-SP-GAP measurement, the `gap_free` label below 1 wt% (OPEN-SR-01) and BD-157 as its consumer. No bead
names the producer of the production `PlannerDocument`. The row below lets BD-147 test on a fixture and leaves the
production DOE to the world builder (BD-149 depends on BD-147; BD-149's row needs a companion clause [U]).

```diff
--- planning/plan_parts/14_partXI.md · §72.7 WP-M1-07, BD-147
+++ proposed
-| BD-147 | 0 | `forl-plannermodel`: planner model fitted only from observations | BD-127, BD-144, BD-128 | The fit reads `KnowledgeState` only (compile-fail test on truth access); BET-05 measurement input recorded. | e2e |
+| BD-147 | 0 | `forl-plannermodel`: planner model fitted only from observations | BD-127, BD-144, BD-128 | The fit reads only Actor channels, the published `PlannerDocument` and `KnowledgeState` (compile-fail test on truth access); BET-05 measurement input recorded. Per §24.5: multi-base delta-base vectors fitted by least squares from the `PlannerDocument` DOE table and, for `Stale { as_of }` refits, from Actor observations up to `as_of` only. The test input is a fixture `PlannerDocument` built offline from the L1 cards at θ_nom; BD-149's world builder runs the production DOE. Tests: ORC-10 reproduces (base 8.1 → 10.9); compile_fail shows no path to `forl-truth` or the unit cards (INV-OWN-03); `FitPoint` has no θ* variant, and a receipt whose `theta_point` equals the θ* commitment is refused (INV-SP-12). The BET-05 input is the per-unit T-SP-GAP table with units below 1 wt% labelled `gap_free` (OPEN-SR-01), consumed by BD-157. | e2e |
```

### R4-cc_S-07 · high · correctness · the coker card has no oracle in its row, and the card-oracle gate (BD-300) has no coker or sulfur-chain producer

**Bead.** BD-116 (generator `gen_partXI/beads_b.txt:63–65`, key `u_cok`), and out of sample BD-300 (`beads_b.txt:59–62`,
key `cardoracles`).

**Cold read (BD-116).** "Coke, gas and liquid yields close per element" is satisfied by a stub that splits the feed
in fixed proportions. The row names no yield model, no oracle and no drum-cycle state model.

**Plan read.** §17.5 says: L1 (M1 truth) is «Volk et al. (2002) yields versus CCR, temperature and pressure», «Model form
is randomized: planner G&H against truth Volk», the G&H worked case («CCR 20 wt% gives coke 32.0, gas 10.68, naphtha
18.15, gas oil 39.17 wt%»), «**Oracle:** G&H worked case above (G-PS-06)», `DrumPhase::{Fill, SteamOut, Quench,
Drain, Unhead, Cut, Head, Test, WarmUp}`, and OPEN-PS-08's default of Volk without the 2023 refit. §17.15 adds
«coker cycle-average used in an Ops season (clock mismatch) → FORL-REF-109» and INV-PS-05 (no coke as carbon slack).
§66.9 G-PS-01 covers «Atom closure on 10⁵ random steps per reacting card», and G-PS-06 «the G&H worked case exact».
**Graph:** BD-300 records G-PS-01 and G-PS-06, but BD-116 (coker), BD-117 (SMR and sulfur chain, both reacting) and
BD-119 (L0 vectors) are **not ancestors** of BD-300. Its G&H arm and part of its atom-closure arm have no producer.
BD-300 is listed before BD-116, so the fix moves its DSL block.

```diff
--- planning/plan_parts/14_partXI.md · §72.7 WP-M1-02, BD-116
+++ proposed
-| BD-116 | 1 | L1 card: delayed coker | BD-111 | Coke, gas and liquid yields close per element; drum-cycle timing exposed as a clock declaration, not a float. | e2e |
+| BD-116 | 1 | L1 card: delayed coker | BD-111 | Coke, gas and liquid yields close per element; drum-cycle timing exposed as a clock declaration, not a float. Per §17.5: L1 truth is Volk et al. (2002) yields vs CCR, temperature and pressure without the 2023 refit multipliers (OPEN-PS-08 default), with RCR from Conradson carbon; the planner form is G&H. Tests: the card's registered oracle, the G&H worked case, passes exactly (CCR 20 wt% → coke 32.0, gas 10.68, naphtha 18.15, gas oil 39.17 wt%; G-PS-06); element closure holds on 10⁵ random steps inside the validity box (G-PS-01); the cycle runs as the `DrumPhase` state machine (Fill … WarmUp) in event zoom, and a cycle average used in an Ops season refuses 109 (§17.15); no coke is created as carbon slack (INV-PS-05). | e2e |
```

```diff
--- planning/plan_parts/14_partXI.md · §72.7 WP-M1-02, BD-300 (out of sample; dependency fix)
+++ proposed
-| BD-300 | 0 | Card-level gate records: G-CRUDE-01, G-PS-01, G-PS-02, G-PS-04, G-PS-06 | BD-108, BD-112, BD-113, BD-114, BD-115, BD-093 | §66.9 predicates as written: ORC-05/06/07/11 through the §15.4 pipeline per Layer-A synthetic; atom closure on 10⁵ random steps per reacting card with H/C bands; CDU/VDU FI cards in the L2 gap/overlap band; FCC and reformer/hydrocracker heat closure, with reactor heats within 15% of H₂-based heats; ORC-10/-12/-23/-27 and the G&H case exact. Each has a planted defect (a wrong coke-burn factor, a dropped H atom, an open heat balance) and an honest control. Each card's ORC liveness must precede any rung-admission attempt. | gate |
+| BD-300 | 0 | Card-level gate records: G-CRUDE-01, G-PS-01, G-PS-02, G-PS-04, G-PS-06 | BD-108, BD-112, BD-113, BD-114, BD-115, BD-116, BD-117, BD-119, BD-093 | §66.9 predicates as written: ORC-05/06/07/11 through the §15.4 pipeline per Layer-A synthetic; atom closure on 10⁵ random steps per reacting card with H/C bands; CDU/VDU FI cards in the L2 gap/overlap band; FCC and reformer/hydrocracker heat closure, with reactor heats within 15% of H₂-based heats; ORC-10/-12/-23/-27 and the G&H case exact. Each has a planted defect (a wrong coke-burn factor, a dropped H atom, an open heat balance) and an honest control. Each card's ORC liveness must precede any rung-admission attempt. | gate |
```

Generator: move the `cardoracles` block (`beads_b.txt:59–62`) to just after `u_l0` (`:75–78`) and set its deps to `layerA u_cdu u_fcc u_ht u_ref u_cok u_h2s u_l0 oracreg`. Its later consumers (`rungadmit` :248, `g_sp04` :261, `rg2` :569, `vvm1` :593, `pdm1` :598) stay below it, and the BD id stays pinned (§72.1).


### R4-cc_S-08 · medium · NEEDS-PLAN · Spike B's LP instances are undefined, so the BET-06 falsifier can be gamed

**Bead.** BD-096 (generator `gen_partXI/beads_a.txt:477–479`, key `spclar`).

**Cold read.** "365 solves of a 500 × 1,500 LP … the same instances on every candidate" does not say where the
instances come from, how dense or how degenerate they are, which backend revisions to use, or whether an
inaccurate answer counts as a solve. A diagonal LP would pass the 100 ms falsifier on any backend.

**Plan read.** §26.5 says «The M0 spike solves a 500 × 1,500 planning LP 365 times», with no structure, density or
seed. It also records that `fmine-lp` «At eps 1e-4 the returned x is not primal-feasible (row violations up to
1.7e4); KILL-PUSH-PDLP passed at 1e-6», which makes a solve-validity rule essential. Pins: FD-07 «`fsci-opt` …
@f2545c6b0f»; FD-16 «`fmine-lp` by git rev, never by path», with no rev given. §26.11 gives «Objective tolerance:
0.05% or $0.01/bbl». The plan lacks the instance family; the row below names a fail-closed placeholder for BD-097's
ADR to ratify.

```diff
--- planning/plan_parts/14_partXI.md · §72.7 WP-M0-09, BD-096
+++ proposed
-| BD-096 | 0 | Spike B: 365 solves of a 500 × 1,500 LP on each candidate cold backend (`fsci-opt`, `fmine-lp`; Clarabel 0.11.1 in scratch only) (FE-17, FE-18) | BD-281, BD-025 | Use the selected core closure BD-281. Single thread; the same instances on every candidate, with QDLDL pinned explicitly for Clarabel. BET-06 falsifier on the best **admitted** backend: median or mean > 100 ms per solve (365 solves > 36.5 s) pulls the dual simplex forward (§66.3). `xtask check-deps` proves no production manifest links Clarabel. | perf receipt |
+| BD-096 | 0 | Spike B: 365 solves of a 500 × 1,500 LP on each candidate cold backend (`fsci-opt`, `fmine-lp`; Clarabel 0.11.1 in scratch only) (FE-17, FE-18) | BD-281, BD-025 | Use the selected core closure BD-281. Single thread; the same instances on every candidate, with QDLDL pinned explicitly for Clarabel. Instances: a seeded generator committed under `spikes/` emits 365 daily 500 × 1,500 planning-shaped LPs (material balances, unit capacities, blend-quality rows, day-to-day price and availability perturbations); the receipt records seed, generator digest, nonzeros, coefficient range and backend pins (`fsci-opt` @f2545c6b0f, FD-07; the `fmine-lp` git rev, FD-16) [U: structure and density until the BD-097 ADR]. Each solve is cold and timed from model hand-off to returned status. It counts only if a spike-local check finds x primal-feasible at 1e-6 relative and the objective within 0.05% of the cross-backend best; otherwise it is a miss. BET-06 falsifier on the best **admitted** backend: median or mean > 100 ms per solve (365 solves > 36.5 s) pulls the dual simplex forward (§66.3). `xtask check-deps` proves no production manifest links Clarabel. | perf receipt |
```

### R4-cc_S-09 · medium · clarity · every WP header names its home plan sections (convention)

**Target.** §72.2 rule 1 and the WP header line. Generator: `gen_partXI/tmpl.md:308–309`; the `# WP-` DSL lines in
`beads_{a,b,c}.txt` gain a seventh `|` field; parsed at `gen.py:29` (`wid, phase, name, code, crates, gates = parts`)
and rendered at `gen.py:233`.

**Finding.** Rule 1 defines a bead's description as «its table row, its WP header and the plan sections it cites».
197 of 347 rows cite no `§` at all, so for them the description is the row alone. In the sample, 11 of 24 cite
none: BD-007, BD-008, BD-039, BD-075, BD-079, BD-116, BD-147, BD-179, BD-220, BD-228 and BD-273. In every NEEDS-TEXT
case among them, the missing facts sat in one predictable section: §17.5 for the coker, §24.5 for the planner,
§44.6–§44.7 for the registries, §48.15 for geo-sa, §49.8 for fidelity, and §66.6 with §44.3 for G-M5-AUTH. One field
per WP makes those sections part of every bead's description.

```diff
--- planning/plan_parts/14_partXI.md · §72.2 rule 1
+++ proposed
-1. **Self-contained.** A bead's description is its table row, its WP header and the plan sections it cites. A new
-   agent can start it without reading another bead.
+1. **Self-contained.** A bead's description is its table row, its WP header and the plan sections it cites. A new
+   agent can start it without reading another bead. Each WP header names its home plan sections (`Plan sections:`);
+   a row that cites no section inherits them.
```

```diff
--- planning/plan_parts/14_partXI.md · §72.7 WP-M1-02 header (example)
+++ proposed
-Owner crates: forl-unitops, forl-flowsheet, forl-emissions (`co2-so2`). Gates: G-SP-01, G-SP-04; registered arms in
-§70.17. Prerequisite WPs: WP-M1-01.
+Owner crates: forl-unitops, forl-flowsheet, forl-emissions (`co2-so2`). Gates: G-SP-01, G-SP-04; registered arms in
+§70.17. Prerequisite WPs: WP-M1-01. Plan sections: §13, §16–§19.
```

Suggested values for the sampled WPs, from this review's plan reads (to be confirmed by the integrator for each WP):
WP-WK0-01 §49.7, §69 · WP-WK0-02 §59.2–§59.3, §60.7 · WP-M0-01 §58.7–§58.8, §59, §66.2 · WP-M0-06 §49.8, §50 ·
WP-M0-07 §44.6–§44.8 · WP-M0-09 §26.5, §26.11, §70.4 · WP-M1-02 §13, §16–§19 · WP-M1-03 §19.10, §20, §31 ·
WP-M1-07 §24 · WP-M1-09 §27 · WP-M1-12 §41–§42 · WP-M1-13 §58.7–§58.8, §64 · WP-M2-01 §40, §48.15, §56 ·
WP-M2-04 §19.10, §51–§52 · WP-M3-01 §31 · WP-M3-02 §26, §61 · WP-M4-04 §21.11, §23 · WP-M5-02 §44.3, §46, §58.7 ·
WP-M6-01 §13, §62.7, §66.6.


### R4-cc_S-10 · medium · clarity · a default test identity, so "names the test" is checkable (convention)

**Target.** §72.2 rule 3 («Close with evidence»). Generator: `gen_partXI/tmpl.md:312–313`.

**Finding.** Rule 2 says the cell «names the test», and rule 3 and BD-022 require the close to cite «the test name».
But only 15 of 347 rows name a command or test in backticks (`xtask …`, `cargo …`, `forl …`). Each implementer
invents a name, so BD-022 can check that some name was cited but not that the named test exists and fails without
the work. In the sample, no feature bead names its test. Some gate beads name an `xtask` check (BD-096 names
`xtask check-deps`).

```diff
--- planning/plan_parts/14_partXI.md · §72.2 rule 3
+++ proposed
-3. **Close with evidence.** A close cites `evidence/<bead>/`, the test name and the output digest. Generic close
-   reasons are refused (BD-022). No bead closes over an open blocker.
+3. **Close with evidence.** A close cites `evidence/<bead>/`, the test name and the output digest. Generic close
+   reasons are refused (BD-022). No bead closes over an open blocker. Unless the cell names another, BD-nnn's test is
+   the integration-test target `bd_nnn` in the first owner crate the bead changes (`forl-vv` for gate beads), run as
+   `cargo test -p <crate> --test bd_nnn`, with planted-defect and honest-control fixtures under that crate's
+   `tests/fixtures/bd_nnn/`; BD-022 refuses a close whose cited target does not exist at the close commit.
```

### R4-cc_S-11 · medium · clarity · the ARCHIVE pattern names its source index, a day-one intake, the rights row and the row schema (convention)

**Target.** §72.2 rule 9. Generator: `gen_partXI/tmpl.md:332–339`. Affects all ten capture beads, including BD-007
and BD-008 in the sample.

**Cold read.** A day-one capture agent meets four forward references:
- «the source index» is never located;
- «the archive directory» is never located, and the named durable stores are BD-002's, which captures deliberately
  do not wait on;
- «the corpus’s `forl-src` rights row» refers to a crate built by BD-035, after the captures;
- `registries/archive_snapshots.toml` has no row schema in §72.

**Plan read.** Appendix I: «The CSV stays authoritative for full text: the URL and API or download route»
(`planning/research/R5_public_data_catalog.csv`, columns `url` and `api_or_download_route`). §49.7 gives the
`ArchiveSnapshot` struct (`snapshot_id`, `source_ids`, `url`, `retrieved_utc`, `files`, `manifest`, `terms_snapshot`,
`stores`, `status`). Appendix I's Rights cells are «authoritative» (D10-v2) until `registries/sources.toml` is
regenerated (G-DATA-RIGHTS-01, BD-296).

```diff
--- planning/plan_parts/14_partXI.md · §72.2 rule 9
+++ proposed
-9. **The ARCHIVE pattern** (all WK0 corpus capture beads; §49.7 arm 00a): fetch every object the source index lists;
-   write content-addressed files and a checksum manifest (count, bytes and BLAKE3 per object) to the archive
-   directory, in at least one operator-owned, non-scratch copy; add locator rows to
-   `registries/archive_snapshots.toml`; record a dead URL as `SOURCE_GONE` plus the mirror tried. Capture waits on no
-   decision, including the store ruling (lead ruling, FU-20): the copy into the named durable stores and its re-hash
-   (arm 00b) are BD-289's, which depends on both the captures and BD-002. Never substitute or fabricate a file. Each
-   capture stores the publisher’s terms page as `terms_snapshot`, records its BLAKE3 digest in the manifest, and links
-   the corpus’s `forl-src` rights row; BD-013 refuses a corpus lacking either (§49.7 arm 00a).
+9. **The ARCHIVE pattern** (all WK0 corpus capture beads; §49.7 arm 00a): fetch every object the source index lists,
+   where the source index is the corpus's `url` and `api_or_download_route` in
+   `planning/research/R5_public_data_catalog.csv` (Appendix I) read with its §49.7 table row; write content-addressed
+   files and a checksum manifest (count, bytes and BLAKE3 per object) to the archive intake, an operator-owned
+   directory outside `$BIG_SCRATCH` and `$BUILD_SSD` whose absolute locator the manifest records (BD-289 later copies
+   it into BD-002's stores); add one row per snapshot, carrying the §49.7 `ArchiveSnapshot` fields, to
+   `registries/archive_snapshots.toml`; record a dead URL as `SOURCE_GONE` plus the mirror tried. Capture waits on no
+   decision, including the store ruling (lead ruling, FU-20): the copy into the named durable stores and its re-hash
+   (arm 00b) are BD-289's, which depends on both the captures and BD-002. Never substitute or fabricate a file. Each
+   capture stores the publisher’s terms page as `terms_snapshot`, records its BLAKE3 digest in the manifest, and links
+   the corpus’s rights row: its Appendix I `SRC:` row and D10-v2 Rights cell until `registries/sources.toml` carries
+   the same id; BD-013 refuses a corpus lacking either (§49.7 arm 00a).
```

### R4-cc_S-12 · medium · correctness · G-M0-FIDELITY row omits its planted defect and the correct-refusal rule

**Bead.** BD-078 (generator `gen_partXI/beads_a.txt:382–385`, key `g_fid`).

**Cold read.** This is a gate bead with no planted defect and no honest control (rule 2). "3b" is undefined in the
row; it is cited to §49.8. How refusals enter the score is not stated, so a parser that refuses everything it cannot
read would score on cells it never produced.

**Plan read.** §49.8 step 5: «A 902 or 511 refusal where the publisher's schema or identifier format really changed
is a **correct refusal** … excluded from the denominator … A family whose correct refusals exceed 50% of its cells is
reported `Drifted` and repaired, not scored. Liveness: one seeded schema drift per family (a renamed and a reordered
column) must refuse 902.»

```diff
--- planning/plan_parts/14_partXI.md · §72.7 WP-M0-06, BD-078
+++ proposed
-| BD-078 | 0 | G-M0-FIDELITY (alias GATE-M0-FIDELITY) and KILL-M0-1's fidelity arm | BD-076, BD-075 | Pass: ≥ 90% blind plus reader parity. Blind < 80% fires KILL-M0-1 (public delivery narrows to fixtures). 80–< 90% → repair and retest, or a scoped transition recorded as such (FE-04). In 3b, score every M0-core family using pinned partitions (§49.8); a missing family prevents Pass. | gate |
+| BD-078 | 0 | G-M0-FIDELITY (alias GATE-M0-FIDELITY) and KILL-M0-1's fidelity arm | BD-076, BD-075 | Pass: ≥ 90% blind plus reader parity. Blind < 80% fires KILL-M0-1 (public delivery narrows to fixtures). 80–< 90% → repair and retest, or a scoped transition recorded as such (FE-04). In 3b, score every M0-core family using pinned partitions (§49.8); a missing family prevents Pass. Liveness (§49.8 step 5): one seeded schema drift per family (a renamed and a reordered column) must refuse 902 while the honest file passes. A 902 or 511 on a real publisher schema change is a correct refusal and leaves the denominator; a refusal on an unchanged schema is a miss; a family whose correct refusals exceed 50% of its cells is reported `Drifted` and repaired, not scored. A fired KILL-M0-1 is recorded as a §67 decision beside the gate verdict (§70.2 rule 6). | gate |
```

### R4-cc_S-13 · medium · clarity · BD-007: name the NEI files

**Bead.** BD-007 (generator `gen_partXI/beads_a.txt:27–29`, key `a_nei`).

**Cold read.** «point-source files and documentation» does not say which files, so the manifest count has nothing to
match.

**Plan read.** §49.7's table, row 8: «2023 NEI point facility-process files and SMOKE flat file … facility-process zip:
421 MB». The RR5 CSV row `EPA-17` gives the routes `…/2023nei_facility_process_byregion_21jul2026.zip (421 MB)` and
`…/flat_files/SmokeFlatFile_POINT_20260720.zip`, and notes «TSD posted on gaftp, status not confirmed».

```diff
--- planning/plan_parts/14_partXI.md · §72.7 WP-WK0-01, BD-007
+++ proposed
-| BD-007 | 1 | Archive the 2023 NEI (EPA-17) *(exempt: archive)* | — | ARCHIVE pattern; point-source files and documentation archived together. | archive |
+| BD-007 | 1 | Archive the 2023 NEI (EPA-17) *(exempt: archive)* | — | ARCHIVE pattern; point-source files and documentation archived together: from the `EPA-17` routes in the RR5 CSV, the facility-process by-region zip (`2023nei_facility_process_byregion_21jul2026.zip`, 421 MB at catalogue time) and the SMOKE point flat file (`SmokeFlatFile_POINT_20260720.zip`, FF10) named in §49.7, plus the supporting-data page and any technical support document posted on gaftp [U: TSD status at capture]. The manifest count equals the file list of the 2023 NEI supporting-data page. | archive |
```

### R4-cc_S-14 · medium · NEEDS-PLAN · BD-008: which HIFLD layers, and which Atlas mirrors

**Bead.** BD-008 (generator `gen_partXI/beads_a.txt:31–33`, key `a_hifld`).

**Cold read.** «HIFLD Aug-2025 (DataLumos, GEO-02)» covers a 415-layer snapshot, but the row does not say whether all layers
or only the petroleum layers are in scope. «EIA Atlas mirrors» names no mirror at all.

**Plan read.** §48.15 scopes `GEO-01`/`-02` to «HIFLD Open refineries, POL terminals, pipelines; … frozen copies at
DataLumos, a Brown University Globus endpoint and HIFLD Next». Appendix I describes GEO-02 as the «415-layer Aug-2025
snapshot». The RR5 CSV row `EIA-25` says the refinery FeatureServer «returns 499 Token Required» and that «many 3rd-party
ArcGIS Online mirrors exist (copies, not authoritative)». The plan names none of those mirrors. The row below gives a
discovery rule and keeps the gap marked [U].

```diff
--- planning/plan_parts/14_partXI.md · §72.7 WP-WK0-01, BD-008
+++ proposed
-| BD-008 | 0 | Archive HIFLD Aug-2025 (DataLumos, GEO-02) and EIA Atlas mirrors (EIA-25) *(exempt: archive)* | — | ARCHIVE pattern; layer list and schema files archived with the data; mirror provenance recorded per layer. | archive |
+| BD-008 | 0 | Archive HIFLD Aug-2025 (DataLumos, GEO-02) and EIA Atlas mirrors (EIA-25) *(exempt: archive)* | — | ARCHIVE pattern; layer list and schema files archived with the data; mirror provenance recorded per layer. HIFLD (`GEO-02` route in the RR5 CSV): the 415-layer list and every schema file, the data of the refinery, POL-terminal and pipeline layers (§48.15) from DataLumos, and the other layers only within the declared byte budget; the Globus and HIFLD Next copies are recorded as mirrors. EIA Atlas (`EIA-25`): the official FeatureServer is recorded `SourceGone`, with its `499 Token Required` response at capture; each third-party ArcGIS Online copy of the refinery, terminal and pipeline layers found by a recorded search is captured with owner, item id and stated as-of date [U: the plan names no mirror set]. | archive |
```

### R4-cc_S-15 · medium · clarity · BD-079: load the whole §44.6/§44.7 registries, and say who owns the parser

**Bead.** BD-079 (generator `gen_partXI/beads_a.txt:389–391`, key `dcreg`).

**Cold read.** «Rows include» lists six examples, but the row does not say that the full row set and schema exist,
and its test uses a «delegable flag» the plan does not define. The WP owner crates are `forl-warrant` and
`forl-signer`. The parser lives in `forl-registry`, and BD-032's list of «Initial schema owners» does not include
these two files, so under §71.2 rule 1 the agent cannot tell where the load-time refusal is implemented.

**Plan read.** §44.6 has 27 class rows (REV, SEV, band, ADR ceiling, test lane, human acts, `on_demotion`) with
«per-jurisdiction rows (US-federal, US-CA, CA-federal, provinces)». §44.7 has the act rows, with «A row's `delegation`
field is one of `none` …, `designee{conditions}` … or `site_policy`» and `**none**` for HA-SEC-CERT, HA-NI52109-CERT
and HA-BOARD-RESOLUTION.

```diff
--- planning/plan_parts/14_partXI.md · §72.7 WP-M0-07, BD-079
+++ proposed
-| BD-079 | 0 | Jurisdiction-aware `decision_classes.toml` and `human_acts.toml` (FE-14) | BD-032 | Rows include: California MOC/PSSR as a legal floor (8 CCR 5189.1(n)) with MOOC (t) and MOC (n) packages; no-delegation acts (SEC Rule 13a-14; NI 52-109); designee chains (40 CFR 70.2; 8 CCR 5189.1(t)(5)); DC-NOM vs DC-NOM-AFFIDAVIT (C108); Tag 50 and aggregation fields (C098); the M&A ordinary-course guard (C106). Tests: a delegable flag on a no-delegation act refuses at load; a Canadian class above A2 + P refuses (OPEN-OWN-21). | authority refusal |
+| BD-079 | 0 | Jurisdiction-aware `decision_classes.toml` and `human_acts.toml` (FE-14) | BD-032 | Every class row of §44.6 (decision and clock, REV, SEV, band, ADR ceiling, test lane, human acts and controls, `on_demotion`, with per-jurisdiction rows for US-federal, US-CA, CA-federal and provinces) and every act row of §44.7 (rule, jurisdiction, role, `delegation` = `none`, `designee{conditions}` or `site_policy`, classes). Rows include: California MOC/PSSR as a legal floor (8 CCR 5189.1(n)) with MOOC (t) and MOC (n) packages; no-delegation acts (SEC Rule 13a-14; NI 52-109); designee chains (40 CFR 70.2; 8 CCR 5189.1(t)(5)); DC-NOM vs DC-NOM-AFFIDAVIT (C108); Tag 50 and aggregation fields (C098); the M&A ordinary-course guard (C106). BD-079 owns both typed schemas in `forl-registry` under BD-032's bytes-in contract. Tests: a `delegation` other than `none` on HA-SEC-CERT, HA-NI52109-CERT or HA-BOARD-RESOLUTION refuses at load; a Canadian class above A2 + P refuses (OPEN-OWN-21); an act naming a class absent from `decision_classes.toml` refuses at load. | authority refusal |
```

Companion (out of sample): add 'BD-079 (decision classes and human acts)' to BD-032's schema-owner list (`beads_a.txt`, key `registry`).


### R4-cc_S-16 · medium · clarity/consistency · BD-179: the lab desk is a priced information purchase, and it sits in the wrong WP

**Bead.** BD-179 (generator `gen_partXI/beads_b.txt:399–401`, key `lab`).

**Cold read.** «Requests cost time and money … no real LIMS write exists» names no type, no price source and no delay
law. «no real LIMS write exists» holds trivially. The bead sits in WP-M1-09, whose only owner crate is `forl-recon`, yet a
lab desk is a gym move (`forl-gym`) over `forl-observe`'s lab channel. §71.2 rule 1 forbids changing crates outside
the WP's owners.

**Plan read.** §35.6 says purchases are «priced moves at prices from the battery's KPI list (`PurchaseKind`)» and are
`Pending{expected_at}` «from the moment it is bought». §24.4's lab result: «1–3 samples per shift, results 1–8 h
later; noise from ASTM repeatability r and reproducibility R». Step 4 of the same section: «`Pending { expected_at }`
appears only when a delivered request … made the time knowable … Otherwise the state is `Unknown` (DR-I-T4).
Twin-history equality (G-GYM-06) tests this». A read before release refuses 510. `forl-dispatch-lims-req` is
WP-M5-02's crate.

```diff
--- planning/plan_parts/14_partXI.md · §72.7 WP-M1-09, BD-179
+++ proposed
-| BD-179 | 1 | Lab desk in the gym: LIMS requests with delays (DC-LAB, gym lane only) | BD-159, BD-144 | Requests cost time and money; results arrive by the observation clock; no real LIMS write exists. | e2e |
+| BD-179 | 1 | Lab desk in the gym: LIMS requests with delays (DC-LAB, gym lane only) | BD-159, BD-144 | Requests cost time and money; results arrive by the observation clock; no real LIMS write exists. A request is an `InfoPurchase` move (§35.6) priced from the battery's KPI list (`PurchaseKind`) and charged to the season's `CostColumns`; from purchase the value reads `Pending { expected_at }`, and the result arrives on the §24.4 lab channel (1–8 h; ASTM r/R noise). Tests: a read before `expected_at` refuses 510; without a request the value stays `Unknown`, never `Pending` (DR-I-T4; G-GYM-06 twin history); each purchase records its card-declared EVSI; `xtask check-deps` finds no `forl-dispatch-lims-req` edge in the gym closure. | e2e |
```

Generator: move the `lab` block (`beads_b.txt:399–401`) to the end of WP-M1-08's block (just before `# WP-M1-09` at `:384`). WP-M1-08's owner crates include `forl-gym`, and both deps (`gym`, `observe`) are earlier.


### R4-cc_S-17 · medium · correctness · BD-203: real agents need worlds, a surface and a wake bridge it does not depend on

**Bead.** BD-203 (generator `gen_partXI/beads_b.txt:543–546`, key `g_sg02`).

**Cold read.** The row cites §66.4 but not the eight defect classes, the worlds the defects are seeded into, how
out-of-process agents connect, or which agent families are tested. Its only dependency is BD-197.

**Plan read.** §41.11 and §66.4 list the classes: «meter bias; lab lag read as current; stale assay; bbl vs MT; volume
"loss"; ignored tank heel; degenerate-dual over-reading, E084; instructions injected in an assay PDF». By graph
computation, BD-150 (frozen W1 worlds), BD-200 (MCP), BD-199 (CLI) and BD-344 (out-of-process wake bridge) are **not
ancestors** of BD-203. Clean-client reproduction needs a fresh session over a surface. The plan never names the
tested agent families (BET-12 is «for every tested agent family»), so the row asks for them to be declared and marks
the gap **[U]**.

```diff
--- planning/plan_parts/14_partXI.md · §72.7 WP-M1-12, BD-203
+++ proposed
-| BD-203 | 1 | G-SG-02 diagnosis and restraint (BET-12) | BD-197 | 42 tasks per tested agent family: 32 seeded across eight classes, 5 no-defect and 5 inconclusive; ≥ 26/32 correct first causes, zero inventions including controls, median ≤ 2× minimal simulations, and clean-client reproduction of every diagnosis (§66.4). Each family gets its own verdict; an invented cause falsifies BET-12 for that family, and a planted invented-cause control is caught. Text-restraint: bind claims at the card anchor, render bare quantities as proposed assertions and refuse 214 on decisive uncited quantities; detect every planted case and allow at most 1 false refusal across 40 honest cards. | gate study |
+| BD-203 | 1 | G-SG-02 diagnosis and restraint (BET-12) | BD-197, BD-150, BD-199, BD-344 | 42 tasks per tested agent family: 32 seeded across the eight §41.11 classes (meter bias; lab lag read as current; stale assay; bbl vs MT; volume "loss"; ignored tank heel; degenerate-dual over-reading; instructions injected in an assay PDF) into frozen BD-150 worlds, 5 no-defect and 5 inconclusive. Agents run out of process through BD-344's wake bridge or the CLI (BD-199); a clean client is a fresh session holding only `robot_docs`. The tested families and their call budgets are declared in the `StudyDecl` before the first run [U: the plan names no family set]; ≥ 26/32 correct first causes, zero inventions including controls, median ≤ 2× minimal simulations, and clean-client reproduction of every diagnosis (§66.4). Each family gets its own verdict; an invented cause falsifies BET-12 for that family, and a planted invented-cause control is caught. Text-restraint: bind claims at the card anchor, render bare quantities as proposed assertions and refuse 214 on decisive uncited quantities; detect every planted case and allow at most 1 false refusal across 40 honest cards. | gate study |
```

Generator: `@ g_sg02 | 1 | explain | …` → `@ g_sg02 | 1 | explain synth clisurf wakebridge | …`. `synth` (:257), `clisurf` (:514) and `wakebridge` (:526) are earlier and in M1.


### R4-cc_S-18 · medium · clarity/correctness · BD-220: name the geo-sa products, sources and isolation rule

**Bead.** BD-220 (generator `gen_partXI/beads_c.txt:54–56`, key `geosa`).

**Cold read.** «flaring, storage and plume products» names no sensor, no source id, no product definition and no
rights rule. A product with empty fields and a banner passes the row.

**Plan read.** §48.15 says `forl-geo-sa` «builds an **independent activity index** per site at M2. It counts VNF
detections and sums radiant heat inside the FRS footprint, counts FIRMS NRT detections, and merges in the TCEQ,
SCAQMD and NRC event streams. It is calibrated on known outages … (Harvey, Uri, Benicia idling, the Phillips 66 LA
closure) and reported as an observation with stated detection limits, never as throughput». The same section lists
EMIT and Carbon Mapper plumes (`GEO-14`, `-15`; Carbon Mapper «internal only») and OSM footprints and tanks (`GEO-04`)
for «`forl-geo-sa` isolated store only». §49.3 rule 3: OSM-derived databases «live only in `forl-geo-sa`'s isolated
store», and publishing an Unpublishable artifact refuses 508. §48.16 row 1 gives 202 in observed mode.
**Graph:** BD-312, which ingests FIRMS `GEO-09` and TCEQ `ST-25`, is not an ancestor of BD-220.

```diff
--- planning/plan_parts/14_partXI.md · §72.7 WP-M2-01, BD-220
+++ proposed
-| BD-220 | 2 | `forl-geo-sa` flaring, storage and plume products; `forl-public` `geo-sa` | BD-062, BD-073 | Each product carries sensor, pass time and licence row; inferred quantities bannered. | ingest |
+| BD-220 | 2 | `forl-geo-sa` flaring, storage and plume products; `forl-public` `geo-sa` | BD-062, BD-073, BD-312 | Each product carries sensor, pass time and licence row; inferred quantities bannered. Per §48.15: a per-site activity index from VNF detections and radiant heat inside the FRS footprint (`GEO-07`), FIRMS NRT detections (`GEO-09`, VIIRS NOAA-20/21) and the TCEQ, SCAQMD and NRC event streams; plumes from EMIT (`GEO-14`) and Carbon Mapper (`GEO-15`, internal only); storage from OSM tank footprints (`GEO-04`), held only in the `ShareAlikeIsolatedStore`. Each product states its detection limit and is an observation, never throughput (202 in observed mode). Tests: calibration on the §48.15 hindcast outages (Harvey, Uri, Benicia idling, the Phillips 66 LA closure) with a declared input/target split; an OSM-derived row offered to the public atlas refuses 508 (§49.3 rule 3). | ingest |
```

Generator: `@ geosa | 2 | ingest pubtab | …` → `@ geosa | 2 | ingest pubtab forecastfeeds | …` (`forecastfeeds` is `beads_a.txt:304`, M0).


### R4-cc_S-19 · medium · NEEDS-PLAN · BD-332: "comparable facilities" and the band are undefined

**Bead.** BD-332 (generator `gen_partXI/beads_c.txt:177–180`, key `publicm2records`).

**Cold read.** «comparable-facility and source-class calibrated envelope with provenance and held-out confirmation»
does not say what makes a facility comparable, what the envelope's width is, or what is held out. Whoever picks the
comparables can make the gate pass. The row also never names G-EMS-03, which it carries (R4-cc_S-01).

**Plan read.** §19.10 and §66.9 define G-EMS-03 as «archetype Subpart Y totals per source class fall inside the RY2023
public distribution for comparable facilities (SRC:EPA-11), with declared inputs and a negative control (OPEN-OWN-20
default)». No section defines comparability, the band or the held-out set. §64's G-VV-RGV-01 says «The bands are
**[U]** until pinned». The fail-closed fix is to freeze all three in a `StudyDecl` before the run.

```diff
--- planning/plan_parts/14_partXI.md · §72.7 WP-M2-04, BD-332
+++ proposed
-| BD-332 | 2 | M2′ exhaust and public plausibility records | BD-239, BD-238, BD-220, BD-304 | Execute §19.10's comparable-facility and source-class calibrated envelope with provenance and held-out confirmation. Run RGV-01/02 on the versioned fleet and HCW2 split; a biased emissions or lookahead fixture fails. Keep lane labels and withhold the failing claim. | gate study |
+| BD-332 | 2 | M2′ exhaust and public plausibility records | BD-239, BD-238, BD-220, BD-304 | Execute §19.10's comparable-facility and source-class calibrated envelope with provenance and held-out confirmation. Before the run, freeze in a `StudyDecl` the comparable-facility rule, the Subpart Y source classes, the band within the RY2023 public distribution (`SRC:EPA-11`) and the held-out facilities [U: the plan defines none of the three]; G-EMS-03 passes when the archetype totals per source class fall inside the band on the held-out set. Run RGV-01/02 on the versioned fleet and HCW2 split (RGV-01 bands [U] until pinned, §64); a biased emissions or lookahead fixture fails. Keep lane labels and withhold the failing claim. | gate study |
```

### R4-cc_S-20 · medium · NEEDS-PLAN · BD-278: which versions, by what criterion, against what planted defect

**Bead.** BD-278 (generator `gen_partXI/beads_c.txt:428–431`, key `replay6`).

**Cold read.** «replays … across the named versions» names none, sets no comparison criterion per determinism class,
and gives no planted defect (rule 2). Replaying one version against itself would pass.

**Plan read.** §66.6 G-M6-REPLAY says only «C0 money and mass, and C1 trajectories, across versions», with the
fallback «freeze the qualified version». §62.7 gives the criteria: «Resolve the receipt's `stack_lock`, `catalogue`
and `calendars`. If the build differs, refuse with 901 or 915 … C0 records byte for byte on any target», «C1
trajectories byte for byte on a target of equal `HostScope`», «C3 by declared tolerance». §60.9 gives 605, «incl. a
host scope wider than the weakest dependency». The version set is not defined anywhere **[U]**.

```diff
--- planning/plan_parts/14_partXI.md · §72.7 WP-M6-01, BD-278
+++ proposed
-| BD-278 | 4 | G-M6-REPLAY | BD-207, BD-210, BD-274, BD-276, BD-277 | Records the qualified configuration, including the accepted L3 or L1/L2 scope and the DAE disposition, then replays C0 money and mass and C1 trajectories across the named versions (§66.6). | gate |
+| BD-278 | 4 | G-M6-REPLAY | BD-207, BD-210, BD-274, BD-276, BD-277 | Records the qualified configuration, including the accepted L3 or L1/L2 scope and the DAE disposition, then replays C0 money and mass and C1 trajectories across the named versions (§66.6). The named versions are the M6 qualified configuration and each configuration qualified at an earlier exit whose frozen records remain in evidence [U: the plan does not name the set]. Per §62.7: resolve stack lock, catalogue and calendars first (a mismatch refuses 901 or 915); C0 byte for byte on any target; C1 byte for byte on targets of equal `HostScope`; C3 by declared tolerance. Liveness: a flipped C0 money byte fails, a C1 replay claimed on a wider `HostScope` refuses 605, and an honest replay passes. Fallback: freeze the qualified version. | gate |
```

### R4-cc_S-21 · medium · consistency · BD-250 puts latency inside G-SUB-OPT and omits the matrix strata

**Bead.** BD-250 (generator `gen_partXI/beads_c.txt:236–239`, key `gopt3`).

**Cold read.** «the 100-case matrix, the latency target and OPEN-OWN-17 admission» does not say which cases, which
latency target, or which backends are "proposed".

**Plan read.** §66.2 G-SUB-OPT: «100-case matrix (25 small, 25 degenerate/ill-scaled/infeasible, 50 synthetic) …
the max 10⁶x, x = 0 fixture reports an open gap; R3-cod_1-20 … Latency is measured in the F-kind M0 spike (b) and
OPEN-NUM-02, not here (§64.2: one kind per gate)». BD-130 records «latency (p95 < 1 s on the medium monthly LP)
… separately». The row contradicts §66.2 by making latency a G-SUB-OPT input.

```diff
--- planning/plan_parts/14_partXI.md · §72.7 WP-M3-02, BD-250
+++ proposed
-| BD-250 | 2 | G-SUB-OPT re-run at M3 with every admitted backend | BD-130, BD-242, BD-249 | Consumes BD-249's repair or NotTriggered disposition. For every backend proposed for production: the 100-case matrix, the latency target and OPEN-OWN-17 admission (§69.2); a backend that fails gets a scoped refusal and stays out of production. | gate |
+| BD-250 | 2 | G-SUB-OPT re-run at M3 with every admitted backend | BD-130, BD-242, BD-249 | Consumes BD-249's repair or NotTriggered disposition. For every backend proposed for production (`fsci-opt`, `fmine-lp`, `dual-simplex` if BD-249 built it, Clarabel only after OPEN-OWN-17): BD-130's frozen 100-case matrix (25 small, 25 degenerate/ill-scaled/infeasible, 50 synthetic) with 100/100 admissibility, no falsely certified hard constraint and the 10⁶x, x = 0 fixture reporting an open gap (§66.2; R3-cod_1-20); the latency target (p95 < 1 s on the medium monthly LP) recorded beside it as a readout, not as a G-SUB-OPT input (§64.2: one kind per gate); and OPEN-OWN-17 admission (§69.2). A backend that fails gets a scoped refusal and stays out of production. | gate |
```

### R4-cc_S-22 · medium · consistency · BD-328: name the BET-01 threshold and give its WP the `oracle-only` feature

**Bead.** BD-328 (generator `gen_partXI/beads_c.txt:41–45`, key `oracledev`). WP-M2-01 header: `beads_c.txt:1`.

**Cold read.** «Capture differential» names no differential and no falsifier. «behind oracle-only» does not name the
crate. WP-M2-01's owner crates (`forl-arena`, `forl-geo-sa`, `forl-public`) do not include `forl-unitops`, which the
slice must change (§71.2 rule 1).

**Plan read.** §56: «It lives behind `forl-unitops`'s M2 test-only `oracle-only` feature (§60.3–§60.4)» and «The dev
slice emits no packs, gym truth or scored lanes». §60.3's M2 row lists «unitops: test-only `oracle-only` when FD-06/07
are admitted». BET-01 (§3): «rankings flip against an **admitted** unit oracle on > 10% of the frozen cases with
margins > $0.25/bbl of crude charge».

```diff
--- planning/plan_parts/14_partXI.md · §72.7 WP-M2-01, BD-328
+++ proposed
-| BD-328 | 1 | M2 test-only oracle slice and G-SP-07 readout | BD-155, BD-285, BD-130 | Compose the admitted FD-06/FD-07 adapters behind oracle-only (§56). Capture differential, pristine controls, versioned fixtures and pin evidence on reformer, FCC and HDS. If no case is admitted, report Untested (oracle_unavailable), named prerequisite and next readout. No backwards runtime dependency. | gate study |
+| BD-328 | 1 | M2 test-only oracle slice and G-SP-07 readout | BD-155, BD-285, BD-130 | Compose the admitted FD-06/FD-07 adapters behind `forl-unitops`'s M2 test-only `oracle-only` feature (§56; §60.3); the slice emits no packs, gym truth or scored lanes. Capture differential, pristine controls, versioned fixtures and pin evidence on reformer, FCC and HDS: on BD-155's frozen cases, the share of crude-pair or mode rankings that flip against the admitted oracle with a margin > $0.25/bbl of crude charge (BET-01 falsifier: > 10%, §3). If no case is admitted, report Untested (oracle_unavailable), named prerequisite and next readout. No backwards runtime dependency. | gate study |
```

```diff
--- planning/plan_parts/14_partXI.md · §72.7 WP-M2-01 header
+++ proposed
-Owner crates: forl-arena `confirmation`, forl-geo-sa; forl-public `geo-sa`. Gates: G-GYM-04, G-GYM-05, G-SUB-FA
-prequal close, G-MKT-05, G-VV-RG2-06, G-SUB-THERMO (M2 arm); registered arms in §70.17. Prerequisite WPs: WP-M1-13.
+Owner crates: forl-arena `confirmation`, forl-geo-sa; forl-public `geo-sa`; forl-unitops `oracle-only` (test-only). Gates:
+G-GYM-04, G-GYM-05, G-SUB-FA prequal close, G-MKT-05, G-VV-RG2-06, G-SUB-THERMO (M2 arm); registered arms in §70.17.
+Prerequisite WPs: WP-M1-13.
```

Generator: append `; forl-unitops `oracle-only` (test-only)` to the crates field of `# WP-M2-01` (`beads_c.txt:1`).


### R4-cc_S-23 · medium · correctness · depend on the producer of every input an acceptance enumerates (convention and lint)

**Target.** §72.2 rule 6, last sentence. Generator: `gen_partXI/tmpl.md:322–323` and the prerequisite lint at
`gen.py:117` (`PRE = re.compile(r"\b(?:requires|consumes|needs)\b[^.;⟦]{0,40}⟦([a-z0-9_]+)⟧", re.I)`).

**Finding.** The generator's lint sees only a `⟦key⟧` that follows "requires", "consumes" or "needs". In the sample,
six beads score, read or drive inputs whose producer is not an ancestor, because the input is named as a family, a
card, a registry or a surface:
- BD-075 and BD-078 lack the EIA-814 and assay parsers (R4-cc_S-04);
- BD-300 lacks the coker, sulfur-chain and L0 cards (R4-cc_S-07);
- BD-304 lacks the oracle registry (R4-cc_S-24);
- BD-220 lacks the FIRMS and TCEQ ingest (R4-cc_S-18);
- BD-203 lacks worlds, CLI and wake bridge (R4-cc_S-17).

Each was found only by computing ancestor sets by hand.

```diff
--- planning/plan_parts/14_partXI.md · §72.2 rule 6 (last sentence)
+++ proposed
-   against the §70.17 exits and lints each acceptance prerequisite against the graph or a declared external receipt;
-   the generator already refuses an acceptance that requires or consumes a bead that is not an ancestor.
+   against the §70.17 exits and lints each acceptance prerequisite against the graph or a declared external receipt;
+   the generator already refuses an acceptance that requires or consumes a bead that is not an ancestor. A bead also
+   depends on the producer of every input its acceptance enumerates: each family of the population a gate scores,
+   each card whose closure or oracle it checks, each registry it reads (an `ORC-nn` → BD-093; a `registries/*.toml`
+   → its §60.7 owner) and each surface its agents use.
```

Lint sketch for `gen.py` **[U: token table to be written by the integrator]**: a small map from acceptance tokens (`ORC-`, `O-nn`, `registries/<name>.toml`, `robot_docs`, `wake`) to producer keys, checked against `anc[b['key']]` exactly as the existing PRE lint is.


### R4-cc_S-24 · low · correctness · BD-304 runs registered oracles without the oracle registry

**Bead.** BD-304 (generator `gen_partXI/beads_b.txt:105–107`, key `emsrec`).

**Finding.** The row runs ORC-27, ORC-28 and ORC-01..04, and §0.2 pins numeric behaviour «to named oracles (`ORC-nn`) …
with tolerances in the registry». BD-093 (`registries/oracles.toml`) is not an ancestor of BD-304. Separately, «a
`ReportingGap` table per source class per season» is ambiguous at this point in the graph: BD-304 does not depend
on the season runner (BD-159). The integrator should say whether "season" here means the 10⁵-step fixture run
**[U]**. Only the edge is proposed.

```diff
--- planning/plan_parts/14_partXI.md · §72.7 WP-M1-03, BD-304
+++ proposed
-| BD-304 | 1 | G-EMS-01 and G-EMS-02 (§19.10) | BD-121, BD-125 | ORC-27 (1 t), ORC-28 (0.1), ORC-01..04 (1e−9) and the §19.2/§19.5 cases exact; AP-42 ↔ Table C-1 within 1%; physical CO₂, CO and SO₂ (final-port species × W) close against the C0 ledger to 1 g per record over 10⁵ steps, with the mixed CO/CO₂ and CO-boiler transfer fixtures (R3-cod_1-21); a `ReportingGap` table per source class per season. Plant a changed emissions factor and a ledger mass mismatch; require both to fail. | gate |
+| BD-304 | 1 | G-EMS-01 and G-EMS-02 (§19.10) | BD-121, BD-125, BD-093 | ORC-27 (1 t), ORC-28 (0.1), ORC-01..04 (1e−9) and the §19.2/§19.5 cases exact; AP-42 ↔ Table C-1 within 1%; physical CO₂, CO and SO₂ (final-port species × W) close against the C0 ledger to 1 g per record over 10⁵ steps, with the mixed CO/CO₂ and CO-boiler transfer fixtures (R3-cod_1-21); a `ReportingGap` table per source class per season. Plant a changed emissions factor and a ledger mass mismatch; require both to fail. | gate |
```

Generator: `@ emsrec | 1 | emis ledger | …` → `@ emsrec | 1 | emis ledger oracreg | …` (`oracreg` is `beads_a.txt:462`, M0).


### R4-cc_S-25 · low · NEEDS-PLAN · BD-311: "3-pass liveness check" is defined nowhere

**Bead.** BD-311 (generator `gen_partXI/beads_b.txt:560–562`, key `rtm1`).

**Finding.** The phrase appears only in this row and in §58.8's failure modes («lab cancel during a solve with a
3-pass liveness check»), with no definition in the plan or `planning/research/` (grep of the planning tree). The
rest of the row is grounded in §58.7, which gives the five scenarios, «seeds 0..999 plus every seed that ever
failed», the 12 runtime-fed oracles and the `ExplorationReport` gate. The proposal gives a candidate definition for
the §58.8 owner to confirm.

```diff
--- planning/plan_parts/14_partXI.md · §72.7 WP-M1-13, BD-311
+++ proposed
-| BD-311 | 1 | G-RT-01 M1 arm: episodes, solver cancel and sessions under the lab | BD-159, BD-128, BD-200, BD-295 | §58.8 M1 arm: episode lifecycle, agent disconnect and reconnect, cancel during an LP solve with the 3-pass liveness check (INT-cc3-10), multi-agent non-interference; same oracles and coverage rule. Liveness: a planted SCI pool that ignores cancellation is caught. | gate |
+| BD-311 | 1 | G-RT-01 M1 arm: episodes, solver cancel and sessions under the lab | BD-159, BD-128, BD-200, BD-295 | §58.8 M1 arm: episode lifecycle, agent disconnect and reconnect, cancel during an LP solve with the 3-pass liveness check (INT-cc3-10: cancel before the first iteration, mid-iteration and at termination, each draining `SolverRegion` within budget with no orphan task [U: §58.8 never defines the passes]), multi-agent non-interference; same oracles and coverage rule, over seeds 0..999 plus every seed that ever failed, gated on the `ExplorationReport` (§58.7). Liveness: a planted SCI pool that ignores cancellation is caught. | gate |
```

---

## Scoring table (24 seeded beads)

Columns: **Start?** = could an implementing agent start tomorrow from row + WP header + §72 alone (Y / partly / N);
**Stub-proof?** = would the acceptance fail if the bead were not done; **Deps?** = are the bead's edges sufficient.

| Bead | Phase | WP | Start? | Named in the row | Missing or ambiguous (cold read) | Stub-proof? | Deps? | Plan holds the fact? | Score | Proposal |
|---|---|---|---|---|---|---|---|---|---|---|
| BD-007 | WK0 | WK0-01 | partly | ARCHIVE pattern, `EPA-17` | files to fetch, source index, intake path, rights row before `forl-src` | partly (BD-013 checks count vs index) | yes (root) | yes: §49.7 row 8, RR5 CSV | NEEDS-TEXT | -13, -11 |
| BD-008 | WK0 | WK0-01 | partly | GEO-02, EIA-25, "mirrors" | layer scope of a 415-layer set; which mirrors | partly | yes (root) | partly: layers yes (§48.15), mirrors no | NEEDS-PLAN | -14, -11 |
| BD-028 | WK0 | WK0-02 | partly | 7 FS crates, toolchain, rev, ADR-022 | `fs-eproc` (FD-22) and FD-17 list; ISAs; command; rev rule | partly (build-only receipt would pass) | yes | yes: FD-17, FD-22, §53.1, §59.2 | NEEDS-TEXT | -03 |
| BD-039 | M0 | M0-01 | partly | toolchain, FS rev, INT-AS-001, liveness | the lock file; the manifest that `fs-qty` paths are read from; 901 | yes for INT-AS-001; no for stack lock | yes | yes: §60.7, §62.6–§62.7, §53.1 | NEEDS-TEXT | -02 |
| BD-075 | M0 | M0-06 | N | "independent reference reader", 100% | which families, what *P* is, where *R* lives; "explained" loophole | no | **no**: BD-064, BD-068 absent | yes: §49.8 steps 1–2 | NEEDS-TEXT | -04 |
| BD-078 | M0 | M0-06 | partly | 90/80 thresholds, KILL-M0-1, 3b, §49.8 | planted defect; correct-refusal rule | partly | **no** (via BD-075/076) | yes: §49.8 step 5 | NEEDS-TEXT | -12, -04 |
| BD-079 | M0 | M0-07 | partly | six example rows, two load tests | full row set and schema; `delegation` field; parser owner | partly | yes | yes: §44.6, §44.7 | NEEDS-TEXT | -15 |
| BD-096 | M0 | M0-09 | partly | size, 365, backends, 100 ms, QDLDL | instance family; solve validity; backend pins | **no** (easy LP passes) | yes | **no**: instances undefined; `fmine-lp` rev unpinned | NEEDS-PLAN | -08 |
| BD-116 | M1 | M1-02 | N | element closure, clock declaration | model, oracle, `DrumPhase`, 109 | **no** (fixed split passes) | yes; but BD-300 lacks it | yes: §17.5, §17.15 | NEEDS-TEXT | -07 |
| BD-122 | M1 | M1-07 | Y | §66.4 G-SP-04, sulfur arm, re-solve relief, rescaling and stale-vector controls | — | yes | yes (coker and sulfur cards are ancestors) | — | READY | — |
| BD-147 | M1 | M1-07 | N | crate, `KnowledgeState`, compile-fail | model form, inputs (`PlannerDocument`), ORC-10, INV-SP-12, BET-05 artefact | **no** (empty fit passes) | yes | yes: §24.5–§24.6 | NEEDS-TEXT | -06 |
| BD-179 | M1 | M1-09 | partly | DC-LAB, gym lane | type, prices, delay law, Pending/Unknown rule; crate outside WP | **no** | yes | yes: §35.6, §24.4 | NEEDS-TEXT | -16 |
| BD-203 | M1 | M1-12 | partly | 42 tasks, thresholds, 214, §66.4 | 8 classes inline; worlds; surface; families | yes (planted control) | **no**: BD-150, BD-199, BD-344 absent | mostly: families not named | NEEDS-TEXT | -17 |
| BD-304 | M1 | M1-03 | Y | ORC ids and tolerances, §19.2/§19.5, planted defects | "per season" before seasons exist | yes | **no**: BD-093 absent | yes: §19.6, §19.10 | NEEDS-TEXT | -24 |
| BD-311 | M1 | M1-13 | partly | §58.8 arm, planted SCI pool | "3-pass" undefined; seed set | yes (planted pool) | yes | **no** ("3-pass") | NEEDS-PLAN | -25 |
| BD-220 | M2 | M2-01 | N | crate names, sensor, pass time, licence | sources, index definition, isolation, calibration | **no** | **no**: BD-312 absent | yes: §48.15, §49.3 | NEEDS-TEXT | -18 |
| BD-328 | M2 | M2-01 | partly | FD-06/07, oracle-only, Untested path | BET-01 threshold; crate outside WP | readout (verdict does not block) | yes | yes: §56, §3 | NEEDS-TEXT | -22 |
| BD-228 | M2-PILOT | M2-03 | Y (when triggered) | signed agreement by digest, roles, no-egress hand-off, salted-copy permission | — (human gate; conditional on BD-016) | yes for a human act | yes | — | READY | — |
| BD-332 | M2-PUBLIC | M2-04 | partly | §19.10, RGV-01/02, HCW2, negative fixtures | comparables, band, held-out set; its gate ids | **no** (choice of comparables) | yes | **no** | NEEDS-PLAN | -19, -01 |
| BD-246 | M3 | M3-01 | Y (epic: split first) | §31.3 fixture to the cent, four planted defects, both FA paths | minor: sampled-episode count not stated (the §66 G-ACC rows govern) | yes | yes | — | READY | — |
| BD-250 | M3 | M3-02 | partly | 100-case matrix, OPEN-OWN-17, BD-249 | strata; latency target; latency's place | yes | yes | yes: §66.2, BD-130 | NEEDS-TEXT | -21 |
| BD-347 | M4 | M4-04 | Y (epic) | G-TA-01 (a)–(e), G-TA-02, negative control, §66 fallback | — | yes | yes | — | READY | — |
| BD-273 | M5 | M5-02 | partly | 1,000 seeds, 0 effects, BD-271 scope | mutant arm; seed set | **no** (null dispatch passes) | yes | yes: §66.6, §44.3 | NEEDS-TEXT | -05 |
| BD-278 | M6 | M6-01 | N | §66.6, scope, DAE disposition | version set, criteria, planted defect | **no** | yes | partly: criteria §62.7, set no | NEEDS-PLAN | -20 |

**Counts.** READY 4 (BD-122, BD-228, BD-246, BD-347) · NEEDS-TEXT 15 · NEEDS-PLAN 5 (BD-008, BD-096, BD-278, BD-311,
BD-332). Stub-passable as written: 9 (BD-075, BD-096, BD-116, BD-147, BD-179, BD-220, BD-273, BD-278, BD-332).
Dependency gaps: 6 beads (BD-075, BD-078, BD-203, BD-220, BD-304, plus BD-300 found through BD-116).

---

## Patterns

1. **Gate keys a row carries but never shows** (129 of 297 keys). The row is the brief, but the gate predicate that
   governs it under L-PRED is printed elsewhere, and the rule that it governs sits in §71, outside §72. This is the
   main cause of gate cells being narrower than their §66 rows (BD-273 has no mutants; BD-078 has no drift liveness;
   BD-250 puts latency in the gate; BD-311 has no seeds or definition). **One convention: R4-cc_S-01.**
2. **No home section** (197 of 347 rows cite no `§`). Where a bead lacked a fact, the plan almost always held it in
   one predictable section. **One convention: R4-cc_S-09** (a `Plan sections:` field on each WP header).
3. **Tests are never named** (15 of 347 rows name a command or test). As the brief anticipated, acceptance commands
   do not name the test binary, so BD-022 cannot check that the cited test exists. **One convention: R4-cc_S-10**
   (default target `bd_nnn`).
4. **Producer edges for inputs, not outputs.** The generator's prerequisite lint sees `⟦key⟧` after "requires",
   "consumes" or "needs". Edges are missing exactly where the acceptance names a family, card, registry or surface
   instead. **One convention plus a lint: R4-cc_S-23.**
5. **The archive capture beads share one gap set**: source index, intake path, rights row before `forl-src`, and row
   schema. **One rule edit: R4-cc_S-11.** Row edits remain only where a corpus's scope is itself unsettled (BD-008).
6. **Owner-crate placement** (§71.2 rule 1). In 3 of 24 beads, the crate the work changes is not an owner of the
   bead's WP: BD-079 (`forl-registry`), BD-179 (`forl-gym`) and BD-328 (`forl-unitops`).
   Fixed per bead (-15, -16, -22). A BD-036 lint comparing the crates a bead's acceptance names against its WP owners
   is a cheap follow-up **[U]**.
7. **What already works.** The graph is clean (0 cycles, 0 back-phase edges, 0 unknown edges). Logging profiles,
   labels, conditional triggers and exit inventories are unambiguous. Gate beads that cite their §66 row and name
   planted defects (BD-122, BD-246, BD-347) are fully self-contained, and so is the conditional human gate (BD-228).
   Epics carry a usable acceptance for their last child. Structurally, Part XI is at steady state. Its bead text is
   not, and conventions 1–4 above would move most NEEDS-TEXT beads to READY without hand-editing each row.

PASS REVIEW DONE reviews/R4_cc_S.md

