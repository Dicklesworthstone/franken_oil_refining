# Reality check and bridge plan

This is the one bridge-plan document. Revise it in place; do not start another. It records what the code does, measured by
running it, against what the plan and README promise, and the work that closes the difference. The work itself lives in the
tracker (`br`), under the epic with external ref `RC`.

**Measured 2026-12-22 at commit `63608f2`** on a clean clone, native aarch64 build host. x86-64 was tried twice and refused by
`rch`: no free worker. This was a self-check, not an independent verification.

Contents: 1 Verdict · 2 What was measured · 3 Vision checklist · 4 Gap analysis · 5 Bridge plan, gap by gap · 6 Order and
dependencies · 7 Verification plan · 8 What each revision changed · 9 What only the owner can do · 10 How to tell that it worked

## 1. Verdict

**The code does not yet deliver the vision, and finishing every bead that was open before this check would deliver it only in
part.** What exists is real: broad, exact, tested refinery physics and planning, with no hidden stubs. What the project
promises, a company run by agents and scored against sealed truth, does not exist in any form.

| Question | Answer |
|---|---|
| What works? | Exact mass, element and energy accounting; a broad set of synthetic unit models; tanks, linefill and blending; exact planning with an independent checker; an event-driven plant that agents could act on; rights and evidence types; frozen forecasts; half of the archive. Since the check: two unit cards rest on published data and were compared with working plants (G21) |
| What does not? | `main` does not compile as a workspace. There is no `forl` command, gym, sealed truth, money, ledger, crosswalk, market, scoring or release. No result has met a real measurement |
| What blocks it? | Four owner decisions. Three stand at the root of every chain to the first season: the rulings in RC-08, the archive stores (BD-002) and the line budget (BD-027). The fourth, the build orchestrator (BD-026), sits a little further on. After that, a chain of 32 beads with almost no slack |
| Would the open beads close the gap? | They cover the features. They did not cover keeping `main` true, scoring the forecasts in time, moving the path, integrating early, or the cost of evidence. The `RC` beads now do |

By the plan's own definition (§0.2, eight conditions) **no capability is implemented yet**.

## 2. What was measured

### 2.1 Checks

| Check | Result |
|---|---|
| `cargo check --workspace --all-targets --locked` | **Fails.** E0283 at `crates/forl-world/examples/linefill_dispatch.rs:344`, in `main` since `4dc6365` (2026-12-06). It stops example `linefill_dispatch` and tests `scheduled_linefill` and `checkpoint` from building. Every library builds |
| Rust tests that do build | 298 binaries. 2,427 pass and 10 fail, one in each of 10 binaries. None is ignored. Doctests pass |
| `xtask lint all --gate G-WS-01` | **Exit 5.** It was green at WK0. `forl-opt` and `forl-plan` have no `CONTRACT.md`, so L-9 cannot run |
| `xtask lint refusals` | Exit 8: 25 unregistered raiser sites added since 2026-12-04 (0 at `b659a88`) |
| `xtask loc` | Exit 8: `forl-registry` 111% and `xtask` 102% of plan with no `BUDGET-AMEND`; ceremony share 17.2% against a 15% cap |
| `cargo clippy -D warnings`, `cargo fmt --check` | Both fail: at least 4 clippy errors in 3 crates; 7,920 rustfmt hunks, 75% of them in `forl-world` and `forl-flowsheet` |
| README example commands | 117 distinct. 97 exit 0, 16 end in a typed refusal, 4 cannot build. The printed numbers that were checked match README. 23 outputs, from 10 programs, do not state their lane |
| Python suites | 68 files. All pass except 6 that need `/dev/shm` (Linux only) and 2 that need the operator's archive |
| Stub audit | No `todo!`, `unimplemented!` or ignored test in any crate. One declared stub: the dev signer's presence ceremony (BD-083, by design) |
| Speed, release build, one core | About 280 µs per settled hour on a toy plant (3 process units, 4 tanks, L0): about 1,400 refinery-years per core-hour. An upper bound: the content store, forks and claim expansion that the official gate G-SP-03a times do not exist here yet |
| Speed at the target's size, scratch copy | 56 idle tanks of 180 components beside the toy's four: 18.3 ms per settled hour, **23 refinery-years per core-hour. The target is 300. Under 30, after one round of optimising, the plan's fallback opens (BD-095).** Remembering one digest per stream gave 289, or 244 with a year of daily releases, with every compared digest unchanged. Repeats the same day stayed within 6%. With 180 components in the working streams too it would be about 170 (estimate). All of these are upper bounds |
| Profile of that run (2,238 samples) | BLAKE3 42%, allocation and copying 40%, physics and accounting 7%. **76% of the time is under a digest, codec or hash frame** |
| Digest work, counted over 4,300 steps | 361 digests and 77,516 hashed bytes per step. **81% of the digests and 68% of the bytes repeat one already computed in that run.** Two runs gave identical counts |
| Shipped reality | The repository is public. It has no release, tag or binary. A visitor who runs `cargo test --workspace` gets a compile error |

Three of the ten failing tests fail on behaviour. Each is younger than the rule it contradicts, so **none has ever passed**:
they were committed without being run (RC-01 gives the arithmetic).

### 2.2 The plan's eight conditions for "implemented"

| Condition (§0.2) | State across the workspace |
|---|---|
| 1 Lives in a registered crate, within budget and layer | 26 of 75 registered crates exist; two are over budget |
| 2 Has a contract | 24 of 26. Missing: `forl-opt`, `forl-plan` |
| 3 Numbers pinned to oracles | `ORC-nn` appears in 5 crates, 9 times. No oracle registry |
| 4 Every covering gate is live in both directions | 1 of 252 gates has recorded runs (G-WS-01), and it is red now |
| 5 A green row in `forl-claims.json` | The file does not exist (BD-086) |
| 6 Emits typed claims with a lane | `forl-claim` exists and 6 crates use it. The example outputs print a lane line at best |
| 7 Deterministic under the lab runtime | Only `forl-runtime` tests use `LabRuntime` |
| 8 Reachable through the `forl` CLI | No `forl` binary exists (BD-101) |

### 2.3 What is built but not connected

`forl-opt` is used only by examples and tests of `forl-flowsheet`; `forl-world` never calls a planner. Nothing uses
`forl-warrant`, `forl-signer`, `forl-ingest` or `forl-emissions` outside their own crate and tests. `forl-runtime` serves only
`forl-store`, while `forl-world` has its own scheduler. No type implements `WorldRunner`, `ActorPort` or `SeatAgent`.

### 2.4 The plan and its graph

| Measure | Value |
|---|---|
| Plan beads | 634: 20 closed, 565 open, 26 in progress, 23 deferred. Last close 2026-12-04T02:26Z |
| Commits since 2026-12-04 06:20 | 209 non-merge, of which 192 name no bead |
| Longest open chain to | first CLI slice 16 · first season runner 32 · first claim 47 · M1 exit 61 · M6 exit 107 |
| Shape of the season chain | Long and thin: on 31 of 32 levels exactly one bead has no slack, so any delay to it delays the end. 89 beads over 32 levels leave work for 2.8 agents on average |
| Same chains, counting only beads whose crate does not exist yet | CLI 4 · season runner 14 · first claim 29 · M1 exit 43. A lower bound: a crate that exists is not a bead that is done |
| Open roots of the season chain | BD-002, BD-027 and RC-08. All three wait on the owner |

### 2.5 Four assumptions of this plan, tested

The fifth ambition round tested what the first four had assumed. Each rule was fixed before measuring. **All four assumptions
failed**, and the plan changed.

| Assumption | Change the plan if | Measured | What changed |
|---|---|---|---|
| The exact solver can plan a month and prove one ceiling for it | It overflows, refuses or takes over 1 s | 5 days take 9 ms and 10 days 67 ms. At 30 days 9 of 20 cases overflow, and the rest take 1.6 s; 35 days are refused. A proved ceiling needs yield limits, which make the problem bigger: 10 days then take 0.23 s and 15 are refused | New RC-32: plan 5 days ahead, prove the ceiling in blocks of 10 days |
| The toy's speed says something about a full plant | 60 tanks bring it under 300, or a year of history costs under 5% | 379 with 60 tanks alone, 23 with 180 components as well. A year of daily releases makes the toy's step 1.9 times slower | New RC-18.5, first in line. RC-18.4 stays |
| The push gate fits in 3 minutes | Over 10% of past code commits would not fit | 72% of 309 would not. Four of 298 test programs cause it | RC-03.1 tests an optimised build with all checks on, and lets one program finish after the push. In the model 92% then fit, with a median of 67 s. The margin is thin: 30 s more for each commit gives 86% |
| The tests of the exact accounting notice errors | Over 10% of planted faults survive | 8 of 42 survive (19%; exact 95% interval 8.6% to 34%), and `forl-unitops`, run afterwards, catches none of the eight. RC-17 then planted 300 faults: the tests missed 64 of the 285 that matter (22.5%, at most 26.9%) | RC-17 started from these eight and classed digest bytes apart. 63 of its 64 have a test now |

The fault test also showed that no digest is pinned in any crate from `forl-stream` up to `forl-world`. "No golden digest
changes" would therefore have proved nothing for RC-18. RC-12.1 now writes a list of every distinct digest of a fixed run, and
no speed step may lose one. The run includes an outage, a withdrawal and a draw without a specification, or it would miss the
very faults that survived.

Limits of these readings: one aarch64 host, scratch copies of `63608f2`, a synthetic plant. The planning shares in RC-32 come
from a floating-point solver on the same model, the times and overflows from the exact one. The gate replay uses today's test
times for every commit, leaves out the lints, and estimates the rebuild time for 20 of 27 crates.

## 3. Vision checklist

Status: WORKING, PARTIAL, NOT_STARTED, UNPROVEN, REGRESSED. The number after a bead is the length of its longest open chain,
itself included. "Closes?" asks whether finishing the listed beads would meet the goal. Source lines are in
`planning/plan_parts/01_part0_partI.md`. Which beads and gates stand behind each row is now kept in `registries/goals.toml`, and
`xtask lint goals --table` prints how far each has come. The column below is older, and an opinion.

### 3.1 Goals (L999–1011)

| Goal, and the test for it | Priority | Status | Evidence today | Deciding beads | Closes? |
|---|---|---|---|---|---|
| GOAL-01 Every domain has typed decisions, data and a gate; `coverage.toml` resolves | Core | PARTIAL | Code touches 7 of 15 domains. No `coverage.toml` | BD-196.1 (17), §3.4 | Yes, late |
| GOAL-02 Every physical quantity closes in exact integers | Core | PARTIAL | Holds on every synthetic case run, including the 10⁵-step test. Fails conditions 3 to 8 | BD-058 (20), BD-061 (21) | Yes |
| GOAL-03 Sealed truth; the planner is fitted from observations | Core | PARTIAL | `forl-truth` seals one number of the refinery's month, the activity of a catalyst, and a planner learns it from the lab, no better so far than a plain rule that feels its way (RC-37). No `forl-plannermodel` | BD-142 (26), BD-147 (24), BD-151 (39) | Yes, late |
| GOAL-04 An honest gym | Core | PARTIAL | One made-up month runs behind the contract's runner and its actor port (RC-09), and its money is settled exactly (RC-10). Five casts play it on the same luck, and an unscored card ranks them (RC-11) and says how much was possible (RC-31). The planner beats one simple rule by 1.6% if prices and barges are told a week ahead (RC-11.4), and is not shown to beat it otherwise (RC-11.3). No sealed season | BD-159 (35), BD-169 (44), BD-187 (49) | Yes, very late. RC-09 to RC-11 come first |
| GOAL-05 Agents run a whole company | Core | NOT_STARTED | One planner's month is settled at made-up prices (RC-10.2). No seat decides about money; no company | BD-269.5 (94) | Yes, very late |
| GOAL-06 A staged path to a real company | Important | PARTIAL | Authority checks, single-use tokens, dev signer, all tested. No daemon, no pilot | BD-084 (17), BD-222 (22), BD-223 (25), BD-228 to 235 (deferred) | Needs the owner |
| GOAL-07 Legible to agents: CLI, MCP, TUI | Core | PARTIAL | Refusals teach and JSON types exist. An agent plays the refinery's month through three MCP tools (RC-49). No command surface | BD-101 (18), BD-200 (39), BD-202 (56) | Yes, late |
| GOAL-08 Evidence lane on every number; forecasts frozen | Core | PARTIAL | 39 registrations, two timestamps each. The 11 that fell due 2026-12-16 are scored since 2026-12-22, misses included (RC-05, RC-06); three Canadian ones wait for the regulator's file with their week, probably in January | BD-050 (16), BD-132 (38) | **Not in time.** RC-07 for a round every week |
| GOAL-09 The public record archived and used | Core, dated | PARTIAL | 5 of 10 captures complete, one designated copy | BD-013 (4), BD-072 (19), BD-193 (50) | Needs the owner |
| GOAL-10 A materials catalogue | Nice to have now | NOT_STARTED | No `forl-matdb` | BD-098 (8), BD-248.3 (67) | Yes |
| GOAL-11 Value measured, never asserted | Core | NOT_STARTED | `OwnerValue` is a name in contract types | BD-164 (38), BD-168 (43) | Yes, late |
| GOAL-12 A fidelity ladder, admitted by evidence | Important | PARTIAL | Broad L0 and L1 models, synthetic, none admitted | BD-302 (42), BD-275.4 (100) | Yes, late |
| GOAL-13 Replay and outside verification | Core | PARTIAL | Digest chains and checkpoints exist; the checkpoint test does not build. No cross-ISA run | BD-061 (21), BD-207 (22), BD-278 (105) | Yes |

