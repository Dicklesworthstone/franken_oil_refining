# RC-33.66 · What a refinery's heaters burn for each barrel, held against stack tests of 2015 to 2019 in Detroit
> Phase M1 · Reality check 2026-12-22 · Owner crate forl-flowsheet · Priority P1

## Purpose and value
The owner asked on 22 December 2026 for a twin with real physics and real data. FORL's refinery from crude says how much heat its crude, its vacuum residue and its naphtha take, but no heater in it burns anything, and nobody has checked those heats against a plant. The stack tests that Michigan publishes for Marathon's refinery in Detroit print, for each run, the barrels a day that a unit took and the heat that its heaters burned. That is a measured judge for the heat of three units at once: the preheat train and both towers in one stack, the reformer's reactions in two others. This bead foretells those heats from FORL's refinery before they are read, and then gives FORL's heaters their fuel.

## Background and governing rules
- **What is known already, and from where.**
  - RC-33.33 opened the heat inputs of August 2020: reformer's charge heater 112 and interheater 97.9 million Btu/h in the first runs, coker heater 208, gas oil hydrotreater 49.7. RC-33.30 opened June 2022, charge heater (140) and interheater, and RC-33.33 the coker heater of November 2022. No charge rate of any test was opened. So the reformer's pair of August 2020 is told here and judges nothing.
  - RC-33.38 opened the heat of a year of every heater at Trecate, not the tonnes that they belong to.
  - The Detroit reports of 2015 to 2019 that judge here were read with every digit covered. Their pattern shows that a crude charge has six digits, a reformer's five, and that the heat input has three digits at the crude unit and at the charge heater, and at the interheater two before the point or three. Test dates and the names of the heaters were read.
- **What I expect, written down before anything was opened.** For the reformer a count in my head gives FORL about 165,000 Btu fired for each barrel. I believe, from memory and unchecked, that Detroit's reformer is rated somewhat above 20,000 barrels a day; August 2020 would then be near 250,000. So the reformer's forecast will probably come out a third too low. For the crude unit I have no such number.
- **A known reason to miss at the crude unit:** the reports name a second vacuum heater with a stack of its own. The shared stack may then lack part of the vacuum unit's heat, and FORL's sum of both heaters may come out too high for that reason alone.
- The refinery's heat input comes from its own meters and its own fuel analysis. In August 2020 the flow foretold from the printed heat was 12 to 26 in 100 below the flow that was measured in four such stacks (RC-33.33). A miss of that size can be the meter's.
- FORL builds and tests run only on `rch` workers and `dsr` build hosts, never on GitHub-hosted runners (AGENTS.md §2).
- Work on `main`; no worktrees or side branches. Never edit another agent's uncommitted files.
- Closing needs the BD-022 evidence triple and a close-time receipt; never close over an open blocker (§72.2 rule 3).

## Scope
An exchanger between the reformer's outlet and its feed, the heaters of the crude tower, the vacuum tower and the reformer with their fuel and flue gas, the figures of the tests, a test, a second calculation without FORL's code, new rows in the day file, a script, and documents. Not here: the coker's and the hydrotreater's heaters (their feeds come cold in FORL, so they are told and not judged), what gas the refinery makes against what it burns (a bead of its own), burners and tubes, and NOx.

