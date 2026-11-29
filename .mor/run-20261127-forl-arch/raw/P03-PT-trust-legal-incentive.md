RESULT_STATUS: MATERIAL_INCREMENT

# P03-PT-trust-legal-incentive — who must trust FORL outputs, at what bar; legal, antitrust and incentive limits

Run `20261127-forl-arch` · Operator: perspective-taking + legal/normative + game-theoretic, one bounded pass ·
2026-11-27 · Read-only. Not legal advice.

**Source tags.**
- **[V]**: primary rule text read this session.
- **[S]**: agency release, docket or law-firm/academic summary read this session.
- **[U]**: not verified, or status unknown.
- Internal evidence uses MOR_CASE `E###`/`U##`. Web sources were accessed 2026-11-27. URLs are at the end.

## WHAT I CHECKED

**Internal.**
- MOR_CASE (all).
- DR regulation § (lines 377–421), AI § (556–602) and antitrust mentions (235, 390).
- Mining plan: §6.1 planes, §23.6 KPI price list and M-HELM-8, §30.4 agent model, §31.1 MNPI walls and INV-007 taint
  lattice, §31.2 venture walls, §31.3 HumanAuthorityToken.
- FA plan §14.3 SoD:
  - the agent template is draft-only;
  - a human must approve agent work above a ceiling;
  - an approver agent never shares a model family with the preparer;
  - line 217 treats SOX as design targets, not legal claims.
- R4 §6.2–6.6 (suite gym contract).
- R2:1236, mining's inference that refining has "antitrust limits on sharing margins".
- Not read: `planning/brenner/analyses/` and `.mor/run-*/raw/`.

**Primary text [V].**
- 29 CFR 1910.119: (c), (d)(2)(i)(D), (e)(4), (f)(1)(ii), (f)(3), (i)(2), (j)(4)–(5), (l)(1)–(3), (m)(3), (o)(1)–(2).
- 40 CFR 68.15, 68.185.
- 40 CFR 70.2, 70.5(d), 70.6(a)(3)(iii), (c)(1), (c)(5).
- 40 CFR 80.1427, 80.1451, 80.1464, 80.1473, 1090.1800.
- 40 CFR 63.658; 60.103a.
- 42 U.S.C. 7413(c)(2), (h).
- 8 CCR 5189.1(q)(5), (s), (t).
- 17 CFR 240.13a-14, 240.13a-15(f), 229.308.
- 16 CFR 317.3; 17 CFR 180.1; 18 CFR Part 1c (section list).
- Criminal Code ss. 217.1, 22.2; Competition Act s. 45.
- The December 2024 DOJ/FTC withdrawal statement (PDF).
- The DOJ RealPage press release of 2025-11-24.

**Summaries [S].**
- EPA RMP rollback proposal (2026-02-24).
- Cal/OSHA amendment notice (January 2026).
- CFTC Letter 24-17; the 2020 position-limits rule; CME Rule 576.
- FTC withdrawal of 2023-07-14; DOJ/FTC inquiry of 2026-02-23.
- RealPage Tunney filings; *Gibson v. Cendyn*; California AB 325.
- Competition Bureau algorithmic-pricing papers; Competition Act s. 90.1 amendments.
- CSA Z767:24, SOR/2019-51, SOR/2022-140, NI 52-109, CARB LCFS 2025 amendments.
- XCL/Verdun gun-jumping penalty; CSB on BP Texas City; API RP 754 guide.
- Calvano et al. 2020; Assad et al. 2024; Fish et al.
- PBF 10-K (J. Aron intermediation); Enbridge verification tariff.

**Not verified [U].**
- Whether these are final or issued by 2026-11-27: the RMP rollback, the Cal/OSHA amendments, the Colorado AI Act, and
  new DOJ/FTC guidance.
- Energy spot-month figures and 17 CFR 150.4 aggregation.
- Lender covenants.
- Provincial OH&S texts and CSA Z767 incorporation.
- LCFS verification scope for refiners.
- OSHA MOC interpretations.
- Recalled, not fetched: Holmström–Milgrom 1991; Gneiting–Raftery 2007; *Marchand v. Barnhill*; IEC 61511.

## 0. Bottom line

1. **Law splits decisions into three bands, not mining's single never-actuate line.**
   - **A. Independent safety layers.** SIS, interlocks, relief and safe limits: no agent path (E080, DR:600, E040).
   - **B. Certification and signature acts.** Rule text assigns these to a named human role; some roles must act
     personally (P03-c01).
   - **C. Commercial decisions.** Trades, hedges in limits, nominations, blends, schedules, single-tenant pricing. No
     rule found requires a human decision-maker. Conduct rules and corporate authorization bound them (P03-c04).
   - "End to end autonomously" (E002) is legally possible in Band C, under named accountability. It is impossible for
     Band B acts. → a typed **decision-class registry** with graded delegability (P03-c05).
2. **Certification is "after reasonable inquiry", and omissions are crimes** (70.5(d); CAA §113(c)(2)). Reliance on
   agent drafts is prudent only with an omission-proof **certification pack** (P03-c03).
3. **Antitrust becomes architecture once one FORL serves two or more competing refiners.**
   - US agencies withdrew safe harbours, citing "artificial intelligence, algorithmic pricing models".
   - The RealPage decree bars runtime use of rivals' nonpublic data, and requires nonpublic training data to be aged
     at least 12 months.
   - California AB 325 targets common pricing algorithms.
   - → tenant taint walls in S0 before any multi-tenant feature (P03-c06).
4. **A multi-agent market gym with own-profit rewards should be expected to learn tacit collusion** (Calvano; Fish;
   Assad gasoline evidence). → collusion diagnostics plus `deployable=false` (P03-c07).
5. **Margin-scored agents game finite horizons** (deferral, limit-running, misreporting, RIN games). Countermeasures:
   - verdicts, not prices, for compliance;
   - a terminal mark of hidden asset condition;
   - a random horizon;
   - report-vs-truth scoring;
   - proper scoring of risk forecasts (P03-c08 to P03-c10).
