# The books of a site

`forl-ledger` keeps a journal of what oil moved and what money it moved. This is the first slice of BD-125 (plan sections 20.5 and 31.2). Its first user is the
refinery's month (`forl-arena`, `src/month/ledger.rs`).

## What it promises

- **Each movement stands once.** It has a number of its own. The same movement under the same number changes nothing, however often it is sent; anything else under
  that number is refused.
- **Nobody writes legs.** A `Movement` says what moved: a receipt, a charge to a unit, a rundown, a transfer, a lifting or a payment without oil. The journal makes the legs, so
  mass and money add up to nothing in every entry and in all accounts together.
- **A tank is worth its mass at its standard price, rounded down once.** That holds after every entry. Ten thousand small sales leave the same cent as one large one.
- **It can follow the farm's own ledger.** `follow` journals each entry of a `forl_tankage::MovementLedger` once, under its place there, and the farm's events are the only
  way in which the two meet. Only oil that crossed the border has a price, and the caller says which. Called again, it journals only what is new. If one entry cannot be
  booked, none is.
- **What differs from the standard has a cause:** buying, making, selling, regrading or spending. `earned` is what all of them come to, and that is what cash and tanks have
  gained since the books were opened.
- **Nothing is taken out.** `reverse` journals the opposite of an entry, once, and both stay. When every entry is taken back, in whatever order the tanks allow, every account stands where it
  stood, to the last cent and femtogram. Until then a tank can be a cent away from its old worth, because it is rounded once and not for each entry. That cent stands under a cause of
  its own, `Rounding`.
- **A refusal changes nothing.** A tank cannot give more than it holds, and a sum that does not fit is refused.
- `head` is a digest over the standard prices, what the tanks held at first, and all entries in their order. The legs are not in it, because they follow from these.

## What it does not do yet

- No title: oil can belong to somebody else, and these books do not know it. The custody ticket and the act that released it (`HA-CUSTODY-TICKET`) stand in the farm's ledger.
- No account for oil that goes past the tanks, such as crude that a unit takes straight from a line. It is refused.
- One currency, and it is not named. No barrels at 60 °F beside the tons.
- Tanks at standard prices only: no LIFO layers and no write-down to the market (M3).
- It keeps no file. No journal may freeze its format before the owner has ruled on it (ADR-017).
- It is no certified accounting. Nobody but FORL has checked these books.

A unit's account holds the mass that it took in and has not given back as a product: coke that was burned, flue gas, water and steam, less the air. That mass has no price.

## Tests

`cargo test -p forl-ledger --test bd_125`.

```charter
families = [
  { name = "journal", paths = ["src/lib.rs"] },
]
```
