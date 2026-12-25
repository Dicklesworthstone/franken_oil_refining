# RC-33.68 · FORL's refinery gets its gas plant: what the cracker and the coker make, parted into dry gas, LPG and gasoline
> Phase M1 · Reality check 2026-12-22 · Owner crate forl-flowsheet · Priority P1

## Purpose and value
The owner asked on 22 December 2026 for a twin with real physics and real data, for scenes that show what is calculated, and for no older versions that linger. FORL's refinery from crude makes about 80 t/h of gas in its cracker and its coker, and until now both gases leave it as they are, as "products" that no refinery sells. RC-33.67 made one column for every tower of a gas plant and held a plant in China against it. This bead puts that plant behind FORL's own cracker and coker: a drum, an absorber with side coolers, a second absorber washed with cycle oil, a desorber and a stabilizer. The refinery then sells dry gas, LPG and gasoline, and the 3D scene gets four towers with every stage calculated for each hour of the day.

## Background and governing rules
- **What is known about the physics.** RC-33.67's stamped forecast missed the plant in China by 24.0 K on eight temperatures, where 5 were allowed, and by 1.5 t/h on four products, where 3.1 were allowed. The gas plant stands at level 1 in docs/twin.md. This bead joins it to the refinery and measures nothing new against a real plant, so **the level stays 1, whatever comes out**.
- **What was seen before this rule was stamped.** A prototype in Python ran on 25 December on the first hour's feeds. The Rust unit ran once inside the refinery, on the usual hour: 21.8 t/h of dry gas, 50.6 of LPG, 97.5 of gasoline, 56.5 of cycle oils, all heats of the refinery closed to 0 J, 3.0 s for the gas plant of 33.7 s for all loops on a busy host. So judgments 1 and 6 are no forecasts for that hour. The day file's program stopped twice on faults of mine (a list of 35 substances where 46 were asked for, and a name used twice) and ran through at 05:42 UTC. Its checker ended with exit code 1, so at least one of its checks fails. I have read its first three lines, which hold (rows, time, order), and not which check fails. If it is one that judges here, the first result is told as it was, beside the one after the repair. Not seen: any balance of a stage, the second calculation, which has not run yet, and the day file beside the older one.
- **Which gases go where.** ENAP's refinery at Bío Bío leads the gas of its cracker and smaller streams from its coker and its hydrocracker to one gas plant of this kind (Fariña Peña, thesis, Universidad de Concepción, 2025: [file](https://repositorio.udec.cl/bitstreams/c0cc4ccb-2c54-489f-8afc-59ff640707d1/download); all rights reserved, cited for this arrangement alone).
- **FORL's cracker copies an American plant** (Pashikanti, Virginia Tech, 2011), and that plant's gas plant is a real one. Its dry gas and LPG in one base case were seen in earlier beads. For six more months the thesis prints the LPG's composition and the dry gas's up to ethylene. Those two tables were looked at with their digits covered: they show no propylene and no butane in the dry gas, so they cannot say what that gas plant loses. They stay covered; the LPG's could judge the cracker.
- FORL builds and tests run only on `rch` workers and `dsr` build hosts, never on GitHub-hosted runners (AGENTS.md §2). Work on `main`; no worktrees or side branches. Never edit another agent's uncommitted files.
- Closing needs the BD-022 evidence triple and a close-time receipt; never close over an open blocker (§72.2 rule 3).

## Scope
A unit kernel around RC-33.67's gas plant; oils of which the network knows only elements and weight, with cuts that stand for them inside the unit; the unit in the refinery from crude and in its day file, stage by stage; a wider range of FORL's law for cuts, with its reason; a test, a second calculation without FORL's code, new checks in the state file's checker, a script and documents. Not here: the compressor, water, the amine units behind the products, the main fractionator, the use of the dry gas as fuel (next bead), tower sizes, and a judge from a real plant.

