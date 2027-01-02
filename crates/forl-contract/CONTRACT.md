# What a refinery has agreed with others (Netback)

Contracts as data (plan §29.1 to §29.3 and §29.5; BD-138.1). Layer K. A contract is the only way in which a barrel or a dollar crosses the fence.

## Inputs and outputs

`Contract::parse` reads a file, `forl.contract.v1`, and `Contract::to_json` writes the only one that says the same. `Contract::digest` names its terms.

| Module | What it holds |
|---|---|
| `terms` | ten kinds of contract in six families, legs, title and risk, payment, and what a payment lays out |
| `read`, `write` | the file. One table says what each family has to have, and what it cannot have |
| `price` | five formulas, the windows of their indices, the invoice, and the differential of (29.2) |
| `option` | what it is worth to one side that it may choose |
| `offer` | H-B6-D1: offers that arrive by a script, with a premium inside a declared band |

The ids `ContractId`, `PartyId` and `FactorId` stand in `forl-types`, because other crates name the same parties and prices. `ObligationId` is none of this crate's: the gym has one.

## What holds

- **No dummy fields.** A hedge has no title, a credit has no delivery, a fixed price has no window, and the legs of an exchange have no price. The kind of a contract is the
  variant of its terms, so the two cannot differ.
- **INV-CON-01.** Every leg says when title passes and where the risk does, and neither follows from the other. An Incoterm says nothing about title. Under FOB, CFR and
  CIF of 2020 the risk passes on board in the port of shipment, and a contract that says otherwise is refused. `Leg::bears_loss` and `Leg::holds_title` answer from what has
  happened. A risk that passes where the journey begins has passed once the goods are loaded, and under DAP, DPU and DDP it passes where they are delivered.
- **Exact.** No float occurs in this crate. A number of a contract has at most six decimal places, averages are fractions, and only an invoice is rounded, by the
  rule that its caller names. What that leaves out is in its `RoundingEvent`.
- **Nothing from the future.** A window that holds a day of which nobody has heard has no average, and the error names the day. A day on which the index was closed says so
  and counts for nothing. A hole in the data is never taken for a holiday.
- **(29.2).** The differential is the reference less the window, and what was agreed on top. With the other sign the gap doubles (FX-EDR-01).
- **INV-MKT-06.** An option in a contract has a premium, and if it is zero somebody has written that down. `worth` takes worlds in which the holder knows
  something and pays something. Worlds that look the same to the holder get the same choice. `EmbeddedOption::paid` refuses a premium that is too small.
- **A price below nothing is a price.** Nothing is cut at zero.
- **Payment (G-08).** Every sale says when it is paid and by what. `Payment::usual` has what §29.2 takes for usual: crude from a pipeline about the 20th of the month after, a cargo against its documents, products
  after 7 days, the middle of 2 to 12. All three are `[U]`. `laid_out` is the most that a plant has to lay out at any time, and two plants with one margin need different sums.
- **What is bought back at the end costs what it costs that day.** The window of its index lies around the termination or the delivery and reaches five days at most, so that a holiday does not empty it. The five are ours.
- An offer has no memory and answers to nobody. One more offer in a month moves no draw of the others.

## Refusals

- 821 `contract_incomplete`: a term is missing, in whatever part of the contract. The refusal names it.
- 821 `contract_family_field_inapplicable`: a term of another family.
- A file that cannot be read, or whose terms contradict each other, gives a `ContractError` without a code: §60.9 has none for it. The same holds for a `PriceError`, which says
  what is missing and not that anybody did wrong.

## Where it differs from the plan's sketch

- `ContractState` and the decisions on eligibility are no part of the terms, because they change while the terms stay. They come with BD-138.3 and BD-138.
- A leg goes from one party to another, instead of being bought or sold by somebody who is not named. Who owns the goods after it follows from the title.
- `Netback` has a window. It has an index, and §29.1 asks for one there.
- A window counts all days or quoted days, instead of naming a calendar. Which days an index was closed comes with its quotes.
- Effective days are civil days and no simulated instants. The tenor of a credit is the time from the first to the last day of its contract.
- A specification and its edition are one name, as `ASTM-D975-24`.
- A nomination has what the plan's record has. The apportionment, the linefill and the capacity to receive that its table also names belong to the carrier's answer (BD-138.3).

## Determinism

C0: integers and fractions of them. Two hosts give the same bytes. No clock, no chance: draws come from the caller.

## What it does not do yet

- FX-EDR-01 is tried with the numbers of the plan. The registered fixture, by its identity and digest, comes with BD-353.
- Prices are by the barrel. Coke and sulfur, which are sold by the tonne, have no contract here.
- Paper and credit can be written down and are not valued (BD-217). A swap knows its index, and nothing here settles it.
- No netback of a product, no RINs (BD-138.2). No states, no nominations against capacity, no obligations (BD-138.3). No sanctions, no eligibility (BD-138).
- `worth` values an option in worlds that somebody else has made. Nobody has fitted any yet.
- The band of a premium is somebody's word. There is no public evidence behind any band here (G-CON-01).
- The format may still change (OPEN-OWN-18).

## Regression coverage

    cargo test --locked -p forl-contract

`tests/bd_138_1.rs` takes every needed field out of every contract, one at a time. `scripts/e2e/bd_138_1_contract_model.sh` prices a cargo and an option from outside, and works
both out again in Python's fractions.

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "terms", paths = ["src/terms.rs", "src/read.rs", "src/write.rs"] },
  { name = "price", paths = ["src/price.rs", "src/option.rs", "src/offer.rs"] },
]
```
