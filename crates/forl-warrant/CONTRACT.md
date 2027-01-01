# `forl-warrant` contract

Layer K (tier K1, pure kernel), codename Warrant (§44, §60.3, BD-080). Feature `invariants` (M0).

## Charter

Pure authority verification kernel enforcing human-root doctrine (§44.2):
- Canonical §44.3 authority types (`AutonomyLevel`, `Lane`, `DecisionClass`, `AgentPrincipal`, `Envelope`, `EffectIntent`, `VerifiedEffect<T: AxisInstant>`, `AuthorityProof`, `AuthorityRoot`, `HumanAuthorityToken`, `ApproverSessionCert`, `DelegationGrant`, `Ratification`, `GymApproval`, `WarrantCheckReceipt`, `WarrantRefusal`).
- Pure 16-step `check()` in §44.3 fundamental-reason order (FE-06), evaluating every step and binding all seven epochs plus cumulative revision (FE-39 / P2R R3 T7_2-PE1).
- Severity of a grant (§44.5): `Envelope::severity` sizes the money that the grant admits until an error is noticed, and `DecisionClass::ceiling_at` gives the class's ceiling for that severity (`DC-SCHED`: A3 for SEV1, A2 for SEV2). Step 8 refuses 312 above it, and the receipt names the severity, the amount and the detection time. A grant without a detection time or with an amount below zero counts as SEV3, and so does every effect on safety equipment.
- A3 needs a veto window. A grant holds for the one scope that it names and for at most 90 days from its issue; its times are whole seconds, and it has a nonce (step 9, 304).
- A receipt names all 16 checks in the order of §44.3 and what each one read; its digest covers that, the time of the check and the epochs. Information walls it counts and does not name.
- An effect takes place where `VerifiedEffect` says, not where the intent says. Step 7 refuses an intent for another scope or under another law (302). The plan gives a seat for the whole company the allocation across its sites (§33.3) and does not say whether it may act at a single one; here it may not. Whoever fills in `VerifiedEffect` from the registers is trusted, and nothing does it yet. It holds one jurisdiction, so for an effect of a company with sites under several laws that has to be the strictest one.
- A stop-work (step 3, 411) is held against `VerifiedEffect::reaches`: each thing whose state the effect changes, with the area and the site that it belongs to. An effect for which that is empty is stopped by every entry, which today means every effect, because nothing fills it in. An entry that nothing could match, such as one with a blank, a comma or a long dash, stops everything. An entry with a typing error names another thing, so entries have to come from the registers too.
- The target is the agent's word. It can add a reason to stop and never take one away: a target that names the halted thing, a part of it or a whole that it belongs to is stopped whatever the registers say. That a halted part stops the whole is our reading. A target with a blank, a control character or a letter outside ASCII is unresolvable (401).
- `DelegationGrant::subject` is the digest that a grant's signature covers beside the fields that the signer's message names itself. `bd_080` holds it to a value that was calculated without this crate.
- Severity, reversibility and ceilings come only from `registries/decision_classes.toml`. The verbs of a class for which the registry names none are still a table in `invariants.rs`.
- An instance worse than its class declares stays at A2. For SEV3 the plan says so; for a SEV2 instance of a SEV1 class it is the strict reading, which the owner has not confirmed.
- `DC-DQ`'s requests to the maintenance system (BET-14b, option (c)) have no kind of effect yet and are refused 302.
- Signatures: `check()` takes a `PublicKeyVerifier` and refuses a token (303) or a grant (304) that it does not confirm. What each of its methods has to answer for stands at the trait; a grant also needs a key that belongs to its signer. This crate holds no keys and no cipher, and no verifier with real Ed25519 signatures exists yet. Nothing here checks the signature of a `Ratification`.
- Only `check()` can make a `WarrantCheckReceipt`; its fields are private, and one that was stored or sent releases nothing. Check and reservation therefore run in one process, and whoever picks the verifier, the registry, the clock and the ledger there is trusted.
- A reservation (§44.11) spends what its receipt names: the token once and before it ends, or the grant within its own cumulative limit and only if it outlives its veto window. The loss that `check()` was given counts against every limit that the request names, or against none. Against the grant's own limit money counts as long as it is on its way, and after the other side has confirmed the effect for a whole window more. A draft reserves nothing. Reservation and outbox record carry the digest of the intent.
- The same card with the same payload is reserved once. Only a definite no from the other side allows it again; after a kill, a veto or a reconciliation the next try needs a new card. That is a reading: §44.11 speaks only of the money. `OutboxPlan::not_before` is the end of the veto window, and the dispatcher, which does not exist yet, has to wait for it.
- A person's token releases one intent and nothing else (INV-WAR-14): `EffectIntent::digest` covers every field of the intent, among them card, verb, target, level and payload, and the loss that it was shown with. `bd_081` holds it to a value that was calculated without this crate. The other facts of a `VerifiedEffect` are not in it. So an information wall that changes after the approval, or a loss that is calculated again and comes out a cent different, needs a new token; and a grant for the whole company releases nothing that was prepared for a single site. All three are strict readings.
- Before a verifier with real signatures can pass a token, the types here and `forl-signer`'s message have to meet: the message signs a nonce of the session certificate and the id of the signing key, and neither has a field here. Until both have one, a verifier has to refuse every token.
- Commands in the refusals are the plan's. Two of its remedies do not help as they stand: before M1 `state_query` shows only the atlas, so the loser of a reservation cannot look at the winner's yet, and whoever asks for the same reservation twice is told to ask for less (`NarrowDomain`, the registry's remedy of 306), although only the other side's answer helps.
- Not checked yet: whether the payload does what the target and the card say (both are the agent's words), whether the adapters other than `null` are allowed under the deployment option (every outbox record names `null` today), which limits an effect counts against (the caller names them), whether an effect has a regulatory consequence (§44.5 makes it SEV3; `VerifiedEffect` has no such fact), the grant's worst case against its signer's own limit (there is no table of those limits), whether the stated detection time is true, and OPEN-WAR-05's default, under which A3 stays off until the owner rules on the veto window. The registry names no consequence horizon for `DC-NOM`, `DC-HEDGE` and `DC-RIN-TRADE`, which they need before they can go above A2.
- The claims that decide an effect speak for themselves (step 13, §8.3). `DecisiveClaim::of` takes a `Claim`, which only its origin or a store that issued it can make, and nothing else makes a deciding claim. One that rests on an unreviewed statement is refused at every level (313; the plan asks for it from A3 on), and so is one whose value was refused. From A3 on a claim also has to count for the real site, and a forecast needs a calibration of its own; the refusal and its code are then the claim's (202, 212, 213, or that of a refused value). At A2 a person sees what the claim is worth and decides. The information walls of a deciding claim count as touched (step 12). That no deciding claim was left out is still the word of whoever fills in `VerifiedEffect`.
- The register says which changes need a management of change (step 14, 402). `MocScreen::of` holds what the effect leaves behind (a record's content, a variable's value, a class's level) against a `SiteRegister`, and `check()` takes no other answer. What the register does not know counts as a covered change. Whoever reads the changes out of the payload is trusted, and nothing loads a real register yet (BD-204.2, M1).
- Effect classification (`DC-WO`, `DC-DEFER` and `DC-MOC` from register facts, the other classes from the kind of effect) failing closed on unverifiable facts or misdeclared class (`302 class_misdeclared`).
- `INV-WAR-12` is `forl-registry`'s rule and is asked at every load here (`forl_registry::schemas::check_ceilings`): its 902 `registry_load_rejected` comes back unchanged. This crate has no rule of its own for it.
- `NoAuthorityFlags` (five hard-false S0 fields, zero bool constructor) carried on every receipt and refusal (`INV-WAR-1`; `xtask/tests/bd_080_flags.rs` finds each flag that anything but the definition and the envelope names), strict compile-time separation from `GymApproval` (`INV-WAR-3`), and verification-only surface with zero mint/sign/ratify/approve APIs (`INV-WAR-7`).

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
