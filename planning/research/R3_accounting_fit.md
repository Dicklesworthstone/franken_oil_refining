# R3: Fit of franken_accounting for FrankenOilRefining

**Status:** research input to the FrankenOilRefining (FORL) comprehensive plan. Read-only survey.
**Subject:** `franken_accounting` (FA) at HEAD `86f817fa` (2026-11-27, "fix(auth,fa): close 5 Doctrine-8 CLI/kernel bypasses and migrate 11 unscoped Book reads"). The working tree is dirty: `.beads/issues.jsonl`, `README.md`, `crates/fa-cli/src/cli.rs` and several bench and CLI files are modified. Citations into dirty files are marked `(wt)`.
**Baseline:** `franken_mining/planning/research/R4_accounting_fit.md` surveyed FA at `53c6e953` (2026-10-28). Every claim reused from it was re-checked at `86f817fa`. Claims that changed are listed in §1.4.
**Also read:** the FrankenMining plan §21 "Bullion" (lines 4260–4750) and §27.2 (lines 6247–6258); the mining crates; this repo's `deep_research_prompt.md` §11, §13, §14 and §18.

**Labels.**
- **[F] FACT.** Verified in code, a registry, a bead or the plan. Cited as `path:line` (FA paths relative to `/Users/jemanuel/projects/franken_accounting`, @86f817fa unless stated) or as a plan section.
- **[I] INFERENCE.** My reasoning or design proposal.
- **[D] DOMAIN.** Refining and accounting practice from general knowledge. It was not re-verified against the FASB Codification or filings in this pass, so treat [D] as "check before relying on it in a policy document".

"The plan" means `COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENACCOUNTING.md`.

---

## 0. Bottom line (one paragraph)

FA can be FORL's book of record in the sense FrankenMining intends. FA would hold the immutable, evidence-bound, replayable general ledger, close, certificates and `.fab` proof bundles. FORL would own every refining-specific valuation: hydrocarbon inventory, dollar-value LIFO, LCM/NRV, derivatives, environmental credits, AROs, leases, intermediation, exchanges and excise. FORL computes those and posts them as reviewed summary entries [I]. FA contains no refining semantics and plans none:
- the plan never mentions NRV/LCM, ASC 815, ASC 410, ASC 842, ASC 845, impairment, turnarounds, intermediation, excise or dollar-value LIFO [F, term search over the plan];
- FA has no volume or commodity units: `registries/units.toml` holds 13 units, none a barrel [F];
- FA LIFO is perpetual per-lot ordering, not periodic dollar-value pools [F, `registries/lot_laws.toml:27–32`].

The three decisive constraints are performance, maturity and simulated time:
- **Performance.** A cold post is O(book) (bead fa-rcw1) and batch staging is O(m²) (bead fa-wo2n). All 20 SLOs are inactive [F]. FA therefore cannot sit in the inner loop of a gym that runs accelerated simulated years [I].
- **Maturity.** FA's own verdict is **RED** (README.md:15 (wt); plan §20.1 refresh 2026-11-23) [F].
- **Simulated time.** FA's timed effects need corroborated wall-clock ticks, so auto-reversals will not mint at accelerated simulated dates (`crates/fa-journal/src/schedule.rs:1–40`; `crates/fa-time/src/instant.rs:209`) [F].

The design that follows from this:
- FA is a pinned subprocess dependency (`fad` + `fa --json`).
- Postings are monthly summaries carrying Merkle-folded detail.
- FORL runs an in-process shadow ledger for daily detail and for gym episodes.
- FA certifies selected episodes and all "real-book" work.
- The top upstream ask is a set of hydrocarbon units added at book genesis (P0).

---

## 1. FA in one page

### 1.1 What it is

- **[F] Purpose.** FA is a Rust general-ledger kernel and audit-evidence system: "the book of record that a firm, its agents, its auditors and its regulators can all trust" (plan §0). The book stores immutable N-leg journal entries.
  - Each leg carries `Amount{unit, mantissa: i128}`: exact integers, no floats.
  - Entries are bitemporal: an effective date, plus a commit sequence (CommitSeq) for known-at.
  - Each period has a state: Future, Open, SoftClosed, Closed or Locked.
  - Entries have classes (Original, Adjusting, Reclassification, Reversal, Revaluation, Allocation, Elimination, Closing, …) and an admissibility matrix of class × period state (plan §4–§7).
- **[F] Subsystems** (plan §3):
  - Folio: chart and model;
  - Abacus: money and units;
  - Almanac: time and calendars;
  - Palimpsest: corrections and restatement;
  - Docket: documents and evidence;
  - Canon: rule language for account determination;
  - Lantern: 71 analytic and forensic procedures (`registries/procedures.toml`);
  - Concordat: consolidation and multi-book;
  - Notary: proofs, `.fab` bundles, transparency checkpoints;
  - Steward: retention and erasure;
  - Teller: CLI, MCP and robot output.
- **[F] Anti-goals** (plan §0–§1). FA is not an ERP, an inventory or workflow system, a tax engine or a GAAP interpreter. Judgment stays with humans or with upstream systems, and FA records the judgment together with its evidence (plan §0.2 judgment boundary). One functional currency per book (plan §0.4, decision 1, line 51).
- **[F] Agent-native governance:**
  - the Agent profile cannot write to trunk; it works in drafts and scenarios (FA-REF-013, plan Appendix D line 2858);
  - capabilities carry caveats and ceilings;
  - segregation of duties (SoD) requires a different Human approver;
  - profiles are Agent, Preparer, Approver, Controller, Auditor, Regulator, Investigator, Receiver, Production and Witness (`registries/capability_caveats.toml:339–423`).
- **[F] Proof surface:**
  - every report can be certified, and `fa replay` reproduces the certified bytes;
  - `.fab` bundles verify with the std-only `fa-verify`;
  - a Merkle Mountain Range journal accumulator has signed transparency checkpoints (plan §13.1–§13.6, lines 859–889).

### 1.2 Size and maturity (as of 86f817fa)

| Measure | Value | Label |
|---|---|---|
| Workspace | 31 crates + 2 tools; `unsafe_code = forbid` | [F] `Cargo.toml` |
| LOC / tests | ≈1,176,569 Rust LOC; 7,535 `#[test]` functions (working tree count) | [F] measured this pass |
| Largest crates | fa-cli 233.6K LOC; fa 217.2K; fa-journal 202.4K; fa-verify 150.3K; fa-registers 53.5K; fa-lantern 48.7K | [F] |
| Domain-relevant small crates | fa-canon 5.1K; fa-intents 2.5K; fa-palimpsest 1.8K; fa-steward 107 | [F] |
| Binaries | `fa`, `fad` (daemon, holds writer lease), `fa-mcp`, `fa-verify` | [F] README "Installation" |
| Verbs | 89 CLI verbs (`registries/verbs.toml`, 869 KB) | [F] |
| Verdict | "Verified at 46e48c36102d (2026-11-23): RED" | [F] README.md:15 (wt) |
| Scoreboard 2026-11-23 | G0 13/13, Genesis 9/11, G1 5/7, G2 6/10, G3 3/8, G4 0/6; 8 of 71 procedures both in verifier and calibration | [F] plan §20.1, line 1287 |
| Invariant clauses | 75 live, 8 dormant (incl. `FA-INV-13.declared-pairs`, `FA-INV-11.report-replay`) | [F] `registries/invariants.toml` (grep counts; 1080–1085) |
| SLOs | 20 rows FA-BENCH-01…19 + reference machine; **all `activated = false`**; baselines withdrawn 2026-10-20 (fa-e75k) | [F] `registries/slo.toml:18–23`; `bench/manifests/*.toml` |
| Bench drivers | 19/19 exist (commit 0bd203a5, 2026-11-26), no baselines | [F] bead fa-ykbp |
| Beads | 522 (242 closed, 160 in_progress, 120 open) | [F] `.beads/issues.jsonl` (wt) |
| V-checklist | V07 CloseRun UNPROVEN; V13 dims PARTIAL; V21 Canon PARTIAL; V27 multi-book PARTIAL; V34 perf UNPROVEN; V37 lots PARTIAL; V38 real-book operability NOT_STARTED | [F] plan lines 2456–2502 |
| Toolchain | nightly-2026-08-31; asupersync =0.5.0 (78b64636); fgdb 1f854205; fastmcp =0.12.0 | [F] `rust-toolchain.toml`, `Cargo.toml` |
| Breadth freeze | "Until the first three hold [truth, operability, authority], no new verbs, MCP tools, Lantern procedures or case-harness machinery land." | [F] plan line 2230 |

[I] FA is a large, rigorous and fast-moving codebase whose own verifier says it is not yet trustworthy for a real book. The breadth freeze matters most for FORL. Any upstream ask that needs a new verb (for example `fa unit add`) is queued behind FA's truth, operability and authority work. Asks that are registry rows, or extensions to existing verbs, are cheaper and more likely to land.

### 1.3 How downstream systems integrate

- **[F] Integration surfaces:**
  - the CLI in robot mode, `{"v":1,"event":…,"data":…,"certificate":…,"next_actions":[…]}`, with exit codes 0, 2–8 (1 is never emitted) and a structured refusal object `FA-REF-NNN` with `fix` and `alternatives` (plan Appendix D, line 2858; `registries/exit_codes.toml`);
  - `fad`, which holds the single writer lease (an OS advisory lock, `crates/fa-cli/src/lease.rs`; FA-REF-018 `LEASE_HELD`: "route via `fad`");
  - `fa-mcp` for agents;
  - `fa-verify` for independent proof checking;
  - an embedded Rust API (`fa::Book`, `AsyncBook`).