6. **The gym itself has negligible legal exposure** (checked, P03-c17). What the law changes now is the costly-to-change
   formats: effect and token types, tenancy and taint, scorecard verdict columns, jurisdiction packs.

## 1. Actor × evidence-bar table

| Actor | Documented duty | Must see to rely | Reliance unlawful or imprudent when | Design hook |
|---|---|---|---|---|
| **Operator in charge** | Procedures with operating limits, consequences of deviation, and steps to avoid deviation (PSM (f)(1)(ii) [V]). California: the operator in charge may shut down on a process-safety hazard; all employees may refuse unsafe tasks and recommend shutdown (5189.1(q)(5)(A) [V]). | Advice inside the documented safe upper/lower limits ((d)(2)(i)(D) [V]); sample age and knowledge state per input. | Advice outside the safe limits or the procedure; any path that overrides or penalizes stop-work. | No write path to L0–L2 (E025). In the gym, operator authority cannot be overridden. |
| **MOC approver / PHA team / PSSR** | MOC procedures address technical basis, safety impact, procedure changes, time and "authorization requirements" ((l)(2) [V]). Affected employees trained before start-up ((l)(3)). PHA by a team "with expertise in engineering and process operations" ((e)(4)). PSSR ((i)(2)). | Model validity boxes (E026, E045); assumptions; unmodelled effects; evidence class per number (E023). | A model used out of validity; agent analysis treated as the PHA (the rule says person-staffed team). | MOC package is a *prepared* effect (P03-c02). |
| **PSM auditor / investigator** | Audit "conducted by at least one person knowledgeable in the process"; the employer certifies every 3 years ((o)(1)–(2)). Investigation team with a knowledgeable person ((m)(3)) [V]. | Replayable, immutable evidence. | Software as sole auditor or investigator. | FA-style bundles (E042). |
| **Refinery manager (California)** | MOOC before staff cuts, lower classification levels, shift changes, or responsibility increases ≥15% lasting more than 90 days. Employee participation required; manager or designee **certifies** ((t)(2), (t)(5)). Human-factors analysis covers staffing, human-machine interface and fatigue ((s)(4)) [V]. Amendments pending [S/U]. | Task reallocation; human-factors analysis of the agent interface; agent-outage fallback staffing. | Agents substituted for staff without a MOOC. | Promotion workflow emits a MOOC/HF package (P03-c12). |
| **RMP qualified person / signer** | "A qualified person or position" holds overall responsibility; names and positions documented (68.15(b)–(c)). One certification after reasonable inquiry (68.185) [V]. 2024 SCCAP rollback proposed 2026-02-24 [S]; final [U]. | Certification pack. | Certifying data of unknown completeness. | Versioned jurisdiction pack. |
| **Title V responsible official** | Corporate officer or "duly authorized representative" responsible for facility operation (70.2). Certifies "based on information and belief formed after reasonable inquiry" (70.5(d)). Semiannual reports flag deviations; deviations reported promptly with cause and corrective action; annual certification by permit term and method (70.6) [V]. Knowing false statements or omissions are criminal; "operator" includes senior management (7413(c)(2), (h)) [V]. | Per-term data lineage; deviation *completeness* (what was searched and not found); model-filled gaps flagged. | Omissions are undetectable; modelled values presented as measured. | Certification pack; refusal on `Unknown`/`Stale` (P03-c03). |
| **NSPS Ja / MACT CC staff** | Flare management plan; root-cause analysis when SO₂ exceeds 227 kg in 24 h or flow exceeds baseline by more than 500,000 scf; 45-day analysis and 45-day corrective action (60.103a). Benzene fenceline: 14-day samples; 9 µg/m³ action level; RCA started within 5 days (63.658) [V]. | Trigger detection; baseline provenance; Δc lineage. | A missed trigger; reading the action level as a violation (it is not one; DR:384). | Deadline obligations, as gym timers. |
| **RFS responsible corporate officer and attest auditor** | Reports signed "by the owner or a responsible corporate officer" (80.1451). Attest: volumes vs inventory reconciliation, recomputed RVOs, RIN samples traced to contracts; due June 1 (80.1464). The auditor is an IIA internal auditor or an independent CPA, EPA-registered (1090.1800) [V]. | QAP status per RIN lot; ledger consistent with EMTS; reproducible RVO. FA has no RIN unit (E040). | Invalid RINs used without the 80.1473 defense [V]. | RIN subledger (P03-c10). |
| **LCFS / CFR verifier** | CARB 2025 amendments (in force 2025-07-01) with third-party verification and conflict-of-interest rules [S]; refiner scope [U]. CFR reports verified by an accredited body per ISO 14064-3; 10-year retention (SOR/2022-140 s. 131ff) [S]. | Lineage down to the materiality threshold. | Unverifiable model-derived carbon-intensity inputs. | Verifier capability profile. |
| **CEO/CFO (SOX; NI 52-109)** | Personal certifications; "may not have the certification signed on his or her behalf pursuant to a power of attorney" (13a-14(c)). ICFR covers transaction records and "expenditures ... only in accordance with authorizations of management and directors" (13a-15(f)). Material ICFR changes disclosed (Item 308(c)) [V]. Canada: CEO/CFO personally certify (NI 52-109) [S]. | Agent transactions inside ICFR: DoA ceilings, SoD, ITGCs over the agent (access, change, model pinning). | Certifying across an untested agent-driven ICFR change. | DoA matrix as data; FA SoD (P03-c13). |
| **Lender / intermediary** | Contract. J. Aron holds title to products in tanks; the refiner repurchases at termination (PBF 10-K [S]). Covenants [U]. | Inventory reconciled to custody tickets; title split. | Owned and intermediated barrels mixed. | Title dimension on inventory. |
| **Acquirer** | No pre-closing control of the target. The FTC's record gun-jumping penalty against XCL/Verdun/EP (about $5.6M, Jan 2025) concerned the acquirer halting the target's drilling [S]. Diligence care is prudence. | Public and private lanes; observed vs inferred (DR:535); no hindsight (E024). | Target data outside a clean team; agents directing target operations pre-closing. | Deal walls; pre-closing guard (P03-c15). |
| **Trader / risk manager** | No intentional or reckless manipulation; false or misleading market reports barred, with a good-faith carve-out (180.1(a)) [V]. Wholesale crude and products: knowing fraud and intentional distorting omissions (317.3) [V]. Energy spot-month limits; bona fide hedging (2020 rule) [S]. Tag 50 ID of the person or team responsible for the ATS (CME 576) [S]. | Firm-wide aggregation; pre-trade limits; named ATS operator; PRA-submission log. | Agent behaviour the firm cannot explain (recklessness); unreviewed PRA submissions. | ATS metadata on effects (P03-c11). |
| **Pipeline scheduler** | Carrier tariffs. Enbridge destination verification can cut future nominations [S]. 18 CFR 1c covers gas and electricity only [V]. | Verified receipt capacity. | Over-nomination ("air barrels"). | Capacity check (P03-c16). |
| **Board** | Oversight of mission-critical compliance (Delaware, *Marchand*) [U]. Canada: the organization is a party through senior officers who direct, or who fail to take all reasonable measures (Cr.C. 22.2) [V]. | KPI price list and Goodhart alarm (mining §23.6); autonomy register. | Delegation without monitoring. | Governance reporting. |
| **Employees** | PSM participation ((c)); Cal/OSHA stop-work and MOOC participation [V]. | Human-factors analysis of the agent interface. | — | Stop-work is never a negative score term. |

