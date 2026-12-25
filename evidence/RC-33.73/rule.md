# RC-33.73 · FORL's steam turns a turbine before it heats: the power of four real machines, foretold before it is read
> Phase M1 · Reality check 2026-12-22 · Owner crate forl-flowsheet · Priority P1

## Purpose and value
The owner asked on 22 December 2026 for a twin with real physics and real data, and for no older versions that linger. With RC-33.72 FORL's refinery makes more steam from its own gas than its columns need, and the documents say that this steam "is left". A real refinery sends its steam through turbines first: some leaves them at a middle and a low pressure and heats the columns, and the rest goes on to a condenser. This bead builds that turbine, foretells the power of four real machines, two in a refinery and two in a sugar mill, and only then opens what they give.

## Background and governing rules
- **What FORL has.** In the usual hour 206.1 t/h of steam are made at 39.5 bar and 370 °C, 34.6 are fed to units, 86.9 condense in seven reboilers and 84.6 are left (RC-33.72). All of it comes straight from the boilers' pressure. The gas turbine of RC-33.39 makes electricity, but it stands alone and burns no gas of this refinery.
- **The physics.** What steam can give at most is its fall in enthalpy at constant entropy. FrankenSim's IAPWS-IF97 has both. Where steam gets wet, pressure and temperature stand still and the enthalpy changes by the temperature times the entropy, so no further law is needed.
- **The law for what a machine gives of it.** Sun and Smith (2014, Chemical Engineering Transactions 39) print a line of power over flow with eight coefficients for each of four classes: back-pressure and condensing, small and large. They compared it with 70 back-pressure turbines of 1 to 35 MW and 104 condensing ones of 8 to 60 MW, at 40 to 100% load, and name mean errors of 2.2 and 2.1%. A turbine with taps they take as several turbines in a row.
- **What was calculated before this rule.** The paper does not name the unit of its pressures. With bar its Table 1 gives 9.41, 12.88 and 8.70 MW for the three turbines of its Table 3 at full load, with MPa 9.97, 13.06 and 9.19. Its Table 4 prints 9.05, 11.80 and 7.94 for the same model, and the machines gave 8.99, 11.88 and 8.01. So bar comes nearer and is taken, and **the paper does not return its own table** at full load: FORL's use of it lies 4 to 10 in 100 above. Part load would close the gap, but no greatest flow is printed.
- **The rival.** One number for all machines and loads: those three turbines gave 74.2, 75.5 and 72.0% of the ideal power, 73.9% in the mean.
- **How a refinery lays out its steam.** At Taranto (Enipower's power plant beside Eni's refinery, technical report for the permit, revision 1, June 2008, document 247763) steam goes round at three pressures. The high one feeds the turbines and the compressors for recycle gas. The middle one drives smaller machines and the ejectors of the vacuum columns. The low one strips and feeds the reboilers. Three turbines have a tap at the middle pressure and a condenser, one gives all its steam off at the middle pressure. A model refinery by Amec Foster Wheeler (ReCAP) has one kind of turbine with taps at the middle and the low pressure and a condenser.
- **Judges, every digit covered.** Taranto's file prints for both kinds of machine the pressure and temperature of the steam, the greatest flows in, at the tap and at the end, the pressures there and the nominal power. A sugar mill in the north-east of Brazil (Cavalcanti and others 2020, PMC7375969) with "real operation data collected in situ" has a back-pressure turbine far below its nominal power and a condensing one. Both generators' powers stand among what was measured, and a table prints flow, temperature and pressure of each stream.
- **What is known already and judges nothing.** A search's summary named the pressures and temperatures of two taps in a newer project for Taranto: 14.3 bar and 327 °C, 4.0 bar and 240 °C, both above the atmosphere. The count of digits says that Taranto's machine without a condenser gives less than 10 MW and the others 10 to 99, that the mill's back-pressure turbine gives less than 10 MW of a nominal 10 to 99, and its condensing one 10 to 99. No power and no efficiency of the four was read or leaked.
- **Left covered for later:** a small turbine in a beverage plant with more than ten thousand metered points (Vescovi and others 2021), and a year's record of a park of turbines (Energies 19(3) 589).
- FORL builds and tests run only on `rch` workers and `dsr` build hosts, never on GitHub-hosted runners (AGENTS.md §2). Work on `main`; no worktrees or side branches. Never edit another agent's uncommitted files.
- Closing needs the BD-022 evidence triple and a close-time receipt; never close over an open blocker (§72.2 rule 3).

