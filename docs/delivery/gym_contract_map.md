# From the gym contract to the native world

For RC-09.2 (`ProvisionalRunner`) and RC-09.3 (the actor port). Written 2026-12-22 against `crates/forl-gym-contract` and
`crates/forl-world` at commit `2413ba0`. `scripts/e2e/rc_09_contract_map.sh` compares the rows with the public items of the
contract and fails when one is missing or has gone. Delete this file when BD-149.2 replaces `ProvisionalRunner`.

Verdicts: **exact** (the same type or meaning), **convertible** (a function without loss, or with a named refusal),
**unavailable** (the world has nothing for it yet; the runner refuses 902 `input_schema_unsupported`), **conflict** (the two
sides cannot both be right; a proposal follows).

## Two findings first

### Two methods share a name and mean different things

`WorldRunner::apply_checked` and `ActorPort::apply_checked` have the same signature. The plan gives them different meanings
(§25.3): the runner's is "called only in Class 9", so its receipt says the move **was applied**. The port's move "is queued for
Class 9, never applied on arrival", so its receipt can only say the move **was accepted into the queue**. The world has both
moments already, with a digest for each: `QueuedDecision::request_digest` at admission and `DecisionOutcome::digest` after
Class 9.

Settled here, without changing a type: the port returns a digest of the seat and its move, the runner returns a digest over the submitted move and
its outcome, and the actor reads the outcome at its next wake. The two digests carry different schema tags, so one can never pass for the other. Proposal
P1 makes the difference visible in the type.

### The runner takes one move, the world takes a round

`SeatAgent::wake` returns a `MoveBatch`, and no method of the contract accepts one: `WorldRunner::apply_checked` takes a single
move and answers at once. The world does the opposite. `DecisionCoordinator` admits one whole batch for each seat, and `execute`
stops with `OutstandingWake` until every waking seat has sent its batch. Called move by move, the second move of a seat is
refused as `WakeAlreadySubmitted`, and with two seats awake no move can run until both have sent one.

Both sides protect the same rule: the order of arrival must not count. The contract does it by letting only the trusted harness
call, in canonical order. The world does it by waiting for everybody. W1 below adds the contract's way to the world: one new
admission method that takes a single move and refuses it if it sorts before one already applied. The check for that
(`BeforeAppliedOrder`) and the frozen snapshots exist, so a later seat still sees nothing of an earlier seat's move.

## Rows

