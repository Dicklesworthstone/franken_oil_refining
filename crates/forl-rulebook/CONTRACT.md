# Rules as dated data

`forl-rulebook` holds what a law asks of a refinery, with the day on which it was published and the days that it governs. This is the first slice of BD-139 (plan sections 30.2
and 30.4): the renewable fuel obligation of the United States, 40 CFR part 80, subpart M. Its first user is the refinery's month (`forl-world`,
`src/month/rins.rs`).

## What it promises

- **Nobody reads a rule early.** `Rulebook::at(param, done, known)` answers with the edition that governs what was done on the day `done`, as somebody could know it at the moment `known`. A
  rule that was published later is refused, the refusal holds the day of its publication, and a proposal never governs.
- **The day it governs is not the day it was printed.** A rule of 1 April 2026 set what the gallons of all of 2026 owe, and it lowered the cellulosic standard of 2025 from 0.81% to 0.71%, after that
  year was over and before anybody had to settle it. Who asks in December 2025 gets 0.81%, and who asks a year later gets 0.71% for the same gallons.
- **What is missing is no zero.** A year that the book does not have is refused.
- **One RIN is paid for once.** The four obligations lie within each other. `rfs::cheapest` buys the narrowest category first and lets each RIN count toward every wider one. On the
  plan's made-up card that is $9.3051 a barrel. A sum with a price for each category comes to $16.51.
- **The purchase carries its proof.** `Cheapest::proved` looks up five things: every category is served, the cost was paid, no worth is below nothing, no RIN is worth more than its price, and all
  that is owed is worth the cost. Then no cheaper RINs would do. No linear program needs to be solved, and none is trusted.
- **Whole numbers only.** Standards are hundredths of a percent as the rule prints them, prices are hundredths of a cent, and what whole gallons owe is exact in ten-thousandths of a RIN.
- **Limits are limits and no prices.** `rfs::settle` closes a year. It refuses a RIN that is counted toward something its code does not serve, one of cellulosic diesel (D7) that is
  counted both ways, one that is neither of this year nor of the last, more than a fifth of an obligation from the year before, and a second year short in the same category. It hands back
  what is left of every lot, and whoever takes that into the next year cannot use a RIN twice.
- A price below nothing is refused, because then no purchase would be the cheapest. Nothing itself is a price.
- **A refinery's flare.** `flares::limits` has the numbers of 40 CFR 63.670 with their dates: printed on 1 December 2015, to be kept since 30 January 2019. `flares::HEATING_VALUES` is
  table 12 of the same subpart. `forl_unitops::flare` counts with both. Nine of the heats agree within 2% with heats of combustion from formation enthalpies. Hydrogen's is 4.5 times what
  it gives, and that is the rule's own choice.

## Refusals

The registered codes stand in the comments beside each error: 812 `rule_parameter_missing`, 510 `rule_edition`, 106 `credit_price_outside_domain` and 704 with `credit_vintage_ineligible` and
`deficit_carry_prohibited`. This slice returns typed errors and does not yet make the registered refusals out of them. `day` panics if the calendar has no such day.

## What it does not do yet

- The standards of 2025 to 2027 and the limits of a flare, and no other rule: no low-carbon fuel standard, no sulfur or vapour pressure limits, no sanctions (BD-139.3). The plan names a proposal of 16 October 2026 for the
  volumes of 2026 and 2027 (91 FR 65699). It is not in the book.
- **RINs only.** For 2025 the EPA also sells cellulosic waiver credits at $1.91. One of them and an advanced RIN stand in for a cellulosic RIN, so where that costs more than both together, there is a
  cheaper way that `cheapest` does not try. The plan's columns for it are not built.
- No equivalence values, no exemption for small refineries, no RINs made by blending, no check that a RIN was separated from its fuel (80.1427(a)(8)), nor that a refiner keeps to one way of
  complying for a whole company or for each refinery when it carries a deficit ((b)(1)(iv)). The user names prices; the crate knows none.
- An edition has a first day and no last one. Whoever asks names the year in which the gallons were made: the book of 2025 also answers for a day in 2027, and those gallons owe by the row of 2027.
- `Rulebook` cannot say that a rule was withdrawn, or put off to a later day after it had been published for an earlier one. The edition that began to govern last holds.
- The day in force stands in the words of the source, and the day on which FORL recorded an edition stands nowhere. What counts is the day of print: the EPA had announced the rule of 2026
  on 27 March, and whoever asks in the five days between is still refused.
- It is no legal advice. The percentages were typed from the Code of Federal Regulations, and a script held them against the tables of the two rules in the Federal Register. No lawyer has read any
  of this.

## Sources

- Percentages: 88 FR 44468 (12 July 2023, in force 11 September 2023) and 91 FR 16388 (1 April 2026, in force 15 June 2026), table 1 to paragraph (a) of
  [40 CFR 80.1405](https://www.law.cornell.edu/cfr/text/40/80.1405).
- What owes, and what does not: [40 CFR 80.1407](https://www.law.cornell.edu/cfr/text/40/80.1407). What a RIN may be used for: [40 CFR 80.1427](https://www.law.cornell.edu/cfr/text/40/80.1427).
- The flare: [40 CFR 63.670](https://www.ecfr.gov/current/title-40/section-63.670) as of December 2026. The five numbers and the whole table stood the same in the text of June 2018.

## Tests

`cargo test -p forl-rulebook --test bd_139 --test bd_118_1_flares`.

```charter
families = [
  { name = "editions", paths = ["src/lib.rs", "src/edition.rs"] },
  { name = "flares", paths = ["src/flares.rs"] },
  { name = "rfs", paths = ["src/rfs.rs"] },
]
```
