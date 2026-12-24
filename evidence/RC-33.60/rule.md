# RC-33.60 · A catalytic cracker behind Leona's vacuum gas oils, whose coke follows from its own heat
> Phase M1 · Reality check 2026-12-22 · Owner crate forl-flowsheet · Priority P1

## Purpose and value
FORL's refinery from crude ends its two vacuum gas oils, 220.7 t/h of 637.5, as products. In a real refinery they feed the largest converter of the site. RC-33.58 and RC-33.59 gave the library what a cracker leaves in its products and what its regenerator burns. This bead makes them one unit of the network. A cracker makes its own heat: the coke that it burns has to warm and boil the oil, crack it and heat the air. So the coke should not be an input. It should follow from the first law, and answer when the feed comes in hotter or the riser runs hotter. That needs the heat that cracking takes. FORL's network already prices every molecule and every oil by its heat of formation, so that heat follows without a new number. This bead asks whether it is right, on 35 dated runs of one plant and on a second plant.

## Background and governing rules
- **Why the feed's hydrogen does not matter here.** The network gives an oil the heat of formation that belongs to its heat of combustion by the law of Channiwala and Parikh (2002). The law is linear in the elements. When every element closes, the oils cancel, and the heat of cracking comes from the gases alone: what their true heats of formation differ from the law's. This is a strong statement. It holds only if a cracked oil and its feed lie equally far from the law. The heats of combustion here are near 45,000 kJ/kg and the heat of cracking is a few hundred, so a law that is off by one in a hundred more for one oil than for another would already swamp it.
- **The first plant:** Burgas, 35 dated runs, April 2022 to August 2023 (Processes 2023, 11, 3174, supplement; `cracker_runs.tsv` since RC-33.21): feed, both temperatures of the oil, bed and dilute phase, air, both steams, coke with its hydrogen, all yields, and a "heat of reaction". The plant works out coke, catalyst and that heat from its air and its flue gas. No cracker weighs its coke.
- **The second plant:** a unit in the Asia Pacific region (Pashikanti 2011, `cracker/pashikanti` in `figures.tsv`): products, gases by molecule, temperatures, steam, oxygen of the flue gas, and six dated balances with their coke.
- **What has been seen before this rule was written.** All figures of both plants have been in FORL since RC-33.21 and RC-33.58. The densities of design 4 are inputs that judge nothing; they stand on pages that I have had open before. The plant's heat of reaction is 530.9 kJ/kg on average, 451 to 607 by month; the same unit printed 309 in September 2018, 412.2 in September 2022 and 470 in a third month, and a later paper gives a range of 345.0 to 629.9. Its coke is 4.72 to 5.52 wt%, with a median of 5.02. The second plant's six cokes are 5.9, 6.0, 6.3, 4.8, 6.2 and 5.6 wt%, and its authors' simulator says 445.8 kJ/kg and 6.22 wt%. RC-33.21 found that a riser with FORL's own constants needs 514 kJ/kg on average, and that the published heats of four lumps give 289 to 302 with the plant's yields.
- **What I expect.** I made rough estimates in my head, without a program: 250 to 300 kJ/kg from formation heats, so a coke of about 4.2 to 4.4 wt% for the first plant. **I expect judgments 1 and 2 to fail.** For judgments 3 and 4 I have only a rough guess for the second (about 5.3 wt%) and none for the first. Nothing has been calculated.
- FORL builds and tests run only on `rch` workers and `dsr` build hosts, never on GitHub-hosted runners (AGENTS.md §2).
- Work on `main`; no worktrees or side branches. Never edit another agent's uncommitted files.
- Closing needs the BD-022 evidence triple and a close-time receipt; never close over an open blocker (§72.2 rule 3).

## Scope
A heat balance over riser and regenerator in FORL's library that gives the coke, a cracker as a unit of the network behind a mixer for the two vacuum gas oils, its place in `examples/crude_refinery.rs`, the judgments below, a second calculation, and documents. Not here: how much is converted and how that follows the operator (level 1, medians of the first plant), the fractionator and gas plant behind the riser, a boiler or scrubber behind the regenerator, a catalyst cooler, carbon monoxide, and a hydrotreater in front.