| Item | Verdict | Native side | What the runner does |
|---|---|---|---|
| `WorldRunner::open` | convertible | `OperationalSimulation::new`, then `begin_physical_accounting` | Builds the one synthetic season it knows. Accounting starts at open, because the world does not backfill a period |
| `WorldRunner::open.season` | unavailable | None: the world has no season catalogue | Accepts the synthetic season's own id and refuses 902 for every other. BD-149 and BD-159 bring the catalogue |
| `WorldRunner::open.branch` | convertible | `OperationalSimulation::fork`, one per branch | Branch 0 is the opened run. Another number is a fork of it, made on demand |
| `WorldRunner::snapshot` | conflict | `OperationalSimulation::snapshot` gives an owned value and no bytes, on purpose: a generic driver may hold sealed data | See P2. The runner keeps the snapshot and returns its 32-byte digest as the bytes |
| `WorldRunner::restore` | conflict | `restore` returns `SnapshotError` (another lineage, a changed state, cursors apart) | See P3. The method returns nothing, so today the runner can only leave the world as it was and refuse the next call |
| `WorldRunner::restore.s` | convertible | `OperationalSnapshot::digest` | Looks the digest up among the snapshots it holds |
| `WorldRunner::advance_until` | convertible | `OperationalSimulation::advance_until` | The world drains whole boundaries. A halt keeps the boundaries before it, and the refusal's text gives the time reached |
| `WorldRunner::advance_until.t` | exact | `SimTimeNs`, inclusive on both sides | Passes it on. A time before now refuses 702, as the world's decisions do for `TimeBeforeCursor` |
| `WorldRunner::advance_until.budget` | convertible | `WorkMeter`, plus `AdvanceBudget { max_boundaries, max_events }` | One meter with the units. Each boundary and event charges at least one unit, so the units bound both counts. See R1 for the refusal |
| `WorldRunner::advance_to_next_wake` | convertible | `advance_to_wake_boundary`, with a horizon | The horizon is the season's end. Without a wake before it, the set is empty and `t` is the end |
| `WorldRunner::advance_to_next_wake.budget` | convertible | As above | As above |
| `WorldRunner::apply_checked` | conflict | `NativeCommandRuntime::queue_batch` or `queue_round`, `admit_input`, then Class 9 in `NativeCommandRuntime::execute` | See the second finding and W1. Each call admits one move and runs Class 9 for it at the same instant |
| `WorldRunner::apply_checked.seat` | exact | `SeatId` | Passes it on. An unregistered seat refuses 702 (`UnknownSeat`) |
| `WorldRunner::apply_checked.mv` | convertible | `NativeCommand<A>` | By kind, below |
| `WorldRunner::close_period` | conflict | `OperationalState::close_physical_period`: material, mass and process energy, but no money | See P4 |
| `WorldRunner::close_period.period` | convertible | `ReferenceKind`: letters, digits, `.`, `_`, `-`, at most 128 | An id with `/` or `:`, which `PeriodId` allows, refuses 902. It is never rewritten |
| `WorldRunner::close_period.key` | conflict | `PhysicalCloseOperation::expected_head` | See P5 |
| `WorldRunner::balances` | convertible | `SequenceTotals` and the open period's `PhysicalPeriodMaterial` | Always available, so the missing error type does no harm |
| `BalanceReport::receipt` | convertible | A digest over both, new tag `forl.provisional-runner.balances.v1` | A digest cannot show a residual. RC-09.2's test reads the residuals from the world itself |
| `StepReport::t` | exact | `AdvanceReport::reached` | Copies it |
| `StepReport::work` | exact | The units taken from the meter | Copies it. Work in a boundary that was rolled back counts too |
| `WakeSet::t` | exact | `WakeAdvanceStop::Wake { at }` | Copies it |
| `WakeSet::seats` | convertible | The Class-8 events of the accepted boundary | Keeps the world's order, which is role, then seat. The set does not say why a seat woke; everything its standing orders have told it since its last answer is in `Host::notices` |
| `MoveReceipt::move_id` | exact | `MoveIdentity::index` | Copies it. With W1 it counts the seat's moves since its wake |
| `MoveReceipt::receipt` | convertible | `DecisionOutcome::digest`; at the port, `QueuedDecision::request_digest` | See the finding above |
| `Snapshot::bytes` | conflict | None | See P2 |
| `PeriodClose::period` | exact | `PhysicalPeriodReceipt::period_id` | Copies the id the caller gave |
| `PeriodClose::t` | exact | `PhysicalPeriodReceipt::end` | Copies it |
| `PeriodClose::cash_pv` | unavailable | None: no prices, no cash ledger | See P4 |
| `PeriodClose::mark_pv` | unavailable | None: `forl-marks` does not exist yet | See P4 |
| `PeriodClose::telescoped` | unavailable | None | See P4 |
| `PeriodClose::marks` | unavailable | None | See P4 |
| `PeriodClose::witness` | convertible | `PhysicalPeriodReceipt::previous`, `opening_state` and `closing_state` | A digest over the three. It proves that periods join up, not that money telescopes, so its tag says `physical` |
| `PeriodClose::receipt` | exact | `PhysicalPeriodReceipt::digest` | Copies it |
| `ActorPort::observe` | conflict | `SeatPort::observe`, from the `ActorSnapshot` that the wake froze | See P6. The channels are the same type |
| `ActorPort::observe.seat` | exact | `SeatId` | A seat without the channel's access class refuses 703 |
| `ActorPort::observe.at` | exact | `AsOf` with both cutoffs at `at` | A time after the wake refuses 510. An earlier one refuses 702: a port answers for its own wake only |
| `ActorPort::apply_checked` | convertible | `SeatPort::apply_checked` | Queues in the port and returns a digest of the seat and the move. See the finding above |
| `ActorPort::apply_checked.seat` | exact | `SeatId` | The port belongs to one seat and refuses another with 703 |
| `ActorPort::apply_checked.mv` | convertible | `NativeCommand<A>` | By kind, below |
| `ChannelValue::state` | exact | The same type | Nothing to do |
| `ChannelValue::stamp` | exact | The same type | Nothing to do |
| `AgentMove::Decide` | convertible | `NativeCommand::Direct(A)` through a `DecisionAdapter` | The runner keeps a short table from `verb` to a native command. A verb that is not in it refuses 902 |
| `AgentMove::Order` | exact | `NativeCommand::Order(StandingOrderOp)`, the same type | Passes on install, replace and revoke. The contract does not say how often a rule runs; the season's opening gives each scope a clock, and the rule runs at its every tick. Cost is limited by the order's own `cost_bound` alone. A seat that wakes only for a notice cannot send one: 702 |
| `AgentMove::Purchase` | unavailable | None: no information market | Refuses 902. BD-339 owns the content |
| `AgentMove::Handoff` | unavailable | None: no inbox between seats | Refuses 902 |
| `AgentMove::HandoffReply` | unavailable | None | Refuses 902 |
| `AgentMove::ModelUpdate` | unavailable | None: no planner model in the world | Refuses 902. BD-147 owns the content |
| `AgentMove::Abstain` | convertible | `NativeCommand::Abstain` | Applies it as a move that changes nothing |
| `AgentMove::Abstain.reason` | convertible | None: the native command has no reason | The runner puts it into the submitted move's digest, so the receipt covers it |
| `AgentMove::Abstain.wake_on` | convertible | `NativeWakeRuntime::request_clock`, for declared clocks | `Clock` is honoured. It refuses 710 when the seat has no wakes left and 702 when the clock does not tick again before the season ends. The other eleven triggers refuse 902 |
| `DecisionCardLite::id` | convertible | Part of the submitted move's digest | `Host::moves` keeps the whole card. This holds for every "Recorded" below |
| `DecisionCardLite::seat` | convertible | `MoveIdentity::seat` | Must equal the calling seat, else 703 |
| `DecisionCardLite::as_of` | convertible | `WakeContext::at` | Must equal the wake's time, else 702 |
| `DecisionCardLite::class` | convertible | Part of the submitted move's digest | Recorded and not judged: the world grants no authority |
| `DecisionCardLite::verb` | convertible | The variant of the native command | Looked up in the table |
| `DecisionCardLite::args` | convertible | The fields of the native command | Decoded for the verb. Bytes that do not decode refuse 902 |
| `DecisionCardLite::alternatives` | convertible | Part of the submitted move's digest | Recorded |
| `DecisionCardLite::slots` | convertible | Part of the submitted move's digest | Recorded. Scoring forecasts is BD-159's work |
| `DecisionCardLite::flip_conditions` | convertible | Part of the submitted move's digest | Recorded and never evaluated |
| `DecisionCardLite::authority` | convertible | Part of the submitted move's digest | Recorded. The world never reads it as a grant |
| `DecisionCardLite::cites` | conflict | `ObservationCitation { channel, key, digest }`, checked again in Class 9 | See P6 |
| `SeatAgent::wake` | convertible | `WakeMessage` | The host calls it. The world never calls an agent. The contract has no place for the answers to the last moves nor for the notices of standing orders. See P8 |
| `SeatAgent::wake.seat` | exact | `ActorWake::seat` | Copies it |
| `SeatAgent::wake.delta` | exact | `ObservationPage::delta`, the same type | Hands over the first page |
| `SeatAgent::wake.port` | conflict | None | See P7 |
| `MoveBatch::new` | exact | `DecisionCoordinator` refuses an empty batch and one over the cap: 702, `move_batch_over_cap` | The same two rules, so a batch that builds is also admitted |
| `MoveBatch::moves` | exact | `DecisionBatch` | In order. The index becomes the move's id |
| `MoveBatch::wake_on` | convertible | As `Abstain.wake_on` | As above |

