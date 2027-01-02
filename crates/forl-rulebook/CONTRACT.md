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

## Rules of many programs (`gazette`, BD-139.1)

`gazette` answers for one subject, one day and one moment of decision: which edition governs a parameter (`RulePack::edition_at`), and what binds the subject
(`RulePack::obligations_at`). A pack is a JSON file, `forl.rule-pack.v1`. The one that ships is `packs/us-2026.json`.

- **Every row has its paper.** An edition, an act or a grant without a publication, a paragraph, a day of announcement, a day of record and a first and last day is not read. `"until": null` says that
  it names no end. Unknown fields are refused. Each row also says who read the publication: we ourselves (`primary`), somebody whom we quote (`secondary`), or nobody, because it is made up.
- **Known is announced and recorded.** A day without an hour counts once it is over, because nobody can say when on that day it was announced. Whoever asks earlier gets the rule of that time. The answer does not say that another one comes, because that would be news. Only who names the later edition
  outright (`RulePack::read`) hears 510 `rule_edition`.
- **Exactly one edition governs, or none does.** An edition goes before another one only if it says so (`supersedes`). A waiver goes before the regulation for its days, and afterwards the regulation
  binds again. Two editions without an order are refused, and so is a fact that a rule asks for and
  the context does not state, unless another edition takes the place of that rule anyway.
- **A stay or a vacatur is an act of its own**, with its own days and its own scope. For whom it holds, the edition that it names governs instead. If it names none, nothing governs: `edition_at` refuses,
  and `obligations_at` lists the rule as lifted, and by what.
- **An exemption takes away what it names**, for the site or the legal entity that holds it, in the days for which it was given. Nobody can go by it before it was known.
- **A rule for days gone by is a restatement.** It is dated at its announcement. A decision of an earlier day still reads the edition that it had, with the same digest.
- **The ceiling of a pipeline's rate** (`gazette::tariff`) changes with the index each 1 July, to the nearest hundredth of a cent: 100.00 cents become 101.43 on 1 July 2026. An index that is replaced within its year changes it from that day on. A year whose index is missing is
  refused and not passed over.
- **Made-up changes** (`RegulatoryProcess`, a JSON file `forl.rule-process.v1`) are for worlds that go on beyond today: at each review a proposal, a lead time, then a final rule or a stay.
  They come into the pack as editions and acts with their days, and say that they are made up. The law by which they are drawn stands in no pack. Each review takes four draws, whatever comes of
  it, so two worlds with the same draws have the same luck later on. A rule with exceptions, such as the vapour pressure limits, is refused: what is drawn holds for everybody. The numbers of a process are the user's; the crate ships none.

From outside: `cargo run -p forl-rulebook --example rule_at -- PACK CONTEXT binds`, and `scripts/e2e/bd_139_1_editions.sh` asks it seven things.

What is in the pack: the summer limits for the vapour pressure of gasoline with the EPA's nine letters of 2026 to all governors and the six that followed for single states, the shipping waiver with its three extensions (since 17 August 2026 it holds only for a voyage that was approved, so the context has to say which class it is in), the clean fuel credit (26 U.S.C. 45Z)
before and after the law of July 2025, and FERC's index for the year from July 2026. The waiver letters, 40 CFR 1090.215, 45Z and two of CBP's bulletins were read. The index, the shipping
law and the shipping waiver's first 150 days are second-hand and say so.

What it does not do yet:

- No account is kept (`ComplianceAccount`). `rfs` still has its own small `Rulebook`; BD-139.2 moves it here.
- A product has one use in a context. Who makes both gasoline and jet fuel asks twice.
- The limit for early winter gasoline (1 to 15 September 2026) stands there in words, because the numbers of ASTM D4814 are not in the pack. The limits of the state plans and of California
  are words too.
- Two things in the letters are left out: gasoline that was certified in time may be sold until it is gone, and Cheboygan County in Michigan had up to 13.5 psi from 1 to 5 May.
- No diesel: neither the limit for its sulfur nor the letters of September to December 2026 that waive it in Texas and in the north of Alaska.
- The credit is the statute's amount before inflation, for who meets the wage rules. The adjusted amounts and the emission factor are not here. Nor is who may
  claim it: the producer's registration, where the fuel is made and where its feedstock grew.
- Days begin at midnight UTC, four or five hours before they do in Washington. A waiver ends that much too early here, and what was announced late in the evening there counts from the same midnight.
- The shipping waiver holds for cargo that is loaded in time, and since August 2026 the Department of War decides for each voyage. The pack says that as a duty to ask.
- It is a reading of rules by people who are no lawyers.

## Refusals

The registered codes stand in the comments beside each error: 812 `rule_parameter_missing`, 510 `rule_edition`, 106 `credit_price_outside_domain` and 704 with `credit_vintage_ineligible` and
`deficit_carry_prohibited`. `rfs` returns typed errors and does not yet make the registered refusals out of them. `gazette` does (`Refusal::try_from`): 510 `rule_edition` for what is read too
early, and 812 for everything else. `day` panics if the calendar has no such day.

## What it does not do yet

- The standards of 2025 to 2027 and the limits of a flare, and no other rule: no low-carbon fuel standard and no sanctions (BD-139.3). The plan names a proposal of 16 October 2026 for the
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

`cargo test -p forl-rulebook --test bd_139 --test bd_139_1 --test bd_118_1_flares`.

```charter
families = [
  { name = "editions", paths = ["src/lib.rs", "src/edition.rs"] },
  { name = "flares", paths = ["src/flares.rs"] },
  { name = "gazette", paths = ["src/gazette/**/*.rs"] },
  { name = "rfs", paths = ["src/rfs.rs"] },
]
```