## Scope
Entropy and the ideal expansion of steam in the thermo bridge; the turbine's law; one turbine with two taps and a condenser in FORL's refinery; three steam mains and who takes steam from which; power, hour by hour, in the day file. Not here: what FORL's pumps, compressors and blowers need, turbines that drive such machines, the condenser's size, pipes, start and stop, wear, erosion by drops.

## Design and contracts
1. **Bridge.** Entropy of steam, steam behind an ideal fall to a lower pressure, and steam of a given enthalpy at a pressure, each with its temperature and the share that is not water. A state outside IF97's regions is refused.
2. **Law.** `W = b (1 + a) dH m - a b dH m_max`, with a and b linear in the pressure before, the pressure behind and their product, in bar. `W` is shaft power, and so is every power of FORL's own turbine. A nominal power that a file gives for a turbine counts as shaft power too. A part of a turbine that ends in a main takes the coefficients for back-pressure turbines, one that ends in a condenser those for condensing ones. The coefficients for small machines hold as long as the greatest power that they give stays below the paper's border (5 and 20 MW), else those for large ones. Where the line falls below nothing the turbine gives nothing.
3. **Steam behind the turbine** has the enthalpy before it less the power given. The paper's efficiency holds the friction of the bearings too, so the steam comes out a little colder here than from a real machine. That is told.
4. **FORL's mains.** The high one is the steam of FORL's boilers, as before (39.5 bar, 370 °C). Pressures of the middle and the low one, and of the condenser, come from Taranto's file, opened after this rule is stamped. Their temperatures follow from the turbine.
5. **Who takes which steam.** The steam reformer takes the high one, since it works above the middle pressure. What strips takes the low one, as at Taranto: crude tower, vacuum tower, cracker. A reboiler takes the lowest main in which steam condenses at least 15 K above it, the distance of RC-33.70, through a valve. The two towers and the steam reformer keep the temperatures that their sources print for their steam (340, 382 and 500 °C). The low main will be colder, so a real plant heats this steam in a furnace on its way. That heat is calculated and told, and no fire pays for it here.
6. **The turbine.** All steam that no unit takes at the high pressure goes in. Its first part ends at the middle main, its second at the low main, its third in the condenser. Each part is as large as its flow in the usual hour, so it runs at full load there. Since the steam behind a part depends on its power and the reboilers' need depends on that steam, the hour is solved in turns until no flow moves by more than one part in 10¹².
7. **The older account goes.** The rows of RC-33.70 for the steam that reboilers take get their new numbers under their old names, `STEAM left_over` becomes the steam that goes to the condenser, and the mains and the turbine get rows of their own. No second account stands beside it.

## How it will be judged (written before the unit exists)
Opened after this rule is stamped, as settings: for Taranto's two kinds of machine all that is named above but the nominal power; the pressures of its three mains; for the mill the steam before both turbines (flow, temperature, pressure), the pressures behind them, the nominal power of the back-pressure turbine and the generators' efficiency. Covered until FORL's four powers are stamped: every power that a machine gives, every efficiency of a turbine, the temperature behind the mill's back-pressure turbine, and all exergy.
1. **Two machines of a refinery, blind.** FORL foretells the nominal power of Taranto's machine without a condenser at its greatest flow. For the machine with a tap it foretells the most power that the three greatest flows allow: the condenser takes its greatest flow, the tap the rest. The root mean square of the two misses is at most 10 in 100.
2. **Two metered machines, blind.** FORL foretells the electric power of the mill's two generators. The back-pressure turbine's greatest flow follows from its nominal power by the law itself. For the condensing one no nominal power is named, so it counts as fully loaded. The root mean square of the two misses is at most 10 in 100.
3. **Better than the rival.** Over the four powers the root mean square of FORL's misses is smaller than that of 73.9% for all.
4. **Books:** in each of the 24 hours the enthalpy of the steam that enters the turbine equals its power and the enthalpy of what leaves, to one part in 10⁹; every kilogram that is made is fed, condensed in a reboiler or sent to the condenser; and no part gives more than its ideal fall.
5. **Second calculation** in Python without FORL's code, with IF97 typed in again: every power, flow and heat within 1 in 10⁴, every temperature within 0.01 K, for the four machines and the 24 hours.
6. **Nothing else moves:** every number of the older day file whose object still stands has the same digits, but for the steam of the seven reboilers and `STEAM left_over`.
7. **Time:** the 24 hours take at most a tenth longer than before, one program after the other on the same host.
- **Told, not judged:** the temperature behind the mill's back-pressure turbine beside FORL's; the temperatures of FORL's mains beside Taranto's; the three turbines of the paper; ReCAP's one efficiency for old machines, opened after the forecast, as a second rival; FORL's power for each tonne of crude beside the electricity that Taranto's units used in 2005; the power if all parts were built a quarter larger, and if the steam for the reboilers came straight from the boilers as before.
- **What follows.** If 1 to 5 hold, the turbine stands at level 3. If 5 and one of 1 and 2 hold, at level 2. Else at level 1.