### 3.2 North-Star scenarios (L1075–1091)

None can be performed today. "Parts" lists what exists towards it.

| Scenario | Status | Parts that exist | Deciding beads |
|---|---|---|---|
| NS-01 Value an opportunity crude with uncertainty | PARTIAL | `refinery_month crude` prices a parcel of Merey on the whole refinery, term by term, between two proven bounds, with a range for what its papers may miss (RC-47). `forl refinery crude` says what a barrel of her may cost at the real prices of 1983 to 2022; the market's gap between two classes of crude was foretold with that and missed on all three counts (RC-61). No freight, no real refinery | BD-191 (52), BD-192 (53) |
| NS-02 Close the month: plan against actual, by cause | PARTIAL | `refinery_month closes` splits what a month at the refinery earned from what its planner had expected, by cause (RC-39). No meters, no reconciliation | BD-181 (41), BD-307 (42), BD-177 (41) |
| NS-03 Giveaway seen, release stays human | PARTIAL | `refinery_month certify` sends the month's diesel through sampled and released tanks and says how much sulfur, and how many tons of cycle oils, the limit would still have let in (RC-43). Sulfur alone; nobody blends, and no person releases | BD-178 (44), BD-340 (45), BD-341 (41) |
| NS-04 Test an LLM agent on a declared battery | PARTIAL | `refinery_month enter` plays a declared set of months with any program and gives the difference to a declared rival with its error (RC-38). An AI agent has played one (RC-49). Nothing is signed or held back by a server | BD-168 (43), BD-343 (41), BD-215 (42) |
| NS-05 A lucky speculator does not win | PARTIAL | Each month of the refinery says how much of its money was luck, and `refinery_month enter` names whoever had more than chance gives (RC-41). No position limits, no board | BD-164 (38), BD-169 (44) |
| NS-06 Judge a maintenance deferral | NOT_STARTED | The money alone: `wash_day` says from a heat exchanger's thermometers what a wash put off costs (RC-51). No wear that can break anything | BD-260.4 (81), BD-262 (83) |
| NS-07 Turnaround scope, timing, execution | NOT_STARTED | None | BD-347 (85), BD-315 (82) |
| NS-08 Public data: archive, atlas, cards, forecasts | PARTIAL | Half the archive, one forecast round | BD-013 (4), BD-050 (16), BD-072 (19), BD-192 (53) |
| NS-09 RFS cost in every netback | PARTIAL | `forl-rulebook` has the percentages of 2025 to 2027 with their dates, the cheapest way to meet them with its proof, and the limits of a year; a month at the refinery says what its gasoline owes (RC-46). No netback uses it yet | BD-139 (15), BD-145 (28) |
| NS-10 Month-end books tied to operations | PARTIAL | `forl-ledger` journals every ship, run and sale of a month at the refinery once and closes it, each tank to the femtogram and the money to a few cents of what the month says (RC-42). Each cargo of its tested diesel has a ticket, with a title that passes at the rack, in a ledger that the books follow (BD-123.2); the other stocks have none. No accounting rules | BD-125 (26), BD-245.3 (73), BD-246 (74) |
| NS-11 Weigh a renewable-diesel conversion | NOT_STARTED | None | BD-237 (50), BD-264.4 (87), BD-269.2 (91) |
| NS-12 A whole agent-run company | NOT_STARTED | None | BD-247 (69), BD-269.5 (94) |
| NS-13 A real refiner adopts agents | NOT_STARTED | Outreach packet in progress | BD-228 to 235, deferred to the owner |
| NS-14 Specialty refiner with franchise state | NOT_STARTED | None | BD-236 (53), BD-374 (52) |
| NS-15 Prepare an MOC package; a human approves | NOT_STARTED | Human-act registry | BD-225 (23), BD-306 (37) |
| NS-16 Verify a claim offline | PARTIAL | A page of plain Python replays a month at the refinery and proves its ceiling from whole numbers, without FORL (RC-44). No signatures, no chain over a whole season | BD-207 (22), BD-279 (106) |
| NS-17 The owner asks how far each capability has come | NOT_STARTED | None | BD-196.1 (17), RC-14 |

### 3.3 Bets (L956–976)

No bet has been decided. Two have early readings.

| Bet | State | Deciding beads |
|---|---|---|
| BET-01 basis is decision-sufficient | Untested | BD-155 (32), BD-328 (52) |
| BET-02 at least 300 refinery-years per core-hour | **Early reading: 144 at the gate's size with 14 units at L0, 89 with 31, and 66 if every unit sees every cut.** Generated plants with 180 components, 60 tanks and 6 units at L1 on an idle Apple M4 (`evidence/RC-18.7/`). RC-12.2 first read 58, 35 and 26 (`evidence/RC-12.2/`). The bet falls below 30 after one round of optimising. BD-094 takes that reading, not this one | BD-094 (8), BD-097 (9), BD-153 (43), RC-12, RC-18 |
| BET-03 pairing cuts variance 20 times | Untested on a real plant. On 200 made-up months pairing cuts it 63 times (51 to 78) against a manager with a similar plan, 1.1 times against one that never moves, and not at all against one that only holds stock (0.8) | BD-175 (41), unscored reading in RC-11.2 |
| BET-04 planner gaps are learnable | Untested | BD-219 (45) |
| BET-05 gaps look industrial (1 to 3 wt%) | Untested. RC-10.2 splits a gap into five causes, on a made-up plant and with a yield error that we chose, so its size says nothing here | BD-157 (32) |
| BET-06 the cold LP is fast enough | Untested. The exact reference solver is not a candidate: about half of all small months overflow | BD-096 (8), BD-097 (9) |
| BET-07 crack-ratio coverage | Untested | BD-136 (41) |
| BET-08 public anchoring matters | Untested | BD-194 (50), BD-338 (51) |
| BET-09 the crude card predicts imports | Untested | BD-192 (53) |
| BET-10 standing orders lose little | Untested | BD-227 (43) |
| BET-11 question-first surface saves tokens | Untested | BD-204 (44) |
| BET-12 restraint can be taught | Untested | BD-203 (45) |
| BET-13 blame can be measured | Untested | BD-182 (42), BD-218 (43) |
| BET-14a, 14b real delegation is adoptable | Untested, owner | BD-234 (53), BD-272 (97) |
| BET-15 the gauntlet catches real defects | Untested. **Two real breaks have already escaped every gate**, and the tests of the exact accounting missed 22% of the faults that RC-17 planted | BD-211 (59), RC-24 |
| BET-16 exploit search beats fixed foils | Untested | BD-209 (43) |
| BET-17 agents do not recognise hindcasts | Untested | BD-256 (52) |
| BET-18 the work budget prevents drift without a stall | **Kill line crossed 2026-12-18T02:26Z**, unreported | RC-16, BD-325 (23) |
| BET-19 bottom-up physics changes a decision | Untested | BD-266 (78) |
| BET-20 an agent company beats the baseline | Untested | BD-269.5 (94) |

### 3.4 Management domains (§1.8, L711–749)

| Domain | Status | What exists | First slice still to come |
|---|---|---|---|
| 1 Crude supply | PARTIAL | Assay conversion and cutting, compatibility screen, cargo choice, all synthetic | BD-105 (20), BD-191 (52) |
| 2 Planning | PARTIAL | Exact plans with checked bounds; not tied to the plant | BD-127 (22), BD-122 (45) |
| 3 Scheduling | PARTIAL | Bounded dispatch windows, clocked cargoes | BD-123 (25), BD-263.3 (80) |
| 4 Unit operations | PARTIAL | CDU, FCC, hydrotreaters, coker, reformer, hydrogen, sulfur, utilities | BD-112 to 118 (22 to 25), BD-302 (42) |
| 5 Blending and quality | PARTIAL | Exact limits, delayed samples, corrective recipes | BD-178 (44), BD-341 (41) |
| 6 Oil movements | PARTIAL | Tanks, segregation, FIFO linefill | BD-123 (25), BD-138.3 (16) |
| 7 Commercial and trading | NOT_STARTED | Invoices as plan inputs only | BD-133 (15), BD-138 (17), BD-217 (18) |
| 8 Reliability | NOT_STARTED | None | BD-142 (26), BD-260.4 (81) |
| 9 HSE | NOT_STARTED | Authority types only | BD-146 (24), BD-306 (37) |
| 10 Energy and emissions | PARTIAL | Fuel, steam, cooling, CO₂ and SO₂ from plant state, and for each chimney of a played month (RC-45) | BD-121 (24), BD-304 (36) |
| 11 People | NOT_STARTED | Reviewer budget draft | BD-018 (1), BD-267.4 (82) |
| 12 Finance | NOT_STARTED | None | BD-125 (26), BD-243.4 (68) |
| 13 Regulation | PARTIAL | Source catalogue, and the renewable fuel obligation as dated rules (RC-46) | BD-139 (15), BD-145 (28) |
| 14 Capital | NOT_STARTED | None | BD-264.4 (87) |
| 15 The company | NOT_STARTED | None | BD-247 (69), BD-269.5 (94) |
| S1 Specialty · S2 Renewables | NOT_STARTED | None | BD-236 (53) · BD-237 (50), BD-258.2 (54) |

### 3.5 Anti-goals (L1029–1037): do the guards exist?

| Outcome to prevent | Guard today | Deciding beads |
|---|---|---|
| 01 A number that looks measured but is not | PARTIAL. Typed refusals. Each recorded output of README's examples has its lane, and a test holds that | BD-074 (22) |
| 02 A leaderboard that rewards luck | NOT_STARTED | BD-164 (38), BD-169 (44), RC-27 on the rehearsal |
| 03 A gate that passes on ceremony | PARTIAL. No gate has been attacked; ceremony share is over its cap | BD-087 (5), RC-24 |
| 04 Late work absorbs effort while M0 is red | **BLIND.** M1 crates grew while M0 stood still, and nothing reported it | BD-037 (1), RC-13, RC-16 |
| 05 Collusive prices that could be deployed | NOT_STARTED, and nothing needs it yet | BD-270.3 (92), BD-331 (deferred) |
| 06 Truth leaks to the agents | PARTIAL. 1,800 twin months of the made-up season send identical bytes (RC-09.3). No sealed truth exists yet | BD-151 (39), BD-171 (40), RC-09.3 |
| 07 A gym approval becomes real authority | PARTIAL. Distinct types and single-use tokens are tested | BD-081 (14), BD-082 (14) |
| 08 Licensed data escapes | PARTIAL. Rights labels and grants work; one rights test disputes them (RC-01) | BD-048 (13), BD-073.2 (19), BD-297 (25) |
| 09 Requested scope silently dropped | PARTIAL. Every domain has beads; no lint checks it | RC-14, BD-196.1 (17) |

All seven non-goals (L1017–1023) are respected: no plant write path, no fork, no value claim, no deployed trading agent.

### 3.6 README's own promises

| Promise | Status | Evidence |
|---|---|---|
| Design rule 1: exact physical accounting | PARTIAL | Holds wherever it was run, on synthetic plants |
| Design rule 2: sealed truth | PARTIAL | §3.1 GOAL-03 |
| Design rule 3: evidence on every number | PARTIAL | §2.2 row 6 |
| Design rule 4: frozen forecasts | PARTIAL | Frozen and stamped; 11 of 14 scored, the rest not yet due |
| About 40 worked capability sections | WORKING as example programs, except the linefill section (REGRESSED) | 113 of 117 commands run as described: 97 succeed and 16 end in the refusal README shows |
| Fallback deliverables if the thesis fails (§1): forecast ledger, archive and atlas, exact ledgers, catalogue | PARTIAL, PARTIAL, PARTIAL, NOT_STARTED | §3.1 |
| Ten phase exits, WK0 to M6 | None passed | WK0 exit is 9 beads deep (BD-280), M0 26 (BD-104), M1 61 (BD-213) |

### 3.7 Tally

| | WORKING | PARTIAL | NOT_STARTED | Other |
|---|---|---|---|---|
| Goals (13) | 0 | 7 | 6 | |
| Scenarios (17) | 0 | 3 | 14 | |
| Domains (15 + 2) | 0 | 7 | 10 | |
| Anti-goal guards (9) | 0 | 5 | 3 | 1 blind |
| Workspace gate | | | | 1 regressed |

