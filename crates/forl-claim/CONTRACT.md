# `forl-claim` contract

Layer K (tier K0, pure kernel), codename Retain. First slice scheduled at M0 (§7–§11, §60.3; BD-046, BD-047, BD-049).

## Charter

Universal epistemic envelope (`Claim<T>`, `ClaimBody<T>`, `ClaimWire`, derived `ClaimId`), partial-order `EvidenceClass` and minimal antichain `EvidenceFloor`, distinct FE-23 enums `EvidenceLane` / `LaneSet` and `EventObservationClass`, FE-38 fields (`SubjectWorld`, `ClaimKind`, `ValidationScope`), computed `gate_eligible_for_site_claim`, `TransferValidation` pure admission (`TV-1..5`, `LN-2a`), §11.1 `ClaimState` -> §9.6 `KnowledgeState` projection, and typed NL-1..8 no-laundering checks.

## API

- `evidence`: `EvidenceClass`, `EvidenceFloor`, `EvidenceLane`, `LaneSet`, `EventObservationClass`, `SubjectWorld`, `ClaimKind`, `ClaimColor`, `ClaimOrigin`, `ClaimError`, `project_color`.
- `state`: `ClaimState<T>` (10 variants), `KnowledgeState<T>` (5 channel variants), `EpistemicTag`, `conjoin_epistemic` (NL-5).
- `transfer`: `TransferValidation`, `TransferRequest`, `TransferCitation`, `RevalidationTrigger`.
- `claim`: `ClaimId`, `ValidationScope`, `ClaimBody<T>`, `Claim<T>`, `Claim::gate_eligible_for_site_claim`, `Claim::may_decide`.
- `value`: `ClaimPayload`, `Representation<T>`, `IntervalKind`, `ExactInt` (sealed integer-only trait), `ExactValue`. A value can also be one of `forl-qty`'s: a `BasisVolumeAmount` with its stage, or a `Rational` in lowest terms.
- `wire`: `ClaimWire`.
- `filtration`: `InfoKey`, `History`, `InfoFiltrationId`, `partition`. A history's decision key at an instant covers only what was released by then. A later correction, a scenario label or a private run id cannot change it.
- `entry`: `Statement<T>`, `Vouch`, `Nobody`, `Claim::from_origin`, `Claim::to_wire`, `Claim::from_wire`, `Claim::parent`.
- `forecast`: `Commitment<T>`, `ScoringContract`, `ForecastRegistration<T>`, `TimeReceipt`, `Decimal` (BD-049).
- `method` (BD-354; §14.10, §20.13): `TestMethodId` (a `MethodStandard` and its `EditionId`), `MethodObservableKey`, `MethodObservable`. The number of a result comes out only under its full key
  (`MethodObservable::under`), outside the method there is a reason instead of one, and `ClaimPayload::fits` keeps an estimate out of an observation and a measurement out of a forecast (208), when a claim is
  made and when one is decoded. forl-lab makes these values, and forl-contract can name them without it.
- `rights`: `Viewer`, `InfoWall` (301), `Population`, `Answer`, `Counted`, `Tally`, `Parent::rights` (BD-048).
- `no_launder`: `EdgeKind` (the seven edges of §7.3), `Parent`, `FixedSlots`, `CalibrationScore` (NL-8).

## Invariants

