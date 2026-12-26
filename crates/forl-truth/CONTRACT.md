# What a simulated world is really like

`forl-truth` holds the hidden part of a world, sealed from whoever plays in it. This is the first slice of BD-142 (plan section 24.2): the seal, the
credential that opens it, and the names of hidden numbers. Its first user is the refinery's month with a sealed catalyst
(`forl-world`, `examples/refinery_month/truth.rs`, RC-37). Damage, instruments, model forms, crude lots and draws from the seed tree come later.

## The seal

- `SealedTruth<T>` keeps its payload private. It has no getter, no `Debug` and no serialization, and the crate's own documentation holds a program for
  each of these that must not compile.
- `with_payload` lets the holder of a `TruthReadCap` look, if the credential is for the same world and its reader was admitted when the truth was
  sealed. Every other read is refused with 314 `sealed_truth_access`, before anything of the payload is touched. The refusal does not say what was wrong
  with the credential.
- Only a crate that switches on `trusted-reader` can issue a credential. `registries/crates.toml` lets forl-observe, forl-world, forl-arena and the test
  crates depend on this one, and `xtask lint deps` refuses all others. No lint looks at who switches the feature on, and Cargo unites features: in a
  build that has forl-world in it, each of those crates could issue one.
- A credential can be neither copied nor printed.

## What the seal does not do

It is a matter of types, not a sandbox. Code in the same process that holds the runner holds its credential. On the public lane the seed is known, and
anybody can draw the same truth from it. A player that must not know runs in another process and is not told the seed. Time is not sealed either: a
world whose truth takes longer to work out can give itself away by a pause, and its runner has to see to that.

## The commitment

`SealedTruth::commitment` is a digest of the world, the schema and the payload. Told before a season, it shows afterwards that nobody changed the truth.
A truth with few possible values can be guessed from it by trying them all, unless the world's own digest holds something that the player does not know.

## Tests

`cargo test -p forl-truth` runs all of them without any feature: `tests/bd_142.rs` for the refusal, the bytes and the commitment, one unit
test for the credential, and the documentation for what must not compile. There a crate without `trusted-reader` tries to issue a credential, too.

```charter
families = [
  { name = "seal", paths = ["src/lib.rs"] },
  { name = "theta", paths = ["src/theta.rs"] },
]
```
