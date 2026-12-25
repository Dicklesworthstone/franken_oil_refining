# RC-33.72 · FORL treats its naphtha before the reformer: two more fires, foretold for Detroit's before they are read
> Phase M1 · Reality check 2026-12-22 · Owner crate forl-flowsheet · Priority P1

## Purpose and value
The owner asked on 22 December 2026 for a twin with real physics and real data, and for no older versions that linger. FORL sends its naphtha straight from the dehexanizer into the reformer. A real refinery treats it first, because sulfur poisons the reformer's catalyst, and that unit has two fired heaters: one before its bed and one under its stripper. FORL has neither, so its fuel balance lacks two fires. Detroit's two were measured in four tests, and what they burn has not been read for FORL. This bead builds the unit, foretells Detroit's heat for each barrel, and only then opens the reports.

## Background and governing rules
- **What FORL has.** In the usual hour the dehexanizer gives 15.01 kg/s of naphtha with 127.7 °C, all of it hydrocarbons, of 17 formulas. Its sulfur, 0.06% at most, is left out of the crude's books and has been since the crude tower entered the network. The coker's naphtha is known by its elements only and leaves as a product. Both stay so here, and the documents say it.
- **What was calculated before this rule**, with round settings and FORL's naphtha. The heat of the charge heater hangs on two numbers: how much colder the feed leaves the exchanger than the bed's outlet enters it, and how much the bed warms. With 25, 40, 60 and 80 K at that end and 5 K in the bed the tubes take 6.6, 11.4, 17.8 and 27.4 thousand Btu a barrel. Hydrogen from 50 to 200 normal m³ for each m³, a pressure from 20 to 50 bar, and a bed at 290 to 340 °C move the 11.4 by no more than 0.6. So those two numbers must come from a printed design. The stripper's reboiler takes 16.2 thousand Btu a barrel at 10 bar with a feed of 181 °C and a reflux of 0.18 of the feed by weight, 19.5 with a feed of 170 °C, and 13.3 and 20.4 with a reflux of 0.10 and 0.30. Its bottoms have 212 °C there.
- **The design that lends them.** A pinch study of the naphtha hydrotreater in Kaduna (Zenodo 11501360, CC BY 4.0) prints supply and target temperature and heat of 16 streams, from the unit's flow diagram and HYSYS. A second paper on the same refinery (NJTD, "Catalytic Reforming Unit") prints a table whose streams are a naphtha hydrotreater's. Both were read with every digit covered. By the count of digits alone the stripper's reboiler takes more heat there than the charge heater.
- **The stripper.** Balikpapan's (Megawati and others, 2018) has 20 trays with the feed on the 6th. Read: design feed 2,415.21, top 557.30 and bottom 2,292.72 t/d; on 2 November 2016 2,380.61, 8.85 and 2,371.76 t/d; feed 181 °C by design and 170 °C that day; top 69.14 and bottom 218.19 °C that day. Its pressures and the design's other temperatures are covered.
- **The judge.** Detroit's stack tests of May 2017 (both heaters), 24 April 2018 (stripper's reboiler) and 13 May 2022 (charge heater) print charge rate, fuel gas, oxygen and, but for 2018, the chimney's flow. Every digit is covered. The count of digits alone says that in May 2017 the charge heater burned at least 1,000 thousand cubic feet of gas a day and the reboiler's heater less than that. At Kaduna the reboiler is the larger one. So the two units differ, and a forecast that rests on Kaduna's temperatures may well fail at Detroit. That is known before the start and changes nothing in the rule.
- **What is known already and judges nothing.** Taranto's unit burned 6 kt of fuel oil and 4 kt of gas in 2005 for 1,295.4 kt of feed. ReCAP's rows for this unit stay covered. Search summaries leaked an energy saving of 28.5%, a heater below 27 MMBtu/h in a patent's claim, hot ends of 22 and 30 K at plate exchangers, and a reactor effluent of 600 °F.
- FORL builds and tests run only on `rch` workers and `dsr` build hosts, never on GitHub-hosted runners (AGENTS.md §2). Work on `main`; no worktrees or side branches. Never edit another agent's uncommitted files.
- Closing needs the BD-022 evidence triple and a close-time receipt; never close over an open blocker (§72.2 rule 3).