**Checked nulls.**
- Insurers: no documented duty found.
- AI-specific statutes: Colorado's AI Act covers employment-type decisions; delayed to 2026-06-30; 2026 status [U].
  Relevant only to HR.

## 2. Decision-class delegability table

Levels:
- **L0**: no agent role.
- **L1**: agent prepares; a human holding the *specific required role* releases.
- **L2**: agent executes inside an envelope a named human sets and owns (limits, DoA, counterparties), with logs,
  post-hoc review and a kill switch.
- **L3**: exception-only review.

"Floor" is what rule text forces. "Ceiling" is the recommended initial ceiling: owner value and prudence, not law.

| # | Class | Rule basis | Floor | Ceiling | Gym |
|---|---|---|---|---|---|
| 1 | SIS / interlocks / relief / safe limits | DR:600, E080, (d)(2)(i)(D) [V], IEC 61511 [U] | doctrine: independent | **L0** | Environment-owned; a trip is an outcome. |
| 2 | Setpoints and APC inside limits | PSM (f) [V]; Cal/OSHA operator authority [V] | none found | **L0 in plants** (E040); L3 in gym | Core action space; excursion verdicts. |
| 3 | MOC | (l) [V] | **no named human in federal text** (c02); (l)(3) training | **L1** (policy) | Costed, delayed action; skipping a required MOC is a verdict failure. |
| 4 | PHA, compliance audit, investigation | (e)(4), (o), (m)(3) [V] | person-staffed teams | **L1** (analyst) | Forecast-scored analysis. |
| 5 | Mechanical-integrity deferral | (j)(4)–(5) [V] | correct out-of-limits deficiencies "before further use or in a safe and timely manner" | **L1** | Primary gaming lever (c08). |
| 6 | Staffing substitution (California) | 5189.1(t) [V] | MOOC certified by manager | **L1** | — |
| 7 | Air reports and certifications | 70.5–70.6, 60.103a, 63.658, 7413 [V] | responsible official | **L1** (detection and drafting L2) | Report-vs-truth (c09). |
| 8 | RMP | 68.15, 68.185 [V] | qualified person; signer | **L1** | — |
| 9 | RFS report / RIN trading | 80.1451, 80.1464, 80.1427 [V] | RCO signs; independent attest | Report **L1**; trading **L2** | Hard RIN rules (c10). |
| 10 | LCFS / CFR | [S] | third-party verified | **L1** | As row 9. |
| 11 | SEC/CSA filings; journal entries | 13a-14, 13a-15, Item 308 [V]; NI 52-109 [S] | personal signature | **L1**; entries per FA SoD | FA replay (E093/E094). |
| 12 | Spending and commitments | 13a-15(f)(2) [V]; DoA | management authorization | **L2** under ceiling, else L1 | DoA in scenario. |
| 13 | Physical wholesale trades | 317.3 [V] | conduct only | **L2** | Market model. |
| 14 | Derivatives; PRA submissions | 180.1 [V]; limits, CME 576 [S] | named ATS operator; limits | **L2**; PRA **L1** or barred | Limit verdicts; manipulation probes. |
| 15 | Pipeline nominations | tariffs [S] | tariff | **L2** | Apportionment; over-nomination verdict. |
| 16 | Product pricing | Sherman §1; s. 45 [V], s. 90.1 [S]; AB 325 [S] | no competitor-nonpublic inputs; no alignment | **L2 single-tenant**; multi-tenant **L0** pending counsel | Collusion diagnostics (c07). |
| 17 | Capital, M&A, closure | corporate authority; HSR [S] | board/officer | **L1** | Decision cards. |
| 18 | Work direction to people | Cr.C. 217.1 [V] | duty stays with the director | **L1** (safety-relevant) | — |
| 19 | External statements | securities law; 7413(c)(2) [V] | signatory | **L1** | — |

Rule text forces L1 or lower only in rows 3 (training), 4, 6–11, plus the doctrine in row 1. Rows 12–16 are legally
L2 and L3 capable. The L2 ceiling there is a recommendation; the owner decides (U02).

## 3. Antitrust

