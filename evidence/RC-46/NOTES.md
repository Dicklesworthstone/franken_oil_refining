# RC-46: what the renewable fuel law costs a month

The months were played by commit `84a6af407b4246a05a2804a29aa62419741fccf9`, a draft of the landed one, `ef4c6b0b2a02a80e93b99dc8b1f68901bcdd7256`, which ran the tests. What differs between the two stands in `evidence/RC-39/landed.txt`. x86-64 Linux, 128 threads shared with other work, release build. `lane=synthetic gate_eligible=false`.

| Criterion | Where it is shown |
|---|---|
| The percentages are the Federal Register's | `law.txt`: `check_law.py` finds the crate's four rows, days, volumes and pages in the text of the two rules. `test_bd_139.txt`: `the_percentages_are_the_ones_in_print` |
| Nobody reads a rule early | `nobody_reads_a_rule_before_it_is_published`, `a_proposal_never_governs_and_a_later_rule_does` |
| The plan's two examples | `the_plans_two_worked_examples_come_out` |
| The purchase is the cheapest | `nothing_cheaper_is_found_by_trying_everything` (400 cases, 16,384 purchases each), `the_proof_holds_for_large_numbers` (20,000 cases), `each_part_of_the_proof_is_needed` |
| A year closes under the limits | `a_fifth_may_be_a_year_old_and_not_one_more`, `a_rin_is_good_for_its_year_or_the_next_and_for_one_of_them`, `a_year_may_end_short_once`, `a_rin_is_spent_once_and_a_d7_must_choose` |
| A price below nothing | `a_price_below_nothing_is_refused_and_nothing_itself_is_a_price` |
| A month and a second program | `rins.jsonl`, `sealed_rins.jsonl`, `second.py`, `second.txt`: 29 months under the laws of three years, the same gallons, certificates and cents in all of them, and 2019 is refused. `test_refinery_month.txt`: `a_month_s_gasoline_owes_and_its_diesel_is_too_sour_to` |
| Contract, bridge plan, goal's row, CHANGELOG | in the commit named above |

## The numbers

Dollars are made up. The manager who plans ahead plays the months, and under a sealed catalyst the one who learns it. Where two numbers stand, they are the least and the most of the row's months:

| Law | Months | Gasoline, t | Certificates owed | They cost, USD | USD a barrel | USD a ton |
|---|---|---|---|---|---|---|
| 2026 | 20 | 96,195 to 106,884 | 5,302,553 to 5,891,726 | 10,126,748 to 11,251,942 | 12.4327 | 105.27 |
| 2025 | 2 | 106,884 | 4,990,862 | 9,479,140 | 10.4739 | 88.69 |
| 2027 | 2 | 106,884 | 5,998,157 | 11,473,965 | 12.6780 | 107.35 |
| 2026, sealed catalyst | 5 | 106,884 to 106,886 | 5,891,726 to 5,891,838 | 11,251,942 to 11,252,156 | 12.4327 | 105.27 |

`second.py` shares no code with FORL and not its method. It takes the gasoline from the month's booked entries (RC-42), solves the dual problem by trying every corner in fractions, prices what the
line says was bought, and has the percentages typed in once more. It does not check the gasoline's sulfur.

## What an independent reader found

Somebody who had not written it read the first draft against the regulation's own text, and tried the purchase against an exhaustive search of their own in 20,000 cases and the proof against 1.5 million
random purchases, of which it accepted 82, all of them truly the cheapest. Percentages, dates, the nesting of the four obligations, the limit of a fifth, the years and the rule about a second short year stood. These seven were wrong and are mended:

- 2025 was settled by the 0.81% that the rule of April 2026 had repealed. The draft asked which edition was in force on the last day of that year. What counts is the year in which the gallons were made.
- `settle` forgot which certificates a year had used, so the next one could use them again. It hands back what is left now.
- `settle` believed a sum that the caller had worked out. It works out what is owed by itself now.
- The proof was sound, but its test would not have noticed if one of its five parts had been missing. There is one planted purchase for each part now.
- The draft said that sour diesel owes nothing. It owes nothing if it is designated for something else than transport, or exported. The month assumes that, and says so.
- It did not say that the gasoline is too sour as well. The line prints its sulfur now.
- `day` took a 31 February, and counted wrongly after the year 2261. It refuses both.

The reader also asked for limits to be named that the crate does not know: waiver credits, separated certificates, rules that are withdrawn or put off. They stand in its contract.
The same reader read the mends once more and found no fault in the arithmetic, and six small ones in words and tests, which are mended as well. One of them: which sour distillate the law exempts was
stated wrongly in a comment. Nobody else has read these last ones.

## What the numbers do not say

- **The gasoline could not be sold there as it is.** It holds 1,072 to 1,073 ppm of sulfur, where 40 CFR 1090.205 allows 10 on average and 80 in any gallon that leaves a refinery. The certificates are owed
  once somebody has cleaned it, and what the cleaning costs is not in the month.
- **Their prices are made up.** The card is the plan's example. At other prices the sum is another one.
- **They are the cheapest certificates and perhaps not the cheapest way.** For 2025 the EPA also sells waiver credits, which are not tried. A refiner that blends biofuel makes certificates of its own.
- **They are no loss of the month.** Whether a buyer in the United States pays them back in the price of the gasoline is a question about a market that FORL does not have. The line says how much more a
  sale there has to bring than one abroad, and no more.
- **The month was not played for them.** No manager knew that gasoline owes. One that did might sell less of it at home.
- **It is no return under the rule.** Volumes come from default densities, a refinery reports for a year and not for a month, and BD-139 stays open.
