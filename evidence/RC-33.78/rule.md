# RC-33.78 · Who cools FORL's refinery: a cooling tower in a measured day's air, and the power of its fans foretold beside 23 measured states in Almería
> Phase M1 · Reality check 2026-12-22 · Owner crate forl-flowsheet · Priority P1

## Purpose and value
The owner asked on 22 December 2026 for a twin with real physics and real data, and for no older versions that linger. FORL's refinery throws away more than 200 MW in condensers, coolers and cooled drums, and for most of it nobody takes the heat: only the steam turbine's condenser and the coolers behind the machines for gas have cooling water (RC-33.75), and that water comes from nowhere and is always at 16 °C. This bead sends all of the heat to one cooling tower that stands in the air of a real day, lets it lose the water that evaporates, and gives it fans. What fans take is foretold by a law, and for the first time a meter can judge it: Almería's pilot plant measured the power of its fans in 23 steady states.

## Background and governing rules
- **What FORL has.** A cooling tower with Poppe's equations and the fill of Almería's pilot tower (RC-33.34, RC-33.35, level 2), an air cooler with the fins of Almería's (level 3). Neither knows what its fan takes. The day file holds the heat that each cooler gives away.
- **The law, a rating point.** The energy code of Washington State, WAC 51-11C-403327, table C403.3.2(7), says how much water a new cooler must cool for each horsepower on the nameplates of its fan motors: an open tower with axial fans 40.2 US gallons a minute, from 95 to 85 °F at a wet bulb of 75 °F; a dry cooler with axial fans 4.5, from 115 to 105 °F in air of 95 °F. The code exempts towers that are built in the field from certification, and a refinery's tower is one.
- **The law, away from it.** A fan's power goes with the cube of its speed (US DOE, Improving Fan System Performance, a sourcebook for industry, PDF page 8).
- **The rival** knows the same code and the heat, and neither speed nor air: the heat that a cooler takes over the heat that the code asks for each horsepower at the rating point.
- **The judges, their powers covered.**
  - Almería: Zenodo record 17312546, campaign CC-val, 24 steady states of a tower and a dry cooler side by side. Row 15 repeats row 7 and is left out, so 23 judge. Column `Ce_cc` is the electricity of both fans, in kW. The record says that every value in it is a measurement.
  - NETL's baseline studies, volume 1 (2022): "Cooling Tower Fans" of 23 designed power plants, with the load of each tower.
  - The cooling water unit that was designed for Taranto (ministry document 3946): the row "Acqua torre" in the table of utilities, one power for pumps and fan.
- FORL builds and tests run only on `rch` workers and `dsr` build hosts, never on GitHub-hosted runners (AGENTS.md §2). Work on `main`; no worktrees or side branches. Never edit another agent's uncommitted files.
- Closing needs the BD-022 evidence triple and a close-time receipt; never close over an open blocker (§72.2 rule 3).

## What is known already
- Temperatures, flows, weather and the fans' speeds of Almería's states have been in FORL's tables since the tower and the air cooler were judged. In five of the 23 the dry cooler stands still, in one the tower. The tower's fan runs at 21 to 51% of full speed in those five, and at most at 87% in any. The dry cooler's fan runs at full speed in four. Of the power, the number of digits before the decimal point was seen in about ten rows, one or two of them, and that the plant's total lies between a number with one digit and one with two.
- A trial on 26 December 2026 put both coolers on the code's rating points: the pilot tower cools about 98 gallons a minute there with its fan at full speed, so the code allows it about 1.8 kW, and the dry cooler about 88 gallons and 14.6 kW.
- NETL: 22 plants print a fan load with four digits, and plant B11A one with three. B11A's whole table of loads, which has slipped by one row, and part of B12A's were opened for RC-33.75, so both are left out here. Cooling water of 16 °C that leaves at 27 °C has been FORL's setting since then.
- Taranto: "Acqua torre" has three digits.
- FORL's stabilizer condenses its head at 285 K. No cooling water can do that.

