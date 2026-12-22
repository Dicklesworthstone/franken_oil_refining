# `forl-claim` contract

Layer K (tier K0, pure kernel), codename Retain. First slice scheduled at M0 (§7–§11, §60.3; BD-046, BD-047).

## Charter

Universal epistemic envelope (`Claim<T>`, `ClaimBody<T>`, `ClaimWire<T>`, derived `ClaimId`), partial-order `EvidenceClass` and minimal antichain `EvidenceFloor`, distinct FE-23 enums `EvidenceLane` / `LaneSet` and `EventObservationClass`, FE-38 fields (`SubjectWorld`, `ClaimKind`, `ValidationScope`), computed `gate_eligible_for_site_claim`, `TransferValidation` pure admission (`TV-1..5`, `LN-2a`), §11.1 `ClaimState` -> §9.6 `KnowledgeState` projection, and typed NL-1..8 no-laundering checks.

## API

- `evidence`: `EvidenceClass`, `EvidenceFloor`, `EvidenceLane`, `LaneSet`, `EventObservationClass`, `SubjectWorld`, `ClaimKind`, `ClaimColor`, `ClaimOrigin`, `ClaimError`, `compose_color`, `project_color`.
- `state`: `ClaimState<T>` (10 variants), `KnowledgeState<T>` (5 channel variants), `conjoin_states` (NL-5).
- `transfer`: `TransferValidation`, `TransferRequest`, `TransferCitation`, `RevalidationTrigger`.
- `claim`: `ClaimId`, `ValidationScope`, `ClaimBody<T>`, `Claim<T>`, `ClaimWire<T>`, `ExactInt` (sealed integer-only trait), `ExactValue<I>`.
- `filtration`: `InfoKey`, `History`, `InfoFiltrationId`, `partition`. A history's decision key at an instant covers only what was released by then. A later correction, a scenario label or a private run id cannot change it.
- `no_launder`: `EdgeKind`, `DerivedInput`, `derive_epistemic`, `compute_calibration_score` (NL-8).

## Invariants

- `#![forbid(unsafe_code)]` at crate root (L-11).
- K0 Cx-free kernel: no clock, no RNG, no IO, no `asupersync` (INV-RT-03).
- `EvidenceLane` and `EventObservationClass` are distinct enums, never merged (FE-23).
- Non-promotable lanes and world subjects always compute `gate_eligible_for_site_claim = false` unless admitted via a current, in-scope `TransferValidation` for `Forecast` or `Counterfactual` (LN-1, LN-2, LN-2a).
- Empty `LaneSet` refuses at construction.
- `ClaimId = BLAKE3("forl.claim.v1" || canonical(ClaimBody))`; wrong asserted id refuses on wire decode.
- `ExactValue` holds only sealed integer types (`i64`, `i128`; INV-RET-14).
- FORL dependencies: `forl-types`, `forl-qty` (§60.3). Features: `data-fitness` (M2, off by default).

## Determinism

C0/C1 pure deterministic functions over canonical bytes and sorted sets (`BTreeSet`).

## Budget

10–16 kLOC M6 target (§60.3).

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "claim_core", paths = ["src/claim.rs", "src/evidence.rs", "src/state.rs"] },
  { name = "guards", paths = ["src/no_launder.rs", "src/transfer.rs"] },
  { name = "information", paths = ["src/filtration.rs"], forbid_imports = ["claim_core", "guards"] },
]
```