- `#![forbid(unsafe_code)]` at crate root (L-11).
- K0 Cx-free kernel: no clock, no RNG, no IO, no `asupersync` (INV-RT-03).
- `EvidenceLane` and `EventObservationClass` are distinct enums, never merged (FE-23).
- Non-promotable lanes and world subjects always compute `gate_eligible_for_site_claim = false` unless admitted via a current, in-scope `TransferValidation` for `Forecast` or `Counterfactual` (LN-1, LN-2, LN-2a).
- Nobody mints evidence by writing it down (§7.3, PO-RET-07). A `ClaimBody` is plain data; a `Claim` is not. A measurement needs a record that the caller's `Vouch` holds. A computed claim takes floor, lanes, kind, rights and tenant from its `Parent`s, which only claims can make. `from_wire` accepts more than an unreviewed `Assertion` only for a claim that `Vouch` issued.
- A claim with a pilot has that pilot in the tenants of its rights, built here or sent (LN-5, §7.6).
- A `TransferCitation` comes only from `TransferValidation::admits` and counts for the site, unit, kind and time that it was asked about.
- A claim about an archetype or a synthetic world always carries that lane. It may train or calibrate a model of a real site and never enters the numbers of one.
- Decided here because the plan leaves it open: a computed claim has the least settled kind of its inputs, and the data of two pilots do not enter one claim.
- A claim travels as `ClaimWire` (`forl.claim_wire.v1`): the sender's id and the canonical body. Each body has one spelling, and any other bytes refuse 902 `canonical_decode_rejected`. A wrong id refuses 505 `derived_id_mismatch`, and a class, colour or score that the sender names refuses 208.
- `ExactValue::from_int` stands behind the feature `c0-exact`. `xtask lint deps` refuses the feature and the constructor to every crate but `forl-stream`, `forl-balance` and `forl-ledger`. The bytes of an exact integer give one back only inside a claim that `Vouch::issued` knows. Whoever reads such a claim can copy its value into another one.
- NL-4: no calibration passes to what is made with a calibrated claim. `may_decide` refuses a forecast without one of its own (213). A measurement needs none.
- NL-6: what is computed with a refused value is refused, with the refusal of that input. There is no switch for a fallback: a fallback is another claim with evidence of its own, and it is the input.
- NL-8: a `CalibrationScore` is computed from the outcomes of all fixed slots. A slot too few or too many refuses 208.
- `ClaimError::refusal` gives the registered refusal (202, 208, 212, 213, 505, 510, 902, or that of a refused input). No row fits a missing pilot tenant, an axis mix, a state that no channel has or a malformed value at construction. These say so instead of taking a code.
- Not done yet (BD-046): no store implements `Vouch`, so which records and issued claims exist is still the caller's word. `Representation` has no closed distribution, because no crate defines one.
- Not done here (BD-047): LN-3 is a law about answers, so `forl-public` refuses a question for unobserved operations. Nothing resolves forecasts yet, so no claim built here has a calibration.
- A forecast is a `Commitment`: question, observable, distribution, contract, baseline, cutoff. It has no field for a calibration, a lead class or the strength of its time stamps. `ForecastRegistration::admit` works the last two out from the receipts, and a receipt that did not verify, or whose verifier nobody wrote down, counts for nothing (INV-RET-06, §52.4).
- A forecast that was provably there only at the cutoff or later refuses 510 `registration`, and so does one whose cutoff is not that of the frozen question. One without a scoring contract refuses 213 `scoring_contract_missing`, one that is no distribution or does not fit its contract 213 `predictive_representation_malformed`. Shares are exact decimals, so they add up to one or they do not.
- Differs from §10.2 on purpose: the scoring rule stands in the contract alone, the segment follows from question, author and lead class, and no person is an author.
- Not done yet (BD-049): the gym's axis with its season log, ensembles and closed families, the PIT rule, and a claim made from a registration.
- A claim has the rights of all its inputs, along every edge, those of the transfer validation that it cites, and the tenant of its pilot. No function takes one
  away (INV-RET-04, INV-DATA-07; BD-048). A claim of a stranger that `from_wire` takes as an `Assertion` has the label that its sender wrote: the inputs are not there to
  be asked. Whoever lets it in has to put it behind the walls through which it came.
- `Viewer::read` gives a claim to a reader who holds every tenant and wall of its label, and refuses 301 `info_wall` to everybody else (GRD-RET-WALL). The
  refusal has one text for all. Whom it hides stands in `InfoWall::uncovered`, for the operator's log.
- `Population::ask` never looks at a claim that its reader may not see, so its answer and its work are the same whether or not others have claims (§47.2). What
  remains is one comparison for each combination of tenants and walls.
- `Population::tally` counts over everybody. The `Tally` has the rights of every claim that was asked, those that said no included, and gives its number only to a
  reader who holds them. `Population::count` makes a claim of what its reader may see. It refuses the data of two pilots, as every claim does.
  Whether a tally opens tells a reader that somebody else has claims there. So it is for an auditor's question, and `ask` is for a reader's.
- A count over nothing is no claim, because nothing would stand behind it: `count` refuses it (`parents`), to every reader in the same words, and `ask` answers 0.
- `Claim::body`, `Tally::rights` and `InfoWall::uncovered` stay open to code in the same process, and so do the claims that `tally` shows to its
  question. Nothing here enforces that. A reader gets what `Viewer::read`, `Tally::read`, `Population::ask` and `InfoWall::refusal` give, and no more.
- Not done here (BD-048): who gets which `Viewer` is the warrant's to say. Whether a fit, a pack or a publication is allowed only the catalogue knows, and
  `forl-src` is no dependency of this crate. The caller asks `RightsOps::derive` or `SourceCatalog::market_factor` with `Parent::rights`, and hands the label
  over in `Statement::rights`. Nothing in production does that yet.
- Empty `LaneSet` refuses at construction.
- `ClaimId = BLAKE3("forl.claim.v1" || canonical(ClaimBody))`; wrong asserted id refuses on wire decode.
- `ExactValue` holds only sealed integer types (`i64`, `i128`; INV-RET-14).
- FORL dependencies: `forl-types`, `forl-qty` (§60.3). Features, both off by default: `c0-exact` (M0) and `data-fitness` (M2).

## Determinism

C0/C1 pure deterministic functions over canonical bytes and sorted sets (`BTreeSet`).

## Budget

10–16 kLOC M6 target (§60.3).

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "claim_core", paths = ["src/claim.rs", "src/entry.rs", "src/evidence.rs", "src/state.rs", "src/value.rs", "src/wire.rs"] },
  { name = "guards", paths = ["src/no_launder.rs", "src/rights.rs", "src/transfer.rs"] },
  { name = "forecast", paths = ["src/forecast.rs"] },
  { name = "methods", paths = ["src/method.rs"], forbid_imports = ["guards", "forecast", "information"] },
  { name = "information", paths = ["src/filtration.rs"], forbid_imports = ["claim_core", "guards"] },
]
```
