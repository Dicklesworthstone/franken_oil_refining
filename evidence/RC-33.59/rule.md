# RC-33.59 · What a cracker's regenerator sends up its chimney: the coke's sulfur and the heat of burning it, held against commercial units
> Phase M1 · Reality check 2026-12-22 · Owner crate forl-flowsheet · Priority P1

## Purpose and value
RC-33.58 gave FORL a measured share of the feed's sulfur that goes with a cracker's coke: 3.25 in 100, the average of fourteen feeds in a small laboratory bed. One riser says 5. Trade articles say 5 to 30 without showing a measurement. The share decides how much sulfur dioxide a refinery's largest single chimney sends out, and nobody has held FORL's number against a real chimney. The next step, a cracker as a unit of the network, needs a regenerator that burns this coke in real air and hands its heat to the catalyst. So this bead asks both questions of commercial units: how much sulfur dioxide, and how hot is the bed.

## Background and governing rules
- **A commercial cracker with its regenerator's gas analysis:** US 4,153,535 (Vasalos and others, Standard Oil of Indiana, 1979; the same examples in part in US 4,206,039). One table has ten columns. Four are laboratory or pilot units, and six are a commercial unit with a riser: feed rate, throughput ratio, catalyst circulation, catalyst to oil, stripping temperature and steam, bed temperature, combustion air, and CO2, CO, O2 and SO2 of the regenerator's gas. The text gives the sulfur of each feed. The six columns are three pairs. In each pair one catalyst got a metal added for the test (magnesium and zinc, sodium, platinum) and the other did not. **Read so far with every digit covered.** What the mask shows is how many digits a number has.
- **Two base lines of commercial units:** Becker, LaCour, Davey and Haley, Oil & Gas Journal (article 17241879). Lake Charles: sulfur in the flue gas, in 100 of the fresh feed's, as a linear law in the slurry's sulfur (in 100 of the feed's) and the slurry's density in °API, fitted to operating data before an additive was used. Alma: proportional to the slurry's sulfur. The coefficients are covered.
- **A pilot plant's average split:** Healy and Hertwig, as quoted in EPA's "Refinery Catalytic Cracker Regenerator SOx Control Process Survey" (NEPIS 9101NISY): liquids, gas and coke. The numbers are covered.
- **What sets FORL's side:** the four shares of RC-33.58 (42.25 / 4.61 / 49.88 / 3.25). The sheet of Pashikanti's plant: 4,125 kg/h of bottoms with 1.96 wt% of sulfur and a specific gravity printed as 1.0, 108,208 kg/h of feed with 0.56 wt% and a specific gravity of 0.9. The regenerator's heat balance of RC-33.21, which finds the bed of 35 runs in Burgas within 2.7 K.
- **Seen before, in search results and articles:** 5 to 30, 10 to 20, 5 to 35 and about 10 in 100 of the feed's sulfur are said to go with the coke, 2 to 10 in US 4,165,275, and 8 at one refinery. EPA's survey reports 308 to 2,190 ppm of sulfur dioxide over its units. Alma's feed has 28.6 °API and 0.8 wt% of sulfur. None of these belongs to a column or a coefficient that judges here.
- FORL builds and tests run only on `rch` workers and `dsr` build hosts, never on GitHub-hosted runners (AGENTS.md §2).
- Work on `main`; no worktrees or side branches. Never edit another agent's uncommitted files.
- Closing needs the BD-022 evidence triple and a close-time receipt; never close over an open blocker (§72.2 rule 3).

## Scope
A regenerator in FORL's library that burns a given coke in a given amount of air: its flue gas and the temperature of its bed. The judgments below, their sources in the figures' table, a second calculation, and documents. Not here: the cracker in the network (the next bead), the riser, nitrogen oxides, sulfur trioxide, dust, additives that catch sulfur dioxide, and what a CO boiler or a scrubber does behind the regenerator.

## Design and contracts
1. **From the analysis to the coke.** The air is dry, with the oxygen that FORL's moist air has; argon counts as nitrogen. The analysis counts as mole percent of the dry gas, and what it does not list is nitrogen. The nitrogen of the air gives the flow of dry gas. CO2 and CO give the carbon burnt. The oxygen that is missing after CO2, CO, O2 and SO2 gives the water and so the coke's hydrogen. These lines stand in the test, because only a judge needs them.
2. **From the coke to the gas** (library). Carbon burns to CO2 and CO in a given ratio, hydrogen to water, sulfur to SO2, nitrogen to N2. Metals stay on the catalyst. What is left of the air's oxygen leaves with the gas. Too little air is refused.
3. **The bed** (library). The heat of burning at 25 °C, from the records that FORL already holds (GRI-Mech 3.0 for the gases, NASA's record for sulfur dioxide, graphite, hydrogen and sulfur as elements), heats the gases from the air's temperature to the bed's and the catalyst from the stripper's to the bed's; the coke arrives with the catalyst. As in RC-33.21: 1.15 kJ/kg·K for the catalyst, 1.087 for the coke, 191 °C for the air, 1.5 MW lost. No column prints an air temperature or a loss. Steam that comes over with the catalyst is left out.
4. **From the feed to its sulfur.** Fresh feed is the total feed over the throughput ratio. A barrel is 158.987 liters. No density is printed, so it is 0.9 g/cm³, the specific gravity of Pashikanti's feed. Catalyst circulation is in short tons.
5. **Slurry.** The two base lines get the bottoms of Pashikanti's plant: 13.34 in 100 of the feed's sulfur, and 10 °API, which is a specific gravity of 1.0.
6. **No knob.** Nothing is changed after a look at the answers.

## How it will be judged (written before any of these numbers was opened)
First the inputs of the six commercial columns are opened: each feed's sulfur, feed rate, throughput ratio, catalyst circulation, stripping temperature, air, CO2, CO and O2. The forecast is written down and time-stamped. Only then the sulfur dioxide, the bed temperatures, the coefficients and the pilot plant's split are read.
1. **Sulfur dioxide of a commercial cracker, blind.** The columns whose catalyst got no metal for the test, three by the text, told by their example numbers. Foretold ppm in the dry gas from the feed's sulfur and a share of 3.25 in 100. Allowed: a factor of 1.5 as a root mean square of the logarithms. Rival: 15 in 100, the number in FORL's older example. The measured share must be nearer.
2. **Two commercial base lines, blind.** The share that each law gives for the slurry of design 5, against 3.25. Allowed: a factor of 1.5 for each. A law that gives nothing or less for this slurry has no answer here; that is told and counts as a failure of the comparison, not of the share.
3. **A pilot plant's split, blind.** Liquids, gas and coke against 54.50 / 42.25 / 3.25. Allowed: 8 points in 100 as a root mean square. Rival: the average of NIPER-658's fourteen feeds. The law must be nearer.
4. **The bed of a commercial cracker, blind.** All six commercial columns: metals on the catalyst change what burns, and that is in the gas analysis. Allowed: 12 K as a root mean square, as in RC-33.21. Rival: a copy of the plant that the balance was first held against, the median bed of the 35 runs in Burgas. The balance must be nearer. A column whose oxygen gives the coke less than 2 or more than 12 wt% of hydrogen contradicts itself; it is told and left out here, and it stays in judgment 1.
5. **Second calculation** in Python without shared code: ppm within 0.5, kelvins within 0.05, shares within 0.01 in 100.
- **Told, not judged:** each column's coke in wt% of the fresh feed and its hydrogen, the catalyst circulation against the printed ratio of catalyst to oil, what the added metals took away, and what moves the answers: 0.03 g/cm³ in the feed's density, 50 K in the air's temperature, no loss and 5 MW lost, 5 in 100 of moist air's water.
- **What follows for the sulfur.** Judgment 1 decides, because it alone is a measured chimney. If it holds, 3.25 stays. If it fails, a plant's share becomes the geometric mean over the commercial and pilot units that answered: the patent's unit (the geometric mean of its judged columns), Lake Charles, Alma, and Gulf's riser (5). Hydrogen sulfide again takes what remains, RC-33.58's second judgment is calculated anew with it and told, and the new number carries the spread it was made from.
- **What follows for the heat.** If judgment 4 holds, the row "Catalytic cracker, regenerator" in `docs/twin.md` may go from level 2 to level 3, with this caution: a plant works out its catalyst circulation from a heat balance of its own, so two balances agree. If it fails, the row stays at level 2 and tells the miss.

## Inputs and dependencies
- RC-33.21 (the regenerator's balance), RC-33.58 (the shares and the split of the gas). It waits for their push.

## Outputs
- `crates/forl-flowsheet/src/cracker/regenerator.rs`, `crates/forl-flowsheet/tests/cracker_chimney.rs`
- `scripts/plant/cracker_chimney_reference.py`, `tests/fixtures/plant/cracker_chimney_reference.tsv`, new rows in `figures.tsv` and `sources.tsv`
- `scripts/e2e/rc_33_cracker_chimney.sh`, `docs/twin.md`, `crates/forl-flowsheet/CONTRACT.md`, `docs/delivery/bridge_plan.md`, evidence in `evidence/RC-33.59/`

## Acceptance Criteria
- [ ] The rule carries a time stamp from before any covered number was opened, and the text says what had been seen.
- [ ] The forecast carries a time stamp from before the answers were read.
- [ ] Judgments 1 to 5 are carried out as written, and a failure is reported as a failure.
- [ ] Every number in the library has its source, and every figure used stands in the figures' table with its page.
- [ ] A second calculation that shares no code with FORL agrees within the limits above.
- [ ] `docs/twin.md`, `CONTRACT.md` and the bridge plan say which share holds for a plant, how far it can be off, and what the bed's balance is worth.

## Gates, statistics and kill criteria
None. This bead holds no §66 gate key and decides no kill. It never asserts a current qualification.

## Test plan
### Unit and property tests
- `cargo test --locked -p forl-flowsheet --test cracker_chimney`: atoms and heat close, the refusals, the forecast, the scores, the rivals, the second calculation.
### End-to-end scripts
- `scripts/e2e/rc_33_cracker_chimney.sh` runs both calculations and prints every foretold and measured number.
### Diagnostic logging
- One JSON line per number with `ts`, `case`, `quantity`, `foretold`, `measured`, `second` and `ok`.

## Failure modes and edge cases
- Conventional regeneration leaves carbon monoxide, and part of it may burn above the bed. The analysis then holds heat that the bed never got, and the foretold bed is too hot.
- The gas may have been analysed wet. Then the dry flow, the ppm and the coke's hydrogen are all off.
- Sulfur trioxide does not show in the sulfur dioxide. The patent itself speaks of a minor proportion.
- Iron, sodium and copper that came with the feed may catch some sulfur dioxide on a catalyst that "got no metal".
- A specific gravity printed as 1.0 may be 0.95 or 1.05, which is 17 or 3 °API. The Lake Charles law then moves by seven times its coefficient.
- The three pairs may be one unit or two. The patent names none.
- A recycle with other sulfur than the fresh feed changes the coke. The text gives the sulfur of the gas oil feed only.