## 4. Gap analysis

**21 gaps: 9 critical, 9 major, 3 minor.** Before this check six had no bead at all (G1, G9, G10, G11, G18, G21), and neither did
the digest half of G7. Most of the others had a bead too deep to act on in time.

| Gap | Kind | Severity | Bead before | Bead now |
|---|---|---|---|---|
| G1 `main` does not stay true | Regression | Critical | none | RC-01, 02, 03 |
| G2 Frozen forecasts go unscored (closed for the 11 that fell due; RC-07 keeps it closed) | Vision, dated | Critical | 38 deep | RC-05, 06, 07 |
| G3 The path cannot move | Design of the plan | Critical | circular | RC-08, 16, 22 |
| G4 The gym contract runs made-up months only | Integration | Critical | 29 deep | RC-09, 34 |
| G5 Planner, plant and money are joined on made-up months only | Integration | Critical | 41 deep | RC-10, 32, 35 |
| G6 One made-up month to run and show, with a proved ceiling, unsealed | Vision | Critical | 32 deep | RC-11, 27, 31 |
| G7 Speed at the gate's size is a third of the target | Performance | Critical | 8 deep, digests none | RC-12, 18 |
| G8 The archive has one designated copy | Vision, dated | Critical | BD-002, owner | same |
| G9 Tracker and code disagree | Process | Major | none | RC-13 |
| G10 Goals cannot be traced | Vision | Major | none | RC-14 |
| G11 Documents mislead; visitors fail | Shipped reality | Major | none | RC-04, 15, 21 |
| G12 Strength of the tests unknown | Proof | Major | 5 and 59 deep | RC-17, 24 |
| G13 No long run | Proof | Major | partial | RC-19 |
| G14 No contact with real data | Proof | Major | 15 to 24 deep | RC-20 |
| G15 No `forl` command, so nothing counts | Vision | Major | BD-101 | RC-57, RC-58 first slice; RC-22 shortens the rest |
| G16 The stall guard is blind | Process | Major | BD-037 waits for input | RC-13.1, 16 |
| G17 One architecture only | Proof | Major | 21 deep | RC-04, 28 |
| G18 Duplicate machinery (the round of all seats) | Design | Minor | none | RC-13.4 |
| G19 Line budgets and ceremony share | Process | Minor | BD-027, owner | same |
| G20 49 of 75 crates do not exist | Implementation | Minor now | all covered | order only |
| G21 The plant is invented, and some of it wore a published name | Vision | Critical | none | RC-33 |

**Why finishing the earlier beads was not enough.** The features were covered: all bets, domains and scenarios map to beads by
content. Five things that are not features were not.

1. **Nothing keeps `main` true.** "Never push uncompiled code" is a written rule. It was broken for 14 commits on 2026-12-01 and
   again from 2026-12-06. A rule that failed twice needs a mechanism.
2. **The critical path cannot move.** BD-031's open criterion needs BD-196's verb registry, and BD-196 waits on BD-031. Every
   other root waits on the owner.
3. **The forecasts cannot be scored in time.** The releases that resolve them are being published now. EIA keeps dated editions,
   so a late capture proves less but is possible. The CER file (three questions) is overwritten in place.
   *Corrected on 2026-12-30: 2027-01-04 was the last moment to register those three, and not a deadline for the capture. The
   file keeps every week since 1990, so a late capture loses the proof of what was published first, and not the week.*
4. **Code and tracker have separated.** The physics exists while its beads read `open` and blocked.
5. **Integration comes last.** The riskiest facts (speed, contracts, plan against actual) would be learned last.

**Where documents and beads disagree.** README calls five closed beads open, denies `registries/gates.toml` (252 gates), and
reports 93 refusal sites (now 25). CHANGELOG was last touched 221 non-merge commits ago. AGENTS.md names a generator path that
does not exist. GitHub's description says agents run whole refining companies today. RC-15.1 corrects the false statements now;
RC-15 does the rest once the examples are checked.

## 5. Bridge plan, gap by gap

In order of impact. Size: S under a day of focused work for one agent, M a few days, L a week or more, XL several weeks. Sizes
are estimates, not measurements.

### G1 `main` does not stay true
- **Now:** the workspace does not compile; ten tests, clippy, fmt, two lints and the workspace gate are red.
- **Target:** every commit on `origin/main` compiles and is no worse than its parent.
- **Success:** receipts for every commit for 30 days; the gate refuses the two historical breaks and passes their parents.
- **Plan:** RC-01 fixes the build and settles three disputed numbers by exact arithmetic. RC-03.1 (built: `scripts/gate/prepush.sh`) checks a commit in a clean
  clone, with a ratchet: red checks are listed by name and count, and may only shrink. The judge is the gate on `origin/main`,
  and a commit that changes the gate must first show that the new one still catches a planted defect per step. Receipts live
  outside the tree, because a commit cannot contain its own. Four slow test programs would have kept 72% of past commits over
  the 3-minute limit. The gate therefore tests an optimised build with all checks on, which also rebuilds faster, and lets one
  program finish right after the push, with the receipt open until it does. RC-02 empties the list. RC-03.2 runs everything each
  night.
- **Depends on:** nothing. **Size:** M. **Serves:** every goal; G-WS-01; BET-15. **Would earlier beads have closed it?** No.

### G2 Frozen forecasts go unscored
- **Now:** 11 of 39 registrations' questions resolved on 2026-12-16 with no capture and no score. No new round for three weeks.
- **Target:** round 1 scored in public, misses included, and a new round every week.
- **Success:** a second implementation written only from the preregistered rules gives the same exact scores (RC-25).
- **Plan:** RC-05 captures the dated EIA edition and the CER file, and looks for independent public snapshots as corroboration.
  RC-06 scores by the frozen rules. RC-07 runs weekly from now on, without waiting for round 1's scores, with a betting rule
  fixed before the first round that counts. The rule now allows for rounds that overlap, which its first version did not. It
  covers the weekly EIA questions only. The CER questions resolve weeks later and get a claim of their own. Registering on the
  last day before the week begins, not two weeks earlier, saves about 63 weeks of waiting for a 10% better forecast.
- **Depends on:** the operator's go-ahead, by 2027-01-04. **Size:** M. **Serves:** GOAL-08, NS-08, thesis claim on calibration,
  fallback deliverable 1. **Earlier beads?** Yes in content (BD-132), too late in time.

### G3 The path cannot move
- **Now:** four owner decisions stand on the chain and hold all its roots, one criterion is circular, and the chain has almost
  no slack.
- **Target:** a bead in the M0/M1 closure closes at least every 14 days.
- **Success:** BD-031 closes. The first season is at most 25 levels deep, if the owner accepts the evidence for the first three
  edges.
- **Plan:** RC-08 puts all blocking decisions in one packet and applies its own four rulings. RC-16 classifies edges as
  technical or evidence-only. RC-22 applies the edge rulings and proves that no criterion was lost. A minimum cut of the longest
  chains names the edges to look at first: BD-031 to 033, BD-281 to 043.1 and BD-281 to 043. There is direct evidence that these
  are not technical: `forl-runtime` and `forl-qty` exist and pass their tests while the upstream beads are still open.
- **Depends on:** the owner. **Size:** S, then waiting. **Serves:** every goal. **Earlier beads?** No: they were stuck behind
  it.

### G4 The gym contract runs made-up months only
- **Now:** `forl_world::provisional::ProvisionalRunner` implements `WorldRunner` (RC-09.2). A made-up month of 30 days runs through
  the trait alone with no residual, and 20 restores end on the digest of the uninterrupted run. `SeatPort` implements `ActorPort`
  (RC-09.3): in 1,800 twin months with other hidden numbers, no byte sent to a seat differs. `SeatAgent` has no implementing type.
  Since RC-34 the refinery from crude (RC-33) runs behind it too: one manager sets three flows of the crude tower and sells, and
  every hour is settled by the network of published units. Its ships, tanks and prices are made up.
- **Target:** one real type runs 30 days through the contract, and an actor cannot see hidden state.
- **Success:** zero residuals; restore equals an uninterrupted run from 20 random cuts; 300 twin worlds send identical bytes, to
  an idle actor and to one that moves, in three arrangements: measurements off, unmeasured fields redrawn, and measured fields
  redrawn behind unchanged readings.
- **Plan:** the target is met for the made-up month. RC-09.1's comparison (`docs/delivery/gym_contract_map.md`) holds eight proposals
  for the contract, open with BD-140.
- **Depends on:** G1. **Size:** L. **Serves:** GOAL-03, 04, 07; NS-04. **Earlier beads?** BD-149.2 would, 29 beads later, when
  changes to a frozen crate cost most.

