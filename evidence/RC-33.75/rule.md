# RC-33.75 · FORL's liquids get pumps with motors: the best efficiency of real pumps in Zambia's waterworks, foretold before it is read
> Phase M1 · Reality check 2026-12-22 · Owner crate forl-flowsheet · Priority P1

## Purpose and value
The owner asked on 22 December 2026 for a twin with real physics and real data, and for no older versions that linger. RC-33.73 gave FORL's steam a turbine and RC-33.74 gave its gas machines. Every liquid still rises for nothing: crude, feed water at 40 bar, amine at 52 bar. This bead builds the pumps and the motors that drive them. It foretells the best efficiency of real pumps in the waterworks of three companies in Zambia, the power that they draw there, and the pump loads of 23 power plants designed by a US laboratory, and only then opens the numbers.

## Background and governing rules
- **What FORL has.** The day file knows how much of each liquid flows and at what pressure most units work. No row says what lifts it there. After RC-33.74 the turbine has 15.1 MW left in the usual hour.
- **The physics.** The least power that lifts a liquid is volume flow times rise in pressure. What a real pump needs beyond that is one number, its efficiency, and it hangs on size and shape: small pumps and pumps for a great head at little flow are worse.
- **The law for the pump.** Regulation (EU) No 547/2012, annex III, prints a formula for the least efficiency at the best point that a water pump must have, over its flow and its specific speed. FORL takes it with the constants for a minimum efficiency index of 0,40, which the regulation requires since 1 January 2015, and for end suction pumps with own bearings.
- **The law for the motor.** Regulation (EU) 2019/1781, annex I as adopted, prints the least efficiency of motors of class IE3 from 0,12 to 1 000 kW, with a formula up to 200 kW.
- **The rival** is one number for every pump and motor together: the "combined pump and motor efficiency" with which the US Department of Energy calculates in its Pumping System Sourcebook (2006, tip sheet on the diameter of pipes). It is still covered.
- **The judges, every number covered.**
  - A. Bennet Siyingwa, master's thesis, KTH 2013: a survey of pumping stations of three water companies in Zambia. Tables print for each pump the rated head and flow, a column "Pump BEP" (the best efficiency), motor, gauge pressure and current. Five of the seven tables have the column.
  - B. DOE/NETL, Cost and Performance Baseline, volume 1, 2022: 23 plants, each with a list of pumps (flow, head, how many run) and a table of loads in kW. An engineer's calculation, no meter's reading.
  - C. The boiler feed pump of the Italian Aerospace Research Centre CIRA, seven stages, by its maker's curve, in a paper of 2026 on Zenodo.
- **What is known already.** The words "seven-stage" of C were read. The abstract of A gives one saving in words, fifty-four percent for one station, and one share of the water in words. All numbers of both regulations are open. A look at sizes on 25 December at 22:41 UTC, with guessed pressures, gave 58 to 82% for FORL's flows and about 2 MW without cooling water. Two other reports of NETL are on file in FORL, but no pump load of them was read.
- FORL builds and tests run only on `rch` workers and `dsr` build hosts, never on GitHub-hosted runners (AGENTS.md §2). Work on `main`; no worktrees or side branches. Never edit another agent's uncommitted files.
- Closing needs the BD-022 evidence triple and a close-time receipt; never close over an open blocker (§72.2 rule 3).

## Scope
Two published laws for pumps and motors, FORL's main pumps with flow, pressures, power at the shaft and at the wires, hour by hour, and what the turbine has left after them. Not here: fans of furnaces and of cooling towers, pumps for reflux and for the heat taken from the side of columns, pumps away from their best point, wear, what a thick oil costs, height of columns, and the electricity of the whole refinery.