## Design and contracts
1. **The balance** (library), for a kilogram of feed. In: the oil as a liquid at its preheat temperature, steam, air. Out: gases, cracked oils as vapors and steam at the riser's outlet temperature, flue gas at the temperature of the dilute phase (at the bed's where no other is printed). Coke and catalyst stay inside, so neither their heats nor the circulation matter. The coke is the unknown. No heat is lost, because no source measures a loss; 1.5 MW, the older card's assumption, is told.
2. **Heats.** Gases: FrankenSim's records (GRI-Mech 3.0) for hydrogen, methane, ethane, ethylene, propane, oxygen, nitrogen, water, carbon dioxide; NASA's CEA records for propylene, the butanes, the butenes, 1-pentene, hydrogen sulfide and sulfur dioxide. Oils: warming and boiling by equations 5 and 6 of NBS Miscellaneous Publication 97 (1929), as in the crude tower, from 25 °C liquid. At 500 °C and more both are used beyond the range they were measured in. Heat of formation: Channiwala and Parikh, as everywhere in the network.
3. **Yields for the judgments.** Dry gas, C3 and C4 of each run as printed, divided into molecules as the second plant's gas is (its own analysis by group, without nitrogen, carbon oxides and hydrogen sulfide). Naphtha, light and heavy cycle oil and slurry as printed. Coke's hydrogen as printed for each run; sulfur and nitrogen in it are left out. For the second plant its own flows and analysis, and the coke's hydrogen that its authors calibrated, 6.68 wt%.
4. **What the first plant does not print** comes from the second, as in RC-33.21: air at 191 °C, steam at 200 °C. The air counts as dry, with 22.414 liters for a mole. Specific gravities: the feed by the first plant's combined feed of September and October 2022 (average), the products by the second plant's naphtha, light cycle oil (also for the heavy one) and bottoms. These densities are looked up after this rule is stamped. For the second plant its own.
5. **The heat of cracking** is the heat content of all products at the riser's outlet temperature, coke included with 1.087 kJ/kg·K from 25 °C, less that of the feed's vapor at the same temperature.
6. **The unit** (`cracker::kernel::CrackerKernel`): inlets oil, air, steam. Outlets gas with its hydrogen sulfide, gasoline, cycle oils with the slurry, flue gas, condensed steam, and the metals that a refinery withdraws with its catalyst. Whole micromoles, the cycle oils take what the others leave of every element, and every reaction is declared to the network's audit. The coke is found by design 1 with the unit's own temperatures. Dry gas, C3 and C4 are the medians of the 35 runs, hydrogen sulfide comes on top from the feed's sulfur, and the gasoline is the median's part of the liquids. Sulfur by `cracker::SULFUR`, nitrogen by `NITROGEN_IN_COKE`. The gasoline's hydrogen follows from its density by the Bureau's law, as for the coker's naphtha, with the 51.4 °API of a full-range cracked naphtha (US 5,770,046). Its nitrogen is left out.
7. **No knob but one.** If judgment 1 or 2 fails, the cracked oils get one number more: the heat that they hold beyond the law, in kJ for a kilogram of gasoline and cycle oils. It is the median of what closes the 35 balances. It is a fit and is called one.

