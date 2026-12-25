# RC-33.74 · FORL's gas gets machines that move it: the power of a real refinery's hydrogen compressors, foretold before it is read
> Phase M1 · Reality check 2026-12-22 · Owner crate forl-flowsheet · Priority P1

## Purpose and value
The owner asked on 22 December 2026 for a twin with real physics and real data, and for no older versions that linger. With RC-33.73 FORL's steam turns a turbine, but nothing in the refinery uses its power, and gas still rises from one pressure to a higher one for nothing. This bead builds the machines that move gas: the cracker's air blower, the compressors for rich gas, recycle gas and hydrogen. It foretells the power of two real hydrogen compressors in a hydrocracker of the US Midwest, and only then opens what they need.

## Background and governing rules
- **What FORL has.** The head of the program that joins its units (`published_refinery.rs`) says: "Streams carry no pressure, so no compressor is counted." The turbine of RC-33.73 gives 28.4 MW in the usual hour, and no row says who takes them.
- **The physics.** The least work that raises a gas, if nothing cools it on the way, is its gain in enthalpy at constant entropy. FrankenSim's Peng-Robinson module gives both for a real mixture. Cooling between two steps makes the next one cheaper.
- **Two kinds of machine, one published number each.**
  - Pistons: "isentropic efficiency, which was about 88% for large reciprocating compressors used for hydrogen" (US Department of Energy, Multi-Year Research, Development, and Demonstration Plan, chapter 3.2, 2015, page 3.2-19).
  - Turbo machines, blower included: a polytropic efficiency of 0.74, which US patent 10,724,793 calls widely available.
- **The rival** of each kind is the number of the other kind.
- **What was looked at and not taken.** NASA TN D-6729 (Galvas 1972) calculates the best efficiency that a turbo stage can reach over its specific speed: from 0.497 to 0.868 for specific speeds from 0.257 to 1.346. It is a limit and no mean of real machines. It is told, not used.
- **The judge, every number covered.** Oil & Gas Journal, article 17220346, describes two make-up compressors for hydrogen in a hydrocracker complex: three steps with pistons, one motor each. The text prints the pressures before and behind, the flow, the maker's assumptions and the power that they were designed for. A table lists options with flow and "motor bhp required". Charts show power and flow over the suction pressure and over the loss in the dampers. The table and the charts were looked at with all numbers blurred, then only their headings and axis names. The greater flows were confirmed by tests in the refinery. The powers are the maker's calculation. The covered text shows how many digits a number has: the flow has two before the point, and the design's power is between 1,000 and 9,999 hp.
- **What is known already and judges nothing.** Search summaries leaked, on 25 December 2026 between 21:06 and 21:33 UTC: a hydrogen recycle compressor in Oklahoma works at about 71%, about 5 below its prediction, and its steam turbine at about 44%, about 10 below; the rich gas compressor of the cracker in Plaju was designed for 80.1 and 77.6% (polytropic) and reaches 79.4 and 71.2%, and its shaft power rose by about 8.5%; a hydrogen compressor of Qatargas fell from 65 to 35%; a compressor in Balongan has a mechanical efficiency of 88.81%. So no turbo machine named here is a blind judge. The patent's 0.74 was found before 21:21 UTC, which is after Qatargas' two numbers and before the efficiencies from Oklahoma and Plaju. The 88% was found at 21:32 UTC, after all of them but the 8.5%.
- FORL builds and tests run only on `rch` workers and `dsr` build hosts, never on GitHub-hosted runners (AGENTS.md §2). Work on `main`; no worktrees or side branches. Never edit another agent's uncommitted files.
- Closing needs the BD-022 evidence triple and a close-time receipt; never close over an open blocker (§72.2 rule 3).

## Scope
Work of a real gas between two pressures in the thermo bridge, two laws for machines, eight machines in FORL's refinery, their power beside the turbine's, hour by hour, in the day file. Not here: pumps, fans of furnaces, compressed air, cooling water, motors and generators, surge, part load, size and speed of a machine, wear.