## Design and contracts
1. **Pump.** Shaft power is volume flow times rise in pressure over efficiency. The efficiency is the formula's at the pump's own flow and head, so each pump works at its best point.
   - Where a source prints speed and stages they are taken. Else the pump gets the speed and the number of stages that give the best efficiency by the formula. Speeds are 2 900 a minute, 1 450, and 1 450 over a whole number up to 6, all with the constant of the next printed speed at or above them. Stages go from one to seven, the number that judge C's pump has. One stage lifts at most 140 m at 2 900 a minute and 90 m at 1 450 or slower, and its specific speed lies between 6 and 80, as the regulation says of end suction pumps. If seven stages do not reach the head, the least lift of a stage that does is taken, and that is told.
   - Beyond the flow at which the formula has its summit for a given specific speed, the summit stays. Without that the formula would fall for the greatest pumps, for which it was not made.
   - An efficiency that is not above zero is refused.
2. **Motor.** The formula or the table of class IE3 for four poles at the shaft's power. Beyond 1 000 kW the last value stays.
3. **FORL's pumps.** The pressure before a pump is that of the unit it draws from, or that of the air where the liquid comes from a tank. The pressure behind it is that of the unit it feeds, and on top of that 5.514 bar where a fired heater stands between and 2.339 bar where an exchanger does. Both are the losses that Waheeb (IntechOpen 76907) prints for the crude unit in Dewania, Iraq. They are copies for every other unit.
   - crude: the whole 12.131 bar of Dewania's own charge pump
   - residue of the crude tower to the vacuum tower, residue of the vacuum tower to the coker, gas oils to the cracker
   - middle distillates to the gas oil hydrotreater, naphtha to its treater, treated naphtha to the reformer
   - the reformer's liquid from its separator to the second recontactor
   - lean amine to both absorbers
   - the cracker's gasoline to the gas plant
   - feed water to the steam main, condensate from the turbine's condenser to the feed water's tank
   - cooling water, with the head that judge B prints for circulating water. The flow carries off the heat of the turbine's condenser and of the gas machines' coolers. It is warmed from the cold to the hot temperature that B prints for the cooling tower of its first coal plant without capture, a copy.
4. **Density** comes from the oil's own gravity, for water from FrankenSim's IF97, for amine from water. What that leaves out is told.
5. **The turbine's account.** Its power less gas machines, less pumps at the wires, stands in a row of its own.

## How it will be judged (written before the pumps exist)
Opened after this rule is stamped, as settings: DOE's combined efficiency; from A rated head, rated flow, class, power and voltage of the motors, gauge pressures, total flows, power factors; from B flow, head, number of pumps that run, both allowances, and the two temperatures of the cooling tower; from C flow, head and speed at the best point. Covered until FORL's numbers are stamped: from A the column "Pump BEP", every current, and every number of energy for each cubic metre; from B every load; from C efficiency and power.
1. **Best efficiency, blind.** For every pump of A with a number in the column "Pump BEP", FORL foretells it from rated flow and rated head. The root mean square of the misses is at most 5 points.
2. **Better than the rival.** Over the same pumps the misses are smaller than with DOE's number, from which the motor is taken out with law 2.
3. **Power at the wires, blind and measured.** For every group of pumps in A that prints total flow, gauge pressure, current and voltage, FORL foretells the power from flow and gauge pressure. The meter's side is the square root of three times voltage, current and the station's power factor. The root mean square of the misses is at most 15 in 100. The pumps are old and may work away from their best point, so a miss is likely, and it counts.
4. **Plant loads, blind.** For the condensate, circulating water, ground water and feed water pumps of all 23 plants of B, where list and table both name them, FORL foretells the load. Flow and head are first divided by the allowances. A metre of water counts as 9 806.65 Pa. The root mean square of the misses is at most 10 in 100, and smaller than with DOE's number.
5. **CIRA's pump, blind.** Its best efficiency within 5 points, with its own speed and seven stages.
6. **Books:** in each of the 24 hours the shaft power of each pump equals the volume times the rise in pressure over its efficiency, and the sums equal the rows that name them, to one part in 10⁹.
7. **Second calculation** in Python without FORL's code: every power within 1 in 10⁴, for the judges' pumps and the 24 hours.
8. **Nothing else moves:** every number of the older day file has the same digits.
9. **Time:** the 24 hours take at most a tenth longer than before.
- **Told, not judged:** each pump's power beside the unit's electricity in Taranto in 2005; two pumps of the gas plant's paper, whose power a simulator gave; the feed pump of the sugar mill of RC-33.73; the same pumps with the constants for an index of 0,10; all pumps with DOE's number; what an exchanger's loss of a quarter more or less does.
- **What follows.** Pumps stand at level 3 if 1 to 4, 6 and 7 hold, at level 2 if 1, 2, 6 and 7 hold, else at level 1. The pressures behind FORL's own pumps are copies whatever happens, and their row says so.