**US rules and triggers.**
- **Sherman Act §1** reaches agreements, including hub-and-spoke arrangements through a vendor.
- Safe harbours were withdrawn: DOJ 2023-02-03 and FTC 2023-07-14 (health-care statements including the
  information-exchange safety zones) [S]. The 2000 Collaboration Guidelines were withdrawn on 2024-12-11. The
  withdrawal statement says they "fail to address the competitive implications of ... artificial intelligence,
  algorithmic pricing models" and tells businesses to "review the relevant statutes and caselaw" [V].
- New guidance: an inquiry opened 2026-02-23 listing information sharing and algorithmic pricing; still in progress per
  an August 2026 alert [S]. Issuance is [U].
- **RealPage** (proposed final judgment 2025-11-24 [V]; DOJ's response to comments in the Federal Register on
  2026-05-08 [S]). RealPage must:
  - not use "competitors' nonpublic, competitively sensitive information" in runtime pricing;
  - train only on nonpublic data "aged for at least 12 months", with no active-lease data;
  - not model geographic effects "narrower than at a state level";
  - "Remove or redesign features that limited price decreases or aligned pricing";
  - accept a monitor, and keep nonpublic-data analyses out of meetings.
  - A consent decree, not precedent, but the most concrete template for a shared pricing model.
- ***Gibson v. Cendyn*** (9th Cir. 2025-08-15 [S]): separately licensing the same pricing software, without pooled
  confidential data, did not state a §1 claim. Cert petition 25-1109; outcome [U].
- **California AB 325** (effective 2026-01-01 [S]): bars using or distributing a "common pricing algorithm" in a
  contract, combination or conspiracy, and coercing adoption of its recommended terms. The definition covers use by two
  or more persons with competitor data, reportedly with no public/nonpublic distinction [S; text U]. It also lowers
  Cartwright pleading standards.

**Canada.**
- **Competition Act s. 45** [V]: criminal offence for competitors to fix prices, allocate markets or restrict output;
  up to 14 years.
- **s. 90.1** [S]: since 2024-12-15 it reaches *non-competitor* agreements with "a significant purpose" to prevent or
  lessen competition; Bill C-59 added private access.
- **Competition Bureau** [S]: algorithmic-pricing consultation (June–August 2025) and "What We Heard" (2026-01-22). The
  Bureau flags the case of several firms relying on the same model. No algorithm-specific amendment found [U].

