# RC-33.67 · One column for every tower of a gas plant, held against the gas plant of a cracker in China
> Phase M1 · Reality check 2026-12-22 · Owner crate forl-flowsheet · Priority P1

## Purpose and value
The owner asked on 22 December 2026 for a twin with real physics and real data, and for no older versions that linger. FORL's cracker makes 63.5 t/h of gas in the first hour of its day file, and that gas goes nowhere. "Gas plant" stands at level 0 in docs/twin.md: a shortcut whose separation factors the caller brings. The column of RC-33.42 calculates tray by tray, but it knows one feed, one condenser and one reboiler, and a gas plant has absorbers without either, side coolers, and gasoline that goes round through three towers. This bead makes one column that can be any of them, takes the older solver out, and holds a whole gas plant against numbers from a refinery.

## Background and governing rules
- **The judge.** Sun, Yu, Yin and others, "Processes" 11 (2023) 2140, CC BY ([page](https://www.mdpi.com/2227-9717/11/7/2140)): the gas compression and the absorption-stabilization system of a cracker in a Chinese refinery that works up 725 kt of rich gas a year. It prints the feeds, the four towers' pressures, stages, feed stages and product limits (Tables 1 to 3), and in Table 4 the temperatures at the top and the bottom of each tower and the products' flows, each as "Industrial Values" beside the authors' simulation.
- **How strong that judge is.** The authors call the values industrial and do not say how or when they were read. FORL's table of figures keeps the kind "called industrial by the authors" for such numbers. They are weaker than figures from a named test run, so this bead can lift the gas plant to level 2 at most.
- **What was seen before this rule was stamped.**
  - Every table was read with its digits covered. A page that I rendered coarsely for its layout could still be read: Table 1, the rich gas's composition, and the sentence that the stabilized gasoline is cooled to 40 °C. Both are inputs. Figure 2, the flow diagram, was looked at; it holds no process number.
  - No digit of Tables 2, 3, 4, A1 or of the text on the results was seen.
  - The paper says of its own simulation that it agrees well with the plant. It uses the same equation of state as FORL.
- **What was tried before.** The method ran on FORL's own cracker gas with an invented gasoline and invented settings: 23 s, 16 turns of the loop, books closed to 5 in 10^10. The new column was set against the present one on the four columns that RC-33.42 to RC-33.44 judged: temperatures agree within 3 in 10^10 K, heats within 3 in 10^13. So judgment 4 below is known to hold for the prototype in Python and is no forecast.
- **What the test can show and what it cannot.** The product limits are inputs, and they nearly fix how much gas, LPG and gasoline there is. A sharp cut without any column will come close to those flows too. The temperatures judge the columns.
- **What I expect.** I have no number for any of the eight temperatures. The reboilers' temperatures hang on the gasoline's boiling curve and on the pressures, and I expect them to be the largest misses.
- FORL builds and tests run only on `rch` workers and `dsr` build hosts, never on GitHub-hosted runners (AGENTS.md §2). Work on `main`; no worktrees or side branches. Never edit another agent's uncommitted files.
- Closing needs the BD-022 evidence triple and a close-time receipt; never close over an open blocker (§72.2 rule 3).

## Scope
A staged column with any number of feeds, side coolers, three kinds of condenser, trays that miss equilibrium and unknown amounts of its own; substances and oil cuts for a gas plant; the gas plant of the paper as a loop of a drum and four towers; its figures; a test, a second calculation without FORL's code, a script, documents; and the removal of the older column's solver. Not here: the gas plant in FORL's own refinery with the cracker's and the coker's gas, the fuel gas that comes of it, the compressor, sour water, and tray hydraulics.

## Design and contracts
1. **The column.** Rows count from the top. Unknown are each row's temperature and the vapor that leaves it, and whatever a caller leaves free: a feed's amount or the reflux ratio, each with a condition in its place. Inside, separation factors follow the temperature and each substance's balance is solved exactly by Newton's method on the whole column; outside, the equation of state renews the factors, their slopes and each substance's partial heat, until nothing moves by more than 1 in 10^9.
2. **The older solver goes.** `light_column.rs` keeps its card and its answers and takes them from the new column. Its own way of solving is removed, and so is its twin in `light_column_reference.py`. Where an older program's printed digits move, that is shown.
3. **Substances.** Critical data and ideal heats as in `hydrocarbons.tsv` (the collections of Yaws and of the TRC in `chemicals` 1.5.2), with nitrogen, oxygen, carbon monoxide, carbon dioxide, hydrogen sulfide, ethylene, propylene, the four butenes, 1,3-butadiene and 1-pentene added. FrankenSim's Peng and Robinson equation. Interaction coefficients as ChemSep's table prints them (in `thermo` 0.6.1) for pairs in which at least one substance is no hydrocarbon, and zero where none is printed. Between hydrocarbons they stay zero, as in RC-33.42, so that one law holds for every column. With all of the printed ones it is told.
4. **Oil cuts.** The gasoline and the lean oil are cut at even steps of about 12 K between the first and the last point of their boiling curves, the curve straight between its points and read as volume. One Watson factor for all cuts of an oil gives its density. Molar mass: the law of FORL's crude cuts. Critical temperature and pressure: Lee and Kesler 1976, printed alike in [Fuels 6 (2025) 36](https://www.mdpi.com/2673-3994/6/2/36) and, as far as its scan can be read and but for one coefficient in its fourth digit, in R. Fleckenstein's thesis ([Colorado School of Mines, T-1913](https://repository.mines.edu/server/api/core/bitstreams/e965c0ba-b2a8-48e5-a326-e381bc1e1924/content)). The acentric factor is the one with which the equation boils at the cut's own boiling point under one atmosphere. Heat of the vapor: NBS Miscellaneous Publication 97.
5. **The plant** is Figure 2. The compressed gas, the desorber's overhead and the absorber's bottoms meet in a drum. Its gas enters the lowest row of the absorber, its liquid the top row of the desorber. The raw gasoline and part of the stabilized gasoline wash the absorber. Its gas goes to the lowest row of the reabsorber, the lean oil to the top row. The desorber's bottoms go to the stabilizer. The absorber's and the desorber's returns go round until they repeat within 1 in 10^9 of the feed.
6. **Settings that are printed are used as printed:** pressures (one for a whole tower), numbers of stages, feed stages, temperatures and flows of the feeds. Stages count from the top as Aspen counts them, with the stabilizer's condenser as the first and a reboiler as the last. Each is in equilibrium. A limit "at most x" is taken as x. A limit on C1 to C2 or C3 to C4 means the hydrocarbons of those carbon numbers, and C5 and heavier all that boil above them. If a limit names other substances than expected here, it is taken with those that it names.
   - Absorber: the C3 and C4 in its gas set how much stabilized gasoline goes round. Desorber: the limit on the light gases in its bottoms sets the reboiler. Stabilizer: the limit on C5 and heavier in the LPG sets the reflux, the limit on C3 and C4 in the gasoline sets the reboiler. The gasoline's vapor pressure limit and the limit on the reabsorber's gas are told, not set, because the lean oil's flow is printed.
   - The three feeds are Table 4's industrial flows where it prints them, otherwise Table 2's.
7. **Settings that are not printed:** the drum stands at the absorber's pressure and at 40 °C, the temperature that the paper gives for the cooled gasoline. The feeds have their printed temperatures. The stabilized gasoline returns at 40 °C. The two side coolers bring all the liquid of their stage to 40 °C; if their stages are not printed they stand after one and after two thirds of the stages. The stabilizer's feed enters boiling, and its condenser leaves boiling liquid and no gas. Water is left out.
8. **Order.** Tables 2 and 3 and the three feed rows of Table 4 are opened first. The forecast is calculated, written down and stamped. Only then is the rest of Table 4's industrial column opened. The authors' simulated values and Table A1 are opened last and judge nothing.
9. **If the plant cannot be solved** as designs 6 and 7 set it, because a limit cannot be reached, the limit that fails is named in the forecast, the nearest value that can be reached takes its place, and the judgment says so.

## How it will be judged (written before Tables 2 to 4 were opened)
1. **Eight temperatures:** top and bottom of absorber, reabsorber, desorber and stabilizer. The stabilizer's top is the vapor under the condenser. Allowed: a root mean square miss of 5 K.
2. **Their rival, the towers without a column:** absorber, top as warm as the warmer of its two washes, bottom as warm as the drum; reabsorber, top as warm as the lean oil, bottom as warm as the gas that enters it, which is the rival's own absorber top; desorber, top as warm as the drum, bottom at the boiling point of LPG and gasoline together; stabilizer, top at the dew point of the LPG and bottom at the boiling point of the gasoline, both cut sharply between C4 and C5. Pressures and equation of state are the same. FORL must have the smaller root mean square miss.
3. **Four products,** dry gas, LPG, stabilized gasoline and rich oil in t/h: a root mean square miss of at most 2 in 100 of the three feeds together. The rival is the sharp cut: hydrogen to C2 with the inert gases into the dry gas, C3 and C4 into the LPG, the rest into the gasoline, the lean oil out as it came in. FORL must be nearer. Where the industrial flows do not add up to the feeds, their gap is told beside the miss.
4. **The older column's numbers.** On the dehexanizer, the debutanizer and the two columns behind the reformer the new solver gives the same temperatures within 10^-6 K and the same shares within 10^-8.
5. **Second calculation** in Python without FORL's code: every temperature within 0.01 K and every flow within 1 in 10^4.
6. **Books.** Each substance over the whole plant within 1 in 10^8 of the feeds, heat over each tower within 1 in 10^9 of what enters it.
- **Told, not judged:** each miss alone; the authors' simulation beside FORL's; all of the printed interaction coefficients; a drum of 35 and of 45 °C; no side coolers; the boiling curve read as mass; cuts of 6 K; Riazi and Daubert's critical data; how much gasoline goes round, the reflux ratio and the heats of both reboilers, beside the authors' simulated ones where printed.
- **What follows.** The row "Gas plant" in docs/twin.md becomes level 2 if 1, 2 and 3 hold with their rivals beaten, otherwise level 1. The new column takes the older one's place if 4 holds, whatever comes of 1 to 3.

## Inputs and dependencies
- RC-33.42 to RC-33.46 (the present column and its four judges), RC-33.25 and RC-33.50 (cuts and their heats), RC-33.60 (the cracker's gas), RC-33.62 (the refinery's day).

## Outputs and downstream consumers
- `crates/forl-flowsheet/src/staged.rs` and `crates/forl-flowsheet/src/gas_plant.rs`, more substances in `crates/forl-thermo-bridge/src/hydrocarbons.rs`, `crates/forl-flowsheet/tests/gas_plant.rs`, `scripts/plant/gas_plant_reference.py`, `scripts/e2e/rc_33_gas_plant.sh`
- new rows in `tests/fixtures/plant/`, `docs/twin.md`, `crates/forl-flowsheet/CONTRACT.md`, `docs/delivery/bridge_plan.md`, evidence in `evidence/RC-33.67/`
- The next bead puts the gas plant into FORL's refinery, behind its cracker and its coker. The one after gives the heaters FORL's own gas.

## Acceptance Criteria
- [ ] Judgments 1 to 6 are carried out as written, in the order of design 8, and a failure is reported as a failure.
- [ ] Every document says what was seen before the rule was stamped, and that the plant's values are industrial by the authors' word.
- [ ] Every number in the library has its source or is called invented, and every figure used stands in the figures' table with its page.
- [ ] The older column's solver is gone from the library and from its reference script, and no document still describes it as the present one.

## Gates, statistics and kill criteria
None. This bead holds no §66 gate key and decides no kill. It never asserts a current qualification.

## Test plan
### Unit and property tests
- `cargo test --locked -p forl-flowsheet --test gas_plant`: the judgments, the books, a column without condenser and reboiler, a side cooler's heat, twice the feeds with twice every flow and the same temperatures, and a limit that no column can reach.
- `cargo test --locked -p forl-flowsheet --test light_column` holds the four older columns.
### End-to-end scripts
- `scripts/e2e/rc_33_gas_plant.sh` runs the test, the second calculation and the figures' check, and plants one fault for each of them.
### Logging and evidence
- One JSON line per check with `ts`, `check`, `ok` and what was counted.

## Failure modes, refusals and edge cases
- A state outside the substances' or the cuts' range is refused with code 106, a column that does not settle with 107, and a column that asks for more than its feeds hold with 110. Nothing is stretched.
- The rich gas's flow, its composition and the gasoline's curve need not come from the same day. The paper does not say. A miss may come from there.
- The raw gasoline carries dissolved gas that a boiling curve does not show. The LPG would then come out too small.

## Open questions, owner rulings and risks
- No owner's ruling is asked for here. The paper is CC BY; single numbers are used with their source.
- The risk is that eight temperatures of one plant are few, and that some of them may stand close to the cooling water's reach whatever the column does. The verdict shows each miss beside its rival's.

## Definition of done
Every criterion above is met, or amended openly in this text, with its evidence in `evidence/RC-33.67/`. The whole suite is green on the commit or on one with the same code, and a close-time receipt exists. A law that misses its limit and is told as a miss does not keep the bead open. A refusal-only path never closes it.

## Provenance
The owner's wish of 22 December 2026 for a far more detailed and realistic twin without older versions that linger; RC-33 in `docs/delivery/bridge_plan.md`. Not a §72 plan row: if the owner adopts it into the plan, add the row in `planning/plan_parts/` and regenerate.
