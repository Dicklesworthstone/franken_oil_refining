# RC-33.87: giving up a loop after 600 passes instead of 2,000. FAILED

The rule was stamped before it was judged. Two of its four judgments failed on 27 December 2026, and nothing of it landed.

| Judgment | Found | Verdict |
|---|---|---|
| 1. Day and year keep every byte, on both processors | the same on aarch64; x86-64 not run | open |
| 2. The table in steps of 50 and the sealed months keep every byte | the table is the same on aarch64; the sealed months were not run | open |
| 3. No answer of the table of crudes changes | mixture 230 at 1000/1000/850 settles after more than 600 passes; 22 of 12,789 lines would have changed | **fails** |
| 4. The day takes at most 0.90 of its processor time | 0.959 | **fails** |

- The open parts were not run after the two failures, because they could change nothing.
- 0.75 was expected for the time, and that was a mistake of mine: an earlier probe had measured seconds by the clock of a busy host.
- What stays on `main` is `the_slowest_loop_that_settles_is_not_cut_off` (`test_crude_choice.txt`). It runs the mixture that needs the most passes, so nobody lowers the limit unnoticed.