## Scope
Exchanger, charge heater, bed, drum with its hydrogen going round, the exchanger between the stripper's feed and its bottoms, the stripper, and its fired reboiler; two more fires on FORL's own gas. Not here: sulfur and nitrogen in the naphtha, the coker's naphtha and its olefins, a splitter, the compressor's work, ageing of the catalyst.

## Design and contracts
1. **Where it stands.** Behind the refinery, like the fires of RC-33.70: it takes the dehexanizer's naphtha hour by hour. The bed changes nothing, because FORL's naphtha holds nothing that it could change. The treated naphtha goes to the reformer as warm as it came. What the stripper's top takes away is a product of its own, and the documents say how much less naphtha the reformer would see.
2. **Settings from Kaduna**, opened after this rule is stamped, and no other cell of its tables before FORL's numbers are stamped:
   - "NHU Reactor Feed", supply and target: the feed before and behind the exchanger.
   - "NHU Reactor Charge Heater", supply and target: the same place behind the exchanger, and the bed's inlet.
   - "Effluent Exchanger", supply: the bed's outlet. The hot end's distance is this less the feed behind the exchanger.
   - "NHU Stripper Feed", target: the stripper's feed. "Bottom Heat Exchanger", supply: the stripper's bottoms.
   - Pressure and mass flow from the small table before it. The mass flow counts as naphtha without hydrogen. If the paper says otherwise, that is told and followed.
3. **If Kaduna's temperatures contradict each other** (a feed warmer than what warms it, or a bed that cools), the second paper's take their place, and this is told. If those fail too, the unit gets the 80 K of RC-33.66 and no warming, and judgment 1 counts as failed.
4. **Hydrogen:** 100 normal m³ for each m³ of naphtha (a round number, called invented), from the drum's gas. What dissolves is made good with hydrogen of the purifier behind the reformer.
5. **Stripper:** 20 trays, feed on the 6th from the top. The reflux is 0.180 of the feed by weight: Balikpapan's design lets 557.30 t/d rise to the condenser and loses 122.49 t/d of its feed, and the rest is taken as reflux. The top product is 0.37% of the feed, as on the measured day, and leaves as vapor. The design's 5.1% would be hexane here, because FORL's dehexanizer has taken the light ends before. The pressure is set so that the bottoms are as hot as at Kaduna.
6. **Fires** as in RC-33.66 and .70: walls 2 in 100, air of 20 °C. Oxygen and chimney temperature of the two heaters are the means in the first table of results of each report of May 2017. Of those reports only these four numbers are read before the forecast is stamped.
7. **The heat of oil and hydrogen** is FrankenSim's equation of state, as in the network's drums and columns. FORL has held it against measured vapor pressures up to 26 bar and 620 K, and it refuses beyond. If Kaduna's reactor stands under a higher pressure, the heats are taken at 26 bar, and this is told: from 20 to 50 bar the prototype's 11.4 moves from 11.2 to 12.0. If its bed is hotter than 620 K, the part above comes from the gas records, as in the reformer's exchanger.

## How it will be judged (written before the unit exists)
1. **The design's heats.** From Kaduna's temperatures and flow FORL gives the heat of its charge heater and of its reboiler heater within 15 in 100 of the printed ones, each.
2. **Detroit, blind.** FORL foretells one number for each heater: the gross heat fired for a barrel of charge, behind the chimney of May 2017. Each is held against that heater's two tests, and over the four the root mean square of the misses is at most 25 in 100. Detroit's heat follows from the dry flow, the oxygen and the fuel factor (EPA method 19), as in RC-33.66, and in 2018 from the printed heat input. Of the reports of May 2017 the first table of results counts, by its means, and the other tables are told.
3. **Better than two copies.** Over the same four numbers FORL misses by less than Kaduna's printed heats for each tonne behind the same chimneys. And the sum of both heaters, May 2017, lies nearer to Detroit's than Taranto's fuel of 2005 for each tonne does, with the heating values of RC-33.71.
4. **Books:** each element leaves to the last count as it comes, and the heat closes to 0 J, in each of the 24 hours.
5. **Second calculation** in Python without FORL's code: every flow and heat within 1 in 10⁴, every temperature within 0.01 K.
6. **Nothing else moves:** every number of the older day file whose object still stands has the same digits, but for the header's gas, what goes to the boilers, their steam and chimney, the steam account, and the hydrogen that is sold.
7. **Time:** the 24 hours take at most a quarter longer than before, one program after the other on the same host.
- **Told, not judged:** each Detroit test alone; the conventional unit that US 9,593,888 draws with its heats, opened after the forecast; the heat from the metered fuel gas beside the heat from the chimney; what "Vac Heater firing rate" in the report of 2022 can mean, by asking which of its other numbers it fits; whether the "stripper charge rate" of 2018 can be the unit's charge of 2017; the bed's warming if a third of the feed were a coker's naphtha with 30% of olefins, and what the charge heater then takes; hydrogen of 50 and 200 m³; a reflux of 0.10 and 0.30.
- **What follows.** If 1 and 5 hold, the unit may stand at level 2, else at level 1. It cannot reach level 3 here, whatever Detroit says: FORL's forecast and a copy of Kaduna's heats rest on the same temperatures and lie close together by construction, so the third judgment has little power against that copy. The row "Heaters, heat for each barrel" stays where it is.