## Scope
In: the fan law in FORL's library, its judges, a cooling tower for all heat of FORL's refinery that water can take, hour by hour in a real day's air, its loss of water, its make-up, its fans, and the turbine's account with them.
Out: air coolers in FORL's refinery (Taranto's design cools six services with air, which would need the temperatures of every cooler), another temperature of the cooling water when the weather turns, what a warm day does to the turbine's condenser, the fans of heaters and boilers, chemicals, plume, noise. They are named in the documents as missing.

## Design and contracts
1. **Fan at the rating point.** FORL's tower or air cooler runs with all of its fan's air, and the water flow is searched that meets the code's temperatures at sea level. That flow over the code's number is the shaft power of the fan at full speed. The air at the tower's rating holds half of the water that it can hold; the code gives no dry bulb. The dry cooler's full air of 29.17 kg/s lies above the range of its fins (24.0), and for this one point the law of the fins is stretched.
2. **From the wires:** shaft power over the efficiency of a motor of that size by Regulation (EU) 2019/1781, as in RC-33.75. At a lower speed the shaft power falls with the cube, and the motor's efficiency stays. A converter's losses are left out, and so is the thinner air at Almería's 503 m.
3. **A great tower is many pilot towers.** FORL's tower is a number of Almería's cells, not a whole one, each with the same water, air and fan. The number is the least with which the hardest hour of the day can be cooled with every fan at full speed. In every other hour all fans slow down together until the water comes back at 16 °C.
4. **The heat.** Every condenser, cooler and cooled drum of the day file gives its heat to cooling water, 16 °C when it comes and 27 °C when it leaves, unless its stream has to be colder than the water that comes. Such a place is named, gets no water, and stays open.
5. **The air** is a real day in Detroit, whose hourly reports FORL's tables name already: of all days of 2019 with a routine report (FM-15) in every hour, the one whose mean wet bulb is the middle one. If the tower cannot reach 16 °C in one of its hours, the next colder day is taken, and the documents say so.
6. **The water.** What evaporates comes from Poppe's equations. Drift and the number of cycles of concentration are Taranto's settings. Blowdown and make-up follow from them.
7. **Pump and turbine.** The pump for cooling water of RC-33.75 lifts the new flow with the head it has. What the turbine has left loses the fans too.

## How it will be judged (written before the fans exist)
Opened after this rule is stamped, as settings: NETL's site weather, water temperatures and tower loads; from document 3946 the lines on the cooling water unit (5049 to 5173, 5203 to 5215, 5282 to 5285, 5303 to 5316). Covered until FORL's numbers are stamped: `Ce_cc` and `Ce`, every fan load of NETL, and both rows "Acqua torre".
1. **Both fans in Almería, blind.** Over the 23 states the root mean square of the misses of `Ce_cc` in kW is at most 20 in 100 of the root mean square of the measured powers. So a miss counts by what it costs: FORL's law leaves less than 100 W in several states, where whatever else hangs on the same meter would decide a miss in parts of the power.
2. **The tower's fan alone, blind.** The same measure over the five states in which the dry cooler stands still, at most 20 in 100.
3. **Better than the rival** in the same measure over the 23 states.
4. **Designed power plants, blind.** Over 21 plants of NETL the root mean square of the misses of the fan load is at most 20 in 100. Water of the tower's load, cooled between the plant's own temperatures in its own air.
5. **Taranto's cooling water, blind.** Pumps by RC-33.75's laws with the document's flow and head, and the fan, within 15 in 100 of "Acqua torre". If the document names several loads, the forecast says which one it takes and why.
6. **Books:** in each of the 24 hours the heat of all places equals the warming of the water, dry air and water into the tower equal what leaves it, and the sums equal the rows that name them, to one part in 10⁹. Two records of water's heat meet at the tower, and they may differ by 5 in 1,000.
7. **Second calculation** in Python without FORL's code: every power and every flow within 1 in 10³, for the judges and the 24 hours.
8. **Nothing else moves:** of the older day file only the pump for cooling water, the sum of the pumps and what the turbine has left change.
9. **Time:** the 24 hours take at most a tenth longer than before.
- **Told, not judged:** the miss of every state in parts of its measured power; what is left of Almería's total for the circulating pump; the evaporation by the rule of thumb that both designs print, beside Poppe's; make-up water for a tonne of crude; the rating point in dry and in moist air; Almería's thinner air; how much the fans take if the hardest hour of the day were a summer's.
- **What follows.** A new row "Fans of cooling tower and air cooler" stands at level 3 if 1, 2, 3, 6 and 7 hold, and at level 2 if of these only 3 fails. If 1 or 2 fails, it stands at level 1. Judgments 4 and 5 are designers' numbers: they cannot raise it, and their failure is told beside the level.

