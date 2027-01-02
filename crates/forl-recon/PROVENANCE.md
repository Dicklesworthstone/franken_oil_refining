# Where `forl-recon` comes from

Most of this crate is the reconciliation engine of `franken_mining`, a sister project that plans and audits mines. It was lifted once, at one revision, and does not follow that project by
itself (ADR-022).

| | |
|---|---|
| Repository | `franken_mining` |
| Revision | `a99a6eccb5`, the one that the lead ruled for BD-176.1 |
| Licence | MIT with the OpenAI/Anthropic rider, the same as FORL's `LICENSE` |
| Lifted on | 2 January 2027 |
| Crates | `fmine-recon` whole; of `fmine-numerics` the reconciliation; of `fmine-flow` the graph; of `fmine-core` what those need; of `fmine-claim` one name |

## Files

`registries/lifts.toml` has a row for each of them: where the file stood, the BLAKE3 digest of the original, and every change word for word. The test `upstream_diff` takes the changes back
and compares the digest, so a file that drifts is noticed. Five files took only a part of another and say so in their heads.

| Here | There | Changed |
|---|---|---|
| `src/linear.rs` | `crates/fmine-recon/src/linear.rs` | the paths of crates; a request carries a declared budget of work, and the result says what it came to |
| `src/gross_error.rs` | `crates/fmine-recon/src/gross_error.rs` | the paths of crates |
| `src/bilinear.rs` | `crates/fmine-recon/src/bilinear.rs` | the paths of crates; a request carries a declared budget of work, and the result says what it came to |
| `src/stats.rs` | `crates/fmine-recon/src/stats.rs` | the paths of crates |
| `src/error.rs` | `crates/fmine-recon/src/error.rs` | the paths of crates; `codes.rs` holds the codes behind the names |
| `src/bias.rs` | `crates/fmine-recon/src/bias.rs` | the paths of crates |
| `src/identifiability.rs` | `crates/fmine-recon/src/identifiability.rs` | the paths of crates |
| `src/certificate.rs` | `crates/fmine-recon/src/certificate.rs` | the paths of crates; no envelope of mining's offline verifier; two messages without a needless `to_string`; FORL's flags that deny authority in place of mining's four |
| `src/reconciliation.rs` | `crates/fmine-numerics/src/reconciliation.rs` | the paths of crates; its own factorization; a declared budget of work in place of the 128 observations and 64 constraints |
| `src/reconciliation/partial.rs` | `crates/fmine-numerics/src/reconciliation/partial.rs` | the paths of crates; a declared budget of work in place of the 128 observations and 64 constraints |
| `src/reconciliation/nonlinear.rs` | `crates/fmine-numerics/src/reconciliation/nonlinear.rs` | the paths of crates; a declared budget of work in place of the 128 observations and 64 constraints; its tests stand apart |
| `src/graph.rs` | `crates/fmine-flow/src/graph.rs` | the paths of crates; its tests stand apart |
| `src/base/codec.rs` | `crates/fmine-core/src/codec.rs` | its tests stand apart |
| `src/base/rand.rs` | `crates/fmine-core/src/rand.rs` | the paths of crates; its tests stand apart |
| `src/base/anchor.rs` | `crates/fmine-core/src/anchor.rs` | the paths of crates; its tests stand apart; no identifier of mining's own kind |
| `tests/unit/reconciliation.rs` | `crates/fmine-numerics/src/reconciliation/tests.rs` | nothing asks for the 128 observations any more |
| `tests/unit/partial.rs` | `crates/fmine-numerics/src/reconciliation/partial/tests.rs` | FORL's codes |
| `tests/bd_176_1_upstream.rs` | `crates/fmine-recon/tests/recon_known_answers.rs` | the paths of crates; each request declares a budget; no envelope of mining's offline verifier; FORL's flags that deny authority in place of mining's four |
| `src/flow_error.rs` | `crates/fmine-flow/src/lib.rs` | only the four errors that a graph can make |
| `src/base/det.rs` | `crates/fmine-core/src/det.rs` | only the normal law and its inverse |
| `src/base/hash.rs` | `crates/fmine-core/src/hash.rs` | only the digest type and SHA-256 |
| `src/base/cert.rs` | `crates/fmine-core/src/cert.rs` | only the class of determinism and the digest of an input |
| `src/base/refclass.rs` | `crates/fmine-claim/src/refclass.rs` | only the name of a reference class |

## What was changed, and why

- **No fixed size.** Mining stops at 128 observations and 64 balances. A refinery has more, so a request carries a budget of multiplications. Too small a budget is refused with 903, and none
  with 919.
- **Another factorization.** Mining's `fmine-numerics` is not among FORL's crates (§27.9). `src/ldlt.rs` is FORL's own: an LDLᵀ that refuses a matrix when a pivot is not clearly positive.
- **FrankenSim's elementary functions** instead of mining's, because FORL has one set of them (`forl-qty`), and the workspace's BLAKE3.
- **FORL's codes.** `src/codes.rs` has the table of §27.9.
- **FORL's flags.** Mining's certificate denies four kinds of authority by name. Here it returns `NoAuthorityFlags`, because nothing else in FORL may name such a flag (INV-WAR-1).
- **Left behind:** the sealed envelope around certificates, which belongs to mining's offline verifier, and the register of reference classes with its limits.

## Mining's own numbers

`tests/bd_176_1_upstream.rs` is mining's test file with its 12 tests, and what they expect stands as mining wrote it. `tests/bd_176_1.rs` holds FORL's own: the two golden vectors as the plan
prints them, the codes, and 150 meters in a row, whose answer is a weighted mean that can be worked out by hand.
