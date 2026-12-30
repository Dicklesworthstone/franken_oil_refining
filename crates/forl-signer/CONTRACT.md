# `forl-signer` contract

Layer S1 (binary-only, Z-SIGNER), codename Warrant (§40.8, §44.1–§44.2, §60.3, §63.3, BD-083). Feature `custody-proof` (M0).

## Charter

Isolated human-root signing binary proving key custody by construction (`INV-WAR-7`, `INV-SEC-01`, `INV-SEC-02`):
- Binary-only crate (`[[bin]]`, no exported `[lib]`), unreachable from every agent-facing binary (`forl-cli`, `forl-fsim-worker`, and future M1/M3 agent binaries) across normal and build dependency edges.
- Mints non-durable Ed25519 development keys, dev `ApproverSessionCert`s (`<= 12h`), dev `HumanAuthorityToken`s (`<= 15m`), dev grants (`<= 90d`), and dev ratifications tagged with `forl_types::KeyClass::NonDurableDev` bound inside the signed canonical bytes.
- Every minting and signing operation requires an interactive TTY presence-ceremony challenge-response; absent TTY, piped stdin, environment-variable bypass attempts, or failed challenge refuse `303 presence_step_missing` (exit 7) and write zero files.
- Production root-key creation (`create_production_key`), production ceremony (`run_production_ceremony`), and signature-slot activation (`activate_signature_slot`) refuse `304 custody_adr_missing` (exit 7). A ruling on `OPEN-OWN-19` in `registries/owner_rulings.toml` changes the text of the refusal and nothing else: the ceremony is BD-286's.
- Wraps every operation in `forl-wire` (`WorkRequest`, `CheckedReceipt`, `ReproducibilityReceipt` `forl.receipt.v1`) with declared `JobBudgetDecl` and never logs private key material or human names.

## Who may depend on it

Nobody. `xtask check-deps` reads the manifest of every package in the closure, on each target, and reports whoever names `forl-signer` as a normal or build dependency (`INV-SEC-01/signer`): renamed, optional, behind a feature or for one platform only. All features are on for this, so it also sees a package that only a feature brings in. A dev-dependency is no finding, because it reaches no program that anybody ships.

Three things it does not see. The website's two workspaces (`web/engine`, `web/motion`) are no closures of `registries/crates.toml`. A file taken in with `#[path]` or `include!` is no dependency. And `ed25519-dalek` has an allow-list row but no sole importer, so another crate could sign with keys of its own: that makes an artifact of a stranger's key and none of the signer's.

`forl-signer custody-scan` asks `cargo tree` the same for the programs in `tests/fixtures/bd_083/agent_binaries_m0.toml`, islands included. It is a diagnostic: `cargo tree` sees one target and the default features. `forl-cli` is listed with the manifest of the workspace, so its row speaks for every package there, and `empty` means that none of them names the signer. A manifest that does not exist yet is recorded as `absent_uncreated`, and only with `--allow-uncreated-manifests`.

## How something comes to be signed

1. `SignParams::check` (`src/asked.rs`) says what may be asked for, and gives an `Asked`. Each kind has its own fields and no others:

   | Kind | Human | Class | Session certificate | Device key | Lasts at most |
   |---|---|---|---|---|---|
   | `dev_key_attestation` | | | | the key itself | no limit |
   | `session_cert` | | | | yes | 12 hours |
   | `a2_token` | yes | yes | yes | | 15 minutes |
   | `delegation_grant` | | yes | | | 90 days |
   | `ratification` | | | | | no limit |

   The human is an id and never a name (INV-STORE-03). Whoever checks the separation of duties compares it, so it is signed.
   Ids, roles, scopes and classes are 1 to 128 printable ASCII signs without outer spaces: such a text cannot paint over the screen. Times lie between 1970 and 9999.
2. Everything else that can go wrong is tried: no two flags name one file, there is a terminal, no output is there already, the key reads, the log opens and is a log.
3. The person sees all that will be signed (`Asked::shown`): kind, id, human, role, scope, class, session certificate, device key, subject, both times as dates, and the signing key with its fingerprint, its id and the role and scope it was made for. Below stands the challenge. Typing it back gives a `Confirmed`, which holds what was shown and the key that was shown. Only `src/presence.rs` can make one.
4. `sign_dev_artifact` takes a `Confirmed` and nothing else, and refuses another key than the one that was shown.
5. If a log is given, its line is on the disk before the first file is made. If a file then cannot be written, a second line says `not_written`. So the log may name an artifact that is in no file, and never the other way round. A new key is written before its attestation: it can be there without one, and an attestation is never there without its key. A file that could not be written to its end is taken away again.

A key's role and scope need not be the artifact's: a site's security lead signs the certificates of others. The program shows both and judges neither. Whether a key may sign for a role is for the verifiers to say (BD-081, BD-101).

A grant's envelope, principal, level and second signer are not fields here. They are under the signature only through the subject digest. The person sees that digest and not what is behind it, and `forl-warrant` has to work it out again from the grant's own fields before it believes any of them (BD-080, BD-081).

## What it says and writes

- **Commands.** `forl-signer --help` lists them with their flags. A flag that is not the command's own, a flag that stands twice, a positional argument or a missing flag ends with exit 2 before anybody is asked for anything. No time is assumed: the caller names `--issued` and `--expires`.
- **Files.** Nothing that is there already is written over, be it a key or anything else. The private key stands in one file that only its owner can read, from the moment it exists. A key file whose public key or fingerprint is not that of its seed does not read.
- **Artifact.** The signature covers every field and the key class. `verify-artifact` needs the public key in the file and no secret. It holds an artifact to the same check as signing does, whoever signed it, and refuses the class `Durable`, a file that says anything besides what was signed, and another digest or domain than the artifact's. It prints the fingerprint of the key.
- **Receipt.** The request's `body` is the digest of the operation and of every flag that says what is asked for; where files stand is no part of it. `inputs` names the signing key by its fingerprint. The receipt names the commit in `FORL_SOURCE_COMMIT`, without which nothing is minted.
- **Logs.** `--authority-log` and `--refusal-log` append one JSON line each (§72.3), to a new file or to a log of the same profile. A log that cannot be written is exit 5; a refusal has been printed by then. Both flags may be left out, and then no log knows of what was signed. BD-059 brings the log that cannot be left out.

## What it does not show

- The presence step is a stub. It keeps out a pipe, a file and an environment variable. A program that opens a pseudo-terminal and types the challenge back passes, and this crate's own test does just that. BD-222 replaces it.
- The digest of an artifact proves nothing about who made it: a key signs for itself, and `verified` says that this key signed this text. Which keys count is for the verifiers to say (BD-081, BD-101).
- `verify-artifact` has no clock. It prints from when until when an artifact is meant to hold, and does not say that this is over.

## Invariants

- `#![forbid(unsafe_code)]` (L-11).
- Depends only on `forl-types` (S0), `forl-wire` (S0), and the provisionally allow-listed FD-21 candidate `ed25519-dalek = "=2.2.0"` (dev keys only until `OPEN-OWN-19`).
- Never emits `KeyClass::Durable` while `OPEN-OWN-19` is unruled.
- Zero `NoAuthorityFlags` field-name literals outside the single emitter (`INV-WAR-1`).

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/main.rs"] },
  { name = "crypto", paths = ["src/keys.rs", "src/asked.rs", "src/presence.rs", "src/sign.rs"], forbid_imports = ["policy"] },
  { name = "policy", paths = ["src/custody.rs", "src/wire.rs", "src/scan.rs"] },
]
```
