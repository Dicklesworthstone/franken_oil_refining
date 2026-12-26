# RC-33.79 · A tower that draws its own air: the water that two great towers at Opole lost in two years, foretold from the weather and the power
> Phase M1 · Reality check 2026-12-22 · Owner crate forl-flowsheet · Priority P1

## Purpose and value
The owner asked on 22 December 2026 for a twin with real physics and real data, and for no older versions that linger. Since RC-33.78 a cooling tower takes the heat of FORL's refinery and needs 436 to 510 tonnes of new water an hour, most of it for what evaporates. How much evaporates has been held against designers' rules of thumb and a pilot plant only, never against a great tower. The rules of thumb know no weather, but physics says that a cold day costs much less water than a hot one, because cold air takes more of the heat without vapor. Two towers of the power plant in Opole, Poland, measured their lost water for two years, by weather and by load. This bead foretells it. For that FORL gets a tower without a fan: the warm damp air inside is lighter than the air outside, and the chimney's height turns that into a flow.

## Background and governing rules
- **What FORL has.** Poppe's equations for water, heat and vapor in a fill, with the law of Almería's pilot fill (RC-33.34, RC-33.35, level 2). There a fan sets the flow of the air. Air and water have FrankenSim's records.
- **The judge.** "Water Losses in the Condenser Cooling System at the 905 MWe Power Unit", Energies 2022, 15, 5969 (CC BY 4.0). Its last table prints twelve classes, three air temperatures by four classes of wind, with means of the air's temperature, the power of both units together, the lost water of both towers together, the temperature of the cooled water, and the loss for each unit of power. The loss is worked out from flow meters for make-up and let-out water and from the basins' levels, without starts and stops. The washer for flue gas has a meter of its own.
- **Settings in the same paper**, none of them a lost amount of water: the water through a tower, the steam that enters the condenser as a line of the power, that steam's enthalpy, the degrees between steam and cooling water, the shell's effective height and its resistance to air, and the designers' formula for the cooled water.
- FORL builds and tests run only on `rch` workers and `dsr` build hosts, never on GitHub-hosted runners (AGENTS.md §2). Work on `main`; no worktrees or side branches. Never edit another agent's uncommitted files.
- Closing needs the BD-022 evidence triple and a close-time receipt; never close over an open blocker (§72.2 rule 3).

## What is known already
- The paper was read with every digit covered. The covers show how many digits a number has. Power has three digits before the point in one cold and one mild class and four in the others. The loss has three digits in three cold classes and one mild one and four in the others. So in at least two cold classes less than one tonne is lost for each megawatt-hour. With an invented heat of 0.95 J for each joule of power, FORL's trial gives about 0.9 there and the rule of thumb about 1.2. **That the rule of thumb is too high in the cold is therefore known before this rule**, and beating it is told and not judged. The paper's words add that wind raises the loss, so the calm cold class most likely lies below one tonne too, and FORL can hardly come out more than 10 in 100 too low there. Too high is open.
- In words the paper says: the loss for each megawatt-hour grows with the wind, except in one class at two temperatures; calm hours are mostly night hours with less power; the authors subtract evaporation by a simple balance of their own and call the rest drift.
- A trial with invented sizes on 26 December 2026 shows that the tower settles, that for the same cooling it draws 57 to 77 in 100 more air at 0 °C than at 30 °C, and that 232 to 265 kg evaporate for each gigajoule at 0 °C and 353 to 369 at 30 °C. At small load the loss for each gigajoule moves more with the weather than at full load: from 0 to 30 °C it grows 1.34 times when the water cools by 10 K and 1.60 times when it cools by 4 K. The rule of thumb says 344 or 345 in any weather.
- **What the loss can judge.** In a trial an invented tower with a fill of exponent 0.5, and then of 0.95, made the designers' table, and FORL's fill of exponent 0.7607 was set on it. The area moved by up to 4 in 100, the number by up to 12, the cooled water by at most 0.44 K, and the lost water by at most 0.21 in 100. So the loss judges how a tower's heat splits into vapor and warm air, and the heat of the condenser. It hardly judges the fill.
- One web search for the towers' size named a height of 185 m for a cooling tower of this plant. Neither this paper nor the authors' earlier one (Energies 2021, 14, 6412) prints the shell's area.