## Design and contracts
1. **Bridge.** The state behind a compression without losses: the temperature at which FrankenSim's equation of state gives the mixture the entropy that it had before. And the state behind one with a polytropic efficiency: `dh = v dp / efficiency`, followed along the pressure. With an efficiency of 1 both must give the same state. Pressures up to 20 MPa. What goes through a machine counts as vapor all the way. Only the drum between the two casings looks for liquid.
2. **Gases that FrankenSim's list in FORL does not hold** (water and argon) count as ideal gases with their own records. At the full pressure they fill the share of the volume that an ideal gas would. Their share in each machine is told.
3. **Pistons.** The pressures of the steps stand in equal ratios. Before each further step the gas is cooled to the temperature at which it came. Power is the ideal gain over 0.88. Where a loss in the dampers is printed, each step draws its gas through one damper and pushes it out through another. With the loss d the cylinder draws at `p (1 - d)` and pushes at `p' / (1 - d)`. FORL's own machines have no such loss.
4. **Turbo machines.** One casing goes from the first pressure to the last. The rich gas compressor has two with a drum between them, because the plant on which FORL's gas plant is set has them. Both casings raise the pressure by the same ratio. The drum between them stands at 311 K, FORL's temperature behind coolers. What condenses there leaves before the second casing.
5. **The machines of FORL's refinery.**
   - air blower of the cracker, turbo, from the surrounding air at 20 °C to the pressure of Trecate's flue gas, 2.3 bar above it (already a figure on file)
   - rich gas of cracker and coker, turbo, two casings, from the pressure that the gas plant's paper prints before its machine to the 1.24 MPa of FORL's gas plant
   - recycle gas of the reformer, turbo, from its drum to its first bed
   - net gas of the reformer, pistons, to the first and then to the second recontact pressure
   - recycle gas of the gas oil hydrotreater, turbo, over a ratio of pressures that is the one of the Oklahoma machine, a copy
   - hydrogen for the gas oil hydrotreater, pistons, from the header's 2.8 MPa to its 5.17 MPa
   - hydrogen for the naphtha hydrotreater, pistons, from the same header to the 33.3 kg/cm² of Kaduna's unit. This hydrogen goes through once and leaves for sale, so there is no recycle machine.

   That makes eight machines. A step never raises the pressure by a greater ratio than a step of the judge's machine does. Where the whole ratio is greater, the machine gets another step.
6. **Shaft against shaft.** The machines' power is compared with the turbine's. No motor and no generator stands between them, and that is told. What the turbine gives beyond them is left for pumps, which FORL does not have yet. If the machines need more than it gives, that is told as well.
7. **No other stream changes.** FORL's units already take their gas at the pressure and temperature that they need. A machine leaves the gas hotter than the unit takes it, and that heat goes to a cooler and is told.

## How it will be judged (written before the machines exist)
Opened after this rule is stamped, as settings: from the article the pressures before and behind the machines, every flow (of the text, of the table, on the flow charts), the loss in the dampers and the maker's assumptions about suction pressure, discharge pressure and safety factor; from the Oklahoma machine the state before it, the pressure behind it, flow and gas analysis, and for its turbine the state before it, the flow and the pressure behind; from the gas plant's paper the rich gas's rate, pressure and temperature before the machine and the pressure behind it. Covered until FORL's numbers are stamped: every power of the article, its motors' ratings included; the temperature behind the Oklahoma machine and its power; the temperature behind the gas plant's machine.
1. **The table, blind.** FORL foretells the power of the original design and of every option in the table that prints a flow and a power, with the maker's assumptions as the article prints them. A flow counts for one machine, since the article speaks of what each compressor does. The original design takes the damper loss that the article names for it and no other assumption. The options take all four: the share of the suction pressure, the share of the discharge pressure, the damper loss of the rerate, and the safety factor on the power. Flows count at 60 °F and 14.696 psi, gauge pressures from 14.696 psi. The root mean square of the misses is at most 10 in 100.
2. **The suction pressure, blind.** FORL foretells the power at the lowest, the middle and the highest suction pressure on the chart, with the chart's flow there and the assumptions of the options, but for the suction pressure, which is the chart's own. The root mean square of the three misses is at most 10 in 100, and the power moves in the direction that the chart shows.
3. **Better than the rival.** Over the rows of judgment 1 the misses with 88% are smaller than with 0.74 polytropic.
4. **The turbine law of RC-33.73 on a fifth machine.** With the steam that the Oklahoma turbine took and the pressures there, the law, unchanged, gives the power of its compressor within 10 in 100 at both times. The article says that it took the turbine's power to be the compressor's. The leaked 44% was not used in the law, which was stamped before. It says already that a miss is likely, and the miss will be counted all the same.
5. **Books:** in each of the 24 hours the power of each machine equals the enthalpy that its gas gains, to one part in 10⁹, no machine needs less than the ideal, and the powers add up to the row that names their sum.
6. **Second calculation** in Python without FORL's code: every power within 1 in 10⁴, every temperature within 0.01 K, for the judge's machines and the 24 hours.
7. **Nothing else moves:** every number of the older day file has the same digits.
8. **Time:** the 24 hours take at most a tenth longer than before, one program after the other on the same host.
- **Told, not judged:** temperature and power of the Oklahoma machine beside FORL's with 0.74, since its efficiency has leaked; the temperature behind the gas plant's machine, which a simulator gave; the blower's temperature beside the 191 °C at which FORL's cracker takes its air; how the power moves with the loss in the dampers; the powers of the turbo machines at NASA's best 0.868; the law of RC-33.73 beside the turbine in the gas plant's paper; what the eight machines need beside what the turbine gives, and beside the electricity of Taranto's units in 2005; the heat that goes to coolers.
- **What follows.** Pistons stand at level 2 if 1, 2, 3, 5 and 6 hold, else at level 1. Level 3 is out of reach here, because the article's powers were calculated by the maker and not measured. Turbo machines stand at level 1 whatever happens, because nothing blind judges them here. Judgment 4 changes no level. It is one more hit or miss of a law that has two of each.

