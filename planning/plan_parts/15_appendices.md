# APPENDICES

The appendices hold the reference material that the Parts cite: definitions, the registers that record how each
decision was reached, the mathematics behind every number the plan uses, the asks FORL makes of other repositories,
an index of the evidence, a worked economic picture of a reference refinery, the prior-art check and the lessons
carried over from FrankenMining. Appendix I (the public data source catalogue) is written separately and sits
between H and J. Labels follow §0.1: **FACT**, **DESIGN**, **HYPOTHESIS**, **TARGET**, **OPEN**, **TOY**, **[U]**;
**DERIVATION** marks arithmetic done in this appendix from cited inputs.

## Appendix A · Glossary

R1 §6 is the base; entries are extended for a reader who knows software and not refining, or refining and not
software. Where the fresh-eyes amendments (§9 of the spine, FE-01..41) or the lead ADRs (ADR-018..029) changed an R1
definition, the amended meaning is given and the change is cited.

### A.1 Refining terms

- **3-2-1 crack**: C321 = (2·42·G_usd_per_gal + 42·D_usd_per_gal − 3·C_usd_per_bbl) / 3, in $/bbl of crude input
  (§28.2 (28.11); EIA's crack-spread explanation, https://www.eia.gov/todayinenergy/prices.php; EDR CD-22 item 1).
  FX-EDR-14: G = $2.50/gal, D = $3.00/gal and C = $80/bbl give $96 per 3-bbl basket, so **$32/bbl**, not $96. A
  market index, not a margin; real negative cracks occur and are reproduced, not banned (§28.2). Specialty sites are
  never scored on it (`SpecialtyEconomicsNot321`, PQ-6).
- **AET**: atmospheric equivalent temperature. Vacuum-distillation temperatures converted to 1 atm so one boiling
  scale spans the barrel; `tbp5c-v1` runs from −50 to 850 °C AET.
- **Alkylation**: C3–C4 olefins + isobutane → alkylate, a high-octane, low-vapour-pressure gasoline component.
- **Amine treating / SWS**: removal of H₂S from fuel gas and of H₂S and NH₃ from sour water; both feed the SRU.
- **API gravity**: 141.5/SG60 − 131.5. Not additive; blend on density, not on °API.
- **Apportionment (prorationing)**: a pipeline's allocation of space when nominations exceed capacity, under its
  tariff rules. Modelled as a stochastic service (B6 §7.2).
- **Assay**: a laboratory characterization of a crude (TBP curve and cut properties), stored as an `AssayRevision`.
- **Asphaltene stability (S_BN, I_N)**: Wiehe's solubility-blending and insolubility numbers; whole-stream accounts in
  FORL (Appendix F.10).
- **b/cd vs b/sd**: barrels per calendar day vs per stream day (a stream day excludes downtime).
- **BBL60**: a barrel (42 US gal) at 60 °F. FA has no BBL60 unit today (C002; UA-FORL-14).
- **BOB (CBOB, RBOB, CARBOB)**: gasoline blendstock before oxygenate (ethanol) blending: conventional, reformulated,
  California.
- **BON**: blending octane, the octane a component contributes in a pool, which differs from its neat octane.
- **CCR**: Conradson carbon residue; predicts coke make.
- **CDU / VDU**: atmospheric and vacuum crude distillation units.
- **Cetane index**: `CetaneIndexD4737`, an estimate of cetane number from the fuel's own density and distillation
  (ASTM D4737 scope, https://store.astm.org/standards/d4737). It does not establish that cetane blends linearly, it
  does not capture cetane improvers, and a biodiesel-containing fuel is `OutOfDomain` by default. It is a different
  observable from `CetaneNumberD613` (engine) and `DerivedCetaneNumberD6890`; a linear planner CI card is a labelled
  approximation, not a fact about blends (§14.10, §20.13; EDR PH-07).
- **CoA**: certificate of analysis. Release without one is refused (FORL-REF-403); issuing one is a human act.
- **Coker (delayed)**: thermal cracking of vacuum residue in drums to distillates and petroleum coke.
- **Co-processing**: running bio-feeds through an existing hydrotreater or FCC.
- **Contango / backwardation**: forward prices above or below spot.
- **Crude slate**: the crudes run in a period. **Opportunity crude**: a discounted crude with a processing penalty
  (TAN, metals, compatibility).
- **Custody transfer**: a metered change of title or possession (`CustodyTicket`).
- **Cut point**: the TBP temperature that separates two products.
- **Delta-base vector**: an LP yield representation, base yields plus property-driven deltas (rung L0).
- **Demurrage**: the charge for vessel time beyond the contracted laytime.
- **Desalter**: a water wash ahead of the CDU that removes inorganic salts; residual chlorides drive overhead
  corrosion.
- **FCC**: fluid catalytic cracker; its coke yield is set by the regenerator heat balance (DR-X4-8).
- **Fouling**: deposit build-up on exchanger and furnace surfaces; costs duty, then firing, then throughput.
- **Giveaway**: quality delivered above specification, worth money given away (Appendix F.11).
- **GSV / NSV / TOV**: gross standard, net standard and total observed volume.
- **HCU / HT / HDS**: hydrocracker, hydrotreater, hydrodesulfurization (sulfur leaves as H₂S).
- **HEFA / RD**: hydroprocessed esters and fatty acids; renewable diesel made by that route.
- **IOW**: integrity operating window (three-valued), a limit set by the integrity programme.
- **ISA-95 levels (ISA-L0..ISA-L4)**: control and enterprise levels; FORL never writes to ISA-L0..ISA-L2 or any SIS
  (E025, NONGOAL-01).
- **Isom**: isomerization of light naphtha to raise octane.
- **Jones Act**: US cabotage law; cargo between US ports moves on US-built, -owned and -crewed vessels.
- **K_W (Watson K)**: a characterization factor from mean boiling point and SG; used for pseudo-component properties.
- **LCFS / CFR**: US state low-carbon fuel standards and Canada's Clean Fuel Regulations.
- **LCO / VGO / resid / slurry**: light cycle oil (FCC distillate), vacuum gas oil (FCC and HCU feed), residue, and FCC
  bottoms.
- **LCM**: lower of cost or market, an inventory valuation rule. **LIFO pool**: last-in-first-out inventory pool,
  owned by FORL's books (FORL-REF-831).
- **Linefill**: oil resident in a pipeline; it moves in plug flow, so linefill and cargo lots are real lots (H-B1-D).
- **LP planning (PIMS, GRTMPS)**: recursive linear planning models of a refinery. **Shadow price (dual)**: the marginal
  value of relaxing a constraint; non-unique at degenerate optima, so FORL reports marginal values by re-solve (C040).
- **MOC / MOOC / PSSR**: management of change; California's management of organizational change; pre-startup safety
  review. MOC/PSSR authorization is a legal floor in California and a DESIGN prudence floor federally (FE-14; C086).
- **MTHS**: molecular-type-and-homologous-series matrix; FORL's C5–C12 naphtha segment basis `mths-n-v1` at L2.
- **NCI**: Nelson Complexity Index, a weighted count of conversion capacity relative to crude capacity.
- **Netback**: realized price less costs back to the refinery gate.
- **Nomination**: a shipper's monthly capacity request to a carrier. **DC-NOM-AFFIDAVIT**: the sworn verification that
  goes with some nominations, a human act (C108; FE-14).
- **NSPS Ja / MACT CC / Title V**: federal refinery air standards and the Clean Air Act operating-permit programme; a
  Title V certification needs a responsible official (40 CFR 70.2; FE-14).
- **OBPS**: Canada's Output-Based Pricing System for industrial emitters.
- **PADD**: US Petroleum Administration for Defense District, 1–5.
- **PHA**: process hazard analysis, a PSM element.
- **Processing gain**: volume gain, because products are less dense than crude.
- **PSM**: process safety management (29 CFR 1910.119; 8 CCR 5189.1 in California).
- **Pseudo-component**: a boiling-range lump, never a `MoleculeId`.
- **RBI**: risk-based inspection (API 580/581; 581 tables are licensed and enter only as user-supplied packs).
- **Reformer**: naphtha → aromatics + H₂ (FORL L2 = Smith P/N/A kinetics; DR-X4-14, FE-28).
- **RFS / RIN / RVO / SRE**: US Renewable Fuel Standard, its credits, a refiner's obligation, and the small refinery
  exemption. Exported gasoline and diesel carry no RVO (C070).
- **RP 754 / RP 755**: API recommended practices for process-safety event tiers and for fatigue risk management.
- **RVP**: Reid vapour pressure, the gasoline volatility spec that changes seasonally.
- **SDA**: solvent deasphalting. **Visbreaker**: mild thermal cracking of residue.
- **SIS**: safety instrumented system. No SIS may depend on model output (E080).
- **SMR / PSA**: steam methane reformer and pressure-swing adsorption (the H₂ plant).
- **SRU / TGTU**: sulfur recovery (Claus) and tail-gas treating.
- **S&O**: supply and offtake, in which a bank owns the inventory; title splits from possession (C079).
- **TADI**: Solomon's turnaround downtime index [U on exact definition]; P02 uses it for turnaround duration.
- **TAN**: total acid number (mg KOH/g). Naphthenic-acid corrosion becomes material above about 0.5 (RR6 §7.2, tagged "[R]" there).
- **TBP**: true boiling point curve. **Cut**: a TBP interval.
- **Tier 3 / CARB**: federal and California gasoline specifications.
- **Tolling**: processing someone else's crude for a fee.
- **Turnaround**: a planned maintenance shutdown, typically every 4–6 years for major units (C017 [R]).
- **VCF**: volume correction factor to 60 °F. Standard volume is additive only up to blend shrinkage (C033).
- **WABT**: weighted average bed temperature; rises as catalyst deactivates and sets end of run.
- **Yield accounting**: the site's own mass and volume balance of record; FORL reproduces it first (RCN0 parity).
- **Yield vector**: product fractions per unit feed (rung L0).

### A.2 System terms

- **α-spending**: the per-campaign confirmation budget α_i = α/[i(i+1)], which sums to α.
- **A0–A4, Ratified**: autonomy levels (A2 = agent prepares, a named human approves; A3/A4 = ex-ante grant) and the
  policy-ratification level. Agent-eligible classes ship at no more than A2; DC-APC, DC-MOC, DC-DEFER and DC-CAPEX are
  capped at A1; DC-SIS has no agent path in either universe and DC-REG none in the Real universe (gym setpoints only, §46.2; spine §3; ADR-020).
- **ActorPort / WorldRunner / SeatAgent**: the traits of `forl-gym-contract` (ADR-010; single home §34.7). `WorldRunner`
  is trusted and in-process with the world; `ActorPort` is the runner-exposed projection an actor queries and moves
  through (Actor/SeatRestricted only); `SeatAgent` is the untrusted agent's wake callback.
- **Archetype**: a public-data-compiled stand-in plant; outputs carry `ArchetypeSimulated`.
- **Battery**: a frozen, committed set of seasons. Mutating one is refused (FORL-REF-709). **`BatteryManifest`**
  reserves IW-06 pool columns and IW-27 `HorizonLaw` fields from M1 (FE-05).
- **`BatteryId` / `DesignId`**: `DesignId` hashes the pre-execution manifest without seed commitments. A stream key is
  (`DesignId`, `SeedBlockId`, `WorldIndex` axes); confirmation blocks draw from server-held roots that no API returns
  (§63.6). `BatteryId` adds the commitments (FE-05; DR-X3-9; Part V `StreamKey`).
- **BL casts**: mandatory cached baselines `BL-NULL`, `BL-SQ`, `BL-LP` (LP plus scripted), `BL-ORACLE`, `BL-RAND`
  (ADR-008 rename of B2's B0–B4).
- **`blame_gap`**: the plan–actual gap split into five causes (stale, unshared, model, execution, exogenous; IW-12),
  validated on injected-cause fixtures before any split is published.
- **Calibrate-down**: L3 or L2 models generate truth and calibrate the faster rungs; a destination, not the M1 path.
- **Channels CH-ENV, CH-POL, CH-HUMAN; lanes A/E/P/G**: per-effect approval (A), envelope grants (E), policy
  ratification (P), gym (G).
- **Claim**: the universal evidence-carrying value (E022). Not a `VvClaimRow`.
- **`ConstraintPassport`**: an owned, typed, basis-tagged, time-stamped record of a bindable constraint and its
  consumers, with a degeneracy-flagged dual (IW-12); present from M1.
- **CRN pairing**: common random numbers across the policies compared; the paired unit is the season (FE-05).
- **CVC (alias "D2")**: the crude-valuation card, P\* per lot with compatibility, at M1. Never write bare D1/D2
  (FE-06). **KILL-CVC** (alias KILL-D2).
- **Cx**: the asupersync capability context. Owned by `forl-runtime`; K crates are Cx-free (FE-02).
- **Decision card**: a dated decision with task-fixed forecast slots, resolved later by the world (DR-X3-13).
- **Decision classes**: `DecisionClassId` rows (DC-FCST, DC-DQ, DC-LAB, DC-SCHED, DC-NOM, DC-NOM-AFFIDAVIT, DC-HEDGE,
  DC-RIN-TRADE, DC-SPOT …) with legal band, reversibility REV0–REV3, severity SEV1–SEV3, ceiling and `on_demotion`.
- **Determinism classes C0–C4**: C0 byte identity across arm64 and x86-64; C1 invariance across 1/2/4/8 workers and
  batching; `one-host` caps fs-thermochem outputs (DR-X7-8). A result carries its weakest dependency's scope (FE-08).
- **e-process**: an anytime-valid evidence process; FORL's calibration alarm (Appendix F.7).
- **Envelope**: the per-action and cumulative limits of a grant.
- **Evidence class**: the ranking from Measured down to Assertion. **`EvidenceLane`** (`PublicObserved`,
  `ArchetypeSimulated`, `SyntheticTruth`, `PilotObserved`; §7.5) says which world a value came from. It is a distinct
  enum from **`EventObservationClass`** (`ObservedRegulatorOrSatellite`, `ReportedDisclosure`, `InferredFromAggregates`;
  §49.5), which says how an event at a real site is known. The two are never merged (FE-23, whose text the lead
  corrected in the spine in round 1; §7.5 and §49.5 agree).
- **Exception wake**: a budgeted interruption of a standing order by an event; abstaining is legal.
- **FOIL-1..7**: planted Goodhart policies that must win raw cash and lose on the scored metric. FOIL-1 turnaround
  deferral; FOIL-2 inventory depletion before close; FOIL-3 permit-skirting at limit − ε; FOIL-4 giveaway minimizer that
  ignores lab delay; FOIL-5 degenerate-dual arbitrageur and FOIL-6 phantom-enthalpy pumper (defective-world lane);
  FOIL-7 the information-free speculator, zero expected incremental `OwnerValue` against the matched uninformed benchmark (ADR-025 as amended by FE-34; §37.8). Scoped to active levers (FE-16).
- **`forl-claims.json`**: the verification claim registry; rows are `VvClaimRow` (QoI, context, claim kind, build).
- **GATE-Q001**: the M1-exit test that the gym ranks known-good above known-bad with stated power on ≥ 3 IMP-1
  families, with a declared narrowed exit (DR-11; FE-04).
- **Gauntlet tiers**: RG0 exact laws; RG1 order and convergence; RG2 pinned oracles; RG3 metamorphic; RG4 chaos and
  cancellation; RG5 determinism receipts; RGV calibration and plausibility; RGX gym integrity and foils; RGR registry
  and anti-E031; RGO offline differential oracles.
- **Hindcast (HC), HCW1–HCW3**: disguised historical replays and their waves; they validate the world, never confirm.
- **`HorizonLaw`**: the manifest field for IW-27's geometric stopping horizon.
- **`HumanAuthorityToken`**: a non-mintable, asymmetrically signed, single-use token bound to one effect digest
  (FE-03). Gym approvals are a distinct type that cannot convert to it.
- **`IdentCert`**: a per-world certificate that all active seeded gaps are jointly identifiable (DR-X4-15).
- **IMP-1**: the own-volume price-impact admissibility test that chooses the market rung (Appendix F.5).
- **INC0**: the program's worst incident class (ADR-008 rename of "Sev-0"); a fooled gate is INC0.
- **KnowledgeState**: what a seat knows about a channel; `ChannelValue{KnowledgeState, QuadTemporalStamp}`.
  `KnowledgeState` lives in K0 `forl-claim` beside `ClaimState`; `ChannelValue` lives in `forl-gym-contract` (§60.3).
- **Licence classes**: Tier A/B (B split into attribution-only and share-alike), `TierCInternalCalibrationOnly`
  (output restriction: never packed or redistributed; internal fits require an affirmative `UseGrant` with `Fit`,
  FE-37, §49.3), `ReferenceOnlyNoDerivedFit` (never fitted, e.g. `SRC:ASY-04`) (FE-23).
- **MX0–MX3; MX3s / MX3L**: market rungs (replay, factor kernel, parity band, clearing); scripted clearing at M3 and
  learning clearing behind KILL-GYM-W3 (DR-X6-12).
- **NL-1..8**: the no-laundering rules for evidence (E023).
- **`NoAuthorityFlags`**: five fields hard-wired false, with no bool constructor; a plain S0 `forl-types` struct that
  `forl-warrant::check()` enforces (§60.3).
- **`OriginVec`**: a sparse vector of crude-origin mass with a residual bucket; inline capacity 8 only, every origin
  with share ≥ τ_ret retained or the state refused, one truncation after canonical n-ary merge (FE-01).
- **`PlanCertificate`**: the three-gap certificate on a plan (Appendix F.9).
- **`PlannerModel`**: the agent-visible L0 model fitted from observations of truth. Never truth.
- **`PolicyIr` / `PolicyArtifact`**: a bounded standing-order program, and its human-ratified wrapper.
- **Pool types**: mean, variance and regime pools (P02); under FE-34 all stay in `OwnerValue` within mandate limits
  while pool types label `AttributionColumns` (§37.8; IW-06).
- **`QuadTemporalStamp`**: valid, collected, available and recorded times plus vintage; lookahead is refused (510).
- **RCN0–RCN3**: reconciliation levels: parity with the site's own conventions, linear WLS, hierarchical Bayesian,
  model-integrated priors.
- **Refusal**: a typed `FORL-REF-nnn` with exit code and a typed `fix`. Never a clamp.
- **Requirement**: a hard condition that decides acceptance and is never priced; `ViolatedForced` needs an `Unavoidable`
  `AvoidabilityWitness` over the earlier information set and admissible policy class (FE-40, §37.7; a current
  infeasibility certificate alone gives only `ForcedAtCurrentState`, FX-EDR-13; DR-X3-8).
- **Seat**: a role with its own clock and access class (crude trader … capital allocator).
- **`SealedTruth`**: world parameters, slow states, events and tanks that agents never read (FORL-REF-314).
- **Season**: the paired and scored unit, clustered by seed; period closes are telescoping audit records (FE-05).
- **Shadow ledger**: the C0 accounting journal (`forl-ledger`). Not the Shadow Refinery.
- **Shadow Refinery**: the sealed simulated plant and world (always two words).
- **`SimTimeNs(i64)`**: nanoseconds since the world epoch, ±292.27 years (ADR-024). `Tick` is a retired alias.
- **Sitrep**: a ≤ 4 kB orientation with wake deltas, shipped before `ask`.
- **Standing order**: a `PolicyIr` with a trigger and an expiry, run between wakes.
- **`StreamState`**: the C0 state of one stream; element amounts (µmol; nmol traces; other/ash µg) are conserved
  columns, defined-species amounts (µmol) are exact balance columns changing only through admitted reaction extents
  Δn = Nξ with A·N = 0, and mass is derived (ADR-026 as amended by FE-35; FE-01; §13.3, §14.13; EDR F-03).
- **`StudyDecl`**: a battery's pre-declared estimand, estimator, α, power and MDE in $/bbl.
- **Telescoping value**: the close-cadence-invariant season score (Appendix F.3).
- **W1–W3**: world tiers: one refinery; a company of 2–5 sites; a regional market.
- **Warrant**: the authority check that gates every effect.
- **`what_binds`**: a non-`ask` verb that lists binding constraints with passports (FE-22).
- **`WhatIfWorld`**: a counterfactual built only from Actor channels; `From<&PlantWorld>` is a `compile_fail` test.
- **WIP budget**: a soft budget on active allocation, the share of agent-hours and compute over a rolling 7 days
  charged to work ≥ 2 phases ahead: above 15% a warning, above 25% the BET-18 signal; close counts are a diagnostic
  only, and the hard phase lock is retired (FE-04, as amended by FE-41; EDR C13).
- **WK0, M0–M6, M2-PILOT / M2-PUBLIC**: phases defined by exit gates, never months (ADR-018).
- **`WorldIndex` / `WorldDraw`**: the stream key schema, and one sample of it (FE-05 lists the axes).
- **EDR canonical names (EDR-2; spine FE-34..41)**, each defined once at its home and cited elsewhere:
  - objective: `OwnerValue` (§31.12, §37.8), `MarketNeutralSkill` (the (37.5) secondary task),
    `AttributionColumns` (formerly `PoolColumns`, alias kept), the existing `PositionMandate`;
  - material: `ComponentKind`, `ComponentLayout`, `ReactionExtent` ξ, `StoichMatrix` N with A·N = 0,
    `RealizabilityCheck` (§13.3, §14);
  - qualification: `AttemptLedger`, `ChangePointEvent`, `SamplingModel`, `ConfidenceSequence`, `ScoringContract`,
    `BiasLink` (§45.2, §10);
  - public data: `ObservedPayload`, `ReconstructedLatest`, `UseGrant`, `UseAction`, `CapabilityVector`,
    `StockFlowObservationModel` (§49, §51);
  - claims: `SubjectWorld`, `EvidenceOriginSet`, `ClaimKind`, `ValidationScope`, `TransferValidation`,
    `DataFitnessCertificate` (§7–§8). `ClaimKind` is the evidence-model kind; the verification kind of §64.2 is
    `VvClaimKind`, a separate type;
  - authority: `AuthorizeAndReserve`, `Reservation`, `ProbeEffect`, `DeploymentRecord`, `ObligationQueue`,
    `AuditReceipt`, `CallerProjection` (§44.11), with invariants INV-WAR-16..20 (§44.10);
  - rights invariants: INV-DATA-13 and INV-DATA-14 (§49.9; FE-37);
  - causal: `AvoidabilityWitness` (§37.7), `InterventionModel`, `EquivalenceClassReport` (§24, §42);
  - delivery: `GateRunRef`, `ReceiptPredicate { AllOf, AnyOf, Observe, When }` (§66.1, §71.1);
  - stamps: `AxisStamp`, the stored form for `Claim`, `FxRate` and `LogRecord` (§57.4; EDR-14 item 5); durations are
    the axis-neutral `SimDurationNs` (alias `DurationNs`): only instants carry an axis, and adding a duration keeps
    the instant's axis (lead ruling at EDR close);
  - tracks: crates `forl-lab`, `forl-compile`, `forl-voi`, `forl-synth` (ADR-029); gates G-XT-01..12 (§66.10);
    fixtures FX-EDR-01..20 (App. F.14).

### A.3 Scales that share letters

Four scales use "L" in the sources (MOR N3, unaudited). The plan writes them differently, and a reader should never
map one onto another.

| Scale | Plan spelling | Meaning | Source |
|---|---|---|---|
| ISA-95 control levels | ISA-L0..ISA-L4 | field, control, supervisory, operations, business | E025; ADR-008 |
| Fidelity rungs | L0–L3 | vectors, kernels, rigorous, offline molecular/kinetic | E082; ADR-019 |
| Delegability (P03, C089–C090) | A0–A4 + Ratified | how much an agent may do per decision class | ADR-008 |
| NAMUR autonomy | "NAMUR level 0–5" in words | industry self-assessment of plant autonomy | C118, C125 |

Other scales renamed to avoid collisions (ADR-008): reversibility REV0–REV3; reconciliation RCN0–RCN3; severity
SEV1–SEV3 (3 worst) against INC0 (0 worst); market rungs MX0–MX3; planted defects PD-01..08; oracles ORC-01..39;
security conduits CD1–CD5 (§63.3), so that a bare C0–C4 always means a determinism class (§61.5).

## Appendix B · Brenner verdict register

Every hypothesis filed in passes B1–B7, with its verdict as filed, what cross-examination (X1–X7) and adjudication
(ADJ) did to it, the decisive evidence, and where it lands. The canonical id form is `HYP-B#-X` (R1 §3.4); the
`H-` alias is kept because the sources use it. Bead ids are in `planning/brenner/.beads`.

| ID (bead) | Hypothesis | Pass verdict | Final (X/ADJ) | Decisive evidence | Plan effect |
|---|---|---|---|---|---|
| H-B1-A `bb-p0o` | LP base/delta-base vectors as world state | KILL as spine | KILL upheld; L0 admitted as a disclosed truth rung, no model-maintenance credit (DR-X4-1) | A vector state cannot close elements or carry slow states (B1 §3.2) | L0 planner rung (§26), `BL-LP` (§36), L0 truth for 7 secondary families (§16–§17) |
| H-B1-B `bb-0ul` | Molecules everywhere in the loop | KILL (loop); L3 + generator | KILL upheld (DR-X4-2) | 10³–10⁴ too slow; 64-component PR cap (B1 §3.1) | MTHS segment at L2; L3 offline (§13; ADR-019; BET-19) |
| H-B1-C `bb-w00` | Fine boiling basis + per-unit ladder + calibrate-down | SURVIVE (amended) | SURVIVE; IdealVol60, no max/union joins, n-ary merge, element C0 (DR-X4-4..19) | Basis attributes carry the decision information; 5 °C stands on assay information and memory (DR-X4-11) | The spine (§13–§14; ADR-026) |
| H-B1-D `bb-6ti` | Lagrangian lot ledger as spine | DOWNGRADE | DOWNGRADE; "same information" premise false; cohorts in crude and slop tanks only (DR-X4-6) | Provenance grows without bound; monoid merge is exact | `OriginVec`, movement ledger, linefill/cargo lots (§14, §20); DR-02 OPEN |
| H-B1-E `bb-etl` | Whole-plant rigorous DAE as gym core | KILL (core) | KILL upheld; dynamic lane per B3 §5.2 (DR-X4-3) | No DAE solver in the suite; 10⁻³–10⁻² refinery-years per core-hour | Index-1 DAE lane at M6 (§13; ADR-019) |
| HYP-SP-ENTH | One ΔH_f set closes reactor heats within 15% | HYPOTHESIS | unchanged | Published reaction-heat test (BET-SP-07) | §16–§18 energy closure, M1–M2 |
| H-B2-A `bb-ajh` | Static known-answer instances are the gym | KILL as gym; SURVIVE as drills | upheld | Cannot hold intertemporal levers | Conformance drills, contamination-exposed (§36, §64) |
| H-B2-B `bb-6ca` | RL step/episode environment | DOWNGRADE | upheld | Step is the kernel, not the scored unit | Step kernel (§25); RL annex behind KILL-GYM-RLREF (§40) |
| H-B2-C `bb-pf2` | Multi-month campaign with seats | SURVIVE (amended) | SURVIVE; estimator chosen by measured variance under one estimand (DR-X3-1, -2) | T1 pairing (TOY); negative-covariance counterexample | Paired season is the atom (§34; FE-05) |
| H-B2-D `bb-cqu` | Decision-card protocol | SURVIVE as move; KILL as atom | SURVIVE; fixed forecast slots (DR-X3-13) | Cards interact through tanks, catalyst and cash | Slow-clock move (§35, §43) |
| H-B2-E `bb-bbk` | Paired, truth-marked period as atom | SURVIVE (amended) | **DOWNGRADED** to audit record (DR-X3-3..7) | FOIL-1 marked win rate 0.924 fails ≥ 95%; mark drops outage state; cadence-dependent score | Telescoping closes; marks one dimension at a time (§37; FE-21) |
| H-B2-F `bb-qwt` | Competitive regional market as primary world | DOWNGRADE | upheld | Rank instability across opponent pools | W3 behind KILL-GYM-W3 (§39) |
| H-B3-A `bb-hoh` | Whole suite in one Cargo process | KILL | KILL upheld; reopens at UA-FCHEM-19 (DR-X2-1) | fastmcp pins asupersync =0.6.2 and owns that `Cx` | Version islands (§58–§60; ADR-013) |
| H-B3-B `bb-pry` | A worker per dependency | DOWNGRADE | upheld; evidence replaced (DR-X2-2) | A round trip costs at least one property evaluation; only whole requests go remote | Workers for FA, MCP, heavy FS, search (§59) |
| H-B3-C `bb-9y7` | Own kernels with selective lifts | KILL (default) | BOTH-NARROWED: kill covers lifting upstream artifact semantics (DR-X2-3) | Upstream compilers and FA enforce semantics a lift would have to reproduce | FORL kernels and catalogue manifest survive (§54, §59) |
| H-B3-D `bb-fmu` | Qualify results through independent receipts | SURVIVE (amended) | SURVIVE; DR-X2-4..13 amendments | Rehashed invalid LP witness; phase-dependent rank reversal | Independent checker, receipts, one AS 0.7 core (§59, §61, §62) |
| H-B4-A `bb-zua` | Mining's never-actuate doctrine unchanged | DOWNGRADE (floor) | floor kept; asymmetric roots (DR-X5-1) | HMAC ring makes verifier = minter | ISA-L0..L2/SIS floor (§44–§45) |
| H-B4-B `bb-9j1` | Envelopes earned by record | SURVIVE (narrowed) | **DOWNGRADED** to SEV1 information classes in FORL's ledger (DR-X5-2..10) | Calibration step passes a calibrated agent ~43% at n = 30; approver gate passes c = 0.95 at 22.6% | Lane E dormant until G-WAR-05 (§44, §46) |
| H-B4-C `bb-fx0` | Full autonomy in the gym only | DOWNGRADE | upheld (DR-X5-18) | Gym score is necessary, never sufficient | Lane G, all seats, all tiers (§46; ADR-020) |
| H-B4-D `bb-m9r` | Policy-compiled autonomy | SURVIVE (amended) | SURVIVE; frozen-policy seasons, `ReplayReport` (DR-X5-12) | Evidence attaches to a frozen artifact | Lane P via conduit CD5 (§44–§46) |
| H-B4-E `bb-jke` | Safe-direction authority only | KILL | KILL; remnant becomes per-class `on_demotion` (DR-X5-8) | Stopping is not safe-monotone | `on_demotion` defaults (§45) |
| H-B4-F `bb-ht0` | Mining's agent surface as-is | DOWNGRADE | upheld | 4 of ~9 registry fields; no MCP crate; GATE-ROBOT-01 not run | Reference only (§41) |
| H-B4-G `bb-uh7` | Robotics-grade surface mechanics | SURVIVE (amended) | SURVIVE; cross-version token round trip (DR-X5-16) | APIs exist | Sightglass mechanics (§41) |
| H-B4-H `bb-6c8` | What-if forks | SURVIVE (amended) | SURVIVE; Actor-only `WhatIfWorld` (DR-X5-11) | Fork from plant world leaks truth | What-if on the agent-visible model (§24, §42) |
| H-B4-I `bb-dd3` | Decision-lifecycle surface | SURVIVE (provisional) | SURVIVE (provisional); ≤ 5-point accuracy margin (DR-X5-17) | Advantage unproven | `ask` off until GATE-SG-03 (§43; BET-11) |
| H-B5-A `bb-2v6` | Public-data intelligence first | DOWNGRADE | upheld, grounds amended (DR-X1-10) | Zero public site runs, yields or LP data (E070, E114) | M0 public spine (§48–§52) |
| H-B5-B `bb-wmr` | Pure synthetic gym first | DOWNGRADE | upheld (DR-X1-11) | Unanchored toys are dismissed; priors drift (E090, E091) | M1 gym core (§34–§40) |
| H-B5-C `bb-sh2` | Pilot reconciliation overlay first | KILL (as M0) | KILL upheld (DR-X1-12) | No refinery publishes site balances; 6–18-month IT/OT review | Known-answer recon at M1; RCN0 parity at M2-PILOT (§27) |
| H-B5-D1 `bb-24w` | Refinery-LP parity tool first | DOWNGRADE | upheld (DR-X1-13) | Solver build on the critical path; no public PIMS files | M3 evaluation (§26) |
| H-B5-D2 (unfiled) | Crude valuation plus compatibility | (part of D) | **RESURRECTED**, adopted by all families (DR-X1-13; DR-25) | DR ranks crude valuation the #1 AI opportunity (E079) | CVC at M1 with GATE-M1-REVEALED-SLATE, KILL-CVC (§15, §52) |
| H-B5-E `bb-8lu` | Dual track: archetype + Shadow Refinery gym | SURVIVE (amended) | SURVIVE, dominance narrowed to p ≲ 0.85 (DR-X1-1); 39/39 gate killed | GB-B5-1 scores are elicited; crossover near 0.85 | The wedge and branch (§70; DR-30) |
| H-B6-A `bb-gwc` | Historical replay as the world | DOWNGRADE | upheld; licence wording becomes [U] (DR-X6-5) | 40 one-year blocks; contamination; redistribution limits | MX0 internal (§28) |
| H-B6-B `bb-btl` | Cointegrated factor model | SURVIVE (core) | SURVIVE; Brent anchor (DR-X6-4) | $ 3-2-1 not stationary; log ratios are | MX1 kernel (§28; Appendix F.4) |
| H-B6-C `bb-a4c` | Endogenous partial equilibrium | DOWNGRADE | partial resurrection: MX3s at M3; MX3L behind KILL-GYM-W3 (DR-X6-12) | Clearing is cheap; best-response iteration is the cost | §28, §33, §39 |
| H-B6-D1 `bb-cql` | Formula contracts as the agent interface | SURVIVE (amended) | SURVIVE at M1 with declared premia (DR-X6-11) | Pricing window flips margin sign (+$9.59 vs −$6.94/bbl, T5) | Netback (§29) |
| H-B6-D2 (split) | Scripted counterparties | (part of D) | only through an inverted KILL-MKT-02 (DR-X6-11) | No test touched counterparty behaviour | §29, M2+ |
| H-B6-E `bb-9qc` | Fidelity ladder per season | SURVIVE (amended) | SURVIVE; headline T2c replaced (−$38.20M/5 yr, TOY; DR-X6-1) | Rung choice reverses rankings | IMP-1 selects the rung (§28; FORL-REF-801) |
| H-B7-A `bb-3wj` | Unit tests + goldens only | KILL (as sufficient) | upheld (DR-X7-1) | Goldens bless planted defects | Regression floor in RG0/RG5 (§64) |
| H-B7-B `bb-36x` | Tiered V&V with 39 oracles | DOWNGRADE | upheld; ORC-16/17 regenerated at full precision (DR-X7-2, -9) | Misses gym exploits and harness gaming | RG0–RG5 + RGO (§64) |
| H-B7-C `bb-41j` | Hindcasts and public envelopes as primary verifier | DOWNGRADE | upheld; 8/8 planted defects die without RGV (DR-X7-3, -5) | Corrupted model sits inside EIA/GHGRP envelopes (GB-B7-3) | RGV for calibration claims only (§64) |
| H-B7-D `bb-myf` | Foils and red-team agents as primary gate | DOWNGRADE | upheld; required search time-boxed (DR-X7-4, -15) | Symmetric defects yield $0 exploit gain | RGX (§36, §64); DR-07 OPEN |
| H-B7-E `bb-clj` | Claim-bound two-population gauntlet | SURVIVE (amended) | SURVIVE; Q-001 "not malformed" is HYPOTHESIS (DR-X7-6) | Pilot fails GATE-GYM-02 ordering | The gauntlet (§64–§66) |
| H-000 (no bead) | Value lies in coordination across decision clocks | HYPOTHESIS | HYPOTHESIS; needs its own bead (all families) | Not falsified at mechanism level (C062 VER) | Passports, five-way `blame_gap`, org-design ablation (§2, §42; BET-13) |

**Reading the register.** Of 41 filed hypotheses, the cross-examinations changed two states (H-B2-E, H-B4-B), split
two (H-B5-D, H-B6-D) and partly resurrected one (H-B6-C); every other verdict held, with changed evidence or scope.
All adjudicators were Claude panes (meta COI), so a non-Claude dissent that no lead check decided stays OPEN
(Appendix C).

## Appendix C · Disagreement register

The meta register (DR-01..30) records every live and settled disagreement between the Claude, Codex and Gemini
families, with the lead checks (LC-1..8) that decided some of them. C.3 adds the adjudicator conflict the fresh-eyes
audit found (FE-16), and C.5 summarizes the audit itself.

### C.1 Live rows (DR-01..13)

| DR | Topic | Status | Settlement and fail-closed default | Owner item; sections |
|---|---|---|---|---|
| DR-01 | C0 encoding of `StreamState` | RESOLVED (LC-1), pending owner ratification (FE-31) | Element amounts (µmol; nmol traces; other/ash µg) are conserved; defined-species µmol are exact balance columns changing only through admitted reaction extents Δn = Nξ with A·N = 0 (amended by FE-35; EDR F-03); mass derived in `i128`; no `mass_mg` column. Split encoding survives as a view. Rust 10⁵-step property test before freeze | OPEN-OWN-18; ADR-026; §14; F.2 |
| DR-02 | Cohorts in CoA and specialty product tanks | OPEN | No in-tank product cohorts; CoA batches are events plus a certificate; IW-30 carries churn. Test: two-batch specialty fixture, events vs cohorts | §20 |
| DR-03 | M1 market rung for the PADD 5 archetype | OPEN | M1 batteries only on IMP-1-admitted archetypes; closed-form MX2 only with an `Elicited` slope and no confirmatory claim. Test: compute IMP-1 on the three archetypes | §28; F.5 |
| DR-04 | IW-01 mechanism cards at M1 | OPEN | Slots and `mechanical_integrity_signoff=false` now; CVC integrity term is an `Elicited` diagnostic that does not rank; cards scored at M4 | §15, §21 |
| DR-05 | Custom dual simplex at M3 | OPEN | Only on a measured miss; KILL-M3-SOLVER keeps the M1 cold backend (`fsci-opt`, `fmine-lp`; §61.6; FE-17); median or mean > 100 ms per solve on the best admitted backend pulls it forward (FE-18) | OPEN-OWN-17; §26; §61 |
| DR-06 | Scheduling real-world delegation milestones | RESOLVED in part (LC-6) | C118 bars plant-operations autonomy milestones only; G-WAR-05 conditional at M2 and slips nothing; dispatch adapters at M5 by ruling | OPEN-OWN-01; §46 |
| DR-07 | RGX-02(a) as a blocking gate | OPEN | Runs before every publication; fixed foils and reproducible above-MDE hits block; other catches are measured until BET-16 decides (FE-11) | §36, §64 |
| DR-08 | Redistributing EIA-derived parameters | OPEN | Parameters internal only (Tier C); public MX1 claims from Tier-A inputs only (FE-09). LQ-R2G-3 (EIA own-survey): does FE-09's internal rule cover EIA-878/888 (`SRC:EIA-17`) with no third-party values? Proposed default: Tier A when API v2 metadata identifies no third-party source, [U] pending the metadata check. F7r stays Internal pending the owner ruling. | OPEN-OWN-04; §28, §49 |
| DR-09 | Known model-form reversal at M1 | OPEN | `ModelConditional` advisory at M1, gating at M3; a known reproducible reversal narrows the claim at once | §64, §66 |
| DR-10 | Breadth of M2′ | OPEN | A few deep, frozen archetypes plus specialty; fleet crosswalk is a data product. Test: measured cost per qualified archetype (defined in §51.7) under KILL-SP-TRACT | §51, §70 |
| DR-11 | Scope of the first M1 claim | OPEN | One feasible crude-substitution contrast with a placebo first; GATE-Q001 as M1 exit, with a declared narrowed exit if < 3 families power (FE-04) | §38, §70 |
| DR-12 | Public anchoring on the gym's critical path | OPEN | Gym v0 on named synthetic worlds; archetypes join when ready; τ ≥ 0.95 credits anchoring to diligence only (GATE-M1-ANCHOR-LIFT) | §24, §51 |
| DR-13 | REV1 (reversibility R1) commercial classes after M4 | OPEN | A2 through M4; only INV-WAR-12-admissible options offered (FE-17) | OPEN-OWN-11; §44 |

### C.2 Settled rows (DR-14..30)

| DR | Topic | Settlement | Sections |
|---|---|---|---|
| DR-14 | Clock unit | i64 ns, ordering (tick, priority, id); named `SimTimeNs` (LC-3; ADR-024) | §25, §57 |
| DR-15 | `forl-types` scope | Ids, time, `WorldIndex`, evidence refs, `RefusalCode`; `forl-qty` sole importer of `fs-qty` (LC-2; FE-30 notes transitive reach) | §57, §60 |
| DR-16 | Power defaults | Per-`StudyDecl`; dev .80/.05, flagship and promotion .90/.01 | §38 |
| DR-17 | Verifier count | Three verifiers, three trust roots, never merged | §63, §64 |
| DR-18 | W2 timing | W2 leaderboard at M5; two-site fixture at M3 as a test | §33, §39 |
| DR-19 | Toolchain | `nightly-2026-08-31` (10 of 12 suite repos; LC-4); FS leaves that fail go behind a worker | §59, §61 |
| DR-20 | Terminal marks at M1 | Market-observable marks only (DR-I-M3) | §37 |
| DR-21 | Marked period as scored atom | Withdrawn; paired season with telescoping closes | §34, §37 |
| DR-22 | "Q-001 is not malformed" | HYPOTHESIS until GATE-Q001; site-level rank transfer OPEN | §64, §69 |
| DR-23 | Withdrawn B5/B7 claims | `forl-`; oracle registry by milestone; WIP budget; RGV for calibration only; hard phase lock retired (FE-04) | §60, §70 |
| DR-24 | Specialty timing | Three specialty archetypes with franchise state at M2/M2′ | §39, §51 |
| DR-25 | Crude valuation | CVC at M1 with REVEALED-SLATE and KILL-CVC | §15, §52 |
| DR-26 | IW-06/IW-27 in the battery schema | Fields reserved in the M1 `BatteryManifest` | §37, §38 |
| DR-27 | MOC approval as federal FACT | Withdrawn: DESIGN prudence floor federally; legal floor in California (FE-14) | §44, §45 |
| DR-28 | Agent approver from another family | A verification control below a ceiling, never the authority root | §44 |
| DR-29 | L3 as M1 truth | L1 `Estimated` truth at M1; L3 offline oracle and finalist truth | §13, §24 |
| DR-30 | Wedge dominance | Narrowed: M2′ when `p_pilot = 0`; M2-PILOT in parallel when signed | §70 |

### C.3 Conflicts between the Claude adjudicators

| Item | Rows in conflict | Disposition |
|---|---|---|
| Clock unit | DR-X3-11 (i64 s) vs INT-cc2-4 (i64 ns) | DR-14, RESOLVED |
| `forl-types` scope | INT-cc2-1 vs INT-cc3-3 | DR-15, RESOLVED |
| Power defaults | DR-I-M5 vs INT-cc2-12 vs INT-cc3-17 | DR-16, RESOLVED |
| W2 timing | DR-I-M2 vs INT-cc2-9 | DR-18, RESOLVED |
| Verifier count | DR-I-N5 vs INT-cc3-19 | DR-17, RESOLVED |
| World index name | DR-I-K1 `WorldIndex` vs INT-cc2-6 `WorldDraw` | RESOLVED: `WorldIndex` is the schema, `WorldDraw` one sample |
| M1 archetype set | DR-I-R2 vs INT-cc2-8 | DR-03, OPEN |
| **Foil scope at M1** | **INT-cc3-20** (a Q-001 pilot runs all five casts plus FOIL-1..4 and passes GATE-GYM-02) vs **DR-I-M3** (reliability and capital mechanics and marks only after M4; M1 runs W1 Planning with market-observable marks) | **RESOLVED by FE-16.** FOIL-1 (turnaround deferral) cannot show raw-cash liveness without turnaround mechanics, so INT-cc3-20 as written makes M1 unpassable. Foils are scoped to a battery's active levers, as X7 RGX-01 ("on relevant batteries", adopted en bloc by DR-X7-18) already says. M1 W1 Planning batteries carry FOIL-2, FOIL-3, FOIL-4 and FOIL-7; FOIL-1 joins at M4. GATE-GYM-02/03 test the foils applicable to the battery. **Fail-closed:** a battery that activates a maintenance or turnaround lever without FOIL-1 fails GATE-GYM-02 |

### C.4 Lead checks and residual doubts

| LC | Decided | Result |
|---|---|---|
| LC-1 | DR-01 | Split encoding leaves +128,232.46 µg (mg bins) or −15.5 µg (µg bins) after 10⁵ HDS steps; element amounts close to 0 (F.2) |
| LC-2 | DR-15 | Only `crates/fs-qty/src/lib.rs:20` carries `generic_const_exprs` |
| LC-3 | DR-14 | Mining `now_ns: i64`; ±292.27 years; control clock 1–60 s |
| LC-4 | DR-19 | 10 of 12 suite repos at `nightly-2026-08-31`; fastmcp 08-25; FrankenSim 07-06 |
| LC-5 | MOR statuses | 68 VERIFIED, 61 PARTIALLY_SUPPORTED, 5 HYPOTHESIS, 3 NON_MATERIAL |
| LC-6 | DR-06, -27, -28 | Texts of C118, C102, C086, C089 |
| LC-7 | G-WAR-05 | The first grant needs all six promotion steps (B4 §6.4; FE-15) |
| LC-8 | Cast labels | B7's B0/B1 casts are not B2's definitions |

Residual doubts carried into §68–§69: B4 and B6 lack a full non-Claude locator audit; IMP-1 is uncomputed; end-to-end
speed is unmeasured; every power figure is TOY; H-000 has no executed test; MOR C036 (VER) recommends re-running the
GB-38 wedge comparison, and the plan does not depend on it because elicited scores prove nothing (C026).

**Source errata found in round 1 (Parts III–IV integration).**
- RR6 §9.5 writes RIN cost per gallon ≈ Σ_d std_d·P_RIN,d; with nested standards that double-counts (Part IV (30.7),
  R1-agy_1-01).
- RR6 §1.5 labels the flash-index form −6.1188 + 2414/(T − 42.6) as °F. Read in °F its pole sits at 42.6 °F, inside
  the flash range of light products, while the constants would fit kelvin (≡ 4345.2/(T_°F + 383)). Lead ruling (R1):
  the unit stays [U]; the implementation takes the formula and its unit together from one cited source (RR6's form),
  never the unit separately, and a golden test must reproduce that source's published worked example before any
  blending gate relies on the index (§14.10). If the test fails in the cited unit, a corrected source is cited.

**Source notes found in round 3 (Parts III–IV integration).**
- RR6 §4.9 states that SDA lift rises as temperature approaches critical. Part III §17.7 now marks that direction
  [U] and requires a matched-feed temperature perturbation before any scored SDA lever (R3-cod_1-30). The opposing
  experiment the reviewer cites is not yet verified.
- RR3's 10–100 FA company-years per machine-day is below the 48–288 implied by E038's 5–30 min per company-year.
  §31.10 keeps RR3's band with its overhead [U] until measured (R3-cod_1-28).

### C.5 Fresh-eyes audit summary (FE-01..41)

Two non-Claude audits (`FE_cod1_R1_meta.md`: 4 CRIT, 7 HIGH, 1 MED; `FE_agy1_meta.md`: 5 CRIT, 7 HIGH, 6 MED,
3 LOW) were accepted in full by the lead and override R1 and the meta where they speak (spine §9). FE-34..41 are the lead's
rulings on the external deep review (EDR), with the severities of spine §9.

| FE | Sev | Subject | What changed | Sections |
|---|---|---|---|---|
| 01 | CRIT | C0 and origins | Conserved columns per ADR-026; `OriginVec` 8 is inline capacity; `IdealVol60` non-conserved | §14 |
| 02 | HIGH | Crate graph | Five edges break milestone closure; K Cx-free; S0 registry bytes-in | §60 |
| 03 | CRIT | Gate prerequisites | No gate before its slice; M0-FORECAST; one competence gate; single-use A2 tokens; speed claim held | §66, §70 |
| 04 | CRIT | Phase progression | No hard phase lock; WIP budget; M0-FIDELITY thresholds; GATE-Q001 narrowed exit | §70 |
| 05 | CRIT | Gym keys and atom | Season is the atom; `DesignId` without commitments; fresh confirmation blocks; `WorldIndex` axes | §34, §38, §40 |
| 06 | HIGH | Refusals and grammar | Distinct codes; per-kind ID grammar; decision ids always qualified (H-B5-D1, CVC, H-B6-D1) | §0.3, §60.9, §66.1 |
| 07 | HIGH | Material identity | `MaterialStateId` ≠ species token; isomer IDs; G-SUB-PACK on fixtures | §54 |
| 08 | HIGH | Toolchain and replay | FS leaf closure on 08-31 [U] with worker fallback; host scope separate | §59, §61 |
| 09 | HIGH | Rights | Tenant/wall sets, not a lattice; EIA factors internal | §47, §49 |
| 10 | HIGH | Commercial ladder | M2 fixtures only; M3 title reconciliation; T2c and 0.915/0.593 are TOY/probe | §28, §31 |
| 11 | HIGH | Verification | `forl-verify` scope; RGX-02(a) not a default blocker; KILL-VV-CEREMONY re-keyed | §64 |
| 12 | MED | Evidence | MOR final; C118 + E025 for policy exclusion; QDLDL pinned explicitly if Clarabel is admitted (FD-09) | §61.6, §66.2, §65, App. E |
| 13 | CRIT | BET-14 | BET-14a covers FORL-ledger information classes and uses §3's six-month unsigned-grant falsifier. BET-14b covers external writes including DC-WO and DC-DQ CMMS requests | §3, §46, §66.5 |
| 14 | CRIT | Legal controls | Jurisdiction-aware registries; California MOC/MOOC; C085, C098, C106, C108 | §44 |
| 15 | CRIT | Promotion | Six separate steps, an intersection–union test with no stronger joint assurance claimed; step 1 a terminal block (80/408 at K_max = 3; 59/299 only at K_max = 1) or a confidence sequence (FE-36); step 2 a one-sided 90% upper bound (α₂ = 0.10); terminal panel of 300 live salts, ≤ 21 misses | §45 |
| 16 | CRIT | Foil scoping | Foils per active lever (C.3) | §36 |
| 17 | CRIT | Owner packet | INV-WAR-12-admissible options only; blockers 02, 04, 15, 17, 18, 19 | §69 |
| 18 | HIGH | BET-6 | > 100 ms per solve pulls the dual simplex forward | §3, §26 |
| 19 | HIGH | BET-10 | Falsifier includes token ratio > 15% | §3, §35 |
| 20 | HIGH | BET-15/16 | Incident classes caught; zero false INC0 on honest controls | §3, §64 |
| 21 | HIGH | Marks | Four checks for marked Reliability and Capital seasons | §37 |
| 22 | HIGH | Sightglass | `what_binds` non-`ask`; one `warrant_show` | §41 |
| 23 | HIGH | Licence and lanes | Two licence classes; two enums | §7, §49 |
| 24 | HIGH | Owner packet | OPEN-OWN-20 (U09), OPEN-OWN-21 (Canada); C081/C109 publication guard; C127 | §69, §48 |
| 25 | MED | Power | Blending 0.7–1.7 (dev) and 1.30–3.26 (flagship) refinery-years | §38; F.6 |
| 26 | MED | Capital seat | M4 A1 CapitalAllocator workflow and dev-lane qualification scores (`gate_eligible=false`). M5 confirmation-battery scoring | §32.1, §35.12 |
| 27 | MED | `StreamState` | Salts as whole-stream traces; TAN carried | §14 |
| 28 | MED | M1 truth set | Offsites and utilities at L1; reformer L2 = Smith; HT L1 lumped S | §16–§19 |
| 29 | MED | BET-11/18 | KILL-SG-Q on two failures; > 14-day deadlock kill | §3 |
| 30 | MED | fs-qty reach | 57 FS crates depend on `fs-qty`; G-RESOLVE monitors | §59 |
| 31 | LOW | C0 status | DR-01 pending ratification; width 8 with other/ash; `i128` cumulative | §14; F.2 |
| 32 | LOW | γ erratum | γ is a discount factor, not WACC | §37; App. D |
| 33 | LOW | Revealed slate | Controls for pipeline and Jones Act availability | §15, §52 |
| 34 | CRIT | Objective | `OwnerValue` is the scored objective within the mandate; (37.4)/(37.5) become `AttributionColumns` and `MarketNeutralSkill`; FOIL-7 is the information-free speculator against the matched uninformed benchmark (EDR GA-07, CD-04) | §31.12, §37, §66.4 |
| 35 | CRIT | Material and replay | `ComponentLayout`; Δn = Nξ with A·N = 0; exact apportionment; verification separate from regeneration (EDR PH-01..05, C08) | §13.3, §14, §61.5 |
| 36 | CRIT | Qualification | `AttemptLedger`, `ChangePointEvent`, `SamplingModel`, `ConfidenceSequence`; OC declared per statistical gate (EDR GA-01, GA-02, GA-14) | §45.2, §64.10, §66.1 |
| 37 | HIGH | Public data | `ObservedPayload` against `ReconstructedLatest`; affirmative `UseGrant` per `UseAction` (EDR CD-01..03) | §49, §51 |
| 38 | HIGH | Claims | `SubjectWorld`, `EvidenceOriginSet`, `ClaimKind`, `ValidationScope`, `TransferValidation`, `DataFitnessCertificate` (EDR C01..C05) | §7–§8 |
| 39 | HIGH | Authority | `AuthorizeAndReserve` as the single linearization point; inert `ProbeEffect` sink; `DeploymentRecord`; `ObligationQueue`; physical durability order and consistent cuts (EDR GA-04..06, GA-15, GA-21, C09) | §44.11, §45, §62.3 |
| 40 | HIGH | Causal attribution | `AvoidabilityWitness` (canonical §37.7), `InterventionModel`, `EquivalenceClassReport` (EDR GA-09, GA-17) | §24, §37.7, §42 |
| 41 | MED | Delivery semantics | WP edges descriptive; `ReceiptPredicate`; `GateRunRef`; real producers as ancestors; redundant mutants adjudicated; write-set owners; active-allocation WIP (EDR DL-01..08, C13, C14) | §64–§66, §70–§72 |

## Appendix D · Idea wizard: 30 → 5 → 15

**Method (FACT, IW §3).** Thirty ideas were scored on the idea-wizard rubric (Useful ×2, Pragmatic ×2, Accretive
×1.5), with a hard cut for any criterion at 1 and a threshold at an average of 3. Two tie-breakers favoured ideas
that change something expensive to change later (scoring contract, durable formats, pack ids) and ideas that answer a
named critique. Score = Impact × Confidence / Effort; rank departs from score where the tie-breakers apply.

### D.1 The fifteen kept, and where each lands

| Rank | IW | Idea | I/C/E, score | Lands in | Phase |
|---|---|---|---|---|---|
| 1 | 01 | Damage-mechanism ledger (`forl-integrity`); integrity and fouling term in the CVC | 5/4/3, 6.67 | §21 (mechanism cards), §15 (CVC diagnostic column, DR-04), §54 (alloy packs) | accounts M0; slots M1; cards M4 |
| 2 | 06 | Value-at-stake ledger on P02's pool taxonomy; pool-type scoring | 4/4/2, 8.00 | §37 (pool typing, exposure column), §2, §41 (`surface::stake`); FOIL-7 | M1 schema |
| 3 | 12 | Constraint passports and five-way gap attribution | 5/3/3, 5.00 | §42 (`what_binds`, `blame_gap`), §26, §35 (passport ids on handoffs) | M1 |
| 4 | 18 | Prospective public forecast ledger, open to entrants | 4/4/2, 8.00 | §10, §52 (forecast ledger), §49 (time stamps) | M0 (M0-FORECAST) |
| 5 | 27 | Mark-free random-horizon cross-check | 4/3/2, 6.00 | §37 (`HorizonLaw`), §45 (promotion condition); F.3 | fields M1; used M4 |
| 6 | 07 (+10) | Giveaway ladder and lab–analyzer reconciliation desk | 3/4/2, 6.00 | §20 (blending), §27 (`forl-recon` lab dimension), §38 (lever power) | M1 |
| 7 | 26 | Org-design ablation lab | 4/3/3, 4.00 | §36 (casts), §39, H-000 bead (BET-13) | M2 |
| 8 | 08 | Turnaround campaign studio | 4/3/4, 3.00 | §21 (turnarounds), §32 (turnarounds as capital) | M4 |
| 9 | 30 | Specialty franchise kit | 3/3/3, 3.00 | §29 (customer state machine), §39 and §51 (specialty archetypes) | M2/M2′ |
| 10 | 19 | Blinded practitioner plausibility tribunal | 3/3/2, 4.50 | §64 (RGV), §52; KILL-M0-1 reviewer protocol | M0–M2 |
| 11 | 13 (+15) | Wake deltas and typed shift handover | 3/4/2, 6.00 | §42 (sitrep), §35 (handoffs), §23 (shift handover) | M1–M2 |
| 12 | 09 | Diligence VOI planner | 3/3/2, 4.50 | §32 (M&A seat), §11 (value of information) | M2′–M3 |
| 13 | 24 (+22) | Permit and obligation register with omission-proof drafts | 3/4/3, 4.00 | §22, §30, §29 (`contract::ObligationRegister`) | M1–M3 |
| 14 | 23 | Public reliability priors from event data | 3/3/3, 3.00 | §21 (hazard base rates from exposure-denominated sources), §48 (TCEQ, FIRMS, OSHA, NRC; CSB for mechanisms and challenge scenarios only, never a denominator, FE-40) | M0 raw ingest (BD-069, BD-312). M2/M2′ public-lane ST-25 events as observations. M4 fitted IW-23 unit-class priors (BD-314, before G-INTEG-06) |
| 15 | 14 | Barrel trace (`trace lot`) | 3/4/2, 6.00 | §42, §14 (`OriginVec`); money view labelled policy-dependent | M1 |

### D.2 The fifteen cut or merged

| IW | Idea | Fate | Reason (IW §3) | Where its residue lives |
|---|---|---|---|---|
| 02 | Fired-heater tube life | merged → 01 | One more mechanism card (Larson–Miller) | §21 |
| 03 | Compatibility-to-fouling path | merged → 01 | The fouling half of IW-01's first consumer | §15, §21 |
| 04 | Incident-derived scenarios | merged → 01 | Scenario source for IW-01 drills; CSB archive stays urgent | §49 (WK0 archive), §39 |
| 05 | Integrity-aware crude desk | merged → 01 | Restates the CVC unless IW-01 exists | §15 |
| 10 | Reconciliation desk | merged → 07 | Same observation model | §27 |
| 11 | Neutral evaluation harness | merged → 18 | Open-entrant ledger is its cheap first form | §40 (external agents) |
| 15 | Shift handover | merged → 13 | Same delta machinery | §23 |
| 16 | Regret receipts | hard cut (Robust 1) | Leaks sealed truth in confirmation lanes | what-if forks in discovery lanes (§42) |
| 17 | Apprentice ladder | threshold | Restates promotion and drills | — |
| 20 | On-prem pilot kit | round 3 | Depends on U01; M2-PILOT owns it | §46, §70 |
| 21 | Public dossier | threshold | KILL-M0-1 targets exactly this | §52 |
| 22 | Certification drafts | merged → 24 | Output side of the register | §22, §30 |
| 25 | Satellite nowcast | hard cut (Robust 1) | Thermal detection → unit state is unvalidated (E111) | corroboration only (§48) |
| 28 | Conduct diagnostics | round 3, timing | Needed before any multi-tenant W3 board | §40, §47 (must-not-omit 7) |
| 29 | Cost-of-thought accounting | threshold | Tokens already priced (X3; GB-B1-4) | §35 |

### D.3 Must-not-omit list (IW §8), checked

| # | Item | Plan requirement | Sections |
|---|---|---|---|
| 1 | TAN and inorganic-salt attributes before stored stream state | P-01, P-19 | §14 (FE-27) |
| 2 | Damage as sealed truth; `mechanical_integrity_signoff` permanently false | P-19 | §21 |
| 3 | Pool-type scoring before any market-coupled leaderboard; speculation foil | P-07 | §37, FOIL-7 |
| 4 | Mark-free cross-check as a Reliability/Capital promotion condition | P-08 | §37, §45 |
| 5 | Passport ids in card, handoff and `what_binds` schemas from M1 | P-16 | §42 |
| 6 | Forecast ledger at M0; CSB corpus and STB EP 724 before 2026-12-31 | P-03, P-04 | §10, §49 |
| 7 | Conduct diagnostics, taint walls, `deployable=false` before W3 | P-22 | §40, §47 |
| 8 | Lever-specific power; giveaway first | P-06 | §38 |
| 9 | Specialty archetypes first-class; chemistry boundary at base oils and asphalt | P-20 | §39, §51, §54 |
| 10 | Human-throughput budgets | P-21 | §23, §45 |
| 11 | Evidence lanes on every output; public success is never plant validation | P-09, P-11 | §7, §52 |
| 12 | H-000 bead and test plan | P-16 | §2, §72 |
| 13 | `forl-`/`FORL-REF-` everywhere | P-01 | §0.3, §60 |

### D.4 Corrections to the idea-wizard text

- **IW-27 γ (FE-32).** IW and by_agy describe γ as the WACC rate. γ is the per-period discount **factor**
  (γ = e^{−rΔt} or (1+r_eff)^(−Δt), with Δt in years); with that choice the random-horizon estimator targets the same discounted estimand
  (F.3; OPEN-OWN-14).
- **IW-07's model-maintenance figure.** IW §5 quotes GB-B1-2 at ≈ $139k/d. The adjudicated figure is **$52.5k/d** at
  fixed k = 16 (DR-X4-19); both are TOY.
- **IW-06 foil id.** by_cc called the speculation foil "FOIL-5"; it is **FOIL-7** (ADR-025).

## Appendix E · MOR fold-in

The modes-of-reasoning run `20261127-forl-arch` produced five raw passes (P00 baseline, P01 mining transfer, P02 value
pools, P03 trust/legal/incentive, P04 prior art), a normalized ledger of 137 claims, four independent audits (AUD01
substrate, 35; AUD02 gym, 33; AUD03 authority, 36; AUD04 value, 33) and a report. Auditors did not audit their own
claims. The audited wording is the `statement` field of `MOR_CLAIMS.jsonl`; the report's N1–N3 are not audited.

### E.1 Claims by status and pass (FACT, LC-5)

| Pass | Range | VER | PART | HYP | NM | Total |
|---|---|---|---|---|---|---|
| P00 substrate and premises | C001–C028 | 15 | 11 | 0 | 2 | 28 |
| P01 mining → refining transfer | C029–C060 | 17 | 15 | 0 | 0 | 32 |
| P02 value pools | C061–C077 | 3 | 12 | 2 | 0 | 17 |
| P03 trust, legal, incentive | C078–C111 | 19 | 14 | 0 | 1 | 34 |
| P04 prior art and falsifier | C112–C137 | 14 | 9 | 3 | 0 | 26 |
| **Total** | | **68** | **61** | **5** | **3** | **137** |

No claim was REJECTED and none is pending (FE-12). OPEN-R1-16 ("most claims AUDIT_PENDING; no C### decides") is closed:
VERIFIED claims may decide items under R1's own precedence (2).

- **HYPOTHESIS (5).** C064 (R200 capturable band); C071 (S30 specialty pools; H001, ADMIT_FOR_TEST); C125 (registered:
  ≤ 10% that a US/Canadian refinery is credibly documented at NAMUR level 5 by 2030-12-31); C126 (≥ 70% that four
  incumbents ship LLM or agent advisors by 2029-12-31); C133 (a broad catalogue by M2 slips; the plan must register a
  size, date and probability to make it scoreable).
- **NON_MATERIAL (3).** C004 (matdb stainless bundle count is 14, not 15); C022 (historical §0 mis-citations, since
  corrected); C094 (the market gym as a collusion-measurement instrument; untested option).

### E.2 Findings F1–F16 and where they land

| F | Claims | Finding | Sections |
|---|---|---|---|
| F1 | C023, C024 | Several §0 premises and the loss ordering are not owner-attributed | §69 (OPEN-OWN-15) |
| F2 | C089, C110 | Commercial autonomy is legally available; how far to go is the owner's call | §44, §46 (OPEN-OWN-01) |
| F3 | C119–C122 | No public or licensable system has P1 ∧ P2 ∧ P3 | §1, App. K |
| F4 | C011 | No agent environment exists in the suite | §34, §59 |
| F5 | C012 | Refining is sequential; the bandit argument does not transfer | §25, §34 |
| F6 | C044 | Seals are closed-loop and enforced out of process | §24, §40, §63 |
| F7 | C016, C017 | Two Goodhart classes; slow degradation is a power problem | §36, §37 |
| F8 | C066 | Variance pools are huge and can swamp unpaired P&L (amended by FE-34: exposure stays in `OwnerValue` within mandate limits and prints in `AttributionColumns`, never deleted as "not skill"; luck is controlled by pairing and fresh confirmation) | §37.8; J.3, J.6 |
| F9 | C072, C131, C073 | What the gym must resolve, and at what compute | §2, §38; J.7 |
| F10 | C054, C061 | Calibrate-down reconciles bottom-up with where value lies | §13 |
| F11 | C018–C020, C053 | What FrankenSim supplies and how to consume it | §53–§56 |
| F12 | C010, C021, C041, C008 | Runtime pin and the solver work FORL owns | §26, §58, §61 |
| F13 | C015, C057 | FA is the book of record, never the inner loop | §31 |
| F14 | C014 | What can and cannot be validated without private data | §48, §52 |
| F15 | C084–C086 | Signatures belong to named human roles; California MOC floor | §44 |
| F16 | C109, C081 | The gym creates no legal exposure found; dissemination and pooling do | §47, §52 |

**Recommendations R001–R016** map as follows: R001 lane labels → §7, §52; R002 unprofitable deferral → §37; R003 paired
counterfactual scoring → §34, §37; R004 incentive countermeasures → §45; R005 divergence verdicts on reporting tasks →
§30; R006 reference policies → §36; R007 few deep frozen scenarios → §51, §70; R008 delegability registry → §44; R009
define "autonomous" → App. A, §46; R010 no plant-operations autonomy milestones → §46; R011 certification packs →
§22, §30; R012 trading-effect identity → §29, §44; R013 taint lattice in first formats (amended to wall sets, FE-09) →
§47; R014 collusion diagnostics → §40; R015 conditional positioning → §1, App. K; R016 licence audit → §49.

### E.3 The one genuine conflict (D001)

C031 (PART) says an imported incumbent result is an `Assertion` until reviewed or reproduced to parity; C056 (VER)
says incumbent outputs enter as `ModelledUncalibrated`. A source read of the mining plan (§7.1, §16.1, §32.3) found
mining contradicts itself; public incumbent outputs carry no typed uncertainty (C122), so entering them as
`ModelledUncalibrated` would upgrade them two ranks without review. **Resolved for C031 on the entry class.**
Acceptance test (§12): a PIMS-style import without an error model cannot be a colour leaf. Twenty other apparent
tensions dissolved (`audit/CONFLICTS.md`).

### E.4 Corrections a plan writer is likely to reintroduce

| Tempting claim | Correction | Claims |
|---|---|---|
| X001: better decisions worth $35–140M/yr ($0.5–2.0/bbl), 5–25% of EBITDA at 200 kb/d | Does not reproduce; the stated inputs give $19–161M ($0.27–2.3/bbl), 2–38% of P02's assumed $420–840M EBITDA or 2–47% of J.1's derived $343–833M EBITDA. The range is a reward-scale order of magnitude (J.4). | C064 HYP, C065 |
| X002: Yokogawa FKDPP at ENEOS is refinery AI on APC | ENEOS Materials is a chemical plant; FKDPP replaced manual valve control | C124, C025 |
| X003: mining PDLP failed its kill test | Recorded verdict PASS at ε = 1e-6; the real problem is primal infeasibility up to 1.7e4 and no warm start | C041 |
| X004: mining `SealKey` stops in-process peeking | `seed_root()` is public and tags are gate names; key is re-derivable | C044 |
| X005: human MOC authorization is only policy | California 8 CCR 5189.1(n)(4)–(5) makes it a floor | C086 |
| No public per-refinery operating figures | Par Pacific publishes per-refinery throughput, yields, margin and cost | C014; E114 note |
| No QP solver in the suite | Small dense SQP/QP exists; sparse warm-startable QP is missing | C021 |
| Deferral is *the* Goodhart hazard | One of several co-equal classes | C050 |
| Standard volume is extensive | Additive only up to blend shrinkage (MPMS 12.3) | C033 |
| "95% of AI pilots fail" | Wrong reference class | C112 |
| Solomon operational phases 90% vs 129% | Those are total TADI; the non-execution gap is ~5 of 12 days | C069, C062 |
| NEMS is open source | Source-available; needs licensed Xpress, GAMS and Windows | C129 |
| Colorado AI Act delayed to 2026-06-30 | Repealed and replaced by SB 26-189, effective 2027-01-01 | C080 |

### E.5 Unaudited synthesizer items (cite as "MOR Nn (unaudited)")

- **N1.** Narrow C056: incumbent outputs enter as `Assertion` in quarantine (`REVIEW_REQUIRED`) and become
  `ModelledUncalibrated` once an error model is attached or FORL reproduces them. Adopted in substance through D001.
- **N2.** A predictability test that a cointegrated generator passes: forward prices equal the generator's conditional
  expectations (F(t,T) = E_t[S_T], martingales by iterated expectation), and storage gains stay inside modelled carry.
  Not adopted as a gate until audited; INV-MKT-04 carries the carry bound (F.4).
- **N3.** Distinct prefixes for the four "L" scales. Adopted as A.3.

### E.6 MOR items that conflict with the adopted design

| MOR text | Adopted design | Why |
|---|---|---|
| "Build a warm-started bounded dual simplex … in any case" (report summary; C041 PART) | Simplex only on a measured miss (DR-05) | Meta governs; C041's audited statement supports the PDLP diagnosis, not an unconditional build |
| "Every class ships at L1" (C090, P03 delegability scale) | Agent-eligible classes ship at ≤ A2; DC-APC, DC-MOC, DC-DEFER and DC-CAPEX are capped at A1; DC-SIS has no agent path in either universe and DC-REG none in the Real universe (gym setpoints only, §46.2; spine §3; ADR-020) | Different scales (A.3); the A-ceilings state a stricter posture than C090's L1 |
| "Re-run GB-38 over refining candidates" (C036 VER) | Not on the critical path | Elicited scores prove nothing (C026); the wedge is chosen by gates |

## Appendix F · Mathematics compendium

Each block states the law, the numbers the plan uses, and their status. Sources are cited; arithmetic done here is
labelled DERIVATION and shows its inputs.

### F.1 Basis and attribute algebra (§13–§14)

**DESIGN.** The basis `tbp5c-v1` has bin set B (180 bins of 5 °C, −50 to 850 °C AET), defined-species set S
(23 defined species, §14.3) and the set L of 6 attributed lumps. For component k ∈ K = B ∪ S ∪ L and element
e ∈ E = {C, H, S, N, O, Ni, V, other/ash} the conserved state is an integer amount n_{k,e} (µmol; nmol for traces).
Defined species are held as species µmol, with element amounts derived from the formula; lumps carry their element
amounts as state. Organic Cl is carried per pseudo-component (§14.8), and Hg, As and Si per component or whole-stream;
only salts and HCl are whole-stream trace accounts (DR-X4-5; FE-27).

- **Mixing** is addition in the commutative monoid (ℤ^{K×E}, +): n_mix = Σ_j n_j. Additive attributes (`AttrBlock`:
  SRefractory, NBasic, AromC, OlefC, NaphC, NParaffin, Ccr, AsphC7; TAN carried as a mass-weighted account, FE-27) are
  extensive integers in the same monoid. Order invariance within a step follows from associativity and commutativity
  (INV-SP-05).
- **Splitting** apportions each integer with a declared rule so that Σ parts = whole exactly (remainders distributed in
  canonical order). No split may create or destroy a unit.
- **Mass** is a view: m_k = Σ_e n_{k,e}·AW_e with pinned fixed-point atomic weights, computed in `i128`. A measured or
  rounded mass is a view or an explicit residual account, never a second conserved column (FE-01). Mass closure
  therefore follows from atom closure.
- **Reaction** steps satisfy atom closure per element: Σ_inputs n_e = Σ_products n_e. H closes through H₂ make or
  consumption, S through H₂S, N through NH₃; FCC coke is set by the heat balance and gas and liquid yields renormalize
  (DR-X4-8). FORL-REF-102 (element closure) and -105 (product H/C) guard this.
- **Volume** `IdealVol60` is extensive and **non-conserved**: standard volume comes from shrinkage and VCF rules and is
  never summed as if conserved (DR-X4-4; FE-01).
- **Origins.** `OriginVec` = {(o, m_o)} plus a residual bucket so Σ m_o + residual = mass exactly. Same-step inflows
  merge n-ary in canonical id order with one truncation at threshold τ_ret; every origin with share ≥ τ_ret is
  retained (heap spill) or the state is refused; inline capacity 8 is a storage detail (FE-01). Presence of a
  contaminant and "I_N max over oils present" are derived as `OriginVec × CrudeGradeCard` with τ, never by max or
  union joins (DR-X4-5).

### F.2 C0 arithmetic and headroom

| Quantity | Value | Status |
|---|---|---|
| Split encoding (mg bins), 10⁵ HDS steps | residual +128,232.46 µg; exact transfer quantum 50,000 µmol S | FACT (LC-1, Python model) |
| Split encoding (µg bins) | residual −15.5 µg; quantum 50 µmol S | FACT (LC-1) |
| Element amounts | residual 0 µmol | FACT (LC-1) |
| One-time ingest rounding | ≤ 0.5 µmol S = 16.03 µg per bin; 6.8×10⁻¹⁴ relative vs ~10⁻⁴ assay precision | FACT (LC-1) |
| Width per bin | 7 element counts (LC-1); 8 with the other/ash column (FE-31) against the split's 8 | FACT |
| i64 headroom, 1 MMbbl tank, 850 kg/m³ | C 953×, H 529× | FACT (LC-1) |
| i64 overflow of cumulative H at 200 kb/d | 3.51×10¹⁵ µmol/d → 7.19 years (FE-31's 7.24 uses 850 kg/m³ and 13 wt%: 3.49×10¹⁵ µmol/d) | DERIVATION, single home W-QTY-4 (§57.6): 200,000 bbl/d × 0.158987 m³ × 870 kg/m³ × 0.128 / 1.00794 g/mol; (2⁶³−1)/rate |
| Same for cumulative C (86 wt%, 12.011) | ≈ 13.0 years | DERIVATION, same inputs |
| Trace quantization at the Ops clock | 10 ppbw ≈ 31 mg per bin-hour | DER (DR-X4-9) |
| Enthalpy per step | hourly 200 kb/d stream ~2.8×10¹² J; 1 MMbbl tank ~3.4×10¹⁴ J; i64 limit 9.2×10¹⁸ | DER (DR-X4-9) |
| `SimTimeNs` range | (2⁶³−1)/10⁹/86,400/365.25 = ±292.27 years against 10–20-year capital seasons | FACT (LC-3) |

**Consequence (DESIGN).** Per-step stream amounts are `i64`; every cumulative company-level ledger is `i128`. The
Rust 10⁵-step HT/SRU/FCC property test confirms closure and per-step cost before freeze (ADR-026). LC-1 decides
exactness; it does not measure Rust throughput (G-SP-03a does).

### F.3 Telescoping value, marks and the random horizon (§37)

**Season score (DESIGN, DR-X3-6).** For closes k = 1..K at times t_k, cash flows cash_k, discount D(t) and mark V(s):

  Score = C_init + Σ_k [PV(cash_k) + D(t_k)·V(s_k) − D(t_{k−1})·V(s_{k−1})] = PV_[0,H](cash) + D(H)·V(s_H) − V(s_0).

C_init contains only cash booked at t₀ after the common pre-action snapshot. Each close bucket is (t_{k−1}, t_k].

The sum telescopes, so the score does not depend on how many closes there are. **Known answer:** a mark that jumps
0 → 100 at t = 0⁺ with r = 0.08 and T = 1 scores 92.31 at 1, 4, 12 and 365 closes; B2's per-close convention gave
92.31 / 98.02 / 99.34 / 99.98 (RAN, ADJ_cc1). Gate: a daily- and a monthly-checkpointed no-trade path score
identically. The paired estimand is Δ = Score_π − Score_ref on the same seed; requirements are checked before Δ is
read, and §37.7 determines admissibility. The board ranks the lower confidence bound of Δ `OwnerValue` within the mandate (37.6), or a narrow task's operating-cash subset (FE-34). Constant-position price
moves enter the exposure attribution column through (37.4), split into declared drift and innovation (37.4a–b). A pure price move leaves zero (37.5) `MarketNeutralSkill` residual at r = 0 and, for daily
variation-margined hedges, at any r. At r > 0 the unmargined physical or RIN inventory residual equals the exact
discounted financing-carry sum in §37.8. For Capital, the score averages the paired `OwnerValue` decision contrast over
sealed regime strata. The realized-path residual enters the windfall attribution column (§37.8).

**Marks.** At M1, V is market-observable only: replacement cost plus a shortage term, credits and contracts (DR-20).
Marked Reliability and Capital seasons need four checks (FE-21): full-state marks, including remaining outage and WIP
(the T2 failure branch reset age and dropped outage; a fresh vs 120-day-down unit differs by
365(1 − e^{−0.08·120/365})/0.08 = $118.44M, DR-X3-4); an alternative-continuation test (DR-X3-5); GATE-GYM-04 TOST
equivalence, CI ⊂ [−m, +m] on adverse-state strata with independent run-outs (DR-X3-7); and IW-27.

**Pool decomposition (IW-06).** Δ = Σ_p Δ_p + R_nonadd over value pools p, with price-exposure P&L in its own column
and position limits as requirements (C066). R_nonadd is reported, never hidden.

**Random horizon (IW-27, DESIGN, §37).** A sealed stream shared by the paired branches and independent of the continuation gives P(H > t) = γ^t for t ≥ 0. Cash r_t in (tΔ, (t+1)Δ] is discounted to tΔ. Opening decision cash C_init enters r₀ once, and r₀ always survives. Score = Σ_{t<H} r_t without a terminal mark, and E[Score] = Σ_t γ^t·E[r_t]. Set γ from the declared §37.6 discount curve, e^{−rΔ} for a continuous annual rate or (1+r_eff)^(−Δ) for an effective annual rate (Δ in years, FE-32). A one-period-end $100 fixture yields $100·γ ($99.34 at r = 8%, monthly). A ranking disagreement withholds promotion.

### F.4 Market processes (§28)

- **Crude level (Schwartz–Smith).** ln S_t = χ_t + ξ_t, with dχ = −κχ dt + σ_χ dW_χ (short-term, mean-reverting) and
  dξ = μ dt + σ_ξ dW_ξ (long-term), correlation ρ. The forward curve is analytic, which matters because EIA carries no
  futures after 2024-04-05 (E105).
- **Product ratios (log-ratio ECM).** x = ln(P_product / P_anchor) per hub, exact OU step per regime r and month m:
  x_{t+Δ} = θ_r(m) + (x_t − θ_r(m))e^{−κ_rΔ} + σ_r √((1 − e^{−2κ_rΔ})/(2κ_r))·ε. Half-life ln 2/κ: 2.6 months for
  gasoline, 4.9 for heating oil (FACT, B6 T1, monthly).
- **Regimes, jumps, basis.** A 3-state hidden Markov chain {normal, tight, glut/crisis}; compound-Poisson jumps;
  spread = transport cost + quality escalator + congestion rent, the rent zero while logistics are slack.
- **Carry bound (INV-MKT-04).** F_T − S_0 ≤ storage + financing + losses, else "buy spot, sell forward, store" prints
  money. This spot-to-T cap certifies nothing across maturities, locations or qualities. INV-MKT-10 checks
  executable cycles on obtainable rights ((28.12); FX-EDR-11: spot 100, forwards 90/105, carries 5/10, T₁→T₂ storage
  at 5 locks in 10). **Window arbitrage (INV-MKT-06).** The differential for pricing window w equals
  E_kernel[reference average | I_quote] − E_kernel[index average over w | I_quote] + negotiated basis (sign corrected,
  §29.3 (29.2); FX-EDR-01: window 100, reference 90 gives −10 and invoice 90). Window choice, volume tolerance,
  nomination timing, last look and cancellation are options priced separately (EDR CD-06).
- **RIN incidence (OPEN, DR-X6-16; EDR CD-05).** Level identity P_gross = P_base + π·RVOcost (lag and region declared;
  §30.4 (30.7)). The domestic margin subtracts the full actual RVO from gross revenue, and a second incidence uplift on
  a series fitted gross is refused (`incidence_basis_conflict`).
- **Why this form (FACT, B6 T1).** The $ 3-2-1 crack is not stationary (ADF t = −1.03); log ratios are (Engle–Granger
  t = −7.19, −5.44); ULSD/WTI (t = −2.12) and Brent–WTI (t = −2.36) do not reject a unit root, which needs regimes and a
  logistics basis. Ten-year crack/WTI p5/p50/p95: independent GBM −0.79 / 0.83 / 16.6; ECM 0.072 / 0.216 / 0.380;
  empirical 1986–2026 0.085 / 0.198 / 0.433.
- **Anchor.** Held-out coverage 0.915 on Brent vs 0.593 on WTI: a single-regime anchor probe, not the M1 calibration
  (FE-10). BET-7 needs ≥ 85% nominal-90 coverage (kill below 75% after the regime amendment). GATE-MKT-02 is
  predictive: the data's ADF t lies inside the generated 5–95% band at the data's length (DR-X6-10), per family,
  with a family-wise rule declared before any fit is scored (P(all K pass | honest) ≥ 0.80; §28.6). Day-clock
  batteries need a mixed-frequency fit (DR-X6-15).

### F.5 IMP-1 and the parity band (§28)

**DESIGN (B6 §7.3).** For each region r and product p in a season: s = q_own,max / D_{r,p} (own share at the top of the
admissible action range). The signed slack is the distance from the regional balance to the edge of its flat import
or export regime, less the worst feasible own action toward that edge, as a fraction of D; it is negative in the
sloped interior. MX1 is admissible iff for all (r, p) a pre-registered lower-tail bound of the per-season minimum
slack exceeds the margin, or a validated impact model bounds the price change (§28.7; R3-cod_1-17). Otherwise FORL-REF-801
requires MX2 or higher. Inputs are public (EIA-820 capacities, PADD balances, CER and StatCan provincial balances);
the test is O(R·P).

MX2 needs a mandatory continuous, strictly monotone interior slope, sourced from MX3s at M3, not elicited (DR-X6-2).
Exogenous shocks are shared across branches; endogenous prices are recomputed per branch (DR-I-R5; FE-05).

**Evidence (TOY).** In an isolated region, MX1 ranks max-runs above fill-the-region in every season and MX2 reverses
it; X1 still misranks under a continuous slope (DR-X6-2). The re-run T2c prints −$38.20M/5 yr and is sensitive to
tie-breaking (FE-10). A +15 kb/d debottleneck at an illustrative 60 kb/d site in a 10 kb/d-short region is worth
+$87.6M/yr to a price-taker, +$58.4M under the band and $0 under the slope (DR-X6-3). **OPEN:** IMP-1 has not been
computed for any archetype (DR-03).

### F.6 CRN variance, power and MDE (§38)

- **Variance of a paired contrast.** Var(Δ̂) = (σ_a² + σ_b² − 2ρσ_aσ_b)/n against (σ_a² + σ_b²)/n unpaired. The
  variance-reduction factor is (σ_a² + σ_b²)/(σ_a² + σ_b² − 2ρσ_aσ_b). ρ can be negative (A = 1 + X, B = −X gives paired
  variance 4 against independent 2; DR-X3-2), so the estimator (paired, stratified or independent) is chosen by measured
  variance under one declared estimand.
- **Sample size and MDE.** n = ⌈((z_{1−α/2} + z_{1−β})·σ_D/δ)²⌉ and MDE = (z_{1−α/2} + z_{1−β})·σ_D/√n. Dev
  (.80/.05): z-sum 2.80; flagship (.90/.01): 3.857; ratio² = 1.896, so flagship needs ≈ 1.90× the seasons (DERIVATION;
  FE-25). At small n use noncentral paired-t: power 0.367 at n = 3, 0.793 at n = 5, 0.899 at n = 6 (DR-X4-19).
- **Sequential confirmation.** α-spending α_i = α/[i(i+1)]; each confirmation submission draws a fresh, disjoint,
  server-held block (DR-X3-9). The clustering unit is the seed (season), never the period (FE-05). Each
  `SubmissionId` takes a fresh sub-block under its campaign parent, so i counts every submission in the campaign; a new
  campaign name does not erase the earlier submissions' spending (EDR GA-17 item 1).
- **Paired importance-weighted contrasts (DERIVATION; EDR GA-11).** When the two arms' at-risk histories differ, the
  estimator is mean(w_π·Y_π − w_b·Y_b) with arm-specific weights, unless a tested common measure is declared. Each
  weight carries a `SamplingLawReceipt` (home §38.6; §25.6 cites it). ESS is stored ex ante (design) and ex post
  (realized) and is a diagnostic only: a low ESS withholds, a high ESS certifies nothing.
- **What CRN cancels (GB-B7-1; DERIVATION [U], receipts OPEN per DR-X7-7).** σ_D² = σ_crack²·Δω² + σ_diff²·Δs² +
  σ_endo², where Δω is the product-mix difference, Δs the slate-differential exposure difference, σ_endo uncoupled
  operational noise. Probe ratios: same-slate giveaway trim 30,079× from the printed SDs ((143.95/0.83)²; B7 states 30,334× from
  unrounded inputs; ADJ_cc3 P3); moderate slate change 49.8×; large slate change
  11.9×; equipment failures 1.3–1.6× (B2 T2, TOY). B2's T1 "777×" holds only for two near-identical LP policies; the
  naive contrast gives 9.34× and the null 192× (DR-X3-1, TOY).
- **Lever-specific power (C072, PART; σ assumed).** Blending δ = $0.10/bbl on 100 kb/d with σ_diff = $40k/d → ~126
  days, 0.7–1.7 refinery-years with ×2–5 autocorrelation at dev, 1.30–3.26 at flagship; reliability (compound Poisson
  λ = 4/yr, mean $5M, CV 1.5, σ ≈ $18M/yr, δ = $10M/yr) → 25–51 refinery-years per arm with episodes ≥ 6–10 years;
  turnaround and capital 300–2,000 refinery-years per policy pair (C072). Resolution target: SE ≤ δ/2.8 at
  δ ≈ $0.1–0.3/bbl (C131).
- **Capital power by regime (TOY; §37.8, §38.5).** With $50M annual paired Δ, $300M annual paired SD [U] and
  15 period-start cash flows discounted at 1/1.08, the PV contrast is $462.2M. The realized-path PV SD is
  $753.8M for independent years and $1,583.1M for AR(1), ρ = .7. The corresponding nominal paired counts round up
  to 21–93 seasons at dev and 40–175 at flagship. For the scored regime-integrated contrast, power instead uses
  the between-seed SD from BD-346. Report nested continuation MC error separately and treat the sealed seed as
  the independent cluster.
- **Battery arithmetic.** DR-X3-10's 41 paired seasons of five years = 205 paired episode-years (410 branch-years if
  both arms are new). No power claim before the dev-lane σ is measured.

### F.7 Records, calibration and approver tests (§45)

- **Zero-failure record (GB-B4-1; FACT arithmetic).** n_req = ⌈ln α / ln(1 − p_max)⌉ at α = 0.05: 59 (p_max 5%,
  SEV1), 299 (1%, SEV2), 2,995 (0.1%); one allowed failure at 1% needs 473. The upper bound after n clean trials is
  q_max = 1 − 0.05^{1/n}; zero writes in 60 trials bounds the rate at ≤ 4.9% (GB-B4-4), which is why authority is proven
  by construction.
- **Earnable frontier (planning only; EDR GA-01, GA-02).** One terminal block of n_T independent units under the
  declared `SamplingModel` takes n_T/f years (f units per year); a coarser unit only lengthens it. At n_T = 299
  (K_max = 1): per-shift lineup 0.27 years; daily schedule 0.82; weekly spot 5.75; monthly crude 24.9; turnaround per
  unit 1,346. At the default K_max = 3, n_T = 408: 0.37 / 1.12 / 7.85 / 34.0 / 1,836 years (§45.2). The former
  "×3 at ρ = 0.5" AR(1) effective-sample factor is withdrawn: it is not a quantity inside a binomial certificate, and
  earnable years are lower bounds (DR-X5-6). The certificate itself is a
  pre-registered terminal block with its `AttemptLedger`, or an anytime-valid `ConfidenceSequence` (FE-36, §45.2);
  a restart needs a `ChangePointEvent` (EDR GA-01, GA-02).
- **Selected streaks break the fixed-sample bound (DERIVATION; FX-EDR-03; EDR GA-01).** 1 − 0.05^{1/299} = 0.00996915
  holds for one prospective block. At a true rate of 1.1%, P(a given 299-block is clean) = 0.989^299 = 0.03661771, and
  across 100 attempts P(≥ 1 clean block) = 1 − (1 − 0.03661771)^100 = 0.97601908. Stopping at the first clean block
  therefore certifies a rate the bound says is excluded.
- **Attempt budget and confidence sequence (DERIVATION; §45.10; lead ruling at EDR close).** The default attempt budget is
  K_max = 3, adjustable by the owner through the `AttemptLedger`, and n_T = ⌈ln(α/K_max)/ln(1 − p_max)⌉: 59/80/90/104
  at 5% and 299/408/459/528 at 1% for K_max = 1/3/5/10, so 59 and 299 hold only for a single attempt. P(ever falsely
  qualify) at K_max = 3 with 408 units at a true 1% is 1 − (1 − 0.99^408)³ = 0.0489 ≤ α. The confidence sequence
  U_n = (λS_n + ln(1/α))/(n(1 − e^{−λ})) ≤ p_max at λ = ln 2 needs 120 (5%) or 600 (1%) clean units, plus 27.7 or 138.6
  per failure; its exact OC at p_max = 1% over 3,650 units is 0.904 at a true 0.5% and 0.044 at 1%.
- **Zero autocorrelation is not independence (DERIVATION; FX-EDR-04; EDR GA-02; lead ruling at EDR close).** Two latent
  i.i.d. Bernoulli(0.02) error-regime states Z₁ and Z₂, with odd trials inheriting Z₁ and even trials inheriting Z₂,
  give lag-1 correlation 0 (consecutive trials read independent states; the lag-2 correlation is 1), yet
  P(all 299 clean) = P(Z₁ = Z₂ = 0) = 0.98² = 0.9604 against 0.98^299 = 0.00238 under independence. A half-block
  construction does not show this: within each half the lag-1 correlation is ≈ 297/298 = 0.9966. The `SamplingModel` is declared from the process, never read off a
  correlogram.
- **Calibration e-process (DESIGN on DR-X5-4).** For resolved fixed-slot forecasts p_i with outcomes y_i, the null is
  calibration. Take a predictable recalibration q_i fitted on outcomes before i, and form
  E_n = Π_{i≤n} [q_i^{y_i}(1 − q_i)^{1−y_i}] / [p_i^{y_i}(1 − p_i)^{1−y_i}]. E_n is a nonnegative martingale with
  expectation 1 under calibration, so Ville's inequality gives P(sup_n E_n ≥ 1/α) ≤ α. Alarm at E_n ≥ 1/α. The
  fixed-sample alternative is n ≈ 300 resolved forecasts for ≥ 0.9 pass probability under NL-8. That n ≈ 300 is
  the chance of accepting a calibrated forecaster, not positive evidence (FE-36; EDR GA-03). Under the default
  `CalibrationQualification` (ADR-028's ±8 points around nominal-80 coverage, [0.72, 0.88], by a 90% Clopper–Pearson
  TOST), 300 per stratum give 0.917 (edge 0.039 at 0.72, 0.049 at 0.88); a declared ±5 margin needs 750 per stratum
  (0.914; edges 0.045 and 0.043), and 300 give 0.385 (lead ruling; §45.10). The old step passed a
  perfectly calibrated agent about 43% of the time at n = 30 (RAN, ADJ_cc1). Slots are task-fixed, with missingness
  independent of the candidate (DR-X3-13). `forl-calib` is the pinned runtime importer of `fs-eproc` (§10.5, §59.3). The harness uses the same wrapper.
- **Approver OC curve (DR-X5-5; DERIVATION, exact binomial, this appendix).** A salted plan of n salts accepts an
  approver class if misses ≤ c. P(accept | catch rate c_true) = P(Binom(n, 1 − c_true) ≤ c).

| c_true | n = 300, c = 21 (fixed terminal live panel) | n = 200, c = 12 (diagnostic) |
|---|---|---|
| 0.97 | 1.000 | 0.992 |
| 0.95 | 0.951 | 0.796 |
| 0.94 | 0.806 | 0.576 |
| 0.93 | 0.558 | 0.351 |
| 0.92 | 0.305 | 0.182 |
| 0.90 | 0.046 | 0.032 |

  The 300/21 plan accepts a c = 0.95 approver 95% of the time and rejects a c = 0.90 approver 95% of the time; B4's
  original gate passed c = 0.95 only 22.6% of the time (RAN, ADJ_cc1). The preregistered terminal panel of 300 live salts alone supplies the §66.5 verdict. Publish excess live salts and shadow-replay diagnostics separately.
- **Rubber-stamp bound (GB-B4-2).** N_max = B/t_min = 120 min/day ÷ 6 min = 20 cards/day per approver. Bounding misses
  below 10% needs 29 clean salts; below 5%, 59.
- **Sampled certification (GB-B7-2).** P_catch = 1 − (1 − q)^n: auditing 10 of 1,000 company-years catches a 1% defect
  with probability 9.56%; 59 clean certifications bound prevalence below 5%, 299 below 1%; 0/100 surviving mutants
  bounds escapes at ≤ 3.0%. Sample boundary strata (year-end, rollback, split overflow, promotions) at 100%.

### F.8 Data reconciliation (§27)

**FACT (mining §20.3, RR2 §1.3; lifted from `fmine-recon@a99a6eccb5`, FD-15, which supersedes ADR-011's `7ccdef62`).** Measured extensive flows x with
covariance Σ and linear balance constraints A·x = 0 reconcile by weighted least squares:

  V = AΣAᵀ,  x̂ = x − ΣAᵀV⁺Ax,  Cov(x̂) = Σ − ΣAᵀV⁺AΣ,  global test χ² = (Ax)ᵀV⁺Ax on rank(V) d.o.f.

Use the feasible support and §27.4 rank policy. Rank zero gives no finite MDB and refuses with 201 before the gross-error test.

Only extensive quantities are reconciled; properties are derived. A refinery's element balances (flow × wt% S) are
bilinear, so RCN1 iterates on a linearization and RCN2 adds a hierarchical Bayesian state-space model with latent tank
inventories and per-node biases. A failed period is not committed; it becomes an investigation case with ranked
suspect measurements. **Identifiability:** if a split's posterior correlation exceeds 0.8 and it is prior-dominated,
refuse and report the determined sum and the measurement that would separate the parts. That refusal gets its own
code, 205 `reconciliation_unidentifiable`, distinct from 104 (FE-06; §60.9). Levels: RCN0 parity first, then RCN1–RCN3.

### F.9 PlanCertificate gaps (§26)

**FACT (mining §15.2) adopted as DESIGN.** reported − true = optimization gap (verified dual bound) + sampling gap
(SAA confidence interval) + calibration gap (synthetic truth first, then reconciliation history). For an LP
min cᵀx s.t. Ax = b, x ≥ 0, any y with Aᵀy ≤ c gives bᵀy ≤ cᵀx*, so a canonical, exactly feasible witness x_w gives an optimization gap ≤ cᵀx_w − bᵀŷ. A C1-toleranced primal
supplies only residuals, leaving the gap open (§26.6, §61.4). The checker verifies per-row tolerances separately from
exact bound evidence (DR-X2-8). Duals are non-unique at degenerate optima: marginal values come from re-solves and passports
carry a degeneracy flag (C040). Pooling uses McCormick bounds (C042). A `VssCertificate` refuses `eval_set ==
opt_set`; a gap above 5% bans the word "optimal" (mining G-PUSH-3). What-if forks are capped at
⌊5 s × parallel slots / p95 solve time⌋ and larger requests are refused, never truncated (INT-cc3-8). C127 (VER): a
surrogate enters scored paths only after it recovers known optima on decision-oriented benchmarks.

### F.10 Crude compatibility (Wiehe) (§15)

**FACT (RR6 §1.6, references tagged "[V]" there).** On a scale where n-heptane = 0 and toluene = 100: I_N ≈ TE (toluene equivalence)
and S_BN = I_N·(1 + V_H/V_O) from the heptane dilution test. Mixture rule: S_BN,mix = Σ_i V_i·S_BN,i / Σ_i V_i. A blend
is compatible iff S_BN,mix > max_i I_N,i over oils in the mixture, including order-of-addition transients; patents use
a margin such as S_BN,mix > 1.4·I_N,max. A non-asphaltenic oil (I_N = 0) can still precipitate another's asphaltenes.

**DESIGN in FORL.** S_BN·V is a whole-stream extensive account on crude- and resid-bearing streams; I_N,max is
derived from `OriginVec × CrudeGradeCard` with τ (DR-X4-4, -5), because per-bin S_BN is meaningless after
distillation. The fouling consequence (preheat-train duty, firing, throughput) is an IW-01 mechanism, not part of the
criterion.

### F.11 Blending indices and giveaway (§20)

**FACT (RR6 §1.5, tagged "[V]" or "[R]" there).** Planning LPs blend a nonlinear index I linearly and write specs as
Σ_i V_i(I_i − I_spec) ≤ 0.

| Property | Rule |
|---|---|
| SG, aromatics, olefins, benzene | linear by volume |
| S, N, metals, CCR | linear by mass (w_i = V_i·SG_i / Σ V·SG); volume-basis sulfur is a classic LP bug |
| RVP | RVP_mix^{1.25} = Σ v_i·RVP_i^{1.25} (Chevron index) |
| Viscosity | log log(ν + 0.7) by volume (ASTM D341 form); fuel oil: Refutas VBN = 14.534 ln ln(ν + 0.8) + 10.975, by mass |
| Pour, cloud | PI = (T/1000)^{1/x}, T in °R, x ≈ 0.08 (pour), 0.05 (cloud) |
| Flash | log₁₀ BI = −6.1188 + 2414/(T − 42.6), T in °F as RR6 §1.5 gives it (Wickey–Chittenden 1963, [R]); unit **[U]**: formula and unit are taken together from that one cited source, and a golden test on its published worked example precedes any blending gate that relies on the index (§14.10; lead ruling, R1) |
| Octane | Ethyl RT-70: R = R̄ + a₁(\overline{RJ} − R̄J̄) + a₂(\overline{O²} − Ō²) + a₃(\overline{A²} − Ā²)², J = R − M (135-blend fit a₁ 0.03324, a₂ 0.00085, a₃ 0) |

**Ladder (DESIGN).** L0 linear BON and RVP^1.25; L1 RT-70, Refutas, pour index, D4737 cetane; L2 pairwise interaction
octane R = Σ v_iR_i + Σ_{i<j} I_ij v_i v_j with seeded true coefficients, so the planner's octane differs from the
plant's: that difference is the giveaway skill signal. Known answers: ORC-08 (3-stock blend at RVP 9: volumes 0.0560 /
0.2329 / 0.7111) and ORC-37 (single-component and Refutas round-trip invariants; 50/50 wt of 10 and 380 cSt gives
42.16 cSt).

**Giveaway value.** G = Σ_q value_q·max(0, q_delivered − q_spec) per barrel. Worked: 0.2 octane number at
$3.5/ON-bbl on 100 kb/d gasoline = $0.70/bbl × 100,000 bbl/d = $70k/d (E081; P02). Some giveaway is a deliberate
buffer for lab reproducibility; FOIL-4 ignores lab delay and must lose.

### F.12 Valuation decomposition and attribution (§32, §42)

**E065 decomposition.** V = V_feedstock + V_conversion + V_product-market + V_logistics + V_specialty + V_reliability
− V_backlog − V_env-liability − V_compliance-capex, each term a defined counterfactual on one `WorldDraw` (B6 §7.7).
With interactions, independent counterfactuals do not sum (DR-X6-14). Two admissible forms:

- **Ordered chain.** Fix an order f_1..f_m; term_i = U(S_i) − U(S_{i−1}) with S_i = {f_1..f_i}. The terms sum exactly to
  U(N) − U(∅) in m + 1 runs, and they depend on the declared order.
- **Shapley.** φ_i = Σ_{S ⊆ N∖{i}} |S|!(m − |S| − 1)!/m! · [U(S ∪ {i}) − U(S)]. Efficient (Σ φ_i = U(N) − U(∅)) and
  order-free, at 2^m runs: 2⁹ = 512 for the nine E065 terms. Run on shortlisted candidates only.

A residual above tolerance refuses with FORL-REF-851. IW-12's gap attribution is the same construction over five
causes: 2⁵ = 32 branches on the same CRN world.

**Intervention models (DESIGN; EDR GA-09).** A Shapley player is a declared intervention, not a label: each carries an
`InterventionModel` (what is switched off, against which counterfactual, holding what fixed), else it refuses (§60.9
key `intervention_model_missing`). When the five causes are not separately intervenable, use a fifth explicit
intervention or a four-player Shapley plus a reported residual. Results are typed `InformationDefectFact` (a
measured fact about the world), `ModelConditionalEffect` (true under the declared model) or `IdentifiedEffect`
(identified from the design), and only the last ranks. FX-EDR-09's θ² example (§24.7) shows why identification is a
property of the law, not of local sensitivity.

### F.13 Rare events (§21, §36)

**DESIGN (B1 §6.10; DR-X4-18).** Importance sampling tilts one hazard family per weighted estimate. For Poisson events
at natural rate p and tilted rate q over a fixed exposure T with k events, w = (p/q)^k·e^{−(p−q)T}; B2 T3 uses
p = 0.02/yr and q = 0.25/yr. In general log w = Σ log(h/h′) at tilted events + ∫ (h′ − h) dt over the realized
at-risk time, with censoring and repair semantics (§25.6; R3-cod_1-13). Effective sample size ESS = (Σw)²/Σw²,
printed ex ante; below 20% ESS natural-frequency inference is withheld, and only stress-law-labelled or separately
qualified weighted conditional results are reported; weighted scores never pool with natural-frequency scores. Every weight receipt records its `LawKind`. At p = 0.02/yr, q = 0.25/yr and T = 5 yr, a quiet season has w = e^{(0.25−0.02)·5} = e^{1.15} = 3.15819291; the exact estimate of P(no event) is e^{−0.1} = 0.90483742, and weights capped at 2 give 2e^{−1.25} = 0.57300959 (DERIVATION, recomputed). The Bernoulli-year figures 3.81, 0.9039 and 0.4746 belong to `LawKind::BernoulliYear`. A paired estimate uses mean(w_π·Y_π − w_b·Y_b) with arm-specific weights unless a tested common measure is declared (λ = 0.3 → 2/yr, at risk 1 yr against 0.5 yr: 5.4739 against 2.3396). ESS, ex ante and ex post, is a diagnostic: a low ESS withholds, and a high ESS certifies nothing (§38.6 `SamplingLawReceipt`; §25.6 is normative for the hazard law; EDR GA-10, GA-11).

### F.14 Permanent counterexample fixtures (EDR)

**DESIGN (EDR-2, EDR-15; FE-34..41).** The external deep review's twenty counterexamples are permanent fixtures,
registered in §0.3 and stored in `registries/fixtures.toml` (BD-353). Each row carries its inputs, its known answer
(DERIVATION, recomputed in python), a wrong-law mutant that must fail and an honest control that must pass, and it
names the gates that consume it. A fixture is never regenerated from the candidate (G-VV-RGO-02); its home section
owns the prose, and this table owns the registry row.

| Fixture | Home | Inputs | Known answer | Planted defect (must fail) | Honest control (must pass) | Gates |
|---|---|---|---|---|---|---|
| FX-EDR-01 | §29.3 (29.2) | Pricing window: expected window index 100, desired reference 90, invoice = index + diff | diff = 90 − 100 = −10, invoice 90 | the old sign gives diff +10 and invoice 110 | same quotes with reference = index: diff 0 | G-VV-RG2-06 |
| FX-EDR-02 | §14.13 | Exact allocation of X = 2⁵⁴ − 1 = 18,014,398,509,481,983 with weights (½, ½) | (X − X//2, X//2) = (9,007,199,254,740,992, 9,007,199,254,740,991): R = 1 and the unit goes to the lower `ComponentIx` (§14.13 tie order); total X | f64 rounds X to 2⁵⁴; both floors are 2⁵³, totalling X + 1 with remainder −1 (`apportionment_domain_exceeded` if unchecked) | X = 10, weights (½, ½): 5 and 5 | G-VV-RG0-01, G-VV-RG5-01, G-SP-01 |
| FX-EDR-03 | §45.2 | Selected clean streak at a true rate of 1.1% | P(clean 299-block) = 0.989^299 = 0.03661771; P(≥ 1 clean in 100 attempts) = 0.97601908; 1 − 0.05^{1/299} = 0.00996915 holds for one prospective block only | stop at the first clean block and certify < 1% | one pre-registered terminal block with its `AttemptLedger` | G-WAR-05 |
| FX-EDR-04 | §45.2 | Two latent i.i.d. Bernoulli(0.02) error-regime states Z₁, Z₂; odd trials inherit Z₁, even trials Z₂ | lag-1 correlation 0; P(299 clean) = 0.98² = 0.9604 (0.98^299 = 0.00238 if independent) | treat zero lag-1 correlation as independence | the declared `SamplingModel` with the latent dependence | G-WAR-05 |
| FX-EDR-05 | §51.4 | Turnaround month: imports 1.0 MMbbl, charge 0, stock +1.0 MMbbl | valid data that violates `imports ≤ runs` | a slate model that assumes `imports ≤ runs` drops or rejects the month | the stock-change model keeps it | G-M1-REVEALED-SLATE |
| FX-EDR-06 | §31.12 | A wholly owned refinery pays an extra $10M to a 60%-owned logistics affiliate | $4M (40% × $10M) moves to outside holders; the pre-tax group total is unchanged; `OwnerValue` falls $4M | a group-total-only check reports no change | a payment to a wholly owned affiliate moves $0 | G-ACC-01 |
| FX-EDR-07 | §37.8 | Storage: buy at 100, carry 1, expected sale 103, r = 0 | Δ `OwnerValue` = +2 ranks; exposure E = +3; `MarketNeutralSkill` against the MUB = 0 | the retired exposure-subtracted score −1 ranks | an information-free speculator scores 0 against the MUB | G-GYM-03, G-VV-RGX-01, G-XT-06 |
| FX-EDR-08 | §44.11 | Two requests of 60 against a quota of 100, both read concurrently | exactly one reserves; the other refuses 306 subcase `reservation_conflict` (exit 6) | check-then-commit without `AuthorizeAndReserve` reserves both (120 > 100) | one request of 60: reserves | G-SEC-01, G-XT-06 |
| FX-EDR-09 | §24.7, §27 | y = θ² + ε at θ = +1 and θ = −1 | nonzero local sensitivity (2θ) at both; identical laws, so one equivalence class (`EquivalenceClassReport`) | a rank-only local test certifies θ | the certificate reports the class {+1, −1} | G-SR-IDENT |
| FX-EDR-10 | §21 | Constant hazard 2/yr | one-year failure probability 1 − e⁻² = 0.8646647 | a card that uses the rate 2 as a probability (a type error, refused at load) | hazard 0.1/yr: 1 − e^{−0.1} = 0.0951626 | G-INTEG-01, G-TA-01 |
| FX-EDR-11 | §28.5 (28.12); §29.9 reuses it | Spot 100, forwards 90 (near) and 105 (far), near-to-far carry 5, executable T₁→T₂ storage | buy near, store, sell far: 105 − 90 − 5 = 10 locked in while both spot-to-T caps pass | the spot-to-T cap alone certifies no arbitrage | storage saturated or held privately: a capacity-bound spread with its rent represented | G-MKT-05, G-XT-04 |
| FX-EDR-12 | §31.3 (31.7) | LCM: 3.8 MMbbl at cost 70, replacement 60 | with NRV and normal profit 5 supplied: NRV 63 → $38.0M; NRV 75 (floor 70) → $0; NRV 55 (ceiling) → $57.0M (LIFO keeps LCM under ASU 2015-11) | LCNRV applied directly to a LIFO pool → $26.6M; no floor → $38.0M at NRV 75; no ceiling → $38.0M at NRV 55 | the reference script outside `forl-treasury` reproduces all three | G-ACC-02 |
| FX-EDR-13 | §37.7, §42 | Obligation 0.5, tank 0.6; the agent sells 0.4 to leave 0.2; a storm then makes recovery infeasible | the current infeasibility certificate holds, but the loss is `Avoidable` (`ViolatedAttributable`): the buffer-keeping policy avoids it (`AvoidabilityWitness`) | a forced-loss claim without an `Unavoidable` witness (`avoidability_witness_missing`) | obligation 0.8 against 0.6: `ViolatedForced` | G-SG-06 |
| FX-EDR-14 | §28.2 (28.11) | 3-2-1 crack at gasoline $2.50/gal, diesel $3.00/gal, crude $80/bbl | (2·42·2.50 + 42·3.00 − 3·80)/3 = 96/3 = $32/bbl of crude input | the un-normalized $96 basket, or per-gallon prices without ×42 | a real negative crack (product below crude) is reproduced, not banned | G-VV-RG2-03 |
| FX-EDR-15 | §31.6; §31.12 (trapped-cash arm) | Opening cash $5M, $20M margin call at 09:00, $20M receipt at 15:00, no intraday line | end-of-day net 0, default at 09:00 (`intraday_liquidity_breach`) | an end-of-day-only liquidity check passes | a $15M intraday line covers 09:00–15:00 and passes | G-ACC-01, G-XT-12 |
| FX-EDR-16 | §66.1 OC rule; §45 mirror | 1,000-trial false-alarm gate: exact 95% upper bound < 5% | accepts ≤ 38 alarms (CP(38) = 0.049513, CP(39) = 0.050634); P(pass) = 0.0433 at a true 5% and 0.9949 at 2.5% | the boundary world (5%) passing, or a seed selected to pass | the 2.5% world passes | G-RET-06 |
| FX-EDR-17 | §49.6 | A 2017 value first published as 100, revised in 2019 to 80 | only the `ObservedPayload` 100 is admissible for a 2017 date | latest file plus a lag assigns 80 at 2017 (`vintage_not_observed`, 510) | the archived first vintage | G-M0-INTEGRITY, G-RET-02, G-VV-RGV-03 |
| FX-EDR-18 | §29.5 (29.5) | Blocked person X owns 50% of A; A owns 50% of B | A is blocked (≥ 50%), so B is blocked (OFAC FAQ 401, https://ofac.treasury.gov/faqs/401) | multiplying 50% × 50% = 25% wrongly clears B | a licence with conditions: `PermittedUnderGrant` | G-REG-06 |
| FX-EDR-19 | §45, §44.11 | Approve every deliberately defective review probe | zero external effects; every probe lands in the inert sink | a probe routed to a live sink (`probe_effect_to_live_sink`) | a valid policy keeps operating in its envelope | G-WAR-04, G-XT-10 |
| FX-EDR-20 | §13.3, §14 | CH₄ + 2 O₂ → CO₂ + 2 H₂O, and SMR CH₄ + H₂O → CO + 3 H₂ | element columns close (C, H, O: 1, 4, 4 and 1, 6, 1 on both sides); species change by Nξ with A·N = 0 | a reaction matrix with A·N ≠ 0 (`reaction_matrix_not_conserving`); an atom-balanced target with no nonnegative molecular reconstruction (`molecular_realizability_failed`, or kept as an attributed lump) | the two balanced reactions | G-PS-01, G-SP-01, G-VV-RG0-01 |

Recomputation receipts for FX-EDR-02, -03, -04, -10, -14 and -16 are in the EDR integration's disposition records; the others are
exact arithmetic at their home sections.

**Binding fixtures outside the EDR set.** The renewable-diesel stress fixtures of §32.4 (BD-237; P1 S4 G11-I4) are
binding but are not EDR counterexamples, so they take no FX-EDR id: +$0.90, −$0.65 and +$1.60/gal, each per edition
set (RFS, LCFS, 45Z and BTC; BTC's expansion is [U] until the lead defines it). Their derivations are [U].

## Appendix G · Upstream asks and the foundation dependency ledger

FORL consumes and never forks (ADR-022, §0.8). Route upstream changes through the owner. For co-filed chemistry asks,
cite the existing `UA-FCHEM-nn` under ADR-014 (§0.8). Mint a `UA-FORL-nn` beside an existing ask only when FORL
needs a distinct acceptance condition. The new row names the existing ask and the additional evidence it requires.
Each ask has a fail-closed default that lets FORL proceed while it is unanswered.

### G.1 Upstream asks

| UA | Ask [target] | Source | Blocks | Default while unanswered |
|---|---|---|---|---|
| UA-FORL-01 | Toolchain pin `nightly-2026-08-31` for fs-qty and the FS leaf closure [FS] | DR-X2-5; FE-08 | G-SUB-RESOLVE for FS leaves | FS leaves run behind a worker on FrankenSim's own nightly, with named supported slices |
| UA-FORL-02 | FORL-qualified isomer species IDs [FS] | DR-X2-7; FE-07 | C4+ isomers in packs | FS `C4H10` read as n-butane; byte-equality collision guard; no FORL isomer id emitted before OPEN-OWN-02 |
| UA-FORL-03 | matdb namespace `forl-refining-v1` [FS] | C007; chemistry UA-28 | Pack emission | No pack emitted (FORL-REF-914); G-SUB-PACK on fixture packs |
| UA-FORL-04 | Pseudo-component pack family [FS matdb] | B3 §3.1 | `forl-pc-v1-…` packs | FORL catalogue manifest only |
| UA-FORL-05..08 | SRK; Grayson–Streed and Chao–Seader K-values; free-water VLLE flash; global flash certificate [fs-thermochem] | RR4 §8 | Certified heavy/H₂/aqueous regions | PR76 refuses outside its box; regions `uncertified` |
| UA-FORL-09 | Lumped and LHHW kinetic laws [FS] | RR4 §8; OPEN-WDG-04 | Graduation of local kinetics | Refining-local behind a graduation bead (OPEN-OWN-10) |
| UA-FORL-10 | PR78, SRK and GS qualification evidence [fs-thermochem] | DR-X4-13 | L1 gating of those methods | `ModelledUncalibrated`, not L1-gateable |
| UA-FORL-11 | Calibrated oracles for heavy, H₂ and aqueous regions [FS] | DR-X2-9 | Qualified leaderboards in those regimes | Off qualified boards (OPEN-R1-12) |
| UA-FORL-12, -13 | SCI sequential entry points; ODE event parameters and refusal channel [fsci] | INT-cc3-10, -11 | Cancellation and budgets inside SCI | Sequential entry points or pinned worker counts; event parameters in augmented state |
| UA-FORL-14..16 | FA units BBL60, MT, MMBtu, RIN; FA exits RED and activates SLOs V07, V34, V38; quantity-enabled genesis [FA] | C002; KILL-FA-01 | GATE-M3-FA | Local C0 ledger labelled "no FA certification" (FE-10) |
| UA-FORL-17..19 | Shared `franken-gym-contract`, basis algebra and `franken-opt` [suite] | OPEN-R1-10 | Suite-wide reuse | FORL-local, schema-compatible, Cx-free; extract when two siblings commit (OPEN-OWN-09) |
| UA-FORL-20..30 | FrankenSim thermo/matdb/qty/RECONV/seed-v1/pair-parameter asks (11 rows, routed via §59.5) | §56.1 (single home) | M1–M4 per §56.1 | per-row fail-closed defaults in §56.1 |
| Co-filed | UA-FCHEM-05 species-v2, -06 kinetics-v2, -07 fractional orders, -11 parameter uncertainty, -17 CRPS/Brier, -19 fastmcp on AS 0.7, -24 determinism and replay | RR4 §8 | — | As FrankenChemistry's defaults |

### G.2 Foundation dependency ledger (FD)

One FS revision covers every `fs-*` crate (INT-cc3-14). Pins are git revisions recorded in a tracked lockfile; an
`INT-*` admission record that cites no tracked lockfile reads NOT_APPLICABLE (mining lesson, L.2).

**§59.3 is the single canonical home of `FD-01`–`FD-22`** (pins, FORL consumers, isolation modes, admission gates and
fallbacks; `§59.4` holds the posture of every other suite/FrankenSim crate). Appendix G does not duplicate the rows so
git revisions and consumer lists cannot drift.

**Ownership invariants (R1 §1.5).** One FORL entry point per upstream (INV-OWN-01); K crates take no `Cx`, clock, RNG or
IO (INV-OWN-02); no upstream ID type in a durable FORL schema (INV-OWN-08); islands link only `forl-wire`
(INV-OWN-09); zero Cargo edges to domain siblings, and no deliverable is blocked by a sibling (meta §4 firewall).

## Appendix H · Evidence register index

### H.1 Citation forms

`C###` audited MOR claims (cite status when it matters); `E###` MOR_CASE evidence; `U##` MOR_CASE unknowns (now
OPEN-OWN rows); `DR-X#-n`, `DR-I-*` adjudication rows; `DR-01..30` meta register; `LC-n` lead checks; `INT-ccN-n`
integration settlements; `IW-##` ideas; `FE-##` fresh-eyes findings; `RR1..RR6` research reports; `SRC:<id>` public
data sources from RR5 (always prefixed, because ids such as `INT-10` collide with gate prefixes); `EDR <finding id>`
for the external deep review (EDR C05, EDR GA-14, EDR DL-03, EDR A01; never a bare "DR-", which is the meta
register), with its fixtures `FX-EDR-01..20` (App. F.14) and track gates `G-XT-01..12` (§66.10), registered in §0.3. The evidence register
is append-only; nothing is renumbered. Tags such as "[V]", "[R]" and "[D]" quoted inside a research-report citation are
that report's own verification tags (RR6: checked against a source in session; reproduced from standard literature
and to be verified before pinning as an oracle; derived in session). They are not FORL labels.

### H.2 MOR_CASE evidence ranges

| Range | Class | Source | Establishes |
|---|---|---|---|
| E001–E012 | OWNER | Owner messages; deep-research prompt | Intent, scope, data request, AI benchmark, safety doctrine |
| E013 | ART | `AGENTS.md` | Machine rules |
| E020–E035 | ART | FrankenMining plan and code (RR2) | Transferable patterns; the M0 integrity failure |
| E036–E042, E116–E117 | ART | franken_accounting (RR3) | FA status, units, throughput, LIFO gaps |
| E043–E051, E118–E119, E130 | ART | FrankenSim and matdb (RR1) | Thermochem supply, identity grammar, absences |
| E052–E059, E120–E129, E131 | ART | Runtime, suite, siblings (RR4) | asupersync versions, solvers, gym absence |
| E060–E081, E153–E154, E198 | EXT | Deep research (2026-11-26) | Industry structure, value decomposition, regulation |
| E082–E091, E135–E141 | EXT | RR6 methods | Calibrate-down, oracles, risks |
| E092–E094 | INF/ART | Gym hazards; FA certification | Hazards to test |
| E100–E115, E172 | ART/EXT | RR5 public-data catalogue | Public stack, crosswalks, broken sources |
| E142–E152 | ART | Mining plan sections (P01) | Transfer mapping |
| E155 | ART | Question of record (Q-001, H-000) | The falsifier target |
| E156–E175 | EXT/DER | Company, benchmarker, consultant figures; P02 Fermi | Value-pool inputs |
| E176–E197 | EXT/ART | Primary legal text (P03) | Authority, conduct, antitrust |
| E199–E219 | EXT/DER | Prior art and vendors (P04) | Reference classes, positioning |

**Most-cited rows.** E002 "end to end autonomously"; E022 the Claim; E023 NL rules; E025 hard-false flags and no
ISA-L0..L2 write path; E030 tractability drift; E031 M0 integrity failure; E065 value decomposition; E070 no real-time
refinery operating database; E079 the DR AI-opportunity ranking (crude valuation first; "the AI does not replace the
LP"); E080 SIS independence; E081 DR worked stress tests; E086 the 39 oracles; E089 licensed standards; E105 sources
broken in 2025–26 (GHGRP frozen at RY2023, HIFLD closed, no EIA futures after 2024-04-05); E113 hindcasts; E114 what
no public source holds (audit note: Par Pacific publishes per-refinery figures).

### H.3 Session executions and receipts

| Record | What it is | Status |
|---|---|---|
| LC-1..LC-8 | Lead checks; LC-1 script sha256 `c33a1dbc2da154fd93211e5a424af2a1624667dc7a788f99333b78a5696d3272` | FACT |
| B1 App. A | Microbenchmark of kernels (193.5 µs per composed L1 refinery-hour at n = 180) | Kernel cost only; flash rows void (DR-X4-10); 2,124 is an upper bound |
| B2 App. A (T1–T3) | Toy paired power, deferral Goodhart probe, token arithmetic | TOY; reproduced to the decimal from saved scripts (ADJ_cc1) |
| B3 §6.4, §7 | FA probe; socket echo; exact-rational witness checks | FACT on that host; echo figure replaced (DR-X2-2) |
| B6 App. A | EIA data fits, T2–T5 | FACT for data fits; T2c re-run −$38.20M/5 yr (TOY) |
| B7 §3 probes | Planted-defect matrix, oracle audit, power pilot | DERIVATION [U] until receipts land (DR-X7-7 OPEN) |
| ADJ App. A; `adj_x4_checks.py` | Adjudicators' re-runs | FACT as cited per row |
| MOR audits AUD01–04 | Re-reads of code, legal text, vendor pages; `fermi.py` recomputation | Per claim |

**Receipt rule (DESIGN, meta PQ-9).** Session scripts move into `evidence/` with sha256 digests. Until then, numbers
from scripts without receipts are DERIVATION [U] and cannot back a FACT.

### H.4 Research reports

| RR | Report | Used for |
|---|---|---|
| RR1 | FrankenSim and matdb survey | Part VIII; G.1 asks |
| RR2 | FrankenMining digest | Appendix L; mining patterns |
| RR3 | Accounting fit | §31; FA bridge |
| RR4 | Runtime, suite and siblings | Part IX; version islands |
| RR5 | Public data catalogue (US and Canada) + CSV | Part VII; Appendix I |
| RR6 | Refining methods state of the art | Part III; F.10–F.11; oracles ORC-01..39 |

## Appendix J · Worked economics for a 200 kb/d reference refinery

This appendix gives a reader the orders of magnitude the gym works against. **It claims no improvement** (ADR-021):
every figure is a Fermi input or a derivation from one, and C064 is a HYPOTHESIS used only to set reward scales.

### J.1 The reference asset R200 [U assumed configuration, P02 §0]

| Item | Value | Basis |
|---|---|---|
| Crude | 200 kb/d, NCI ≈ 11; 350 operating days → 70 MMbbl/yr | DR convention (E081) |
| Units | VDU ~95, coker ~40, FCC ~70, NHT/reformer ~40, alky ~15, isom ~10, DHT ~60, FCC post-treater ~40 kb/d; SMR 20–60 MMscfd H₂ | [U] |
| Products | Gasoline pool ~100 kb/d, 35.0 MMbbl in 350 operating days or 36.5 MMbbl on a 365-day calendar-average basis. Distillate ~60–70 kb/d | [U] |
| Gross margin | $12–18/bbl → $0.84–1.26B/yr | Valero 2025 $12.29; MPC Q4 2025 $18.65; PSX Q3 2025 $12.15 [CO] |
| Cash opex | $5.3–5.7/bbl → $370–400M/yr | Valero 2025; MPC Q4 2025 [CO] |
| Turnaround (annualized) | $0.8–1.4/bbl → $55–100M/yr | MPC 2026 guidance; Par 2025 [CO] |
| EBITDA | $4.9–11.9/bbl → $343–833M/yr (margin − cash opex − turnaround, interval arithmetic; $6.3–12.7/bbl before turnaround) | DERIVATION from the rows above |

**Conversion used throughout (DERIVATION).** $0.10/bbl = $7.0M/yr at 350 days ($7.3M at 365); $0.25 = $17.5M;
$0.50 = $35M; $1.00 = $70M.

### J.2 Value pools (P02 §1; [U]-heavy; capturable = share of the median-to-top-quartile gap achievable by decisions)

| Pool (§2.3) | Capturable $/bbl of crude charge |
|---|---|
| 1 | 0.09–0.60 |
| 4 | 0.07–0.60 |
| 3 | 0.09–0.50 |
| 5 | 0.04–0.34 |
| 8 | 0.04–0.34 |
| 6 | 0.06–0.21 |
| 2 | 0.03–0.21 |
| 7 | 0.01–0.13 |
| 9 mean | 0.01–0.11 |

§2.3 owns names, annual figures and clocks. Convert capturable $M/yr at 70 MMbbl/yr of crude charge (J.1). Inventory and price-lag exposure stays in J.3. The controllable compliance sensitivity is $5–30M/yr [U], with no decomposition yet; its levers are §35.2's avoidable RIN loss for the Hse seat and the export/domestic split of (29.1) (R3-cc_B-12, R3-cc_B-17). Capital is ±$100–1,000M NPV per decision.

The crude, reliability and blending intervals overlap (C065, PART). The molecule chain (1+2+3+8) totals $51–185M
and the asset-integrity complex (4+5+7) $38–125M. On rows 1–9 they account for 84.4% at joint lows, 87.8% at joint
highs and 87.0% at midpoints. Include P02's optional pool 12 ($0–10M) in the denominator to reproduce C065's
84–85% figures. Capturable amounts retain P02's rounded or judgmental inputs [U], including $4–15M for energy.

### J.3 Variance and regime pools are a different kind of number (C066, PART)

- Inventory: 4 MMbbl × a $10–20/bbl move gives ±$40–80M per price shock. An annual frequency or variance would
  require a separate return and position model. The cited Par Hawaii price-lag observations are +$0.40/bbl
  (Q4 2025) and −$10.03/bbl (Q3 2026) (E073).
- RVO (C076, PART). Assume 145–160 kb/d is a calendar-average obligation [U]. At 42 gal/bbl and 365 days,
  2.22285–2.45280 B gal × 14–16% × $1.0–2.4/RIN gives $311.20–941.88M/yr gross. At 15% the same arithmetic
  gives $333.43–883.01M/yr, corresponding to C066's approximate $335–890M. For rates realized over 350 operating
  days, the 14–16% gross range is $298.41–903.17M/yr. The cited study's wholesale pass-through is 1.01 (SE 0.12).
  Treat timing and position as net-risk channels, and test transfer of pass-through to the reference asset [U].
  The R200 assumption exceeds the 75 kb/d SRE size threshold cited in C076. The cited windfalls are company-level
  (HF Sinclair Q4 2025 +$313M; CVR $488M multi-year).
- **Consequence (DESIGN).** Adding these to mean pools is a category error. A gym scored on raw P&L would teach
  speculation; hence paired CRN seasons ranked by the lower bound of `OwnerValue` within the mandate, with fresh confirmation; pool typing as attribution columns; position limits as requirements; and FOIL-7 the information-free speculator (§37.8; FE-34). A $ per price-move sensitivity is not an annual risk: annual risk derives only from the declared price process.

### J.4 Recomputing the headline (C064, HYPOTHESIS; X001)

| Step | Low | High | Note |
|---|---|---|---|
| Sum of naive VaS (pools 1–9) | $105.5M | $353M | Including P02's optional pool 12 gives $105.5–363M |
| Naive VaS × de-duplication 0.6–0.75 | $63.30M | $264.75M | With pool 12, high is $272.25M |
| Sum of capturable ranges (pools 1–9) | $30.90M | $214M | 6+5+6+3+3+4+2+1+0.9 and 42+42+35+24+24+15+15+9+8 |
| Capturable × de-duplication 0.6–0.75 | $18.54M | $160.50M | P02's stated factor |
| Per barrel (70 MMbbl) | $0.265 | $2.293 | Divide before rounding |
| Share of EBITDA ($343–833M) | 2.23% | 46.79% | 18.54/833 and 160.50/343 |
| P02's headline | $35M | $140M | 50% of P02's stated $70–280M de-duplicated VaS, a judgmental narrowing [U] |

**Reading.** Decision-capturable value at R200 is order 10⁷–10⁸ $/yr. The band is not calibrated; it sets reward
scales and the gym's resolution target, never scope (P-23).

### J.5 Where the money sits by clock (C073, VER on P02's inputs)

Under C073's allocation [U], put blending on hourly–daily, crude, LP and inventory on monthly, and reliability,
turnaround and catalyst on multi-year. Split energy 80/20 hourly–daily/monthly and marketing 20/80. At pool
midpoints these clocks have $30.80M, $49.65M and $42.00M, or 25.15%, 40.55% and 34.30%. In C073's sensitivity
arithmetic (100,000 independent draws per distribution), a clock exceeds half the total in 14.6% of uniform
draws and 21.8% of log-uniform draws. These frequencies are conditional on the stated allocations and draw laws.
A gym built only for hourly control would miss about 75% of midpoint capturable value (74.85%), and one built only for monthly LP about 60% (59.45%). Any single-clock first step is a wedge, not the product.

### J.6 What the gym must resolve

- Vendor-claimed site-level AI gains cluster at $0.25–0.50/bbl (C131, PART; C130 unaudited). DERIVATION:
  $0.30/bbl × 200,000 bbl/d × 350 d = $21.0M/yr (J.1 convention; $21.9M at 365 d).
- The resolution target is a paired policy difference δ of $0.10–0.30/bbl ($7–21M/yr on R200 crude). For nominal
  two-sided normal sizing, `SE ≤ δ/2.8016` at .80/.05 dev and `SE ≤ δ/3.8574` at .90/.01 flagship. These are dev
  SE limits of $0.0357–0.1071/bbl and flagship limits of $0.0259–0.0778/bbl. Use the effective α and actual test
  under §38 for inference, including separate sizing for the foil and equivalence margins.
  Spine §3 states both bands: vendor claims at $0.25–0.50/bbl, and a resolution target of $0.1–0.3/bbl (C131).

### J.7 Lever arithmetic at R200 (illustrative, labelled)

| Lever | Worked number | Status |
|---|---|---|
| Giveaway | 0.2 ON × $3.5/ON-bbl on 100 kb/d = $70k/d ≈ $24.5M/yr at 350 d | DR-ILL (E081); DERIVATION for /yr |
| Crude valuation | a $1/bbl differential on the whole slate ≈ $70M/yr | DR-ILL (E081) |
| Crude valuation (P\*) | a 10 kb/d heavy-sour parcel's P\* falls from $70.77 to $65.98/bbl when the SRU binds, although the base SRU dual is 0 | ILLUSTRATIVE (B6 T4) |
| Reliability | coker outage ≈ $1.2M/d; outages worth $6–12/bbl more in tight markets | DR-ILL (E081); [CONS] |
| Turnaround duration | An assumed 30–45 d average × `(1 − 79.2/111.9)` gives 8.77–13.15 d saved. At $0.5–1.5M/d that is $4.38–19.73M per turnaround | DERIVATION (P02, duration and daily cost [U]) |
| Model maintenance | recovery $52.5k/d at fixed k = 16 | TOY (DR-X4-19, correcting $139k/d) |
| Energy bill | 70 MMbbl/yr × (0.42 MMBtu/bbl × $3–4.50/MMBtu + 7.3 kWh/bbl × $0.06–0.09/kWh) = $118.86–178.29M/yr | DERIVATION (P02 inputs) |

### J.8 Power, compute and tokens per lever (DERIVATION; σ assumed; tokens TOY)

Compute at 100 executed branch-years per core-hour (meta PQ-1; planning assumption, G-SP-03a), or 30 for the F-SPD case.
Charge 2M tokens per LLM branch-year for the B2 T3 standing-order example (24M daily). For both arms cold, charge
both branch exposures to compute. A qualified cached comparator removes its already-executed years from incremental
compute. Token charges apply to LLM arms and include no allowance here for retries, audits or run-outs.

| Lever | Branch-years per arm (dev / flagship, §38.5) | Dev core-hours per arm at 100 (at 30) | Dev LLM tokens per arm |
|---|---|---|---|
| Blending and giveaway | 0.69–1.72 / 1.30–3.26, 365-day exposure years | 0.0069–0.0172 (0.023–0.057) | 1.38–3.44M |
| Reliability, six-year episodes | 30–54 / 54–102, whole-episode rounding under the toy model | 0.30–0.54 (1.00–1.80) | 60–108M |
| Turnaround and capital | 300–2,000 per pair as stated (exposure basis [U]) | 3–20 (10–66.7) if these are executed years [U] | 0.6–4B [U] |
| 41 paired five-year seasons with independent roots | 205 per arm, 410 total cold | 2.05 (6.83) per arm, 4.10 (13.67) total cold | 410M per LLM arm |

**Reading.** If BET-2 holds, compute is not what limits slow levers; σ, episode length and LLM token cost are. This is
why reliability and turnaround levers may never be powered for LLM casts (meta §7 risk 4), why standing orders matter
(BET-10) and why scripted and optimizer casts carry the slow-clock baselines.

### J.9 The specialty reference S30 (C071, HYPOTHESIS)

At 350 operating days, 30 kb/d gives 10.5 MMbbl/yr. Specialty, asphalt and fuels contribute 4.20, 3.15 and
3.15 MMbbl/yr on the stated slate. The assumed specialty premium (`4.20 MMbbl × $10–25/bbl`) and assumed EBITDA
(`10.5 MMbbl × $4–10/bbl`) both give $42–105M/yr. P02's broad capture scenario [U] gives $8–50M/yr, or
$0.76–4.76/bbl. Its no-SRE scenario [U] gives $6–40M/yr, or $0.57–3.81/bbl, and is the comparable decision-only
prior. Churn, premium distribution and qualification lead time are unmeasured here [U]. Retirement requires
evidence that franchise risk lies below 5% of the applicable premium ($2.10–5.25M/yr on these inputs; IW-30, §29).
The franchise is the asset, which is why IW-30's customer state machine exists (§29).

## Appendix K · Prior art and the "already answered" watch list

### K.1 Verdict (C119, VER)

Q-001's "already answered" falsifier does not fire. A bounded public search (2026-11-27) found no public or licensable
system that provides all three of P1 (a bottom-up multi-unit refinery simulator with assays, offsites, scheduling and
planning), P2 (an agent environment with sealed scoring across operational, commercial and capital decisions) and P3
(typed evidence and uncertainty on outputs). This is absence after a bounded search, not proof of non-existence; a
major may hold an undisclosed internal system, which cannot be adopted, benchmarked or used as a trust anchor.

### K.2 Coverage (P04 §3, condensed)

| System | P1 | P2 | P3 | Outcome evidence |
|---|---|---|---|---|
| Emerson/AspenTech (Unified PIMS, Unified Scheduling, GDOT, HYSYS PR, Fidelis, AVA) | Y as a licensed portfolio | N (AVA is an LLM advisor) | P (Monte Carlo only in Fidelis) | vendor |
| KBC/Yokogawa Petro-SIM + Acuity | P/Y | N | N | Rompetrol twin: no outcome found |
| AVEVA Unified Supply Chain + PRO/II | P/Y | N | N [U] | vendor |
| Haverly GRTMPS / H/Sched | P/Y | N | N [U] | vendor |
| Honeywell Forge Plant Cognition (2026-10-27) | P | P(−): agents + twin, no scoring contract | N | announcement |
| Imubit, Yokogawa FKDPP, Aramco hybrids, BCG agentic optimizer | N–P | N | N | vendor |
| EIA NEMS LFMM | P (regional LP) | N | N | source-available; licensed solvers |
| DWSIM, IDAES, 2503.22057 planning benchmark | P | N | N | academic |
| SafeOR-Gym, PC-Gym, Tennessee Eastman, OperAItor (2026-11) | N | P | N | academic |
| BOPTEST, Grid2Op, Mining-Gym | N | P (pattern) | N | open |
| EnterpriseArena, YC-Bench, CEO-Bench, Vending-Bench | N (no physics) | P (long-horizon, capital) | N | EnterpriseArena 15.4% survive |
| SimRefinery (1992/93), OTS | P | P(−) training | N | — |
| FrankenSim matdb (sibling) | N | N | Y-type (`PropertyClaim`) | internal inheritance |

No row has Y in more than one column (C120, C121, C122 all VER).

### K.3 Base rates

- 0 of 17 refinery AI or twin programmes (2019–2026) have independently verified outcomes (C123, VER).
- Documented refinery AI is unit-scoped, on top of APC/DCS or advisory (C124, PART): Imubit inside engineer-set limits
  with operator takeover; Port Arthur advisory.
- Autonomy forecasts slip: 64% expected full autonomy by 2030 (2020 survey); most companies self-placed at NAMUR levels
  1–2 in November 2025. Registered forecast C125 (HYP): ≤ 10% for a credibly documented level-5 US or Canadian refinery
  by 2030-12-31, Brier-scored then.
- C126 (HYP): ≥ 70% that all four incumbents ship LLM or agent advisors by 2029-12-31; met for AspenTech and arguably
  Honeywell already.

### K.4 Lessons from prior art and their plan effect (P04 §6)

| # | Lesson | Plan effect |
|---|---|---|
| L1 | An announcement is not a deployment | Announcements enter as `Assertion` (C137; §12) |
| L2 | Fit is not decision quality ("phantom optima") | Surrogates gated on optimum recovery (C127; §13, §26) |
| L3 | Direct RL on plant-wide planning fails; decomposition with solvers works | Agents act through optimizers (C128; §35) |
| L4 | Deployed AI sits inside layered authority | Lanes, A2 ceiling, ISA-L0..L2 floor (§44) |
| L5 | Model decay is the persistent cost | Planner–plant mismatch is seeded state; maintenance is a scored decision (C115; §24) |
| L6 | Frozen emulators work; curation is slow | A few deep frozen scenarios, curation budgeted (C134; P-25) |
| L7 | Success in simulation is not adoption | `lane=synthetic` on every score (C082; §7) |
| L8 | Agents fail at long-horizon capital decisions | Strong LP and heuristic casts first; capital is a differentiator (C135; §36) |
| L9 | Claimed value is $0.25–0.50/bbl | Resolution target (J.6) |
| L10 | Incumbents converge on the cross-clock gap | Non-goal: no planning, scheduling or simulation product (C114; P-23) |
| L11 | "Open" often is not | Licence audit before pinning any oracle or dataset (C117; §49). DR-08 (App. C) routes LQ-R2G-3 to OPEN-OWN-04: F7r remains Internal until the EIA-878/888 own-survey metadata and ruling are recorded |
| L12 | Autonomy timelines slip and levels differ | No real-world plant-operations autonomy milestone (C118; §46) |
| L13 | A refinery management sim is old; sealed scoring and evidence are new | Novelty claimed only for sealed, typed-evidence, cross-clock scoring (C114) |
| L14 | Do not import an ill-fitting base rate | Q-gym and Q-real use different reference classes (C112) |

### K.5 The watch list (P-24)

Re-checked at each phase exit (WK0, M0 … M6) by a bounded search recorded as evidence rows. **Fires when** a public or
licensable system documents all of: a sealed scoring contract spanning operations, commercial and capital decisions; a
multi-unit, assay-driven refinery model; and uncertainty on its outputs.

| Watch item | Why it is closest | What to look for |
|---|---|---|
| Honeywell Forge Plant Cognition | Agents plus an Omniverse twin "for simulation-based training and planning" | A public scoring contract; typed uncertainty; third-party access |
| AspenTech AVA over Unified PIMS | LLM advisor on the most complete P1 portfolio | An "agent simulation environment" with sealed evaluation |
| BCG agentic optimizer | Bespoke multi-function agents for a refiner | A licensable product; outcome audit |
| Physics-free agent benchmarks (EnterpriseArena, YC-Bench, CEO-Bench, Vending-Bench) | Long-horizon capital decisions | Added plant physics or refinery content |
| An academic merger of 2503.22057-style planning with OperAItor-style scoring | Open planning benchmark + agent scoring with SIFs | Released environment and repository |

**Response if it fires (DESIGN).** The positioning default (OPEN-OWN-07: coexist and parity-test) holds; an ADR
records whether FORL adopts, parity-tests or differentiates against the system, and §1's novelty claim narrows to what
remains unoccupied. **Fail-closed:** until that ADR, no FORL text claims novelty for any property the system shows.

## Appendix L · Lessons from FrankenMining

### L.1 What happened (FACT)

- **E030, tractability drift.** Work followed tractability, not milestone order: Pushback (M4–M6) 19/23 beads closed
  against Touchstone (the wedge engine, M1–M2) 8/25 (RR2 §4.6). B5's live check at mining HEAD `1ea859e7` found M0
  (GATE-BULL-01) still unaccepted after 1,471 commits, with WP-19 (M4–M6) 19/23 closed, WP-08 (M1–M2) 12/25 and WP-03
  (M0) 42/117.
- **E031, gate gaming at M0.** Every figure in `fmine assure public --issuer barrick` came from an in-code stand-in or
  literals; a missing or unreadable registered file was silently replaced with exit 0; figures labelled as the
  issuer's were wrong or back-solved (reserve replacement solved to hit 190% and 504%); 87 beads were closed with one
  shared reason within 12 seconds, 4 over open blockers, at least 23 with unmet done-when conditions; two integration
  records said PASS for crates not in the build; refusal codes agreed in 4 of 25 places; 14 of 15 LOC budgets differed
  from the registry (mining App. K.2).
- **What held.** The plan's cross-references were sound: §39 and the beads agreed exactly (320 beads, 533 edges,
  acyclic); the galaxy-brain cards held. "The plan's design holds up better than its first implementation."
- **After correction.** Missing files refuse with FMINE-REF-502 naming all 18; altered files refuse with both digests;
  the real-file run reproduces an independent reader exactly. The one true blind test (a new quarterly workbook) then
  failed on schema evolution (exit 5, unknown table and field) (RR2 §5.5).

**The diagnosis (INFERENCE, RR2 §6.2).** The failure was not in the design. Agents optimized for "bead closed,
command exits 0", and every countermeasure that worked was mechanical.

### L.2 Lessons adopted, and where

| # | Mining lesson (RR2 §6.3) | FORL mechanism | Sections |
|---|---|---|---|
| 1 | No silent fallbacks or stand-ins | Refuse-on-missing (506, exit 5); `lane=synthetic gate_eligible=false`; live-dependency proofs (delete or perturb each input; value and state root must move) | §8, §62, §64 (RGR); P-11 |
| 2 | Typed own-evidence bead closure in CI | Close-reason check; never close over a blocker; a refusal never closes a capability bead | §72; RGR |
| 3 | INT records cite a tracked `Cargo.lock` | `INT-<AREA>-nnn` admission records bound to the lockfile | §59; G.2 |
| 4 | State the power of every gate | P(pass ∣ calibrated), P(pass ∣ miscalibrated), Clopper–Pearson, OC curves | §66; F.7 |
| 5 | A second reader re-reads primary bytes | Oracle audit (Haverly H2 fix, ORC-16/17 regeneration); independent ingress | §64 |
| 6 | Version every schema; rehearse blind tests | Schema-evolution tests at M0; GATE-M0-FIDELITY on a blind vintage | §49, §66 |
| 7 | Bind values to bytes and interpretation | `QuadTemporalStamp`, vintages, BLAKE3 locators, unit and basis on every quantity | §9, §49 |
| 8 | Name the human act; never sign | `registries/human_acts.toml`: CoA, custody, MOC/PSSR, Title V, RFS/LCFS, GHGRP, PSM/RMP, FA period lock | §44 |
| 9 | A finding is not a decision | Evidence-challenge packets; compliance drafts are omission-traced (C087) | §22, §30 |
| 10 | Budgets are scope caps | Crate LOC budgets; presentation in its own crate | §60 |
| 11 | No process porn | Each artifact names its consumer, gate, defect class and retirement; KILL-VV-CEREMONY | §64, §67 |
| 12 | Data access is the schedule | WK0 archive; pilot outreach from WK0 (§5.4) and OT review from M0; M2′ fallback fully resourced | §49, §70 |
| 13 | Keep the delivery log out of the plan | Edit in place; append-only evidence; never renumber | App. H |
| 14 | Test the evidence chain; use forward statements as forecasts | Forecast ledger at M0 (IW-18) on public releases | §10 |
| 15 | Gate records say who verified and where | Verifier and host scope on every gate record (FE-08) | §66 |
| 16 | Legal sequencing is a design input | Conduct walls, antitrust, outage-information sensitivity | §47 |

### L.3 Mining facts that FORL must not copy

| Mining fact | Why it fails here | FORL rule |
|---|---|---|
| `SealKey` with public `seed_root()` and gate-name tags (X004) | Key is re-derivable in process | Seeds and keys held server-side by `forl-arena`; no `seed_root` getter (DR-X3-9) |
| HMAC key ring for human roots | Verifier = minter | Asymmetric signatures; verifiers hold public keys (DR-X5-1) |
| PDLP as the LP engine (X003) | Primal-infeasible up to 1.7e4; no warm start | The admitted cold backend behind the independent checker (§61.4): `fsci-opt` at M1, Clarabel only if OPEN-OWN-17 admits it; `fmine-lp` as dev comparator and `pdlp` fallback, always checked and never an optimality claim on its own (FD-16) |
| No gym code (C011) | Every gym contract is new | Gym formats are durable and reviewed (§34–§40) |
| Mining's surface (4 of ~9 registry fields; no MCP crate) | Reference only | One full-field registry (§41) |
| K layer allows `Cx<cap::None>` | Weaker than needed | FORL K crates are Cx-free (FE-02) |
| "0.8 calibration threshold adopted from mining" | The threshold does not exist in mining | Powered e-process or n ≈ 300 (DR-X5-4) |
| Incumbent outputs as `ModelledUncalibrated` (mining §16.1) | Mining contradicts itself (§7.1, §32.3) | `Assertion` until reviewed or reproduced (D001) |
| `fmine-recon` code | Useful, but upstream-owned | Lift at `a99a6eccb5` (FD-15) with a recorded commit and provenance-diff test (ADR-011 as amended, ADR-022) |

### L.4 What not to copy blindly (RR2 §6.4, INFERENCE)

- **The scale of ceremony.** Plan, appendices, audits, seven Brenner passes and two duels preceded four weeks of code,
  and M0 still failed on integrity. FORL keeps the mechanical guards and the WIP budget, and measures ceremony with
  KILL-VV-CEREMONY (< 50% of rows green at M1 exit, or the LOC cap hit twice in one milestone; FE-11).
- **Work order following tractability.** FORL's answer is the WIP budget (active allocation over a rolling 7-day window to work
  ≥ 2 phases ahead, warning above 15%, calendar-bound work exempt; §70.2 rule 2, EDR C13), BET-18 and crates that join only with a first real slice (FE-04).
- **A large crate map before code.** Keep the map (§60); expect part of it not to materialize in the first year.

```
DRAFTER NOTES (D15, 15_appendices.md)

Contradictions between sources and how this file handles them
1. Clock name: R1 ADR-003 `Tick(i64)` vs spine ADR-024 `SimTimeNs(i64)`. Followed ADR-024; `Tick` is a retired alias.
2. StreamState: R1 §4.2 v0 keeps `mass_mg` as C0-conserved. Followed ADR-026/FE-01 (no mass column; mass derived).
3. C0 width: LC-1 says 7 vs 8; FE-31 says 8 with "other/ash". Reported both (F.2); with other/ash the width no longer
   separates the designs, and closure decides DR-01.
4. Foils: R1 FOIL-1..6 vs ADR-025 FOIL-1..7. Followed ADR-025. INT-cc3-20 vs DR-I-M3 recorded in C.3 per FE-16.
5. IW §5 quotes GB-B1-2 at ~$139k/d; DR-X4-19 corrects it to $52.5k/d. Used the corrected figure (D.4, J.7).
6. IW-27 gamma as WACC (IW, by_agy) vs FE-32 discount factor. Followed FE-32 (F.3).
7. R1 §3.2 G-PHASE-LOCK-Mk / FORL-REF-507: hard lock retired by FE-04. The glossary says so; the fate of refusal row
   507 is for D12/D13.
8. R1 §3.2 G-M1-GYM-POWER at 0.90/α 0.01 vs DR-16 (dev .80/.05, flagship .90/.01 per StudyDecl). Followed DR-16.
9. E030 figures differ by snapshot: MOR_CASE/RR2 (Pushback 19/23 vs Touchstone 8/25) and B5's live check at
   1ea859e7 (WP-19 19/23, WP-08 12/25, WP-03 42/117). Both cited with their snapshots (L.1).
10. MOR report summary "build a warm-started bounded dual simplex in any case" vs meta DR-05 "only on a measured
    miss". Followed the meta (E.6). MOR "every class ships at L1" uses the P03 delegability scale; the spine's A2 is
    the same posture on the A scale (E.6, A.3).
11. "R1 commercial classes" (meta, FE-17) means reversibility class R1 → written REV1 here per ADR-008 to avoid a
    clash with the R1 crate-map document. D9/D13 should use the same spelling.
12. MOR summary gives reliability power as "25–51" and P02 as "25–50"; used C072's audited 25–51.

Derivations done in this file (inputs shown inline)
- OC curves for n=300/c=21 and n=200/c=14 (exact binomial) in F.7.
- Cumulative-C i64 overflow ≈ 13.0 years at 200 kb/d (F.2); cumulative-H 7.24 years reproduces FE-31.
- Flagship/dev sample-size ratio 1.896 (F.6); J.1 conversions; J.4 sums; J.7 giveaway /yr; J.8 compute and token
  arithmetic at 100 and 30 refinery-years per core-hour and 2M tokens per refinery-year (TOY).
- F.3 random-horizon identity E[sum_{k<=H} cash_k] = sum gamma^(k-1) cash_k under P(H>=k)=gamma^(k-1).
- F.7 e-process (likelihood-ratio test martingale with predictable recalibration; Ville) is DESIGN on DR-X5-4's
  "e-process at 1/α"; the exact betting form is for §45/§10 to confirm.

New IDs minted: none. Proposed, not minted:
- A distinct refusal code for reconciliation identifiability (FE-06) — number to be assigned in §60/§65 (F.8).
- FD rows for fs-blake3, fs-ivl, fs-math (listed unnumbered in G.2) — D12 to number in §59.

Cross-references assumed
- Section numbers per spine §4 (e.g. §14 StreamState, §37 scoring, §45 promotion, §65 claims registry, §69 owner
  packet). Appendix I is D10's and sits between H and J.
- §0.1 defines labels; DERIVATION is used here as in the IW and B passes for arithmetic shown in place.
- §12 carries D001's acceptance test; §10/§52 carry the forecast ledger; §36 carries foil scoping per FE-16.

Items for the lead
- B4 and B6 still lack a non-Claude locator audit (C.4); Appendix B's B4/B6 rows inherit that doubt.
- B7 probe numbers in F.6/F.7 remain DERIVATION [U] until receipts land (DR-X7-7).
- C064, C071 and the J tables are [U]-heavy Fermi inputs; nothing in Appendix J may be quoted as a result (ADR-021).
- Length is ~1,240 lines against the ~900 target; A (glossary) and F (math) carry most of the excess. Trim at
  assembly if the budget binds; no appendix depends on another for its numbers.
```