## Scope
In: a tower that draws its own air, in FORL's library; its area and the number of its fill, set on the designers' formula; the twelve classes foretold; the judgments.
Out: wind, the washed flue gas that one of the towers carries, ice, other towers, and a change of the refinery's own tower, which keeps its fans. They are named in the documents as missing.

## Design and contracts
1. **Draught.** Effective height × gravity × (density of the air outside − density of the air above the fill) equals half of the resistance × the mean density × the square of the air's speed through the shell's area. Height and resistance come from the paper's formulas, which need the area and the water. The resistance grows with the water for each square meter, and its formula names no unit. The paper gives its water in tonnes an hour everywhere, so tonnes an hour for each square meter are used. What kilograms a second would change is told. The mean density is the mean of the two, and the speed is the moist air's flow at the inlet over that density and the area. Air is an ideal mixture. Mist that it carries above the fill counts with its weight and without a volume. Nothing else holds the air up or pushes it: no wind, no flue gas.
2. **Fill.** Poppe's equations as in RC-33.34. The transfer number is a number × (air over water) to the power 0.7607, the exponent of Almería's fill.
3. **Two unknowns, set on the designers.** Area and number are found by least squares on the designers' formula for the cooled water, over a grid inside its printed range: air of 5, 10, 20 and 30 °C, humidity of 50, 70 and 90 in 100, cooling by the least of the printed range, by 8 K and by 12 K or the most of the range if that is less, and the printed water. The paper says that the formula was made from design calculations of the tower and a standard, so it holds none of the two years' measurements. No measured value of Opole is used. The formula seems to print the square of the humidity twice, and one of the two may be meant as the square of the air's temperature. Both readings are worked out over the grid before any covered column is opened. A reading whose water is somewhere colder than the wet bulb, or does not grow warmer with the air in every step, is out. If both are left, or none, the one is taken that the tower of point 1 and 2 misses less when it is set on it. A dry run with an invented formula showed that the first two tests alone can take the wrong one. Both are told.
4. **Heat of a class.** Each unit carries half of the printed power, which is an assumption. The paper counts only hours in which both units ran above their least power. The steam line gives the steam, its enthalpy formula the heat, the condensate leaves at the steam's temperature, and that lies above the warmed water by the middle of the printed degrees. The heat over the water's flow is the cooling. What service water and pumps add is left out, unless a named line prints it.
5. **Air of a class.** The printed mean temperature, the middle of the printed band of humidity, and the standard pressure at the height of the weather station in Opole by NOAA's list of stations, with the formula of RC-33.34.
6. **Lost water** is what evaporates in both towers, and drift. Drift is 0.00088 in 100 of the water, EPA's factor for natural draft (AP-42, section 13.4, table 13.4-1, rated E, the weakest). It is next to nothing. EPA's factor for induced draft, 0.020, would add about 1.5 in 100 to the loss. The average that the paper quotes from another author's water balance is told only, because a drift found as the small rest of two large flows could decide a judgment alone.

## How it will be judged (written before FORL has any number for Opole; a draft of the code and a trial with invented sizes exist)
Opened after this rule is stamped, as settings, by line of the covered text: 505, 527 to 529, 545, 615, 636 to 643, 649, 679 to 682, 686 to 687, 768 to 776 and the captions 1036 and 1059 to 1060; and of the table only the column of the air's temperature and the column of the power. A class whose cooling lies outside of the designers' printed range is worked out all the same, marked, and counts. Covered until FORL's numbers are stamped: the columns of the loss, of the cooled water and of the loss for each unit of power.
1. **Lost water in calm air, blind.** Over the three classes with the least wind the root mean square of the misses, each in parts of the measured loss, is at most 10 in 100. The rule of thumb and FORL's trial part by 30 in 100 or more in the cold, so 10 tells them from each other.
2. **Lost water in all twelve classes, blind:** at most 15 in 100. FORL has no wind, and the paper says that wind adds to the loss.
3. **Slope, blind.** The loss for each unit of power in the warm calm class over that in the cold calm class is within 10 in 100 of the measured ratio. A common error of the heat falls out of this ratio; the load of each class does not, and FORL uses each class's own power.
4. **Cooled water, blind.** Over the twelve classes the root mean square of the misses is at most 2.0 K. The designers' formula's own miss stands beside it, because a tower set on that formula owes it most of its success, and the documents say so.
5. **Better than the authors' balance**, a strong rival: air that leaves saturated at the mean of the warm and the cooled water, with the same heat, the same air and the same drift. It is worked out twice, with FORL's cooled water and, once opened, with the measured one, which its authors use. Compared over the twelve classes by what is left of the misses when each has lost its own mean, because a common error of the heat of 6 in 100 would otherwise decide. FORL has to beat the better of the two. The plain comparison is told beside it.
6. **Books:** water, dry air and heat close to one part in 10⁹ in every class, and draught equals resistance to one part in 10⁶.
7. **Second calculation** in Python without FORL's code: area and number within 1 in 10³, every flow and loss within 1 in 10³, temperatures within 0.01 K.
8. **Nothing else moves:** the day file stays the same to its last digit.
- **Told, not judged:** the rule of thumb of 0.8 in 100 for each 10 °F; the designers' formula beside FORL's cooled water; the loss with no drift; the mean miss with its sign for each class of wind, where FORL without wind should fall behind more and more; the loss and the cooled water at both ends of what area and number can move together; what changes if one unit carries 40 and the other 60 in 100 of the power; what the bands of temperature and humidity change; the mean loss that the earlier paper prints for one unit; and each class's miss.
- **What follows.** A new row "Cooling tower that draws its own air" stands at level 3 if all judgments hold, and at level 2 if only 4 or 5 fails. If 1, 2 or 3 fails, it stands at level 1. The row "Cooling tower" keeps its level.

