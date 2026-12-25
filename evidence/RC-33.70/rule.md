# RC-33.70 · FORL's refinery burns its own gas: washed, led to every fire, and the rest under its boilers
> Phase M1 · Reality check 2026-12-22 · Owner crate forl-flowsheet · Priority P1

## Purpose and value
The owner asked on 22 December 2026 for a twin with real physics and real data, and for no older versions that linger. FORL's refinery from crude makes about 25 t/h of fuel gas in its cracker, its coker and its reformer and sells it as "dry gas", "fuel gas" and "tail gas". Its six fires burn a gas measured at a refinery in Detroit, bought from nowhere. Three units that need a fire have none, and the steam that the towers, the cracker and the reboilers use comes from nowhere too. A real refinery closes this circle: it washes the hydrogen sulfide out of its gas, burns the gas in its own heaters, and raises steam with the rest. This bead closes it for FORL, hour by hour.

## Background and governing rules
- **What a real one does.** Taranto burned 207.6 kt of fuel gas and 71.1 kt of fuel oil in 2005 for 4,779.7 kt of crude (measured). Its operator adds up 1,121 kt of steam used. Trecate has three boilers of 63.5, 60.5 and 60.5 MW (design), and behind its cracker a boiler for 70 t/h of steam at 38.5 bar above the atmosphere and 370 °C (design).
- **What was calculated before this rule.** From the day file of RC-33.68: the refinery's dry gas alone holds 254 to 328 MW of heat over the day, counted without its hydrogen sulfide and its heavier parts. The six fires need 132 to 133 MW. The first hour's gases weigh 25.2 t for 637.5 t of crude, 3.9 in 100. Taranto's fuel gas was 4.3 in 100 of its crude.
- **The law.** 40 CFR 60.102a(g)(1)(ii) (Subpart Ja, edition of 1 December 2026) lets no fuel gas be burned with more than 162 ppm by volume of hydrogen sulfide as a rolling average of three hours, nor more than 60 ppm over 365 days. FORL's dry gas holds about 3.6 in 100.
- **Detroit's boilers.** Eight test reports of 2016 to 2022 print steam, heat fired, oxygen and chimney temperature of two boilers. Their digits are unread. A permit gives one of them 200,000 lb/h of steam at 600 psig. No document found prints how hot that steam is, and that alone moves the heat in a pound of it by about a seventh. So these boilers can lend FORL a chimney, but they cannot judge it. Search summaries and inspection reports leaked three steam rates: 163,500 lb/h (February 2024), about 156,000 (July 2022) and an average of 124,000 (2020).
- **The judge that waits.** SINTEF's ReCAP report prints fuel, steam and carbon dioxide of a whole refinery with coker and cracker. Its digits are unseen. It is not opened for this bead. It judges the finished refinery in the next one.
- FORL builds and tests run only on `rch` workers and `dsr` build hosts, never on GitHub-hosted runners (AGENTS.md §2). Work on `main`; no worktrees or side branches. Never edit another agent's uncommitted files.
- Closing needs the BD-022 evidence triple and a close-time receipt; never close over an open blocker (§72.2 rule 3).

