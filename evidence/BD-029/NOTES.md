# BD-029: `forl-types` identities, canonical codec and `Digest32`

Bead `forl-types-id-g8v`. The crate was written by the parallel implementation stream (`fceb349..a9e9bd5`), outside
the tracker. This bead's acceptance was checked twice by an independent verifier, which did not write the crate:

- **At `1465499`: NOT CLOSABLE.** Every `bd_029*` test passed on aarch64, but seven gaps remained:
  - no golden codec table;
  - no decoder fuzz;
  - no typed `GradeTokenError`;
  - a foreign crate could assemble an `IdError` with code 511 by struct literal, unseen by the refusal lint;
  - no committed foreign-raise plant;
  - `forl-wire` defined its own `HostScope`;
  - no closing evidence, and no x86-64 run.
- **Fixes.**
  - `904aa20` closed the code gaps: `GradeTokenError`, `#[non_exhaustive] IdError`, `tests/bd_029_golden.rs` (93
    pinned rows plus mutation fuzz), and BD-031's planted foreign 511/902/505.
  - The parallel session's `51e0b43` made `forl-wire` re-export `forl-types`' `HostScope`.
  - `d230ec4` adds `scripts/e2e/bd_029_types_id.sh`, the bead's seven-step end-to-end script.
- **At `904aa20`: every criterion but the closing evidence is met, on both ISAs.**
  - Its records are under `verify-904aa20/<triple>/`. They are redacted copies: absolute paths are written `$BUILD_SSD`
    and `$RCH_WORKER_CHECKOUT`, and each header gives the raw file's BLAKE3.
  - It proved the fuzz with three planted decoder defects. Each was caught: a missing `finish()`, a panicking text
    read, and a lenient bool.

## Evidence

| Path | What |
|---|---|
| `verify-904aa20/aarch64-apple-darwin/` | the verifier's six `bd_029*` targets and doc tests on `mmax`, from a clean clone at `904aa20` |
| `verify-904aa20/x86_64-unknown-linux-gnu/` | the same on rch `vmi1264463`, from a `git archive` of `904aa20` |
| `aarch64-apple-darwin/` | `scripts/e2e/bd_029_types_id.sh` on `mmax`, from a clean clone at `d230ec4`: all seven steps pass; the run without a budget exits 2 |
| `x86_64-unknown-linux-gnu/` | the same script on rch `vmi1264463` at `d230ec4`. Its step 3 compared the golden digest with the aarch64 file: identical |

The golden codec table digest is `f1803d3134d3340b072bc874187941d0af796aec009483a7deb1a96eed019faa` over 93 rows. It
is the same on both ISAs, in both the verifier's runs and the e2e runs, and was computed independently (Python,
LEB128 framing, `b3sum`) when the table was pinned.

BD-028's `core_hash_leaf` arm passes for the pinned FrankenSim revision C (`evidence/BD-028/closure-C-3a08c11013/`).

## Caveats

- The x86-64 e2e ran in the canonical checkout. It held the parallel session's uncommitted edits to crate
  `CONTRACT.md` files, `forl-registry` and `registries/loc_budget.toml`, its BD-027 work in progress. `forl-types`'
  sources were exactly `d230ec4`; those edits reach only xtask's build in step 6. The verifier's x86-64 run used a
  clean `git archive`.
- Not blocking, left open by the verifier:
  - `C1Float::decode` is not in the fuzz table;
  - `ReplayInputScope` with no regeneration scope has no golden row;
  - the test plan's source-scan test for duplicate §61.5 types does not exist (a grep found none);
  - `DecodeError` and `DigestMismatch` can still be built by struct literal outside the crate. Relaying the codec's
    902 is sanctioned.
- No current qualification is asserted.
