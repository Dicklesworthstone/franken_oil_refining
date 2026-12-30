# RC-03.1: the push gate

Code: `scripts/gate/prepush.sh`, `scripts/gate/on_host.sh`, `xtask/src/prepush.rs`, `xtask/src/cli/prepush_cmd.rs`, `xtask/push_gate.toml`. The trial ran on 2026-12-25 on an x86-64 host, on
`e263654d` with the mended `scripts/e2e/rc_03_push_gate.sh` of this commit. Its two halves are `e2e-1.txt` and `e2e-2.txt`: 42 checks, no wrong answer.

| Criterion | Where it is shown | Met |
|---|---|---|
| Fails on `4dc6365` with E0283 at line 338; `0afab5d` compiles | `e2e-1.txt`, part `history` | yes, on x86-64 |
| At least 90% of the code commits since 2026-11-28 in under 3 min on an idle 14-core host | "Speed" below, `replay.tsv` | **no**; the owner accepts the miss (ADR-031 D) |
| An unfinished slow test is never a pass; the nightly lists receipts left open for a day | `xtask/rc_03`; `scripts/gate/test_nightly.py` | yes |
| The optimised build gives the same verdicts as the unoptimised one | "Optimised and not" below | yes |
| A raised count or a failing test is refused, with old and new value | `e2e-1.txt`, part `refused` | yes |
| A dirty working tree changes nothing | `e2e-2.txt`, part `dirty` | yes |
| No host: `unverified`, not zero, and no local build | `e2e-2.txt`, part `dirty` | yes |
| A commit that weakens a step is refused through that step's planted fault | `e2e-2.txt`, part `weaker` | yes |
| A raised count with its own ruling is refused | `e2e-1.txt`, part `refused` | yes |
| Checks switched off, a longer slow list, a deleted, ignored or switched-off test are refused | `e2e-1.txt`, part `refused` | yes |
| A receipt from one host is found on another | `e2e-1.txt`, part `hosts` | yes |
| AGENTS.md names the step | AGENTS.md section 2 | yes |

## Speed

The 90% are missed. 27 of the 272 code commits were timed, in blocks of about five taken in random order, on a 14-core Mac that other builds kept busy (load 11 to 54). 18 of 27
ended in under three minutes. Four of the 18 ran no test, because the commit or its parent does not compile; of the 23 that did, it was 14. The nine others took 196 to 539 s, and all nine are from December 23 and 24. None of the 16 commits from before December 22 took longer than 136 s.

The host was not idle, so this is no measurement of the criterion itself. But the nine used 1,089 to 4,280 s of processor time, and three of them more than the 2,520 s that
14 cores have in three minutes.

What grew is the number of test programs: 205 at `0afab5d`, 405 at `e263654d`. A commit to a crate that most others use builds nearly all of them again. In the receipts of the
x86-64 host the test step of such a commit took 374 to 904 s. Its 420 programs ran for 1,848 to 4,370 s in all, which is 154 to 364 s on twelve jobs; the rest is compiling and linking them.

One program sets the pace of a smaller commit: `forl-store/bd_034_2_projection` appends 10,000 records, as BD-034.2 asks, and each append waits for the disk. On the x86-64
host it took 130 to 310 s in the last eight receipts that have it, which was nearly the whole test step of a commit with five to eight crates in scope.

Each receipt holds the time of every step (`steps`) and of every test program (`took`), so a slow one says where its time went. Whoever reads that has to add it up: no receipt
says in words that it was slow.

Nothing was dropped to get faster. The owner accepted the miss on 2026-12-29 (ADR-031 D). What would still help: a row for that one program on the slow list, or fewer and larger test programs, whose names closed beads cite.

## Optimised and not

The gate builds the tests with `opt-level = 1`, and overflow checks and debug assertions on. `evidence/RC-03.2/2026-12-25.json` is a whole night that way at `d9e9330b`, and
`evidence/RC-03.2/2026-12-25-plain.json` is one without optimisation: 432 test programs in each, every verdict the same, all good. Both ran on x86-64.

## Not covered

- The hook `scripts/gate/pre-push` is not installed anywhere; whether it should be, which host is the default, and whether receipts go to GitHub is the owner's to say.
- Seven commits of 2026-12-25 went to `main` in stacks of which only the last was judged. The nightly found them. All seven were judged afterwards on the x86-64
  host, and six pass: `fa5285dc`, `23df29f3`, `850b8010`, `aae752ff`, `e7606d7c` and `c8db198a`. The seventh, `adfda2ce`, is refused by the rule that it brings in itself. That rule
  counts four attributes that switch lints off, and all four are text in the rule's own test in `xtask/tests/rc_03.rs`: it doesn't tell a string from code. No lint is
  off there, and the commit's other steps found nothing.