- **[F] The embedded API is moving.** Bead fa-zc5w (open) adds Cx, Coordinate and a capability to reads. The current dirty tree changes `trial_balance(&periods)` to `trial_balance(&cap, &periods)`.
- **[F] Connector pattern.** Host connectors (e.g. `fwc`, `docs/fwc_bank_feed.md`) run as subprocesses with their own robot envelope (`fwc.robot.v1`). Only connector `fa-import` v1 is registered (`registries/intake_sources.toml:40`). A Connector-grade source needs an upstream registry row (`registries/evidence_policy.toml:122`).
- **[F] FrankenMining's integration is design only:**
  - mining plan §21 and §27.2 say "franken_accounting: subprocess, never a crate";
  - `fmine-fa-bridge` does not exist as a crate; it appears only in `registries/loc_budget.toml:442`;
  - `crates/fmine-verify/CONTRACT.md:69` defers FMT-POST-1 "once WP-13 (fmine-fa-bridge) lands";
  - the only code is `crates/fmine-gen/src/fa_book.rs` (511 lines). It is a synthetic, local, "FA-compatible" ledger that uses SHA-256 (`fa_book.rs:12, 161, 270`). FA's canonical detail format is `fa:external-subledger-detail:v1` with FA's own canonical bytes and BLAKE3 domain digests (`crates/fa-journal/src/external_subledger.rs:35–41`).
- **[I] Consequences for FORL:**
  - nobody has yet pushed a real domain simulation through FA;
  - FORL should not copy fmine-gen's digest scheme;
  - FORL and FrankenMining should share one bridge core (§4.1).

### 1.4 What changed since the mining survey (53c6e953 → 86f817fa)

**Now present [F]:**

| Capability | Where |
|---|---|
| Lot disposal posting under the account's journaled lot policy | `fa dispose` (verbs.toml `dispose`) |
| Certified lot schedules | `fa gl lots`, `fa:lots-certificate:v1/v2` |
| Inventory invoices that atomically post sale + COGS | `docs/inventory_invoices.md:19–26` |
| Straight-line asset schedules | `fa schedule asset create`, `fa depreciate`, `fa amortize`; `crates/fa-model/src/asset_cost.rs` |
| Tiered and ByUnitsThenValue allocation laws; allocation from journal-derived period balances | `registries/allocation_laws.toml` |
| Adjustment-layer books | `fa recon anchor`, `fa recon post`, `fa recon book-to-book`; `crates/fa-statements/src/concordat.rs:32–64` |
| External-subledger feed CLI | `fa subledger feed`, `detail`, `verify-feed`, `reconcile-feed`; FA-INV-12.external-feed live (`registries/invariants.toml`) |
| ASC 830-30 translation with a CTA roll-forward (read/review), and temporal remeasurement | `fa fx translate`, `fa fx remeasure` |
| Tiered (single-parent) NCI | `fa consolidate`; `crates/fa/src/consolidation.rs:1–20` |
| Elimination class admissible through PostEntry | `registries/intents.toml` |
| CloseRun binding a bounded task DAG (≤16 tasks) | README status (wt) |
| Accrue/Defer invoke Adjusting Canon rules | README status (wt) |
| FA-INV-01.dimensions promoted to live | commit cf784d73, 2026-11-26 |

**Still absent [F]:**
- commodity or volume units, and any way to add a unit to an existing book (README.md:485 "Stored unit identity"; bead fa-thp open);
- custom dimension kinds (`crates/fa-model/src/ids.rs:444`, 8 fixed kinds);
- custom event kinds (`crates/fa-model/src/rea.rs:707–716`);
- FixedAsset and Derivative instrument kinds (`rea.rs:99–111`);
- Canon arithmetic: no var×var, no division, no tables, no folds (`crates/fa-canon/src/ir.rs`);
- non-currency rate documents (`crates/fa/src/fx.rs:49–63`);
- OCI and Contra account types (`crates/fa-model/src/account.rs:6–29`);
- multi-parent or cross-book consolidation, and posted CTA or eliminations (`consolidation.rs:18–20`);
- the equity method;
- activated SLOs.

---

## 2. FA capabilities relevant to refining

Maturity scale:
- **Live:** an invariant clause is live, or the feature is surfaced with certificates.
- **Partial:** surfaced but with stated exclusions.
- **Plan-only:** described in the plan, absent in code.
- **None:** neither plan nor code.

"FORL-owned" means FORL computes the number and FA records it as an evidenced entry.

### 2.1 Matrix

