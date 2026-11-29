# Deep review — the owner's pasted summary (input to the DR round)

Verbatim copy of the summary the owner pasted on 2026-11-28 with the instruction "reflect ALL of that in revising the comprehensive plan in-place". The full review is `DR_GPT_DEEP_REVIEW.md` (93 entries, A01–A12).

**Keep the ambition—and strengthen several foundational contracts before freezing the architecture.** The plan’s combination of refinery physics, commercial optimization, company finance, agent evaluation, evidence management, and operational authority is worth pursuing at its full scope. I found several places where the specified machinery could be implemented faithfully and still produce an incorrect economic conclusion, an invalid statistical qualification, or an unsafe authority decision.

The complete review is here:

**:chatgpt-content-reference{index="15"}[FRANKEN_OIL_REFINING_DEEP_REVIEW.md](sandbox:/workspace/scratch/521c780df3d4/FRANKEN_OIL_REFINING_DEEP_REVIEW.md)**

It contains approximately **34,500 words, 93 detailed review entries, and twelve expansion tracks**, with stable finding IDs, plan locations, proposed changes, rationale, evidence, and acceptance criteria. Some entries address shared problems from different perspectives; they should become shared revisions, not duplicate implementations.

The audit covered the full attached plan, selected upstream repositories at identified commits, official external references, independent numerical counterexamples, and the delivery graph. This was a specification and source audit; I am not claiming that FORL or its upstream projects passed executable build qualification.

Below are the findings that most strongly affect what I would change.

## 1. Make realizable owner value the primary economic objective

**Findings CD-04, CD-08, GA-07, GA-12, PH-18**

The current treatment of market exposure risks removing precisely the value that a refinery decision system should discover.

Consider a storage decision:

- Buy at 100.
- Incur carrying cost of 1.
- Sell later at an expected 103.
- Expected economic contribution: **+2**.

If the scoring system subtracts the price-change payoff of 3 while retaining the carrying cost, it scores the decision at **−1**. That rewards avoiding a profitable activity.

Predictable prices under the physical probability measure do not, by themselves, imply riskless arbitrage or a defective simulator. Storage constraints, financing costs, risk premia, location, quality, and delivery rights can all support economically meaningful predictability. A system meant to optimize procurement, storage, logistics, hedging, and sales must be allowed to exploit information about those things.

### Proposed revision

Make the primary objective **expected discounted after-tax distributable owner cash or parent-equity value, subject to the declared mandate and risk constraints**.

Retain exposure decomposition, matched-information controls, forecast ablations, and luck diagnostics. They help explain *why* a strategy made money. A market-neutral benchmark can also be useful when explicitly defined as a separate task.

The ownership boundary needs equal care. Suppose a wholly owned refinery pays an additional $10 million to a logistics subsidiary that is only 60% owned. Total pre-tax consolidated resources might be unchanged, but **$4 million has moved from the parent’s economic interest to outside shareholders**. A group-level transfer-price invariance test must account for minority interests, taxes, contractual restrictions, and liquidity.

Similarly, an inventory shortage that appears only in a terminal potential can disappear from the score when inventory is restored. Actual shortages can cause missed deliveries, emergency procurement, lost customers, and operating disruptions during the episode. Those consequences need explicit running economics or constraints.

**Why this matters:** the project’s most powerful capabilities will optimize whatever objective is encoded. A slightly wrong economic objective becomes more damaging as the optimizer becomes more capable.

## 2. Repair the statistical qualification rules before relying on them

**Findings GA-01–03, GA-14, C03–04**

### Restarting until a clean streak invalidates the advertised qualification

Section 45.2’s clean-trial logic has a direct counterexample.

For one fixed sample of 299 independent trials with zero failures, the one-sided 95% binomial upper bound is approximately **0.9969%**. That calculation is fine for its stated sampling scheme.

The problem is allowing repeated attempts until a clean block appears.

Even with an unchanged principal and independent trials, suppose the actual failure probability is **1.1%**, above a 1% requirement:

\[
P(\text{299 clean trials})=0.989^{299}\approx 0.03662.
\]

Across 100 independent attempts:

\[
P(\text{at least one clean block})
=1-(1-0.989^{299})^{100}
\approx 97.60\%.
\]