## Design and contracts
1. **Inlets:** the cracker's gas, the coker's gas, the cracker's gasoline, the cracker's cycle oils. **Outlets:** dry gas, LPG, gasoline, cycle oils. The products "coker gas" and "cracker gas" leave the list of what the refinery sells, and gasoline and cycle oils are sold as they leave the gas plant.
2. **Settings** are the plant in China's as RC-33.67 took them: stages, pressures, feed stages, the four limits, 30 °C for the raw gasoline, 40 °C for the gasoline that goes round, 35 °C for the wash oil. The drum's 40 °C and the side coolers' stages (7 and 13) are the stamped forecast's choices.
3. **The wash oil's flow:** as many kilograms for each kilogram of gas as in China. The gas there is the dry gas and what the rich oil has gained. The rest of FORL's cycle oils passes by.
4. **What the oils boil like.** FORL's cracker gives the elements and the weight of its liquids and no boiling curve. They get the measured D-86 curves of the American plant's naphtha and light cycle oil (thesis, Table 4.1), turned into true boiling points by the API's procedure of 1994 as FORL has it. The procedure takes no step of 162 °F between 90 and 100%, so behind 90% the curve runs on as steeply as it was measured. FORL's cracker counts butane with the gas, so nothing in its gasoline boils below isopentane, and what the curve has there boils with it. Cuts of 12 K for the gasoline and 24 K for the cycle oil make 46 substances with the 15 gases; FrankenSim's equation takes 64.
5. **FORL's law for cuts** (Lee and Kesler's critical point, and the molar mass) refused cuts below 310 K, above 650 K and above a gravity of 1.0. The first cut of the gasoline and the heavy cuts of the cycle oil lie outside. The range becomes 300 to 700 K and 0.62 to 1.07. The reason is a comparison with 51 pure hydrocarbons that boil between 301 and 616 K, with measured critical points from the CRC Handbook. Above 616 K nothing measured is behind it, and the documents say so.
6. **The way back of the wash oil.** The main fractionator is not calculated. What the wash oil has taken up is handed back whole and joins the gas in front of the drum, and the oil leaves the unit as cool as it came. The unit's heat holds what such a tower would need.
7. **The books.** Every molecule that comes leaves, counted in whole micromoles. The unit's heat is what the outlets hold more than the inlets, in whole joules.
8. **The day file.** `examples/crude_state.rs` gets the unit, a row for every stage of the four towers (temperature, pressure, both flows, both heats, density of both phases, compressibility of the vapor), the drum, every stream inside with its molecules, and what nobody knows: sizes, trays, the compressor's part of the drum's heat. `scripts/plant/check_state.py` gets the checks `parted` and `joined`, looks at the new stages in `trays` and `density`, and plants a fault for both new checks.

## How it will be judged (written before the day, the stages' balances and the second calculation were seen)
1. **The refinery's books:** over the whole refinery with its gas plant each element leaves to the last count as it comes, and the heat closes to 0 J, for the usual hour (test) and for each of the 24 hours (checker).
2. **Second calculation** in Python without FORL's code, from the unit's four feeds: every stage's temperature within 0.01 K; every flow, and every substance of every product, within 1 in 10^4 of what comes to the unit of it; every heat within 1 in 10^4 of the larger reboiler's.
3. **Stage by stage:** in each hour, for each stage of the four towers, the drum and each cooler, mass and heat in and out differ by at most 1 in 10^9 of what comes to the plant, and of all heats that it takes in. It is the limit that the checker has for the crude tower's trays.
4. **The limits hold:** in every product that the settings limit, the limited part is the limit within 1 in 10^6 of it.
5. **Nothing else moves:** every number of the older day file whose unit or stream still stands is in the new one with the same digits, but for the refinery's own totals. The older file is that of commit e20f85c8.
6. **Time:** the 24 hours take at most a quarter longer than before, both programs run one after the other on the same host.
- **Told, not judged:** the products and their weights, propylene and butenes kept from the dry gas, hydrogen sulfide in dry gas and LPG, how much gasoline goes round, the reflux ratio, both reboilers' heat, and the dry gas beside the American plant's, whose composition was seen before.
- **What follows.** The row "Gas plant" stays at level 1. If 2 or 3 fails, the unit does not enter the refinery until the cause is found.