Units and time agree everywhere: amounts reach an actor only as `Rational` channel values, and both sides use `SimTimeNs` from the
season's start. No digest is computed on both sides, except those of `StandingOrderOp` and `ObsDelta`, which are the same code.

## What changes in the world

| | Change | Cost in the world; the contract stays as it is |
|---|---|---|
| W1 | `DecisionCoordinator::queue_move`: admit the next move of an issued wake. The caller is the trusted harness and calls in canonical order (role, seat, index). A move that sorts before one already applied is refused, and so is one over the seat's cap. A wake left without a move still blocks the next one, so an idle seat must abstain | One method, its forwarding in `NativeCommandRuntime`, and a second condition in `execute`. `queue_batch` and `queue_round` stay as they are. Test: a round sent whole and the same round sent move by move give the same outcomes and the same stock |

## Proposals for the contract

None of these blocks RC-09.2. Each names what the runner does until the contract changes. All are open with BD-140, which has no
assignee.

| | Change to the contract | Cost there | Cost in the world | Until then |
|---|---|---|---|---|
| P1 | Give the port's method its own return type, `QueueReceipt { move_id, request: Digest32 }`, and rename it `submit` | One type and one signature; the plan's §34.7 names the method | None | Different digests, as above |
| P2 | Say in the text of `Snapshot` that the bytes may be a handle that only the same runner can open | A comment | None. Real bytes need a durable format for the world, which `OPEN-OWN-18` holds back | The 32-byte digest |
| P3 | `restore` returns `Result<(), Box<Refusal>>`, like the methods beside it | One signature | None: `SnapshotError` exists | The runner remembers the failure. Until a good restore every call that can refuse does so with 902, `snapshot` returns an empty handle and `balances` the digest of nothing |
| P4 | The three money fields and `marks` become one field, `valuation: Option<Valuation>` | Four fields move into a struct; BD-159 and the marks beads read it | None | `close_period` refuses 902 and names the missing prices. The physical closes run on the season's own calendar and are read through `Host::closes` |
| P5 | Define `CloseKey`: the digest of the head that the caller expects to close on | A comment; the plan has no definition | None: that check exists | `close_period` refuses before it reads the key |
| P6 | `observe` returns `ActorSnapshot`, which this crate already has; `cites` becomes `Vec<ObservationCitation>` | One signature and one field. `ObsRef` is a plain token that nothing defines | None | The runner gives each delivered observation the token `<channel>:<sample>:<revision>` and looks it up in the wake's snapshot. An unknown token refuses 510 |
| P7 | `wake` needs no port that can move: pass `&dyn` of a trait with `observe` only | One small trait | None | `&dyn ActorPort` cannot call `apply_checked`, which needs `&mut`. The type already prevents it, by accident |
| P8 | `wake` also hands over what became of the seat's last moves and what its standing orders have told it, for example as one `inbox` | One type and one parameter | None: `WakeMessage` holds both | An adapter reads them from `SeatPort::message` |