## Inputs and dependencies
- RC-33.73 (steam turbine), RC-33.62 (day file), RC-33.68 (gas plant), RC-33.72 (naphtha hydrotreater).

## Outputs and downstream consumers
- functions in `crates/forl-thermo-bridge/src/hydrocarbons.rs`, a module in `crates/forl-flowsheet/src/`, its part of `examples/` and `examples/crude_state.rs`, a test, a second calculation in `scripts/plant/`, an e2e script, new rows in `tests/fixtures/plant/`, `docs/twin.md`, `docs/delivery/bridge_plan.md`, evidence in `evidence/RC-33.74/`
- The website session gets eight machines with pressures, temperatures and power.

## Acceptance Criteria
- [ ] Judgments 1 to 8 are carried out as written, and a failure is reported as a failure.
- [ ] FORL's powers for the judge's machines are stamped before any power of the article is read.
- [ ] Every number in the library has its source or is called invented, and every figure used stands in the figures' table with its page.
- [ ] The documents no longer say that no compressor is counted, and say what still is missing: pumps, fans, motors.

## Gates, statistics and kill criteria
None. This bead holds no §66 gate key and decides no kill. It never asserts a current qualification.

## Test plan
### Unit and property tests
- `cargo test --locked -p forl-thermo-bridge`: entropy unchanged along a compression without losses, both ways to the same state at an efficiency of 1, a nearly ideal gas against the law of ideal gases, and what is refused.
- `cargo test --locked -p forl-flowsheet --test gas_machines`: the judgments, the machines' arithmetic, and what a machine refuses.
### End-to-end scripts
- `scripts/e2e/rc_33_gas_machines.sh` runs the test, the second calculation, the day file with its checker and the checker's planted faults.
### Logging and evidence
- One JSON line per check with `ts`, `check`, `ok` and what was counted.

## Failure modes, refusals and edge cases
- A pressure behind a machine that is not above the one before it, an efficiency outside 0 to 1, no gas, and a state outside the records are refused with a code that forl-flowsheet or the bridge may raise.
- FrankenSim's phase search can end without an answer close to a phase boundary. A machine asks for the vapor only, so it needs no search. The drum does need one. If it ends there, the hour is refused and not filled in.

## Open questions, owner rulings and risks
- `forl-flowsheet` is held to 15,000 lines by plan and 17,250 by ceiling, and is above its share for M1 already.
- The article's hydrogen comes from reformers, a hydrogen plant and a pressure-swing unit, and its purity is not printed. FORL takes pure hydrogen. Work for each mole hangs little on what is mixed in.
- The article may not print the temperature before the machine. Then FORL's 311 K behind coolers stands for it, and that is said in the forecast.
- "Motor bhp required" may include the maker's safety factor. FORL uses the factor as the article prints it, and tells the misses without it.
- The maker's powers are a design, not a meter's reading. A pass shows that FORL calculates like a maker, and the article's tests confirm flows, not powers.
- The ratio of pressures for the gas oil hydrotreater's loop is a copy of a machine whose unit the article does not name.

## Definition of done
All criteria are ticked with evidence in `evidence/RC-33.74/NOTES.md`, the whole suite passes on the commit that is pushed, and the website session knows the names of the new rows.

## Provenance
Written on 25 December 2026 for the owner's request of 22 December, after RC-33.73. Sources: Oil & Gas Journal article 17220346, US Department of Energy MYRD&D plan 2015 chapter 3.2, US patent 10,724,793, Gresh and Kumar (H2 Tech, April 2023), Sun and others 2023 (Processes 11, 2140), NASA TN D-6729.
