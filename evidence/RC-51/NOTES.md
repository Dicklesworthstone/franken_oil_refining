# RC-51: when to wash a heat exchanger

The outputs come from commit `692d0da49aadcffb6e6dcf38c87fcc870e54248b`, a draft of the landed one, `62b3f6a9159d0586d66713d16abf67fc89de6a00`, and the tests ran at `28c61c46544b05f1b9b2f50c0603b29372aa3618`, 2 commits later in the same push. The landed one stands on newer commits, and none of them changes a program that made these numbers. The rest of what differs is text.
x86-64 Linux, 128 threads shared with other work, release build. `lane=synthetic gate_eligible=false`.

| Criterion | Where it is shown |
|---|---|
| A known deposit's cost is found again though the inlets swing, and the rule stops within a day of the best day | `test_wash_day.txt`: `a_known_deposit_is_found_again_and_the_rule_stops_on_the_best_day` |
| A clean exchanger is never washed; a dearer wash waits longer, dearer fuel less long | the same test, and `the_rule_is_never_far_from_the_best_day` |
| Nothing said of a day hangs on what came later | `what_was_said_of_a_day_hangs_on_nothing_that_came_later` |
| At the price that a day names, its loss equals the average | `a_day_is_right_for_the_wash_that_it_names` |
| Three real campaigns, four pairs of prices, a program without FORL | `three_real_campaigns_are_judged_as_a_second_program_judges_them`; `table.tsv`, the three `.jsonl` files, `second.py`, `agree.py`, `agree.txt` |
| 126 pairs of price and campaign, at most one in a hundred dearer | `the_rule_is_never_far_from_the_best_day`; `pairs.py`, `pairs.txt` |
| A reading that cannot be is refused by its day | `a_reading_that_cannot_be_is_refused_by_its_day` |
| Contract, CHANGELOG, bridge plan | in the commit named above |

`planted.txt`: eleven faults were planted in the program, one after another. The seven tests noticed all eleven.

## The second program

`second.py` shares no code with FORL. It integrates the oils' heat in closed form and finds the outlets by bisection, where FORL solves for them. `agree.py READINGS.tsv FOLDER` compares all that `wash_day` printed with it, as FORL rounds it: 374 numbers, and none differs.
Both take the rule itself, the oils' law for heat (National Bureau of Standards, Miscellaneous Publication 97) and the first reading as the clean exchanger. An error in one of those would show in neither.

## What a forecast would add

`ahead.py scripts/plant` asks two forecasts on days 0, 50 and 100 of the two later campaigns, at four pairs of prices, 24 times each: the deposit's own law with the constant of the first campaign, and a deposit that grows as it did in the first. The
days that they name cost 4.9 and 4.6 in 100 more than the best day on average, and 13.7 and 12.8 at worst. The rule, which forecasts nothing, costs 1.0 more on average and 2.5 at worst in the same eight cases (`ahead.txt`). It is calculated there in Python, on the same readings of the deposit and asked every 25 days, and it is not `wash_day` itself. That is a small sample from one refinery. A
forecast would still tell a crew months ahead, which the rule cannot.

## What this does not show

- The records do not say why each campaign ended, so nothing here judges the refinery. Say "the records end on day 322" and not "it was washed on day 322".
- Prices are chosen. A wash of 150,000 dollars makes the end of the records the right day in two of the three campaigns.
- One exchanger alone. Its neighbours in the train take up part of what it loses; SHARE is what the user knows of that.
- Wear that can break something, hands, cranes and a deposit that narrows the tubes are not looked at. BD-112.1 and NS-06 stay open.