## Inputs and dependencies
- RC-33.66 (heaters and exchanger), RC-33.67 to .69 (columns), RC-33.70 (own gas), RC-33.62 (day file).

## Outputs and downstream consumers
- a unit in `crates/forl-flowsheet/src/`, its part of `examples/crude_refinery.rs` and `examples/crude_state.rs`, a test, a second calculation in `scripts/plant/`, an e2e script, new rows in `tests/fixtures/plant/`, `docs/twin.md`, `docs/delivery/bridge_plan.md`, evidence in `evidence/RC-33.72/`
- The website session gets a reactor, a drum, a stripper and two heaters with their sizes and temperatures.

## Acceptance Criteria
- [ ] Judgments 1 to 7 are carried out as written, and a failure is reported as a failure.
- [ ] FORL's heats for Kaduna are stamped before its printed heats are read, and the forecast for Detroit before any number of its reports but the four chimney numbers.
- [ ] Every number in the library has its source or is called invented, and every figure used stands in the figures' table with its page.
- [ ] The documents no longer say that a hydrotreater for the naphtha is missing, and say that its sulfur and the coker's naphtha still are.

## Gates, statistics and kill criteria
None. This bead holds no §66 gate key and decides no kill. It never asserts a current qualification.

## Test plan
### Unit and property tests
- `cargo test --locked -p forl-flowsheet --test naphtha_treater`: the judgments on the usual hour, Kaduna's and Detroit's numbers, and what the unit refuses.
- `cargo test --locked -p forl-flowsheet --test crude_state`: the day file's promises.
### End-to-end scripts
- `scripts/e2e/rc_33_naphtha_treater.sh` runs the test, the second calculation, the day file with its checker and the checker's planted faults.
### Logging and evidence
- One JSON line per check with `ts`, `check`, `ok` and what was counted.

## Failure modes, refusals and edge cases
- An exchanger in which hot and cold cross, a stripper that boils nothing, a bed colder than its feed, and fires that ask for more gas than the refinery holds are refused with a code that forl-flowsheet may raise.
- Near 300 °C and 30 bar the feed is close to its critical point, where the equation of state finds only one phase. The heat must run on without a jump, and a test walks across it.

## Open questions, owner rulings and risks
- `forl-flowsheet` is held to 15,000 lines by plan and 17,250 by ceiling, and is above its share for M1 already.
- Detroit's unit also takes coker naphtha, whose olefins warm its bed and spare its charge heater. FORL's forecast leaves that out, so it should come out too high there. This is said before the reports are opened.
- A barrel of FORL's naphtha is counted with the densities of RC-33.66. The prototype took 0.74 for all of it.
- Chosen without a source: hydrogen of 100 m³ for each m³. The calculation above says how little hangs on it.

## Definition of done
All criteria are ticked with evidence in `evidence/RC-33.72/NOTES.md`, the whole suite passes on the commit that is pushed, and the website session knows the names of the new rows.

## Provenance
Written on 25 December 2026 for the owner's request of 22 December, after RC-33.71. Sources: Kaduna's pinch study (Zenodo 11501360), the reforming paper on the same refinery (Nigerian Journal of Technological Development), Megawati and others 2018 (Jurnal Chemurgy 2(2)), Detroit's stack tests (Michigan, facility A9831), `taranto-2008-flows`, US 9,593,888.
