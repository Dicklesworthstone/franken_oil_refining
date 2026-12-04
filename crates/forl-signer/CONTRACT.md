# `forl-signer` contract

Layer S1 (binary-only, Z-SIGNER), codename Warrant (§40.8, §44.1–§44.2, §60.3, §63.3, BD-083). Feature `custody-proof` (M0).

## Charter

Isolated human-root signing binary proving key custody by construction (`INV-WAR-7`, `INV-SEC-01`, `INV-SEC-02`):
- Binary-only crate (`[[bin]]`, no exported `[lib]`), unreachable from every agent-facing binary (`forl-cli`, `forl-fsim-worker`, and future M1/M3 agent binaries) across normal and build dependency edges.
- Mints non-durable Ed25519 development keys, dev `ApproverSessionCert`s (`<= 12h`), dev `HumanAuthorityToken`s (`<= 15m`), dev grants, and dev ratifications tagged with `forl_types::KeyClass::NonDurableDev` bound inside the signed canonical bytes.
- Every minting and signing operation requires an interactive TTY presence-ceremony challenge-response; absent TTY, piped stdin, environment-variable bypass attempts, or failed challenge refuse `303 presence_step_missing` (exit 7) and write zero files.
- Production root-key creation (`create_production_key`), production ceremony (`run_production_ceremony`), and signature-slot activation (`activate_signature_slot`) refuse `304 custody_adr_missing` (exit 7) while `OPEN-OWN-19` remains unruled in `registries/owner_rulings.toml`.
- Wraps every operation in `forl-wire` (`WorkRequest`, `CheckedReceipt`, `ReproducibilityReceipt` `forl.receipt.v1`) with declared `JobBudgetDecl` and never logs private key material or human names.

## Invariants

- `#![forbid(unsafe_code)]` (L-11).
- Depends only on `forl-types` (S0), `forl-wire` (S0), and the provisionally allow-listed FD-21 candidate `ed25519-dalek = "=2.2.0"` (dev keys only until `OPEN-OWN-19`).
- Never emits `KeyClass::Durable` while `OPEN-OWN-19` is unruled.
- Zero `NoAuthorityFlags` field-name literals outside the single emitter (`INV-WAR-1`).

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/main.rs"] },
  { name = "crypto", paths = ["src/keys.rs", "src/sign.rs"], forbid_imports = ["policy"] },
  { name = "policy", paths = ["src/presence.rs", "src/custody.rs", "src/wire.rs", "src/scan.rs"] },
]
```
