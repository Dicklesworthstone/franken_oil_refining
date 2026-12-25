# RC-33.71 · Who burns too much: FORL's heaters and Detroit's beside a design house's numbers
> Phase M1 · Reality check 2026-12-22 · Owner crate forl-flowsheet · Priority P1

## Purpose and value
The owner asked on 22 December 2026 for a twin with real physics and real data, and for no older versions that linger. FORL's crude and vacuum heaters burn 84 thousand Btu for a barrel of crude where those in Detroit burn 31 to 52, and its reformer burns a third less than Detroit's (RC-33.66). One plant cannot say which of the two stands alone. A third voice can: the report on four reference refineries that SINTEF and IEAGHG had Amec Foster Wheeler write for the ReCAP project prints the fuel of each unit for a tonne of its feed. This bead foretells five of these numbers and then opens them.

## Background and governing rules
- **The judge.** Amec Foster Wheeler, ReCAP project, "Evaluating the Cost of Retrofitting CO2 Capture in an Integrated Oil Refinery: Description of Reference Plants", revision F02, on SINTEF's pages ([file](https://www.sintef.no/globalassets/project/recap/d2_bd0839a-pr-0000-re-001_revf02.pdf)). Its table "Specific utility consumptions for main process units" (PDF page 30) has a column with the fuel fired, in Gcal for a tonne of feed.
- **What it is worth.** The table comes from the design house's own database, "populated with data of past Projects", and was typed into planning models. It is a designer's experience and no measurement. So no level can rise by it. It can say whether FORL or Detroit is nearer to what designers expect.
- **What was seen before this rule was stamped.** The whole text was read with every digit covered, and no picture was looked at. The signs and the number of digits could be seen: each cell of the fuel's column has one digit before the point and three behind it, the cracker's too, so a zero cannot be told from a number. In words the report says that its crude and vacuum heaters burn fuel oil and all others gas, that the yields of its crudes come from a simulation, and it gives its fired duties beside a net heating value. Its table of carbon dioxide has a dash for the gas that the cracker burns. So the cracker's feed heater has no counterpart there and is left out. The crude unit's numbers include the gas plant's.
- I know none of its numbers. What I expect from other reading stands under "How it will be judged".
- FORL builds and tests run only on `rch` workers and `dsr` build hosts, never on GitHub-hosted runners (AGENTS.md §2). Work on `main`; no worktrees or side branches. Never edit another agent's uncommitted files.
- Closing needs the BD-022 evidence triple and a close-time receipt; never close over an open blocker (§72.2 rule 3).

## Scope
Five numbers of FORL's refinery from crude in its usual hour, as it stands since RC-33.70, the same five of two rivals, a stamped forecast, the five printed numbers, a test, a script, documents. Not here: steam, power, cooling water, base loads, yields, balances and emissions of the report. Their digits stay covered, because they can judge a turbine, a steam account and the whole refinery later. Nothing in FORL's refinery is changed by the outcome.

## Design and contracts
1. **FORL's number** for a unit is the net heat of the fuel that its heaters burn in an hour, divided by the tonnes that the unit is fed. Net means the fuel's gross heat less the heat of condensing the water that its flame makes, at 25 °C and by FORL's own two records of water. Water that the gas brought along as vapor is not counted. One Gcal is 4.1868 GJ; the other calorie would move every number by 0.07 in 100.
2. **The five units and their feeds.** Crude unit: the crude tower's heater over the crude. Vacuum unit: its heater over the residue that enters it. Reformer: its four heaters over its naphtha. Gas oil hydrotreater: its heater over its diesel. Coker: its heater over the fresh residue, without the recycle.
3. **First rival, a copy of Detroit.** Printed heat over printed barrels, test by test, and then the plain mean of the tests: the crude and vacuum heaters together in 2017 to 2019 (six); the reformer's charge heater (2015, 2018, 2020) and its interheaters (three runs of 2015 as one test, 2018, 2020), the two means added; the gas oil hydrotreater and the coker of August 2020 (one each). They are gross and become net by the gas that a laboratory analyzed there in 2022. Barrels become tonnes with the density of FORL's own feeds, because Detroit prints none. The heat that crude and vacuum heaters burn together is split as FORL's is.
4. **Second rival, a copy of Taranto.** The fuel of 2005 for a tonne of charge: crude units, reformer and the second hydrotreater; oil at 40.4 and gas at 49.5 TJ for a kilotonne, which are net. The crude units' fuel is split as FORL's is. Taranto has no coker, so this rival has four units.
5. **Order.** The rule is stamped. The test prints the forecast and both rivals. The forecast is written down and stamped. Then the five cells are opened. A small program shows them and nothing else, and what it showed is kept.

