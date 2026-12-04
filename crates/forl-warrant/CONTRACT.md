# `forl-warrant` contract

Layer K (tier K1, pure kernel), codename Warrant (§44, §60.3, BD-080). Feature `invariants` (M0).

## Charter

Pure authority verification kernel enforcing human-root doctrine (§44.2):
- Canonical §44.3 authority types (`AutonomyLevel`, `Lane`, `DecisionClass`, `AgentPrincipal`, `Envelope`, `EffectIntent`, `VerifiedEffect<T: AxisInstant>`, `AuthorityProof`, `AuthorityRoot`, `HumanAuthorityToken`, `ApproverSessionCert`, `DelegationGrant`, `Ratification`, `GymApproval`, `WarrantCheckReceipt`, `WarrantRefusal`).
- Pure 16-step `check()` in §44.3 fundamental-reason order (FE-06), evaluating every step and binding all seven epochs plus cumulative revision (FE-39 / P2R R3 T7_2-PE1).
- Effect classification (`DC-WO`, `DC-DEFER`, `DC-MOC`) failing closed on unverifiable facts or misdeclared class (`302 class_misdeclared`).
- `INV-WAR-12` load validation rejecting inadmissible REV/ceiling/witness combinations (including B4 unamended `DC-SPOT`/`DC-HEDGE`/`DC-RIN-TRADE`) and non-empty `DC-SIS`/`DC-REG` prohibited verb sets as `902 registry_load_rejected`.
- `NoAuthorityFlags` (five hard-false S0 fields, zero bool constructor) carried on every receipt and refusal (`INV-WAR-1`), strict compile-time separation from `GymApproval` (`INV-WAR-3`), and verification-only surface with zero mint/sign/ratify/approve APIs (`INV-WAR-7`).

## Invariants

- `#![forbid(unsafe_code)]` (L-11).
- K1 Cx-free kernel: no clock reads (`now` passed as `UtcInstant`), no RNG, no IO, no network, no `asupersync` (INV-RT-03).
- Depends only on `forl-types` (S0), `forl-registry` (S0), and `forl-claim` (K0; declared `K1->K0` in `registries/crates.toml`).
- No OT write client at any depth (`INV-WAR-5`, `xtask check-deps`).

## Determinism

C0 pure integer and canonical BLAKE3 digest evaluation; identical inputs produce bit-for-bit identical receipts and refusals.

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "model", paths = ["src/types.rs", "src/envelope.rs", "src/invariants.rs"], forbid_imports = ["checker"] },
  { name = "checker", paths = ["src/classify.rs", "src/boundary.rs", "src/check.rs", "src/reserve.rs"] },
]
```
