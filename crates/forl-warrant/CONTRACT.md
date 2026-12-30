# `forl-warrant` contract

Layer K (tier K1, pure kernel), codename Warrant (§44, §60.3, BD-080). Feature `invariants` (M0).

## Charter

Pure authority verification kernel enforcing human-root doctrine (§44.2):
- Canonical §44.3 authority types (`AutonomyLevel`, `Lane`, `DecisionClass`, `AgentPrincipal`, `Envelope`, `EffectIntent`, `VerifiedEffect<T: AxisInstant>`, `AuthorityProof`, `AuthorityRoot`, `HumanAuthorityToken`, `ApproverSessionCert`, `DelegationGrant`, `Ratification`, `GymApproval`, `WarrantCheckReceipt`, `WarrantRefusal`).
- Pure 16-step `check()` in §44.3 fundamental-reason order (FE-06), evaluating every step and binding all seven epochs plus cumulative revision (FE-39 / P2R R3 T7_2-PE1).
- Severity of a grant (§44.5): `Envelope::severity` sizes the money that the grant admits until an error is noticed, and `DecisionClass::ceiling_at` gives the class's ceiling for that severity (`DC-SCHED`: A3 for SEV1, A2 for SEV2). Step 8 refuses 312 above it, and the receipt names the severity, the amount and the detection time. A grant without a detection time or with an amount below zero counts as SEV3, and so does every effect on safety equipment.
- A3 needs a veto window. A grant holds for the one scope that it names and for at most 90 days from its issue; its times are whole seconds, and it has a nonce (step 9, 304).
- `DelegationGrant::subject` is the digest that a grant's signature covers beside the fields that the signer's message names itself. `bd_080` holds it to a value that was calculated without this crate.
- Severity, reversibility and ceilings come only from `registries/decision_classes.toml`. The verbs of a class for which the registry names none are still a table in `invariants.rs`.
- An instance worse than its class declares stays at A2. For SEV3 the plan says so; for a SEV2 instance of a SEV1 class it is the strict reading, which the owner has not confirmed.
- `DC-DQ`'s requests to the maintenance system (BET-14b, option (c)) have no kind of effect yet and are refused 302.
- Signatures: `check()` takes a `PublicKeyVerifier` and refuses a token (303) or a grant (304) that it does not confirm. What each of its methods has to answer for stands at the trait; a grant also needs a key that belongs to its signer. This crate holds no keys and no cipher, and no verifier with real Ed25519 signatures exists yet. Nothing here checks the signature of a `Ratification`.
- Only `check()` can make a `WarrantCheckReceipt`; its fields are private, and one that was stored or sent releases nothing. Check and reservation therefore run in one process, and whoever picks the verifier, the registry, the clock and the ledger there is trusted.
- A reservation (§44.11) spends what its receipt names: the token once and before it ends, or the grant within its own cumulative limit and only if it outlives its veto window. The loss that `check()` was given counts against every limit that the request names, or against none. A draft reserves nothing.
- The same card with the same payload is reserved once. Only a definite no from the other side allows it again; after a kill, a veto or a reconciliation the next try needs a new card. That is a reading: §44.11 speaks only of the money. `OutboxPlan::not_before` is the end of the veto window, and the dispatcher, which does not exist yet, has to wait for it.
- A person's token releases one intent and nothing else (INV-WAR-14): `EffectIntent::digest` covers every field of the intent, among them card, verb, target, level and payload, and the loss that it was shown with. `bd_081` holds it to a value that was calculated without this crate. The other facts of a `VerifiedEffect` are not in it.
- Not checked yet: which limits an effect counts against (the caller names them), whether an effect has a regulatory consequence (§44.5 makes it SEV3; `VerifiedEffect` has no such fact), the grant's worst case against its signer's own limit (there is no table of those limits), whether the stated detection time is true, and OPEN-WAR-05's default, under which A3 stays off until the owner rules on the veto window. The registry names no consequence horizon for `DC-NOM`, `DC-HEDGE` and `DC-RIN-TRADE`, which they need before they can go above A2.
- Effect classification (`DC-WO`, `DC-DEFER` and `DC-MOC` from register facts, the other classes from the kind of effect) failing closed on unverifiable facts or misdeclared class (`302 class_misdeclared`).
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
