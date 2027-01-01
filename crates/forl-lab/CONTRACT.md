# forl-lab

What a named test method would report for a sample (plan §20.13, §14.10, §60.3; ADR-029; BD-354). Layer K, tier K2, codename Gantry.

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
- **Predictions that count.** `PredictionReceipt` seals an estimate. It can be held against a laboratory's result of the same sample by the same
  method, if it was sealed before that result was there.

`TestMethodId`, `MethodObservableKey` and `MethodObservable` are forl-claim's, so that forl-contract (K1) can name a method without this crate.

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
| 506 | none (E-M1-17) | the method has no row in the table, or no model here; it is Pending |
| 510 | `prediction_receipt_late` | a prediction was sealed when its result was already there, or none was sealed for this sample |
| 106 | none, from forl-qty | the model's card does not hold for what the sample is made of |

A row that says nothing useful, a model that does not fit its card and a measurement sealed as a prediction are errors without a code: §60.9 has none for them.

## What is not here yet

- A protocol. BD-360 brings the vapour pressure of D5191 and the index of D4737.
- The owner's word on the editions (OPEN-OWN-04). The rows say `fixture` and name the edition whose public page they were read from.
- Samples that carry noise and arrive late (forl-observe), and the full set of protocols (BD-370).
- A card's class of evidence, which §20.13 lists. The origin of a claim fixes that, so a card that said it again could only be wrong.

## Who may use what

FORL dependencies: `forl-types`, `forl-qty`, `forl-stream` and `forl-claim`. §60.3 also allows `forl-basis` and `forl-assay`, which the protocols will
read. No crate of layer E or V, and forl-contract never comes here (`xtask lint deps`). No IO.

Numbers are C1. Types, the table and its digests are C0.

```charter
families = [
  { name = "root", paths = ["src/lib.rs", "src/error.rs"] },
  { name = "methods", paths = ["src/method.rs"], forbid_imports = ["bench", "receipts"] },
  { name = "bench", paths = ["src/lab.rs"], forbid_imports = ["receipts"] },
  { name = "receipts", paths = ["src/receipt.rs"], forbid_imports = ["bench", "methods"] },
]
```
