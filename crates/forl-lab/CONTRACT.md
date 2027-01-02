# forl-lab

What a named test method would report for a sample (plan §20.13, §14.10, §60.3; ADR-029; BD-354, BD-360). Layer K, tier K2, codename Gantry.

A specification is written against a test method. The vapour pressure that D5191 reports is not the equilibrium one, and the index of D4737 is no
cetane number from the engine. A plan that mixes them up meets its specification on paper and misses it in the test.

## What it does

- **Methods.** `Methods::read` turns the rows of `registries/test_methods.toml` into `Method`s. Whoever puts the program together reads the file and
  hands the rows over, because this crate reads no registry and no file. A row names a standard, its edition and what it reports, for which samples
  it is, and from where to where something may lie.
- **A laboratory.** `Laboratory` takes one `ProtocolModel` for each method. `VirtualLab::predict` gives a `Claim<MethodObservable>`, always a forecast
  by a model that names its card and the row that it went by.
- **What no model can forget.** The laboratory asks in this order: has the method a row, and a model here? Is it for such a sample? Does what the
  model reads lie within the method's limits, and within the card's box? Does the model say where the sample lies on every limit of the method, and
  is that within them? A model only works out the number.
- **Predictions that count.** `SealBook` seals an estimate into a `PredictionReceipt`. That can be held against a laboratory's result of the same
  sample by the same method, if this book holds it and it was sealed before that result was there. The book only grows at its end, and no seal is set
  before the last one, so an early time on a receipt helps nobody.
- **What a sample says of itself.** `Sample::known` and `Part::known` carry numbers that somebody else found out, each with the digest of where it
  stands. They go into the claim's support. A number that is missing is asked for by its name (506).

## The protocols

| Model | Reads | Rests on | Holds |
|---|---|---|---|
| `DryVapour` (D5191) | the equilibrium vapour pressure, which the caller knows, and the components | evaporation into four volumes of vapour; dissolved air, fitted on EPA's limits for four control liquids; D5191's own equation | hydrocarbons, 7 to 130 kPa |
| `VapourIndex` (D5191) | what D5191 said of the parts | the 1.25 index of §14.10; two constants for ethanol, fitted on fourteen measured blends | gasoline of 45 to 90 kPa with up to 15 % ethanol |
| `CetaneIndex` (D4737 A) | density and three D86 temperatures, measured or from cuts | the equation of ORC-09; API procedure 3A1.1 backwards | the range that ISO 4264 recommends |
| `EngineNumber` (D613, D6890) | the numbers of the parts, the density, the dose of improver | blending by volume; Thompson's equation for 2-ethylhexyl nitrate, as US 8,766,022 prints it | 0 to 0.3 % of improver |

What they do not claim:

- No model gives a band, because nobody has compared its numbers with a laboratory's results for a refinery's samples. The published measurements
  that they were fitted on or held against are in `tests/fixtures/bd_360/measured`.
- The ethanol card misses six measured blends within its range by up to 1.33 kPa. On 48 blends with light natural gasoline, which the fit had not
  seen, it was 8 kPa too low on average at 70 % of ethanol, so it says nothing of E85.
- The cetane index is no cetane number. Against an engine it was 3.9 and 5.4 too low for a straight-run diesel and a coker gas oil (NREL/TP-425-6354), and 2.8 and 2.1
  too high for the diesels of two Venezuelan crudes, whose cuts' measured numbers are averaged here by volume.
- Engine numbers do not blend exactly by volume. The card does so, and says it with its name. In the same report ten blends of very unlike oils gave 5 to 34 less than
  such a sum.
- Federal law (40 CFR 1090.1355) and California turn the same total pressure into another number than D5191. They would be methods of their own (BD-370).

`TestMethodId`, `MethodObservableKey` and `MethodObservable` are forl-claim's, so that forl-contract (K1) can name a method without this crate.

The gate of these models is G-XT-03:M1. Its test, `bd_360_gate`, is in forl-vv, because it blends its fuels with forl-tankage's ledger. This crate's tests read the same
blends as data, from `tests/fixtures/bd_360/blends`, and both share `tests/support`.

## Invariants

- A number comes out only under its full key: standard, edition and quantity (`MethodObservable::under`).
- An estimate never stands in an observation, and a measurement never in a forecast. forl-claim asks that when a claim is made and when one is
  decoded (208).
- Beyond a method there is a reason and no number. Nothing is moved inside.
- Another edition never stands in for the one that was asked for.
- Repeatability and reproducibility are empty until somebody with a licence brings ASTM's tables along (OPEN-OWN-04).

## Refusals

| Code | Subcase | When |
|---|---|---|
| 113 | `method_observable_mismatch` | a result of one method is held against a specification of another, or of another edition |
| 506 | none (E-M1-17) | the method has no row in the table, or no model here, or a model needs a number that nobody brought along; it is Pending |
| 510 | `prediction_receipt_late` | a prediction was sealed when its result was already there, or the book holds no seal for this sample, or a seal would be earlier than the last one |
| 106 | none, from forl-qty | the model's card does not hold for what the sample is made of |

A row that says nothing useful, a model that does not fit its card and a measurement sealed as a prediction are errors without a code: §60.9 has none for them.

## What is not here yet

- The owner's word on the editions (OPEN-OWN-04). The rows say `fixture` and name the edition whose public page they were read from.
- Samples that carry noise and arrive late (forl-observe), and the full set of protocols (BD-370).
- A card's class of evidence, which §20.13 lists. The origin of a claim fixes that, so a card that said it again could only be wrong.

## Who may use what

FORL dependencies: `forl-types`, `forl-qty`, `forl-basis`, `forl-stream`, `forl-assay` and `forl-claim`. Neither forl-tankage nor forl-thermo-bridge,
also not for tests: a blend and an equilibrium pressure arrive as data. No crate of layer E or V, and forl-contract never comes here
(`xtask lint deps`). No IO.

Numbers are C1. Types, the table and its digests are C0.

```charter
families = [
  { name = "root", paths = ["src/lib.rs", "src/error.rs"] },
  { name = "methods", paths = ["src/method.rs"], forbid_imports = ["bench", "receipts"] },
  { name = "bench", paths = ["src/lab.rs"], forbid_imports = ["receipts", "protocols"] },
  { name = "protocols", paths = ["src/protocol/**/*.rs"], forbid_imports = ["receipts", "methods"] },
  { name = "receipts", paths = ["src/receipt.rs"], forbid_imports = ["bench", "methods"] },
]
```