## Inputs and dependencies
- RC-33.67 (gas plant and column), RC-33.57 and RC-33.60 (coker and cracker in the refinery), RC-33.62 (the day file), RC-33.44 (the drum's books, which this unit shares).

## Outputs and downstream consumers
- `crates/forl-flowsheet/src/gas_plant/kernel.rs`, `crates/forl-flowsheet/src/oils.rs`, `crates/forl-flowsheet/examples/gas_plant/mod.rs`, `crates/forl-flowsheet/examples/state/gas_plant.rs`, `crates/forl-flowsheet/tests/gas_plant_unit.rs`, `scripts/plant/gas_plant_unit_reference.py`, `scripts/e2e/rc_33_gas_plant_unit.sh`
- new rows in `tests/fixtures/plant/`, `docs/twin.md`, `crates/forl-flowsheet/CONTRACT.md`, `docs/delivery/bridge_plan.md`, evidence in `evidence/RC-33.68/`
- The website session draws the four towers from the day file. The next bead leads the dry gas to FORL's own heaters.

## Acceptance Criteria
- [ ] Judgments 1 to 6 are carried out as written, and a failure is reported as a failure.
- [ ] Every document says that the unit's settings are another plant's, that its oils boil like a third plant's, and that nothing in this bead raises its level.
- [ ] Every number in the library has its source or is called invented, and every figure used stands in the figures' table with its page.
- [ ] No document still says that FORL's refinery has no gas plant, and the products that it no longer sells are gone from every list.

## Gates, statistics and kill criteria
None. This bead holds no §66 gate key and decides no kill. It never asserts a current qualification.

## Test plan
### Unit and property tests
- `cargo test --locked -p forl-flowsheet --test gas_plant_unit`: the second calculation, the limits, the books to the last molecule, three hours in one, and what the unit refuses.
- `cargo test --locked -p forl-flowsheet --test crude_refinery` and `--test crude_state`: the refinery's books and the day file's promises.
- `cargo test --locked -p forl-thermo-bridge --test critical_points`: the law for cuts against 51 pure hydrocarbons.
### End-to-end scripts
- `scripts/e2e/rc_33_gas_plant_unit.sh` runs the test, the second calculation, the day file with its checker and the checker's planted faults.
### Logging and evidence
- One JSON line per check with `ts`, `check`, `ok` and what was counted.

## Failure modes, refusals and edge cases
- A gas or an oil that the unit does not know, and more wash oil asked for than comes, are refused with code 106; a wrong arrangement of the inlets with 902; a loop that does not settle with 107. Nothing is stretched.
- An hour of the day in which the cracker makes so little cycle oil that the gas cannot be washed would be refused. The day's 24 hours show whether one comes near.
- Water, nitrogen, carbon monoxide and carbon dioxide are not in FORL's cracker gas. A real dry gas holds about a quarter of them.

## Open questions, owner rulings and risks
- What a real gas plant of this size loses into its dry gas would judge the unit better than any check here. No unread source for it is known yet.
- `forl-flowsheet` is held to 15,000 lines by plan and 17,250 by ceiling; the unit adds a few hundred.

## Definition of done
All criteria are ticked with evidence in `evidence/RC-33.68/NOTES.md`, the whole suite passes on the commit that is pushed, and the website session knows the names of the new rows.

## Provenance
Written on 25 December 2026 for the owner's request of 22 December, after RC-33.67. Sources: `gas-plant/sun-2023`, `cracker/pashikanti` and `farina-udec` in `tests/fixtures/plant/`.