## Design and contracts
1. **The crude and the vacuum heater** give what FORL's day file says behind the preheat train, as the mean of its 24 hours: 252.745 and 67.182 GJ/h for 637.5 t/h of Leona. With the crude's printed gravity of 0.91 against water of 999.016 kg/m3 at 60 °F that is a heat for each barrel of 158.987 litres.
2. **The reformer's exchanger.** Counterflow. The feed with its recycle gas leaves it 80 K colder than the last bed's outlet comes in. The number is Reichstett's for its eight tubular exchangers ([CORDIS EE./00143/84](https://cordis.europa.eu/project/id/EE.-00143-84): "did not allow an approach better than 80 deg. C", feed at 420 °C before a furnace of 500 °C). Litvínov's plate exchanger, 48 K by design ([Alfa Laval](https://assets.alfalaval.com/documents/pae4efa6b/alfa-laval-packinox-unipetrol-case-story-en.pdf)), is told. If hot and cold cross anywhere along the exchanger, boiling included, it is refused.
3. **The reformer's heaters** give the feed the rest of its way to the first bed, and each later bed's feed its way back up, with FORL's own beds. The barrels are those of the fresh naphtha, 54.04 t/h, with its lumps' pure densities at 60 °F mixed by volume.
4. **Heat fired** is heat given over what is left of the fuel's gross heat after the stack and the walls. The stack's loss is `heater::flue` with the oxygen and the stack temperature that the same runs print, Detroit's fuel of June 2022 and dry air of 293.15 K. The walls lose 2 in 100, the invented number of RC-33.26. For the reformer each stack has its own loss: the charge heater's stack for the first heater, the interheaters' for the others.
5. **Which number of a report counts:** the first page that prints charge rate and heat input for the same runs, and its column of averages, or the mean of its runs where it has none. The reports before 2020 call the stack temperature "sample temperature" with the same sign Ts, and it is read as that. The two reports of June 2018 print no temperature, as their covered text shows: each takes the mean of the same stack's tests of 2015 and 2020. Reports that print the same runs again count once: 20190611 and 20190717 both print the test of 11 and 12 June 2019, and the first of them counts. A report whose own words name another heater than expected here is left out and named. Units and signs that the scan garbles are read from the picture of the page.
6. **Order.** Charge rate, oxygen and stack temperature of the judged tests, and the stack temperatures of August 2020, are opened first. The forecast of each heat input is then calculated, written down and stamped. Only then are the heat inputs, the flows and the fuel factors opened, and Trecate's heat for each tonne.
7. **Heat input is read as gross heat,** as the fuel factor of the same table asks. Read as net heat it is told.

## How it will be judged (written before anything was opened or calculated)
1. **Crude and vacuum heater**, six tests of 2017 to 2019 (reports 20170822, 20180606, 20190109, 20190611, 20190815, 20191031): the root mean square miss of the foretold heat input. Allowed: 15 in 100.
2. **Reformer**, charge heater and interheaters together, because four heaters share one of the stacks and the reports do not say which hangs where: the pairs of July 2015 (20150721 with 20150723) and June 2018 (20180626 with 20180627). Each pair's sum of the heat inputs, foretold with each test's own charge rate, FORL's heat divided between the stacks as in design 4. Allowed: 15 in 100 for the root mean square of the two.
3. **Rivals.** For the crude unit: the fuel for each barrel that EPA's contractor measured at Tosco's crude heater in 1981, mean of its two days (RC-33.26), and Trecate's declared heat of its two crude units and its vacuum unit over the tonnes of both crude units, the tonnes being the declared heat over the declared heat for each tonne. Tosco's is a weak rival, since no vacuum heater is in it. Trecate's heat may hold steam. For the reformer: Trecate's declared heat for each tonne of its semi-regenerative and of its cyclic reformer. FORL is worth more than a copy only if it misses by less than every rival of the unit.
4. **Second calculation** in Python from the day file alone: every heat fired within 0.1 in 100.
5. **Books.** What the exchanger takes from the outlet stands in the feed to the joule. Heat given, stack loss and wall loss add up to the fuel's gross heat within 1 in 10^9.
- **Told, not judged:** the reformer's pair of August 2020; the heat that each stack's flow and oxygen ask for; net instead of gross heat; an approach of 48 K; walls that lose nothing or 4 in 100; air of 273.15 K; the crude heater alone; FORL's first crude tower with its plant's own 221 °C before the heater; whether a heater's heat follows its charge from test to test; and the coker's and the hydrotreater's heat for each barrel beside FORL's.
- **What follows.** A new row "Heaters, heat for each barrel" in docs/twin.md: level 2 if 1 and 2 hold, level 3 if FORL also beats every rival of 3 in both units, otherwise level 1. FORL's heaters get their fuel in every case, with the misses beside it.

## Inputs and dependencies
- RC-33.62 (the day of the refinery from crude), RC-33.63 (the preheat train), RC-33.50 and RC-33.51 (the reformer on Leona's naphtha), RC-33.26, .30 and .33 (the flue gas law and Detroit's fuel), RC-33.38 (Trecate's heaters).

## Outputs and downstream consumers
- `crates/forl-flowsheet/src/heaters.rs`, `crates/forl-flowsheet/tests/heaters_per_barrel.rs`, `scripts/plant/heaters_reference.py`, `scripts/e2e/rc_33_heaters.sh`
- new rows in `tests/fixtures/plant/`, `docs/twin.md`, `crates/forl-flowsheet/CONTRACT.md`, `docs/delivery/bridge_plan.md`, evidence in `evidence/RC-33.66/`
- The day file gets, for each heater, its fuel, its flue gas with temperature and make-up, and its losses. The website's session can then show a stack that fits its heater.

## Acceptance Criteria
- [ ] Judgments 1 to 5 are carried out as written, in the order of design 6, and a failure is reported as a failure.
- [ ] Every document says which of Detroit's heats were known before.
- [ ] Every number in the library has its source or is called invented, and every figure used stands in the figures' table with its report and page.
- [ ] The day file has fuel, flue gas and losses for the crude heater, the vacuum heater and the reformer's four heaters, and no older statement is left standing that the refinery's heaters burn nothing.

## Gates, statistics and kill criteria
None. This bead holds no §66 gate key and decides no kill. It never asserts a current qualification.

## Test plan
### Unit and property tests
- `cargo test --locked -p forl-flowsheet --test heaters_per_barrel`: the judgments, the books, an exchanger whose streams cross, a heater without heat, a stack colder than the air, and twice the feed with twice the fuel.
- `cargo test --locked -p forl-flowsheet --test crude_state` holds the day file.
### End-to-end scripts
- `scripts/e2e/rc_33_heaters.sh` runs the test, the second calculation and the figures' check, and plants one fault for each of them.
### Logging and evidence
- One JSON line per check with `ts`, `check`, `ok` and what was counted.

## Failure modes, refusals and edge cases
- Oxygen as high as in air, a stack colder than the air, or heat that runs from cold to hot are refused with code 106 or 110 and never stretched.
- Detroit's crude, its products and its recycle gas are not printed. FORL's Leona and its reformer's recycle ratio stand in for them, and a miss may come from there.
- A test is run at a high load by its rules. It says little about a quiet day.

## Open questions, owner rulings and risks
- No owner's ruling is asked for here. The reports are public records of Michigan's environment agency; single numbers are used with their source.
- The risk is that six tests of one stack are one plant and not six. The verdict says so.

## Definition of done
Every criterion above is met, or amended openly in this text, with its evidence in `evidence/RC-33.66/`. The whole suite is green on the commit or on one with the same code, and a close-time receipt exists. A law that misses its limit and is told as a miss does not keep the bead open. A refusal-only path never closes it.

## Provenance
The owner's wish of 22 December 2026 for a far more detailed and realistic twin; RC-33 in `docs/delivery/bridge_plan.md`. Not a §72 plan row: if the owner adopts it into the plan, add the row in `planning/plan_parts/` and regenerate.
