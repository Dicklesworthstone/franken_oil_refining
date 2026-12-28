# RC-40: the refinery's month from kept hours, and in a browser

The bead stays open: its fifth criterion asks for WebKit on a laptop, and nobody has measured that.

The code came in four commits: `a1105e3f766f4f4b63ec5c1a1597975ce2fe26ef` keeps the hours, `b9d8b03f` and `2b6a884f` make a month faster with the same bytes, and `0e9b6a5a` proves on three workers. The page of today is commit
`e99034a37b98eda52f1a19c39408ba5761ed01b5`. `lane=synthetic gate_eligible=false`: ships, tanks and prices are made up, and the refinery is at level 1.

| Criterion | Holds | Where it is shown |
|---|---|---|
| A month from kept hours is the settled one, and a changed digit is refused | yes | `evidence/RC-56/test_refinery_month.txt`: `a_month_from_kept_hours_is_the_same_month` and `a_changed_character_of_kept_hours_is_found`. `kept.txt`: month 2029 from the settled refinery and from a file, compared byte by byte |
| The page runs `refinery_month` itself | yes | `web/engine/Cargo.toml` names the example's own file. `site_tests.txt`: `the page's engine plays the opening month as a build host did, byte for byte` |
| A visitor sets, sells and is refused with the model's reason | yes | `site_tests.txt`: `the refinery refuses here what it refused there`, and `month-chromium.png` (the page of 27 December) |
| The visitor, the planner, the best simple rule and the ceiling, checked in that browser | yes | `site_tests.txt`: `the other managers earn here what they earned there, under the same ceiling` |
| Under a second for a morning, under a minute for the end, in three browsers on a laptop, and nothing stops meanwhile | **not shown** | `times.txt`, and the next section |
| What is invented, and what kept hours prove | yes | the note below the figure, `crates/forl-world/CONTRACT.md` and CHANGELOG |

## The times

`times.txt` has every run. Each number is from a press to the answer on the page, by the page's own clock, for eight mornings on which the visitor begins or stops selling one product. The page cannot know these answers before the press. The
buttons with settings are no measure: the page works those out ahead, and they answer in 5 to 18 ms.

- **On a Mac mini with an M4 Pro**, on the live site: 73 to 128 ms in Chrome, Firefox and WebKit, and 1.8 to 2.2 s for the end. The longest time between two frames was 37 ms.
- **On a laptop of 2017** (Intel i7-8650U), when nothing else ran: 291 to 887 ms in Chrome and 272 to 545 ms in Firefox, and 8.7 to 12.9 s for the end.
- **On the same laptop, hot** from runs just before: up to 2,190 ms in Chrome.
- **On the same laptop, busy**: other programs held all its processors on 28 December, and a morning took 714 to 4,998 ms.
- **WebKit on a laptop: not measured.** Safari does not run on Windows, and a test build of WebKit would have to be downloaded to that machine.

Was the second change worth it? By instructions yes: a month with 210 sales takes 1,099 million instead of 1,366 million. By the clock of the laptop the page after it was ahead in some rounds and behind in others.

## What a kept hour is

`refinery_month keep` writes what one settled hour of the whole refinery takes in and gives: every stream's atoms and its energy, and the digest of the hour. The last line is a digest of the whole text. The reader makes both again from what it
read, so a file in which one character is another is refused. In the first draft only the hour had a digest, and an independent reader changed a refusal's reason and the side of a stream without being noticed. The program does not settle the
hour again. A file that somebody else made with its own digests would be believed, and that is why the page's file comes from the same commit as its engine.
