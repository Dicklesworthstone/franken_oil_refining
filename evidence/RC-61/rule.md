# RC-61: does the market pay for heavy crude what FORL's refinery could pay?

Written before the answer was opened. The answer is one series of the Energy Information Administration: landed costs of imported crude oil of 20.0 degrees API or less,
monthly, dollars a barrel.

## What FORL says

The refinery from crude runs its usual hour on Leona (24 degrees API, specific gravity 0.910) and on a mixture with 200 thousandths of Merey (0.968, about 14.7 degrees).
What the mixture makes more or less of each product is Merey's doing. All products are sold as in RC-52 (`refinery_month/history.rs`): LPG as propane, gasoline, light naphtha, reformate and
coker naphtha as gasoline, kerosene as jet fuel, diesel as No. 2 fuel oil, coker gas oil and cycle oils as residual fuel oil above 1% sulfur. Coke, sulfur and hydrogen bring nothing.
Energy, freight and wages are not counted. Leona costs what imported crude of 20.1 to 25.0 degrees cost.

FORL's discount of a month is the price of Leona less the most that a barrel of Merey may cost, so that the refinery earns the same with either. `forecast.tsv` holds it for the 466 months from
January 1983 to March 2022 in which the survey has every price that is needed. The mean is 2.52 dollars. Nothing in it was set on any price of crude heavier than 20.1 degrees.

## What it is held against

The gap of a month is the landed cost of crude of 20.1 to 25.0 degrees less that of crude of 20.0 or less. Only months count that have both, and a discount in `forecast.tsv`.
Two readers copy the series from its public page, "Landed Costs of Imported Crude Oil by API Gravity", 20.0 or less, monthly, without seeing each other's copy. EIA's overview gives it the
code I000000208. The name counts: if the page of that code has another title, it is the wrong page. Where the readers differ, a third reading of that cell decides. If fewer than 120 months
remain, nothing is judged. If the page cannot be read, nothing is judged until it can, and this rule stays as it is.

## What has to hold

- **A, the level.** The mean of FORL's discount is within 30 in 100 of the mean gap.
- **B, the movement.** The yearly means of discount and gap have a correlation of 0.70 or more. A year counts if it has six months or more.
- **C, better than a number.** Over all months, FORL's root mean square miss is smaller than that of both guesses that take only the level from FORL:
  1. the same 2.52 dollars in every month,
  2. the same share of the price of Leona's class in every month, FORL's mean discount over its mean price (6.7 in 100).

FORL has passed only if A, B and C hold. The verdict is told as it comes out. No number is set on the answer afterwards, and there is no second try with this series.

## Known before, and what the test cannot show

- That heavy crude is cheaper than lighter crude, and roughly by a few dollars, is common knowledge, and the writer knew it.
- Nobody in this project had fetched the series. The other session searched the 575 transcripts of the project on this Mac for it. For RC-52 its readers had opened two overview pages of EIA on 27 December 2026,
  `pet_pri_land3_k_m` with landed costs and `pet_pri_dfp3_k_m` with first purchase prices of domestic crude. Both show the six months from April to September 2026 for this class. No report gave a price
  of it. Those months are not among the 466 that are judged.
- The prices of crude of 20.1 to 25.0 degrees and of the products were known in full. The forecast is made of them.

What FORL's discount leaves out, said now so that it is no excuse later:

- where a crude comes from: freight, contracts, sanctions, and what a government asks for its oil,
- sulfur and metals, but for what they do to FORL's yields; what it costs to take them out is in no price here,
- coke, which Merey makes more of, and the gas, power and hydrogen that she needs,
- that a refinery without a coker has to pay less for heavy crude, and that such refineries bid too.
- The class is not Merey. It holds every crude of 20.0 degrees or less that came to the United States in that month, and its mean gravity is not known here. Leona stands for all crude between 20.1 and 25.0 degrees.
- RC-52 asked the same refinery for its whole margin beside real companies and lost (`evidence/RC-52/NOTES.md`).
- The rule by which the two crudes mix failed its own test (RC-33.84).
- Contracts, freight, sulfur and the owners' own refineries also move a price. A pass would not prove that FORL has these right, and a miss does not say which of them is missing.

Files as they were when this was stamped, SHA-256:

- `forecast.tsv` 0085ca6b70a63398eb86c17868de3194683740e1e2726decc41a9be80f7575f6
- `forecast61.py` 5b680b1097babc645133557e3a19c54051b81a2558e7755d6449bb34ea612cc4
- `hours.txt`, the refinery's hours, ec2139dd21e677d6bf7f0cc2696addf929771ad72f737b502fd20161efc5b02f
