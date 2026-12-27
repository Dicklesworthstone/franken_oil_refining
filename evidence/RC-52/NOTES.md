# RC-52: the refinery at forty years of real prices

`eight.jsonl` (the month's eight settings) and `history_wide.jsonl` (172 settings) come from commit `e40c284819f5437d627c2b3f449298b1a75ef2a2`, a draft of the landed one, `d60fb505d7d3eaafe59d6ac6d4fd4966cb520a85`, and the tests ran at `28c61c46544b05f1b9b2f50c0603b29372aa3618`, the next one. The landed one stands on newer commits, and none of them changes a program that made these numbers. The rest of what differs is text.
`history_wide.jsonl` came out byte for byte the same from the program that the browser runs (wasm32) and from the native one (`wasm32.txt`).
x86-64 Linux, 128 threads shared with other work, release build. `lane=synthetic gate_eligible=false`: the prices are real, the refinery is not.

| Criterion | Where it is shown |
|---|---|
| Eight series from 1983 to 2022, two copies agree (the second one was compared and not kept), a month without a price is left out | `tests/fixtures/eia_refiner_prices/provenance.json`; `test_refinery_month.txt`: `a_month_of_the_past_has_all_its_prices_or_is_left_out` |
| Two months by hand, a dollar more on crude, a cent more on gasoline | `the_past_pays_what_the_survey_says_for_what_an_hour_makes` |
| Last month's prices come a month late, a gap is not bridged | `whoever_goes_by_last_months_prices_changes_a_month_too_late` |
| A second program, without FORL but for the tons of an hour | `second.py`, `second.txt` for the 172 settings and `second_eight.txt` for the planner's eight. FORL prints the margins of each year and, over all months, how many settings were ever the best, which one, and how often the best one changed. The program finds the same: among the 172 one setting is the best in every month, and among the eight a second one is in a single month. FORL prints no line for a single month |
| A wide grid and other readings of the prices | `history_wide.jsonl`, `settings_wide.jsonl`, `second.txt` |
| Stamped before the answer was opened, told as it came out | `rule.md` with both stamps, `forecast.tsv`, `figure6.tsv`, `again.py`, `again.txt` |
| No goal claims more | no change to `registries/goals.toml` in the commit |

Nine faults were planted in the reading of the prices and in the counting, one after another, and the three tests noticed each (`planted.txt`).

## Held against real companies: lost

`rule.md` was stamped by DigiCert and FreeTSA on 27 December 2026 at 15:12:50 GMT, and only then was the answer opened: the line "Gross Margin" of figure 6 in EIA's "Performance Profiles of Major Energy Producers 2009", what the large American
refiners earned a barrel sold before their own costs. `figure6.tsv` is read from the PDF's own drawing. Its last two values are printed in the report's table 14 as 11.23 and 6.95; read are 11.22 and 6.95.

| 1983 to 2009, dollars of 2009 a barrel | FORL's refinery | 3-2-1 crack spread |
|---|---|---|
| A. correlation with the companies | 0.558 | 0.537 |
| B. miss, after one shift that fits best | 2.26 | 3.53 |
| C. the companies' own spread about their mean | 1.73 | 1.73 |
| the direction of the yearly change right | 19 of 26 | 24 of 26 |

A and B hold, C fails, so FORL has failed. The difference in A is small, and the crack spread is better at the direction of the change, which the rule did not weigh. The levels are close, 9.99 dollars on average and 9.78, but nobody had asked for that
beforehand, so it is no result.

Where it goes wrong: FORL's margin is 2.3 to 5.9 dollars too low in 1984, 1985, 1987 and 1989, and 2.5 to 6.2 dollars too high in 2001 and from 2004 to 2007. Why is not known. The companies bought all kinds of crude and sold at their own pumps, and FORL's
refinery runs one heavy crude at the landing price of its class. That may be the reason and has not been tried. The rule allows no second try with this answer.

## What the survey says of the month's made-up prices

`ratios.py`, `ratios.txt`: the price of a ton over the price of a ton of crude, in the 466 months.

| | the month's usual price | 5 in 100 are lower | middle | 5 in 100 are higher |
|---|---|---|---|---|
| LPG | 0.94 | 0.82 | 1.45 | 2.26 |
| gasoline | 1.46 | 1.56 | 1.99 | 2.72 |
| kerosene | 1.54 | 1.42 | 1.69 | 2.22 |
| diesel | 1.48 | 1.35 | 1.59 | 2.04 |
| heavy oil | 0.90 | 0.75 | 0.92 | 1.11 |

So the month's gasoline is cheaper than in 19 of 20 real months, and it ranks behind kerosene and diesel, where the real one was ahead of both in the middle month. The month's prices were left as they are: sets of months that agents and
programs played rest on them.

## What this does not show

- That a real refinery would have earned this. No plant has checked FORL's whole refinery (level 1), and the test above was lost.
- Prices of a day. These are averages of a month and of a country.
- What the wider kerosene is worth as jet fuel. FORL knows no freezing point (RC-36). `second.txt` has the reading in which it is sold as fuel oil.
- Costs: energy, wages, freight, credits for renewable fuel and the cost of changing a setting.
