# RC-33.61 · The columns for light hydrocarbons settle in far fewer rounds, to the same numbers
> Phase M1 · Reality check 2026-12-22 · Owner crate forl-flowsheet · Priority P1

## Purpose and value
`light_column` solves a column by going round its balances until nothing changes any more. Close to the end each round gains little, and a hard column needs thousands of rounds. In the refinery from crude three such columns take most of the run time. RC-33.62 solves that refinery 25 times for the file that a 3D scene draws, and every test, script and trial of it waits for the same columns. This bead makes the way to the end shorter and leaves the end where it is.

## Background and governing rules
- **The method.** Anderson's mixing (D. G. Anderson, "Iterative Procedures for Nonlinear Integral Equations", Journal of the ACM 12, 547–560, 1965). A calculation that is repeated with its own result ends where it changes nothing. How it moved in the last few rounds says roughly where that is, and the next round starts from there.
- **Why the answer cannot move.** The end is still judged by a plain round through the column's own balances: it has settled when such a round changes nothing by more than 1 part in 10^11, as before. A mixed start that no phase allows is thrown away, and the calculation goes on from the plain round.
- **What has been seen before this rule was written.** A first trial (24 December 2026) ran the whole refinery in 35.0 s instead of 66.3 on a busy host. Its hardest column took 1.18 s instead of 22.2. Of 352 printed numbers 15 differed, by at most 5.8 parts in 10^12. All 24 tests of the four files that hold columns passed. The limits below were chosen with those numbers known. They guard the change, and they foretell nothing.
- FORL builds and tests run only on `rch` workers and `dsr` build hosts, never on GitHub-hosted runners (AGENTS.md §2).
- Work on `main`; no worktrees or side branches. Never edit another agent's uncommitted files.
- Closing needs the BD-022 evidence triple and a close-time receipt; never close over an open blocker (§72.2 rule 3).

## Scope
The way in which `crates/forl-flowsheet/src/light_column.rs` comes to its end. Not here: the balances, the equation of state, the efficiency's law, the limits, the refusals, the network's kernel, and the crude and vacuum towers, which are another program.

## Design and contracts
1. **A module of its own,** `light_column/mixing.rs`: it takes where a round began and where it ended, keeps the last 8 moves, and says where the next round should begin. It knows nothing of columns.
2. **What is mixed:** everything that a round takes from the last one, in numbers of like weight: the shares in liquid and vapor of every stage and of the overhead, the temperatures, the vapor flows and the distillate.
3. **When.** Not while a round still changes much, since the plain rounds find the right neighbourhood by themselves. If a round lands far worse than the best one so far, the memory is emptied.
4. **Limits stay.** A mixed start may not move a temperature or a flow further than a plain round may. A share that would fall to zero or below keeps its last value.
5. **O'Connell's efficiency** changes from settling to settling. While it still changes much, the column settles only as closely as that change deserves. The last settling is always the full one.

## How it will be judged
1. **The same numbers.** Every number that `examples/crude_refinery.rs` prints, before and after: within 1 part in 10^9.
2. **Faster.** Old and new program, one after the other on the same host: the whole refinery in at most 0.75 of the time, and its three columns together in at most 0.5.
3. **Nothing loosened.** All tests of `forl-flowsheet` pass and no limit in them changes. A column that was refused is still refused with the same code.
4. **The method alone.** On three equations in straight lines it ends after four rounds, where plain rounds are still far away, and once emptied it does what plain rounds do.
- **Told, not judged:** each column's time, and the largest differences with their names.

## Inputs and dependencies
- RC-33.42 and RC-33.47 (the columns and their kernel), RC-33.60 (the refinery from crude as it stands).

## Outputs
- `crates/forl-flowsheet/src/light_column/mixing.rs`, changes in `crates/forl-flowsheet/src/light_column.rs`
- `scripts/plant/compare_runs.py`, which lays two outputs of an example side by side
- `crates/forl-flowsheet/CONTRACT.md`, `docs/delivery/bridge_plan.md`, evidence in `evidence/RC-33.61/`

## Acceptance Criteria
- [ ] Judgments 1 to 4 are carried out as written, and a failure is reported as a failure.
- [ ] The end of a column is still decided by a plain round through its own balances.
- [ ] No limit in a test and no refusal code changed.
- [ ] `CONTRACT.md` says how a column comes to its end, and names the method's source.

## Gates, statistics and kill criteria
None. This bead holds no §66 gate key and decides no kill. It never asserts a current qualification.

## Test plan
### Unit and property tests
- `cargo test --locked -p forl-flowsheet --lib light_column`: the method on straight lines, and after it has been emptied.
- `cargo test --locked -p forl-flowsheet --test light_column --test light_column_second --test light_column_reformer --test reformer_drum --test crude_refinery`: every column with its unchanged limits.
### End-to-end scripts
- `scripts/e2e/rc_33_light_column.sh`, `scripts/e2e/rc_33_light_column_second.sh` and `scripts/e2e/rc_33_light_column_reformer.sh`, unchanged.
### Diagnostic logging
- One JSON line per comparison with `ts`, `quantity`, `old`, `new`, `gap` and `ok`.

## Failure modes and edge cases
- A mixed start can lie where the equation of state knows one phase only. It must be dropped, not refused.
- Two solutions: the shorter way could end at another one than the plain way. Judgment 1 would show it for the refinery's columns, and the tests for the measured ones. For any other column nobody knows.
- The last digits of receipts, state files and example outputs change. Readers that compare bytes must be told.
- Rounding differs between processors, so the number of rounds may too.