## Inputs and dependencies
- RC-33.73 (steam turbine), RC-33.74 (gas machines), RC-33.62 (day file), RC-33.68 (gas plant), RC-33.72 (naphtha hydrotreater).

## Outputs and downstream consumers
- a module in `crates/forl-flowsheet/src/`, its part of `examples/` and `examples/crude_state.rs`, a test, a second calculation in `scripts/plant/`, an e2e script, new rows in `tests/fixtures/plant/`, `docs/twin.md`, `docs/delivery/bridge_plan.md`, evidence in `evidence/RC-33.75/`
- The website session gets the pumps with pressures and power.

## Acceptance Criteria
- [ ] Judgments 1 to 9 are carried out as written, and a failure is reported as a failure.
- [ ] FORL's numbers for the judges' pumps are stamped before any efficiency, current or load is read.
- [ ] Every number in the library has its source or is called invented, and every figure used stands in the figures' table with its page.
- [ ] The documents no longer list pumps among what is missing, and say what still is: fans, reflux pumps, thick oils, part load.

## Gates, statistics and kill criteria
None. This bead holds no §66 gate key and decides no kill. It never asserts a current qualification.

## Test plan
### Unit and property tests
- `cargo test --locked -p forl-flowsheet --test pumps`: the judgments, the regulation's own numbers for motors against its formula, the formula's summit, and what a pump refuses.
### End-to-end scripts
- `scripts/e2e/rc_33_pumps.sh` runs the test, the second calculation, the day file with its checker and the checker's planted faults.
### Logging and evidence
- One JSON line per check with `ts`, `check`, `ok` and what was counted.

## Failure modes, refusals and edge cases
- A pressure behind a pump that is not above the one before it, no flow, a density that is not above zero and an efficiency that is not above zero are refused with a code that forl-flowsheet may raise.
- In an hour in which a unit takes nothing, its pump stands still and draws nothing. That is a row with zero and no refusal.

## Open questions, owner rulings and risks
- `forl-flowsheet` is held to 15,000 lines by plan and 17,250 by ceiling, and is above its share for M1 already.
- The formula is made for clean cold water, end suction pumps up to 150 kW and 16 bar. FORL uses it for oil and for greater pumps. What that costs is unknown here and is said.
- An index of 0,40 is a floor that the law of the European Union sets, and no mean of real pumps. The Zambian pumps are older than the rule.
- A's text may print a pump's name twice or leave a cell empty. A pump counts once, and an empty cell does not count.
- B's loads are calculated. A pass shows that FORL calculates like a design house.

## Definition of done
All criteria are ticked with evidence in `evidence/RC-33.75/NOTES.md`, the whole suite passes on the commit that is pushed, and the website session knows the names of the new rows.

## Provenance
Written on 25 December 2026 for the owner's request of 22 December, after RC-33.74. Sources: Regulation (EU) No 547/2012, Regulation (EU) 2019/1781, US DOE Pumping System Sourcebook 2006, Siyingwa 2013 (KTH), DOE/NETL Cost and Performance Baseline volume 1 (2022), the CIRA pump paper (Zenodo 23676170), Waheeb (IntechOpen 76907).