### G5 Planner, plant and money are joined on made-up months only
- **Now:** joined, on the made-up month (RC-10). From gauge readings alone the planner makes checked plans for 5 days at a time, plays them as
  moves and plans again when a reading contradicts it. The month is settled in exact fractions. With the right yield table it earns
  235.28 cents where 235.70 were planned. With 2 points too much product in the table it misses its plan by 7.22 cents, and 6.55 of
  them are booked as yield.
  Since RC-35 the same exact solver plans the refinery from crude (RC-34) ten days ahead, without knowing prices or ships beforehand. Over
  100 fresh months it earns 0.75 [0.68, 0.83] million made-up dollars more than the best simple manager and gets 88% of a ceiling that is proved
  for each month (both by the rule until RC-48; by today's rule the hundred months of RC-44 give 0.49 million and 87%). That ceiling speaks about the eight settings of the planner's menu and those that a player ran, and about no other.
- **Before:** plans knew prices but no plant; the plant knew physics but no money.
- **Target:** observe, plan, act, settle and compare, for ten days, with an exact gap by cause.
- **Success:** five causes add up to the gap exactly; a declared yield error is recovered exactly; emptying the tanks earns
  nothing; hidden changes never move the plan in 300 twins. All four hold (`evidence/RC-10.1/`, `evidence/RC-10.2/`).
- **Still missing:** the planner of the small plant knows all prices beforehand, and no planner learns its yields from the plant (BD-147). At the refinery one
  learns a single hidden number, how active a catalyst is (RC-37), and a rule without a model earns as much there. It takes a plant with more than one
  hidden number to show what a fitted model is worth. The planner also takes the prices it expects for certain.
- **Plan:** RC-32 has built one small model of the plant that the exact solver can handle: 5 days ahead in 5 ms, renewed daily. On a
  synthetic plant that lost only 0.4 points of the possible gain against 10 days. RC-10.1 filled it from observations only and
  applies only checked plans. RC-10.2 settles deliveries and opening and closing stock at frozen synthetic prices, and prints
  each cause's share with its range over all 120 orders, because an ordered split alone hides interactions.
- **Depends on:** G4. **Size:** L. **Serves:** GOAL-05, 11; NS-02; BET-05, 13. **Earlier beads?** Yes, 41 deep.

### G6 One made-up month to run and show, with a proved ceiling, unsealed
- **Now:** one command plays 20 made-up months with five casts and prints a card. With four it took 55 s on a laptop with four cores
  (`evidence/RC-11.2/`). Nine readers new to the card, all sessions of an AI model, named the best cast and why, and that it is all made
  up. Identical casts differ by exactly zero (`evidence/RC-11.1/`). Every month has a ceiling with an exact proof, and all 800 seasons
  satisfy its rows (`evidence/RC-31/`). The planner earns 75% of what the idle cast leaves, so the ceiling is not loose. Five dishonest
  agents were tried, and each is stopped by a named rule (RC-27). **The first month does not reward planning:** a rule that runs when it pays and
  sells everything earns as much as the planner, as far as 400 months can tell (RC-11.3). A second kind of month does, a little: it tells prices
  and barges a week ahead, and on 400 fresh months the planner earns 3.70 cents a month more than the best of 126 waiting rules, 1.6% (RC-11.4).
- **Target:** one command runs all casts on the same luck and prints a card a stranger can read.
- **Success:** under 60 s on a laptop; identical casts differ by exactly zero; three readers new to the card name the best cast
  and why; five dishonest agents fail.
- **Plan:** RC-11.1 addresses random draws by purpose, so casts cannot drift apart. RC-11.2 removes luck by pairing, then by a
  control variate built from an uninformed holder. Prices have no drift, so that holder expects exactly zero. RC-31 proves a
  ceiling that no manager can beat on that seed, and checks every season's flows and money against it. The month is cut into
  blocks of 15 days, and stock carries a price across each cut; whatever the prices, the sum is a valid ceiling. In a test with
  exact yields it lay 3.2% above the best possible gain on average, and rounding the yield limits adds 0.7 points. On RC-32's
  plant, with blocks of 5 days, it lies 14.5% of the gain above a season that a 5-day planner played, and 3.4% when the yields are
  known. RC-27 tries
  to cheat before anyone outside the project sees it.
- **Depends on:** G5. **Size:** L. **Serves:** GOAL-04, 05, 11; NS-04, 05; BET-03. **Earlier beads?** Yes, 32 to 47 deep.

### G7 Speed at the gate's size is under half of the target
- **Now:** all steps of RC-18 have landed. On an idle Apple M4 RC-12.2's generated plant of the gate's size takes 2.9 ms for an hour
  with 14 units at L0, or 144 refinery-years per core-hour. It reads 89 with the 31 units of the plan's composed hour, and 66 if every
  unit sees every cut. RC-12.2 first read 58, 35 and 26. Month 12 costs the same as month 1. The largest costs are now the drums
  (21% of an hour with 14 units), the receipts into tanks (21%) and the receipts of the units' splits (18%). No exact output
  changed. RC-18.4 and RC-18.6 changed digests on purpose, and `evidence/RC-18.4/` and `evidence/RC-18.6/` list the tags.
- **Target:** above 300 for the generated plants at the gate's size.
- **Success:** held-out large plants fall inside the model's interval, or the model is rejected; every exact output is
  unchanged; month 12 costs the same as month 1 within 5%.
- **Plan:** two costs stand out. A drum cuts its feed into one stream for each component before it mixes them again, and the receipts
  of a split hash a name of 32 bytes for every column. The first can go without another digest, the second changes digests.
  RC-12.2 fitted two cost models. A sum of work per unit, tank and component predicts larger plants to about 7%, always too
  cheap, so its own interval rejects it in some runs. The readings now lie above the 30 below which the fallback BD-095 opens, for
  plants without the reactors, recycles and books of a real one. BD-094 takes the reading that decides.
- **Depends on:** G1; RC-17 as safety net. **Size:** L. **Serves:** BET-02, GOAL-04, 13. **Earlier beads?** BD-094 measures it
  at depth 8. None addressed digests.

### G8 The archive has one designated copy
- **Now:** 9.9 GB, also in two stores that the owner named, one of them off-site (2026-12-29, ADR-031 A).
- **Target:** two durable copies, re-hashed from a second machine.
- **Success:** BD-002 and BD-038 close. **Plan:** existing beads. RC-08's packet carries the question beside the other blocking
  ones.
- **Depends on:** BD-289 and BD-038. **Size:** S. **Serves:** GOAL-09, fallback deliverable 2. **Earlier beads?** Yes.

### G9 Tracker and code disagree · G16 The stall guard is blind · G18 Duplicate machinery
- **Now:** 80 open beads carry `slice:landed` and a comment with the criteria that tests assert, from two tables in `evidence/RC-13.2/` and
  `RC-13.3/`. `forl-world` schedules on `forl-clock`'s queue, and has no second checkpoint or wake book. It has the round of all seats twice.
- **Target:** `br ready` tells the truth; a stall is reported the day it happens; each mechanism exists once or has a stated
  reason not to.
- **Success:** an auditor finds at most 1 wrong row in 20; the replay of 2026-12-18 reports the stall at 02:26Z.
- **Plan:** RC-13.1 is done: `xtask lint commits RANGE` names each commit without a bead. RC-03.1 is to run it before a push. RC-13.2 and RC-13.3 are done; RC-13 waits for an independent sample of their rows. RC-13.4 brings the two rounds together. RC-16 lets the stall check run
  on tracker data alone. RC-26 audits.
- **Depends on:** nothing. **Size:** L, mostly reading. **Serves:** ANTIGOAL-04, BET-18, NS-17. **Earlier beads?** No.

### G10 Goals cannot be traced
- **Now:** `registries/goals.toml` has a row for each of the 13 goals, 17 scenarios, 21 bets and 9 anti-goals: its beads, its gates, and what
  decides it where no gate does (11 rows, most of them bets with a recorded readout). `xtask lint goals` works out each row's state from closed beads and gate runs.
- **Success:** taking away a bead or a gate, or claiming too much, fails the lint and names the row. **Plan:** RC-14 is done; RC-15 prints
  the table in README.
- **Depends on:** nothing. **Size:** S. **Serves:** GOAL-01, NS-17, ANTIGOAL-09. **Earlier beads?** Partly (BD-196.1 at M1, by
  domain only).

### G11 Documents mislead, and visitors fail
- **Now:** §4 lists the wrong statements. A clone does not pass its tests. README is 2,136 lines long.
- **Target:** ten minutes from clone to a correct result and a correct understanding.
- **Success:** three first-time readers say what works, what does not, and that nothing is calibrated.
- **Plan:** RC-04 is done. Its script finds a changed output of README's 117 commands, and its test a wrong digit in the 336 numbers beside them. RC-15.1 corrects the false statements at once, without waiting for the build.
  RC-15 generates the status block. RC-21 adds `Start here` and tests it cold.
- **Depends on:** G1, except RC-15.1, which can start today. **Size:** M. **Serves:** GOAL-07, NS-17. **Earlier beads?** No.

### G12 The strength of the tests is unknown
- **Now:** RC-17 planted 300 faults in `forl-balance`, `forl-stream` and `forl-tankage`, drawn with a recorded seed. The tests missed
  64 of the 285 that matter: 22.5%, and with 95% confidence at most 26.9%. Three of them made the verifier accept a false proof. 63 of the 64
  have a test now. What the rate is since would take a new sample. No other crate has had one.
- **Target:** a known, bounded miss rate for the exact-accounting crates, and a gate that has survived an attack.
- **Success:** 300 random mutants each with a verdict; thirteen planted defects all refused.
- **Plan:** RC-17 is done. Its script takes another crate as one more name in its list. RC-24 attacks the push gate.
- **Depends on:** G1. **Size:** M. **Serves:** GOAL-02, ANTIGOAL-03, BET-15. **Earlier beads?** Yes for gates, 5 and 59 deep;
  not for these crates.

### G13 No long run
- **Now:** 320 years of the made-up plant with a random operator, 320 of the bare plant and 40 with the four casts ran without a
  stop, and every balance closed in every hour (`evidence/RC-19/`). A second statement of the rules gave the same answer to each
  of the random operator's 610,079 moves. Two defects were found on the way and fixed. The old stop at step 4,337 was a rightful refusal
  with the wrong words: less oil was left than one reaction takes. An hour in month 12 took thirteen times as long as one
  in month 1, because every book was copied and digested whole. It takes less than one in month 1 now (RC-18.4).
- **Target:** 300 plant-years without an unexplained stop, which bounds the rate below 1 in 100 years at 95%.
- **Success:** every stop is explained and stored as a minimal case. **Plan:** RC-19, with random legal and illegal moves near
  the limits. Those years are clean now. RC-30 goes after rarer stops, by restarting many copies from snapshots that came close
  (`provisional_splitting`). On a tank with a known answer it is right within its error at a 900th of the steps. With one made-up operator the feed
  gives out in about 5 of a million months, and in about 170 the product tank is full while the dock is out of order. A planted loss of one
  nanomole an hour that needs a nearly empty tank during an outage comes up in 25 of a million. 4.9 million plain steps met one of the three, once.
  The search did not reach the refusal for the band of hydrogen to carbon, which proves nothing about it.
- **Depends on:** G4. **Size:** M. **Serves:** GOAL-02, 04, 13. **Earlier beads?** Partly.

### G14 No contact with real data
- **Now:** every crude and price is invented. Unit cards are a gap of their own (G21).
- **Target:** one public assay family sealed, read, cut and compared with the laboratory's own numbers.
- **Success:** the seal is older than the parser; error ranges were predicted first; misses are listed first.
- **Plan:** RC-20.1 seals a fifth of the US Crude Oil Analysis database (9,076 analyses with measured cuts) under BD-345's
  rules. RC-20.2 parses and compares the rest. The Canadian database has no cut data.
- **Depends on:** G1, and the archive stores (G8), because sealed data needs custody that authors cannot reach. **Size:** M.
  **Serves:** GOAL-09, 12; design rule 3. **Earlier beads?** Yes, 15 to 24 deep.

### G21 The plant is invented, and some of it wore a published name
- **Now:** most unit constants were chosen to look right. Of the first four cards that name a publication, two did not carry it.
  The coker's formula was not in the report it cited, and missed that report's three refineries by 10.7 wt% liquid. The cracker's
  constants were tuned by hand and credited to the wrong authors; they gave about 10 wt% more gasoline than a working unit.
- **Target:** the owner's request of 2026-12-22: a far more ambitious twin, with physics from FrankenSim, data from real plants,
  correct 3D scenes and behaviour, all documented, and no older version left to confuse a reader.
- **Success:** three units predict plant points that did not set them, with the error stated; every other number is labelled
  published, fitted or invented; an outsider repeats the claims.
- **Done so far:** the coker's published correlation (mean error 1.1 wt% liquid on the same three refineries), reformer equilibrium from
  FrankenSim's gas data (a working plant is 20 K from it), a cracker that predicts operating points of its own plant it was not fitted on (RC-33.2),
  an amine absorber and an amine regenerator that do the same (RC-33.3), a hydrotreater rate law from a published pilot study, a
  catalytic reformer whose factors carry over from one plant to another (RC-33.4), and 2,097 plant figures, 338 laboratory
  points, the cuts of 37 crudes, 35 runs of a cracker, 69 of a residue hydrocracker and 76 days of a refinery's crude blend from 89 sources. A script finds them on their pages, except 235 figures that stand in pictures. Every model with a published name has been read against
  a print of it (RC-33.1): one more was wrong, the coker's decoking methane, and one, Polley's fouling law, is not confirmed.
  Five of these units run in one refinery and give there what they give alone (RC-33.12). A sour water stripper from published equilibrium was
  judged on 20 towers (RC-33.13), and a fouling exchanger, a coke drum's wall and an ageing catalyst on plant records (RC-33.6). All four are
  correct solutions of published laws, and none foretells its plant much better than a plain guess. A crude tower solved tray by tray does (RC-33.14): with
  nothing fitted it misses a refinery's temperatures by 9 K and its products' 95% points by 14, where a guess misses by 35 and 37.
- **Plan:** `docs/twin.md` is the one description. RC-33.1 compared every named model with its publication. RC-33.2 to .4 do
  the cracker, hydrotreater, amine units and reformer. RC-33.5 looks for plants for the rest. RC-33.6 adds slow change, RC-33.7
  writes the state that the website's scene draws, RC-33.8 labels and retires, RC-33.9 compares the whole refinery with public
  statistics, RC-33.10 links more of FrankenSim, RC-33.11 is the outside check, and RC-33.12 puts the tested units into the
  network in place of the cards whose numbers came from the caller. RC-33.13 and RC-33.14 give the sour water stripper and the crude tower their trays.
  RC-33.15 writes the crude tower's trays in a second state file for the scene. RC-33.16 asked whether ten printed flooding figures give that tower's
  width. They do not. RC-33.17 took the cracker's factors to a second plant. They fail there: the riser makes a third too little gas.
  RC-33.18 tried a third factor, on gas, at three plants. It foretells another plant no better than a copy does, so the card does not have it.
  RC-33.19 gave the vacuum tower the crude tower's stages and judged its flash zone on a real tower before and after a rebuild. It foretells 42 vol% gas oil
  where the plant got 31, so the unit stays at level 2.
  RC-33.20 tested the densities of the cuts that both towers start from, on 37 crudes. One Watson factor for all cuts misses by 0.014 g/cm³ and fails the rule.
  A typical shape misses by 0.011 and took its place.
  RC-33.21 followed one real cracker through 35 dated runs. The regenerator's heat closes within 3 K, which takes it to level 2. The riser loses against a copy of any one
  run in conversion and gasoline, and the plant's riser takes up twice the heat that the published law gives.
  RC-33.22 set heat and gas on a run as well. The model still loses to a copy that knows the feed, except in coke, because its riser answers far too strongly to its outlet.
  RC-33.23 asked whether the runs of 2022 of a residue hydrocracker foretell those of 2023. A rate law gets a drop of 25 K right within 2 wt% but loses to a straight line over
  the year, so no unit is built from it yet.
  RC-33.24 tested the link from crude to feed: the sulfur of a refinery's gas oil, blended from its daily crudes. It misses by 0.19 wt% where 0.157 was allowed, and a simple ratio
  does better. So no unit gets a feed from a crude blend yet.
  RC-33.25 took the crude tower to a second refinery and changed nothing for it. It misses four trays by 12 K where 15 was allowed; a guess misses by 31 and a copy of the first
  tower by 22.
  RC-33.26 asked how much fuel a crude heater burns, against two measured days of 1981. The stack's loss follows from fuel, oxygen and temperature, but the law foretold 13% too
  little on the first day, where 10% was allowed. Fired heaters stay at level 0.
  RC-33.27 asked what a whole refinery's crude became in a year, with a forecast posted before the refinery's flows were read. It misses six shares of the crude by 13.6 points where 5
  were allowed, and both rivals do better. So a refinery's streams are not computed from its crude alone.
  RC-33.28 asked what the same refinery burned and sent up its two main chimneys, again with a forecast posted first. It misses eight numbers by 17.6% where 10% was allowed. Heat and
  carbon dioxide come within 11%, the flue gas is 13 and 23% too high. Official factors do worse. Some of the refinery's own numbers do not fit together.
  RC-33.29 joined everything that this refinery drew for 2005 into one network of 53 boxes and wrote it as a state file, with the chimneys at their coordinates. The drawing does not close: 722 kt come from nowhere
  and 749 kt vanish, beside 6,419 kt that come in, and a certificate proves that no reading makes the sum smaller. The file shows these gaps as open lines.
  RC-33.30 asked whether the law for the flue gas or Taranto's numbers were at fault. At a stack in Detroit with metered and analyzed fuel, a forecast posted first misses flow, water and carbon dioxide in three
  runs by 2.5%, where EPA's factors miss by 3.4%. The flue gas of a heater reached level 3 and kept it until RC-33.33. A second stack there contradicts itself and was not judged.
  RC-33.31 asked how far FORL's physics carries when only a plant's product is known. From the hydrogen that a plant in Detroit made it foretold flow, water and carbon dioxide of its stack in ten tests from 2014 to
  2023, with everything else taken from other plants. It misses by 7.0%, a scaled design study by 19.5%, EPA's factors by 32.6%. Two tests of the laboratory a few days apart differ by 6.1%.
  RC-33.32 built that plant into the refinery of RC-33.12: three shift beds, a purifier of its own, and a furnace that burns the off-gas, the purge gas and natural gas under the tubes, with one stack.
  The beds convert 98.5% in NETL's gas, where NETL prints 97.2. The stack misses the 54 numbers of 18 tests in Detroit by 9.5% where 10 was allowed, a scaled design study by 19.9%. All answers were known, so it is no
  forecast, and the flow alone is missed by 12%.
  RC-33.33 tried the flue gas law at five more heater tests in Detroit whose fuel nobody analyzed. The forecast failed: it misses fifteen numbers by 12.4% where 10% was allowed, EPA's method by 13.0%. Carbon
  dioxide fits, and every measured flow is higher than the printed heat input allows. The flue gas of a heater fell back to level 2.
  RC-33.34 gave FORL a cooling tower: Poppe's equations with FrankenSim's water and air, and two numbers of the fill fitted to sixteen points of a pilot tower in Almería. A forecast for 114 other points, posted
  first, misses the cold water by 0.65 K where 1.0 K was allowed. The best simpler rule misses by 1.95 K, and FORL's constant approach by 8.9 K. Consumed water passes with a small margin. No refinery tower with measured points was found.
  RC-33.35 tried the same numbers on 22 points of a later campaign, foretold too. That forecast failed: 1.33 K where 1.0 K was allowed, with 1.96 K for the best simpler rule. Three points with less water than the
  fit had are the cause. The fill refuses such flows now, and the cooling tower is at level 2.
  RC-33.36 asked whether a steam condenser can be foretold with nothing fitted, from FrankenSim's water and published laws of film and tube. The forecast for 54 points of the pilot plant in Almería failed: 2.56 K where
  0.5 K was allowed, with 2.43 K for a handbook's coefficient and 0.95 K for one fitted coefficient. The laws agree with FrankenSim's own. The real condenser is dirtier than its maker's table and has air or standing
  condensate in it, and passes half the heat. Condensers stay at level 0.
  RC-33.37 did the plant's air cooler. Two numbers of the fins were fitted to one campaign, and the forecast for two others held: 0.34 K at 22 points and 0.29 K at 14, where 1.0 K was allowed. A rule of thumb with three fitted
  numbers does almost as well, 0.34 and 0.37 K. Flows beyond the fit are refused. The air cooler is at level 3 for this cooler and this range.
  RC-33.38 asked a second refinery, Trecate, what RC-33.28 had asked Taranto: its carbon dioxide, heat and chimneys from its fuels alone, in two forecasts. Carbon dioxide of three years holds with 1.25% where 5% was allowed.
  The heat misses by 15.0% and the gas in the chimneys by 60.5%, partly because the study contradicts itself. The level stays at 1.
  RC-33.39 took up gas turbines with the hourly record of one machine in Turkey. Two numbers were fitted to 2011 to 2013, and the forecast for 2014 and 2015 fails by a thousandth of a kelvin: the exhaust of 2014 is missed by 5.001 K, where 5 K was allowed.
  The electricity holds with 1.4 and 1.9%, where 3% was allowed. From the first hours of 2014 on the plant's exhaust is some 4.5 K hotter than before at the same settings. The gas turbine is at level 1.
  RC-33.40 asked FORL's regenerator for the catalyst and the steam of Trecate's cracker, from the coke and the temperatures on its flow sheet. Both fail: 28.6 t/min where 22 is printed, and 50 t/h where 70 is, with 10% allowed. Carbon monoxide that burns only in the boiler would explain the direction. No level changes. FORL now has superheated steam from FrankenSim.
  RC-33.41 put a steam boiler behind the gas turbine and foretold the one at Trecate in three steps. All fail: the first law gives 71.6 and 78.1 t/h of steam where 60.8 and 62.3 are printed, and the boiler law finds no pinch within its range.
  The sheets leave 8 of 141 and 12 of 153 MW of the fuel's heat without a place, and a second study confirms their chimney. The unit is at level 1.
  RC-33.42 and RC-33.43 built a column for light hydrocarbons, tray by tray, on FrankenSim's equation of state, and foretold two measured ones with nothing fitted. Both forecasts fail. The dehexanizer of Porvoo is missed by 5.7 K where 2.0 were allowed, because its feed was read as measured on the tray.
  A debutanizer in its test run is missed by 2.29 K where 2.0 were allowed, because the rule put a thermometer one tray too low. Its products hold and both rivals are beaten. With both readings put right after the answers were known, the misses are 0.96 and 0.93 K. The unit is at level 2.
  RC-33.44 gave the column a condenser that leaves vapor, and hydrogen, and foretold the two product columns behind the reformer that Pashikanti followed. Both beat a straight line and both fail: 16.0 and 2.9 K where 2.0 were allowed. Stages, pressures and reflux came from the author's simulator, not from the plant.
  The first column's marks do not fit its printed products, and the author's own simulation misses them by about 17 K. The level stays at 2.
  RC-33.45 calculated the drum and the two recontacting steps in front of those columns, with the gas that goes round. It was no blind test, and it fails on the pentanes: only a third to six tenths of them come out in the gases. The hydrogen-rich gas is right within 0.16 mol in 100 and 1.4% of its weight.
  The plant's analyses may count everything heavier as pentane, which would close the gap, but the thesis does not say so. The drum is at level 1.
  RC-33.46 put this drum and the two recontacting steps behind the reformer of the refinery of published units, in place of a perfect separator. From the naphtha alone both gases come within 1.5 and 0.5 mol in 100 of the plant's and the liquid within 1.3%, where 2.0 and 5% were allowed.
  It was no blind test, so no level rises. The liquid behind the drums now holds the LPG, 165.6 t/h instead of 153.3.
  RC-33.47 put the two columns of RC-33.44 behind the drums, so naphtha goes in and fuel gas, LPG, light and heavy reformate come out. All four counts of its rule fail: 19.8 t/h of fuel gas and LPG for the plant's 25.0, 145.8 t/h of reformate for 138.5,
  and 6.6 and 12.6 mol in 100 in the wrong place where 5.0 were allowed. The columns do what they were asked, and a second calculation agrees. FORL's reformer makes a third too few butanes here, and 8 to 73% too many at the Iranian unit. So the split of the cracked paraffins depends on the unit, and the next thing to mend there is a law that says on what.
  RC-33.48 asked whether a naphtha's paraffins, naphthenes and aromatics follow from its density and boiling range, so that any crude could feed the reformer. The forecast for six Kurdish cuts was posted before their analyses were opened, and it fails: 15.8 volume points where 6.0 were allowed.
  The nearest Venezuelan cuts miss by 18.0. An error of 0.01 in density moves the paraffins by about ten points, so FORL gets no such law. A refinery that starts from crude must take one whose naphtha was analysed.
  RC-33.49 spreads three measured totals over carbon numbers with a boiling curve and the boiling points of pure substances. Its forecast for 24 solvents, posted before they were read, fails: 23.4 in 100 of the weight at the wrong carbon number where 10 was allowed. A patent's naphtha misses by 17.3.
  The simplest guess is beaten in both (28.7 and 20.7), so the law stands at level 2. The Asia-Pacific reformer reacts to such an error with 4 K over four beds. The law will feed the reformer of a refinery that starts from crude.
  RC-33.50 made the crude tower a unit of the network and put a real crude, Leona, into the network's components: the reformer's 17 lumps below 200 °C and seven measured cuts with their own carbon, hydrogen, sulfur and nitrogen above.
  Every element closes to the count, the kernel is the library's tower, and a second calculation agrees. No plant was found to judge the composition of its products, so the unit stands at level 1.
  RC-33.51 put that tower in front of the refinery's units, so one crude now goes through all of them: drum, dehexanizer, reformer with its columns, hydrotreater, amine unit and hydrogen plant. Elements close to the count and heat to 0 J.
  A second calculation from the assay to the reformer's products agrees in 567 numbers. It first missed two limits, because NASA's record for propane lies 826 J/mol below the one in GRI-Mech 3.0. No plant was found to hold the whole against: level 1.
  RC-33.52 asked whether a published law can continue a crude's boiling curve above the end of its assay, which a vacuum tower needs. It cannot be trusted to: with the last cuts of 37 crudes hidden it misses by 5.7 and 3.0 in 100 of the
  weight where 3 and 1 were allowed, and from 490 °C the average of the other crudes is the better guess. Merey, foretold before its residue was read, holds on one point. The vacuum tower has to show how much its yield depends on the unmeasured end.
  RC-33.53 foretold a second real vacuum tower from its feed, before its products were read. It fails: the gas oil misses by 13.5 and 6.5 vol% of the feed where 5 were allowed, the tar's distillation by 23.7 K where 15 were.
  A flash without trays misses by more than twice as much. The feed was measured up to 32 vol% only. The unit stays at level 2, and behind Leona's residue its yields can only be shown as a range.
  RC-33.54 divided the residue of Leona's assay into pieces and put the vacuum tower behind the crude tower. From the last two cuts, the sulfur and the density of the next cut of 36 and 37 crudes come out within 8.9 in 100 and 0.0063 g/cm³,
  where 10 and 0.010 were allowed. The refinery now ends in light and heavy vacuum gas oil and a vacuum residue, and nickel and vanadium close with the other elements. Nobody ran this crude through this tower: level 1.
  RC-33.55 held the coker's two published laws against two residues in another pilot plant, before their yields were read. The yields hold, 2.5 wt% of the feed where 3 were allowed. They stay at level 2, because a copy of the authors'
  nearest refinery comes closer. The split of the sulfur fails: 52 in 100 in the liquids where 32 and 33 were measured.
  RC-33.56 found eight residues with a measured split in the final report of the same project and foretold it for the new ones. It fails, 13.7 in 100 of the sulfur where 5 were allowed, and so does the law of 2002. The library now holds the
  measured average with its scatter instead of a law, and three numbers of the coke that had no source are replaced. A coker behind Leona's residue shows its sulfur as that average and that scatter.
  RC-33.57 put a delayed coker behind the vacuum tower. Every element closes to the count. The hydrogen in its liquids, foretold for a residue whose liquids had not been read, is 0.85 wt% too low where 0.5 was allowed, and a copy of another
  pilot plant's ratio comes within 0.21. The unit is level 1. The refinery now sells coke, coker gas, coker naphtha and coker gas oil instead of a residue.
  RC-33.58 asked where a cracker leaves sulfur, nitrogen and hydrogen. Laws set on one plant were posted before other laboratories' answers were read. Where a raw gas oil's sulfur goes holds (2.6 in 100 off where 8 were allowed), and so does the
  hydrogen in the liquids (0.33 wt% where 0.4). How much more a hydrotreated feed converts fails (7.6 wt% where 3), and so does the sulfur in each single liquid. The 0.15 that FORL's older example gives the coke has no source beside it.
  RC-33.59 held the coke's sulfur and the regenerator's heat against six runs of commercial crackers, foretold with time stamps. The sulfur dioxide is off by a factor of 1.59 where 1.5 was allowed, one of two base lines by 2.05, and the bed by 35 K where
  12 were allowed. An older pilot plant's split holds. The library's coke now takes the average of four plants, 4.34 in 100 of the sulfur instead of 3.25. The 0.15 of the older example is off by 3.7.
  RC-33.60 put a catalytic cracker behind the vacuum gas oils. Its coke is no input: it closes the heat balance. With heats of formation alone that fails on 35 dated runs, the coke by 15.6 in 100 where 10 were allowed and the heat of cracking by 37 where 15 were.
  With one fitted number, 440 kJ for each kilogram of cracked oil, each run's coke follows from the others (2.5 in 100 where 5 were allowed, a copy 4.1), and a second plant's comes out 6.3 in 100 too low where 10 were allowed. What the number stands for is open. The unit is level 2.
  The refinery now sells cracked gas, gasoline and cycle oils instead of vacuum gas oils. Next: where those 440 kJ come from.
  RC-33.61 made the columns for light hydrocarbons settle faster and left their answer where it was. Near the end a round starts where the last eight moves point (Anderson 1965), and only a plain round decides that it is over.
  The refinery from crude takes half the time (0.53 and 0.48 in two runs, 0.75 allowed) and its three columns a quarter (0.24 and 0.23, 0.5 allowed). Of its 352 printed numbers 15 moved, by at most 6 parts in 10^12.
  RC-33.62 writes a day of the refinery from crude into one file for a 3D scene, with both towers tray by tray and the cracker on 24 dated runs of a real plant. A reader without FORL closes every element, joule and tray.
  Solving 24 different hours showed three reasons why a recycle in whole micromoles can go round for ever, and each has its cure and its test. Sizes that no source prints are not in the file, and it says which.
  RC-33.63 warms the crude with what leaves the towers. One number of transfer units for all exchangers was to foretell the heater's inlet, with time stamps before each answer was read. Set on Gothenburg it missed Suez by 88 K,
  set on Suez it missed a South African design by 19, where 15 were allowed: level 1. In FORL's refinery the crude now comes to its heater at 240 °C, and both heaters give 89 MW where cold oil took 259.
  Next: a train whose temperatures were measured on both sides of every exchanger, and the size of each.
  RC-33.64 gives the crude tower a size. A flooding law, with the load of FORL's first tower as its rule said, makes the towers in Rijeka and Pengerang 24 and 17 in 100 too wide, where 15 were allowed,
  and floods Whitegate's at four fifths of what it carried. With the load of the tower on Leona crude it comes within 9 in 100 of all three, which was seen only afterwards.
  A copy of the three finds each from the other two within 5 in 100, so the day file has the copy's: 5.9 m wide and 40 m tall, level 1. Most answers were known before the rule was written, and the rule says so.
  Next: a tower whose owner prints its width together with its crude, so that the right load is known before the answer.
  RC-33.65 mends what a second reader found: refusals that lost their code on the way up (a cracker outside its card's box, a flash inside a search for a temperature, a molecule's extent below nothing), and a severity card that
  reported one amount of hydrogen and made another. No number of the refinery comes from that card.
  RC-33.66 lets the heaters burn and holds their heat for a barrel against ten stack tests that Michigan publishes of a refinery in Detroit, by a stamped forecast. It fails: the crude unit's heaters burn 94 in 100 too
  much and the reformer's 30 too little, where 15 were allowed. A copy of another refinery's crude heater does no better, but another refinery's reformer does. Level 1. The three heaters between the reformer's beds, which hang on its reactions alone, come within 15.
  Next: why the crude comes so cold to its heater, which RC-33.63 found against Suez as well.
  RC-33.67 calculates a whole gas plant, a drum and four towers, and foretold one in China with stamps before the answers were read. It fails on the eight temperatures (24.0 K off where 5 were allowed; a rival without any column 14.2) and holds on
  the four products (1.50 t/h where 3.07 were allowed; a sharp cut 1.92): level 1. The paper prints the foot of one tower as 56 °C in one table and as 120 in another, where FORL has 119.5. One solver now runs every such column, and the older one is gone.
  RC-33.68 puts that gas plant behind FORL's own cracker and coker, whose gases until then left as they came. The refinery now sells 21.8 t/h of dry gas, 50.6 of LPG and 97.5 of gasoline, and the day file holds
  every stage of the four towers. Nothing in it was held against a real plant, so it stays at level 1.
  RC-33.69 holds the same columns against ENAP's gas plant at Bío Bío in Chile, by a forecast stamped before the answers were opened. The design holds (seven temperatures 2.2 K off, two recycles 8.1 in 100), and so do the four temperatures of a measured day (4.0 K).
  That day's fuel gas fails: 15.5 in 100 too much where 5 were allowed, its C3 and C4 1.7 mol% off where 1.0 was. The plant's own measurements lose 17% of the nitrogen that day, which could account for much of the flow but not for the contents. Level 1 stays.
  RC-33.70 closes the circle of the refinery's fuel. Its own gas is washed, burns in nine heaters (three of them new) and under boilers, and the steam is counted from who raises it to who takes it. In the usual hour the heaters take 58 in 100 of the gas, and 99 of 220 t/h of steam are left over.
  A second calculation without FORL's code agrees over the day, and no older number moved but those of the older fires. Level 1: nothing held it against a refinery.
  RC-33.71 asks a third voice who burns too much, FORL's heaters or Detroit's: the design house's own numbers in SINTEF's ReCAP report, opened after a stamped forecast. They are no measurement, so no level moves. FORL misses four units by 30.5 in 100 where 25 were allowed, a copy of Detroit by 48.8. For crude it is Detroit that stands alone, and FORL's reformer burns too little by every source.
  RC-33.72 puts a hydrotreater for the naphtha before the reformer, with a charge heater and a fired stripper on the refinery's own gas. Its two heats were foretold, stamped, and then held against a design in Kaduna and four stack tests in Detroit. The charge heater holds (1.0 in 100 at Kaduna, 8 and 19 in Detroit), the stripper's heater fails (28 too low at Kaduna, two and three times too high in Detroit). Level 1.
  RC-33.73 lets the steam that was left do work: three mains and a turbine with two taps and a condenser, 28.4 MW in the usual hour. The power of four real machines was foretold and stamped. Two are hit (0.9 and 7.7 in 100), two come out about twice too strong, and one fixed share of the ideal power does better. Level 1.
  RC-33.74 sets eight machines against that turbine, which move the gas between FORL's units: blower, rich gas, recycle and hydrogen. They need 13.3 of its 28.4 MW in the usual hour. The power of two real hydrogen compressors was foretold and stamped. FORL asks for 16 in 100 too much over their maker's table where 10 were allowed, and the turbine's law failed on a fifth machine. Level 1.
  RC-33.75 lifts the liquids: fourteen pumps with motors, as good as two European laws ask of new ones. They need 1.96 MW, and 13.2 of the turbine's 28.4 MW are left. The best efficiency of 17 pumps in Zambia's waterworks was foretold and stamped, and missed by 6.6 points where 5 were allowed. FORL's power is always below the meters there, by 38 in 100, and the loads of 23 designed power plants fail too. Level 1.
  RC-33.76 makes every second calculation refuse a NaN in its table. 48 scripts would have let one through, and none was there. It also makes the refinery's day the same bytes on x86-64 and aarch64.
  RC-33.77 puts eight more pumps at FORL's two towers, for reflux, pumparounds, naphtha and kerosene. All pumps now need 2.80 MW, and 12.3 of the turbine's 28.4 are left. Fifteen pumps of a crude unit designed for Taranto were foretold and stamped, and missed by 31 in 100 where 15 were allowed. Level 1.
  RC-33.78 sends the refinery's waste heat, 343 to 402 MW, to one cooling tower in the measured air of 4 February 2019 in Detroit, with fans and make-up water. In two hours of that day the refinery has to buy electricity. What fans take was foretold and stamped, and failed: 123 in 100 beside 23 measured states of a pilot plant where 20 were allowed, and worse beside 21 designed power plants. Level 1.
  RC-33.79 adds a cooling tower without fans, whose warm air draws it through a high shell. Beside two great towers in Opole it foretold the cooled water within 0.62 K, but their lost water 17 in 100 too high on average (29 in calm air where 10 were allowed). Level 1. The paper's own numbers contradict each other there, so the lost water still needs a judge.
  RC-33.80 brings two condensers of real power plants. Five loads of a Polish 200 MW unit were foretold and stamped with a factor that twelve condensers in service had kept: the steam's pressure is hit within 0.16 kPa where 0.2 were allowed, the coefficient within 14.6 in 100 where 15 were. New tubes at Humboldt Bay are missed by 11 and 28 in 100 where 10 were allowed. Level 2, from 0.
  RC-33.81 runs both laws together over 1,382 hours of a real unit, a January and a July, foretold in two stamped steps. With nothing set the steam is missed by 0.88 and 1.47 K where 1.5 were allowed. Set on January, July's steam is missed by 1.18 K where 0.8 were, its power by 4.5 in 100 where 3 were, and the cost of the warm water by 43 in 100 where 15 were. One of six forecasts held, and both levels stay. The rule had mixed two heat meters of the plant that disagree.
  RC-33.82 gives the refinery's own turbine a condenser of 888 tubes a pass in place of a fixed 0.05 bar, and runs it with the cooling tower through every hour of 2019 in Detroit's air: warm water costs 1.40 GWh, and in the warmest hour 0.93 of 10.53 MW. Its law was foretold and stamped for a third plant, Qinshan: the coefficient within 11.6 in 100 where 15 were allowed, the pressure 0.205 kPa off where 0.2 were, and an informed guess was better. Level 2 stays.
  RC-33.83 gives the two places that are colder than the cooling water a loop of propane: 1.94 MW of cold for 447 kW, 4.51 GWh over 2019. The law of its compressor was foretold and stamped. Two measured heat pumps are hit within 5.4 and 13.0 in 100 where 15 were allowed, thirteen machines of a maker's list are missed by 23.8 where 10 were, and three simpler guesses are nearer there. Level 1. It also found that FORL's books of a drum count heat and work together, which is worth 72 kW at the colder of the two places.
  RC-33.84 makes the crude a choice: Leona, or Leona with up to 36 in 100 of Merey in the usual hour, in a refinery that stays as it was built. FORL ends there because it has no measurement for less oil over the hydrotreater's bed. The rule that a mixture adds up was foretold for twelve measured blends, stamped and missed: yields by 1.8 wt% where 0.9 was allowed, densities by 0.018 g/cm³ where 0.002. Three samples seem not to hold what their label says, and the rule fails without them too. Level 1 twice. A day takes 1.15 times as long as before where the rule allowed 1.1: nine of its 24 hours go round in circles of whole micromoles before their loops settle.
  RC-33.85 tells how thick the oils of both crude towers run, at 60 and 98.9 °C, wherever the crudes' page prints their parts. The rule for mixtures was foretold for two papers, stamped and missed: 19 measured mixtures of diesel and kerosene by 13.8 in 100 where 3 were allowed, densities by 2.0 and 4.6 kg/m³ where 1 and 2 were. 48 more viscosities agree, but the authors had calculated them with the same rule. Level 1. Mixtures of residue and cutter stock that somebody measured are still missing as a judge.
  RC-33.86 is the first part of the twin that moves and was judged by a plant: a boiler's pressure over 50 minutes, foretold and stamped for five runs of a 160 MW power station. When the fire moves, FORL misses by 9.4 in 100 of the pressure's movement at low load and by 31.6 at high load, where 25 were allowed, and all three simple guesses miss by at least 61. The answer to feed water fails, and the valve's runs stay undecided. Level 3, where 4 was the aim. The refinery's steam main can now be asked how fast it falls when the boilers lose their fire: a tenth of the pressure in 5 to 22 s, by how large the boilers are, which nobody printed.
  RC-33.88 asked the same power station where the water stands in its drum, and FAILED: the law that was foretold and stamped missed all five judgments, by 53 to 106 in 100 of the level's movement. It is not in FORL. The published law of Åström and Bell stands there instead. It misses by 26 to 73 in 100 on records that its authors knew, so it is no forecast: level 1. The refinery's boiler can be asked how far its water sinks when its fire goes out, 207 mm in five seconds with borrowed sizes. What is needed is another boiler's record.
  RC-33.89 closes the heat of the whole refinery from crude to cooling tower. 16.7 MW had come from nowhere in the first hour of its day and 5.1 MW of work had ended nowhere. A deaerator, four exchangers and two coils give that heat now, both sides differ by at most 14 W while 353 to 434 MW burn, and a second calculation finds every line and ten duties. The refinery pays with power: 5.6 MW are left on average instead of 6.4. No plant judged it, so no level rises.
  RC-33.90 lets an amine plant move, and FAILED: the CO₂ plant beside the refinery at Mongstad, foretold and stamped, was missed by 81 and 62 in 100 of its product's movement when the gas changed, where 40 were allowed. With less solvent the judgment holds (26), at rest FORL is within 3.2 in 100 but no nearer than a simple guess. Level 2, and still no unit at level 4.
  Next: a quicker way out of the loops' circles, and a law from a crude's totals to its cuts. Then the reformer's heat, and the sulfur of the naphtha, which the new unit cannot remove because the crude's books leave it out. Then the rest of the ReCAP report, which prints fuel, steam and carbon dioxide of a whole refinery with a coker and a cracker. All but five of its digits are unread, so it can judge this one by a stamped forecast. After that the electricity of the whole refinery, beside audits of ten Italian ones, with the fans of heaters, boilers and air coolers that are still missing. The tray sizes in the thesis on Bío Bío are still unread and can judge the width of a gas plant's towers.
  RC-33.11, the outside check, found no wrong number and 24 places where a text said too much or left something out. The riser lost its level 3, because a copy of another
  point beats it. Someone who had seen neither code nor results computed three columns again from their equations. The numbers agree.
- **What the first trial taught:** published kinetics do not carry over to another plant untouched. Two published sets missed one
  cracker by 10 to 16 wt% gasoline too much and by about 20 too little. With two factors fitted on one operating point, the other
  three come within 3.0 to 4.3 on average. So each unit needs a plant to fit and other points to be judged on.
- **What the second taught:** a law can fit every pressure and still hold a wrong heat. The first DEA law was 20 to 35 kJ/mol off,
  and a calorimeter showed it, not the plant. And operators who hold a product at one value hide the rate law: eight days of a
  diesel unit could not test the hydrotreater. Designed pilot runs could.
- **What the third taught:** a baseline must know what the model knows. The reformer seemed to beat "the same as last time" on one
  day, because it was told the new recycle gas. Given that gas too, the baseline wins. And a missing detail must be varied, not
  chosen: which of two published laws is better turned on a split that the paper leaves out.
- **What the fourth taught:** units that were right alone found new faults when connected. The absorber's solver lost its last
  digits on a sourer gas, a heat record began above the temperature at which it was read, and a recycle guess left a model's range on the
  way to an answer inside it. The hydrotreater's heat, worked out at 25 °C, was a fifth too small at 345 °C.
- **What the fifth taught:** a solver's patience can choose the sample: one tower came in or fell out of the survey by the number of rounds allowed. A
  record of one thing hides its cause: neither six fills of a drum nor two exchangers print why they differ, so one constant set on one of them
  carries over about as well as a copy. And a laboratory law with no plant behind it can predict nothing at all, as the published fouling rate did.
- **What the sixth taught:** a shortcut belongs to the place where it was tested. One cut for all oil above 600 °C does no harm in a crude tower, where almost none of it boils. In
  a vacuum tower's flash zone it made more than half of the miss.
- **What the seventh taught:** an assumption that everybody makes still needs a test of its own. The crude tower met its plant with one Watson factor, and it meets it as
  well without. So that agreement had said nothing about the factor.
- **Depends on:** nothing, except RC-33.9 (the seal). **Size:** XL. **Serves:** GOAL-02, 09, 12; design rule 3. **Earlier
  beads?** They ask for the unit models, not for a plant to compare them with.

### G15 No `forl` command
- **Now:** condition 8 cannot be met by anything.
- **Target:** BD-101's robot-mode slice. **Success:** as BD-101.1 states.
- **Since 2026-12-28:** `forl` in `crates/forl-cli` runs the refinery from crude and explains every refusal (RC-58), on `forl-archetype`, which holds that
  refinery as a library instead of as example programs (RC-57). It has no envelope, no authority flags, no table of verbs and no daemon.
- **Plan:** BD-101 grows in the same crate, so there is no second CLI. The three edges in G3 take BD-101.1 from depth 16 to 10.
  RC-11.2 uses the planned JSON envelope so that its season can become a verb unchanged.
- **Depends on:** G3. **Size:** L. **Serves:** GOAL-07. **Earlier beads?** Yes.

### G17 One architecture only
- **Now:** README's 117 commands print the same on x86-64 and aarch64, byte for byte (RC-04). No season has been compared.
- **Target:** the same season gives the same exact outputs and digests on both.
- **Plan:** RC-28 compares a season and repeats the speed table. BD-061 inherits the cases.
- **Success:** as stated in the target. **Depends on:** a free x86-64 worker. **Size:** S. **Serves:** GOAL-13. **Earlier
  beads?** Yes, 21 deep.

### G19 Budgets · G20 Missing crates
- G19 had needed `BUDGET-AMEND` records from the owner (BD-027). All five are signed (ADR-030 F, ADR-031 B), and `xtask loc` finds
  nothing.
- G20 is ordinary unbuilt scope with good beads. The advice was about order, and its condition is met: RC-18.5 has landed and
  RC-12.1's benchmark has read the full-size speed again.

### Methods taken from the two catalogues

The fifth ambition round (§2.5) measured what this table had assumed, and rewrote two of the three cards below. The fourth
ambition round matched the symptoms measured here against `alien-graveyard` (its source document, not only its index) and
`alien-artifact-coding`. A method had to answer a measured symptom, beat a simpler one, end in a checkable file or test, and
name its fallback. Score = impact × confidence × reuse / (effort × friction), each from 1 to 5. The scores are judgements.

| Method | Symptom | What was tried first | Score | Where |
|---|---|---|---|---|
| Betting with an exact worst case, one account per open round (§0.18) | Weeks of calendar per claim; rounds overlap | Simulated. A single account for overlapping rounds claims falsely in up to 12.7% of runs, against a limit of 5%. The new rule, with two overlapping rounds: 1.2% | 60 | RC-07 |
| Redraw all hidden fields, then halve to name the leak (group testing) | Leak tests that change one thing | Simulated. With 200 fields, 300 twins that each change one random field miss a leak 22% of the time | 60 | RC-09.3, RC-10, RC-27 |
| Exact work counts as a gate (§0.1) | Speed readings are noisy | Counted twice, identical | 60 | RC-12.1, RC-18 |
| Keep digests of unchanged values (§6.1) | 97% of full-size time under digests | Prototype for streams: 18.3 to 1.42 ms a step, every compared digest unchanged | 100 for streams, 27 for tanks | RC-18.5, RC-18.3 |
| A list of every distinct digest of a fixed run (differential test) | No pinned digest in eight crates; three faults in digest bytes unnoticed | Searched; the fault pilot | 80 | RC-12.1, RC-18 |
| Optimised build for the gate, checks on | 72% of past commits miss the gate's time limit | Timed: 478, 244 and 117 s became 71, 34 and 19 s; a rebuild 44 s became 15 to 19 s | 60 | RC-03.1 |
| Cut the month, price the stocks at the cuts (Lagrangian duality) | The exact solver overflows on a month | Simulated: valid with any prices; 3.2% above the best gain | 32 | RC-32, RC-31 |
| Count of causes seen once (Good-Turing) | A random search does not say what it may have missed | Nothing. It is a reported number; the 300 years decide when to stop | 24 | RC-19 |
| A proved ceiling from a relaxed plan and any multipliers (linear duality; Brown, Smith and Sun 2010) | A card without a yardstick; cheats nobody thought of | Read in code: `forl_opt::check` already computes such bounds exactly, given one feasible plan as well | 8 | RC-31 |
| Splitting from snapshots (rare-event simulation) | Faults rarer than 1 in 100 years | Simulated on a case with a known answer: right within 4%, and 729 times cheaper than plain runs. Expect less on a real plant. RC-19 is clean; it still waits for RC-09 | 6 | RC-30 |

The three that matter most, in full:

| | RC-18.5 a stream remembers its digest | RC-07 weekly rule | RC-31 ceiling |
|---|---|---|---|
| Change | One remembered value per stream, filled on first use | Score each week's EIA questions against the exact worst case; one account per open round, their number fixed beforehand; claim when one account reaches 20 times that number | One relaxed linear model per seed, solved in 10-day blocks (RC-32); an exact upper bound; a check of every season against it |
| Evidence | Full size: 727 stream digests a step, 98% repeats, 96% of all hashed bytes | Forecasts look 3 weeks ahead, so 3 rounds overlap | The card ranks managers but shows no limit; the search for exploits has no general test |
| Tier | S: without it the full-size speed is a thirteenth of the target | S: the rule must be frozen before the first round that counts | B |
| First step | RC-12.1's benchmark and digest list, then this one field | Freeze the rule and its power table; change no registration | One two-day case worked by hand |
| Budget, and what happens at its end | One field in one crate; stop if the digest list changes | 104 simulated weeks, 10,000 runs per case | About 0.85 s per seed, with a limit per block; then the last multipliers, reported as loose |
| Cost of being wrong | A stale digest certifies a false state: far worse than slow | A false claim of skill in public: far worse than a year's delay | A ceiling set too low accuses an honest season; one set too high only says little |
| Fallback, and its trigger | Recompute everything, when the debug check finds one difference | One round at a time with one account, if the simulation exceeds 5% | Keep the row check and print the ceiling as loose, when the best cast's share is under a third |
| Proof owed | RC-12.1's digest list identical at three sizes; remembered equals recomputed on 1,000 runs | Each of k accounts reaches 20k with probability at most 1/(20k); together at most 5% | Every season fits every row, with the plant's own rounding allowed for, so it is below the bound by arithmetic |
| Target | Full-size step from 18.3 ms to about 1.4 ms, as in the prototype | 10% better forecast: a claim after a median of 123 weeks, against 186 at today's horizon | The best cast earns at least a third of what the ceiling allows above idling |
| Main risk, and the answer | A stream changed after it was hashed: private fields, rows finished before construction, and an attack in RC-28 | Outcomes linked in ways nobody modelled: the proof needs no model of them | A rule tightened by mistake: every played season tests it. Mass and money balances are never loosened. Element balances are left out of the solver and checked on every season |
| Replaces | Recomputing on each call | A half stake against a doubled bound, one account | Nothing; there was no yardstick before |
| Way back | Revert one change; no data to migrate | A new preregistration; old rounds keep their rule | Remove a line from the card |
| Source read? | Catalogue entry §6.1 | Search extracts of Henzi and Ziegel (2022) and of Choe and Ramdas, not the papers; the proof above stands alone | Search extract only; the proof above stands alone |

None of these is a controller that reacts while running, so they cannot disturb each other. No patent search was made. The
simulations are simplified (normal errors, one tank) and live outside the repository; RC-07 and RC-30 rebuild them as tests.

Turned down, and why:

| Idea | Reason |
|---|---|
| Hash-trie maps (`im`) for histories | A shared list and a few sorted blocks as an index should do, without a new dependency. RC-18.4 asks for `im` if measurements say otherwise |
| Merkle proofs in the step digest | A chain passes. The episode log already has a Merkle range in `forl-store` |
| Letting a study add seeds until it is sure | A number of seeds fixed beforehand passes. RC-11.2 now says so |
| Erasure codes for the archive | It has one designated copy because a decision is missing, not a code. Two plain copies pass |
| Smart choice of tests for the push gate | Measured since. The simple rule, changed crates and all dependents, fits with an optimised build and one deferred program |
| Pricing stocks at every midnight and improving the prices in rounds | Looser: 5.8% above the best gain after 60 rounds, against 3.2% for 10-day blocks with none |
| A faster solver now | BD-128 owns the production solvers, and a 5-day window passes |
| Rewriting the encoder by equality search | The encoder is not the main cost. Hashing the same bytes again is |
| Lock-free structures, better caches | One thread, no contention, no cache in the profile |
| Fault injection from recorded lineage | Needs lineage records that do not exist yet. Look again after RC-30 |
| Quasi-random and multilevel sampling | Pairing and one control variate come first. Look again if 200 seeds are too few |
| Sheaves, K-theory, optimal transport | No measured symptom calls for them |

## 6. Order and dependencies

```text
now, in parallel   RC-01 build     RC-05 capture*  RC-08 rulings*   RC-13.1/.2/.3 reconcile   RC-14 goals   RC-16 stall
                      |            RC-07 weekly*      |    \________________________________________/ |
main true          RC-03.1 gate       |            RC-22 apply edges* ---> RC-26 audit <-------------+
                   RC-02 backlog   RC-06 score        |
                   RC-04 README    RC-25 re-score     +--> BD-031 ... BD-101 (CLI), BD-159 (sealed season)
                   RC-17 mutants
                      |
integrate          RC-09.1 map (now) -> RC-09 runner -> RC-10 money loop -> RC-11 season, RC-31 ceiling -> RC-27 cheats
                   RC-32 small exact model ------------------^------------------------^
                                          \-> RC-19 a year without stopping -> RC-30 rare stops
speed              RC-12.1 three sizes -> RC-18.5 streams remember -> RC-18 other steps -> RC-28 second host; RC-12.2 model
reality            BD-002 stores* -> RC-20.1 seal* -> RC-20.2 compare
twin (now)         RC-33.2 cracker, RC-33.3 .4 other units -> RC-33.12 one network -> RC-33.6 slow change -> RC-33.11 outside check
                   RC-33.1 audit names -> RC-33.8 label and retire;  RC-33.7 state for the 3D scene;  RC-33.5 more plants
visitors           RC-15.1 false statements (now) -> RC-15 documents -> RC-21 first ten minutes
close              RC-29 everything once, on both architectures, then repeat this check
```

`*` needs the owner or operator. The longest chain inside the epic is RC-01, RC-09.2, RC-09.3, RC-10.1, RC-10.2, RC-11.1,
RC-11.2, RC-11, RC-29: 9 levels. It was 12 until the fifth round. Each part now waits for the last subtask of the part before
it, not for that part's closing check, which runs beside it. The season is shown to nobody outside the project before those
checks close. The speed chain through RC-18 is just as long. Most code beads wait for RC-01. RC-09.1, RC-13.1 to .3, RC-14,
RC-15.1 and RC-16 do not.

Nothing here replaces an existing bead. RC-09 to RC-11 are provisional slices of BD-149.2, BD-159.1 and BD-101. Their output is
synthetic, `gate_eligible=false`, and no gate, claim or plan bead closes on it.

## 7. Verification plan

Every implementation bead carries its own unit tests, an end-to-end script and log fields. Five separate beads, each done by
someone who did not build the thing, check across beads, and one closes the epic.

| What could be wrong | Check | Bead |
|---|---|---|
| The gate passes bad commits, or is loosened | Thirteen planted defects of thirteen kinds, three honest commits; replay of both real breaks; a changed gate or tool configuration must still catch one planted defect per step | RC-24, RC-03.1 |
| A wrong number is edited to match the code | Independent derivation in exact integers before any edit | RC-01 |
| Tests agree but would not notice an error | 300 random mutants, 100 per crate, after a run of the unchanged tree. The pilot's survivor rate was 19%. Pooled, 0 survivors bounds the miss rate at 1.0% and 5 at 3.5%; for one crate, 3.0% and 10.2% (exact, one-sided 95%) | RC-17 |
| Scores were chosen after the fact | Second scorer written from the frozen rules; three tampering cases | RC-25 |
| Weekly looks inflate the evidence | A wager fixed beforehand; 10,000 simulations at equal skill, with two and three overlapping rounds, claim falsely at most 5% of the time. A single account must fail that test | RC-07 |
| The planner reads hidden truth | 300 twin worlds in each of three arrangements, for an idle and a moving actor; zero changes in 300 bounds the leak rate below 1% at 95%. A leaky control must be caught, and halving must name the leak | RC-09.3, RC-10.2, RC-27 |
| A manager looks good by emptying the tanks | Every stock, crude and intermediates included, has a value line by a rule fixed before the run; selling at that value or keeping gives the same result | RC-10.2 |
| Luck is mistaken for skill | Common draws, drift-free prices, a control variate cross-fitted over two halves of the seeds, coverage checked on known effects | RC-11 |
| Speed is extrapolated too far | Largest plants held out. The interval is guaranteed only for plants drawn at random like its calibration plants, so for larger ones it is a check. Repeat on x86-64 | RC-12.2, RC-28 |
| A cheaper digest misses a change | The list of every distinct digest of a fixed run: none may be missing afterwards, and new ones belong only to the types stored. Every field of every covered type changed in 20 random states, from scratch and through every method that can change it; stored equals recomputed on 1,000 runs | RC-12.1, RC-18.3 to RC-18.5, RC-28 |
| The gate is too slow, so people go round it | Replay of the code commits since 2026-11-28: at least 90% under 3 minutes | RC-03.1 |
| Cutting the month sets the ceiling too low | For months of 10 days, two blocks never fall below the one exact optimum, with good, random and zero prices | RC-32 |
| A season creates material or money | Its flows satisfy every balance exactly and every yield row within the plant's rounding, and its booked result equals those flows at the seed's prices; no season passes its proved ceiling | RC-31, RC-27 |
| A rare stop is taken for none | Splitting from snapshots, tested first on a case with a known exact answer | RC-30 |
| A ruled plan change loses work | The multiset of all acceptance criteria is compared before and after | RC-22, RC-26 |
| Parts pass alone and fail together | One run of every script on one commit, both architectures, by an outsider | RC-29 |

## 8. What each revision changed

| Revision | Changed |
|---|---|
| First pass | 13 goals, 5 structural reasons, 16 beads |
| Ambition 1: leave nothing out | Full checklist (goals, scenarios, bets, domains, anti-goals, README). Eight-condition matrix, stub audit, profile. New gaps: mutation strength, long runs, real data, visitors, digest cost. Subtasks, five outside checks and a closing bead |
| Ambition 2: use what the project already knows | Its two real breaks test the gate, so no toy defect is needed. Landed crates show which plan edges are not technical. Contracts are compared on paper before code. One season harness serves speed, endurance, cheating and the demonstration |
| Ambition 3: better mathematics | Minimum cut and work-over-span on the bead graph. Betting evidence for weekly forecasts. Twin-world noninterference with an exact bound. Shapley shares with their order range. Split-sample control variates. Conformal intervals for speed. Two-level digest trees |
| Ambition 4: the two catalogues | The mathematics of round 3 was written from memory. This round used `alien-graveyard` and `alien-artifact-coding`, with measurements and simulations of FORL's own cases. It added RC-18.4, RC-30 and RC-31, changed 15 others, and turned down ten ideas (end of §5). It also found three errors in the earlier plan. The weekly bet was not valid for overlapping rounds. RC-18.3 planned a new digest format for tanks that already have the right one. The speed interval was to be calibrated on designed points, for which its guarantee does not hold |
| Ambition 5: test the plan's own assumptions | Four assumptions, four rules fixed beforehand, four failures (§2.5). It added RC-18.5 and RC-32, changed 23 beads, and cut the longest chain from 12 levels to 9 |
| Refinement (§72 rules applied to every bead) | Round 1: consistency checks by script. Round 2: a reader who had not seen the work checked about 60 facts and raised 23 findings; all were verified and accepted. The largest: weekly forecasts no longer wait for round 1, the first real assay comes from a source that has cut data, speed readings are upper bounds, and a fourth owner decision was missing. Round 3: every criterion read for ones that cannot fail. The push gate now judges a commit by the gate on `origin/main`, so a commit cannot loosen its own check. Round 4: read as an implementer. The archived assays never measured carbon, hydrogen or metals, so those are tagged as estimates; the price generator has provably zero drift; a stale README block is a nightly finding and not a blocked push. Round 5: the same outside reader again, 18 more findings, all accepted. The gate could still have been loosened by a commit that deletes a step; season profit ignored stock left in the tanks; the false README statements waited for the build fix for no reason; and this document had called the season chain serial, when it is only without slack. Round 6: a third outside look at the edits only, 8 findings, all accepted. One of my own fixes had tied the integration chain to an owner ruling, a gate could be weakened through a configuration file, and stock had no price for crude and intermediates. Round 7: own read of the most-edited beads, 3 small faults. Round 8: every criterion of all 50 beads read again; nothing left to change. Round 9, after ambition 4: the outside reader again, 20 findings, all accepted. The weekly rule mixed EIA and CER questions that resolve weeks apart, a full redraw of hidden fields would have ended the leak test at the first honest measurement, the ceiling ignored that the plant rounds its yields, and RC-30 had a budget too small for its own criteria. RC-30 is now parked. Round 10: own read of every changed bead, 3 faults. Round 11: the outside reader on the corrections, 10 findings, all accepted. An idle actor can never receive a refusal, so the leak test could not find the leak planted in one. RC-18.4 had missed three growing histories. A round with a failed capture must count as a loss, or the 5% limit fails. Round 12, after ambition 5: own read of the new beads, 3 faults. Round 13: the outside reader on the changes, 20 findings, all accepted. The sizes quoted for the exact solver belonged to a simpler model than the one a proof needs, so the right one was measured. The full-size speed had been read with the toy's narrow streams. A commit could have switched off overflow checks in the gate's own build, or listed a slow test and broken it in the next commit. Round 14: own read of the corrected beads, 3 faults. Round 15: the outside reader on the corrections, 8 problems, all accepted. A sentence about cuts could have been read as leaving a delivery out, which would make the ceiling too low, and a red test could have been turned green by deleting it. Round 16: the same reader on those fixes, 4 small points; the rule against vanishing tests had no scope and would have refused nearly every commit. Round 17: own read and all script checks; nothing left to change. |
| The twin (2026-12-22, at the owner's request) | Added G21 and RC-33 with eleven parts, and a twelfth on the same day for the tested units in one network. The first check of named models against their publications found two wrong out of four. The plan had assumed that a card with an author's name carried that author's formula, and no earlier bead tested it. |
| The refinery behind the gym (2026-12-25) | Added RC-34. RC-09's runner and RC-33's refinery were both finished, and no bead joined them before BD-149.2. Then RC-35: RC-32's exact planner runs it, and each month gets a proved ceiling |
| The month for everybody (2026-12-26) | Added RC-40. Only somebody with a Rust toolchain could play the refinery's month. The same program now starts from kept hours, so the website can run it in a visitor's browser |
| Luck beside skill (2026-12-26) | Added RC-41. The plan defines what of a result is luck (37.4a and b), and nothing computed it. The refinery's month knows its own prices' law, so there the split is exact |
| An agent at the refinery (2026-12-26) | Added RC-49. No AI agent had ever played anything in FORL, because the game speaks over pipes and agents call tools. BD-200's server waits behind a dozen beads. A script of one file is enough for the refinery's month, and it goes when BD-200 can play one |
| Holes in the rules (2026-12-26) | Added RC-50. The month paid for full tanks since RC-34, and it was found by chance. BD-209's search waits behind the planted cheats and the gym, and the refinery's month needs neither. A first slice looks for holes now |
| The month's last day (2026-12-26) | Added RC-48, a first slice of BD-163. The tanks counted the usual prices when a month was over, and a planner that keeps what is cheap was paid for it as if it were not. BD-163 asks for prices that the market shows, and for a check that needs none. A ton counts now what it fetched on the last morning. A full tank still counts a little too much when prices are high, and a little too little when they are low. The evidence of RC-34 to RC-46 was played by the older rule |
| Corrections made on the way | The failing tests' causes were found to be older than the tests. An early count that no example states its lane came from a faulty search and was withdrawn: 90 of 113 outputs do |

## 9. What only the owner can do

| By | Decision or action | State on 2026-12-22, or on the day it names | If nothing more happens |
|---|---|---|---|
| Done on 2026-12-29 | Name an off-site store for the archive (BD-002, OPEN-DATA-03) | Default. Met since 2026-12-29: the owner's workstation and a server that the owner rents each hold every registered file (ADR-031 A) | BD-289's recorded copy run and the check from a second machine (BD-038) are still to come |
| 2026-12-24 | Rule on files the publisher cannot serve (WK0 gap rule) | Ruled: ADR-030 E. Applied: a second client confirmed all 26 files gone, and 9 have an Internet Archive copy | Nothing is lost. Four NEI files are gone in the same way, but the ruling did not name them |
| 2026-12-31 | Allow the last EP 724 sweep (`scripts/e2e/bd_003_ep724.sh`) | Allowed. It runs on 30 or 31 December | The final 2026 state of that docket is not recorded |
| Now | Allow the round-1 captures (RC-05) | Allowed and under way. 11 of 14 questions are scored | Three CER questions stay open until the file with their week is fetched. The later that is, the weaker the proof of what was published first |
| Now | Allow the weekly forecast round, and choose its host (RC-07) | Ruled: ADR-030 H. It waits for the EIA key | One more round is lost every week |
| Now | Rule A to D (RC-08) | Ruled: ADR-030 A, B, C, D | - |
| Now | Sign `BUDGET-AMEND` (BD-027) | Ruled: ADR-030 F. Three more limits rose on 2026-12-29 (ADR-031 B). The share of checking code is under its 15% cap now, and the cap stays | - |
| Soon | Choose the remedy for five refusals whose verb comes later than the refusal (ADR-030, limits of B) | Default | `xtask lint fix-routes` keeps five findings, and BD-196.3 cannot close |
| Done on 2026-12-29 | Name the build orchestrator (BD-026) | Ruled: ADR-031 C. It is `dsr` | BD-026 stays open until its lanes run |
| Soon | Confirm the reading of plan §49.3, and rule on errata E-WK0-01 and E-WK0-02 | Default | One RC-01 test and two dependency cells rest on the lead's reading |
| Soon | Register `forl-world` as a raiser of 903 `work_budget_exhausted` (RC-09.1, `docs/delivery/gym_contract_map.md` R1) | Default | The first world runner passes on the 903 of `forl-flowsheet`, also when the work ran out between two intervals |
| After an off-site store is named | Allow the first seal on archive data (RC-20.1) | Default | No comparison with real crudes or official statistics |

The options, counts and results are in `docs/owner/wk0_rulings.md`.

## 10. How to tell that it worked

1. `main` compiles at every commit on `origin/main`, shown by receipts, for 30 days.
2. A bead in the M0/M1 closure closes at least every 14 days.
3. One command runs a paired 30-day season, and a newcomer can say from its card which cast did best and why.
4. Round 1 is scored in public, and no weekly round has been missed since RC-07 started.
5. The speed at full plant size is above 300 as an upper bound, and predicted with an interval, before more unit models are
   written.
6. Three units predict plant points that did not set them, and `docs/twin.md` states the error of each.
7. RC-29 repeats this check and shows every number in §2 beside its new value, including those that got worse.
