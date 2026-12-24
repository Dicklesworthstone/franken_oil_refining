# RC-11: one command that plays a company season with four casts

Commit `67a69d480e060b4db3e6de8496fc8aef5912c1e4`, on native x86-64 Linux and native aarch64 macOS, each on a clean clone. The parts are RC-11.1
(the four casts) and RC-11.2 (the card), both closed. This bead checks them together after the work on speed (RC-18) and the repair of the leak that
RC-27 found. The plant, its prices, cargoes and outages are made up.

| Criterion | Where it is shown |
|---|---|
| One documented command, four casts, the card in under 60 s on a laptop | `cargo run --release --locked -p forl-world --example provisional_card`, in `crates/forl-world/CONTRACT.md`. It plays 20 months. RC-11.2 measured 55 s for them on a Windows laptop with four cores, compiling not counted. That was not measured again. The 200 months of `card.txt` took 15 s on the Linux machine then and 12 s now |
| Every season closes mass, elements and energy exactly, and replays to the same digest at 1 and 8 workers | All 800 seasons in `seasons.csv` ran their 30 days, and none was left out. **Mass and elements:** RC-31's check adds up each element for each day of each season. A season that does not add up is left out by name (`books_that_do_not_add_up_are_named`). **Energy:** the plant settles each hour with an allowance of 0 J, and an hour beyond it ends its season with an error (`opposite_errors_do_not_cancel_the_cumulative_budget` in `forl-balance`). No season was played with a planted error in its energy. That this ends a season follows from the code and is not tested. The balance covers the unit with its gas buffer. The tanks have no energy, and feed counts as 300 K warm. `thirty_day_closure` of RC-09 reads mass, elements and energy as 0 at every step of one season. **Digests:** `worker_count`. In the script ten months with four casts, 40 seasons, print the same bytes on one worker and on eight, and eleven seasons of the card end in their digests again. All 800 digests are the same on both hosts |
| Idle and scripted casts run to the end and are no special case | `idle_finishes`, `identical_casts_zero`. In `casts.csv` each of the 40 seasons closed 30 days |
| The card says with an interval whether the foil beats the planner without the luck of holding stock | It does not: the planner is ahead by 174.17 cents a month [163.03, 184.65]. So no bead had to be opened |
| The paired variance reduction with its interval, and the words `unscored, synthetic` | `card.txt`: playing the same months was worth 1.1 times as many months played apart for idle, 63.2 for scripted and 0.8 for the holder, each with its interval. The page is headed "synthetic rehearsal", the words `unscored, synthetic` stand at the ceiling, and every line says `gate_eligible=false` |
| RC-31's ceiling and each cast's share of it | `card.txt`: 223.78 a month, proved for 200 of 200 months. Planner 75%, scripted 30%, holder −11%, counted from what idling earned |
| A reader who has not seen the card can say who did best and why | `../RC-11.2/readers.md`. Nine readers saw drafts of the page or its 20 months, and all could. Three of them saw the wording of today, two of these with 20 months. Most added that the page does not prove why the planner won |

**The same numbers a day later.** `card.txt` is the page of RC-11.2 to the last character, and every amount of the 800 seasons is the same. The digests of the
seasons and of what comes from outside differ in all 800 rows, because RC-18.4 and RC-18.6 changed on purpose what goes into a digest. RC-27.1 changed two
seasons besides. Against RC-11.1's record of 40 seasons what was earned moved by at most 0.00015 cents, because RC-11.2 changed how it is settled.

**Both hosts give the same bytes** in `card.txt`, `seasons.csv`, `casts.csv` and `outside.csv`. The files here are the ones from x86-64.
`scripts_x86_64.txt` and `scripts_aarch64.txt` have what `scripts/e2e/rc_11_demo_season.sh` printed besides the card, first without and then with `--part casts`.

**Named otherwise in the bead.** Its test plan has one file `rc_11_season`. The tests are in `rc_11_card` and `rc_11_casts`. Its scope puts closure, the gap by
cause and refusals on the card. The page has none of them: closure is checked as above, and the gap by cause is RC-10.2's own table.

What this does not show:

- That playing the same months always helps. Against the holder it was worth less than playing apart, 0.8 times [0.8, 0.9], because the holder's
  luck runs against the planner's.
- That people understand the page. RC-11.2's readers were sessions of an AI model that the card's author started, and all nine stumbled over the lines
  on what playing the same months was worth.
- Anything about a real refinery, or about managers who learn. The four casts are fixed rules.