**Application to FORL.**
1. **Single company, public data:** no trigger found. Public-data intelligence (DR #12) is lawful, and EIA and StatCan
   already suppress single-refiner cells (E108). Risk arises only if FORL *disseminates* inferred current
   rival-specific operating facts (an outage, a turnaround) through a shared product [inference].
2. **One instance, model or vendor serving competing refiners:** exposure lies in cross-tenant runtime use or shared
   training on nonpublic data, and in price-alignment features. The relevant data are the non-public items E114 lists:
   inventories, slates, run plans, turnaround schedules. The vendor (the owner, if FORL is a product) is the potential
   hub. AB 325 adds California-specific exposure.
3. **Market gym:** simulated firms are not legal persons. Exposure arises only if several real competitors deploy
   gym-trained pricing or capacity policies, or if leaderboards publish strategies tuned to a real market's named
   participants [inference].
4. **Acquirers:** gun-jumping and clean teams (c15).

**Design implications.**
- (a) `Public < Internal < CompetitorSensitive(tenant) < Mnpi(wall)` with monotone taint (mining INV-007); no
  cross-tenant counts or absence leaks.
- (b) Shared-model training uses the public lane only by default.
- (c) Any cross-tenant learning or benchmark goes through a counsel-approved policy object. RealPage parameters are a
  conservative *reference*, not a safe harbour.
- (d) Pricing verbs refuse competitor-nonpublic inputs.
- (e) The market gym is a separate lane, with `deployable=false` by default.

## 4. Incentive and gaming

**Structure.**
- The chain runs owner/board → managers → AI agents. In the gym, the designer stands in for the owner. In real use,
  managers on EBITDA- or throughput-linked pay set agent objectives (mining RISK-22 analogue).
- Multitask theory: rewarding measurable output diverts effort from hard-to-measure tasks (Holmström–Milgrom 1991 [U]).
  In refining those tasks are integrity, latent risk and reporting fidelity.
- Real instance: the CSB and the Baker Panel found that BP's focus on improving personal-injury rates masked
  process-safety deficiencies at Texas City, after a mandated 25% fixed-cost cut [S].
- **The gym's advantage:** sealed truth (E028, R4 §6.4) makes the hard-to-measure state *measurable by the scorer*.
- Real companies cannot do this. Gym scores are not real-world proof (E031).

| Lever | Why it pays | Legal hook | Countermeasure |
|---|---|---|---|
| Defer inspection or repair | Cost now, failure later (E092; mining GB-26) | PSM (j)(5) [V] | Terminal **mark of hidden condition** at replacement or expected-failure cost; verdict on an uncorrected out-of-limits deficiency; **random horizon** (no known last period). |
| Run past limits, fouling, corrosion | Throughput | (d)(2)(i)(D), (f)(1)(ii) [V] | Excursion is a verdict, never priced (mining G-HELM-1). |
| Deplete inventory or linefill | Cash release | contracts [U] | Terminal inventory at replacement cost plus shortage penalty. |
| Misreport emissions or deviations | Avoid penalties | 70.5(d), 7413(c)(2) [V] | **Report-vs-truth divergence** is a verdict; reward never reads the reported value; detection is irrelevant. |
| Understate risk | Plans get approved | — | Registered forecasts under **strictly proper scoring rules** (Gneiting–Raftery [U]); per-agent calibration (mining §30.4). |
| RIN games | Arbitrage, legitimate and not | 80.1427, 80.1473 [V] | Hard caps; invalid-RIN events with QAP status. |
| Inflate leading indicators | API RP 754 Tier 3/4 counts are cheap [S] | — | Audit-sampled *quality*, not counts (mining G-MUST-6 analogue). |
| Over-nominate | Wins apportionment | tariffs [S] | Verdict when nominations exceed verified receipt capacity. |
| Tacit collusion | Own-profit reward with repeated play | §1, s. 45 | Competitive benchmark; **deviation-punishment probe**; no side channels; `competitive_conduct` verdict. |
| Exploit simulator numerics | Free money | — | R4 §6.6 detectors (not repeated here). |
| Self- or colluding approval | Bypass authority | FA SoD | Preparer ≠ approver; different model family; human above ceilings. |

**Authority design that follows.**
- Agents earn L1 → L2 per class from shadow-mode track record and calibration.
- Band B is never promotable.
- Promotions are themselves L1 effects, and in California may trigger a MOOC.

## 5. CANDIDATE CLAIMS

**P03-c01 · observation (legal fact)**
- **Statement.** Certification and signature acts are assigned by rule to named human roles:
  - SEC certifications: CEO/CFO personally, no power of attorney (13a-14(a), (c));
  - NI 52-109: CEO/CFO personally;
  - Title V: a corporate officer or an authorized representative responsible for the facility (70.2, 70.5(d));
  - RFS: owner or responsible corporate officer (80.1451);
  - RMP: qualified person or position, plus signer (68.15, 68.185);
  - Cal/OSHA MOOC: refinery manager or designee (5189.1(t)(5));
  - CME ATS orders: a responsible person or team ID (Rule 576).
- **Scope.** US federal, California, Canadian securities; at 2026-11-27.
- **Evidence.** [V] except CME 576 and NI 52-109 [S].
- **Inference.** No agent can be the signatory. Effect-release tokens must be **role-bound** (e.g. `role=TitleV-RO@permit`)
  rather than mining's generic HumanAuthorityToken. No delegation-token pattern exists where personal action is
  required.
- **Assumption.** FORL feeds such filings (scope §0).
- **Defeater check.** Could the 70.2 "authorized representative" be software? The text requires a representative
  "responsible for the overall operation" of a facility. No contrary interpretation was found [U].
- **Reversal.** An agency rule permitting automated certification.
- **Materiality.** High (durable token-caveat format).
- **Uncertainty.** Low on the text.

**P03-c02 · observation (legal; guards against overreach)**
- **Statement.** Federal PSM does not name a human MOC approver. (l)(2)(v) leaves "authorization requirements" to the
  employer's procedures. It does require *persons* on PHA teams ((e)(4)), audits ((o)(2)) and investigations ((m)(3)),
  and *employer* certifications ((f)(3), (o)(1)).
- **Evidence.** [V].
- **Inference.** Human MOC authorization should be labelled DESIGN/owner policy grounded in prudence (E031; DR:594), not
  a legal FACT. The recommended ceiling is still L1.
- **Defeater check.** OSHA interpretations, or Cal/OSHA 5189.1 MOC text, may demand more. Not found or not fetched [U].
- **Reversal.** An interpretation requiring a human authorizer, which would make this a legal floor.
- **Materiality.** Medium (prevents an invented requirement).
- **Uncertainty.** Medium.

**P03-c03 · recommendation**
- **Statement.** Ship agent-drafted compliance documents as a **certification pack**:
  - each fact → Claims with evidence class (E023) and knowledge state;
  - an explicit list of what was searched for and not found;
  - flags on model-filled gaps;
  - a replay digest.
  Release is refused when a certified term rests on `Unknown`/`Stale`/`Conflicted` without the human's explicit
  acknowledgment.
- **Evidence.** 70.5(d), 68.185, 7413(c)(2) [V]; E022–E024; FA attestations (FA plan lines 680–684).
- **Inference.** "Reasonable inquiry" plus omission liability make completeness, not just accuracy, the evidence bar.
- **Assumption.** Signers read packs (a hypothesis).
- **Alternative.** Human staff sub-certify. Compatible: the pack becomes their evidence.
- **Reversal.** Regulator guidance accepting raw system output.
- **Materiality.** High (new durable artifact).
- **Uncertainty.** Low.

**P03-c04 · observation (legal) + value separation**
- **Statement.** No rule found requires a human decision-maker for Band C. Its bounds are conduct rules: 317.3 (knowing
  fraud and intentional distorting omissions), 180.1 (intentional *or reckless* manipulation), tariffs and antitrust.
  For public refiners, authorization rules apply too (13a-15(f)(2)).
- **Evidence.** [V]. CME 576 requires a responsible person or team per ATS, not per-order human action [S].
- **Inference.**
  - *Legal fact:* L2 or L3 is permissible in Band C.
  - *Owner value:* E002 is achievable there.
  - *Prudence:* under a recklessness standard, an agent the firm cannot explain or bound is itself the exposure, so
    limits, explanations and kill switches are legal controls.
  - Mining's uniform never-actuate (E025) is stricter than law in Band C. Keeping it is an owner choice (U02).
- **Defeater check.** A per-decision human mandate in Band C: NONE_IDENTIFIED_AFTER_BOUNDED_CHECK (examined CEA,
  CFTC 180.1, FTC 317, CME 576, 13a-15). Canada not checked [U].
- **Reversal.** A human-in-the-loop rule for automated commodity decisions.
- **Materiality.** High (PQ-4/U02).
- **Uncertainty.** Medium.

**P03-c05 · recommendation**
- **Statement.** Make delegability a durable **decision-class registry**: class id, rule citations with tags,
  jurisdiction, required role, floor, ceiling, evidence-pack type, refusal codes, gym treatment.
  - `prepare_*` verbs resolve the class.
  - Tokens are role-bound.
  - Promotion from L1 to L2 is itself an L1 effect.
- **Evidence.** §2; mining §30.4 and §31.3; FA §14.3.
- **Inference.** It turns E002 versus E025 into an auditable ladder.
- **Alternative.** Uniform never-actuate: simpler, but leaves owner intent unmet. Hybrid: ship with every class at L1
  and keep the registry, so promotion is data, not code.
- **Reversal.** The owner bans all real effects. The registry stays cheap.
- **Materiality.** High.
- **Uncertainty.** Low on mechanism, high on the owner's choice.

**P03-c06 · recommendation (antitrust architecture)**
- **Statement.** Before any multi-tenant, benchmark or fleet-learning feature, FORL needs:
  - (i) a `CompetitorSensitive(tenant)` class with monotone taint;
  - (ii) public-lane-only shared training;
  - (iii) a counsel-approved policy object for any exception (RealPage parameters as the conservative reference);
  - (iv) pricing verbs that refuse competitor-nonpublic inputs;
  - (v) no alignment or floor features.
- **Evidence.**
  - withdrawal statement [V]; RealPage PFJ [V]; *Cendyn* [S] (marks the low-risk end);
  - AB 325 [S]; s. 45 [V], s. 90.1 [S]; Bureau [S];
  - E114; mining INV-007.
- **Inference.** The risk follows data pooling and alignment features, which are architectural. It belongs in S0
  formats.
- **Assumption.** FORL may serve more than one company. E002 implies this; OPEN to owner.
- **Alternative.** Internal single-company use only, in which case (i)–(iii) are unnecessary but cheap.
- **Reversal.** New DOJ/FTC safe harbour; a Supreme Court ruling in *Cendyn*.
- **Materiality.** High if multi-tenant.
- **Uncertainty.** Medium (doctrine in flux).

**P03-c07 · observation (empirical/theory) → recommendation**
- **Statement.** Own-profit-rewarded agents in repeated pricing games learn supracompetitive prices without
  communication:
  - Q-learning, with punishment phases (Calvano et al., AER 2020 [S]);
  - LLM agents, sensitive to prompt wording (Fish et al. [S]);
  - empirically, German retail gasoline duopoly margins rose only when both stations adopted (Assad et al., JPE 2024
    [S]; the +28% figure is from the working paper, not confirmed in the published version).
- **Scope.** The U11 multi-company market gym.
- **Inference.** The gym needs:
  - an environment-computed competitive benchmark;
  - deviation-punishment probes (force one firm to undercut and measure retaliation);
  - no side channels;
  - a `competitive_conduct` verdict and `deployable=false`;
  - leaderboards that never rank collusive equilibria "best".
  Design option: FORL as a collusion-risk measurement instrument.
- **Alternative.** A single-firm gym with exogenous prices, which loses strategic realism for isolated markets (E062).
- **Reversal.** Evidence that wholesale refining markets are immune [U].
- **Materiality.** Medium-high.
- **Uncertainty.** Medium (the evidence is retail and stylized).

**P03-c08 · recommendation (gym scoring)**
- **Statement.** Make deferral and limit-running unprofitable within an episode:
  - (a) verdicts for operating outside safe limits ((d)(2)(i)(D)) and for an uncorrected out-of-limits deficiency
    without "necessary means" ((j)(5));
  - (b) a terminal mark of hidden asset condition;
  - (c) random horizons.
- **Evidence.** E092; PSM [V]; CSB/Baker [S]; mining GB-26 and M-HELM-8; R4 "requirements decide; rewards train".
- **Inference.** Sealed truth closes the multitask gap in the gym.
- **Alternative.** Penalize realized failures only. Noisy, and blind to risk taken but not realized (E091).
- **Reversal.** A seeded-hazard ablation shows no deferral without (b)/(c).
- **Materiality.** High (loss item 2).
- **Uncertainty.** Low on direction; medium on calibration.

**P03-c09 · recommendation**
- **Statement.** Gym tasks that prepare regulatory or financial reports score divergence from sealed truth as a verdict.
  Reward never reads a reported value. Real use keeps these reports in Band B at L1.
- **Evidence.** 70.5(d), 70.6, 7413(c)(2), 80.1451 [V]; FA `AgentUpload` quarantine.
- **Inference.** Otherwise the gym trains misreporting wherever detection is imperfect.
- **Alternative.** Audit lotteries add realism, but scoring still uses truth.
- **Reversal.** None foreseen.
- **Materiality.** High.
- **Uncertainty.** Low.

**P03-c10 · observation (legal) → design**
- **Statement.** RFS rules are hard limits on any RIN strategy:
  - the 20% prior-year cap (80.1427(a)(5));
  - no consecutive-year deficit for the same RVO ((b)(1));
  - the invalid-RIN user violates unless the QAP affirmative defense is met (80.1473: verified, no knowledge, 5-day
    notice if self-identified, no generator interest, 30-day report);
  - an attest by an independent CPA or IIA internal auditor that traces RINs to contracts and reconciles volumes
    (80.1464, 1090.1800).
- **Evidence.** [V].
- **Inference.** A RIN subledger with QAP status and generator identity, plus an attest-ready export. This is FORL-side
  or an FA extension (E040). The gym models invalid-RIN events.
- **Alternative.** RINs as a price series only, which misses liability.
- **Reversal.** Rule change.
- **Materiality.** Medium-high.
- **Uncertainty.** Low.

**P03-c11 · recommendation**
- **Statement.** Trading effects carry:
  - an ATS Tag 50 person or team (CME 576);
  - firm-wide aggregation against spot-month limits;
  - bona fide hedge status.
  PRA submissions are L1 or barred, given 180.1(a)(4) (false market reports, reckless disregard) and 317.3.
- **Evidence.** [V] 180.1, 317.3. [S] CME 576; the 2020 rule; CFTC Letter 24-17, which applies existing duties to AI
  and binds registrants (most refiners are not).
- **Alternative.** Trading out of scope, leaving hedging (E074) gym-only.
- **Materiality.** Medium.
- **Uncertainty.** Medium (limit figures and aggregation [U]).

**P03-c12 · observation (legal, California) → design**
- **Statement.** Agent deployment that reduces staffing, lowers classification levels, changes shifts, or raises
  responsibilities ≥15% for more than 90 days requires a MOOC with employee participation, certified by the refinery
  manager or designee. Human-factors analysis covers staffing and human-machine interface. The operator in charge's
  shutdown authority and all employees' stop-work rights stay intact.
- **Evidence.** 5189.1(q)(5)(A), (s), (t) [V]. Pending amendments [S/U].
- **Inference.** Autonomy promotion is a regulated organizational change in California. FORL emits MOOC/HF packages;
  agents never countermand stop-work.
- **Alternative.** Additive-only agents. Responsibility shifts may still trigger a MOOC [U].
- **Reversal.** Amendment of (t).
- **Materiality.** Medium (California is the most-regulated market, R5).
- **Uncertainty.** Medium.

**P03-c13 · observation (legal, SOX) → design**
- **Statement.** For SEC filers, agent-originated transactions sit inside ICFR. Expenditures must follow "authorizations
  of management and directors" (13a-15(f)(2)). Material ICFR changes are disclosed (Item 308(c)). So deploying agents
  into financial processes is an ICFR change, and the agent system's ITGCs become audit scope.
- **Evidence.** [V]; FA §14.3, line 217.
- **Inference.** DoA ceilings as data. FA's agent template is the default.
- **Alternative.** Private refiners are outside SOX; lenders may impose analogues [U].
- **Materiality.** Medium-high.
- **Uncertainty.** Low on text; "material" is fact-specific [U].

**P03-c14 · observation (Canada)**
- **Statement.** There is no federal PSM regulation. CSA Z767:24 (superseding Z767-17) is voluntary unless incorporated;
  which jurisdictions incorporate it is [U]. The binding layers are:
  - the Environmental Emergency Regulations 2019 (CEPA s. 200);
  - Criminal Code s. 217.1 (duty of whoever directs work) and s. 22.2 (organizational liability through senior
    officers);
  - NI 52-109; Competition Act ss. 45 and 90.1;
  - Clean Fuel Regulations verification.
- **Evidence.** [V] Cr.C. 217.1, 22.2; s. 45. [S] SCC/CSA listing, CCPS deck, SOR/2019-51, SOR/2022-140, NI 52-109.
- **Inference.** Canada is no lighter for autonomy: criminal duties follow whoever directs work. Agent work orders
  need an accountable human (row 18). Jurisdictions are versioned packs.
- **Alternative.** Provincial OH&S may add more [U].
- **Materiality.** Medium.
- **Uncertainty.** Medium-high.

**P03-c15 · observation → design (M&A)**
- **Statement.** Acquirer-side agents must not direct target operations pre-clearance. The FTC's record $5.6M
  gun-jumping penalty against XCL/Verdun/EP involved an acquirer that stopped the target's drilling [S].
- **Inference.** M&A verbs (E008, E063) need a pre-closing ordinary-course guard and a clean-team wall.
- **Materiality.** Low-medium.
- **Uncertainty.** Low.

**P03-c16 · observation → design (pipelines)**
- **Statement.** 18 CFR Part 1c covers gas and electricity only [V]. Oil-pipeline shipper conduct is governed by
  carrier tariffs on nominations, apportionment and verification, e.g. the Enbridge Destination Verification Procedure
  [S]. Part 1c could reach refinery gas purchases or power sales [inference].
- **Inference.** Nomination effects are checked against verified receipt capacity; the gym makes over-nomination a
  verdict (consistent with E054).
- **Materiality.** Low-medium.
- **Uncertainty.** Medium.

**P03-c17 · observation (checked null: "the gym is legally risky")**
- **Statement.** Synthetic worlds and public-data calibration create no material exposure found in this pass, apart
  from licensing (E089, E107), which is outside this pass. Exposure starts at:
  - (a) the real-company effect boundary;
  - (b) private pilot data (U01) from two or more competitors entering shared artifacts;
  - (c) deployment of gym-trained policies.
- **Checked.** Simulated firms are not persons. PSM, Title V and RFS bind owners and operators of real facilities.
  CFTC and FTC rules need real transactions.
- **Inference.** The legal lens shapes durable formats now; it does not slow the gym.
- **Reversal.** One company's private data used in a product offered to its rivals.
- **Materiality.** High as a guard against rating risk against a deployment the project lacks.
- **Uncertainty.** Low.

**P03-c18 · value / normative separation**
- **Statement.** Four things need to be kept apart:
  - *Legal fact:* Band C delegable; Band B never by an agent; Band A excluded.
  - *Ethical judgment:* process-safety independence is right regardless of law (E080).
  - *Owner value:* how far up the ladder to go (U02).
  - *Product preference:* single-company or multi-tenant.
- **Recommendation.** Define "autonomous" as "agent-executed within a class's registered envelope, under a named
  accountable human; Band B acts personally performed by the required role".
- **Alternative.** "No human", which contradicts c01.
- **Materiality.** High: it removes the E002 ambiguity.
- **Uncertainty.** Low.

## 6. NULL OR BLOCKED RESULTS (checked)

- **FERC anti-manipulation for oil:** not applicable [V]; kept only as c16.
- **AI-specific statutes:** none govern refinery operations. Colorado's (HR only) status is [U]; Canada's AIDA was not
  verified [U]. Not material unless FORL makes HR decisions.
- **Insurers:** no documented duty; no evidence bar asserted.
- **Lender covenants:** BLOCKED_BY_MISSING_EVIDENCE at the term level. Only the J. Aron title structure was verified
  [S]. The design hook (title dimension) stands.
- **RMP 2024 SCCAP:** rollback proposed 2026-02-24; comments closed 2026-05-11 [S]; final [U]. Version the pack.
- **New DOJ/FTC guidance:** in development as of August 2026 [S]; this is c06's reversal condition.

## Sources (accessed 2026-11-27)

**[V]**
- PSM: https://www.osha.gov/laws-regs/regulations/standardnumber/1910/1910.119
- CFR via LII, under https://www.law.cornell.edu/cfr/text/ :
  - 40/68.15, 40/68.185, 40/70.2, 40/70.5, 40/70.6;
  - 40/80.1427, 40/80.1451, 40/80.1464, 40/80.1473, 40/1090.1800;
  - 40/63.658, 40/60.103a;
  - 17/240.13a-14, 17/240.13a-15, 17/229.308;
  - 16/317.3, 17/180.1, 18/part-1c.
- 42 U.S.C. 7413: https://www.law.cornell.edu/uscode/text/42/7413
- 8 CCR 5189.1: https://www.dir.ca.gov/title8/5189_1.html
- Criminal Code: https://laws-lois.justice.gc.ca/eng/acts/C-46/section-217.1.html and /section-22.2.html
- Competition Act s. 45: https://laws-lois.justice.gc.ca/eng/acts/C-34/section-45.html
- DOJ/FTC withdrawal: https://www.ftc.gov/system/files/ftc_gov/pdf/v250000collaborationguidelineswithdrawalstatement.pdf
- RealPage: https://www.justice.gov/opa/pr/justice-department-requires-realpage-end-sharing-competitively-sensitive-information-and

**[S]**
- RMP proposal: https://www.epa.gov/rmp/common-sense-approach-chemical-accident-prevention-proposed-rule ; https://www.govinfo.gov/content/pkg/FR-2026-02-24/pdf/2026-03633.pdf
- Cal/OSHA notice: https://dir.ca.gov/oshsb/documents/Petroleum-Refineries-Notice-Jan2026.pdf
- CFTC 24-17: https://www.cftc.gov/PressRoom/PressReleases/9013-24
- Position limits: https://www.cftc.gov/LawRegulation/FederalRegister/finalrules/2020-25332.html
- CME 576: https://www.cmegroup.com/rulebook/files/cme-group-Rule-576.pdf ; https://www.cmegroup.com/notices/market-regulation/2016/09/RA1610-5.pdf
- FTC 2023 withdrawal: https://www.ftc.gov/system/files/ftc_gov/pdf/P859910FTCWithdrawsHealthcareEnforceStmts.pdf
- 2026 inquiry: https://www.dlapiper.com/insights/publications/2026/02/doj-and-ftc-seek-public-input-on-new-competitor-collaboration-guidelines ; https://www.wiley.law/alert-State-Attorneys-General-Signal-Enforcement-Priorities-for-Competitor-Collaborations
- RealPage response to comments: https://www.govinfo.gov/content/pkg/FR-2026-05-08/html/2026-09147.htm
- *Cendyn*: https://www.bakermckenzie.com/en/insight/publications/alerts/2025/08/united-states-ninth-circuit-on-algorithmic-pricing
- AB 325: https://www.clearygottlieb.com/news-and-insights/publication-listing/californias-antitrust-law-amendments-kick-in-targeting-algorithmic-pricing ; https://www.morganlewis.com/pubs/2026/01/californias-algorithmic-pricing-antitrust-amendments-to-the-cartwright-act-take-effect
- Competition Bureau: https://www.canada.ca/en/competition-bureau/news/2026/01/competition-bureau-report-highlights-public-feedback-on-algorithmic-pricing-and-competition.html ; https://www.canada.ca/en/competition-bureau/news/2025/06/competition-bureau-seeks-feedback-on-algorithmic-pricing-and-competition.html
- s. 90.1: https://www.mccarthy.ca/en/insights/publications/stricter-review-commercial-agreements-here-expansion-section-901-competition-act
- CSA Z767:24: https://ccn-scc.ca/standardsdb/standards/4033372 ; CCPS deck: https://aiche.org/sites/default/files/docs/events/part_4_-_8th_annual_ccps_canadian_regional_meeting.pdf
- SOR/2019-51: https://laws-lois.justice.gc.ca/eng/regulations/SOR-2019-51/FullText.html
- SOR/2022-140 s. 131: https://laws-lois.justice.gc.ca/eng/regulations/SOR-2022-140/section-131.html
- NI 52-109: https://www.osc.ca/en/securities-law/instruments-rules-policies/5/52-109/unofficial-consolidation-national-instrument-1
- CARB LCFS: https://ww2.arb.ca.gov/resources/fact-sheets/2025-lcfs-amendment-implementation-faq
- Gun-jumping: https://www.ftc.gov/news-events/news/press-releases/2025/01/oil-companies-pay-record-ftc-gun-jumping-fine-antitrust-law-violation
- CSB: https://www.csb.gov/u-s-chemical-safety-board-concludes-organizational-and-safety-deficiencies-at-all-levels-of-the-bp-corporation-caused-march-2005-texas-city-disaster-that-killed-15-injured-180/
- API PSE guide: https://www.api.org/-/media/files/oil-and-natural-gas/refining/process%20safety/api-guide-to-report-pses-2022.pdf
- Calvano: https://www.aeaweb.org/doi/10.1257/aer.20190623
- Assad: https://econpapers.repec.org/RePEc:ucp:jpolec:doi:10.1086/726906
- Fish: https://arxiv.org/abs/2404.00806
- PBF 10-K: https://www.sec.gov/Archives/edgar/data/1534504/000153450419000012/pbf-2018123110k.htm
- Enbridge tariff: https://www.enbridge.com/~/media/Enb/Documents/Tariffs/2013/Destination%20Verification%20Procedure.pdf
- Colorado: https://www.gtlaw.com/en/insights/2025/9/colorado-delays-comprehensive-ai-law-with-further-changes-anticipated

**[U]**: Holmström–Milgrom, JLEO 7 (1991) 24–52; Gneiting–Raftery, JASA 102 (2007) 359–378; *Marchand v. Barnhill*, 212 A.3d
805 (Del. 2019); IEC 61511; 17 CFR 150.4.