## How it will be judged (written before any digit was uncovered)
1. **The five units:** root mean square of FORL's misses, each as a part of the printed number, at most 25 in 100. The limit is chosen without a source.
2. **Better than a copy:** FORL's root mean square is smaller than Detroit's over the five, and smaller than Taranto's over the four.
3. **Who stands alone:** the crude and vacuum units together, for a tonne of crude, the report's two numbers joined by FORL's own share of residue. By ratio this lies nearer to FORL's number or nearer to Detroit's mean. The documents name the one that lies farther, whichever it is.
4. **Second calculation** in Python without FORL's code, from the day file's first hour: the five numbers of that hour within 1 in 10^4.
- **What I expect.** Judgment 1 fails, because the reformer burns far too little: Taranto's took three times as much fuel for a tonne of feed. The crude unit comes nearer to FORL than to Detroit. The coker is the best of the five.
- **Told, not judged:** each miss alone; the same with the hydrotreater's exchanger at 48 K; the coker without recycle; gross instead of net heat.
- **What follows.** The row "Heaters, heat for each barrel" stays at level 1 in every case. Its text says who stands alone, and what remains open.

## Inputs and dependencies
- RC-33.66 (heaters held against Detroit) and RC-33.70 (the refinery's own gas and the fires of coker and hydrotreater).

## Outputs and downstream consumers
- `crates/forl-flowsheet/tests/heaters_design_house.rs`, `scripts/plant/design_house_reference.py`, `scripts/e2e/rc_33_design_house.sh`
- five figures in `tests/fixtures/plant/`, `docs/twin.md`, `docs/delivery/bridge_plan.md`, evidence in `evidence/RC-33.71/`
- Whoever mends the reformer's or the crude unit's heat finds here a hint which of the two is worth mending first.

## Acceptance Criteria
- [ ] Judgments 1 to 4 are carried out as written, in the order of design 5, and a failure is reported as a failure.
- [ ] Every document says that the judge is a design house's database and no measurement, and that no level rose by it.
- [ ] The repository holds five numbers of the report with their page, and no table and no drawing of it.
- [ ] What stays covered of the report is named, so that it can still judge blindly.

## Gates, statistics and kill criteria
None. This bead holds no §66 gate key and decides no kill. It never asserts a current qualification.

## Test plan
### Unit and property tests
- `cargo test --locked -p forl-flowsheet --test heaters_design_house`: the judgments, net below gross for each fuel, and both rivals from the figures' table.
### End-to-end scripts
- `scripts/e2e/rc_33_design_house.sh` runs the test and the second calculation, and plants one fault for each.
### Logging and evidence
- One JSON line per check with `ts`, `check`, `ok` and what was counted.

## Failure modes, refusals and edge cases
- If a cell is empty or zero, the unit is left out and the judgment says so. It is not replaced.
- If the printed unit of the column is not heat for a tonne of feed after all, the bead stops and says so.
- A fuel whose net heat cannot be calculated, because its composition is unknown, is refused and not guessed.

## Open questions, owner rulings and risks
- No owner's ruling is asked for here. The report's drawings carry a notice that they may not be reproduced without permission. None is copied, and that is told to the owner.
- A design house counts what stands at its unit's fence. Its hydrotreater may have a second heater for the stripper, its reformer one for the stabilizer. FORL has neither. The table does not say, so a miss there has more than one possible cause.
- The report's crude and vacuum heaters burn fuel oil, FORL's burn gas. On net heat that changes little, but the chimneys differ.

## Definition of done
Every criterion above is met, or amended openly in this text, with its evidence in `evidence/RC-33.71/`. The whole suite is green on the commit or on one with the same code, and a close-time receipt exists. A law that misses its limit and is told as a miss does not keep the bead open. A refusal-only path never closes it.

## Provenance
The owner's wish of 22 December 2026 for a far more detailed and realistic twin without older versions that linger; RC-33 in `docs/delivery/bridge_plan.md`. Not a §72 plan row: if the owner adopts it into the plan, add the row in `planning/plan_parts/` and regenerate.
