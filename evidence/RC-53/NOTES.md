# RC-53: the planner chooses among every setting that was worked out

The months of `second.jsonl` and `first_again.jsonl` come from commit `11e466089b979df50c99eb435e4a6042d891e337`, a draft of the landed one, `28c61c46544b05f1b9b2f50c0603b29372aa3618`, which ran the tests. The landed one has one more test, and for it the writing of kept hours is two functions where it was one. That changes no byte of what is written and nothing that a planner does.
Those of `first.jsonl` come from an earlier draft, `e9c224f8730fa83e1f9ad8db1e6642e5b2c9ce16`. x86-64 Linux with 128 threads shared with other work. Release build. `lane=synthetic gate_eligible=false`.

| Criterion | Where it is shown |
|---|---|
| A few columns find the same money as the whole table, and the checker accepts the proof for the whole problem | `test_rc_53_among.txt`: `a_few_columns_find_what_the_whole_table_finds` |
| A way without which the window has no answer comes in too, by hand | the same file: `a_way_that_makes_it_possible_comes_in_too` |
| A season's plan and its ceiling are the same either way | the same file: `plans_and_ceilings_agree_with_the_whole_table` |
| With the menu of eight every line of the month is what it was | `same_menu.txt`: `same_menu.py` holds what the planner earned and its ceiling in the first hundred months against `evidence/RC-48/hundred.tsv`, which the older planner played. `lines.txt`, by `lines.py`: months 1 to 8 and 2001 to 2008 played whole, with a player, six managers and the ceiling, by the program before (`e40c284819f5437d627c2b3f449298b1a75ef2a2`: the landed RC-52 with a draft command that no month uses) and by the landed one. Every line is the same, byte for byte |
| Planted faults are noticed | `planted.txt`: thirteen faults, one after another, nine in the search and four in the choice between near settings. All were noticed in the end. The fourth of the four, a choice that is made and then not used, went by all tests at first, so the test of the long list got a setting that makes 14 kg more kerosene an hour than its sixteen equals |
| Months 2001 to 2100 with the menu and with 172 settings | `first.jsonl` and its count in `count.txt`. No month passes its own ceiling |
| Near settings are told apart, by hand | `test_refinery_month.txt`: `settings_that_look_the_same_to_the_plan_are_told_apart_by_what_they_make` |
| Months 2101 to 2200, written down before any of them was played | `second.jsonl` and its count in `count.txt` |
| A month with a list longer than the table, under its ceiling | `test_refinery_month.txt`: `a_list_that_is_longer_than_the_table_is_read_to_its_end` |
| Contracts, CHANGELOG, no goal's row claims more | in the commit named above: how the list is chosen from stands in forl-opt's contract, the column that this needs in forl-plan's, and what the list was worth and what it does not show in forl-world's and in CHANGELOG. The sentences on its worth in forl-opt's and forl-plan's came later, with RC-40's commit `b9d8b03fddbd82da1d6632b7988fa6380b9ba5b6` |

## What came out

**First hundred.** Months 2001 to 2100, declared in the bead's text before the first of them was played (written at 11:47:16 EST, played by 12:40:02). With the long list the planner earned 1,118,999 ± 17,644 made-up dollars a month more than with its menu, and more in every month. It ran one
setting, 1200/1000/1100, in every hour.

**A fault that this showed.** By its real yields 1200/1100/800 is worth more an hour at the usual prices than 1200/1000/1100, by about 86 dollars. The planner never ran it. Its plan rounds yields to a thousandth of the crude (0.64 t an hour).
These two lie closer together than that in every product, so the plan cannot tell which is better. The search had nothing to do with it: with ten settings, all in the table at once, the planner made the same choice. Now it looks at the real
yields when it chooses between settings that its plan cannot tell apart.

**Second hundred.** Months 2101 to 2200. They were written into the bead's criteria at 12:45:20 EST on December 27, 2026, before the mended program was built, and were played by 12:56:33. The tracker got both texts only at 12:50. So for both hundreds the order rests on the dates of files on the author's machine, and no stranger can check it. The list earns 1,192,702 ± 25,627 more a month, and more in every month.
1200/1100/800 ran in all but 24 of the 71,408 hours.

**The first hundred again.** With the mended planner the list earns 1,183,917 ± 17,950 more than the menu in months 2001 to 2100, 64,918 ± 2,283 more than before the mend. This was done after the first result was known, so it only says
what the mend is worth in the same months.

**It is one setting.** The gain says that the person who drew the menu up missed one setting. It does not say that a planner earns more by choosing often. The list's ceiling is higher by about as much
(1,163,626 ± 30,019 in the second hundred), and the planner's share of it is 87.1% with the list and 86.2% with the menu.

**Where that setting lies.** At three edges: the file holds no wider kerosene and no less gas oil, and with one step more of diesel (1200/1150/800) the hydrotreater would get more oil than its model holds for. A finer or wider grid may hold
something better.

## Files

- `python3 count.py FILE` prints the count of a file in `count.txt` again, and `python3 same_menu.py first.jsonl ../RC-48/hundred.tsv` prints `same_menu.txt`. `python3 again.py first.jsonl first_again.jsonl` prints what the mend was worth (`again.txt`).
- The first hundred months were played twice before the mend, with the same earnings. The first time the ceilings were cut off at whole dollars, while the month's other lines round them up. `first.jsonl` is the second time.
- Before the mend, months 1 and 2 were also played with ten settings and with nine, to find the fault. Those two runs were looked at and not kept. Months 1 to 3 were played with the mended program before the second hundred, to see that it runs.
- After the second hundred only the writing of kept hours was taken apart into two functions, for that test. Months 2101 to 2103, played again with the landed program, are the same in every number (`landed.jsonl`, held against `second.jsonl` by `landed.py`).
- The hours of the 172 settings (1,387,025 bytes) are not kept here. `refinery_month keep A B C ...` writes them, and `evidence/RC-52/settings_wide.jsonl` names the settings. SHA-256 of the file that was used: `29d150f327407bbe8b3b61b0e7ad8f56507abf17bd69206c7b2807ca72a2ecdf`.