| # | Topic | What FA has today | Maturity | Refining verdict |
|---|---|---|---|---|
| 1 | Double-entry | N-leg entries; balance law per unit, per legal entity, with a base residual (plan §5.2); `Amount` is i128 exact; ≤4,096 legs per entry, ≤8 MiB per entry, ≤64 dimensions per leg (`registries/limits.toml:19–25`); idempotency keys ≤64 bytes (`limits.toml:34`) | Live (FA-INV-01) [F] | Fully adequate [I] |
| 2 | Dimensions | 8 kinds: cost_center, department, project, product, region, fund, grant, segment (`ids.rs:444`), plus legal_entity and party. Hierarchical values with validity windows; required-dimension and per-account value policies (`fa dimension add/require/constrain`, verbs.toml `dimension`); dimension-filtered certified TB (`fa tb --dimension`) | Live for posting (FA-INV-01.dimensions, cf784d73); V13 PARTIAL [F]. No Custom kind (plan §4.1 lists Custom; code does not) [F] | Adequate by mapping (§3, part P3); a custom kind for `location`/`contract` would help (P2) [I] |
| 3 | Multi-entity / consolidation | Multi-entity book with one functional unit; OWNS edges in bps (`consolidation.rs:219–232`); single-parent forests with partly owned intermediates; exact minority residuals; NCI via roles `noncontrolling_interest`/`noncontrolling_interest_income` (`consolidation.rs:60–61, 420–423`). Refuses several group parents, goodwill and pre-acquisition retained earnings, OWNS cycles. Does not consolidate across books, translate, compute CTA or post eliminations (`consolidation.rs:16–20`; verbs.toml `consolidate`) | FA-INV-13.core live; `declared-pairs` dormant (`invariants.toml:1080–1085`) [F] | Good for a USD-only group in one book (refiner + logistics MLP + retail); weak for foreign subsidiaries or JV investees [I] |
| 4 | FIFO | Lot law FIFO (id 1), `lot_proportional` cost (`registries/lot_laws.toml`); `fa dispose`; certified `fa gl lots` | Partial (V37) [F] | Usable for summary lots once BBL exists [I] |
| 5 | LIFO (incl. dollar-value, layers, liquidation) | Lot law LIFO (id 2): ordering by effective date descending, i.e. perpetual specific-lot LIFO; refused for IFRS; citation ASC 330-10-30 / IRC §472 (`lot_laws.toml:27–32`). No pools, price indices, base-year layers, LIFO reserve, or periodic (annual) LIFO. Plan: "LIFO (admitted in US tax books only; refused by IFRS…)" (plan §6.5, line 543ff) | Partial and **not the refiner's LIFO** [F] | FORL-owned. Refiners use annual dollar-value or pooled LIFO [D]. FORL computes pools, layers, reserve and liquidation and posts Adjusting entries [I] |
| 6 | Weighted average | Lot law WeightedAverage (id 4), `pooled_weighted_average` (`lot_laws.toml:50–52`) | Partial [F] | Usable once BBL exists (for intermediates and products in some books) [I] |
| 7 | LCM / NRV | Nothing in plan or code (term search). Signed contra-assets are preserved in balance-sheet solvency (bead fa-8j3g, closed); no Contra account type (`account.rs:6–29`) | None [F] | FORL-owned. Post an LCM/NRV allowance as Adjusting to a contra-inventory leaf with Workpaper evidence [I] |
| 8 | ASC 815 derivatives and hedging | No Derivative instrument kind (`rea.rs:99–111`); Revaluation class needs a Rate document (`evidence_policy.toml` minimums), and `fx` refuses non-currency rate units: "FX rate {name} … must name a currency" (`crates/fa/src/fx.rs:49–63`). No hedge-designation objects, no effectiveness, no OCI attribute | None [F] | FORL-owned. Commodity MTM posts as Adjusting (not Revaluation) with price-curve Workpapers; cash-flow hedge OCI goes to an AOCI equity leaf [I] |
| 9 | Fair value hierarchy | Nothing (no Level 1/2/3 attribute) | None [F] | FORL-owned disclosure. Tag via a dimension or a separate memo-account roll-forward [I] |
| 10 | RINs / LCFS / cap-and-trade | No RIN, LCFS or allowance unit (`registries/units.toml:15–120`); no document kinds for EPA EMTS or CARB (`evidence_policy.toml`, 22 kinds); `Other` kind exists | None [F] | FORL-owned valuation. Needs units (P0) to keep credit *quantities* in the book; until then money-only legs [I] |
| 11 | Turnaround deferral vs expense | `fa schedule asset create --kind amortization`: one live Original acquisition debit leg; straight-line over 1..1,200 periods; no inferred life, no re-estimation, no disposal, no automatic execution (verbs.toml `schedule`; `asset_cost.rs:1–60`; control_payload.toml:26 "No automatic ticks, re-estimation, impairment…") | Partial [F] | Deferral method fits (one schedule per turnaround). Expense method is trivial. Re-estimation (e.g. a turnaround brought forward) is missing (P1) [I] |
| 12 | PP&E componentization and depreciation | Same schedule engine; `--kind depreciation`; cumulative straight-line; "never accept a caller-supplied expense" (verbs.toml `depreciate`); `fixed_asset` account role; no FixedAsset instrument; no units-of-production, declining-balance or MACRS | Partial [F] | Components = one schedule per acquisition leg. OK for a straight-line book. Tax depreciation (MACRS) lives in an adjustment layer with reason `M1-TEMP-DEPRECIATION` (`concordat.rs:52–53, 90`) [I] |
| 13 | Impairment (ASC 360) | Nothing. Schedules cannot be re-based after a write-down | None [F] | FORL computes the test. FA records it, but the schedule then over-depreciates unless it is closed and recreated → upstream ask (P1) [I] |
| 14 | ARO / ASC 410 | Nothing (term search) | None [F] | FORL-owned. Accretion is effective-interest, not straight-line. ARC capitalization can use an asset schedule [I] |
| 15 | ASC 842 leases | `InstrumentKind::Lease` exists as an instrument (`rea.rs:99–111`); no ROU/liability mechanics; "lease" in the plan otherwise means the writer lease; §12.2 mentions "lease treatment" as a book-to-book rule-version difference | Instrument only [F] | FORL-owned (railcars, tankage, marine charters, terminal throughput agreements with embedded leases [D]) [I] |
| 16 | Intermediation (J. Aron / Macquarie style), financing vs sale | Nothing. Bead fa-yugf.91 (open) researches a "repo recharacterized as a sale" law: "no registered law refuses a repo recharacterized as a sale; there is no derecognition or repurchase law" | None [F] | FORL-owned judgment and posting. A Lantern detector may arrive from fa-yugf.91 and would be useful as an audit signal [I] |
| 17 | ASC 845 exchanges | Nothing. Application difference kinds are a closed list (Discount, ShortPay, Writeoff, BankCharge, RealizedFx) | None [F] | FORL-owned in-kind balance subledger; FA holds money-valued exchange receivables and payables [I] |
| 18 | Excise taxes | Tax engine is an anti-goal (plan §0–§1). AR/AP control accounts and party-qualified subledgers exist (FA-INV-12.core live, `invariants.toml:1040–1050`) | None by design [F] | FORL computes (federal excise, state motor-fuel taxes, LUST, Superfund-style fees [D]); FA holds liability and receivable controls by party [I] |
| 19 | Related-party / transfer pricing (refining ↔ logistics MLP ↔ retail) | Relationship bases include `common_control`, `majority_voting_control`, `joint_venture`, `significant_influence_associate` (`registries/relationship_bases.toml`); `intercompany_pairs` in post intents (`crates/fa-cli/src/cli.rs:4236, 8622–8623` (wt)); Lantern `recon.intercompany`, `graph.related_party_exposure` | Partial; commit-time pair matching dormant [F] | Pricing (tariffs, throughput fees, rack-minus formulas) is FORL-owned; FA records pairs and eliminates in consolidation [I] |
| 20 | JVs and NCI | NCI live for single-parent tiered ownership; relationship basis `joint_venture`; no equity-method mechanics; several parents refused | Partial [F] | NCI for an MLP held 60% fits. Equity-method investees (pipeline JVs) are FORL-computed one-line entries [I] |
| 21 | Segment reporting | `segment` dimension; custom statements whose lines are `AccountSetExpr` or `Formula {add, subtract}` (`crates/fa-statements/src/custom.rs:215–222`); mapping-partition linting is planned (bead fa-qh60) | Partial [F] | Adequate for segment P&L (Refining, Logistics, Retail, Renewables) [I] |
| 22 | Non-GAAP (refining margin per barrel, adjusted EBITDA) | Custom statements can add and subtract money lines; no division, no ratio lines, Canon has no division (`fa-canon/src/ir.rs` Node set {Literal, Resource, Input, Slot, Add, Sub, Scale}) | None for ratios [F] | FORL metrics engine computes per-barrel figures from FA-certified numerators and certified Statistical-leg denominators (§4.5) [I] |
| 23 | Multi-book (GAAP, tax, management) | Adjustment-layer books with a closed 9-code reason list (M1-PERM-MEALS … MGMT-ALLOC) (`concordat.rs:43–64`); output is in-process native replay, "not a portable proof" (verbs.toml `recon`) | Partial (V27) [F] | Tax LIFO and book LIFO differ only if a company keeps them separate. LIFO conformity means they are usually aligned [D]. The 9 codes have no LIFO/UNICAP/§263A code (P2) [I] |
| 24 | FX | 11 FX laws, including translation, remeasurement and IAS 29 (`registries/fx_laws.toml`); `fx revalue --allocate-open-items` | Live/Partial [F] | Matters only for foreign crude purchases in non-USD books or for Canadian subsidiaries [I] |
| 25 | Close | `fa close map/routes/start/run/step/status`; ≤16 tasks of fixed kinds (certificate, transition, verify_year_end_close, bank-recon checks, statement issuance); periods transition by command, dated first or last day (verbs.toml `period`) | Partial; V07 UNPROVEN [F] | FORL needs its own close DAG (≈20 steps) that calls FA per step [I] |
| 26 | Evidence | 22 document kinds (Invoice … Workpaper=21, Other); grades ThirdPartySigned, Connector, HumanUpload, AgentUpload (self-sourced), Generated (self-sourced) (`evidence_policy.toml:122–137`); minimums: Original/Adjusting ≥1 document or ManualAssertion; Revaluation needs Rate; Allocation and Elimination need a Workpaper/Spreadsheet/Memo | Live [F] | No BillOfLading, meter ticket, tank gauge, inspection/quality certificate or EMTS kinds; `Other` + Workpaper suffices initially (P2) [I] |

### 2.2 Notes on the hard cases

**Inventory costing: FIFO, WA and LIFO [F] + [I].**
- *What FA gives (all [F], verbs.toml `dispose`, `gl lots`; `docs/inventory_invoices.md`):*
  - lots on "native-cost debit Asset lots on an AnyUnit account, partitioned by the full dimension vector";
  - disposal derives quantity and cost relief from the account's journaled lot policy (FIFO, LIFO, SpecificId, WeightedAverage);
  - explicit `--quantity-offset` and `--cost-offset` accounts;
  - foreign-valued costs unsupported;
  - can join an Original sale in `fa batch` for atomic revenue plus COGS;
  - the certified lot schedule "certifies the recorded schedule and provenance, not FIFO/LIFO policy selection or tax treatment" (verbs.toml `gl lots`);
  - in `fa invoice`, "`qty` is a positive whole number" and `quantity_unit` must be "a balanced noncurrency unit" (`docs/inventory_invoices.md:24–26`).
- *Three mismatches with refining practice [D]:*
  1. Refiners on LIFO generally use **periodic, pooled, dollar-value (or quantity-pool) LIFO computed annually**, with interim LIFO estimates. Layers are measured at year end, and a quarter-end liquidation that the refiner expects to be restored by year end is not charged in the interim period.
  2. Refinery product cost is a **joint cost**. One crude barrel yields many products. Product cost is an allocation (relative sales value, or replacement cost), not a lot identity.
  3. Inventory includes **linefill and tank heels**, which some companies classify as noncurrent, and **in-transit** barrels whose title depends on Incoterms.
- *Consequence [I]:*
  - FA's lot laws are useful only as a *summary mirror*: monthly receipts and relief per product pool. They are not the costing engine.
  - FORL's costing engine (part P5) computes joint-cost allocation, FIFO or WA pool costs, LIFO layers, the LIFO reserve and liquidations.
  - FORL posts to FA three things: (a) monthly COGS and inventory movements at the costing book's basis, (b) a LIFO reserve Adjusting entry to a contra-inventory leaf, and (c) an LCM/NRV allowance Adjusting entry.
  - The "LIFO reserve" disclosure then reconciles exactly. A FIFO-basis inventory control minus the LIFO reserve leaf equals LIFO-basis inventory, and both are certified balances.
- *Two traps [I]:*
  - The "whole number" constraint on `fa invoice` `qty` would force a sub-barrel scale (e.g. milli-barrels) for barrel units used through `fa invoice`. FORL should not use `fa invoice` for bulk flows anyway.
  - FA's LIFO law is "refused for IFRS" (`lot_laws.toml:32`). A FORL IFRS book (a hypothetical European subsidiary) must use FIFO or WA, which matches IFRS practice [D].

**ASC 815 and commodity MTM [F] + [I].**
- *Why FORL cannot use FA's Revaluation path [F]:* FA's revaluation is FX-only. `currency_units` refuses a rate whose units are not currencies (`crates/fa/src/fx.rs:49–63`). The Revaluation class requires a Rate document (`evidence_policy.toml`), and Revaluation's dictated legs follow FX laws.
- *Consequence [I]:* FA cannot natively revalue crude or product swaps, futures, forwards, crack-spread options or RIN forward purchases. FORL posts MTM as an Adjusting entry with these properties:
  - Evidence: a Workpaper holding the position snapshot, the price curve and the valuation-model digest, plus a ThirdPartySigned or Connector price document if one is available.
  - Accounts: derivative asset and liability leaves split current/noncurrent; gain/loss leaves split by designation (undesignated economic hedge versus cash-flow hedge); AOCI for the effective portion under cash-flow hedging, reclassified on hedged-item recognition [D].
  - OCI presentation: FA has no OCI account attribute (`account.rs:6–29`), so OCI is modeled as a close route from AOCI equity leaves (`fa close routes`) plus a custom statement for comprehensive income [I].
- *Upstream ask P1:* a non-currency **price document** (a "Rate" whose quote is a commodity unit and whose base is the functional currency) and a law that revalues a quantity-denominated position. With it, commodity inventory hedged under fair-value hedge accounting and physical forward contracts (not normal purchases/normal sales, NPNS) could use the Revaluation class with its dictated-leg guarantees instead of Adjusting [I]. This is the single largest semantic gap for a trading-heavy refiner [I].

