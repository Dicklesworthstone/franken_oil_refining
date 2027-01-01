# FrankenOilRefining (FORL)

FrankenOilRefining is a planned bottom-up simulation system and gym for every management decision in oil refining:
crude choice to capital allocation, unit targets to turnarounds, contracts to compliance, one refinery to a whole
refining company. It is designed to be written in pure, memory-safe Rust on asupersync, the franken suite, FrankenSim
and franken_accounting, so that AI agents can run whole refining companies end to end and be measured honestly while
they do it.

Four rules shape the whole design:

- **Exact physical accounting.** Every reported flow, inventory and transfer decomposes into exact integer
  element-amount ledger entries.
- **Sealed truth.** The simulated world's ground truth is sealed from the agents it scores.
- **Evidence on every number.** Every number carries its evidence lane and provenance.
- **Frozen forecasts.** Every forecast is frozen before the outcome is known and scored afterwards.

FORL is a sibling of FrankenSim, FrankenMining, FrankenAccounting and FrankenChemistry. It consumes them and never
forks them.

## Start here

You need git and [Rust](https://rustup.rs). The first command fetches the pinned compiler and the libraries. After that,
a Mac with 14 cores built and ran all three in under two minutes.

```sh
git clone https://github.com/Dicklesworthstone/franken_oil_refining && cd franken_oil_refining
cargo run --release --locked -p forl-flowsheet --example l0_conversion -- naphtha 0 2500000 225124
cargo run --release --locked -p forl-opt --example landing_policy -- 1
cargo run --release --locked -p forl-world --example provisional_card -- card 20 30 8 weekly
```

1. **Exact books, and a refusal that says why.** This cracking unit needs 225,125 J of heat and is offered 225,124. It
   refuses with a code and both numbers: `refusal Some(111): UtilityCapacity { … used_j: 225125, maximum_j: 225124 }`.
   Offer it 225125 and it runs, and prints what left the plant and what each part of it weighs.
2. **A plan that comes with its proof.** A buyer books a cargo before anybody knows the tide. The plan earns 42.5 on
   average. `optimality_proved=true` means that a [checker](crates/forl-opt/src/check.rs), which trusts nothing the
   solver says, found that no plan does better. With `2` in place of `1` the tide report comes a day later, and the
   same booking earns 15.
3. **Five managers, the same 20 months.** They run one small made-up plant and meet the same cargoes, outages and
   prices. The card says who earned the most, how much of it was luck, and what the best possible play would have
   brought. The planner earns 268.72 cents a month, a simple rule 263.22, and giving no orders 23.65.

**The refinery from crude has a command of its own:**

```sh
cargo install --locked --path crates/forl-cli --features refinery,month
forl refinery hour --diesel 920
forl refinery air
forl refinery limits
forl refinery crude
forl refinery sulfur
forl month play
```

The second line runs one hour of an invented refinery on Leona crude, with 8% less diesel drawn from the crude tower than
usual. It prints what leaves the site, its steam and power, what the units do inside, and the books, where lost atoms and
lost heat have to be 0. The third says what goes up each chimney. The fourth says how near each unit
runs to what would stop it, the nearest first. The fifth says what a barrel of a heavier
crude may cost there beside the usual one, at real prices of 1983 to 2022. The sixth stops one of the two sulfur trains and
says how far the crude has to come down. The last hands you that refinery for a
made-up month of ships, tanks and prices, in tables at a terminal and in lines of JSON for a program, and `forl month help` has the rules. `forl` alone lists the rest. Ask for a setting
that a unit's law does not cover, such as `--diesel 800`, and it refuses with a code; `forl refusal 106` says what that
one means.

**What works today (2026-12-28):** small made-up plants with exact books, plans with proofs, and a made-up month that
five managers play behind the gym's contract. Your own program can play it too, over standard input and output, with the
`provisional_play` example of `forl-world`
([how](crates/forl-world/CONTRACT.md#a-round-with-a-time-limit-and-a-player-from-outside-rc-134)). It can also run the
refinery from crude for a month: set three flows of the crude tower, ask what an hour would make, and sell from the tanks
([`refinery_month`](crates/forl-world/CONTRACT.md#a-month-at-the-refinery-from-crude-rc-34)). Its ships, tanks and prices
are invented. At the end it reads what it earned, what FORL's own planner earned, and a proved ceiling: what nobody could
have passed with the settings of the planner's menu and those that it ran itself. An AI agent plays the same month through
the Model Context Protocol, with three tools and nothing to install but Python
([`refinery_mcp.py`](crates/forl-world/CONTRACT.md#an-ai-agent-at-the-refinery-rc-49)). A
[short Python program](scripts/verify/check_month.py) that shares no code with FORL plays such a month again and proves
its ceiling, so nobody has to take the solver's word for it. Several unit models are
held against records of real plants, among them a crude tower, a cracker's riser, a catalytic reformer, a hydrotreater
and a steam reformer's tubes. [`docs/twin.md`](docs/twin.md) says how far each one misses, and which units are invented.

**What does not work:** `forl` knows the refinery, its month and the refusals and nothing else yet, and there is no whole company to
run and no scored season. The plants are
synthetic and nothing is calibrated, so take no number from here to a real plant. The largest gaps, and the order in which
they are worked on, are in [`docs/delivery/bridge_plan.md`](docs/delivery/bridge_plan.md).

## Where the project stands

<!-- status:begin blake3:b06749f2c1acd6ca062f4410fa7f1262e85c84bbab796ba4c2abd009641b3b38 -->
Worked out from the tracker, `registries/goals.toml` and the gate runs on record by `xtask lint docs --write`. Do not edit it by hand.

| Work items (beads) | Closed | In progress | Open | Deferred |
|---|---|---|---|---|
| Plan, phase WK0 | 26 | 12 | 12 | 0 |
| Plan, phase M0 | 4 | 6 | 100 | 1 |
| Plan, phase M1 | 0 | 1 | 215 | 1 |
| Plan, phase M2 | 0 | 0 | 33 | 2 |
| Plan, phase M2-PUBLIC | 0 | 0 | 8 | 0 |
| Plan, phase M2-PILOT | 0 | 0 | 0 | 9 |
| Plan, phase M3 | 0 | 0 | 53 | 5 |
| Plan, phase M4 | 0 | 0 | 41 | 0 |
| Plan, phase M5 | 0 | 0 | 19 | 5 |
| Plan, phase M6 | 0 | 0 | 18 | 0 |
| Plan, all phases | 30 | 19 | 499 | 23 |
| [Bridge plan](docs/delivery/bridge_plan.md) | 154 | 14 | 25 | 0 |

Newest run on record of each gate: G-WS-01 `pass` (2026-12-03T21:41:50Z). No other gate has a run on record.

<details>
<summary>How far each goal, scenario, bet and anti-goal of the plan has come</summary>

| Id | What is asked for | First proof | State | Beads closed | Gates passed |
|---|---|---|---|---|---|
| GOAL-01 | Every management domain has typed decisions, a data model and a gate | M1 | designed | 0 of 1 | no gate |
| GOAL-02 | Every reported physical quantity adds up from whole amounts of each element | M0 | slice landed: 100,000 steps through cracker, reformer and coker close exactly in five elements; other units and tanks are not in that chain | 0 of 2 | 0 of 2 |
| GOAL-03 | The truth stays sealed, and agents plan with a model fitted from what they can see | M1 | slice landed: the refinery's month can hide how active a catalyst is, behind a type that opens only with a reader's credential; a planner learns that one number from the lab, and a plain rule earns as much. Nobody fits a whole model yet | 1 of 4 | 0 of 1 |
| GOAL-04 | An honest gym: paired seasons, baselines, planted cheats, and requirements before value | M1 | slice landed: a made-up month of one small plant, played by five managers through the gym's contract, where the planner beats a simple rule by 1.6% if prices and barges are told a week ahead; and a month of the refinery from crude, which any program can play over two pipes, where a planner reaches 87% of a proved ceiling and full tanks count what the market pays | 7 of 18 | 0 of 10 |
| GOAL-05 | A whole company run by agents in the gym, every seat, from one site to many | M1 | slice landed: one manager of one made-up plant; no company | 1 of 4 | 0 of 2 |
| GOAL-06 | A staged path into a real company, where certain acts always stay with people | M0 | gated | 0 of 8 | 0 of 6 |
| GOAL-07 | Agents can read it: one set of commands on every surface, and refusals that teach | M1 | slice landed: an AI agent plays a month at the refinery from crude through three tools, and a morning with a wrong order does not begin and says why; the `forl` command runs an hour, a day or a year of that refinery and says of every refusal code what helps; one script for one game and one command, no registry of commands that both share | 2 of 8 | 0 of 5 |
| GOAL-08 | Every number says how well it is known, and forecasts are frozen before the outcome | M0 | slice landed: 14 public forecasts stand under two independent time stamps each, and eleven of them are scored, misses included: better than the season's guess on 6 and than persistence on 2, which is one week and no proof; each unit of the refinery says on which of five levels it stands, from invented to moving like a real one | 2 of 6 | 0 of 1 |
| GOAL-09 | The free public record of the United States and Canada, archived, matched up and used | WK0 | gated | 0 of 4 | 0 of 4 |
| GOAL-10 | A catalogue of refining materials in FrankenSim's own format, without a fork | M0 | gated | 0 of 4 | 0 of 3 |
| GOAL-11 | Value is measured, never asserted | M1 | slice landed: what planning is worth in the refinery's month, over a hundred paired months and with its error: reading the lab brings 4.38 million made-up dollars a month, as a forecast had said that was stamped before, and a model of the catalyst adds nothing to the best plain rule that reads the same lab | 2 of 6 | 0 of 3 |
| GOAL-12 | Every level of physical detail designed, and each let in unit by unit on evidence | M1 | gated | 0 of 8 | 0 of 8 |
| GOAL-13 | The same run gives the same bytes anywhere, and outsiders can check it | M0 | slice landed: the digests of three generated plants agree on two architectures, and a season's with 1 and 8 workers; no outsider can check them yet | 0 of 7 | 0 of 6 |
| NS-01 | A crude trader values an opportunity crude term by term, with its uncertainty | M1 | slice landed: a parcel of a heavy crude is priced on the whole refinery, in terms that add up, between proven bounds and with a range for papers that are wrong, at made-up prices; at real prices a command says what a barrel of it may cost, and the market did not follow that in a blind test; freight is missing | 2 of 4 | 0 of 2 |
| NS-02 | A planner closes the month and sees where plan and plant went apart | M1 | slice landed: a made-up month at the refinery from crude is closed: what its planner had expected on the first morning, what it earned, and what prices, yields, amounts and days did; no meters and nothing to reconcile | 1 of 4 | 0 of 2 |
| NS-03 | A blender sees the quality given away, and a person releases each certificate | M1 | slice landed: the diesel of a month is sampled and released tank by tank, a stale or used-up release is refused, and the sulfur given away is shown with what it was worth; no person releases, and nobody blends | 1 of 4 | 0 of 2 |
| NS-04 | A researcher tests an agent on a declared battery and gets a result with its error | M1 | slice landed: any program, and since RC-49 an AI agent, can play a declared set of months at the refinery from crude and gets the difference to a declared rival with its 95% interval; one machine, nothing signed, no seeds held back by a server | 1 of 5 | 0 of 3 |
| NS-05 | A speculating agent earns nothing from luck | M1 | slice landed: the refinery's month says how much of each result was luck, by the law of its own prices, and names a player that had more than chance gives; no position limits and no board | 1 of 3 | 0 of 1 |
| NS-06 | A reliability engineer defers work knowing the hidden wear it risks | M4 | gated | 0 of 4 | 0 of 4; 1 without a predicate |
| NS-07 | A turnaround manager plans scope, timing and execution as one plan | M4 | gated | 0 of 3 | 0 of 4; 1 without a predicate |
| NS-08 | A public-data analyst gets an archive, an atlas and a ledger of scored forecasts | WK0 | gated | 0 of 5 | 0 of 5 |
| NS-09 | A compliance manager has fuel-credit obligations in every netback, under dated rules | M1 | slice landed: the renewable fuel percentages of 2025 to 2027 are dated rules, and a made-up month at the refinery says what its gasoline owes and what that costs at the least; no netback charges it yet | 1 of 5 | 0 of 4 |
| NS-10 | A controller closes the books from the same movements that operations recorded | M1 | slice landed: a month at the refinery is journaled from its ships, runs and sales alone, and every tank closes to what it holds; no tickets, no title and no accounting rules yet | 1 of 4 | 0 of 4 |
| NS-11 | A capital allocator weighs a renewable-diesel conversion over ten to twenty years | M2-PUBLIC | gated | 0 of 3 | 0 of 2 |
| NS-12 | Agents run a whole synthetic refining company | M3 | gated | 0 of 2 | 0 of 1 |
| NS-13 | A real refiner adopts agents, one step at a time | M2-PILOT | gated | 0 of 3 | 0 of 3 |
| NS-14 | Specialty refiners get their own plants, customers and approvals | M2-PUBLIC | gated | 0 of 2 | 0 of 1 |
| NS-15 | An agent prepares a management-of-change package, and a qualified person approves it | M2-PILOT | slice landed, not described yet | 1 of 2 | no gate |
| NS-16 | An outsider checks a result offline without trusting this project | M6 | slice landed: a page of plain Python replays a made-up month at the refinery and proves what nobody could have earned beyond, without any code of FORL; nothing is signed yet, and no outsider has tried it | 1 of 6 | 0 of 4 |
| NS-17 | The owner sees how far each requested capability has come | WK0 | slice landed: one table of the plan's goals, scenarios, bets and anti-goals with their beads, gates and state; no view of single capabilities | 1 of 2 | no gate |
| BET-01 | Cuts of 5 °C, with the naphtha resolved by molecule type, are fine enough for decisions | M1 | gated | 0 of 3 | 0 of 3 |
| BET-02 | The simulator runs 300 refinery-years an hour on one core | M0 | slice landed: 144, on a generated plant of the size that the gate asks for | 1 of 6 | 0 of 3 |
| BET-03 | Pairing seasons cuts the variance twentyfold for planning decisions driven by price | M1 | designed | 0 of 1 | no gate |
| BET-04 | Agents can learn to close planted gaps between plan and plant | M2 | designed | 0 of 1 | no gate |
| BET-05 | A planner fitted from the plant is wrong by about as much as planners in industry | M1 | gated | 0 of 3 | 0 of 1 |
| BET-06 | The solver we already have is fast enough for a rolling plan | M0 | designed | 0 of 2 | no gate |
| BET-07 | A model in three regimes covers next year's crack spreads | M1 | designed | 0 of 1 | no gate |
| BET-08 | Anchoring plants in public data changes who ranks first | M1 | gated | 0 of 2 | 0 of 2 |
| BET-09 | The crude valuation foretells what refiners import better than simpler rules | M1 | gated | 0 of 1 | 0 of 1 |
| BET-10 | Standing orders lose little against acting daily, at 15% of the tokens | M2 | designed | 0 of 1 | no gate |
| BET-11 | A surface that starts from questions saves a quarter of the tokens | M1 | gated | 0 of 1 | 0 of 1 |
| BET-12 | The surface alone can teach an agent restraint | M1 | gated | 0 of 1 | 0 of 1 |
| BET-13 | Losses from stale or unshared limits can be traced to their cause | M1 | gated | 0 of 3 | 0 of 1 |
| BET-14a | Companies will let agents write to the project's own ledger | M2-PILOT | gated | 0 of 1 | 0 of 1 |
| BET-14b | Companies will let agents write to lab and maintenance systems | M5 | designed | 0 of 1 | no gate |
| BET-15 | The checks catch real defects and are no ceremony | M1 | slice landed: of 285 planted faults that matter 64 went unnoticed; 63 are noticed now | 1 of 4 | 0 of 1 |
| BET-16 | An automatic search finds loopholes that the planted cheats miss | M1 | slice landed: a search found both holes that another agent had planted in the refinery's month; the bet's own comparison, beside the planted cheats, has not been run | 0 of 1 | no gate |
| BET-17 | Language models do not recognise disguised history | M3 | gated | 0 of 3 | 0 of 2 |
| BET-18 | A cap on work far ahead stops drift without stalling the project | M0 | slice landed: a stall shows in the tracker alone; the first one, of 2026-12-18, had gone unseen | 1 of 3 | 0 of 1 |
| BET-19 | Finer chemistry changes at least one ranking that the simpler models get wrong | M4 | gated | 0 of 2 | 0 of 1 |
| BET-20 | A company of agents beats the optimising baseline company | M5 | gated | 0 of 1 | 0 of 1 |
| ANTIGOAL-01 | Never: a number that looks measured but is not | M0 | gated | 0 of 2 | 0 of 1 |
| ANTIGOAL-02 | Never: a leaderboard that rewards luck, a broken rule or a hole in the world | M1 | slice landed: five dishonest agents gained nothing over the made-up month | 1 of 4 | 0 of 2 |
| ANTIGOAL-03 | Never: a gate that passes on ceremony | M0 | gated | 0 of 4 | 0 of 1 |
| ANTIGOAL-04 | Never: late work that eats the effort while the first gates are red | M0 | slice landed: a stall and work that is far ahead show in the tracker | 1 of 4 | 0 of 1 |
| ANTIGOAL-05 | Never: agents that learn price collusion which someone could use | M2-PILOT | gated | 0 of 3 | 0 of 3 |
| ANTIGOAL-06 | Never: the hidden truth leaking to the agents it scores | M1 | slice landed: 300 pairs of made-up worlds that differ in secret look the same to an agent; one leak that they missed is closed | 2 of 4 | 0 of 2 |
| ANTIGOAL-07 | Never: an approval in the gym that counts in the real world, or a path to plant control | M0 | gated | 0 of 4 | 0 of 2 |
| ANTIGOAL-08 | Never: confidential or licensed data leaving its walls | M0 | gated | 0 of 4 | 0 of 2 |
| ANTIGOAL-09 | Never: a requested capability dropped without a word | WK0 | slice landed: a goal, scenario, bet or anti-goal of the plan without a row is a finding; a capability below them is not looked for | 1 of 2 | no gate |

60 rows: 0 scored, 26 with a slice landed, 27 with a gate but no slice, 7 with neither. No gate decides 11 of them.

</details>
<!-- status:end -->

### The parts of it, one by one

Phase WK0 (week 0). This repository holds:

- the comprehensive design plan, and the generators and checkers that keep it consistent;
- the plan converted into a dependency graph of 633 implementation tasks ("beads");
- the first WK0 work: the public-corpus archive captures, the owner-ruling packet, the forecast-ledger skeleton,
  the Cargo workspace skeleton (Commit 1, BD-021), the registry-lock ADR drafts (BD-020) and the first public
  forecast registrations (BD-015): 14 counted, uncalibrated entries across three families, each with two RFC 3161
  receipts. Eleven of them resolve on EIA's weekly report of 2026-12-16, which was captured on 2026-12-22. The
  three Canadian ones wait for the regulator's file, which runs five to six weeks behind. The eleven are
  scored, misses included, in
  [`docs/forecast/round_1_results.md`](docs/forecast/round_1_results.md): the forecast beat its seasonal baseline
  on 6 and simple persistence on 2. One week is one observation, so this shows no skill either way;
- the delivery documents: the watch list (BD-019), the human budget (BD-018), the counsel packet (BD-342) and the
  pilot packet (BD-016);
- workspace checks in `xtask`, among them:
  - `lint deps` over the 75-row crate registry (BD-023);
  - `lint close-reasons`, the close-reason policy that every bead close must pass (BD-022);
  - `check-deps` (BD-025): the L-5 crate and feature bans, the L-10 one-package-id rule and the FE-17 allow-list of
    non-suite crates (`deny.toml`, `registries/deps_allowlist.toml`);
  - `lint milestone` (BD-024): per-milestone closure over `registries/milestones.toml`, with the WK0 isolated build;
  - `lint refusals` (BD-031, INV-OWN-07): every refusal code, subcase and raiser the crates use, checked against
    `registries/refusals.toml`, plus the generated catalogue's freshness and the registry's clamp and exit-family
    rules. It passes on the live tree since the owner's ruling of 2026-12-22
    ([ADR-030](docs/adr/ADR-030-wk0-owner-rulings.md)). It is not in G-WS-01.

  `xtask lint all --gate G-WS-01` runs every lint online at the current milestone from one roster (`xtask lint
  --list`) and writes the G-WS-01 `GateRunRef`. BD-021 to BD-025 are closed, with receipts for x86-64 and
  aarch64. BD-031 is closed too. `registries/gates.toml` holds the plan's 252 gates (BD-086, still open);
- the registry parsers (BD-032). `forl-registry` reads every `registries/*.toml` from bytes into typed rows, with the
  §60.9 id grammar and BD-001's Day-1 owner-ruling check compiled in. A failing row is a 902 `registry_load_rejected`
  that names the file, row and lint id. `xtask lint registries` runs the same load check from CI. 10⁴ fuzzed inputs
  per registry give typed errors and no panic. `forl-store` reads the files and hands it the bytes, which is the S1
  half of the split (BD-034.2, partial). It is not closed: BD-002 blocks it;
- `forl-store`'s source vintages and migration lock (BD-034.2, partial). A vintage is an append-only record over CAS
  bytes, read back first, and never overwrites an earlier one; as-of reads replay the log. The migration lock (§62.1,
  ADR-017) keeps every durable schema provisional: a freeze refuses 304 `freeze_without_ruling` until OPEN-OWN-18
  and OPEN-R1-04 are ruled, and after a freeze a layout change needs a migration record (502
  `schema_change_without_migration`). The in-memory index is rebuilt from the log with a canonical digest. It is the
  KILL-STORE-01 fallback, and it is the read path while no fsqlite candidate is admitted. A parity check names the
  first table and key where a live index and its rebuild differ, and as-of reads replay into a fresh index. A read
  issued after an append is acknowledged, but before the projection is published, replays the acknowledged tail.
  The fsqlite backend and checkpoint digests are not built yet;
- the rights layer, source catalogue and WK0 archive types of `forl-src` (BD-035, partial). It implements §49.3's
  licence obligations, lane admission, the
  monotone `RightsOps::derive` (508 on a pack of restricted data, 509 on a fit of reference-only data or a
  redistributed derivative), rule 5's publication check with the guard's 513, and affirmative use grants
  (`use_decision`: 508 `use_grant_missing` or `use_action_not_granted`, 514 after a terms change). Its 18 tests
  include a 10⁴-case monotonicity property, both quarantine-grantee cases and the S0 closure of
  `publishable_public`. `registries/sources.toml` holds the
  242 RR5 sources with Appendix I's D10-v2 rights, imported mechanically and checked against Appendix I's count
  table. A source with no row is 508 `UncataloguedSource`, and each of the 72 unknown-terms rows gets the
  quarantine-capture default grant. BD-002's WK0 captures (`registries/archive_snapshots.toml`) decode into typed
  `ArchiveSnapshot`s, and every archived source is checked against the catalogue. A test holds the catalogue decode
  and forl-registry's parser to the same tokens. Source vintages are recorded through `forl-store` only for
  catalogued sources, each labelled with its row's rights, so an unknown-terms row's vintage stays in quarantine.
  §49.2's typed cadence and access fields and the e2e script are not built yet, so the bead stays open;
- the material and network crates (`forl-basis`, `forl-stream`, `forl-balance`, `forl-thermo-bridge`,
  `forl-unitops`, `forl-flowsheet`), from a parallel stream. They cover unit kernels for distillation, flashes, heat
  recovery, the desalter, gas plants, hydrotreating, amine contact and regeneration, sour-water stripping, SMR
  and PSA, oxygen-limited combustion, fuel-gas dispatch and fired heating, Claus sulfur recovery, and tail-gas
  hydrogenation/hydrolysis, composed into audited networks. At `e9ae734` the workspace compiles and all 925 of
  its tests pass on an x86-64 rch worker, including the treatment and fuel-utility networks on their first run.
  The unit-operation beads stay open until each is checked against its acceptance criteria;
- the FrankenSim leaf-closure receipt tooling (BD-028): `xtask receipt verify-fsleaf` and
  `scripts/e2e/bd_028_fsleaf.sh`, which runs `cargo test` for the 13 FrankenSim crates FORL imports at each candidate
  revision. Revision `3a08c11013` passes all 13 crates on x86-64 and on aarch64. The other two candidates each
  fail an arm, and their closures name it (`evidence/BD-028/`). The bead closed on 2026-12-03.

The WK0 forecast workflow can reproduce its registered model outputs from the original archived inputs.
The Rust substrate is under construction. The plan's phase exits and qualification gates remain open.

## What is in this repository

| Path | What it is |
|---|---|
| [`COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md`](COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md) | The assembled plan: about 26,300 lines, 72 sections in Parts 0–XI, and appendices A–L. It is generated; edit the parts, not this file. |
| [`planning/PLAN_SPINE.md`](planning/PLAN_SPINE.md) | The spine: thesis, ADRs and fixed decisions that every part must agree with. |
| [`planning/plan_parts/`](planning/plan_parts/) | The plan sources (`01_…` to `15_…`), the §72 bead-table generator (`gen_partXI/`), `assemble.py`, `check_beads.py` and `check_gates.py`. `LEAD_INTEGRATION_LOG.md` records every integration ruling. |
| [`.beads/issues.jsonl`](.beads/issues.jsonl) | The task graph, in [beads_rust](https://github.com/Dicklesworthstone/beads_rust) (`br`) format. Each bead is a self-contained work order. |
| [`planning/beads_conversion/`](planning/beads_conversion/) | The plan-to-beads tooling (`check_br.py`, `export_beads.py`, `snap.py`, `plan_tool.py`), the agent briefs for each polishing round, `OWNER_QUESTIONS.md`, and the round logs in `logs/`. |
| [`planning/reviews/`](planning/reviews/) | The multi-model plan reviews (rounds R1–R5) and the external deep review (EDR) with its dispositions. |
| [`planning/research/`](planning/research/) | Research reports R1–R6: sibling-project surveys, accounting fit, the runtime suite, a US/Canada public-data catalog, and state-of-the-art refining methods. |
| [`MOR_CASE.md`](MOR_CASE.md), [`MOR_CLAIMS.jsonl`](MOR_CLAIMS.jsonl), [`MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md`](MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md), [`.mor/`](.mor/) | The modes-of-reasoning architecture analysis: an evidence case, 137 audited claims and the decision report. |
| [`deep_research_prompt.md`](deep_research_prompt.md), [`deep-research-result-chatgpt.md`](deep-research-result-chatgpt.md) | The original deep-research brief and its result. |
| [`planning/idea_wizard/`](planning/idea_wizard/) | The idea-generation pass (30 ideas narrowed to 5, then expanded to 15). |
| [`AGENTS.md`](AGENTS.md) | Project-local agent instructions: single-branch `main`/`master` policy (no git worktrees), fail-closed `rch`/`dsr` execution, layering invariants, `xtask` gates, and bead closing rules. |
| [`Cargo.toml`](Cargo.toml), [`crates/`](crates/), [`xtask/`](xtask/), [`rust-toolchain.toml`](rust-toolchain.toml) | The main Rust workspace includes the substrate, material, assay, processing, tankage, flowsheet and world crates, the planning model `forl-plan`, the optimizer and independent checker `forl-opt`, and `xtask` (`lint unsafe`, `lint deps`, `lint close-reasons`, `check-deps`, `lint milestone`, `lint refusals`, `lint registries`, `lint gates`, `lint wip`, `archive verify`, `lint all`, `receipt validate`, `receipt verify-fsleaf`). One asupersync pin (`=0.7.0`) and provisional toolchain `nightly-2026-08-31`. Set `$BUILD_SSD`; `CARGO_TARGET_DIR` is derived from it (`scripts/env/forl_cargo_env.sh`). |
| [`forecasts/wk0/`](forecasts/wk0/) | The WK0 forecast ledger, which is append-only. It holds the declared format, the frozen questions, the KILL-RET-LEDGER pre-registration, the registration bodies, their RFC 3161 receipts, the commit index and the admission envelopes. Baseline inputs are recorded by locator and digest; the bytes are kept outside git. |
| [`scripts/`](scripts/) | WK0 tools: the archive capturers and the durable-store check (`archive/`), the forecast ledger and the registration driver (`forecast/`), the owner-ruling checker and the registry-lock draft check (`owner/`), the close-time receipt writer and the pre-lint re-verification (`beads/`), the delivery, budget and counsel tools (`delivery/`, `budget/`, `counsel/`), and the end-to-end scripts (`e2e/`). |
| [`registries/`](registries/), [`evidence/`](evidence/), [`docs/`](docs/) | The registries: archive snapshots, owner rulings, premise attribution, the crate table (`crates.toml`), the milestone manifests (`milestones.toml`), the non-suite dependency allow-list (`deps_allowlist.toml`; the ban policy is the root `deny.toml`), the close-reason policy (`close_policy.toml`), the human budget and the counsel rows. They hold locators and digests only, never archived bytes. Also the per-bead evidence logs, the owner packet, the WK0 archive runbook (`docs/delivery/wk0_archive.md`), and the delivery and counsel documents. |
| [`.github/workflows/`](.github/workflows/) | Disabled on 2026-12-01. FORL builds and tests only on rch workers and dsr build hosts, never on GitHub-hosted runners. The files (the close-reason check, the substrate, forecast and archive tests, and the BD-021 and BD-028 receipt dispatches) stay until the owner removes them. |
| [`docs/adr/drafts/`](docs/adr/drafts/) | The seven registry-lock ADR drafts (BD-020): unnumbered and unfrozen proposals, each naming its ratifier and the beads it unblocks. |
| [`CHANGELOG.md`](CHANGELOG.md) | How the plan, the beads and the WK0 work were built, with the measured results of each step. |

The plan also cites a Brenner-style hypothesis session under `planning/brenner/`. That workspace keeps its own nested
git repository and is not included here.

## Run a refinery from crude for a month

[`refinery_month`](crates/forl-world/examples/refinery_month.rs) is the largest world in this repository. A whole refinery, settled hour by hour with its two towers, coker, cracker, gas plant,
reformer, hydrotreater, hydrogen plant and its own fuel gas, runs for 30 days between crude ships, tanks, a jetty and prices that move every morning. A manager reads the tanks and says how it shall run.

```sh
cargo run --release --locked -p forl-world --example refinery_month -- 1 30 1
cargo run --release --locked -p forl-world --example refinery_month -- closes 1 30 1
cargo run --release --locked -p forl-world --example refinery_month -- books 1 30 1
cargo run --release --locked -p forl-world --example refinery_month -- air 1 30 1
cargo run --release --locked -p forl-world --example refinery_month -- rins 1 30 1
cargo run --release --locked -p forl-world --example refinery_month -- crude 1 0 20
```

1. **Who runs it best, and how good could it be?** Six managers play the same month. The one that plans ahead earns 15.18 million dollars, and a proof says that with the settings at hand nobody could have earned more than 17.98 million.
2. **Why did the month not go as planned?** `closes` takes the difference between plan and result apart: prices, yields, amounts and days.
3. **Do the books close?** `books` journals every ship, run and sale once, in cents and femtograms, and closes each tank to what it holds.
4. **What went up the chimneys?** 80,579 tons of carbon dioxide, by chimney.
5. **What does the fuel law cost?** `rins` works out what the gasoline of the month owes under the renewable fuel percentages of 2026, with the regulation and its date, and the cheapest way to pay: 12.43 dollars a barrel.
6. **What may a parcel of heavier crude cost?** `crude` lets Merey run through the whole refinery in mixtures with its own crude, plans the month with the parcel and without it, and answers 69.14 dollars a barrel. It says
   nothing for several minutes, because it proves both plans. For a parcel of 40 to 60 hours it adds a range for papers that are wrong, which takes longer still.

Your own program can play too: `play 1` tells it every morning what the tanks hold and what the prices are, and waits for its orders, as text over standard input and output. `help` says how, and `enter` plays a whole set of
months and says how sure the result is. `sealed play 1` hides how active a catalyst is, and only the laboratory's numbers give it away.

Nobody has to believe any of this. `proof 1 30 1 > month.jsonl` writes a month down in whole numbers, and `python3 scripts/verify/check_month.py month.jsonl` plays it again and proves its ceiling without a line of FORL.

Ships, tanks and prices are invented, no plant has checked the whole refinery (it is at level 1 of [`docs/twin.md`](docs/twin.md)), and every sum of money is made up. The
[contract](crates/forl-world/CONTRACT.md#a-month-at-the-refinery-from-crude-rc-34) says what each command leaves out.

## About the examples below

The sections from here to "Running an atmospheric-column draw" show small synthetic cases, not real plants. On
2026-12-23 all 117 example commands of this file were run at commit `8ef488b`, on x86-64 Linux and on aarch64 macOS,
and printed the same on both. 101 of them finish normally, and 16 end in the refusal that they are meant to show. The
whole test suite passed at the same commit on x86-64: 3,037 tests, none failed.

## Choose hydrotreater severity under competing sulfur and nitrogen limits

The [two-bed train](crates/forl-flowsheet/examples/hydroprocessing.rs) sends
the complete sulfur-removal effluent to a nitrogen-removal bed. The second
bed sees the remaining H₂ and its dilution by H₂S. Oil separation, water
washing, gas release and sour-water stripping follow in the same graph.

For a fixed 1.6 mol H₂ charge, the synthetic example has these calculated
regression targets. The first bed consumes two H₂ per sulfur atom removed.
The second consumes four H₂ per nitrogen atom removed.

| First bed | Oil sulfur left | Oil nitrogen left | H₂ spent by first bed | H₂ spent by second bed |
|---|---:|---:|---:|---:|
| 600 K | 0.50 mol | 0.10 mol | 1.00 mol | 0.60 mol |
| 640 K | 0.20 mol | 0.25 mol | 1.60 mol | 0.00 mol |

The [campaign](crates/forl-flowsheet/src/hydroprocessing.rs) tries the supplied
temperatures from lowest to highest. Each trial runs the whole plant with the
same opening state. It checks both elemental limits on the mass of the final
separated oil. With a critical wash window installed, either excessive
NH₃ × H₂S in the treated gas or excessive paired uptake per mole of wash
water also rejects the trial. A rejected trial spends computation but leaves
the process clock, accepted inventory, catalyst exposure and cumulative energy
unchanged.

The [supply search](crates/forl-flowsheet/src/hydroprocessing/supplies.rs)
tries complete draw combinations in caller preference order. Each alternative
starts from the same offered stocks. Audited splitters return unused gas,
wash water and steam with their share of the enthalpy. Only the accepted
withdrawals enter the process balance.

For several shifts, the [schedule search](crates/forl-flowsheet/src/hydroprocessing/schedule.rs)
can revisit an earlier feasible draw. Each valve receives one parcel for
the entire schedule. The next shift starts with exactly what the preceding
shift left, including contaminants and signed flow enthalpy. Fixed oil
charges arrive separately each hour. Only a complete feasible path advances
the campaign. Search follows the supplied preference order with a shared
work budget and can require exponentially many trials.

The two-hour example starts with 5 mol H₂, 60 mol wash water and 9 mol
steam. Both alternatives use 600 K then 605 K. The calculated nitrogen
levels below illustrate why a locally acceptable draw can fail the second
hour's 700 ppmw limit. The wash screen is diagnostic for this comparison.

| H₂ supplied in hours 1 and 2 | Hour 1 oil N | Hour 2 oil N | Schedule |
|---|---:|---:|---|
| 3.4 then 1.6 mol | ≈459 ppmw | ≈949 ppmw | Rejected |
| 2.5 then 2.5 mol | ≈529 ppmw | ≈545 ppmw | Feasible |

```bash
# Run through an authorized RCH worker or DSR build host.
# Arguments are H2 micromoles, first-bed kelvin, wash and steam micromoles.
cargo run --locked -p forl-flowsheet --example hydroprocessing -- 1600000 600
cargo run --locked -p forl-flowsheet --example hydroprocessing -- 1600000 640
cargo run --locked -p forl-flowsheet --example hydroprocessing_campaign -- aging
# Other disruption modes include scarce, capacity and budget.
cargo run --locked -p forl-flowsheet --example hydroprocessing_campaign -- wash
cargo run --locked -p forl-flowsheet --example hydroprocessing_supplies
cargo run --locked -p forl-flowsheet --example hydroprocessing_schedule -- greedy
cargo run --locked -p forl-flowsheet --example hydroprocessing_schedule
cargo test --locked -p forl-unitops --test bd_114 --test network_hydrotreater --test hdn --test network_hdn --test effluent
cargo test --locked -p forl-flowsheet --test network_hydroprocessing --test hydroprocessing_campaign --test hydroprocessing_supplies
cargo test --locked -p forl-flowsheet --test hydroprocessing_schedule
```

The hourly campaign accelerates catalyst aging for illustration. It represents
each fixed charge with the projected closing activity of the first bed. Phase
routes, constant-flow wash coefficients and integrity limits are synthetic.
The examples carry no product release or equipment integrity authority.

## Follow the same oil charge through sulfur recovery and the stack

The [coupled sulfur train](crates/forl-flowsheet/examples/hydroprocessing_sulfur.rs)
uses the wet sour-water stripper overhead as its entire acid feed. One finite
air supply serves both the furnace and the incinerator. The furnace first
allocates oxygen to ammonia, then meters the requested fraction of the
hydrogen sulfide oxidation demand for a 2:1 H₂S to SO₂ ratio. Three Claus
stages recover sulfur. Only the incinerator outlet enters the physical air
emissions ledger. Residue gas and flash gas leave as separate recovery
streams, and unrecovered acid in stripped water stays in that water.

The [integrated dispatch example](crates/forl-flowsheet/examples/hydroprocessing_dispatch.rs)
applies four screens to each candidate shift in this same graph. It checks
sulfur and nitrogen in the separated oil, wash conditions, NH₃ and H₂S in
the stripped liquid, and NH₃, H₂S and SO₂ mass at the final stack. A steam
outage can leave unacceptable water even when the oil meets both targets.
With no air, reduced sulfur can reach the stack. The third choice sends
full steam and half the offered air. Each of two hours has a new finite
supply. Only accepted hours contribute to the cumulative emissions.

The water limits apply to whole molecules per mass of actual solution.
The stack limits apply to total mass per charge, so extra air cannot dilute
a failure. The example uses illustrative bounds and a dry O₂/N₂ air supply.

```bash
# On an authorized worker, compare normal operation and loss of air.
# Arguments are H2, steam, O2 in micromoles, trim percent and capacity in nmol S.
cargo run --locked -p forl-flowsheet --example hydroprocessing_sulfur
cargo run --locked -p forl-flowsheet --example hydroprocessing_sulfur -- 2500000 4500000 0
cargo run --locked -p forl-flowsheet --example hydroprocessing_dispatch
cargo test --locked -p forl-unitops --test claus_air
cargo test --locked -p forl-flowsheet --lib --test hydroprocessing_sulfur --test hydroprocessing_water --test hydroprocessing_dispatch
```

The example reports oil composition, intermediate species inventories,
recovered sulfur and final SO₂ and H₂S masses. It uses synthetic temperatures
and conversions, with no amine loop, tail-gas recycle or permit assessment.

## What changes when heavier, higher-sulfur crude arrives?

The [crude swap example](crates/forl-flowsheet/examples/crude_slate.rs)
compares two lots of light sweet crude with two lots of heavy sour crude.
Each lot has the same overhead carbon charge and its own measured residue.
The lots differ in total mass. Compare the change in contribution **within**
each grade when relaxing a capacity. The example omits acquisition costs.

Each synthetic assay splits at 565 °C. Its overhead feeds the sulfur train
with a twelfth unit that polishes wash residue gas using fresh aqueous MEA.
Rich solvent leaves for off-site treatment. Two operating modes pair 1.5
or 2.5 mol hydrogen with 0.05 or 0.10 mol active MEA. Oil earns the higher
price only if it meets both sulfur and nitrogen limits. Each lot's residue
can go to the delayed coker or leave as a direct sale. The coker uses
illustrative carbon residue values of 16 and 20 wt% for the two grades.

The [optimizer](crates/forl-flowsheet/src/slate.rs) chooses routes jointly
under period limits. It prices measured products and resource draws in
microdollars. The [comparison](crates/forl-flowsheet/src/slate/relief.rs)
independently relaxes the sulfur chain and the coker. A second set of solves
requires zero gain when all limits have spare capacity. For each selected
plan the [sulfur balance](crates/forl-flowsheet/examples/crude_slate/settlement.rs)
tracks the whole crude through oil, gas, water, rich solvent, recovered
sulfur, stack and the selected bottoms outlet.

With these prices and modes the lower hydrogen charge should miss the heavy
oil nitrogen target. The coker fits both light residues or one heavy residue.
These are finite choices and illustrative prices. This diagnostic confers
no sealed-world qualification or operating authorization.

```sh
# On an authorized worker
cargo run --locked -p forl-flowsheet --example crude_slate
cargo test --locked -p forl-flowsheet --test bd_122 --test slate_optimizer --test slate_relief --test slate_valuation
cargo test --locked -p forl-flowsheet --test hydroprocessing_parcel --test hydroprocessing_amine
cargo test --locked -p forl-unitops --test slate --test coker_parcel
```

## Commit cargo before a tide report and replay the contingent schedule

The [landing policy example](crates/forl-opt/examples/landing_policy.rs)
combines whole-cargo booking, uncertain tide windows, refinery production,
product sales and exact financial replay. Cargo is booked on day zero.
The history-only dispatcher can adapt unloading and production after the
public tide report becomes available. An unavailable slot remains in every
scenario's action roster with its activity fixed to zero.

Both strict and bounded policies can replay all physical scenario ledgers.
The adapter verifies the original schedule, batch sizes and physical decision
times before reconciling invoices, slot fees and weighted contribution.
Dating a first-day unload after a later disclosure cannot qualify its replay.
The ledgers describe the executed policy; a capped search retains its separate
optimality interval.

In the synthetic example a 50-unit cargo earns 70 contribution if it lands
on day one and 15 if it waits until day two. With equal tide probabilities,
a day-one report gives an expected contribution of 85/2. If the report arrives
on day two, both branches wait and the expectation is 15.

```sh
# On an authorized build host
cargo run --locked -p forl-opt --example landing_policy -- 1
cargo run --locked -p forl-opt --example landing_policy -- 2
cargo test --locked -p forl-opt --test landing --test policy_landing
```

See the [bounded planning guide](docs/bounded_planning.md) for the replay APIs.
The example inputs are synthetic and uncalibrated.

## Reuse a feasible dispatch under a small optimization cap

`lattice::project_bounded_seeded` checks a supplied dispatch against the
current physical rows, batch grid and prices before using it as an incumbent.
It certifies a fresh LP upper bound even when the branch-node cap is zero,
then returns a feasible plan with its unresolved gap or a completed optimum.
Further search can improve the seed without discarding a better candidate.

`BoundedPolicy::solve_seeded` extends this path to scenario policies. It
rechecks the current information schedule as well as physical feasibility,
so a plan that relied on an earlier assay or tide report cannot reuse
foreknowledge when that report is delayed. Its checked actions use the same
history-only dispatcher and physical landing replay as other policies.

The same bounded fallback is available for cargo decisions through
`displacement::evaluate_bounded_seeded`. Supply a feasible plan without
the optional purchase and one with its full quantity. Both alternatives are
rechecked and repriced, with fresh bounds even at a zero branch cap.
Break-even intervals retain the crossed bounds from both alternatives;
original invoices and actual landing fees remain in the physical replay.
See the [seeded cargo regressions](crates/forl-opt/tests/seeded_displacement.rs)
for repricing, invalid candidates, budget stops and retained-crude replay.

Invalid seeds, exhausted work and cancellation remain errors. The
[bounded planning guide](docs/bounded_planning.md) explains current-model
indexing, root-only caps, proof bounds and result handling.

```sh
# On an authorized build host
cargo test --locked -p forl-opt --test seeded_lattice --test seeded_policy --test policy_landing
cargo test --locked -p forl-opt --test seeded_displacement
```

## What is another cargo worth with a purchase already committed?

The [crude bids example](crates/forl-flowsheet/examples/crude_bids.rs)
compares a delivered light offer at $82/bbl, an FOB heavy offer at $75/bbl
and buying nothing. A committed light parcel runs in the first hour. The
new lot can run with it or wait in a separate tank until the next hour,
when the coker is down. Both grades are small synthetic laboratory charges.
The example converts actual received mass to volume with the same synthetic
densities as the compatibility screen and rounds once to the nearest µbbl.

The [receiving model](crates/forl-flowsheet/examples/crude_slate/receiving.rs)
checks the filling path, measures stock and verifies full withdrawals by
origin. Shared storage can fail during filling even if the final blend
would be compatible. The bids use segregated tanks so the original assays
still describe the two feeds.

The [procurement calculation](crates/forl-flowsheet/src/slate/procurement.rs)
first optimizes the commitments alone. For each offer it repeats the solve
with that parcel required and its invoice set to zero. Both lots can change
routes. Coking heavy residue can displace a committed light residue sale
from the coker to the lower-valued fuel oil outlet. The change in total
contribution captures that loss. The example subtracts quality risk and
any buyer-paid freight once, then compares per-barrel headroom. A lead
of exactly $0.25/bbl remains unresolved. The resolving price is the highest
tick that beats every alternative by more than that margin.

The four scenarios cover normal capacity, scarce hydrogen, deferred processing
and a tank too small for the heavy offer. Periods have independent capacity
limits and fixed commitments. The example supplies synthetic forward prices,
program charges and processing modes. It excludes storage costs, changing
inventory quality and interperiod utility transfers.

```sh
# On an authorized worker
cargo run --locked -p forl-flowsheet --example crude_bids
cargo test --locked -p forl-flowsheet --lib --test slate_portfolio --test slate_procurement --test crude_bids
```

## Should the refinery hold clean oil for a heavy cargo?

The [two-period planning example](crates/forl-flowsheet/examples/refinery_plan.rs)
commits a light charge now and offers a heavy charge next period. It uses the
synthetic assays, measured treatment outputs, coker yields and forward price
strips from the crude studies above. A sale earns its channel price once.
The planner can store clean light product, draw from segregated tanks to
meet both sulfur and nitrogen limits, or export the remaining oil.

The [campaign](crates/forl-plan/src/production.rs) schedules both distillate
and residue from every purchase. The [batch solver](crates/forl-opt/src/lattice.rs)
runs whole charges through the plant while allowing divisible blend draws.
The [valuation](crates/forl-opt/src/displacement.rs) repeats the optimization
with and without the offer. Both cases can change the earlier storage plan.
The highest profitable price tick must beat buying nothing by a strictly
positive amount.

Expected choices for the synthetic offer of 1,070,000 microUSD per charge
follow from the supplied operating modes and forward prices.

| Heavy hydrogen allowance | Carry cost in microUSD/kg | Whole-charge decision |
|---|---:|---|
| 1.5 mol | 10,000 | Hold light oil, buy heavy, run lean and blend to the nitrogen limit |
| 2 mol | 10,000 | Keep the same plan. The extra hydrogen cannot upgrade a whole lot |
| 2.5 mol | 10,000 | Sell light oil early and run the heavy charge in deep treatment |
| 1.5 mol | 500,000 | Sell light oil early and decline the heavy cargo |

The [port model](crates/forl-plan/src/landing.rs) adds a single unloading
berth, dedicated raw tanks and tide windows. The light commitment takes the
first slot. Low water at the second slot excludes the heavy ship. At high
water a 50,000 microUSD waiting charge exceeds the benefit of buying it in
the limited-hydrogen case. Every receipt precedes the corresponding
withdrawals, so draining a tank later cannot conceal an overfill.

### Keep useful crude beyond the planning horizon

`Supply::compile_with_terminal` lets the port planner retain raw crude against
supplied, finite future disposition curves. Each tank has an identified curve
with decreasing marginal netbacks, including negative disposal costs. Both
outlet capacities and allocations respect the tank's whole transfer batch.
The existing `Supply::compile` still requires every raw tank to finish empty.

The replay reconstructs actual landings, peak tank levels and withdrawals
before valuing the remaining crude. Its ledger reports raw continuation value
separately from purchases, unloading fees and campaign contribution; future
value is never recorded as a receipt or sale. Paired cargo valuation can now
price a late arrival whose profitable processing falls after the current
horizon. In the synthetic regression, retaining 150 units with 100 units of
future capacity at 5 and the remainder at -2 is worth 400. Paying 350 for that
cargo and 10 to unload it leaves a marginal value of 40.

`Policy::landing_raw` compares that value with independent closing marks for
the exact retained quantities. It also builds a real follow-on production
campaign from those stocks, with no new cargo, opening product or further
terminal credit, to check whether conversion and sales reproduce the assumed
value. A stale curve edition, an unavailable disposition, a fractional batch
or a mismatched close refuses. Errors in different tanks cannot cancel each
other to qualify the close. Shared future capacity must be allocated across
the supplied curves; the follow-on campaign checks actual shared resources.

```sh
# On an authorized build host
cargo run --locked -p forl-opt --example crude_carry
# An invoice of 450 makes the same cargo unprofitable.
cargo run --locked -p forl-opt --example crude_carry -- 450
cargo test --locked -p forl-opt --test landing_terminal
```

### Close raw crude and finished products on the same executed plan

`terminal::Policy::landing` and `PlanCertificate::close_landing` reconcile both
inventory dimensions against independent marks on the full landing schedule.
Product and raw quantities stay in separate maps; only money is aggregated.
Both marks must include every stock, including empty tanks. The bridge replays
the physical witness and finite continuation tiers before checking values.

A missing raw mark withholds the entire close even when the product mark
matches. Each stock, each dimension and the aggregate must meet the declared
tolerance, so offsetting errors cannot conceal a bad inventory valuation.
Invoices, slot fees and completed sales remain operating cash flows and are
not counted again. Closing marks leave an incomplete search's optimization
gap unchanged.

See the [bounded planning guide](docs/bounded_planning.md) for the combined
report and continuation APIs. The [regressions](crates/forl-opt/tests/landing_close.rs)
cover exact and capped plans, mixed raw and product inventories, stale marks,
equal-value plans with different stocks, and physical continuation.

```sh
# On an authorized build host
cargo test --locked -p forl-opt --test landing_close --test landing_terminal
```

## How much is a faster sulfur assay worth?

The [assay study](crates/forl-opt/examples/assay_value.rs) buys a whole
cargo on day 1 and chooses polishing and export volumes on day 3. Two
equally likely grades compete for the same limited polishing capacity.
The [decision table](crates/forl-opt/src/policy.rs) uses only public
observations released by the decision time. A missing or unexpected
observation outside the planned histories stops dispatch.

By hand, the example earns $400 on sweet and loses $200 on sour when the
assay arrives on day 2. The expected return is $100. A day-1 release lets
the buyer decline sour and raises expected return to $200, so paying $80 to
expedite the test adds $20. Waiting until day 4 leaves both operating
decisions committed before the assay and makes declining the cargo optimal.

```sh
# On an authorized RCH worker or DSR build host
cargo run --locked -p forl-flowsheet --example refinery_plan
cargo run --locked -p forl-opt --example assay_value
cargo test --locked -p forl-flowsheet --test refinery_plan --test slate_bounds
cargo test --locked -p forl-claim filtration
cargo test --locked -p forl-plan -p forl-opt --all-targets
cargo test --locked -p forl-plan --doc
```

The [reference simplex](crates/forl-opt/src/reference.rs) is intended for
small studies. It uses a bounded dense tableau and fails if a reduced
rational exceeds the signed 128-bit range. The [checker](crates/forl-opt/src/check.rs)
recomputes bounds on the original sparse rows. The [plan report](crates/forl-opt/src/report.rs)
separates the optimization gap, the cost of enforcing batches, externally
supplied sampling uncertainty and forecast calibration. The
[inventory close](crates/forl-plan/src/terminal.rs) compares realizable
outlet values with independent marks. A separate [pooling study](crates/forl-opt/src/pooling.rs)
enforces one common recipe from two source stocks across all outlets in one
period and bounds the profit of intermediate recipes.

These studies use synthetic data, fixed operating points and linear
quality limits. They confer no production solver qualification, plant
calibration or operating authority.

## Run FCC with supplied air, steam and finite utilities

The native `FccKernel` connects the reduced FCC kinetics and regenerator solve
to actual plant streams. It derives throughput and dispersion-steam flow from
the supplied inventory and interval, uses the supplied air composition, and
debits the oxygen and nitrogen it actually selects. Its three outlets carry
a distinct unresolved hydrocarbon pool with steam, regenerator flue gas and
unused air. Insufficient oxygen or blower capacity refuses the interval.

Supplied caloric cards determine the product and flue enthalpies. The adapter
reports any additional heat service required beyond the reduced model's
cooler and ambient-loss term, checks a declared correction-power allowance,
and charges gross heating and cooling separately against finite shared
utilities. Shorter intervals cannot round positive mandatory cooling away.

The [FCC example](crates/forl-flowsheet/examples/fcc_regenerator.rs) runs a
native interval and attributes only its actual flue outlet to FCC emissions.
CO2, CO and SO2 come from those species; unused air and hydrocarbon products
are excluded. Full-burn and partial-burn settings change the actual CO/CO2
split. A failed interval leaves the accepted sequence checkpoint unchanged.

```sh
# On an authorized build host
cargo run --locked -p forl-flowsheet --example fcc_regenerator -- full
cargo run --locked -p forl-flowsheet --example fcc_regenerator -- partial
# These two cases deliberately refuse.
cargo run --locked -p forl-flowsheet --example fcc_regenerator -- air-shortage
cargo run --locked -p forl-flowsheet --example fcc_regenerator -- strict-heat
cargo test --locked -p forl-unitops --test network_fcc
cargo test --locked -p forl-flowsheet --test network_fcc
```

The fixture is synthetic and explicitly budgets the caloric correction.
The [unit contract](crates/forl-unitops/CONTRACT.md) describes the strict CHSN
feed boundary, exact reaction accounting and supported air/steam inputs.
The riser's kinetics are published. Two factors are fitted to one plant, and
[the refinery twin](docs/twin.md) states how far the result misses that plant.
Product-resolved FCC yields, catalyst activity dynamics and branch continuation
remain open. This integration does not qualify a
production plant or close BD-113.

## Run a clocked coke campaign against finite feed and pit capacity

`coker_campaign` connects two conserving L0 reaction kernels to four actual
drum holdups and a capacity-limited coke receiver. Each pair follows the nine
supplied phases; converted coke remains in its drum until Cut finishes.
Continuous products leave through actual flowsheet outlets. Only a Day
decision clock is registered: the native kernels expose shorter mandatory
physical edges, and the scheduler splits the real feed draws there.

```bash
# Run on an authorized RCH worker or DSR build host.
cargo run --locked -p forl-world --example coker_campaign
# Hours, coke-pit capacity (g), per-drum capacity (g).
cargo run --locked -p forl-world --example coker_campaign -- 72 1000 300
cargo run --locked -p forl-world --example coker_campaign -- 72 2000 191
```

The declared synthetic bookkeeping reaction is C2H6 → CH4 + H2 + C, with
one mole of feed per hour per pair, a 16-hour Fill in a 32-hour cycle, and
offsets of 0, 16, 8 and 24 hours. All drums start empty. The first cut, at
hour 20, yields 96 g, and the cuts at hours 28, 36, 44, 52, 60 and 68 yield
192 g each. At hour 72 the pit holds 1,248 g and the drums retain 480 g of
coke, as an independent calculation says.

A full receiver rejects the whole candidate boundary, preserving feed
stocks, reaction state, retained coke, time and queue. The regression source
then lifts previously accepted coke through native logistics and retries
the pending cut. Separate drum-pair heating/cooling and directed PV work
remain visible even when their signed totals cancel.

The example prints its synthetic lane and physical receipts. It does not
model steam/quench supplies, transient drum thermodynamics, decoking
emissions, custody/title, calibrated coker yields or a scored gym. See the
[unit contract](crates/forl-unitops/CONTRACT.md) and
[world contract](crates/forl-world/CONTRACT.md) for scope.

## Run connected CDU and gas fractionation with real utility limits

The native gas-plant adapters now join actual inventory routing to caloric
products: Kremser absorption uses the supplied wet gas and lean oil, while FUG
fractionation uses the actual apportioned distillate to calculate condenser
and reboiler duties. Shared flowsheet limits see gross heating and cooling
separately, including a column whose net heat is zero.

The connected synthetic example feeds the CDU naphtha outlet directly into
the fractionator, retains every other product, and audits the complete site:

```bash
cargo run --locked -p forl-flowsheet --example cdu_gas_plant
cargo run --locked -p forl-flowsheet --example cdu_gas_plant -- 1.3 3000000
```

At reflux 1.65 the column needs 3,111,100 J of heating and the same cooling.
Under a 3,000,000 J site heating limit that operating point refuses; reflux
1.3 passes with the same specified products and 2,700,200 J per column service.
The example's declared property data and saturated-liquid feed are synthetic;
it prints its evidence lane, actual product amounts and accepted receipt.
See the [flowsheet contract](crates/forl-flowsheet/CONTRACT.md) and
[gas-plant adapter contract](crates/forl-unitops/CONTRACT.md) for model scope.

Archived inputs also have a composed read path:
`DurableVintageLedger::query_observations` revalidates retained evidence,
selects historical vintages with separate decision and recording cutoffs,
requires the exact parser and affirmative Analyze grants, and returns
observations with original capture and correction provenance. See the
[ingest contract](crates/forl-ingest/CONTRACT.md) and
[reopen/query example](crates/forl-ingest/examples/archived_observations.rs).

## Replenish native production from finite FIFO linefill

Carrier arrivals can now consume a finite `LinefillPosition` rather than
constructing a fresh cargo for each event. The tankage model keeps actual batches
in FIFO order, preserves partial fronts, enforces explicit eligibility times and
refuses delivery from an empty source. Versioned grades identify supplied
material; they do not manufacture its composition.

Adjacent batches require an explicit material-interface card, including a
declared zero-mix boundary. Nonzero cards use the existing exact allocator to
cut both neighbors into retained-old / transmix / retained-new. The transmix is
a distinct lot with real material, traces and origin cohorts. Its availability
cannot precede either contributor. Integer allocation preserves every material
account, including signed species carries and actual-child-mass origins.

`OperationalState::settle_linefill_arrivals` stages source depletion and native
tank receiving together. A failed FIFO request, unavailable or incompatible
receiver, capacity failure or material audit preserves both states. Multiple
parcels into one tank receive together and advance its quality generation once.
An exact source-operation replay returns evidence without recreating cargo.
Carrier discharge receipts, allocation proofs and independent material closure
are bound to the actual plant boundary receipt.

The new `linefill_dispatch` example supplies two finite tracked feed batches
once, with an explicit synthetic 1:9 material cut from each adjoining batch.
This creates A / transmix / B, delivered at hours 1, 2 and 3. The fixture adds
two hours of feed to the opening four-hour supply and closes the plant's actual
import ledger:

| Mode | Result |
|---|---|
| `flow` | Six hours of native production; both feed and carrier stock exhausted; three actual FIFO deliveries. |
| `empty` | A fourth delivery from the empty line refuses; the accepted checkpoint remains at hour 3. |
| `blocked` | A same-boundary receiving outage rejects the first delivery; source and plant remain at hour 0. |
| `rollback` | A later event fails after the hour-2 transmix delivery is staged; source, plant, queue and histories return to hour 1. |

```sh
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example linefill_dispatch -- flow
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example linefill_dispatch -- empty
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example linefill_dispatch -- blocked
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example linefill_dispatch -- rollback
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-tankage --test linefill
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-world --test scheduled_linefill
```

Twelve direct material tests and nine native integration tests cover exact
heterogeneous inventory and origins, large integer grain modes, partial
deliveries, replay, finite capacity, same-tank fills and complete rollback.
This is a physical slice of BD-123.3, reported as `lane=synthetic gate_eligible=false`. Carrier stock is
audited separately from the plant's import boundary. Hydraulics, a calibrated
interface law, BBL60 conversion, nomination economics, custody/title, authority
and durable carrier ingestion remain separate work.

## Run standing orders between actor decisions

The native standing-order runtime connects admitted `PolicyIr` rules to the
physical world. A seat installs an order once at Class 9; subsequent explicit
Class-7 execution ticks evaluate its first matching rule against the owner's
released observation snapshot, before the next Class-8 wake. Replacement and
revocation check ownership. Expiry invalidates the old rule at Class 1, including
at the exact expiry instant, and schedules its checked fallback after publication.

Unknown, Pending, disallowed Stale values, arithmetic failure and insufficient
declared evaluation allowance select fallback. They cannot accidentally fall
through to an unconditional later rule. Rule, fallback and reference actions all
pass the same trusted adapter's current physical checks. If fallback is refused,
the runtime tries the declared reference action, blocks the scope and retains an
owner notice. Later ticks hold the checked reference action until an explicit
owner response; acknowledging the notice alone cannot clear the block. Global
work exhaustion or an invalid native effect discards the whole tentative boundary.

`ordered_dispatch` exercises this path with actual native tank availability.
One initial installation stops receiving when the delayed 514 g product sample
is released at two hours, without another actor submission. The live stock is
1028 g; the policy uses only the released sample. Its synthetic scenarios are:

| Scenario | Expected behavior at two hours |
|---|---|
| `on-time` | The released sample exceeds the explicit 500 g threshold; the order stops native receiving before the wake. |
| `late` / `hidden` | Pending / Unknown data selects the checked keep-receiving fallback. |
| `expires` | Class-1 expiry prevents the old rule from acting; the coincident execution tick and generated fallback apply fallback once. |
| `fallback-infeasible` | Live stock exceeds the declared 1000 g receiving limit. Fallback refuses; a checked reference action stops receiving, blocks the scope and retains an infeasible-fallback notice. |

```sh
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example ordered_dispatch -- on-time
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example ordered_dispatch -- expires
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example ordered_dispatch -- fallback-infeasible
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-gym-contract --test checked_guards
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-world --test order_runtime --test scheduled_orders
```

Regression sources cover raw admission bypasses, ownership, first-match rules,
replay, replacement, expiry, owner notice retention and whole-boundary rollback.
This is a bounded in-memory development slice of BD-161. The host authenticates
seats and supplies the frozen scope catalog, execution ticks and action checks.
Counters and unsupported trigger forms refuse explicitly. Durable obligations,
production authority, mandatory-wake delivery/deadlines and full gym orchestration
remain separate work. Example output stays synthetic and `gate_eligible=false`.

## Continue native production when an actor does not respond

The concurrent native host now declares a 30,000 ms wake wall cap and at most
two redeliveries. Every retry returns the original issued wake and shares its
original deadline. An exhausted retry allowance or expired cap supplies one
abstention, records a seat timeout and lets the complete native round proceed.
The first accepted answer stays final, even after a lost acknowledgement.

`WakeRound` retains a bounded recovery log for partial or complete replay.
Replay uses recorded host inputs without reading a live clock. Harmless retries
and elapsed transport time stay outside canonical simulation history; timeout
conduct publishes atomically with native admission. A failed admission leaves
the pending actors, counters and queue available for an identical retry.

The `concurrent_dispatch` example uses recovery for every run. Its scenarios
inject host events under an explicit zero-simulated-latency model:

| Scenario | Outcome |
| --- | --- |
| Default or `reverse-replies` | The Hse request wins the product-tank claim regardless of reply order. |
| `retry-hse` | Two identical redeliveries precede the Hse response; canonical native history matches the default run. |
| `timeout-hse` | Hse times out at the released reading; a responsive Planner retains receiving availability and production continues through hour three. |
| `timeout-planner` | One Planner times out; the responsive Hse request still stops receiving. |
| `all-timeouts` | Nine seat timeouts across three wakes leave receiving available; the synthetic fixture produces 1,542 g through hour three. |

```sh
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example concurrent_dispatch -- all-timeouts
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example concurrent_dispatch -- retry-hse
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-world --lib commands::tests::rounds
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-world --test recovered_dispatch --test concurrent_dispatch
```

Fifteen collector and ten native integration regression sources cover the cap,
finality, replay, conduct, continued production, canonical ordering and atomic
rollback. This is the native recovery mechanism for
BD-344; the authenticated out-of-process transport, durable wire records and
scored-season orchestration remain separate work. Output remains synthetic and
`gate_eligible=false`; the host must enforce its independent execution deadline.

## Act on the observations delivered at the wake

The native decision coordinator now connects released observation snapshots to
checked Class-9 operations. The trusted runner retains each issued wake's seat,
world, time and exact snapshot. A move can cite only a reading delivered in that
wake, checked at the original availability and recording cutoffs. A result
released later cannot retroactively justify an earlier decision.

Each seat has an explicit batch cap. Admission rejects an oversized batch before
queuing any of its effects. The trusted action adapter derives resource claims,
and moves run in the declared `(Role, SeatId, MoveId)` order. The first successful
claim wins; a later contender gets 702 `same_tick_conflict` naming the winning
move and tick. An ordinary refusal preserves earlier accepted moves. An invalid
native receipt, fatal adapter failure or exhausted budget still rolls back the
tentative scheduler boundary, with attempted work charged.

`decided_dispatch` exercises a concrete observation-to-action loop. Its actor
policy receives the 514 g product sample collected at one hour and released at
two hours. That exceeds the explicit synthetic 500 g threshold, so the policy
requests an actual native tank outage that stops further receipt of product.
A later same-tank recovery request loses the claim, leaving the outage in force.
The one-nanosecond-late and undisclosed variants have no usable reading at the
wake and explicitly abstain. Actor output contains permitted snapshots and safe
move acknowledgements; live inventory and evaluator hashes stay private.

```sh
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example decided_dispatch -- on-time
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example decided_dispatch -- late
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example decided_dispatch -- hidden
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-world --test decision_admission --test scheduled_decisions
```

This bounded in-process adapter does not complete the full `AgentMove` vocabulary,
authority and obligation services, authenticated RPC ActorPort, stochastic
decision service or scored seasons. BD-149.2 and BD-159.2 remain open.

## Read only the observations available at a decision

The `forl-observe` engine now projects supplied readings into owned actor
snapshots. It enforces the requested seat, world, availability cutoff and
recording cutoff before selecting a sample and revision. Readings retain their
original stamps and exact immutable citations. Sealed history cannot be changed
by a later correction or backfill.

Unreleased data stays hidden. Unknown output reveals no private sample or
schedule metadata; Pending requires a separate notice already published to that
seat. Private histories with the same disclosed information produce identical
actor bytes. Explicit freshness limits turn old readings into Stale values.

The world adapter reads only after publication reaches the accepted physical
boundary. Class-4 collection, Class-5 publication and Class-8 wakes participate
in the native scheduler's existing clone-and-commit transaction. A later failure
discards candidate observations and wakes along with physical changes and events;
it does not leak a snapshot from a rejected boundary.

`observed_dispatch` samples actual synthetic product stock at one hour and
releases that sample at two hours. The declared witness is the original 514 g
reading, while live inventory has reached 1028 g. Its `late` variant delays the
result by one nanosecond and shows Pending from a public notice; `hidden` has
the same private result without that notice and remains Unknown at the wake.

```sh
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example observed_dispatch -- on-time
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example observed_dispatch -- late
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo run -j 1 --locked -p forl-world --example observed_dispatch -- hidden
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-observe
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p forl-world --test scheduled_observations
```

Regression sources cover private-history noninterference, historical queries,
seat filtering, exact release timing, rollback, budget/retry and event-order
permutations. This supplied-reading slice keeps BD-144 and BD-149.2 open:
sensor noise, qualified laboratory generation, full actor moves, authority,
durable replay and scored-gym qualification remain separate work.

## Produce, sample, release and lift product in one world

The native operational world now has a modeled quality-release transaction.
Produce into a Product tank, capture its actual stock and supplied element
limits, wait for the declared result availability, then install checked coverage
and lift physical inventory without rebuilding the world. A top-up invalidates
the sampled generation; an applied sample cannot be replayed to refill spent
coverage. Covered draws also check the actual apportioned material, because
integer grains can make a small child fail a limit that its parent stock passes.

`product_release` demonstrates this cycle with real synthetic feed withdrawals
through an audited L0 mixer. It first lifts one batch, produces into the remaining
stock, rejects the stale release, then takes a new delayed sample and lifts the
last two batches. The independent known answer is **14,000,032 µg per batch**,
**42,000,096 µg total lifted**, and zero final feed and product stocks. Every line
prints `lane=synthetic gate_eligible=false`, and the first one that all five
authority flags are false.

The example checks a supplied sulfur mass-fraction limit. It does not represent
an industrial product specification, a qualified laboratory CoA or human release
authority. The full BD-341.1 and BD-149.2 gates remain open. On an authorized
**RCH worker or DSR build host**:

```sh
cargo run --locked -p forl-world --example product_release
cargo test --locked -p forl-tankage --test quality_release --test exact_movements --test blending
cargo test --locked -p forl-world --test boundary
```

## Run production and scheduled cargo on one clock

`forl-clock` now supplies exact fixed clocks, pinned civil-boundary tables and
a deterministic event queue. `forl-world::scheduling::OperationalSimulation`
uses that queue to advance the existing audited tank/process world to the next
clock boundary, event or requested stop. It settles the preceding interval
before applying events at its end: a cargo arriving at time `t` cannot fund
production ending at `t`.

A complete boundary is staged atomically, including native physical state,
control state, pending events and history. A late failure retains earlier
accepted boundaries and returns their receipts, while preserving the failed
boundary for retry. Work remains charged. Each successful receipt retains the
scheduled event identities and their actual native effects. Current-time
events run without a zero-length process interval; acknowledged event identities
cannot be reused. Same-tick children must follow the complete ordering frontier.
Generated-event regressions also cover future control changes, retroactive
children, consumed identities, same-tick event loops and false observation receipts.

The reusable `forl-clock::IntegralRate` integrates integer counts over the actual
interval with exact cumulative rounding. Splitting a seven-count hourly rate
into halves yields three then four counts, preserving all seven. Its fixed
anchor supports negative times and the complete signed 64-bit time axis without
requiring absolute cumulative counts to fit. The scheduled driver uses this
helper for its physical feed and hydrogen quantities.

The flowsheet now also admits exact rate limits for unit feed capacity, minimum
stable feed and shared directed utilities. `FlowsheetSequence::advance` evaluates
those limits over the actual interval without changing the pinned graph. The
receipt retains the interval and every evaluated allowance, including unused
services. A start-only `run` refuses a graph with rate limits. Absolute interval
constraints remain available and can apply alongside rates.

The scheduled example supplies **10,000,000 J/hour** of heating capacity with a
fixed time anchor. Its one-hour, half-hour, half-hour and one-hour intervals get
**10M, 5M, 5M and 10M J**, respectively. Added lab, cargo or observation events
therefore cannot multiply the heating allowance. A regression contrasts an old
300,000 J fixed allowance with a 300,000 J/hour rate: a quarter-hour interval is
limited to 75,000 J and must reject the same excessive heat demand atomically.

The `scheduled_dispatch` example combines real synthetic feed withdrawals,
half-hour event splits, cargo replenishment, an intermediate lift, an explicit
operating-mode change and a final observation. Its independently calculated
known answer is 514 + 257 + 257 + 512 = **1540 g** of product, a **771 g**
lift at 1.5 hours and **769 g** of remaining product at 3 hours. With the lift
disabled, the next interval would take the actual receiving stock to **1028 g**,
above its **800 g** limit; the world stops at 1.5 hours and keeps the
unexecuted mode change pending.

On an authorized **RCH worker or DSR build host**:

```sh
cargo run --locked -p forl-world --example scheduled_dispatch -- lift
cargo run --locked -p forl-world --example scheduled_dispatch -- hold
cargo test --locked -p forl-clock
cargo test --locked -p forl-flowsheet --test bd_120_graph rates
cargo test --locked -p forl-world --test scheduling --test scheduled_events --test scheduled_batch_accumulator
```

Registered clocks split integration intervals; recurring control actions must
be supplied as explicit events. Drivers must own isolated, deterministic state
and integrate quantities for the actual interval. The heating allowance now
follows elapsed time. The scheduled off-gas accumulator collects actual gas in
one chamber and holds each sealed batch for an hourly cycle in the other.
Intermediate events and early stops cannot discharge that batch; its material
and energy leave at the next physical edge. Two native process holdups retain
the exact inventories and internal energies across stops. The scheduler is a bounded physical
development slice, with whole-boundary rollback; it does not complete the
sealed gym or its per-move rejection semantics. BD-060 and BD-149.2 remain open.


## Close physical periods and change live utility availability

`OperationalState::begin_physical_accounting` captures the actual opening tanks
and process holdups. Accepted transactions accumulate only external arrivals,
feeds, exports and explicit sinks. Internal charges, rundowns, transfers and
blends stay inside the world boundary. `close_physical_period` returns an exact
element, ash and derived-mass close, then rolls its closing stocks forward as
the next period's opening stocks. Attaching to an existing process checkpoint
starts at that checkpoint; historical throughput is not counted again.

The scheduler accepts a native close only in `PriorityClass::Close`. The
preceding half-open interval lands in the old period, and same-time cargo or
lifts land in the new one. A late close after a discrete native action refuses.
Duplicate identifiers, stale history and failed material checks leave the
complete accounting and physical state unchanged.

`transition_envelopes` changes declared feed limits or shared utility capacity
at the accepted boundary. It preserves the exact network and kernel specs,
stocks, process holdups, time and cumulative balances. A zero heating limit can
admit an outage; failed subsequent production retains that outage, and recovery
requires another explicit transition. New receipts retain both old and new
envelope declarations. Neither an outage nor a recovery reopens the world.

`transition_tank_availability` separately admits tank outages and recovery.
Out-of-service tanks retain their material, origin attribution, quality history
and unspent coverage. Positive actual receipts and withdrawals refuse through
the shared movement primitives, so charges, rundowns, lifts, transfers and blends
cannot bypass an outage. Exact zero movement remains valid. Availability and
decision history are pinned, including an outage/recovery at the same timestamp;
time passing alone never restores service.

The `period_dispatch` example composes two native closes, actual cargo and an
intermediate lift at the first close, a heating derating, and an operating-mode
change on the same running synthetic plant:

```sh
# On an authorized RCH worker or DSR build host.
cargo run --locked -p forl-world --example period_dispatch
cargo test --locked -p forl-world --test period_accounting --test scheduled_periods
cargo test --locked -p forl-world --test envelope_transition
cargo test --locked -p forl-flowsheet --test envelope_transition
cargo test --locked -p forl-tankage --test availability
cargo test --locked -p forl-world --test tank_availability --test scheduled_availability
```

Material accounting covers the complete physical world. The energy close is
explicitly **process-only** because tanks and logistics do not carry thermal
state here. This is not a financial close, custody settlement or sealed gym
`PeriodClose`.

## Keep operating through cargo arrivals and storage congestion

`OperationalState::settle_boundary` receives real cargo, transfers opening
stocks and lifts physical inventory at the accepted process cursor. All draws
use opening stock; each destination gets one canonical n-ary fill afterward.
An independent whole-material audit precedes atomic publication. A request
binds the expected history head, so replaying an accepted cargo or lift refuses.
Product-service exports require a supplied specification and native current
coverage. This physical transaction does not issue custody or sale authority.

The `replenished_dispatch` example keeps one world through production, a tank
capacity refusal, an intermediate export, real oil/H2 arrivals and further
production. Its 700 g intermediate tank receives 514 g in the first interval;
a second charge would raise that stock to 1028 g and refuses with the entire
checkpoint unchanged. Exporting the existing 514 g frees capacity. Actual
cargo replenishes the feed and H2 tanks, and the next two-hour interval produces
another 514 g from explicit integrated quantities. Holding the intermediate
instead keeps the next interval blocked even after the new cargo arrives.

On an authorized **RCH worker or DSR build host**:

```sh
cargo run --locked -p forl-world --example replenished_dispatch -- lift
cargo run --locked -p forl-world --example replenished_dispatch -- hold
cargo test --locked -p forl-world --test boundary --test replenished_dispatch
```

The optional cargo arguments are oil-equivalent and hydrogen micromoles. Their
actual synthetic inventories include trace/ash and nitrogen/carry accounts.
The default independent mass witness is 2764.390002437 g opening inventory plus
691.390002437 g arrivals, equal to 514 g intermediate export, 8.070003482 g
process export and 2933.710001392 g closing stocks/holdup. Internal rundowns are
not counted twice. Twelve boundary and seven composed regressions cover this.

## Settle stored feed and process state as one operating interval

The new `forl-world::OperationalState` composes exact `TankFarm` stocks with
the admitted `FlowsheetSequence`. A settlement consumes actual tank withdrawals,
evaluates their inlet enthalpy, advances the audited process, receives actual
products into storage and checks the complete material boundary before publishing
the new checkpoint. Every feed and product has exactly one declared route.
Products sharing a tank arrive in one simultaneous fill.

A late receiving-tank capacity refusal leaves source withdrawals, release
coverage, process holdups, cumulative balances, time and receipt history unchanged.
The same interval can then be retried with a smaller physical charge. The
process sequence retains strict graph/card pins between explicit boundary
operating decisions and preserves its original lifetime energy-residual budget.
A compatible mode change keeps stocks, holdups, time and cumulative accounting;
ordinary settlement never silently accepts a changed model.

The `plant_dispatch` example runs three contiguous intervals through the
existing synthetic L0 cracking model and seven-draw separator. It combines
naphtha and distillate in one storage tank, stores residue separately, and
routes off-gas through an explicit constant-temperature/pressure accumulator.
The accumulator stores `U = H - PV`, exports its previous physical stock,
and accounts for expansion/compression work. After two naphtha-mode intervals,
it explicitly switches to distillate mode before the third interval without
restarting the accepted process or storage history.

On an authorized **RCH worker or DSR build host**:

```bash
cargo test --locked -p forl-world --test settlement
cargo run --locked -p forl-world --example plant_dispatch

# Product capacity (g), residue capacity (g), available hydrogen (micromoles).
cargo run --locked -p forl-world --example plant_dispatch -- 1100 600 30000000
cargo run --locked -p forl-world --example plant_dispatch -- 2000 1 30000000
cargo run --locked -p forl-world --example plant_dispatch -- 2000 600 10000000
```

The default fixture's independently calculated final mixed-product stock is
**1540 g** after three equal oil charges: 514 g in each naphtha-mode interval
and 512 g in the final distillate-mode interval. Its tests project atoms from explicit
formulas independently of the production material-audit helper and check the
process first law across real holdup changes. They also exercise canonical
routing, late capacity, actual H2 and shared-heat shortages, work exhaustion,
complete maps, replay/gap rejection, strict model pins and smaller retries.

Fourteen native regression cases cover settlement and explicit mode changes,
including stale decisions, same-boundary mode-cycle replay and a late capacity
refusal after an accepted change. Tankage remains material-only, so this slice does
not claim a combined tank-plus-process thermal model. It also does not complete
the sealed actor-facing world, event scheduler, custody or money settlement.
See [the operational settlement contract](crates/forl-world/CONTRACT.md).

## Choose corrective blend recipes from available stock

`forl-world::blend_search` searches a declared finite grid of source-tank draw
fractions against actual opening inventories and the destination heel. Every
candidate runs the native tankage transaction, exact elemental quality checks
and, when supplied, the nonlinear Refutas viscosity check. Source heels,
segregation and destination capacity remain binding. Search leaves stocks
unchanged; executing the selected immutable proposal checks the current farm
and all quality evidence again before publishing the native blend.

`OperationalState::settle_blend` applies that proposal to the accepted world at
its current process boundary. It checks the expected history head and pinned
physical context, reruns the proposal against staged stocks, and independently
audits every tank plus unchanged process holdup before publishing. Its receipt
joins the same history as production and cargo transactions. A stale head,
stock, specification or model refuses without changing the checkpoint; an
accepted blend advances neither process time nor cumulative process totals.
Characterized execution returns updated profiles for subsequent decisions.

The objective minimizes a supplied dimensionless preference times actual
withdrawn mass, then total moved mass and canonical fractions. Candidate
budgets are mandatory. Results distinguish an exhaustive grid from an
incomplete search; a partial search without a passing recipe is not a proof
of infeasibility. This is a bounded operational explorer, not a general LP or
pooling solver, monetary valuation or Slate `PlanCertificate`.

On an authorized **RCH worker or DSR build host**:

```sh
cargo run --locked -p forl-world --example blend_recipe -- 40 7
cargo run --locked -p forl-world --example blend_recipe -- 32 7
cargo test --locked -p forl-world --test blend_search --test blend_settlement
```

The synthetic example has 400 g existing product containing 40 g sulfur and
600 g sulfur-free clean stock. It searches seven fractions from zero to a full
draw. A nominal two-thirds draw actually delivers 399.999996 g after exact
integer allocation, so the 5% sulfur limit still fails. The next fraction
delivers 500.000004 g and produces 900.000004 g at an estimated 34.855373514 cSt.
A tighter 32 cSt ceiling requires all 600 g, giving 1000 g at 30.121417189 cSt.

Thirteen regression sources cover actual-stock feasibility, exact grain effects,
nonlinear quality, canonical ties, bounded search, fatal evidence errors and
stale-proposal refusal. Seven additional world regressions cover conserved
stock, unchanged process state, stale decisions, evidence/context rollback and
continuation into later logistics and production. See
[`BLEND_SEARCH.md`](crates/forl-world/BLEND_SEARCH.md) for API and scope.

## Blend actual stocks against nonlinear viscosity and exact composition

`forl-stream::blend` supplies inventory-bound homogeneous-oil characterization
and the plan's mass-weighted Refutas viscosity rule. Its property calculation
uses actual complete inventory masses, including carries, traces, salts and ash.
A 50/50 mass blend of 10 and 380 cSt oils predicts approximately **42.16165 cSt**;
a linear average would give 195 cSt. Model and grade temperatures must match.

`TankFarm::blend_characterized` composes this rule with native atomic tank
blending and existing exact element specifications. It includes the destination's
opening stock, verifies tank generations and actual inventory bindings, and
returns derived profiles for the accepted destination and retained source stocks.
A late viscosity or composition refusal publishes no tank movement. Passing
physical constraints does not create or refresh product-release authority.

On an authorized **RCH worker or DSR build host**:

```bash
cargo test --locked -p forl-stream --test blend
cargo test --locked -p forl-tankage --test characterized_blending
```

The 27 added regression cases cover nonlinear numerical witnesses, actual
integer draw weights, full-mass composition, stale stock and generation binding,
successive blends, heel-induced refusal, temperature mismatch, deterministic
replay and release invalidation. These are supplied Newtonian-oil
estimates at a declared temperature, with no inferred ASTM qualification,
laboratory observation, RVP/RON/RT-70J model or certification authority.
See the [stream](crates/forl-stream/CONTRACT.md) and
[tankage](crates/forl-tankage/CONTRACT.md) contracts.

## Convert actual feed with bounded L0 operating modes

`forl-unitops::l0::L0ConversionCard` adds reacting conversion vectors with
named modes and bounded delta-base controls. Each channel derives its maximum
integer extent from an actual reactant account and an admitted reaction column.
The existing exact apportioner settles the requested conversion, and the
balance engine applies all extents together. Missing hydrogen or competing
channels that overdraw feed refuse the complete operation. Product H/C limits
are checked against the integer inventories, including quantities above the
exact range of floating-point integers.

The `l0_conversion` flowsheet example supplies actual heavy feed and hydrogen,
runs two competing synthetic cracking routes, and sends the resulting material
through a separately characterized product separator. Changing mode changes
naphtha, distillate, hydrogen consumption and actual utility demand. The common
heating capacity is enforced on the audited operating point, while every
species, trace, ash account and energy leg remains on the plant boundary.

On an authorized **RCH worker or DSR build host**:

```sh
cargo test --locked -p forl-unitops --test l0_conversion
cargo test --locked -p forl-flowsheet --test network_l0_conversion
# Mode, severity, H2 supply in micromoles, shared heating capacity in joules.
cargo run --locked -p forl-flowsheet --example l0_conversion -- naphtha 0 2500000 300000
cargo run --locked -p forl-flowsheet --example l0_conversion -- distillate 0 2500000 300000
cargo run --locked -p forl-flowsheet --example l0_conversion -- naphtha 1 2500000 300000
# Deliberate refusals: actual H2 is 37 nmol short; heating is one joule short.
cargo run --locked -p forl-flowsheet --example l0_conversion -- naphtha 0 1750000 300000
cargo run --locked -p forl-flowsheet --example l0_conversion -- naphtha 0 2500000 225124
```

For the same synthetic 343.390002437 g total inlet, independent integer and
caloric calculations and the example agree on these results:

| Mode | Severity | Naphtha | Distillate | H2 consumed | Shared heating |
|---|---:|---:|---:|---:|---:|
| Naphtha | 0 | 172 g | 85 g | 1.75 mol | 225,125 J |
| Distillate | 0 | 86 g | 170 g | 1.25 mol | 233,675 J |
| Naphtha | 1 | 206.4 g | 119 g | 2.15 mol | 216,625 J |

Unconverted material and all remaining gas leave through explicit outlets.
These supplied stoichiometric proxies and
caloric coefficients are synthetic; the declared vector basis is reactant
conversion fraction, and reports explicitly carry L0 and decision-only credit.
Calibrated mass/volume yield tables, the complete family roster, density and
custody quantities, and full BD-119 qualification remain open.

## Store and dispatch physical inventory across intervals

`forl-tankage` adds a well-mixed tank farm with stock carried across intervals,
canonical simultaneous receipts, exact proportional draws and atomic internal
transfers. Declared mass envelopes enforce heel, minimum remaining stock and
capacity on the actual apportioned material, including signed molecular carries,
salts, bound chlorine and ash. A rejected destination leaves both tanks unchanged.
The caller injects the existing exact apportioner through `forl-stream`; tankage
implements no second allocator.

Crude and slop retain origin attribution at the actual integer child masses.
Product tanks admit no origin cohorts. Nonzero receipts advance the tank quality
generation; homogeneous draws preserve it and debit any released quantity.
Covered withdrawals check tank identity, generation, effective specification and
remaining coverage in the same staged operation as the physical draw. Those
checks supply typed verdicts, not a certificate or authority to lift product.

The `assay_distillation` example starts with a synthetic crude assay and shows
the mass on each CDU draw. Its measured atmospheric curve accounts for 75% of
the charge and a separately measured residue accounts for 25%. At a final cut
of 250 °C all of that residue reaches bottoms. Lowering the final cut to 200 °C
also sends the measured 200–250 °C material to bottoms. Both runs check that
recombining all seven draws recovers the original charge. The optional cargo
arguments set its requested mass in kilograms and the allowed rounding error
in milligrams. The example reports the realized cargo mass before distilling it.

```sh
cargo run --locked -p forl-unitops --example assay_distillation -- 250
cargo run --locked -p forl-unitops --example assay_distillation -- 200
cargo run --locked -p forl-unitops --example assay_distillation -- 250 5000000 5
```

The `crude_slate_dispatch` example runs two measured synthetic cargoes through
compatibility screening, a receiving tank and the CDU. Both orders offer the
same 21-tonne light cargo and 98-tonne heavy cargo. Loading the heavy cargo
first admits both and supplies 119 tonnes of crude to the column. Loading the
light cargo first makes the heavy arrival cross the incompatibility threshold
during mixing, even though its proposed final mixture would pass. The tank
keeps its 21 tonnes and only that stock reaches distillation.

```sh
cargo run --locked -p forl-unitops --example crude_slate_dispatch -- heavy-first
cargo run --locked -p forl-unitops --example crude_slate_dispatch -- light-first
```

The `tank_dispatch` example receives two cargos, transfers crude to a charge
tank, runs three actual `CutCard` charges over successive intervals and stores
the returned products in separately segregated tanks. Each complete charge is
staged with every rundown and an independent molecular/material audit. If a
product tank cannot accept its output, the charge consumes no feed and publishes
no partial rundown.

On an authorized **RCH worker or DSR build host**:

```sh
cargo test --locked -p forl-tankage --test exact_movements --test coverage
cargo test --locked -p forl-types --test tank_ids
cargo test --locked -p forl-unitops --test tank_dispatch
# Naphtha and sour-water tank capacities, in mg.
cargo run --locked -p forl-unitops --example tank_dispatch -- 20000 5000
# Deliberate downstream capacity refusals.
cargo run --locked -p forl-unitops --example tank_dispatch -- 1 5000
cargo run --locked -p forl-unitops --example tank_dispatch -- 20000 1
```

The supplied synthetic cargos total 48.02977592 g. Independently calculated
charges are 12.00744398 g, 6.00372199 g and 12.00744398 g; complete stocks and
products retain every molecular, elemental, trace and ash account. The example is
material-only. This first tankage slice uses mass limits, not geometric fill
levels, density or custody volumes; layered mixing, deposition, custody and
full BD-123.1 qualification remain separate work.

## Fire a measured crude charge and account for its distillation duty

The `assay_fired_distillation` example connects an admitted synthetic assay,
representative cargo scaling, actual fuel/air combustion, process heating, and
seven caloric CDU products. Each stage and the complete fuel-to-products boundary
are independently audited for material, molecular, and energy closure. The
boundary includes the actual flue gas and all rejected heat.

```bash
cargo run --locked -p forl-unitops --example assay_fired_distillation -- 20
cargo run --locked -p forl-unitops --example assay_fired_distillation -- 14
```

The declared 14 kg cargo produces 2.8 kg naphtha, 3.5 kg diesel, 4.2 kg atmospheric
gas oil, and 3.5 kg residue. With 20 mol methane, actual combustion releases
16 MJ, the furnace transfers 8.4 MJ into the crude and rejects 7.6 MJ, and the CDU
requires 3.234 MJ of cooling at the supplied outlet states. Fourteen mol methane
still supplies the declared heating duty, with different actual flue composition
and rejected heat. Eight mol cannot support the product enthalpies without
undeclared column heating; thirteen mol cannot reach the declared 600 K furnace
outlet even though the final products' aggregate enthalpy is feasible. Both cases
refuse the operating point.

`network::cdu::CduKernel` supplies this connection for other flowsheets. It runs
the native cut card on the actual mixed feed, evaluates every apportioned product
with its own supplied caloric state, and enforces inclusive signed utility-duty
bounds. Cut configuration, property data, atomic weights, inlet count, product
states, and duty bounds enter its immutable identity. The example is explicitly
synthetic and L0: it supplies fixed recoveries and temperatures, with no claim of
calibrated fractionation response, equilibrium, or plant-performance qualification.

## Generate stripping steam from actual fuel, oxygen and feedwater

The `boiler_stripping` example connects a fired boiler to HP and LP headers and
then to the sour-water stripper. Steam is an actual draw from feedwater, whose
enthalpy increase must fit the heat recovered from real fuel/air combustion.
Fuel or oxygen shortage reduces delivered steam and contaminant removal.
Combustion water stays in the separate flue outlet; it cannot replace missing
boiler feedwater. Unused water, excess steam, flue and treatment products all
remain explicit physical outlets.

On an authorized **RCH worker or DSR build host**:

```sh
cargo run --locked -p forl-flowsheet --example boiler_stripping
cargo run --locked -p forl-flowsheet --example boiler_stripping -- 1000000 2000000 8000000 2000000
cargo test --locked -p forl-unitops --test network_fired_boiler
cargo test --locked -p forl-flowsheet --test network_boiler_stripping
```

Arguments are methane, oxygen, feedwater and HP demand, all in micromoles.
The oxidant fixture includes four actual moles N2 per mole O2. In the supplied
nominal calculation, 2 mol CH4 and 4 mol O2 fund 8 mol steam at 550 K. The boiler
reports 610,400 J combustion release, 475,200 J absorbed steam duty and 135,200 J
rejected heat. After the HP service takes 2 mol, the remaining 6 mol feeds the
stripper. Its supplied sensible energy reduces the separate SWS heating demand
to 202,050 J; the whole external energy boundary closes at 66,850 J net heat.

The boiler enforces actual water/nameplate limits, supplied recovery and duty
limits, and a conservative integer heat reservation with a final caloric
recheck. It uses provided liquid/vapor states on one reference, with explicit
cold standby and firing states in this fixture. It does not infer IF97 states,
flame temperature, saturation, blowdown or boiler startup dynamics. Seventeen
kernel and eight composed regression cases cover this.

## Deliver pressure-qualified steam to actual sour-water stripping

The `steam_stripping` example connects a high-pressure header, its actual
surplus, a low-pressure header and a sour-water stripper. The supplied source
must meet the declared pressure and specific-enthalpy quality envelope before
it can serve a consumer. Cold water, missing quality data and low-pressure
supplies produce unmet demand; unused material and enthalpy remain explicit
outlets. Higher-pressure delivery lets down isenthalpically without inferred
heat or work.

On an authorized **RCH worker or DSR build host**:

```sh
cargo run --locked -p forl-flowsheet --example steam_stripping
# A supply reduction leaves less real steam after the HP service's priority draw.
cargo run --locked -p forl-flowsheet --example steam_stripping -- 5000000 3000000 hot 2000000
# The same water quantity at the supplied cold state cannot qualify as steam.
cargo run --locked -p forl-flowsheet --example steam_stripping -- 8000000 3000000 cold 2000000
cargo test --locked -p forl-unitops --test steam_header
cargo test --locked -p forl-flowsheet --test network_steam_stripping
```

Arguments are source water µmol, source pressure Pa, `hot` or `cold`, and HP
demand µmol. In the default synthetic calculation, 8 mol source water serves
2 mol HP demand and 6 mol stripping steam; the stripped liquid retains 0.1 mol
H2S and 0.1 mol NH3. Reducing supply to 5 mol leaves 3 mol stripping steam and
raises those residuals to 0.5 mol H2S and 0.3 mol NH3. All water, sulfur,
nitrogen and extensive energy remain on the actual external plant boundary.

The header uses supplied caloric states on one plant datum. It is not an IF97
evaluator, boiler model, hydraulic solve or independent phase certificate.
Seventeen header cases and nine composed cases cover this.

## Treat actual desalter brine and stripped sour water

The `water_treatment` example connects actual desalter brine and actual
sour-water-stripper water to a three-product treatment model. Supplied physical
recoveries return effluent, recovered oil and treatment residue; each molecular,
elemental and trace account remains in one of those products. Treatment capacity
is checked against the exact mixed feed mass. Independent material audits cover
each stage and the complete external boundary, and the downstream receipt binds
both upstream stage receipts.

On an authorized **RCH worker or DSR build host**:

```sh
# Maximum salt removal (%), actual SWS steam (umol), wastewater capacity (mg).
cargo run --locked -p forl-unitops --example water_treatment -- 90 5000000 500000
cargo run --locked -p forl-unitops --example water_treatment -- 90 0 500000
cargo run --locked -p forl-unitops --example water_treatment -- 90 5000000 331000
cargo run --locked -p forl-unitops --example water_treatment -- 90 0 331000
cargo test --locked -p forl-unitops --test wastewater --test network_wastewater --test water_treatment_train
```

The supplied synthetic fixture independently expects 330.6034499 g of treatment
feed, split into 318.1237932 g of effluent, 11.3400567 g of recovered oil and
1.1396 g of residue. Removing stripping steam retains more actual contaminants
upstream and raises treatment feed to 335.0234499 g. The 331 g capacity therefore
accepts the nominal case and refuses the zero-steam case with code 111.

Ten native, eight network and six composition regressions cover exact material
recovery, capacities, signed carries, real upstream coupling, receipt ancestry
and independently audited enthalpy duties. The composition example is explicitly
material-only; the reusable network adapter separately evaluates all three
outlet enthalpies and the required signed utility heat. These supplied physical
recoveries do not model biological destruction, COD assays or permit compliance.

## Couple cooling duty to weather and actual water supply

The `cooling_service` example runs a two-stream cooling-water kernel: actual
process material loses exactly the heat gained by the actual water return.
Weather supplies the wet-bulb temperature; a characterized approach, exchanger
area and clean heat-transfer coefficient, fouling resistance, return-temperature
ceiling and rated duty determine the usable capacity. The report exposes
delivered and unmet cooling and the limiting constraints.

On an authorized **RCH worker or DSR build host**:

```sh
# Wet bulb (K), actual cooling water (%), fouling (m² K/W), requested cooling (J).
cargo run --locked -p forl-unitops --example cooling_service -- 295 100 0 300000
cargo run --locked -p forl-unitops --example cooling_service -- 315 100 0 300000
cargo run --locked -p forl-unitops --example cooling_service -- 295 1 0 300000
cargo run --locked -p forl-unitops --example cooling_service -- 295 0 0 300000
cargo test --locked -p forl-unitops --test cooling_water --test network_cooling_water
```

The supplied synthetic fixture independently expects 255,600 J at the nominal
weather, 230,040 J with the hotter wet bulb, 3,834 J with one percent of the
actual water, and zero with no water. The first two cases return process and
water temperatures of 400 K and 410 K respectively.

The adapter checks the actual water inlet enthalpy against the declared supply
temperature, so a warm return cannot be silently reset. Exact integer caloric
limits also prevent a one-joule rounding error from exceeding an allowed outlet
temperature. Seventeen regressions cover these cases, integer-boundary capacity
calculations, foreign references, and independent material and energy audits.
This supplied single-phase development model does not
provide IF97, two-phase condenser duty, tower evaporation, or pump power.

## Account for the actual final-stack emissions

`forl-emissions` projects CO₂, CO, CH₄, SO₂ and H₂S from actual defined-species
inventories at final air outlets. It carries exact molecular nanomoles and
`i128` femtograms using the pinned atomic weights, and retains every other atom
in an explicit unreported inventory. Unburned carbon and sulfur remain in their
actual chemical forms. The physical projection supplies no reporting factors
or permit verdicts.

The `emissions` example runs the existing PSA, fuel-header, process-heater and
flare flowsheet, then accounts for its two actual exhausts. It classifies all
five external products and refuses an unexpected boundary change. Hydrogen
product, heated oil and unused methane are non-air outputs; internal PSA tail
gas and header flows are never counted as additional emissions.

On a configured **RCH worker or DSR build host**:

```sh
# Actual burner and flare O2 supplies, in micromoles.
cargo run --locked -p forl-flowsheet --example emissions -- 3000000 1000000
# Oxygen scarcity preserves CO, CH4 and H2S instead of assuming complete burning.
cargo run --locked -p forl-flowsheet --example emissions -- 500000 0
cargo test --locked -p forl-emissions --test bd_121
cargo test --locked -p forl-flowsheet --test network_emissions
```

The nominal synthetic fixture gives **91.17064 g CO₂** across
the two stacks and **0.06272 g SO₂** at the flare, with the remaining flare
sulfur retained as H₂S, as an independent calculation says.
`EmissionWindow` sums exact per-step amounts over a half-open time window,
keeps source classes separate, rejects duplicate included timestamps and
changed accounting contexts, and rounds to grams only after aggregation.

This is a partial BD-121 delivery; regulatory methods, reported-lane observations,
durable admission and qualification gates remain open.

Complete accounting periods now use `EmissionInterval` and `EmissionPeriod`.
The emissions example declares one synthetic hour and binds its actual final
stack inventories to the converged plant receipt. Missing intervals, overlaps
and boundary cuts through a physical step refuse; an explicitly recorded
zero-flow interval remains valid. The existing `EmissionWindow` timestamp query
retains its original semantics.

## Enforce minimum stable feed on a converged flowsheet

`FlowsheetGraph::with_feed_floors` attaches named physical `FeedFloor` passports
to selected inlet ports. Each floor is an exact mass in femtograms for the
accounting interval. A crude-charge floor can count the crude inlet alone;
wash water, air and other utilities then cannot conceal insufficient feed.

The solver checks floors after recycle convergence and before publishing a
result. A converged point below a floor returns `RunError::UnstableFeed`
(refusal 108), including the unit, passport, actual mass and minimum. An empty
recycle guess may still converge to a stable circulation rate. Zero feed does
not silently turn an operating unit into a shutdown model.

The floor set is canonical and bound into the graph and complete receipt
digests. It leaves the underlying reaction cards unchanged. This is the
minimum-throughput slice of BD-111/BD-120; minimum firing, compressor surge and
physical shutdown/startup transitions remain separate work.

Seven new regressions cover a 40%-of-design charge against a 60% floor, exact
thresholds including signed molecular carries and salts, selected inlet ports,
recycle cold starts, configuration validation and receipt identity. On an
authorized RCH worker or DSR build host:

```sh
cargo test --locked -p forl-flowsheet --test bd_120_graph envelopes
```

## Use PSA tail gas for process heat and account for surplus flaring

The `fuel_utilities` example connects a PSA, fuel-gas header, fired process
heater, relief-gas mixer and flare. PSA recovery changes the actual tail-gas
supply. The header draws that gas first, then only the methane makeup actually
provided. The heater consumes real fuel and air, transfers the available heat
to a process stream, and reports unmet duty when fuel or oxygen runs short.
Surplus tail gas and explicit relief gas reach the flare; its products include
unburned fuel and the sulfur that remains after combustion.

Run only on a configured **RCH worker or DSR build host**:

```sh
# PSA purity %, feed %, makeup CH4 and burner O2 (micromoles), process heat
# and fuel demand (joules), flare O2 (micromoles), relief %.
cargo run --locked -p forl-flowsheet --example fuel_utilities -- 99 100 1000000 3000000 284000 951840 1000000 100
# No PSA feed and only 0.1 mol of real methane makeup: heat becomes fuel-limited.
cargo run --locked -p forl-flowsheet --example fuel_utilities -- 99 0 100000 3000000 284000 951840 1000000 100
# Less burner air leaves unburned fuel and reduces useful heat.
cargo run --locked -p forl-flowsheet --example fuel_utilities -- 99 100 1000000 500000 284000 951840 1000000 100
```

The nominal synthetic fixture independently expects 3 mol hydrogen in the PSA
product, 951,840 J of delivered fuel heating value, no methane makeup draw,
and 284,000 J of process heating, raising the process stream from 300 to 500 K.
The first run, on an x86-64 rch worker at `e9ae734`, gave exactly these values.
The two scarcity examples expect 60,000 J and 174,000 J of process heat; they
have not been run yet. Eight integration regressions specify material and energy closure, the PSA purity
tradeoff, actual makeup use, oxygen shortage, relief routing, signed carries
and repeatable receipts.

The fixture uses supplied synthetic recovery, conversion and caloric data.
Heating values guide fuel dispatch; the actual material enthalpies determine
heat transfer and explicit heat rejection. Prescribed 300 K cooled exhausts
do not establish flame behavior, ignition, boiler/steam performance or permit
compliance. A fixed exhaust state that requires unavailable energy refuses,
including a documented one-joule case at fine material grain. The
[flowsheet contract](crates/forl-flowsheet/CONTRACT.md) defines the boundary,
and the [unit-operations contract](crates/forl-unitops/CONTRACT.md) describes
the reusable fuel header, combustion and fired-heater models.

## Treat sour water and tail gas with solvent and acid-gas recycle

The `sulfur_treatment` example connects sour-water stripping, the oxidation
furnace and Claus train, hydrogen-limited tail-gas treatment, a water knockout,
amine absorption and regeneration, lean-solvent recycle, and stack incineration
in one graph. The default 13 units export recovered acid gas; enabling acid
return adds two units and a second explicit recycle tear. Real hydrogen,
stripping steam, regeneration steam, fresh solvent and furnace air inventories
limit what the connected plant can remove.

Run only on a configured **RCH worker or DSR build host**:

```sh
# H2, regeneration steam, fresh MEA, SWS steam (micromoles), maximum recycle
# passes, returned acid %, actual furnace O2 (micromoles). Last two are optional.
cargo run --locked -p forl-flowsheet --example sulfur_treatment -- 300000 1000000 200000 6000000 256
cargo run --locked -p forl-flowsheet --example sulfur_treatment -- 50000 1000000 200000 6000000 256
cargo run --locked -p forl-flowsheet --example sulfur_treatment -- 300000 0 200000 6000000 256
# Full wet-acid return, first at the original air rate, then with extra actual air.
cargo run --locked -p forl-flowsheet --example sulfur_treatment -- 300000 1000000 200000 6000000 256 100 3090000
cargo run --locked -p forl-flowsheet --example sulfur_treatment -- 300000 1000000 200000 6000000 256 100 3178000
```

The solvent loop starts with an empty numerical tear. Actual fresh makeup,
a half purge and exact lean-solvent return establish the circulating inventory.
Six explicit external products account for stripped wastewater, elemental
sulfur, quench water, recovered wet acid gas, solvent purge and the stack.
The optional acid splitter returns the selected fraction of real regenerator
H2S and water to the furnace feed. Its numerical tear also starts empty, and
only the unreturned fraction remains an external export. At 100% return that
export is physically empty, including its enthalpy.

For the nominal synthetic fixture, the example and an independent calculation give
5,811,000 micromoles elemental sulfur, 176,000 micromoles recovered acid-gas H2S,
2,000 micromoles H2S in the solvent purge, and 11,000 micromoles stack SO2.
Together these account for all 6,000,000 micromoles feed sulfur. Net heat into the
plant is 263,314 J. These are not calibrated refinery predictions. With full
wet-acid return and unchanged air, the elemental sulfur rises to 5,914,914 micromoles,
but stack sulfur also rises to 83,086 micromoles as the furnace loading changes.
Supplying 3,178,000 micromoles of actual furnace O2 gives
5,981,457 micromoles elemental sulfur and 16,543 micromoles total stack
sulfur: 16,542 as SO2 and one as residual H2S from the integer reaction grain.
Each case retains 2,000 micromoles H2S in the solvent purge and closes the
original feed sulfur. Air is never inferred from the recycle target.
CSV output reports actual reagent consumption, wastewater contaminants,
circulating solvent, sulfur and nitrogen closure, required heat and the
independent energy residual.

Thirteen integration regressions cover those known answers, scarce and absent
reagents, partial and full wet-acid return, independent furnace air, quench
water drainage, SRU capacity, signed carries, bounded nonconvergence, invalid
controls, exact external material/energy closure and repeatable receipts.
They pass on an x86-64 rch worker at `e9ae734`, where the nominal run and the
full-return run with 3,178,000 micromoles of furnace O2 reproduced the values
above exactly. The other three command lines have not been run yet.

The example uses supplied synthetic conversion, equilibrium and caloric data,
prescribed water routing, H2S-only absorption, and direct stripping steam in
the regenerator. It does not infer steam-generation cost, an indirect reboiler,
amine degradation, calibrated phase behavior, NOx or permit compliance.
The [flowsheet contract](crates/forl-flowsheet/CONTRACT.md) describes the
boundary and the [unit-operations contract](crates/forl-unitops/CONTRACT.md)
describes the reusable SWS, regenerator and TGTU models.

## Recover sulfur from acid gas and account for the stack

The `sulfur_recovery` example connects real acid gas and furnace air through an
oxygen-limited oxidation reactor, three Claus stages with sulfur condensation,
and an incinerator with its own explicit air feed. Recovered liquid sulfur and
stack gas are the only external products. Air trim, converter activity and
incinerator oxygen change both sulfur recovery and the actual stack composition.

Run only on a configured **RCH worker or DSR build host**:

```sh
# Furnace O2 (micromoles), incinerator O2, converter activity, furnace T (K).
cargo run --locked -p forl-flowsheet --example sulfur_recovery -- 3090000 9000000 1 1600
cargo run --locked -p forl-flowsheet --example sulfur_recovery -- 1590000 9000000 1 1600
cargo run --locked -p forl-flowsheet --example sulfur_recovery -- 3090000 0 1 1600
```

The nominal synthetic fixture starts with 6,000,000 micromoles H2S and gives
5,811,000 micromoles recovered sulfur (96.85%) and 189,000 micromoles stack SO2.
An independent calculation gives the same values. They are not calibrated
refinery results. The CSV also reports unoxidized sulfur, ammonia,
net required heat and the independent plant energy residual. Oxygen shortage
and reaction-grain residuals remain real material in the stack.

Seven integration regressions independently sum external C/H/O/N/S and energy
and exercise air imbalance, converter activity, incinerator oxygen shortage,
signed carries, cold-furnace ammonia, capacity and repeatable receipts. At
`e522da5` they ran for the first time, on an x86-64 rch worker: all seven pass,
and the nominal run gives exactly the 5,811,000 and 189,000 micromoles above. The
example uses supplied conversion and caloric data, fixed stage temperatures
and explicit sulfur draws. TGTU recycle, amine regeneration, SWS, flame kinetics,
NOx chemistry and permit compliance remain outside this fixture.

## Carry hydrogen outages through product inventory and exact blend limits

The `hydrogen_product_campaign` example connects the two-reactor hydrogen model
to explicit oil/gas separation, interval execution, intermediate tanks and a
product blend. It runs normal supply, loss of one source, a complete H2 outage,
then recovery with an actual draw from existing clean blendstock.

`FlowsheetSequence` advances only contiguous, audited physical intervals. It
pins the physical model, carries accepted state, accumulates external atoms
and energy in checked i128 and enforces one lifetime absolute energy-residual
budget. Numerical recycle passes add no physical flow. Interval amounts are
already integrated; the two-hour outage does not silently double its supplied
feed. A failed interval leaves the sequence checkpoint unchanged.

`TankFarm::blend` stages real source withdrawals and one destination fill,
checks the complete final stock including its heel, and publishes only if every
constraint passes. `ElementQualitySpec` calculates exact sulfur, nitrogen or
metal mass fractions from physical inventories and actual atomic weights,
including trace atoms and ash. Passing quality does not grant product-release
authority. A refused blend preserves source stocks, destination stock,
generations and release coverage.

On an authorized **RCH worker or DSR build host**:

```sh
cargo run --locked -p forl-flowsheet --example hydrogen_product_campaign -- 15000
cargo test --locked -p forl-stream --test element_quality
cargo test --locked -p forl-tankage --test blending
cargo test --locked -p forl-flowsheet --test bd_120_sequence
cargo test --locked -p forl-flowsheet --test network_hydrogen_product_campaign
```

The optional argument is the supplied sulfur maximum in mass ppm. With the
synthetic 15,000 ppm limit, independently calculated blend decisions are:

| Interval | Physical consequence | Product stock after blend attempt |
|---|---|---:|
| Normal H2 supply | Both reactors remove sulfur; blend passes | 2.834 kg |
| One H2 source lost | Existing product stock dilutes the poorer new oil; blend passes | 5.683 kg |
| Complete H2 outage | Prospective 144 g S / 8.547 kg fails; production stays in intermediate tanks | 5.683 kg |
| Recovery and corrective draw | Actual 1.4 kg clean stock restores a passing blend | 12.781 kg |

The final product contains 176 g sulfur. The other 80 g of the original feed
sulfur leaves in separated H2S. The full external C/H/S/N balance includes all
gas outlets and opening clean stock. Explicit separators cool oil to the common
300 K zero-enthalpy datum before material-only tank receipt; no general tank
thermal model is implied. Campaign receipts bind accepted physical history,
oil receipts, attempted blends and final stocks. CSV exposes treatment, blend
acceptance, exact prospective composition, product mass and held intermediates.

Eight stream-quality, ten tank-blend, ten interval-executor and seven composed
regression cases cover this. The kinetics,
phase routes and sulfur limits are supplied synthetic data, not calibrated
refinery behavior, ASTM results or product certification.

## Allocate scarce hydrogen and shared heat across two reactors

The `hydrogen_dispatch` example connects two physical gas supplies to a common
hydrogen header and two hydrotreater models. The header mixes admitted gas,
serves the declared consumer priority, and checks the actual delivered H2 mole
fraction. A source below header pressure remains on its unused outlet. Surplus,
unmet demand and the binding pressure, purity or availability passport are
explicit. No compressor or purification operation is assumed.

Both reactors draw from one named heating capacity. The general
`FlowsheetGraph::with_utility_capacities` API also supports separate cooling,
shaft-work input and shaft-work output capacities for selected unit groups.
It checks actual audited demand after recycle convergence and returns refusal
111 on an overloaded service; cooling and generation cannot cancel gross
heating or drive demand. Successful receipts record usage and availability.

Run on an authorized RCH worker or DSR build host:

```sh
# Default: enough H2 for both requested deliveries.
cargo run --locked -p forl-flowsheet --example hydrogen_dispatch
# Lose the backup supply; give reactor B first priority.
cargo run --locked -p forl-flowsheet --example hydrogen_dispatch -- 1000000 0 3000000 B 80 2000000
# Backup pressure below the 2.5 MPa header: preserve that unused gas.
cargo run --locked -p forl-flowsheet --example hydrogen_dispatch -- 1000000 1000000 2000000 A 80 2000000
# Combined heating demand exceeds the available 1.6 MJ service.
cargo run --locked -p forl-flowsheet --example hydrogen_dispatch -- 1000000 1000000 3000000 A 80 1600000
cargo test --locked -p forl-unitops --test hydrogen_header
cargo test --locked -p forl-flowsheet --test network_hydrogen_dispatch
cargo test --locked -p forl-flowsheet --test bd_120_graph utilities
```

Arguments are primary H2 µmol, backup H2 µmol, backup pressure Pa, priority
(`A` or `B`), minimum H2 percent, and available reactor heat J. The primary gas
also contains 100,000 µmol N2. CSV output reports actual H2 delivery, unmet
request, dispatch status and remaining oil sulfur for each reactor; stderr
reports shared heat and the complete plant receipt.

Independent synthetic calculations give 500,000 µmol sulfur removal per reactor
and 1,676,540 J combined heat in the default case. Losing one supply leaves all
1,000,000 µmol sulfur in the lower-priority reactor's oil. Requiring 100% H2
purity rejects the mixed header gas and retains the hydrogen as surplus. Eight
composed regression cases cover those effects, independent external atom
balances, integer rounding, utility boundaries and repeatability.

These are supplied synthetic kinetics and caloric data. Pressure is declared
metadata; the header does not solve hydraulics, compression or an optimal blend.
Its finite-grid policy may reject a minimum-request draw without searching
larger draws. This partial BD-117.1 implementation is not process qualification.

## Produce catalytic-reformer hydrogen while catalyst coke accumulates

The `reformer_hydrogen` example connects the new L1 catalytic reformer to an
actual hydrogen header and HDS consumer. Real P/N/A naphtha drives the supplied
conversion surfaces. Hydrogen comes from admitted reaction extents, and coke
remains in an explicit material/energy holdup between intervals. Every liquid,
light product, unused hydrogen quantity and sulfur product has a physical outlet.

On an authorized **RCH worker or DSR build host**:

```sh
# RON target, available shared heat per interval (J), number of intervals.
cargo run --locked -p forl-flowsheet --example reformer_hydrogen -- 100 2000000 2
cargo run --locked -p forl-flowsheet --example reformer_hydrogen -- 95 2000000 1
# Expose catalyst end-of-run and a shared-heat limit in later intervals.
cargo run --locked -p forl-flowsheet --example reformer_hydrogen -- 100 2000000 3
cargo run --locked -p forl-flowsheet --example reformer_hydrogen -- 100 1177150 2
cargo test --locked -p forl-unitops --test reformer --test network_reformer
cargo test --locked -p forl-flowsheet --test network_reformer_hydrogen
```

The synthetic plant makes 2.235 mol net H2 at RON 100 and 1.660 mol at
RON 95. Actual scarcity raises remaining oil sulfur from 135,335 to 170,000
micromoles. In the two-interval campaign, retained coke rises from 4.3 to 8.6 g,
required WAIT rises from 767.2 to 784.4 K, and shared reactor heat rises from
1,177,150 to 1,185,589 J. A third interval would require 801.6 K, exceeding the
790 K cap. Catalyst and late shared-heat refusals preserve the accepted physical
checkpoint, cumulative balances and history. Opening coke retains its actual
internal energy, so its subsequent warming is included in the duty.

Five composed regression sources independently check external atoms, mass,
energy, real H2 scarcity, retained catalyst state and atomic refusals. The
response and caloric data are
supplied synthetic fixtures. Requested RON is a severity coordinate, not a
measured product-octane result. The example does not use the published kinetics
that [the refinery twin](docs/twin.md) compares with two plants. Industrial H2/HC
circulation, octane FOPDT dynamics, regeneration and truth-rung qualification
remain open.

## Produce hydrogen and treat oil in one audited flowsheet

The `hydrogen_production` example connects steam methane reforming and water-gas
shift, a water knockout, PSA hydrogen purification, hydrodesulfurization, and an
oil/gas separator in one five-unit graph. Methane and steam are the hydrogen
source. Reducing that supply limits sulfur removal; requesting purer PSA product
also changes hydrogen recovery and the amount available to the reactor.

Run only on a configured **RCH worker or DSR build host**:

```sh
# Methane feed (micromoles), requested PSA purity (%), reformer temperature (K).
cargo run --locked -p forl-flowsheet --example hydrogen_production -- 1000000 90 1100
cargo run --locked -p forl-flowsheet --example hydrogen_production -- 250000 90 1100
cargo run --locked -p forl-flowsheet --example hydrogen_production -- 250000 99 1100
```

The CSV reports actual hydrogen delivery and purity, sulfur removal, remaining
oil sulfur, absorbed reformer heat, and the independent plant energy residual.
Water, PSA tailgas, treated oil and reactor offgas are explicit external outlets.
Six integration regressions cover the plan's FX-EDR-20 material example, exact
external C/H/O/S balances, hydrogen scarcity, the purity/recovery tradeoff,
temperature response, zero hydrogen production, and repeatable receipts.
On an x86-64 rch worker at `522829d` the six pass, and the three runs above exit 0 with a plant energy residual of
0 J. The 99% case delivers less hydrogen than the 90% case at the same methane feed, so less sulfur is removed.

The equilibrium constants, recovery curves, caloric data and oil characterization
are synthetic. Water knockout and oil separation use prescribed phase routing.
The example accounts for absorbed heat; furnace fuel, steam generation,
compression, nonideal phase equilibrium, and emissions qualification remain
outside its scope. The [unit-operations contract](crates/forl-unitops/CONTRACT.md)
describes the SMR and PSA validity domains and explicit refusals.

## Explore hydrogen supply and acid-gas recycle

The `hydrogen_recycle` example connects a makeup/recycle gas header, the existing
hydrodesulfurization reactor, a cooled separator, an optional amine contactor,
and a purge splitter through `forl-flowsheet`. Actual hydrogen, hydrogen-sulfide
and nitrogen amounts determine reactor hydrogen partial pressure. That pressure
drives HDS kinetics; actual H2 stock bounds the executed reaction extents.
An H2 shortage therefore raises product sulfur, and exactly zero H2 gives an
explicit no-reaction result. The graph selects its recycle tears automatically.

When enabled, the amine contactor receives a real MEA solvent inventory with
0.01 mol H2S per mol active amine. Captured H2S leaves in a rich-solvent product.
The contactor's three-stage equilibrium and shared loading-capacity card are
characterized at 350 K and 5 MPa; another operating point requires another card.
Solvent circulation changes acid slip, recycle purity and reactor conversion in
the same network. Incoming solvent acid participates in the external balance.

Run only on a configured **RCH worker or DSR build host**:

```sh
# Baseline: purge percentage, maximum recycle passes.
cargo run --locked -p forl-flowsheet --example hydrogen_recycle -- 50 512

# Also supply makeup H2 and active amine, in micromoles per accounting interval.
cargo run --locked -p forl-flowsheet --example hydrogen_recycle -- 50 512 4000000 8000000
cargo run --locked -p forl-flowsheet --example hydrogen_recycle -- 50 512 4000000 1000000

# A hydrogen-limited case with no gas recirculation, then a zero-H2 case.
cargo run --locked -p forl-flowsheet --example hydrogen_recycle -- 100 32 100000 1000000
cargo run --locked -p forl-flowsheet --example hydrogen_recycle -- 50 512 0 8000000
```

Omitting the third argument uses 4,000,000 micromoles of makeup H2. Omitting
the fourth leaves the amine unit out; supplying zero includes its no-solvent
bypass. Purge must be 1–100%, the pass allowance must be positive, and feed
amounts must be nonnegative. These are fixture inventories, not plant-rate units.

CSV output reports the configured feeds, recycle passes, hydrogen partial
pressure, sulfur removal, oil sulfur remaining, purged H2S and net H2S pickup
by solvent. The plant accounting receipt is printed separately. Regression
fixtures encode exact external hydrogen/sulfur/nitrogen and solvent balances,
heating/cooling signs, receipt repeatability, scarcity and zero-H2 cases, and
the effects of purge and solvent capacity. The 100,000-micromole H2 case has
an independently specified maximum of 50,000 micromoles sulfur removal under
the fixture's two-H2-per-S stoichiometry.

The oil characterization, kinetics, solvent equilibrium and caloric data are
synthetic. The separator uses explicit gas/liquid routing, and the caloric
approximation does not establish high-pressure phase equilibrium, compression
work, chemical absorption heat or qualified reaction heats. Rich solvent is an
explicit external product; no regenerator, steam use or solvent recovery is
inferred. On an x86-64 rch worker at `522829d` these suites pass. Each run above converges and exits 0 with a plant
energy residual of 0 J, and the 100,000-micromole case removes exactly 50,000 micromoles of sulfur.

For other flowsheets, `network::thermal` supplies reusable fixed-temperature and
prescribed-duty PH flash adapters, `network::hydrotreater` supplies the reacting
adapter, and `network::amine` supplies the loaded-solvent contactor. Their
operating constraints and accounting rules are described
in the [flowsheet contract](crates/forl-flowsheet/CONTRACT.md).

## Run an exactly audited CDU recycle

The `recycle_cdu` example connects the existing CDU `CutCard` to a mixing
header and recycles the residue through the new `forl-flowsheet` executor.
It checks each unit and the independent plant material and energy boundaries,
and returns a new checkpoint only when every recycle account and integer joule
agrees exactly.

Run on a configured **RCH worker or DSR build host**, as required for all FORL
builds and tests:

```sh
cargo run --locked -p forl-flowsheet --example recycle_cdu -- 128
```

The optional argument is the maximum number of recycle passes. The command
prints product inventories and enthalpies as CSV, with closure information on
stderr. An insufficient pass allowance returns refusal 107.

This is a synthetic integration fixture: two invented components have fixed
formation energies of 2 and 3 J per micromole, and component-specific CDU
recoveries. Its independently calculated fixed point takes 45 passes from zero,
returns 10,000 micromoles of each component as external products, and closes
50,000 J across the boundary, and the example does the same. These are not
calibrated refinery predictions.

The executor also supports explicit compatible kernel replacement, fixed
opening holdups, work budgets and gross inlet mass limits. See the
[flowsheet contract](crates/forl-flowsheet/CONTRACT.md) for its public accounting
rules and remaining scope.

## Run a coupled distillation case

The `distillation` example processes a synthetic 228 kg hourly feed through atmospheric draws,
vacuum flashing and wash carryover. It also recovers diesel and pumparound heat into the crude,
computes furnace fuel from the total enthalpy change, and audits each unit and the complete train.

Arguments are first-draw temperature (K), pumparound duty (J/h), vacuum pressure (Pa), wash rate
(kg/h), and optional exchanger fouling age (days, default zero).

```sh
cargo run --locked -p forl-unitops --example distillation -- 380 0 19000 12.5
cargo run --locked -p forl-unitops --example distillation -- 380 20000000 19000 12.5
cargo run --locked -p forl-unitops --example distillation -- 380 0 19000 12.5 365
```

The CSV lists each product's mass and light-component mass. Standard error reports the furnace
inlet temperature, heat recovery, fuel, signed vacuum duty and integer energy residuals.
These three synthetic cases give the following results over one hour.

| Operating case | Furnace inlet, K | Furnace absorbed heat, MJ | Fuel heat, MJ |
|---|---:|---:|---:|
| Clean exchanger, zero pumparound duty | 315.820 | 136.903 | 161.062 |
| Clean exchanger, 20 MJ/h pumparound duty | 343.493 | 121.129 | 142.505 |
| 365 days of fouling, zero pumparound duty | 308.464 | 141.096 | 165.995 |

The same pumparound duty affects fractionation and supplies the recovered heat. A withdrawal above
available column heat refuses. Each run checks that recombining the products reconstructs every
input account and that all unit and aggregate energy residuals are zero joules. Liquid wash droplets
retain their liquid enthalpy when they join the vacuum overhead.

The pressure, caloric, heat-transfer, fouling and wash cards are explicitly synthetic. The caloric
model has constant phase heat capacities and pressure-independent enthalpy inside supplied
temperature and pressure bounds. Process calibration and validation against operating data remain open.

The pressure–enthalpy API `thermal_flash::ph::flash_inventory_ph` solves for temperature and the
material phase split from an energy target. It has explicit iteration and integer-joule tolerances.
A single participating component can resolve its liquid–vapor allocation at saturation. Every
accepted result reports the residual on the actual integer product inventories.

## Running an atmospheric-column draw

The `forl-unitops` example fits a requested draw rate from component rates and
card-evaluated volatility odds. It writes weights for the seven product ports.
For example, two feeds of 100 units each with odds of 4:1 and 1:4 supply an
exact diesel draw of 100 units, with 80 from the first feed and 20 from the second.

```sh
cargo run --locked -p forl-unitops --example fit_draw -- diesel 100 0 <<'CSV'
component,rate,odds_numerator,odds_denominator
0,100,4,1
1,100,1,4
CSV
```

The material kernel applies the fitted weights to component inventories and their
bound chlorine. Free salts and other whole-stream traces require explicit recovery
rules. The vacuum-unit kernel separately transfers residue into heavy vacuum gas oil
at a characterized wash rate. See the [unit operations contract](crates/forl-unitops/CONTRACT.md).

## Replaying a WK0 forecast

From the repository root, point the replay command at the archive containing the inputs listed in
`forecasts/wk0/inputs.jsonl`. Each filename is the 64-character BLAKE3 digest of its bytes.

```sh
python3 scripts/forecast/wk0_registrations.py replay \
  --store "$FORL_FORECAST_INPUTS" --cores 1 --mem-gb 1 --wall-min 5 \
  --only F3-ontario-utilization-2026-12-15
```

Replay checks the committed registration, frozen question set, source locators, and archive bytes, then recomputes
the point, model metadata and 19 quantiles for the entrant and its companions. The report identifies each matched
registration and its distribution digest. Omit `--only` to replay the ledger. A missing input returns 506 and
a digest or model mismatch returns 505. The command works offline and leaves the ledger untouched.

The `build` command also accepts `--inputs-as-of <UTC instant>`. For each input URL it selects the latest
capture whose response had finished by that instant, including a capture completed exactly at the cutoff.
The chosen digest, completion time and cutoff travel together through the drafts, registrations and replay.
Repeating the same build reuses its drafts. A conflicting build for the same question is refused. Pass the same
`--store` to registration so it can recompute the bounded models before issuing any companion. Replay also
checks the cited completion times and digests against the archive index. Older WK0 fetches recorded request start and can still be
replayed by commitment. A bounded build needs completion-timed captures for every input and returns 510
when the archive cannot establish availability. The input cutoff does not backdate forecast admission.

To compare all public F1, F2 and F3 entrants against their registered companion models, use the same archive in a
checkout with the indexed commits reachable from `origin/main`.

```sh
python3 scripts/forecast/wk0_registrations.py scorecard-observed \
  --store "$FORL_FORECAST_INPUTS" --cores 1 --mem-gb 1 --wall-min 5
```

The JSON report lists each entrant registration as pending, abstained, excluded with a reason, or scored. For a
scored registration, it reports the archive digest, signed lead time, CRPS and the loss difference against each
companion. A negative difference favors the entrant. The comparison table averages unique matched questions within
each author, family, lead class, horizon, unit, score version and baseline. Repeated scored submissions in a group
are listed under `ambiguous_questions` and omitted from that group's mean. Use `--as-of` to bound the response
completion time of the archive fetches considered. These comparisons describe the first archived observation.
Official first-release resolution and calibration qualification require further evidence.

## Delivery phases

Phases are gates, not dates: each one ends only when its exit record passes. The calendar is a staffing guide only.

| Phase | Indicative timing | Main deliverables |
|---|---|---|
| WK0 | weeks 0–2 | Archive ten vulnerable public corpora; owner packet; registry-lock drafts; forecast-ledger skeleton; workspace skeleton |
| M0 | ≈ months 0–2 | Public-data substrate, claims ledger, element ledger C0, first fidelity and forecast gates |
| M1 | ≈ 2–6 | Sealed L1 refinery world, gym lanes, first agent batteries and competence gates |
| M2 | ≈ 6–12 | Market kernel, decision service, shared M2 branch |
| M2-PILOT | ≈ 6–12 | Read-only real-lane overlay; runs only if a pilot is signed |
| M2-PUBLIC | ≈ 6–12 | Public delivery arm: specialty archetypes, private board, confirmation lane |
| M3 | ≈ 12–18 | Production packs, treasury and title, the accounting bridge, scale-out |
| M4 | ≈ 18–24 | MILP scheduling, capital allocation, integrity (RBI), calibration claims |
| M5 | ≈ 24–30 | Company board, MX3L market tier, multi-site worlds |
| M6 | ≈ 30–36 | L2/L3 fidelity admission, calibrate-down, the DAE lane, external-agent certification |

## Working with the beads

The beads are self-contained work orders: each one carries its background, scope, contracts, acceptance criteria,
unit and property tests, end-to-end scripts with logging fields, failure modes and refusal codes. An implementer should
not need to open the plan. Install [`br`](https://github.com/Dicklesworthstone/beads_rust) and
[`bv`](https://github.com/Dicklesworthstone/beads_viewer), then from the repository root:

```bash
br ready --json                      # beads with no open blockers
br show <id> --json                  # one bead in full
br list -l phase:M1 --json           # filter by label
bv --robot-triage                    # graph-aware triage (always use --robot-* flags)
bv --robot-plan                      # parallel execution tracks
```

Labels: `phase:<id>`, `wp:<work package>`, `crate:<forl-crate>`, `gate:<key>`, `kill:<id>`, `exit:<phase>`,
`conditional:<trigger>`.

Graph facts after the X2 cross-model review: 633 issues (the program epic, 10 phase epics, 52 work-package epics, 377
plan beads BD-001 to BD-377, and 193 split children), 2,660 blocking edges, 24 conditional beads held until their
trigger fires, and 0 cycles. WK0 work has since added one split child (BD-015.1), giving 634 issues and 2,662 edges.

### Closing a bead

A close must pass `xtask lint close-reasons`. The policy is `registries/close_policy.toml`. Run the lint on an rch
worker before the close: FORL builds and tests only on rch workers and dsr build hosts, and the repository's GitHub
workflows are disabled. The procedure:

1. Commit the evidence: the record under `evidence/<BEAD>/`, for example `test_output.txt` headed
   `# command: cargo test -p <crate> --test bd_nnn`.
2. Run `python3 scripts/beads/close_receipt.py <issue-id>`. It records each blocker's status at that instant in
   `evidence/<BEAD>/close_receipt.json` and the hash-chained `evidence/close_receipts.jsonl`. It refuses (exit 8) while
   a blocker is open. Commit the receipt.
3. Close with a typed reason that carries:
   - `record:evidence/<BEAD>/<file>`;
   - `test:<crate>/<target>` or a registered `check:<name>`;
   - `blake3:<the record's digest>`;
   - the `receipt:blake3:<digest>` that step 2 printed.

A generic reason ("done"), a digest from another command, a missing `bd_nnn` target, or a close over an open blocker
each fail the lint with exit 8.

## Rebuilding and checking the plan

The plan is generated from its parts, and the bead tables in §72 are generated too. After editing a part:

```bash
cd planning/plan_parts
python3 gen_partXI/gen.py 14_partXI.md       # regenerate the §70–§72 bead tables
python3 check_beads.py                       # DAG checks: unknown deps, cycles, later-phase deps
python3 check_gates.py                       # every gate has an on-time producer
python3 assemble.py                          # rebuild COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md

cd ../beads_conversion
python3 -I export_beads.py ../plan_parts/gen_partXI beads_export.json
python3 check_br.py --quiet                  # br graph versus plan: G1–G7 graph checks, D1–D5 description checks
```

`check_br.py` must report 0 errors. Its warnings list blocking edges that exist in `br` but not in the plan: test
placements, last-child edges for split beads, and the like.

## Open owner decisions

Some choices belong to the owner, not to the plan. Until each is ruled, the affected beads carry fail-closed defaults.
The full list is in [`planning/beads_conversion/OWNER_QUESTIONS.md`](planning/beads_conversion/OWNER_QUESTIONS.md).
The main ones:

| Item | Question |
|---|---|
| OPEN-OWN-02 | Crate and pack namespace |
| OPEN-OWN-04 | Licences for API 581, MPMS 11.1 and the D4737 tables |
| OPEN-OWN-15 | Ratifying the four premises |
| OPEN-OWN-17 | Admitting the Clarabel solver |
| OPEN-OWN-18 | Ratifying the C0 basis |
| OPEN-OWN-19 | Signer custody and algorithm |
| OPEN-DATA-02 | See `OWNER_QUESTIONS.md` |

## How this plan was made

In short:

1. Deep research.
2. Six research reports.
3. A modes-of-reasoning architecture analysis.
4. A Brenner hypothesis session.
5. Fifteen parallel part drafts, assembled against the spine.
6. Five multi-model review rounds (Claude, Codex, Gemini) until the review loop reached steady state.
7. An external deep review that added the A01–A12 expansion tracks.
8. Conversion into `br` beads.
9. Eight measured rounds of bead elaboration and polishing. The last two were cross-model reviews: X1 (Codex and
   Gemini) over the critical chain and phase exits, and X2 (Codex) over the other 524 beads.

[`CHANGELOG.md`](CHANGELOG.md) has the numbers for each step.

## License

FrankenOilRefining is licensed under the MIT License with the repository's Anthropic/OpenAI rider, the same terms as
FrankenSim. See [LICENSE](LICENSE) for the exact terms.
