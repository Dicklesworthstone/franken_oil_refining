# RC-04: README's examples and numbers against what the programs print

Code: `823e9ab1017b2f2a26c7fd61994a49ed5126787b`, run at `8ef488b963435f80c1d232528a9015d499515fc6` on two machines:
x86-64 Linux (128 threads, shared with other work) and aarch64 macOS (Apple M4, 10 cores). Same compiler, clean clones.

Two checks work together. `cargo test -p xtask --test rc_04` holds README against the recorded outputs and runs no example.
`scripts/e2e/rc_04_readme_examples.sh OUT` builds and runs every example and compares what it prints with the record. Only the script finds a
program that prints something new.

| Criterion | Where it is shown |
|---|---|
| Every README `cargo run --example` command has a row, and an unlisted command fails the test | 117 commands, 117 rows. `readme_agrees_with_the_recorded_outputs` on README itself, `a_command_needs_a_recorded_output_with_its_lane_and_its_refusal` on a small one with a command too many |
| All rows pass on both architectures; exact columns and digests identical; a floating-point column that differs is named | `x86_64-unknown-linux-gnu.tsv` and `aarch64-apple-darwin.tsv`: 117 of 117 `same` in both, and the digest of each output is the same in both. No floating-point column differs, so none had to be named |
| Refusals asserted by code and exit | 16 commands are refused. `REFUSALS` in `xtask/tests/rc_04.rs` has the exit and the code of each |
| Every example prints its lane | The same two tests, for each output that README names. Ten programs printed none. Eight more said it in other words and now say it like the rest |
| Changing one digit of a README number fails the test and names the line | `a_wrong_digit_in_readme_is_found_at_its_line` changes each digit of each of the 336 numbers. The script plants one more, in line 1460. See the limits below |
| Under 2 minutes on 8 cores | `times.txt`: all commands and numbers, 8 at a time, in 1 s on the x86-64 host and 7 s on the M4. The builds before that are not in these times |

`test_rc_04.txt` is the test record: 13 of 13 passed. The tables have the arguments, exit, refusal code, seconds, output digest and verdict of
each command.

**What was wrong**

- README quoted nitrogen levels, among them 459 ppmw, that no program printed. `hydroprocessing_schedule` now prints them, and they were right.
- Some examples refused without saying the code of the refusal.
- The numbers of README needed no change.

**What this does not hold**

- The 336 are the numbers in the 40 sections that show an example. The other sections have 144 more: project status, the phases of the plan, and
  results that only a test computes, such as the 42.16165 cSt of a viscosity blend. A wrong digit there is not found.
- 64 of the 336 are in no output: settings of an example, the name of a processor, a value that only a test computes. The table gives the
  reason for each. If README changes one of them, the test finds it. If the code changes one of them, nothing here does.
- Nothing runs the script by itself yet. That is for the push gate (RC-03.1).
- 22 of the 74 example programs print no lane. README shows none of them.
- The recorded outputs are what the programs print, not what is right. A changed output needs `--accept REASON`, and the reason is kept in
  `tests/fixtures/readme/outputs.txt`.
- That the outputs agree on two machines is shown for these 117 commands only. RC-28 compares a whole season.