**RINs, LCFS and cap-and-trade [D] + [I].**
- *Domain practice [D]:* An obligated refiner accrues a renewable volume obligation (RVO) liability as it produces or imports gasoline and diesel. It holds separated RINs as inventory or intangibles; practice varies between cost and an inventory-like model. It values a RIN deficit at market. Blending generates RINs. LCFS (California, Oregon, Washington) and cap-and-trade (California-Québec, Washington) add credit and allowance positions, compliance-period obligations and auction purchases.
- *Mapping into FA [I]:*
  - Until units exist, all of this is money-only.
  - With units, `RIN-D4`, `RIN-D5`, `RIN-D6` and so on as balanced noncurrency units would let FA hold certified credit *quantities* per vintage, using the `product` dimension (vintage/D-code) or separate units per D-code.
  - Obligation measurement (RVO per gallon × percentage standards) is FORL-owned.
  - The obligation-versus-held reconciliation becomes a certified quantity TB. That is valuable because RIN fraud and invalid-RIN cases are a known audit risk [D].

**Intermediation (supply and offtake) [D] + [I].**
- *Domain practice [D]:* An intermediator holds title to crude and products in the refinery's tanks, sells crude to the refiner at the inlet flange, and buys products at the outlet. The refiner typically has an obligation to repurchase the inventory at termination. Many refiners account for it as a **financing**: inventory stays on the balance sheet, with an obligation to the intermediator. The determination depends on repurchase terms and control.
- *What this needs [I]:*
  - The FORL hydrocarbon subledger must separate *title* from *accounting ownership*. Barrels titled to the intermediator but recognized by the refiner are a distinct "financed inventory" state.
  - FA holds the money effects: the inventory control, the intermediation obligation (a liability with a party dimension), fees, and the monthly MTM of the obligation where it is indexed to prices (often an embedded derivative [D]).
- *What FA brings [F]:* no derecognition or repurchase law. Bead fa-yugf.91 is the nearest upstream work, and it is framed as research.

**ASC 845 exchanges [D] + [I].**
- *Domain practice [D]:* Refiners swap barrels with each other (location, grade and time exchanges). Exchanges of inventory in the same line of business to facilitate sales are recorded at carrying amount, not fair value. Open exchange balances are receivables or payables *in kind* and are valued at cost (or market, by policy) at period end. Exchange differentials (grade/location fees) are cash.
- *Mapping [I]:* the in-kind balance is a FORL subledger concept (barrels owed by or to partner P, by product and location). FA gets a money-valued "exchange receivable/payable" control with `party` = partner, posted via external-feed summaries. FA's party-qualified native subledger (FA-INV-12.core) can hold the money balance per partner and reconcile it.

**Excise taxes [D] + [I].**
- *Domain practice [D]:* Federal excise on gasoline and diesel is imposed at the terminal rack (position holder), plus state motor-fuel taxes, environmental fees and LUST. Gross versus net presentation of excise in revenue is a policy disclosure.
- *Mapping [I]:*
  - FORL computes the taxes.
  - FA holds the liability with party = taxing authority; `PartyKind::Regulator` exists (`rea.rs:49–58`).
  - A gross-versus-net revenue presentation is a custom-statement line choice.

**Transfer pricing among refining, the logistics MLP and retail [I].**
- *What FA gives [F]:* `intercompany_pairs` on post intents ("each pair names opposite equal base-unit legs in distinct legal entities of this same complete entry", `cli.rs:8623` (wt)). Consolidation in a single book with OWNS edges.
- *Sufficiency [I]:*
  - A refiner with a 60%-owned logistics MLP and a wholly owned retail subsidiary, all USD, fits FA's single-book group model.
  - Intercompany pipeline tariffs, terminalling fees and rack-minus product transfers post as paired legs in one entry.
  - The MLP's NCI flows through the tiered NCI computation.
- *Limits [F]:*
  - "Commit-time matching of declared pairs" is dormant (`invariants.toml:1080–1085`: "No kernel path declares or matches a pair yet"). Pairs are therefore checked only within a complete entry, not across separately posted entries.
  - Consolidation is a read, not posted eliminations (`consolidation.rs:13–20`).
- *Workaround [I]:* make every intercompany transaction a single entry with both legs. That suits FORL, which generates both sides.

---

## 3. Proposed refining domain pack ("forl-acctpack")

This is the analogue of FrankenMining's 17-part pack (mining R4 §8; mining plan §21). It is a set of FORL crates and registries layered over FA. Upstream asks are graded by how much a gap blocks the domain:
- **P0** blocks a credible refining book.
- **P1** forces material workarounds or weakens proofs.
- **P2** is convenience or presentation.

Existing FA beads are named where they cover the ask.

| Part | Content | FA support today | Gap and upstream ask | Sev. |
|---|---|---|---|---|
| **P1 Units and conversions** | `BBL60` (net standard barrels at 60°F, balanced noncurrency, scale 3), `GAL60`, `MT`, `LT` (coke and sulfur), `MMBTU`, `MSCF`, `RIN-D3…D7`, `LCFS-MT`, `CCA` (allowance), `KWH` | 13 units only; table sealed at book creation (README.md:485); conversion laws exist even for non-unit masses (`registries/conversion_laws.toml`: TroyOuncesToGrams, GramsToKilograms) [F] | Add registry rows for hydrocarbon, credit and energy units at genesis (no new verb needed) [I]; `fa unit add` / unit evolution in bead fa-thp (needs SchemaChange kind 14 per its notes) [F] | **P0** |
| **P2 Refining chart template** | Accounts for crude, intermediates, finished products, linefill, catalysts and precious metals, RINs and credits, derivative assets and liabilities, AOCI, intermediation obligation, exchange balances, ARO, ROU/lease liabilities, excise payables; account roles | Chart templates `us-gaap-smb`, `ifrs-sme`, `us-bank-call-report` (`crates/fa-cli/src/templates.rs:23–31`); `fa chart import` [F] | None. FORL ships its own chart as an import file [I]. Optionally an upstream template (P2) | P2 |
| **P3 Dimension scheme** | `cost_center` = process unit (CDU, VDU, FCC, HCU, Coker, Reformer, Alky, HDS, SRU, H2 plant, Utilities, Tank farm); `product` = product family or grade; `region` = PADD/market; `segment` = Refining/Logistics/Retail/Renewables; `project` = turnaround or capital project; `legal_entity` = site entity; `party` = counterparty | 8 fixed kinds + entity + party; hierarchy and validity windows [F] | Site and location (tank/terminal) need a home. Use `department` for site (abuse) or a Custom kind (plan §4.1, not in code; bead fa-ficc) | P1 |
| **P4 Hydrocarbon inventory subledger** | FORL-native: barrels at 60°F with quality, location, title, custody, in-transit, linefill, heels, exchange balances, intermediator title (§4.4) | External feed (FA-INV-12.external-feed live): ≤128 detail rows, ≤32 summary legs, ≤8,192 detail bytes per batch (`external_subledger.rs:35–41`); CLI detail rows carry only entity and party dimensions (`crates/fa-cli/src/external_subledger.rs:80–145`), although the canonical format allows any dimensions [F] | Ask: CLI/JSON detail rows accept the full `dimensions` map (format already supports it) — P1; ask: limits sized for ~1–2K rows or multi-batch summaries — P2 | P1 |
| **P5 Costing engine** | Joint-cost allocation (relative sales value or replacement cost); FIFO/WA pools; annual dollar-value LIFO (pools, index, base-year layers, increments, liquidations, interim estimates); LIFO reserve | Lot laws FIFO/LIFO/WA/SpecificId; `fa dispose`; certified lots; no pools or indices [F] | FORL-owned. Optional ask: LIFO-reserve role and a certified "inventory at basis X" report pairing (P2) | P2 |
| **P6 LCM/NRV** | Quarter-end NRV test by pool; allowance and recovery within the year (US GAAP LIFO uses LCM-market; FIFO/WA use LCNRV per ASU 2015-11 [D]) | Adjusting class; Workpaper evidence; no Contra type (signed contra leaves work, bead fa-8j3g) [F] | Ask: Contra account attribute for presentation — P2 | P2 |
| **P7 Derivatives and hedging** | Position register (futures, swaps, options, physical forwards not NPNS); MTM by curve; designation and documentation; effectiveness; AOCI reclass; fair value hierarchy tags | Adjusting entries; Rate documents currency-only (`fx.rs:49–63`); no Derivative instrument (`rea.rs:99–111`) [F] | Ask: commodity price documents + a quantity revaluation law (P1); `InstrumentKind::Derivative` (P2); OCI statement attribute (P2) | P1 |
| **P8 Environmental credits and obligations** | RVO accrual, RIN inventory (by D-code and vintage), RIN purchases and sales, deficit valuation, LCFS deficits and credits, cap-and-trade allowances and compliance obligation | Money-only today [F] | Units (part of P1); document kinds for EMTS transaction records and CARB LRT/CITSS (P2) | P0 (via units) |
| **P9 PP&E and componentization** | Component register by unit; straight-line by component; capitalized interest; catalysts (capitalize long-life and precious-metal charges, which are often not depreciated [D]); spare parts | `schedule asset create --kind depreciation` straight-line, one Original leg, ≤1,200 periods, no disposal, no re-estimation (verbs.toml `schedule`) [F] | Ask: disposal, re-estimation (prospective life or salvage change) and a stop or re-base on impairment (P1); units-of-production law (P2) | P1 |
| **P10 Turnarounds** | Deferral (capitalize and amortize to the next turnaround) or direct expense per policy [D]; per-unit turnaround cycles (FCC 4–5 years, crude 5–6 years [D]) | `--kind amortization` schedule [F] | Re-estimation (next turnaround moved) needs the P9 ask (P1) | P1 |
| **P11 Impairment and idling** | ASC 360 recoverability, group-level fair value; idling and closure (Benicia-style idling, per deep-research-result §1 [F: local research file]); accelerated depreciation on a closure decision | Nothing [F] | Re-base schedules after a write-down (same as P9 ask) | P1 |
| **P12 AROs and environmental** | ASC 410-20 ARO (often indeterminate settlement date for refineries, so frequently not recognized [D]); ASC 410-30 remediation liabilities; consent-decree reserves | Nothing; Accrue class exists [F] | FORL computes accretion. Ask: an effective-interest schedule kind (P2) | P2 |
| **P13 Leases** | Railcars, barges and charters, tankage, terminal and storage agreements, land; ROU asset and liability; embedded leases in throughput deals | `InstrumentKind::Lease` only [F] | FORL-owned; ask none critical (P2: an effective-interest schedule, shared with P12) | P2 |
| **P14 Intermediation** | Financing-versus-sale determination; obligation remeasurement; fees; title-versus-recognition states | Nothing; bead fa-yugf.91 research on repo-as-sale [F] | FORL-owned; ask: a Lantern detector for "inventory derecognized to a counterparty with a repurchase obligation" (P2) | P2 |
| **P15 Exchanges (ASC 845)** | In-kind exchange balances by partner, product and location; differentials; period-end valuation | AR/AP party subledger (FA-INV-12.core) [F] | FORL-owned | P2 |
| **P16 Excise and fuel taxes** | Federal excise, state motor-fuel, LUST, environmental fees; gross versus net | Party-qualified payables; tax engine an anti-goal [F] | FORL-owned | P2 |
| **P17 Intercompany and transfer pricing** | Tariffs (FERC-regulated pipelines [D]), terminalling, storage, rack-minus transfers, shared services allocation | `intercompany_pairs` within one entry; consolidation read; Allocation laws incl. Tiered and ByUnitsThenValue [F] | Ask: activate `FA-INV-13.declared-pairs` (bead fa-22v5) so cross-entry pairs reconcile (P1); posted eliminations on a consolidation branch (bead fa-76hy) (P2) | P1 |
| **P18 JVs, NCI and equity method** | MLP NCI; pipeline JV equity-method investees; proportionate consolidation not under US GAAP | Tiered NCI live; equity method none; several parents refused [F] | Ask: equity-method one-line support or at least a role pair (P2); multi-parent ownership (P2) | P2 |
| **P19 Segments and statements** | Segment P&L, refining margin statement, LIFO reserve roll-forward, credit roll-forwards | Custom statements with Formula add/subtract (`custom.rs:215–222`); journaled definitions planned (bead fa-qh60) [F] | Ask: surfaced journaled custom statements (fa-qh60) (P1 for disclosure certification) | P1 |
| **P20 Non-GAAP metrics** | Gross refining margin ($ and $/bbl of throughput), margin capture versus benchmark crack, adjusted EBITDA (LIFO/LCM/hedge/RIN adjustments), opex/bbl | None for ratios [F] | FORL-owned by design; ask nothing [I] | — |
| **P21 Close orchestration** | ~20-step monthly close (§4.6) | CloseRun ≤16 tasks; period transitions by command [F] | FORL orchestrates; ask nothing critical | P2 |
| **P22 Evidence kinds and connectors** | BOL, meter ticket, tank gauge or strapping, inspection and quality certificate, pipeline statement, EMTS record, exchange statement, intermediator statement, price assessment (Platts/Argus-like) | 22 kinds incl. Workpaper and Other; only connector `fa-import` (`intake_sources.toml:40`) [F] | Ask: register a `forl` Connector source (P1, because Connector grade is not self-sourced); domain document kinds (P2) | P1 |