## Scope
An amine wash for the gas plant's dry gas; a header that mixes the refinery's own gases; three new fires (hydrotreater, coker, cracker's feed); all nine fires on the header's gas with the carbon dioxide and sulfur dioxide of each chimney; boilers that take what is left; an account of steam, made and used. The cracker's own waste heat raises steam first, as at Trecate. Not here: turbines and electric power, tubes and burners, nitrogen oxides, flares.

## Design and contracts
1. **Wash.** A second circuit of the absorber and the regenerator of `forl_unitops::network::published::amine` with MDEA. Everything in it is as in FORL's first circuit, but the absorber works at the gas plant's pressure. Circuits side by side: as many as give the solvent the load that it has in the first circuit, set in the usual hour and then kept. Gasoline and cycle oil vapor in the gas are oils without molecules. They pass by the column and are mixed in again behind it, and the documents say so.
2. **Header.** Washed dry gas, the stabilizer's vapor and the tail gas of the hydrogen purifier behind the reformer. The pure hydrogen stays a product.
3. **Hydrotreater's fire.** Its feed passes the exchanger of RC-33.66 against its own outlet, with the same nearest approach of 80 K, and the fire gives what is left up to the bed's inlet.
4. **Coker's fire.** It gives what vapors and coke hold as they leave the drum at the drum's temperature, plus the heat that the books ask for the coking, less what the oil holds as it enters the heater. The oil enters with 307.5 °C, the middle of the range of a patent (US 11,168,260, 300 to 315 °C). The recycle is 29.60 on 103.50 t/h, as measured at Atyrau, and passes the heater too.
5. **Cracker's feed.** From where the preheat train leaves both gas oils up to the riser's feed temperature of 325 °C.
6. **Nine fires** burn the header's gas: crude, vacuum, four of the reformer, and these three. Each has the oxygen and the chimney temperature measured at Detroit for its own service or the nearest one: the coker and the gas oil hydrotreater in 2020, and the cracker's charge heater on 26 September 2017. Of that last report only oxygen and temperature are read before the numbers exist. Walls (2 in 100) and air (20 °C) as in RC-33.66. The hydrogen plant's furnace keeps its own waste gases and its 2.4 MW of natural gas.
7. **The cracker's flue gas** is cooled from 698 °C to 240 °C, as at Trecate, and raises steam first.
8. **Boilers** burn the rest of the gas. Oxygen and chimney are the mean of four tests of Detroit's boiler that burns refinery gas (April 2016, April 2017, March 2020, March 2021).
9. **Water and steam** are FrankenSim's. Steam of 38.5 bar above the atmosphere and 370 °C, water fed at 125.3 °C, and 0.37 t/h let out for each 77.24 t/h of feed water, all from Trecate's sheets.
10. **Steam account.** Users: the strippers of both towers, the cracker and the steam reformer by weight; every reboiler by heat, with steam let down until it condenses 15 K above the reboiler (invented), and its condensate returned. Makers, in this order: the cracker's flue gas, what the hydrogen plant's furnace has left for steam, the boilers. What is missing or left over is a row of its own.
11. All of it runs behind the refinery, as the hydrogen plant's furnace does, because nothing of it goes back into the oil. So no older number may move but those of the fires' fuel.

## How it will be judged (written before the unit exists)
1. **Books:** over wash, header, fires and boilers each element leaves to the last count as it comes, and the heat closes to 0 J, in each of the 24 hours.
2. **Second calculation** in Python without FORL's code, from the day file's gases and heats: every flow, heat and concentration within 1 in 10^4, every temperature within 0.01 K.
3. **The law is kept:** in every hour the header's gas holds at most 162 ppm of hydrogen sulfide, and at most 60 on the day's average.
4. **No fire goes short:** in every hour the refinery's own gas covers all nine fires. If it does not, the missing gas is told in t/h.
5. **Nothing else moves:** every number of the older day file whose object still stands has the same digits, but for the fires' fuel, flue gas and losses.
6. **Time:** the 24 hours take at most a quarter longer than before, one program after the other on the same host.
- **Told, not judged:** the heat of each fire beside Taranto's fuel per tonne of charge and Detroit's tests of 2017 and 2020; the heat that goes into a pound of steam at Detroit's boiler by this law, and how hot that steam would then be; steam made against steam used; carbon dioxide and sulfur dioxide per tonne of crude; the fires on Detroit's gas instead; an approach of 48 K; a pilot's recycle of 0.10 (US 6,673,234) and none; the coker's heater inlet at 300 and 315 °C; reboiler steam 10 and 19 K above; the cracker's steam beside Trecate's 70 t/h.
- **What follows.** The row "Fired heaters, coolers" may rise from level 0 to level 1 and no further. No plant judges anything here.

## Inputs and dependencies
- RC-33.66 (heaters and exchanger), RC-33.68 (gas plant), RC-33.62 (day file), RC-33.63 (preheat train), RC-33.57 (coker), RC-33.60 (cracker), RC-33.32 (furnace).

## Outputs and downstream consumers
- a unit in `crates/forl-flowsheet/src/`, its part of `examples/crude_refinery.rs` and `examples/crude_state.rs`, a test, a second calculation in `scripts/plant/`, an e2e script, new rows in `tests/fixtures/plant/`, `docs/twin.md`, `docs/delivery/bridge_plan.md`, evidence in `evidence/RC-33.70/`
- The website session gets a chimney for each service, a boiler house and a steam account. RC-33.71 holds the whole against the ReCAP report.

## Acceptance Criteria
- [ ] Judgments 1 to 6 are carried out as written, and a failure is reported as a failure.
- [ ] Every number in the library has its source or is called invented, and every figure used stands in the figures' table with its page.
- [ ] No document still says that these fires burn Detroit's gas, or that dry gas, stabilizer vapor and tail gas are sold.
- [ ] The example with invented numbers that this bead replaces (`crates/forl-flowsheet/examples/fuel_utilities.rs`) is named as superseded, or says what it is still for.

## Gates, statistics and kill criteria
None. This bead holds no §66 gate key and decides no kill. It never asserts a current qualification.

## Test plan
### Unit and property tests
- `cargo test --locked -p forl-flowsheet --test own_gas`: the six judgments on the usual hour, and what the unit refuses.
- `cargo test --locked -p forl-flowsheet --test crude_refinery` and `--test crude_state`: the refinery's books and the day file's promises.
### End-to-end scripts
- `scripts/e2e/rc_33_own_gas.sh` runs the test, the second calculation, the day file with its checker and the checker's planted faults.
### Logging and evidence
- One JSON line per check with `ts`, `check`, `ok` and what was counted.

## Failure modes, refusals and edge cases
- Fires that ask for more than the gas holds, a gas that the solvent cannot wash, an exchanger in which hot and cold cross, and a user that no steam is warm enough for are refused with a code that forl-flowsheet may raise.
- The Bureau of Standards' law for oil vapor ends at 672 K, and the coke drum has 714 K. The law is stretched by these 42 K, for the drum's vapors only, and the documents say so. No other law is stretched.
- The cooling of the cracker's products holds more heat than its flue gas. A real plant raises steam with part of it. FORL has no column behind its riser and leaves that heat out. The documents say so.

## Open questions, owner rulings and risks
- `forl-flowsheet` is held to 15,000 lines by plan and 17,250 by ceiling, and is above its share for M1 already.
- Chosen without a source: steam 15 K above a reboiler. The 80 K, the walls and the air's temperature came with RC-33.66 and were called invented there or taken from one plant.

## Definition of done
All criteria are ticked with evidence in `evidence/RC-33.70/NOTES.md`, the whole suite passes on the commit that is pushed, and the website session knows the names of the new rows.

## Provenance
Written on 25 December 2026 for the owner's request of 22 December, after RC-33.69. Sources: `taranto-2008-flows`, `trecate-2012-project`, `trecate-2012-technical`, `signalta-1987`, `tulsa-2002`, `atyrau-2023`, Detroit's stack tests and the staff report of its permit (Michigan, facility A9831), US 11,168,260, US 6,673,234, and 40 CFR 60 Subpart Ja.
