# RC-11.2: one page that says who did best, and how much of it was luck

Commit `90c2260cc235bf664833f3d5a3251572c2f81659`, x86-64 Linux (128 threads, shared with other work), on a clean clone.
The plant, its prices, cargoes and outages are made up.

| Criterion | Where it is shown |
|---|---|
| One documented command plays a season with four casts and prints the card in under 60 s on a laptop | `cargo run --release --locked -p forl-world --example provisional_card`, see `crates/forl-world/CONTRACT.md`. Its 20 months took 55 s on a Windows laptop with four cores, compiling not counted. Just before, its virus scanner and other programs kept about one and a half of them busy. 40 months took 100 s, so 20 is the default, and the number stands on the card |
| The card says with an interval whether the foil beats the planner once the luck of holding stock is out | It does not. The planner is ahead by 194.40 cents a month [159.83, 227.30] on the default card, and by 174.17 [163.03, 184.65] over 200 months |
| Any season replays to its digest from the card's own data | `replay SEED CAST 30`. `e2e.txt`: eleven seasons played again ended in the digest that `seasons.csv` gives. `replay_from_card` |
| Three readers from inside the project who had not seen the card say which cast did best, why, and that it is synthetic | `readers.md`: 9 readers. Each named the planner, said that it plans again every morning from gauges and prices, and that everything is made up. Most added that the page does not prove this to be the cause. Three of them read the final wording, two of those the very page in `card-20.txt` |

- `card-20.txt` is what the command prints. The laptop and the Linux machine printed the same page to the last character.
- `card.txt`, `seasons.csv` and `card.json` are 200 months, 800 seasons, played in 15 s by `scripts/e2e/rc_11_demo_season.sh`. `e2e.txt` is its printout.
- `test_rc_11_card.txt` is the test record: 12 of 12 passed. Among them are 2,000 made-up studies with a known answer, and the interval holds it in 93 to 97
  of 100.
- The whole workspace passed at `3d4f7f3`, 2,877 tests. It differs from this commit by two lines of comment in one test. The 7 lints passed at this commit. Both logs are in `evidence/RC-19/suite.txt`.
- `planted.txt`: 23 faults planted one at a time, all caught.

**What this does not show**

- That people understand the page. The readers were sessions of an AI model that the card's author started. None was a person, and none came
  from outside the project.
- That every line is clear. 9 of the 9 readers stumbled over the lines on what playing the same months was worth, also after two rewordings. The
  answer to the three questions does not hang on those lines.
- Anything about a real refinery, or about managers who learn. The four casts are fixed rules.
- An ARM machine.
- That the page may be shown around. It stays inside the project until RC-10, RC-11 and RC-27 are closed.