**Summary of upstream asks [I]:**
- **P0 (1):** hydrocarbon, credit and energy units available at genesis. The cheapest path is registry rows in `registries/units.toml`. `fa unit add` (fa-thp) is the long-term path.
- **P1 (8):**
  - full dimensions in CLI feed detail;
  - custom dimension kind (fa-ficc);
  - commodity price documents and quantity revaluation;
  - schedule re-estimation, disposal and impairment re-base;
  - cross-entry intercompany pair matching (fa-22v5);
  - journaled custom statements (fa-qh60);
  - a `forl` Connector intake source;
  - (cross-cutting) resident real-book operability (fa-0hs4.6) and incremental posting (fa-rcw1, fa-wo2n).
- **P2 (≈10):** everything else above.

All P1 items except the operability work are either additive registry rows or extensions of existing verbs. They should be pitched that way given the breadth freeze (plan line 2230) [I].

---

## 4. Bridge design: `forl-fa-bridge`

### 4.1 Shape and transport

- **[I] Share the core with FrankenMining.** Build one crate family, e.g. `franken-fa-bridge-core`: transport, idempotency, the slot automaton, the detail-batch encoder, refusal mapping and evidence packaging. Mining's `fmine-fa-bridge` and FORL's `forl-fa-bridge` would add only domain slot kinds and account maps. Neither exists yet [F, §1.3], so the cost of sharing is lowest now. A shared core also removes the digest-format divergence seen in `fmine-gen/src/fa_book.rs` (SHA-256) versus FA's canonical encoding. The detail encoder must produce FA's exact `fa:external-subledger-detail:v1` bytes, verified against `fa subledger verify-feed` in CI.
- **[F] Transport, following mining plan §21.3 and §27.2:**
  - `fad` (resident daemon, holds the writer lease) plus `fa --json` subprocess calls;
  - a signed intent outbox as fallback when `fad` is unreachable (exit 4);
  - agents use `fa-mcp` against drafts only;
  - the embedded `fa::Book` only in a conformance workspace.
- **[I] Why FORL should keep this exactly:**
  - the Rust API is changing (fa-zc5w; the `trial_balance(&cap, …)` change in the dirty tree);
  - `fad` is FA's stated operability fix direction (fa-0hs4.6);
  - the robot envelope and exit codes are the stable contract (plan Appendix D).
- **[I] Pin FA by commit.**
  - Run a nightly contract suite (FA-ACC-style; mining plan §21 defines FA-ACC-01…13) against FA HEAD.
  - Bump the pin only on green. FA is RED, so FORL must not assume semantic stability between pins.
  - Capture and parse every `next_actions` and `fix` field; refusals are a designed interface.

**Book topology [I].**

| Book | Content | Why |
|---|---|---|
| `BK-USD-GAAP` | One multi-entity USD book: RefCo (parent), Site entities (or sites as `department`/custom dimension; see open question Q4), LogisticsMLP (60% via OWNS 6000 bps), RetailCo (100%) | `fa consolidate` handles single-parent tiered NCI in one book; intercompany pairs within one entry work [F] |
| `BK-USD-TAX` | Adjustment-layer book over GAAP (`recon anchor`), reasons `M1-TEMP-DEPRECIATION`, `STAT-RECLASS`, … | Tax depreciation, UNICAP and LIFO differences; closed reason list lacks LIFO/§263A codes (P2 ask) [F] |
| `BK-USD-MGMT` (optional) | Management book with transfer prices at market (e.g. crude transferred at a market index, not cost) and `MGMT-ALLOC` | Margin capture by unit and segment without disturbing GAAP [I] |
| `BK-CAD-GAAP` (only if a Canadian subsidiary is modeled) | Separate functional currency | One functional currency per book (plan §0.4). Cross-book consolidation absent (`consolidation.rs:18–20`), so FORL consolidates the CAD book outside FA. Avoid in v1 [I] |

[I] One large group book collides with FA's O(book) cold post. §4.6 shows why the gym must not post into it at scale.

### 4.2 Posting granularity and Merkle-folded detail

**Rule [I] (mirrors mining G-BULL-5, mining plan line 4729).** FA receives **monthly** summary entries per (book, entity/site, flow family). Daily, batch, ticket, tank and cargo detail stays in FORL. Posting at ticket or tank-gauge level into FA is refused by a bridge guard (`G-FORL-1`).

**Why monthly, quantified [F] + [I].**
- Mining's review bottleneck model is t(n) = 0.118 s + 1.07 ms × n per entry already in the book (mining plan §21.7, line 4704, "FACT-derived" there from FA measurements).
- That model, and FA's evidence policy (independent Human review of each external feed batch, verbs.toml `subledger`), make daily posting infeasible for human review [F: mining plan §21.7 computes ρ = 7.5 for daily versus ≈0.25 for monthly].
- Refining has more flow families than a mine (crude grades, intermediates, finished products, RINs, exchanges, intermediation), so the same conclusion holds more strongly [I].

**Flow families (one external-feed batch each, per site per month) [I]:**
1. crude and feedstock receipts (by grade group, by mode: pipeline, marine, rail, truck);
2. crude and feedstock consumption into the CDU and other units (cost into WIP);
3. intermediate production and transfers (cost allocation across units, joint-cost);
4. finished product production into tankage;
5. product sales and liftings (revenue and relief), by channel (rack, bulk, export, affiliated retail);
6. purchased products and blendstocks (ethanol, biodiesel, components);
7. exchanges (in-kind balances revalued, differentials);
8. intermediation (inlet sales, outlet purchases, obligation movement);
9. RIN, LCFS and allowance flows (generation, separation, purchase, retirement, RVO accrual);
10. utilities and energy (natural gas, power, hydrogen purchased and produced);
11. opex by process unit (cost_center), from payroll/AP feeds;
12. catalysts and chemicals;
13. losses and gains (volume losses, in-transit losses, measurement gains), which in real refineries are a key control metric [D].