## Inputs and dependencies
- RC-33.34 and RC-33.35 (tower and air cooler), RC-33.75 (pumps and motors), RC-33.77 (more pumps), RC-33.76 (checks), RC-33.62 (day file).

## Outputs and downstream consumers
- a module for fans in `crates/forl-flowsheet/src/`, `examples/cooling/`, its rows in `examples/crude_state.rs`, a test, a reference script in `scripts/plant/`, an e2e script, new rows in `tests/fixtures/plant/`, `docs/twin.md`, `docs/delivery/bridge_plan.md`, evidence in `evidence/RC-33.78/`
- The website session gets a tower with flows, temperatures, evaporated water and the speed of its fans in each hour.

## Acceptance Criteria
- [ ] Judgments 1 to 9 are carried out as written, and a failure is reported as a failure.
- [ ] FORL's powers for all three judges are stamped before any of their powers is read.
- [ ] Every place of the day file that gives heat away has a taker or is named as one that has none.
- [ ] Every number in the library has its source or is called invented, and every figure used stands in the figures' table with its page.
- [ ] The documents say what is still missing: air coolers, warm days, the fans of heaters and boilers.

## Gates, statistics and kill criteria
None. This bead holds no §66 gate key and decides no kill. It never asserts a current qualification.

## Test plan
### Unit and property tests
- `cargo test --locked -p forl-flowsheet --test cooling`: the judgments, the rating points, the tower's books in an hour, a fan that stands still, and heat that nobody can take.
### End-to-end scripts
- `scripts/e2e/rc_33_cooling.sh OUT [DAY]`: the test, the second calculation, planted faults that both must find, and the day.
### Logging and evidence
- `log.jsonl` with `ts`, `step`, `check`, `ok`, `seconds` and what was counted; rule and forecast beside their stamps; the log of what was opened when.

## Failure modes, refusals and edge cases
- Air so moist or warm that no air flow brings the water to 16 °C: refused (106), never a colder number.
- A tower whose cells would carry less or more water or air than Almería's measurements: refused by the tower's own range.
- A fan speed below zero or above full: refused (110).

## Open questions, owner rulings and risks
- Risk: the code speaks of new factory-made coolers. The pilot plant's may be older or worse, and a power plant's tower is far larger and better. Then the misses have opposite signs, and no one number can mend both.
- Risk: at low speed a converter and its controls may take more than the fan. The cube law would then be far too low there. Judgment 1 hardly sees that, judgment 2 does, and the told misses show it state by state.
- FORL's refinery stands nowhere. Detroit's air is a choice, as its chimneys' judges are there.
- The license of record 17312546 is CC BY 4.0, by its own page.

## Definition of done
All five criteria met on one commit, evidence recorded on it, the bead closed by the close procedure, README's status block made again.

## Provenance
The heats without a taker were counted in RC-33.75's day file on 26 December 2026. Record 17312546 has been a source of FORL since RC-33.35. The owner asked for a twin "with truly real physics" and "with REAL data from REAL sources" (RC-33).
