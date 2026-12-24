# Schedulers, checkpoints, wakes and rounds in the workspace (RC-13.3)

Read at `0ada1d8f`. A caller is a file outside the module that uses it. Line counts are of source files without their tests.

| Question | Answer |
|---|---|
| Are there two schedulers? | No. `forl_world::scheduling` keeps its events in `forl_clock::EventQueue` |
| Are there two checkpoints of a world? | No. The runner's `Snapshot` is a handle to the one that `forl_world::scheduling` makes |
| Are there two wake books? | No. Three layers, one on top of the other |
| Is anything there twice? | Yes: the round, in which every seat that woke answers. The runner has one, and `commands/rounds.rs` with `decisions/rounds.rs` has another |

## 1. Schedulers

| Copy | Where | Who calls it | Order at one instant |
|---|---|---|---|
| `EventQueue` | `crates/forl-clock/src/queue.rs` | `forl_world::scheduling` and its checkpoint. No other crate | Class, then role, seat and place for wakes and moves, then the id |
| `OperationalSimulation` | `crates/forl-world/src/scheduling.rs` | The runner's host, ten examples and the tests of `forl-world` | The queue's. It adds physics between two instants, and takes a whole instant back when an event fails |
| `SupplySchedule` | `crates/forl-flowsheet/src/hydroprocessing/schedule.rs` | One example | None: it searches a menu of charges for a feasible sequence. It has the word and not the thing |

`forl-world/rc_13_order::both_schedulers_run_one_instant_in_the_plans_order` gives 19 events of all ten classes at one instant to both, in 38 orders of arrival.
Both run them in the order that §25.4 of the plan asks for.

**Recommendation:** nothing to merge. BD-060 owns the queue and BD-149.2 the loop around it.

## 2. Checkpoints

| Copy | Where | Who calls it | What it holds |
|---|---|---|---|
| `OperationalSnapshot` | `crates/forl-world/src/scheduling/checkpoint.rs`, 180 lines | The runner, the examples `checkpoint_dispatch`, `plant_grid` and `provisional_endurance`, and ten test files | State, driver, queue, clocks and the history's head, in memory. It refuses a world of another lineage |
| `Snapshot` | `crates/forl-gym-contract/src/contract.rs`; made in `crates/forl-world/src/provisional.rs` | Whoever holds a `WorldRunner` | A digest that opens the runner's own `OperationalSnapshot`. Another runner cannot open it |
| `PhysicalSnapshot` | `crates/forl-world/src/scheduling/effect.rs` | `decisions.rs`, `orders/` and `scheduling/` in the same crate | Digests of the state before an event, to see whether a driver told the truth about its effect. Nothing can be restored from it |
| `EnvelopeSnapshot` | `crates/forl-flowsheet/src/sequence/envelope_transition.rs` | The same crate | The limits of a plant before and after a change. Nothing can be restored from it |
| `Checkpoint` | `crates/forl-store/src/mmr.rs` | `forl-store` alone | The head of the stored log. It is about records and not about a world |
| `Checkpoint` | `crates/forl-flowsheet/src/hydroprocessing/schedule.rs`, private | The search in the same file | Where the search goes back to when a choice fails |

**Recommendation:** keep the first two as they are. A checkpoint that outlives the process is BD-283's work, and it should write `OperationalSnapshot` out and not start a third one.
The names of the other four can stay, because each is in its own crate or module and none claims to restore a world.
The tests of `forl-world` each have a small `Checkpoint` of their own to compare a world before and after. Those are test helpers.

## 3. Wakes

| Layer | Where | Who calls it | What it does |
|---|---|---|---|
| `NativeWakeRuntime` | `crates/forl-world/src/wakes.rs`, 639 lines | The runner's host, three examples | Decides when a seat wakes and why, and joins causes of one instant |
| `issue_wake`, `ActorWake` | `crates/forl-world/src/commands.rs`, `commands/paging.rs` | The runner's host, examples | Freezes what the seat may read at that instant, and hands it over in pages |
| `WakeMessage`, `SeatPort` | `crates/forl-world/src/provisional/port.rs` | Actors, through the runner | The same with what became of the last moves, as values that borrow nothing from the world |

**Recommendation:** nothing to merge. The runner's host asks the first layer who wakes, freezes the view with the second, and hands the third to the actor.

## 4. Rounds: the duplicate

| | The runner | The cohort |
|---|---|---|
| Where | `Runner::ports` and `Runner::answer` in `crates/forl-world/src/provisional.rs` | `commands/rounds.rs`, `commands/rounds/recovery.rs`, `decisions/rounds.rs`: 919 lines |
| Who calls it | The casts of the season, the planner, the twins, the cheats, the endurance program | `examples/concurrent_dispatch.rs`, and the tests `concurrent_dispatch` and `recovered_dispatch` |
| Order of moves | Role, seat, place in the batch | The same |
| How they are run | One move after the other, each admitted by itself | All in one transaction. One bad batch keeps the whole round out |
| A refused move | The moves before it stand, as §34.7 of the plan asks | The same for refusals of the plant; a batch that is not well formed stops all |
| Two seats want the same | The second hears 702 and whose move won | The same |
| A seat that does not answer | A port that comes back empty abstains. One that does not come back holds the round up | The round ends after a time limit and at most two repeated deliveries, and the seat has abstained |

The plan names the runner (`WorldRunner` and `ActorPort`, BD-140 and BD-149.2). Only the last line is something that it lacks.

**Recommendation:** keep the runner's round. Give it the time limit and the repeated delivery, then drop the cohort with its example and its tests. That also gives `forl-world` room: it has
10,842 of its 11,000 lines. The bead for it is RC-13.4.
