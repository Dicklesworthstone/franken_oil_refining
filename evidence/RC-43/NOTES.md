# RC-43: diesel that has to be tested before it is sold

The numbers come from commit `0c2557f3b51749e22504349a7dcfc3b1b99f3e42`, a draft of the landed one, `4572af3de5b5c1c74f4ff29d8f93e1a1baf67d29`, and the tests ran at `28c61c46544b05f1b9b2f50c0603b29372aa3618`, 3 commits later in the same push. After the numbers were made a planted fault led to a mend of two lines in `certify.rs` (below). The mended program printed the three files again, byte for byte; that second printing was compared and not kept.
x86-64 Linux, 128 threads shared with other work, release build. `lane=synthetic gate_eligible=false`.

| Criterion | Where it is shown |
|---|---|
| Every kilogram is in one sampled tank, and the sums close to a tenth of a gram | `test_refinery_month.txt`: `a_certificate_costs_a_wait_and_the_tanks_that_stand_in_it` |
| Each later sale waits as long as the laboratory takes; two, two and four tanks; parts of tanks and waits that overlap, by hand | the same, and `parts_of_tanks_are_sold_in_the_order_in_which_they_were_asked_for`. That one tank fewer is too few is played for the four. For the two it follows from the opening stock: the month begins with two days of diesel, and a tank holds one |
| The most whole tons of cycle oils that keep the limit: that many pass, one more fails | `test_refinery_month.txt`: `a_tank_takes_as_much_cycle_oil_as_its_sulfur_allows_and_not_a_ton_more` |
| Releases and draws go through `forl-tankage`'s own checks | `examples/refinery_month/certify.rs` calls `sample_modeled_quality`, `release_modeled_quality` and `withdraw_covered`; `forl-tankage`'s tests hold what these refuse, and `tankage_tests.txt` names them as the push gate saw them pass on the landed commit |
| Ten months of 30 days: tanks, waits, sulfur, worth; a program without FORL | `certify-24.jsonl`, `certify-48.jsonl`, `certify-72.jsonl` (the laboratory's hours); `second.txt`: 360 of 360 numbers of `second.py` agree |
| Contract, NS-03, bridge plan, CHANGELOG | in the commit named above |

## The second program

`second.py HOURS PROOF CERTIFY` shares no code with FORL and never fills a tank. All diesel lies on one line in the order in which it was made, with a mark wherever a tank was closed, and all sales lie on a second line. A ton
is covered when it was asked for and the laboratory has answered for its piece. HOURS is what `refinery_month keep` prints and PROOF what `refinery_month proof 10` prints. Their SHA-256 in this run:

- `625a7b318056ce4fa1b20d558a1cec47f0407cbc94c813563593d357a0a31569`
- `78ec893a7e1eb9a252078e325e53418f026535c065b2b395439017c135c2db80`

The rule by which a tank is closed, how much it holds and what is sold first are the same in both programs. An error in that rule would show in neither.

## What an independent reader found

A reader who had not written it attacked the draft before any number was used, and had seven findings. A rest of a few milligrams kept a tank from being filled again. A sale that nothing covered when the month ended counted as one that had not waited.
Five planted faults
would have passed the tests. The second program followed the first one step by step, so a mistake in those steps would have stood in both: it was written again and now fills no tank. A tank was closed too late when the
refinery made more diesel in the hour that followed. Some sentences said more than the program does.

## Planted faults

Nine faults were planted in `certify.rs`, one after another. The tests noticed seven. They missed a yard that empties its newest tank first, and a tank that a milligram keeps from being filled again. The search for a test that sees them found a flaw in the program too: a trace of the last batch closed a tank an hour early. The two lines were mended, the test `a_tank_that_is_begun_is_emptied_before_the_next_one` was added, and four faults were planted again, those two, the one whose line had changed, and the flaw itself. All four were noticed. `planted.txt` has both rounds.

## What this does not show

- Sulfur is the only quality. Cycle oils burn badly in an engine, and nothing here says how much of them a diesel can take, so the tons are an upper limit.
- The month does not change: its manager knows nothing of certificates and does not blend. Nobody earns the money.
- No person releases anything. The decision in each release stands for one, and `product_release_authorized` stays false. BD-341, BD-340 and BD-178 stay open.