**Size check against FA limits [F] + [I].**
- *Limits [F]:* a feed batch holds ≤128 detail rows, ≤32 summary legs and ≤8,192 detail bytes (`external_subledger.rs:35–41`). Rows are `{source_digest:[u8;32], account, side, amount, dimensions}`. source_digest values are "unique, strictly increasing, nonzero". Amounts are positive, with no netting or plug.
- *Row size [I]:* 8,192 B / 128 rows ≈ 64 B per row. A 32-byte digest plus account, side and amount fits. Rows carrying several dimensions will hit the byte limit before the row limit.
- *Typical batches [I]:*
  - receipts: ~10 grade groups × 4 modes × 2 legs ≈ 80 rows;
  - sales: ~15 products × 4 channels ≈ 60 rows × 2 sides ≈ 120 rows;
  - both fit, barely.
- *Overflow rule (mining-style, mining plan §21.3) [I]:* split by `cost_center`, then by `product`, then by `party`, with the slot generation recording the split. Splits are deterministic so retries reproduce the same keys.

**Merkle folding [I].** Each detail row's `source_digest` is the root of FORL's own append-only accumulator over the detail ledger slice it summarizes. A slice is a set of daily movements, for example "all pipeline receipts of WTI-grade group at Site 1 in 2027-03". The slice key is fixed, and roots must be ordered ascending inside the batch to meet FA's strictly-increasing rule [F constraint]; sort rows by digest when building the batch.

The Workpaper that FA requires as reviewed detail (document kind 21, MIME `application/vnd.franken.subledger-detail.v1`, `external_subledger.rs:35–36` [F]) carries the canonical FA detail bytes. FORL separately publishes the slice manifests (row → slice key → leaf count → root) as an attached Workpaper or Spreadsheet document. An auditor can then go from FA's summary leg, through `source_digest`, to FORL's MMR inclusion proof, to the daily movement, to the meter ticket or BOL document. FORL's accumulator should use the same hash as FA (BLAKE3 with domain separation) so the chain is one family of proofs [I].

**Dimensions in feeds [F] + [I].** The canonical detail row supports up to 64 dimensions, but the CLI JSON accepts only `source_digest`, `account`, `side`, `amount`, `entity` and `party` (`crates/fa-cli/src/external_subledger.rs:80–145`). Until the P1 ask lands, there are two options:
- (a) the product/cost-center split lives in *accounts* (sub-leaves per product family), which inflates the chart;
- (b) feeds post to a clearing leaf, followed by a normal `fa post` Reclassification with full dimensions.

Option (b) doubles entries but keeps the chart sane [I]. Recommended: (a) for the few dimensions that matter for statements (product family) and (b) not at all, while pushing the upstream ask.

**Idempotency keys [F] + [I].**
- *Constraint [F]:* FA idempotency keys are limited to 64 bytes (`registries/limits.toml:34`). Mining's grammar `fmine1:<book>:<slot_kind>:<site>:<family|step>:<period>:g<gen>` (mining plan line 4343; example `fmine1:BK-USD-IFRS:extsub:SITE-NV01:ore:2027-03:g0`, 45 bytes) is near the limit.
- *Proposed key [I]:* `forl1:<slot>:<period>:<h>`, where `<h>` is the first 20 base32 characters of BLAKE3("forl1" ‖ book ‖ slot_kind ‖ site ‖ family ‖ split ‖ period ‖ gen). That gives about 40 bytes.
- *Where the full tuple goes [I]:*
  - into the external feed's `batch_key` (≤128 bytes [F]), which "is consumed once" per feed;
  - into FORL's slot table.
- Example: `forl1:extsub:2027-03:K7Q2…` with `batch_key = BK-USD-GAAP/extsub/SITE-TX01/crude-rcpt/cc=*/2027-03/g0`.