## Inputs and dependencies
- RC-33.34 and RC-33.35 (tower and fill), RC-33.78 (the refinery's tower and its lost water).

## Outputs and downstream consumers
- a module in `crates/forl-flowsheet/src/`, a test, a reference script in `scripts/plant/`, an e2e script, new rows in `tests/fixtures/plant/`, `docs/twin.md`, `docs/delivery/bridge_plan.md`, evidence in `evidence/RC-33.79/`
- The refinery's lost water in cold and warm weather gets a judge, or the documents say that it has none.

## Acceptance Criteria
- [ ] Judgments 1 to 8 are carried out as written, and a failure is reported as a failure.
- [ ] FORL's losses and temperatures for the twelve classes are stamped before any of the covered columns is read.
- [ ] Every number in the library has its source or is called invented or fitted, and every figure used stands in the figures' table with its page.
- [ ] The documents say what is still missing: wind, flue gas in the tower, and the refinery's own weather over a year.

## Gates, statistics and kill criteria
None. This bead holds no §66 gate key and decides no kill. It never asserts a current qualification.

## Test plan
### Unit and property tests
- `cargo test --locked -p forl-flowsheet --test draught`: the judgments, the books of a class, more air on a colder day, no air without heat, and a tower out of its range.
### End-to-end scripts
- `scripts/e2e/rc_33_draught.sh OUT`: the test, the second calculation, and planted faults that both must find.
### Logging and evidence
- `log.jsonl` with `ts`, `step`, `check`, `ok`, `seconds` and what was counted; rule and forecast beside their stamps; the log of what was opened when.

## Failure modes, refusals and edge cases
- Air outside as light as the air above the fill: no draught, refused (106), never a flow that runs backwards.
- Water that comes no warmer than the air's wet bulb: refused, as in RC-33.34.
- Air whose wet bulb lies below 0.01 °C: FORL's record of liquid water ends there. The wet bulb only bounds the search for the cooled water, so the search then begins at 0.01 °C. Air that is itself colder is refused (106). The covered table shows no minus sign, so no judged class is.
- Flows of water or air for which the tower has no law: refused by the fill's own range (106). For the judged classes the range is set so wide that none is refused, and the documents say which lie outside of the designers'.

## Open questions, owner rulings and risks
- Risk: Almería's exponent belongs to another fill. Area and number can hide that at the designers' states and fail elsewhere.
- Risk: area and number may not be told apart by the designers' formula. If so, the documents say how far they can move together and what that does to the loss.
- Risk: the heat for each unit of power comes from formulas for clean operation. The paper itself says that they can be several in 100 off.
- Risk: drift. EPA's factor rests on few old measurements. A much larger one would show as a miss that is the same in every weather.

## Definition of done
All four criteria met on one commit, evidence recorded on it, the bead closed by the close procedure, README's status block made again.

## Provenance
The paper was found on 26 December 2026 in a catalogue of open papers, by its title. The website session read the rule before its stamp and found the class that could be refused, the drift that could decide alone and the rival that the heat could favor. The owner asked for a twin "with truly real physics" and "with REAL data from REAL sources" (RC-33).