## How it will be judged (written before anything was calculated)
1. **The heat of cracking from formation heats**, 35 runs against the plant's printed heat of reaction. Allowed: 15 in 100 as a root mean square. Rival: the published heats of four lumps with the plant's own yields, as RC-33.21 counts them.
2. **The coke from formation heats**, 35 runs against the plant's coke. Allowed: 10 in 100 as a root mean square. Rival: for each run the median coke of the other 34.
3. **Does the balance follow the months?** With design 7's number, set for each run by the other 34: the coke of the run. Allowed: 5 in 100 as a root mean square, and nearer than the same rival. A constant already lies within a few percent, so only the rival makes this a test.
4. **A second plant.** With design 7's number from the first plant and nothing changed: the coke of the second against the average of its six, 5.8 wt%. Allowed: 10 in 100. Rivals: the first plant's median coke, and the balance without the number. It must be nearer than both.
5. **Second calculation** in Python without shared code and with NASA's records for every gas: coke within 0.005 wt% of the feed, heats within 2 kJ/kg, every stream of the unit within 0.01 in 100.
6. **Books.** In the network every element closes to the count and all heat to 0 J, the unit answers as the library does, and a feed with trace components, ash or too little air is refused.
- **Told, not judged:** each run; the second plant's six cokes one by one; what moves the answer (1.5 MW lost, 50 K in the air's and in the steam's temperature, 0.05 in the products' densities, every C4 olefin as isobutene, all gas as paraffins, all gas as olefins); how far pure hydrocarbons of FORL's records lie from the law (paraffins, naphthenes, aromatics), so that a reader sees whether design 7's number can be chemistry; the catalyst that would circulate at 1.15 kJ/kg·K; and for Leona the coke, the sulfur dioxide, all streams and all heats.
- **What follows.** If 1 and 2 hold, the unit uses formation heats alone. If one fails, it uses design 7's number, and the documents say that this heat has no explanation yet: chemistry that the law does not see, or a sink that the plant's papers do not name. The row "Catalytic cracker in the network" gets level 2 if 3 and 4 both hold, otherwise level 1.

## Inputs and dependencies
- RC-33.21 (the 35 runs), RC-33.54 (the vacuum gas oils), RC-33.57 (the coker's unit as a model), RC-33.58 and RC-33.59 (shares and regenerator). It waits for their push.

## Outputs
- `crates/forl-flowsheet/src/cracker/heat.rs`, `crates/forl-flowsheet/src/cracker/kernel.rs`, `crates/forl-flowsheet/tests/cracker_unit.rs`, the unit in `examples/crude_refinery.rs`, records in `crates/forl-thermo-bridge`
- `scripts/plant/cracker_unit_reference.py`, `tests/fixtures/plant/cracker_unit_reference.tsv`, new rows in `figures.tsv` and `sources.tsv`
- `scripts/e2e/rc_33_cracker_unit.sh`, `docs/twin.md`, `crates/forl-flowsheet/CONTRACT.md`, `docs/delivery/bridge_plan.md`, evidence in `evidence/RC-33.60/`

## Acceptance Criteria
- [ ] The rule carries a time stamp from before anything was calculated, and the text says what had been seen.
- [ ] Judgments 1 to 6 are carried out as written, and a failure is reported as a failure.
- [ ] Every number in the library has its source or is called a fit, and every figure used stands in the figures' table with its page.
- [ ] The cracker stands in the refinery from crude, and every element and every joule of the whole site closes.
- [ ] A second calculation that shares no code with FORL agrees within the limits above.
- [ ] `docs/twin.md`, `CONTRACT.md` and the bridge plan say what the unit is worth, what its heat rests on, and which older number it replaces.

## Gates, statistics and kill criteria
None. This bead holds no §66 gate key and decides no kill. It never asserts a current qualification.

## Test plan
### Unit and property tests
- `cargo test --locked -p forl-flowsheet --test cracker_unit`: the balance closes, hotter feed needs less coke, the refusals, the scores, the rivals, the second calculation, the unit against the library.
- `cargo test --locked -p forl-flowsheet --test crude_refinery`: the whole site with the cracker in it.
### End-to-end scripts
- `scripts/e2e/rc_33_cracker_unit.sh` runs both calculations and prints every foretold and measured number.
### Diagnostic logging
- One JSON line per number with `ts`, `case`, `quantity`, `foretold`, `measured`, `second` and `ok`.

## Failure modes and edge cases
- The plant's coke comes from the same air and flue gas that its heat of reaction comes from. An error in its air meter moves both, and no judgment here can see it.
- A recycle, a quench or a catalyst cooler that the papers do not mention would look like a heat of cracking.
- The dry gas of the first plant may count its hydrogen sulfide. Its feed holds a few tenths of a percent of sulfur, so little depends on it.
- The second plant's flows close to 92.5 in 100 without coke, and its dry gas brings nitrogen and carbon oxides from the regenerator.
- The second plant prints its densities with one decimal.
- The six cokes of the second plant belong to other days than its sheet.
- A feed so hot, or a riser so cold, that no coke is needed has no answer and is refused. So is a coke that leaves no liquids.