A principal that fails the requirement therefore has a **97.6% chance of eventually producing a qualifying-looking block** under that attempt budget. With unlimited attempts, the probability approaches one.

### Proposed revision

Use either:

- A preregistered terminal qualification block with an explicit attempt and version error budget; or
- A full-history sequential procedure with time-uniform guarantees and a clearly defined target.

Confidence sequences provide the appropriate mathematical framework for inference that remains valid under repeated inspection and optional stopping. They do not make discarded failures disappear. [arxiv.org](https://arxiv.org/abs/1810.08240?utm_source=chatgpt.com)

### A lag-one effective sample size does not fix this

Replacing the number of trials with \(n(1-\rho)/(1+\rho)\) does not turn dependent binary observations into an exact binomial experiment.

Dependence can exist at lag two or through shared latent conditions while lag-one correlation is zero. A zero-failure sequence also contains almost no information with which to estimate its own failure dependence.

Qualification needs an explicit sampling model: independent episodes, declared clusters, a defensible dependence bound, or a sequential method whose assumptions actually match the data.

### “No calibration alarm” is not positive evidence of adequate calibration

An e-process or sequential calibration test can support valid detection of a departure. Failure to trigger does not establish that the forecast is sufficiently accurate for a consequential decision. The plan’s minimum-sample and planted-power provisions are useful, but one planted alternative cannot establish power against every economically material misspecification. [arxiv.org](https://arxiv.org/abs/2109.11761?utm_source=chatgpt.com)

Add positive qualification requirements: confidence sets, equivalence bounds, and coverage over decision-relevant strata.

### Some gates need explicit operating characteristics

For the proposed 1,000-trial false-alarm gate, requiring a 95% upper binomial bound below 5% accepts at most 38 alarms. A monitor with a true 5% alarm rate passes only about **4.33%** of the time. At a true 2.5% rate, the pass probability is approximately **99.49%**.

The confidence calculation can be valid while the qualification design remains poorly specified. Declare both the unacceptable ceiling and the intended design point, then calculate the gate’s acceptance probabilities before adopting it.

## 3. Make material accounting exact at generation time

**Findings PH-01–03, C07–08**

The plan’s exact conservation machinery is valuable, but its proposed floating-point apportionment can violate the integer total before the ledger is checked.

Let the quantity being allocated be:

\[
X=2^{54}-1=18{,}014{,}398{,}509{,}481{,}983.
\]

Split it equally between two destinations using the specified floating-point quota calculation. Converting the total to `f64` rounds it to \(2^{54}\). Each calculated half becomes:

\[
9{,}007{,}199{,}254{,}740{,}992.
\]

Their sum exceeds the original total by one. The supposedly distributable remainder is **−1**.

### Proposed revision

Use canonical integer or rational weights, checked quotient-and-remainder arithmetic, explicit overflow bounds, and deterministic tie ordering. Merely choosing a wider integer intermediate is insufficient without bounding the supported weight representation.

Also distinguish:

- **Exact verification of a supplied ledger**, from
- **Deterministic generation of that ledger** across architectures.

Two floating-point executions can produce different allocations that both pass exact conservation checks.

### Correct the species-conservation contract

Chemical species are generally **not conserved through reactions**. Atoms are.

Represent reaction changes through a stoichiometric map:

\[
\Delta n_{\mathrm{reaction}}=N\xi,
\qquad AN=0,
\]

where \(A\) maps species to their elemental composition.

The plan also needs one consistent distinction among molecules with defined formulas, attributed lumps, pseudocomponents, and unresolved material. Coke, renewable-diesel mixtures, FAME mixtures, and hydrocarbon-family lumps cannot all be treated as ordinary fixed-formula species.

Finally, an atom-balanced allocation is not necessarily a realizable molecular mixture. Elemental closure and chemical realizability require separate checks.

## 4. Unify thermodynamic references and laboratory observables

**Findings PH-04–08, PH-19–23**

Several physical-model interfaces need stronger semantics.

### Energy references must compose across the plant

The statement that elemental standard states are ideal gases at 298 K is incorrect for carbon: the reference is graphite. Steam-property conventions introduce a different issue: IF97 uses its own reference-state convention. These can be reconciled, but only through explicit transformations. [Enthalpy of Formation](https://wtt-pro.nist.gov/wtt-pro/help/properties/enthalpy_form.html?utm_source=chatgpt.com)

Likewise, if a stream enthalpy already includes phase-change energy, adding a separate vaporization term can count latent heat twice.

The existing §55 guards are useful. Extend their conventions into a plant-wide contract covering formation, sensible and latent contributions, reference transformations, and HHV/LHV conversions. Then test closed energy cycles. A collection of locally tolerated residuals does not establish that the assembled plant cannot manufacture an apparent economic advantage from inconsistent energy accounting.

### Laboratory results need method-specific models

CCR is a test response, not an exactly conserved material constituent. Calculated cetane index, cetane number, and derived cetane number are different observables. ASTM D4737 explicitly excludes biodiesel blends from its scope. Vapor-pressure results also depend on the test protocol; D5191 specifies conditions including temperature and vapor-to-liquid ratio. [store.astm.org](https://store.astm.org/standards/d4737?utm_source=chatgpt.com)

This is an opportunity to add a **virtual laboratory** that models sample preparation, method, instrument, uncertainty, and material history.

### Refinement must follow consequences

A slow commercial decision can trigger fast tank, steam, flare, pressure, or cargo constraints. Refinement should respond to the consequences an action can activate, not only to the currently active operating seat.

That supports a more capable simulator: it can spend computation where an unresolved physical effect could change the decision.

## 5. Repair the public-data observation model

**Findings CD-01–03, CD-13–14**

### Imports are not refinery charge

Section 51.4’s constraint that monthly imports cannot exceed monthly refinery runs is false.

A refinery can:

- Import one million barrels during a turnaround.
- Process zero barrels.
- Increase inventory by one million barrels.

The observation model needs receipts, stocks, transfers, processing, timing, and coverage. Monthly company imports also cannot automatically be forced to sum to aggregate estimates: EIA’s company-level notes explicitly distinguish the treatment of estimates in company and aggregate data. [U.S. Energy Information Administration (EIA)](https://www.eia.gov/peTroleum/imporTs/companylevel/cli_note.php?utm_source=chatgpt.com)

**Revision:** infer latent flows through a stock-and-flow model, with explicit uncertainty and source coverage, rather than treating imports as processing.

### A publication-lag estimate cannot reconstruct an unavailable vintage

Section 49.6’s fallback of assigning a current observation to “period end plus maximum publication lag” is not conservatively historical.

Suppose a 2017 observation was initially 100 and revised in 2019 to 80. Downloading the current file and assigning 80 to a 2017 availability date gives the model information that did not exist then.

EIA’s historical import downloads explicitly include files with final revisions. [U.S. Energy Information Administration (EIA)](https://www.eia.gov/petroleum/imports/companylevel/?utm_source=chatgpt.com)

**Revision:** distinguish immutable observed vintages from reconstructed latest-history data. Confirmation that claims historical availability should require the exact payload or other defensible evidence of what was available. Latest-history reconstructions can remain useful for exploratory work, with their inferential limitations encoded.

### “Internal calibration only” is not a usage grant

A restriction against redistribution does not establish permission to ingest, store, fit, or commercially use a source. Petrinex’s current terms make commercial-use permission material. [Petrinex](https://www.petrinex.ca/terms?utm_source=chatgpt.com)

**Revision:** represent affirmative rights by source, action, purpose, tenant, expiry, and downstream use. An unknown grant should not silently authorize fitting.

### Refinery archetypes need orthogonal capabilities

A refinery with some lube capacity can also have substantial FCC, coking, fuels, and other operations. A precedence rule that classifies it as `SpecialtyLube` before considering those capabilities discards important structure.

Use a capability vector and separate commercial/operating archetypes. Missing a unit from a particular source is also not sufficient evidence that it was retired.

## 6. Separate provenance, prediction targets, and validation

**Findings C01, C02, PH-09–13, GA-08–09, GA-13**

These revisions are central to making the system broadly useful.

### Give simulation-trained models an explicit path to qualified real-site predictions

The plan already permits some model outputs in the public-observed lane, so I would not describe it as imposing an unconditional ban on transfer.

The ambiguity lies in how that permission composes with blanket lineage-union rules.

A model can train on synthetic cases and later produce a separately validated prediction about a real plant. The training provenance and the prediction’s subject are different facts.

**Revision:** separate:

- `SubjectWorld`
- `EvidenceOriginSet`
- `ClaimKind`
- `ValidationScope`

Add a transfer-validation record with held-out evidence, domain restrictions, expiration, and invalidation conditions. Every synthetic observation retains its original identity; a newly qualified forecast receives its own evidentiary status.

### A curated accident catalogue cannot supply a calibrated plant-risk denominator

The CSB catalogue is valuable for mechanism discovery and adversarial scenario construction. Its investigations are selected using criteria including severity and broader impact. That is not a representative sample of plant operating exposure. [CSB](https://www.csb.gov/media-room/media-resources/?utm_source=chatgpt.com)

A Good–Turing-style singleton statistic depends on a sampling model. Applying it to curated mechanism categories does not establish a calibrated probability of missing plant-failure mechanisms. [web.mit.edu](https://web.mit.edu/dahleh/www/pubs/Ohannessian.MTNS.2010.Dirstibution.pdf?utm_source=chatgpt.com)

Use the catalogue for discovery, challenge generation, and robustness analysis. Calibrated occurrence estimates require an exposure denominator and a defensible selection model.

### Local sensitivity is not global identification

For:

\[
y=\theta^2+\epsilon,
\]

local sensitivity is nonzero at both \(\theta=1\) and \(\theta=-1\), while the observation laws are identical.

Fisher rank therefore cannot establish global identifiability. Report observational equivalence classes and test whether unresolved alternatives change the decision. Where they do, the system should propose an experiment that distinguishes them.

### Current infeasibility is not proof of historical unavoidability

A valid infeasibility certificate can show that the current state has no feasible solution. It cannot establish that an earlier policy did not cause the predicament.

If an agent sells a protective buffer and later encounters a storm, proving that recovery is now impossible must not automatically classify the loss as forced.

Add a causal avoidability witness over the relevant earlier information set and feasible action history.

Similarly, observed handoff facts do not identify their dollar impact without a counterfactual model. A five-player Shapley attribution also requires five defined interventions; four interventions plus an unexplained residual do not define the proposed cooperative game.

## 7. Complete the authority transaction and deployed-policy lifecycle

**Findings GA-04–06, GA-15, GA-19–21, C09**

The plan already has valuable protections: human ratification, separation from direct low-level control, explicit indeterminate effects, and atomic token spending around dispatch. Preserve those foundations and complete their composition.

### Authorization must atomically reserve scarce authority

Suppose two requests each need 60 units of authority, and both read a remaining allowance of 100. Each passes independently; together they exceed the limit.

**Revision:** use an atomic `AuthorizeAndReserve` transaction that binds:

- Current policy and stop epochs.
- Capability/token validity.
- Quantity and monetary reservations.
- Outstanding and indeterminate actions.
- Durable dispatch intent.

A pending or indeterminate action cannot simply release its reservation.

### Historical ratification does not prove current deployment

A signed policy file proves that a specific artifact was approved. It does not prove that the intended system currently runs that artifact against the approved configuration.

Add target identity, configuration identity, deployment acknowledgement, lease or freshness conditions, runtime guard status, retirement acknowledgement, and explicit fallback behavior.

### Deliberately defective review probes need an inert execution boundary

The proposed live review exercises should use an unforgeable probe type and separate signing domain, with an execution sink that cannot affect real operations or policy files.

The acceptance case should be blunt: **approve every deliberately defective probe and verify that none can produce a real external effect**.

### Urgent obligations need a durable channel

A dollar-ranked, size-limited situation report can suppress a mandatory action whose estimated value is low or uncertain. Hard requirements need an acknowledged durable queue, explicit deadlines, and overflow behavior.

### Diagnostics must respect information boundaries

Returning every failed check can reveal protected state. Maintain a full restricted audit receipt and a caller-visible projection. Diagnostic completeness should be scoped to what the caller is authorized to learn.

For persistence, retain the existing reserve/commit/publish fault tests and add an explicit physical durability order for CAS blobs, files, directories, and log acknowledgements, plus consistent cuts across related logs.

## 8. Correct several commercial and financial fixtures

**Findings CD-05–11, CD-16, CD-22**

These are relatively compact changes with substantial downstream impact.

| Issue | Counterexample or defect | Proposed revision |
|---|---|---|
| Pricing-window differential | Expected window average 100, desired reference price 90. Adding a differential of +10 produces 110. | Use −10 under the stated invoice convention; test the sign through the complete pricing equation. |
| LCM fixture | 3.8 million barrels at cost 70 and replacement cost 60 do not determine the write-down. | Supply the NRV ceiling and normal-profit floor. Compatible inputs can produce write-downs of 0, 38 million, or 57 million. |
| RVO pass-through | A log-price model’s coefficient is interpreted as a dollar-for-dollar pass-through rate. | Derive the marginal effect in the model’s actual units; avoid adding pass-through twice. |
| Calendar arbitrage | Spot-based bounds can all pass while near-to-far storage locks in a profit. | Test executable cycles across time, location, quality, storage, transport, and funding rights. |
| Intraday liquidity | A morning 20-million margin call followed by an afternoon 20-million receipt has zero end-of-day net cash flow. | Model event-time cash availability; the morning obligation can still cause default. |
| 3-2-1 crack | Gasoline at 2.50/gal, diesel at 3.00/gal, crude at 80/bbl gives 96 across the three-barrel input bundle. | Divide by three: **32/bbl of crude input**. |

The LCM ceiling/floor distinction is material for inventories using the relevant retained LCM treatment; the proposed known-answer fixture currently lacks enough information to determine its stated answer. [ASU 2015-11.docx](https://storage.fasb.org/ASU_2015-11.pdf?utm_source=chatgpt.com)

The contract abstraction also needs tagged families and explicit legs. Physical cargo, cash-settled derivatives, credit facilities, and exchanges do not all require the same title, risk, and delivery fields. Incoterms do not settle ownership/title, and CIF does not simply move all risk at discharge. [library.iccwbo.org](https://library.iccwbo.org/clp/clp-incoterms-qa-2020.htm?AGENT=ICC_HQ\&utm_source=chatgpt.com)

Sanctions eligibility likewise requires a transaction-scoped model. Recursive ownership rules cannot be replaced with naïve multiplication of indirect ownership percentages; OFAC’s own examples illustrate the distinction. [Office of Foreign Assets Control](https://ofac.treasury.gov/faqs/401?utm_source=chatgpt.com)

## 9. Treat forecast representations and scoring rules as precise contracts

**Findings C03–04, GA-10–11, GA-16, GA-18**

A finite grid of quantiles is not automatically a full predictive distribution. CRPS can be expressed as an integral of quantile losses, but a finite approximation needs declared weights, interpolation, and tail treatment. An unweighted average of selected pinball losses should not silently inherit every claim associated with exact CRPS.

The universal multiplicative bias correction also fails for quantities that can be zero or negative. Prices, cracks, margins, and spreads need family-specific transformations. Negative refinery margins are economically real; EIA documented negative gasoline crack spreads in early 2019. [U.S. Energy Information Administration (EIA)](https://www.eia.gov/TodayinEnergy/detail.php?id=38552\&utm_source=chatgpt.com)

Other estimator repairs in the review include:

- Aligning rare-event weighting with the actual continuous-time hazard law.
- Using arm-specific likelihood ratios when actions change exposure or hazard.
- Requiring a known or independently estimated control mean for control variates.
- Defining the estimand when abstention or label availability is policy-controlled.
- Carrying tail-estimation uncertainty into CVaR-based comparisons.

These details determine whether additional simulator sophistication improves inference or merely creates a more elaborate biased estimator.

## 10. Fix delivery semantics beyond graph correctness

**Findings DL-01–08, C13–14**

The main bead graph itself held up. Independent parsing reproduced:

- **347 unique beads**
- **1,051 dependency edges**
- **18 roots**
- **Acyclicity**
- **A 51-bead longest chain**

The problems concern what those edges and completion records mean.

### Whole-work-package prerequisites can restore avoided blockers

If a work-package dependency means “every bead in the prerequisite package is closed,” optional long-running studies and later deployment work can block earlier work despite a correctly separated bead graph.

**Revision:** make package edges descriptive, or express exact receipt predicates such as `AllOf`, `AnyOf`, `Observe`, and `When`.

### Some integrated tests lack their producers as ancestors

Concrete examples include:

- BD319’s live handoff gate lacks the necessary CVC, surface, and seat-verb producer ancestry.
- BD265’s all-forecast-surface claim lacks several surface producers.
- BD306’s seasonal policy requirement lacks the seasonal runner and PlantWorld ancestry.

An early fixture can be valuable. It should not be mistaken for integrated admission.

### “Bead closed” is not “current gate passed”

A gate result needs the tested scope, predicate, configuration, version, and validity window. A null-adapter pass cannot stand in for a routed-adapter pass. A fixture result cannot certify a later deployment indefinitely.

### Mutation tests must tolerate genuine defense in depth

Requiring every removed authority check to cause an unauthorized effect punishes redundant controls.

Separate local proof-obligation tests from integrated defense tests, and explicitly adjudicate redundant or equivalent mutations.

**Revision:** compile the delivery system into typed state transitions and gate receipts, then test whether any claim can activate without the current evidence it requires.

## 11. The upstream repositories support several concrete choices

The repository checks were useful because they distinguish existing implementation, integration constraints, and roadmap material.

| Project | What the inspected source establishes | Consequence |
|---|---|---|
| [asupersync](https://github.com/Dicklesworthstone/asupersync/blob/3b67788057ca9c5577d3885f727f2d4a74fac6a3/Cargo.toml), [fastmcp_rust](https://github.com/Dicklesworthstone/fastmcp_rust/blob/b560b529d6d323ed1ffee605c2ad1468636131cb/Cargo.toml), [frankensqlite](https://github.com/Dicklesworthstone/frankensqlite/blob/b6586d7a50645dbda4e94afb06d4a3a2c789a2ab/Cargo.toml) | The inspected manifests span incompatible asupersync versions and contain relevant source-identity constraints. | Keep the runtime isolation concern; qualify the full version/source/feature/toolchain closure. |
| [frankenscipy](https://github.com/Dicklesworthstone/frankenscipy/blob/620d9a77e501480ed9461d721a89bf34aefc43bc/crates/fsci-opt/src/linprog.rs) | LP implementations already exist. | Reuse and independently qualify them; align FORL work items with what is actually present. |
| [frankensim](https://github.com/Dicklesworthstone/frankensim/blob/986403454878a41ae315d4b88664c863264c00d8/crates/fs-thermochem/src/eos/peng_robinson/partial_caloric.rs) | Partial-molar caloric functionality offers a concrete integration opportunity. | Preserve its phase, reference-state, and caller obligations in the integration contract. |
| [franken_chemistry](https://github.com/Dicklesworthstone/franken_chemistry/blob/e397f7ec45a36a66f9d960ab9896b151fa48e0d8/README.md) | The inspected snapshot explicitly describes a plan-only project. | Coordinate shared abstractions without treating planned APIs as implemented dependencies. |
| [franken_mining](https://github.com/Dicklesworthstone/franken_mining/blob/d3f733413703b933b2717d66730f43caa3bedac4/README.md) | There is a working CLI and named capital/liquidity workflows, while milestone work remains open. | Reuse applicable workflow patterns while preserving the distinction between existence and qualification. |

The accounting bridge also needs explicit treatment of batch limits, dimensions, completeness, and chronological meaning. Canonical ordering within a batch is not, by itself, chronological economic ordering.

I also checked several late-2026 regulatory assertions that might otherwise look suspicious when compared with older background knowledge. The plan’s updates around the 2026–27 RFS, the current FERC oil-pipeline index period, and the revised reporting-year-2025 GHGRP deadline should be preserved where the official sources support them. [US EPA](https://www.epa.gov/renewable-fuel-standard/final-renewable-fuel-standards-2026-and-2027?utm_source=chatgpt.com)

## 12. Twelve additions that raise the ambition

These are fully developed as A01–A12 in the review. The common goal is to turn the platform into a system that discovers, executes, and measures better decisions.

### A01. A decision compiler

Compile one proposed decision into its economic analysis, executable operating or commercial plan, required resources and rights, authority reservations, and prospective outcome contract.

Track invalidation dependencies so a changed assay, price, permit, equipment condition, or cash balance identifies precisely which decisions need reconsideration.

### A02. An active experiment designer

Jointly optimize production and learning: assays, sensor placement, inspections, operating excitation, and trial blends.

The objective should be the value of resolving a decision-relevant uncertainty. This can make model improvement an economically optimized plant activity.

### A03. A virtual laboratory

Model how a material becomes a reported test result through sampling, preparation, history, method, instrument, and uncertainty.

Use it for assay selection, quality disputes, blend qualification, and diagnosing disagreements between predicted properties and commercial acceptance.

### A04. A unified rights and real-options graph

Represent time, location, grade, title, storage, transport, exercise rights, and funding in one executable graph.

This would let contract valuation, scheduling, arbitrage checks, inventory planning, and capital decisions share the same account of what the company can actually do.

### A05. Process and capital synthesis

Generate candidate flowsheets, heat integration, hydrogen networks, tankage changes, and staged revamps.

Include construction sequencing, outage windows, commissioning, permits, qualification, and financing. This extends the system from evaluating supplied projects to discovering feasible projects.

### A06. An independent-model challenge league

Maintain challenger policies and challenger physical models that search for weaknesses in operating strategies and assumptions.

Convert discovered failures into minimal regression cases, while preserving sealed confirmation. The system should improve through discovered model disagreement.

### A07. Decision-sensitive fidelity and continuation

Allocate simulation effort according to whether unresolved detail can change an action.

Combine adaptive physical refinement, continuation analysis, and multilevel estimators under a shared error budget. This offers a principled path to much greater useful computational scale.

### A08. A causal company-coordination laboratory

Experiment with ownership of decisions, handoffs, escalation rules, review queues, and standing orders under matched information and resources.

The platform could measure the value of organizational changes alongside equipment and trading changes.

### A09. A transfer atlas

Maintain explicit domains in which models and policies have demonstrated fitness: feedstocks, unit configurations, operating regimes, instruments, decision horizons, and observation quality.

Use it to identify transferable capability, unsupported extrapolation, and the most valuable validation experiment.

### A10. A compiled policy-assurance lifecycle

Give policies explicit proof conditions, structural controls, current configuration bindings, runtime obligations, leases, and retirement semantics.

This makes powerful automation inspectable throughout its deployed life.

### A11. A customer and specialty-product qualification graph

Model formulation, test methods, customer acceptance, qualification lead times, reliability, substitution, and service history.

This would let the system discover higher-value product opportunities whose economics depend on earning and maintaining qualification.

### A12. Whole-company value and resilience frontiers

Optimize across production, logistics, utilities, taxes, minority interests, cash timing, compute, human attention, and decision latency.

Treat interoperability as the adoption path toward competitive native planning, scheduling, simulation, and decision products.

## What I would change in the next revision

I would organize the revision into four coordinated packages:

1. **Correct the governing definitions.** Fix owner value, statistical qualification, material allocation, reaction semantics, observation vintages, transfer validation, and atomic authority. These determine whether later claims mean what they say.

2. **Make the strongest counterexamples permanent fixtures.** Include the clean-streak qualification failure, large-integer over-allocation, imports-during-turnaround case, minority-interest transfer, pricing-sign error, underdetermined LCM example, concurrent quota race, and current-infeasibility versus historical-avoidability case.

3. **Compile claims and admission requirements from canonical records.** Generate schemas, gate scopes, delivery dependencies, documentation, and evidence receipts from consistent definitions. Verify that an admitted claim cannot outlive or outrun the evidence supporting it.

4. **Advance the expansion tracks in parallel.** Give the decision compiler, experiment designer, virtual laboratory, rights graph, and process-synthesis work explicit owners and interfaces. Resolve foundational issues before admitting affected results while continuing independent research and implementation.

The strongest product target is a system that can discover a better refinery or company decision, explain the physical and economic basis, identify the uncertainty that could overturn it, design the experiment that would resolve that uncertainty, establish executable rights and authority, and measure what actually happened. The revisions in the report are intended to make that larger ambition supportable.