## Refusals the runner needs

| | Code | Raised by | State |
|---|---|---|---|
| R1 | 903 `work_budget_exhausted` | `forl-runtime`, `forl-wire`, `forl-warrantd`, `forl-flowsheet` | `forl-world` is not registered. The plan's loop returns it from the runner (§25.3). `forl-flowsheet` raises it for work inside an interval; a stop between two boundaries has no raiser of its own, so the runner passes on `RunError::Stopped`'s code. **Open for the owner**, in `docs/owner/wk0_rulings.md` |
| R2 | 510 `lookahead_violation`, subcase `observation` | `forl-observe`, `forl-world` | Good. The runner refuses a token that was not delivered in its own name; `check_citation` in `forl-observe` checks the others again in Class 9 |
| R3 | 702, 703, 704, 710 | `forl-world` among others | Good |
| R4 | 902 `input_schema_unsupported` | `forl-world` among others | Good. It covers every "unavailable" row |
| R5 | 711 `standing_order_without_trigger_or_expiry` | `forl-gym`, `forl-arena` | Good: the contract's `AdmissionError::refusal` names `forl-gym` as the raiser, and the runner passes it on in that name |

## Count

69 public items: 19 exact, 32 convertible, 9 unavailable, 9 in conflict. RC-09.1 asks to stop and see the owner if more than a
third are conflicts, and an eighth are. The script counts again.