## Inputs and dependencies
- RC-33.70 and RC-33.72 (steam from the refinery's own gas), RC-33.62 (day file).

## Outputs and downstream consumers
- functions in `crates/forl-thermo-bridge/src/water.rs`, a module in `crates/forl-flowsheet/src/`, its part of `examples/own_gas/` and `examples/crude_state.rs`, a test, a second calculation in `scripts/plant/`, an e2e script, new rows in `tests/fixtures/plant/`, `docs/twin.md`, `docs/delivery/bridge_plan.md`, evidence in `evidence/RC-33.73/`
- The website session gets three steam mains and a turbine with pressures, wetness and power.

## Acceptance Criteria
- [ ] Judgments 1 to 7 are carried out as written, and a failure is reported as a failure.
- [ ] FORL's four powers are stamped before any power or efficiency of these machines is read.
- [ ] Every number in the library has its source or is called invented, and every figure used stands in the figures' table with its page.
- [ ] The documents no longer say that the steam is left without use, and say what still is missing: the machines that use the power.

## Gates, statistics and kill criteria
None. This bead holds no §66 gate key and decides no kill. It never asserts a current qualification.

## Test plan
### Unit and property tests
- `cargo test --locked -p forl-thermo-bridge`: entropy against the release's own check values, an expansion that crosses into wet steam without a jump, and what is refused.
- `cargo test --locked -p forl-flowsheet --test steam_turbine`: the judgments, the law's arithmetic, and what the turbine refuses.
### End-to-end scripts
- `scripts/e2e/rc_33_steam_turbine.sh` runs the test, the second calculation, the day file with its checker and the checker's planted faults.
### Logging and evidence
- One JSON line per check with `ts`, `check`, `ok` and what was counted.

## Failure modes, refusals and edge cases
- A pressure behind the turbine above the one before it, steam that is wet at the inlet, a reboiler too hot for the high main, more steam asked for than is made, and a state outside IF97 are refused with a code that forl-flowsheet or the bridge may raise.
- Steam that is just saturated lies on the line between two of IF97's regions. The expansion must work from there and must not jump where the steam gets wet.

## Open questions, owner rulings and risks
- `forl-flowsheet` is held to 15,000 lines by plan and 17,250 by ceiling, and is above its share for M1 already.
- A nominal power may be the generator's and not what the greatest flow gives. Then judgment 1 misses for a reason that lies outside the law. That is said before the numbers are read.
- The mill's authors close their balances by calculation, so a flow of theirs may follow from the power. The figures' table names the kind of each number. If the text shows that a power was calculated from an assumed efficiency, judgment 2 counts as not carried out.
- The low main and the condenser lie at the edge of what the paper's turbines cover. The paper prints no range of pressures.
- Taranto prints some pressures in technical atmospheres above the surrounding air ("ate"). They are read so, with 1 kg/cm² = 98,066.5 Pa and the air at 101,325 Pa.

## Definition of done
All criteria are ticked with evidence in `evidence/RC-33.73/NOTES.md`, the whole suite passes on the commit that is pushed, and the website session knows the names of the new rows.

## Provenance
Written on 25 December 2026 for the owner's request of 22 December, after RC-33.72. Sources: Sun and Smith 2014 (doi 10.3303/CET1439234), Enipower's power plant at Taranto (va.mite.gov.it, document 247763), Cavalcanti and others 2020 (PMC7375969), ReCAP report BD0839A-PR-0000-RE-001, IAPWS R7-97(2012).
