# RC-28: every digest covers its record, and both architectures play the same season

Code: `850b8010` (a season's digest covers its future cargoes) and `aae752ff` (every field named where the digest is made). The bead stays open:
RC-18 blocks it, and RC-18 waits for RC-03.2.

| Criterion | Where it is shown |
|---|---|
| RC-12.2's model fitted again after RC-18; the speed table on an x86-64 worker; the new interval holds there, or a separate model | "The model" below; `x86-64-model/runs.md`; `evidence/RC-18.7/run-1` to `run-3` for aarch64 |
| Every one-field change changes the digest, each listed field in at least 20 states; the number of fields | "Fields" below; the test programs `rc_28_binding` of five crates and `rc_28_linefill` of forl-tankage |
| A full season gives identical outputs and digests on both architectures | "Seasons" below; `seasons/`; `scripts/e2e/rc_28_two_hosts.sh` |
| Speed before and after RC-18 on both hosts | "Speed" below; `x86-64-speed/before-after.md` |

## A defect that this found

Until these commits a season's digest left out what its next cargo or outage brings. Two seasons whose cargo at sea differed only in size opened with
the same digest. Such an event now has to say what it holds (`HistoryEntry`), and the host takes that into the digest itself. Digests of
seasons changed with this on purpose. No amount changed, and no digest that README or a test pins.

## Fields

Each test takes a record apart completely, so a new field does not compile until it stands in the test. It changes one fact after the other and asks for
a different digest. Each kind of fact is changed in at least 20 random plans, which the tests assert.

| Record | Kinds of facts | Changes tried |
|---|---|---|
| Tank farm with lots, blends and releases | 32 | 10,451 |
| Line with its fill | 28 | 4,560 |
| Event queue | 9 | 1,580 |
| Observation timeline | 24 | 3,357 |
| Book of standing orders | 21 | 3,500 |
| Opening of a season | 69 | 1,380 |

- `tests/`: the record of each test program on x86-64 at `f179844d`.
- 183 kinds of facts in all. What a digest leaves out on purpose stands with its reason in the `CONTRACT.md` of each crate.
- `faults.txt`: 13 planted faults, each of which leaves one fact out or forgets to renew a kept digest. All 13 are noticed.
- Not covered by a test of this kind: the digest writers of `forl-stream`, `forl-basis` and `forl-balance`, and in other crates those of
  `forl-clock/src/order.rs`, `rate.rs` and `schedule.rs`, and `forl-world/src/settlement/identity.rs`.

## Seasons

`scripts/e2e/rc_28_two_hosts.sh` plays the made-up month by a script and by the planner, returns to 24 saved points of it, makes two season cards of
twenty months with all five casts, and plays 16 random and 4 planned seasons of 120 days. On x86-64 Linux and on aarch64 macOS all seven files are
the same bytes, both at `f179844d`. The sums stand in `seasons/`. The endurance program prints one line a month with milliseconds; those lines are left out.

The first comparison said "different", because the script then still compared those lines. Every other line was the same.

## Speed

Three fixed plants, one settled hour, one core. `middle` and `large` have the full width of cuts, three units and up to 60 tanks. Refinery-years per core-hour:

| Plant, month 1 | aarch64 before RC-18 | aarch64 after RC-18.4 | x86-64 before | x86-64 after |
|---|---|---|---|---|
| small | 1,458 | not timed again | 493, 491, 475 | 1,289, 1,256, 1,259 |
| middle | 22 | not timed again | 8, 8, 5 | 571, 572, 549 |
| large | 19 | 263 | 7, 7, 7 | 200, 192, 195 |

aarch64 is an Apple M4 without other work (`evidence/RC-12.1/table.md`, `evidence/RC-18.4/NOTES.md`). x86-64 is a Threadripper PRO 5995WX beside other
people's builds, with a load of 42 to 59 of 128 threads and its clock near 2.2 GHz. Its rates are therefore no reading of what that
processor can do. Before and after ran in turn, so their ratio is fair: 2.6 times for the small plant, 71 for the middle one and 28 for the large one.

The generated plant of G-SP-03a's size (180 components, 6 units at L1, 60 tanks), refinery-years per core-hour over three runs each:

| Units at L0, month 1 | aarch64 before RC-18.6 | aarch64 now | x86-64 now |
|---|---|---|---|
| 14 | 58.5, 58.4, 58.4 | 143.7, 143.7, 143.9 | 42.3, 43.4, 43.1 |
| 31 | 35.2, 35.2, 35.3 | 89.9, 87.7, 89.5 | 27.9, 28.3, 27.4 |

**With 31 units the loaded x86-64 host stands below 30, where BET-02 falls.** The reading that counts for the bet is BD-094's, on a host of
its choice. This one says that the choice of the host matters by a factor of three, and that the host has to be idle.

## The model

- The model fitted on aarch64 does not hold on x86-64, where an hour takes 3.3 times as long. So x86-64 gets its own.
- **Sum of work**, fitted there three times to 30 designed plants: 14 of 15 checks on larger plants lie inside the 90% interval, which is a factor of
  1.13, 1.04 and 1.06 either way. The predictions miss by 7% at most. By the bead's rule the model holds in two of the three runs and is
  rejected in one.
- **Product of powers**: rejected in all three runs, as on aarch64.
- For a checkpoint both models hold, but for one plant in one run of the second. It costs 0.3% to 0.6% of an hour.

## Not claimed

- These are synthetic plants. What they lack is listed in `evidence/RC-12.2/NOTES.md`.
- No reader outside this session has checked these notes.