**Slot automaton [I]** (adopt mining's verbatim: Planned → Prepared → Imported → Reviewed → Planned@FA → Committed | Refused | Replan | Indeterminate | Drift → Replace or Adjusting). Each transition is driven by an FA exit code:

| Exit | Meaning | Next state |
|---|---|---|
| 0 | ok | Committed |
| 3 | law refusal | Refused (fix in FORL) |
| 6 | conflict / idempotency | Inspect the recorded outcome → Committed or Drift |
| 7 | safety / SoD / period law | Replan (e.g. the period is SoftClosed, so post an Adjusting entry next period or obtain `post_softclosed`) |
| 4, 5 | environment or foundation failure | Indeterminate → retry via outbox |
| 8 | verification failure | Halt and page |

### 4.3 Evidence grading and principals

- **[F] Evidence rules.**
  - AgentUpload and Generated documents are self-sourced (`evidence_policy.toml:127–137`).
  - An Agent principal cannot write to trunk (FA-REF-013).
  - SoD requires a different Human approver.
  - The README status notes the "token-less embedded owner asserts principals", so SoD binds asserted names (the V19 caveat in the plan).
- **[I] Evidence triple per posting (mining §21):** (1) the FA detail Workpaper; (2) at least one non-self-sourced document; (3) a Human `Reviewed` attestation (`fa attest review`).
- **[I] Candidates for the non-self-sourced document:**
  - real deployments: pipeline monthly statements, inspection certificates and intermediator statements;
  - gym: simulated counterparties sign their documents with their own keys, registered as a `forl-sim` Connector source.
- **[I] Connector registration is the P1 ask.** Without it, every gym document is HumanUpload or AgentUpload. That is acceptable for scratch books but weakens Lantern's `jet.self_sourced_evidence` signal, which becomes noise.

### 4.4 The hydrocarbon inventory subledger (FORL-native)

[I] This is FORL's most important accounting-adjacent data structure. FA sees only its money (and, after P0, its quantity) summaries.

**Record (one movement or balance cell) [I]:**

| Field | Notes |
|---|---|
| `qty_nsv_60F` | Net standard volume in barrels at 60°F, exact integer milli-barrels. Derived from gross observed volume, observed temperature, API gravity and BS&W using API MPMS Ch. 11.1 volume correction factors [D]. Keep GOV, GSV, temperature and the VCF table edition for audit |
| `mass_mt` | For coke, sulfur, asphalt and LPG where mass is the trading basis |
| `quality` | API gravity, sulfur wt%, TAN, metals, RVP, octane, cetane, cloud point, etc. as a typed vector. Quality drives NRV (off-spec) and exchange grade differentials |
| `location` | Tank (with strapping table version), unit inventory, pipeline linefill (shipper-owned barrels in third-party lines), marine vessel, railcar, terminal, customer site |
| `custody_state` | In-tank, in-transit (with Incoterm and title-transfer point), in-process (unit holdup), linefill (noncurrent by policy), heel/unpumpable (often PP&E-like) [D] |
| `title_holder` | Refiner, intermediator, exchange partner, consignor, customer |
| `recognized_by` | Who recognizes it on its balance sheet. Under intermediation-as-financing, title = intermediator but recognized = refiner |
| `exchange_position` | Partner, product, location, owed-to or owed-by, in-kind quantity |
| `cost_layer` | Pool id, FIFO/WA cost, LIFO layer (base-year or increment year), joint-cost allocation version |
| `valuation` | Cost, NRV, market, LIFO basis; each with its source price-document digest |
| `provenance` | Ticket, BOL, gauge, meter proving and lab certificate document digests; MMR leaf index |

**Control equations FORL must prove before each monthly post [I]:**
1. **Physical balance per site:** opening + receipts − shipments ± transfers − consumption + production ± gains/losses = closing, by product, at 60°F. Gains and losses are explicit and bounded; unexplained loss above tolerance blocks the post.
2. **Title balance:** Σ over custody states of title barrels = refiner-titled + intermediator-titled + exchange-owed.
3. **Recognition balance:** recognized barrels × cost layers = the FA inventory control (FIFO/WA basis), to the cent.
4. **LIFO basis:** FIFO/WA control − LIFO reserve leaf = LIFO inventory, where LIFO is in use.
5. **Quantity TB (after P0):** the FA quantity TB per inventory account (`fa tb --certify` over BBL60 legs) equals FORL recognized barrels.

**Quantity in FA: two postures [I].**
- **Interim (now):** money-only legs. The barrel totals per slot go into the Workpaper and into Statistical-type memo accounts (`AccountType::Statistical` exists, `account.rs:6–29` [F]). There is no barrel unit, so a Statistical leg cannot be in barrels either. FA's single-sided units are HOUR and EACH only (`units.toml:111, 120` [F]).
  - Using EACH to count barrels (or SHARE as a balanced noncurrency stand-in) is possible.
  - **Not recommended**, because it makes the quantity certificates semantically wrong and cannot be migrated: units are immutable (plan §4.4).
- **Target (after P0):**
  - inventory leaves become AnyUnit accounts with BBL60 lots (FA lot law WA or FIFO, per product pool) as a certified mirror;
  - throughput (crude run, product make) is recorded as Statistical BBL60 legs on per-unit throughput accounts. That gives certified denominators for $/bbl metrics (§4.5).

### 4.5 Margin waterfall reconciliation to the GL

[I] FORL's commercial and finance agents will reason about margins: realized margin versus benchmark crack, margin capture and $/bbl opex. FA cannot compute ratios [F: Canon nodes have no Div; custom statements only add and subtract]. FA's value is that **every numerator and denominator in the waterfall can be a certified FA number**, with a FORL-computed residual that is explained, never plugged.

**Waterfall structure (per site, per month) [I] + [D]:**

```
Benchmark crack (e.g. Gulf Coast 3-2-1 vs WTI)           ← price documents, FORL
  ± crude differential (actual slate vs marker)           ← FORL physical × prices
  ± product slate and quality effects (coke, LPG, asphalt, giveaway)
  ± secondary products and byproduct credits
  ± location/freight basis
  = Theoretical realized margin (FORL model)
  − Purchased energy, hydrogen, catalysts & chemicals (variable opex)
  ± RIN/LCFS/carbon compliance cost (RVO × price)
  ± Inventory effects: LIFO vs FIFO timing, LIFO liquidation, LCM/NRV
  ± Derivative gains/losses (realized and MTM; designated vs economic)
  ± Volume gains/losses
  = Gross margin on GAAP basis                            ← FA: certified custom statement line
  − Cash operating expenses (fixed)                       ← FA: certified, by cost_center
  − D&A, turnaround amortization                          ← FA: certified
  = Segment operating income                              ← FA: certified
Adjusted EBITDA = OI + D&A ± LIFO/LCM ± unrealized hedge MTM ± RIN MTM ± special items  ← FORL non-GAAP, each item an FA account set
Throughput (bbl)                                          ← FA Statistical BBL60 legs (after P0), else FORL Workpaper
```

**Reconciliation contract [I]:**
- **FA side.** A journaled custom statement `forl:refining-margin` (bead fa-qh60 surfaces journaled custom definitions; library support exists in `crates/fa-statements/src/custom.rs` [F]):
  - lines are AccountSetExprs over the refining chart, plus Formula add/subtract lines;
  - the statement includes a `check_line` that must name a Formula line (`custom.rs:381–384` [F]);
  - it is certified per period (`fa:custom-statement-report:v1`, `crates/fa/src/custom_statement.rs:19` [F]).
- **FORL side.**
  - The waterfall object cites (statement certificate digest, line code) for every GAAP-basis line.
  - FORL-model lines cite FORL artifacts.
  - The residual between "theoretical realized margin minus variable items" and "FA gross margin" must be fully decomposed into named bridge items.
  - Unexplained residual > tolerance (e.g. $0.05/bbl) is a finding, not a plug.
- **Non-GAAP adjustments.** Each is defined as an FA account set, so adjusted EBITDA is reproducible from the certified TB. An auditor or agent can `fa replay` the certificate.
- **Denominators.** Before P0, throughput comes from FORL Workpapers attached to the posting, so the denominator is evidenced but not certified as a balance. After P0, it is a certified Statistical TB line.

This also gives the gym a **reward-hacking guard [I]**. An agent's reported margin capture can be recomputed from certified FA numbers. A FORL-model number that disagrees with FA beyond tolerance invalidates the episode's financial score.

### 4.6 Close orchestration (monthly) [I]

FORL's close DAG calls FA per step. FA's CloseRun covers only the bounded final tasks (≤16 tasks of fixed kinds [F]).

1. Physical cutoff and volume reconciliation (§4.4 equations 1–2) — FORL
2. Price documents fixed for the period (assessments, curves) — FORL → FA documents
3. Flow-family feeds 1–13 (§4.2) — `fa subledger feed` + `fa attest review`
4. Joint-cost allocation and transfer to finished goods — feed 3
5. Opex feeds (AP/payroll) — party subledgers; `fa invoice` or `fa post`
6. Depreciation and turnaround amortization — `fa depreciate` / `fa amortize` (explicit per period, no automatic ticks [F])
7. ARO accretion, lease amortization (FORL-computed) — Adjusting
8. Derivative MTM and hedge OCI (FORL) — Adjusting with Workpaper
9. RIN/LCFS/allowance obligation and valuation — Adjusting
10. Exchanges and intermediation revaluation — Adjusting
11. NRV/LCM test (quarter) — Adjusting
12. LIFO interim estimate (quarter) or annual LIFO computation (year) — Adjusting
13. Intercompany tariffs and fees — single paired entries
14. Accruals and explicit reversals (`fa reverse`, not scheduled auto-reverse; §4.7)
15. FX (if any) — `fa fx revalue`
16. Excise and tax payables true-up
17. Period soft-close — `fa period soft-close`
18. Certified TB, custom statements, margin waterfall reconciliation — `fa tb --certify`, statement certify
19. Consolidation read and NCI — `fa consolidate`
20. CloseRun (certificate, transition, year-end verification) and `.fab` bundle — `fa close start/run`, `fa bundle produce`

### 4.7 Gym: accelerated simulated years

This is the section where FA's present limits bite hardest.

**Measured FA costs [F]:**

| Source | Measurement |
|---|---|
| fa-rcw1 (in_progress) | Each post replays the whole history, so cold post is O(book) and building a book is O(N²). 2,400 legs 33.6 s; 4,800 legs 87.9 s; 9,600 legs 260.1 s; ≈10 µs per entry-in-book per post. "A 10M-leg book by posting is infeasible (~10⁸ s)" |
| fa-wo2n (open, substrate) | `write_ordered` re-prepares the staged prefix: t ≈ 94 µs × m² per batch (m=100 → 1.05 s; m=256 → 6.2 s); FA-BENCH-02 ≈53 entries/s against a ≥20,000/s target (plan §17, line 1143ff). A partial upstream incremental path at 6c2b68c8 has not been adopted |
| fa-q7vt (in_progress) | At 2,000 entries: cold `fa post` 2.8 s (0.19 s empty); `entry show` 1.8 s; `procedure run jet.self_sourced_evidence` 18.2 s; a 2,000-member batch did not finish in 30 min; 100-member chunks 12–17.5 s; the debug opt-level fix halved constants (100-member batch 4.1 → 1.7 s; single post on a 500-entry book 489 → 213 ms) |
| `crates/fa-bench/src/lib.rs:2430–2600` | Warm (resident) post, reserve, resolve, period_transition, document_add, checkpoint and fold_per_entry are **scale-invariant in counted reads** from 1k to 10k entries; cold post, verify_per_cell and query_procedure still grow with the book |
| `evidence/public_spend/house-2026-q2-cao-native-2026-11-04.json` | A real public-data book: 352 entries / 7,710 legs natively built in 195.9 s (≈0.56 s per entry) |
| `evidence/public_spend/hmrc-2025-03-source-bound-native-2026-11-03.json` | 127 entries / 2,860 legs in 38.4 s (≈0.30 s per entry) |
| Plan §20.1 StormyJay refresh (line 2178) | Single posts 118 → 439 ms over 300 posts; `verify book` 15 s at 324 entries |
| `registries/slo.toml` | No activated SLO |

[I] Counted-read invariance is not a wall-clock guarantee. No resident wall-clock baseline is published.

**Gym volume [I].**
- One refinery-month under §4.2 has about 13 flow-family feeds, about 15 close Adjusting/period entries, about 10 opex and intercompany entries, and the close controls: roughly **40–60 entries/month**, about **600/year per site**.
- A 4-refinery company with an MLP and retail is about 3,000 entries per simulated year, with about 60–100 legs each.

**Projection [I]:**
- **Cold posting via the CLI** (fa-rcw1 constant, ~10 µs × entries-in-book per post; plus legs effect): building a 3,000-entry year costs Σ ≈ 5 µs × N² ≈ 45 s of replay at minimum. The public-spend evidence (0.3–0.56 s per entry at a few hundred entries) suggests 15–30 minutes per simulated year. Ten years is hours.
- **Resident via `fad`:** if the warm path's counted-read invariance translates to wall-clock, the per-post cost is roughly flat at the 0.1–0.4 s scale (StormyJay 118–439 ms; 213 ms at 500 entries after the opt fix). That is about 5–20 minutes per simulated company-year.
- **Batching:** m ≈ 20–50 members per batch keeps the substrate's 94 µs × m² staging term at 38–235 ms. m > 100 is counterproductive until fa-wo2n is fixed.
- **Verification and Lantern procedures** grow with the book (`verify book` 15 s at 324 entries; a procedure 18.2 s at 2,000 entries). Run them at episode end, not per step.

**Conclusion [I].** Even optimistically, FA throughput is about 10–100 simulated company-years per machine-day. A gym that wants thousands of episodes × multiple years needs FA **out of the inner loop**:
1. **FORL shadow ledger.** An in-process, deterministic double-entry ledger in FORL that implements the bridge's posting semantics: the same accounts, classes, idempotency keys and summary feeds. The gym runs on it at full speed.
2. **Certification sampling.** At episode end, or for 1-in-K sampled episodes, plus every leaderboard or "graded" episode, FORL replays the episode's posting outbox into a *fresh scratch FA book* through `fad` and compares:
   - the FA certified TB and statements against the shadow ledger, which must match to the cent;
   - the `.fab` bundle, verified by `fa-verify`.
   A mismatch is a FORL bug or an FA refusal the shadow ledger failed to predict, and either is valuable.
3. **Refusal prediction.** The shadow ledger must model the FA refusals that matter: period law (class × state), required dimensions, unit policy, balance per entity, SoD and evidence minimums. That prevents policies that work in the shadow but fail in FA. The shadow refusal model is versioned against the FA pin and tested by the contract suite.
4. **Fresh book per certified episode.** O(book) means books should stay small: one simulated year or one episode per book, with opening balances carried by a migration/opening entry. FA has `FinalizeMigration` and `AbandonMigration` intents (`registries/intents.toml` [F]). Never run a decade-long continuous book in the gym until fa-rcw1 and fa-0hs4.6 land.

**Simulated time [F] + [I].**
- *What FA does [F]:*
  - Periods transition by command and are dated to their first or last day (verbs.toml `period`: "The period dates the control: open on its first day, every other transition on its last day"), so a simulated 2031 period can be opened and closed at any wall-clock time.
  - Scheduled reversals mint "at the later of … (a) the first tick whose civil date … is on or after `reverse_on` … (b) the `Open` transition of the period", and "both moments take time only from a corroborated committed tick" (`crates/fa-journal/src/schedule.rs:1–40`).
  - Ticks come from TimeEvidence. Only source 0 (`DaemonClock`) is supported; any other source grades `unsupported_source` (`crates/fa-time/src/instant.rs:209, 236–240`).
  - `fad`'s tests use asupersync's `LabRuntime` with auto-advance (`crates/fad/src/lab_tests.rs:1112–1126`), but that is a test harness, not a product posture.
- *Consequence [I]:* any FA feature that waits for time — scheduled auto-reversal, recurring entries and timed sweeps — will not fire at accelerated simulated dates until real UTC reaches them.
- *Rule [I]:* the bridge and the shadow ledger never use FA auto-reverse or recurring schedules. All reversals are explicit `fa reverse` entries, and all depreciation and amortization runs are explicit per-period `fa depreciate`/`amortize` calls, which already have "no automatic execution" [F].
- *Upstream ask (P2):* a declared "simulation clock" TimeEvidence source for scratch books only, explicitly graded as non-attesting.

**Principals in the gym [I].**
- Agents act as Agent profile principals and work in drafts (FA-REF-013 [F]).
- Promotion to trunk needs a principal holding `approve` who is not the draft's owner [F: verbs.toml `post`, "nothing reaches trunk until a principal holding approve who is not the draft's owner runs fa draft promote"].
- The gym therefore needs simulated Human Controller and Approver principals, run by the environment, not by the agent under evaluation, so that SoD tests are meaningful.
- Every gym book must be labeled as simulated, and simulated principals must never exist in a real book. This matters because, per the README status, the token-less embedded owner asserts principal names [F].

---

## 5. Risks and open questions

### 5.1 Risks

| # | Risk | L | I | Mitigation [I] |
|---|---|---|---|---|
| R1 | FA performance never reaches gym-adjacent scale (fa-rcw1/fa-wo2n persist; no SLO activates) | M | H | Shadow ledger + sampled certification (§4.7); a KILL-style trigger like mining KILL-1 (mining plan line 4400): if by FORL month 9 a resident `fad` cannot post a 3,000-entry simulated year in under 10 minutes, demote FA to "periodic export target" for real-book mode only |
| R2 | FA stays RED; semantics shift between pins | H | M | Commit pin + nightly contract suite; bridge maps refusals by code, not by message text; record the FA pin in every certified episode |
| R3 | Units never become addable; P0 ask stalls behind the breadth freeze (plan line 2230) | M | H | Pitch as genesis registry rows (no verb); meanwhile money-only legs with quantities in Workpapers; never use SHARE/EACH stand-ins in durable books |
| R4 | Detail-format divergence (as in fmine-gen's SHA-256 ledger) | M | M | Shared bridge core; golden-vector tests against `fa subledger verify-feed` |
| R5 | FA's perpetual LIFO is mistaken for refiners' LIFO by agents or developers | M | H | Pack documentation; Lantern-style FORL check that LIFO-basis numbers come only from the FORL engine; do not set FA lot policy LIFO on refining inventory accounts |
| R6 | Commodity MTM posted as Adjusting loses Revaluation's dictated-leg guarantees | H | M | FORL-side derivative register with its own invariants; P1 upstream ask |
| R7 | External-feed limits (128 rows, 8 KiB) force splitting that fragments review | M | M | Deterministic split rules; ask for larger limits only if real counts exceed them |
| R8 | Human review becomes a bottleneck in real-book mode (≈13 feeds × sites × months, each independently reviewed) | M | M | Monthly granularity; batch review UX; consider Connector-grade sources to reduce the reviews required by policy |
| R9 | Simulated principals or documents leak into real books | L | H | Book-level `simulated` flag in FORL; separate keys; refuse to bridge from sim to non-sim books |
| R10 | Consolidation needs outgrow FA (CAD subsidiary, JV multi-parent, posted eliminations) | M | M | Keep v1 to a USD single-book group; FORL-side consolidation for anything else |
| R11 | FA API churn breaks an embedded conformance harness | H | L | Embedded only in a conformance workspace (mining §27.2); production via subprocess |

### 5.2 Open questions

1. **Q1. LIFO policy for simulated companies.** Do FORL's simulated refiners use LIFO (as many US refiners do [D]) or FIFO? LIFO dominates the reported margin dynamics in price swings, but needs the full FORL dollar-value engine. Recommendation [I]: support both from v1, because LIFO versus FIFO is itself a learning target in the gym.
2. **Q2. Turnaround policy.** Deferral versus expense, selectable per company [D: both methods exist in practice]. Deferral needs schedule re-estimation (P1) to be realistic.
3. **Q3. Where does joint-cost allocation live, and what is the allocation basis?** It is FORL-owned [I], but the method (relative sales value versus replacement cost) changes per-product margins and must be a versioned, reviewed policy.
4. **Q4. Sites: legal entities or a dimension?** One entity per site gives per-site balance-law guarantees and NCI flexibility, but more entities means more legs (every leg names an entity in a multi-entity book [F: verbs.toml `post`]). A `department`-as-site mapping is cheaper but semantically abusive. A Custom dimension (P1) would resolve it.
5. **Q5. Does a period need to be "Open" relative to wall-clock for Original posts with future effective dates?** Verbs say transitions are by command [F]. It has not been verified whether admission consults TimeEvidence for effective dates beyond the latest tick. **Must test** with a scratch book before committing to the gym design.
6. **Q6. Quantity legs: AnyUnit inventory accounts with BBL60 lots, or money-only accounts plus Statistical throughput accounts?** The first gives certified quantity TBs. The second avoids lot-relief overhead. Recommendation [I]: Statistical throughput first (cheap, high value for $/bbl), quantity lots later.
7. **Q7. Should FORL and FrankenMining co-own the bridge core and upstream asks?** Recommended [I], but this requires cross-project agreement on transport, key grammar and slot automaton details. Mining's `fmine1:` grammar exceeds FA's 64-byte key limit only for long site or family codes, so the shared core should hash.
8. **Q8. Intermediation and exchange accounting depend on contract terms.** The gym needs a contract model rich enough to drive financing-versus-sale and exchange valuation. Who owns that model: FORL commercial or the accounting pack?
9. **Q9. Fair-value hierarchy and hedge documentation.** Are they in scope for v1 disclosures? They are presentation-heavy and FA offers nothing; defer unless a "CFO agent" task needs them.
10. **Q10. Real-book ambition.** Will FORL ever post a real refiner's book? If yes, V38 real-book operability (NOT_STARTED [F]) and fa-0hs4.6 become FORL-critical-path dependencies, and Connector-grade evidence is mandatory.

---

## Appendix A: key citations (FA @86f817fa)

| Claim | Citation |
|---|---|
| Verdict RED | README.md:15 (wt); plan §20.1 line 1287 |
| Breadth freeze | plan line 2230 |
| Units sealed at creation; 13 units | README.md:485 (wt); `registries/units.toml:15–120` |
| Lot laws (LIFO refused for IFRS; WA pooled) | `registries/lot_laws.toml:18–52` |
| External feed limits and format | `crates/fa-journal/src/external_subledger.rs:35–41` |
| CLI feed rows: entity/party only | `crates/fa-cli/src/external_subledger.rs:80–145` |
| Dimension kinds (8, no Custom) | `crates/fa-model/src/ids.rs:444` |
| Event / Instrument / Party kinds | `crates/fa-model/src/rea.rs:707–716, 99–111, 49–58` |
| Account types (no OCI/Contra) | `crates/fa-model/src/account.rs:6–29` |
| Asset schedules straight-line, no re-estimation | `crates/fa-model/src/asset_cost.rs:1–60`; verbs.toml `schedule` |
| Canon IR: no division | `crates/fa-canon/src/ir.rs` (Node enum) |
| FX rate must name a currency | `crates/fa/src/fx.rs:49–63` |
| Consolidation scope and refusals | `crates/fa/src/consolidation.rs:1–20, 219–232, 341–362, 420–423` |
| Book-to-book reason codes (9) | `crates/fa-statements/src/concordat.rs:43–64` |
| Custom statement Formula add/subtract only | `crates/fa-statements/src/custom.rs:215–222, 381–384` |
| Intercompany pairs within an entry | `crates/fa-cli/src/cli.rs:4236, 8622–8623` (wt) |
| Declared-pairs dormant | `registries/invariants.toml:1080–1085` |
| FA-INV-12 core and external-feed live | `registries/invariants.toml:1040–1062` |
| Scheduled reversal needs corroborated ticks | `crates/fa-journal/src/schedule.rs:1–40` |
| Only DaemonClock time source | `crates/fa-time/src/instant.rs:209, 236–240` |
| Warm-path counted-read invariance | `crates/fa-bench/src/lib.rs:2430–2600` |
| Idempotency key ≤64 B; batch ≤8,190 entries | `registries/limits.toml:34, 100` |
| SLOs inactive | `registries/slo.toml:18–23` |
| Profiles | `registries/capability_caveats.toml:339–423` |
| Evidence grades | `registries/evidence_policy.toml:122–137` |
| Intake connectors | `registries/intake_sources.toml:40` |
| Perf beads | fa-rcw1, fa-wo2n, fa-q7vt, fa-0hs4.6 (`.beads/issues.jsonl`) |
| Real-data throughput | `evidence/public_spend/house-2026-q2-cao-native-2026-11-04.json`; `…/hmrc-2025-03-source-bound-native-2026-11-03.json` |
| Mining bridge design | FM plan §21 (4260–4750), key grammar 4343, KILL-1 4400, review math 4704, G-BULL-5 4729; §27.2 (6247–6258) |
| Mining bridge unbuilt / digest mismatch | FM `registries/loc_budget.toml:442`; `crates/fmine-verify/CONTRACT.md:69`; `crates/fmine-gen/src/fa_book.rs:12, 161, 270` |
