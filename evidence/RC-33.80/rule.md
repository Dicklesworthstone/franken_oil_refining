# RC-33.80 · The condenser of a real power plant: new tubes at Humboldt Bay and five loads of a Polish unit, foretold with nothing fitted to them
> Phase M1 · Reality check 2026-12-22 · Owner crate forl-flowsheet · Priority P1

## Purpose and value
The owner asked on 22 December 2026 for a twin with real physics and real data, and for no older versions that linger. The refinery's steam turbine ends in a condenser. How warm its cooling water is decides how much power the turbine gives, and with it how much electricity the refinery has to buy on a hot day. FORL has a condenser, but it stands at level 0: at a pilot plant in Almería a forecast without anything fitted missed the water's outlet by 2.56 K where 0.5 K was allowed, because the real one passed half the heat (RC-33.36). The documents ask for another measured condenser. This bead brings two from real power plants. One tests the law for clean tubes, the other a law for a condenser in service.

## Background and governing rules
- **What FORL has.** Nusselt's film on a horizontal tube, a factor for the tubes above it that Eissenberg measured in a laboratory (0.6 + 0.42 × rows to the power −1/4), the metal, and Gnielinski's law for the water inside. Water and steam have FrankenSim's records.
- **First judge.** Rabas and Elliott, "Fouling and thermal-performance characteristics of the Humboldt Bay Unit 2 power-plant condenser", Argonne National Laboratory 1993 (OSTI 10173551, a paper of the US Department of Energy). Sixteen tubes of a power plant's condenser carried their own flow meters and thermometers, four at each of four places in both passes. Eight of them were new: four with distilled water and four with the plant's own. One table prints the first run: the steam's temperature, and for every tube its flow and three temperatures.
- **Second judge.** Laskowski and others, "Determining steam condensation pressure in a power plant condenser in off-design conditions", Archives of Thermodynamics 2021. Five guarantee measurements of a whole condenser at different loads. Its tubes, passes and rated state stand in another paper of the group, Entropy 2016, 18, 444 (CC BY 4.0). Sponge balls kept the tubes clean, and the paper says that the removal of air worked.
- **The law for service.** Rabas, "Heat exchanger performance calculations for enhanced-tube condenser applications", Argonne 1992 (OSTI 10156819), prints what is left of Nusselt's film in twelve condensers of the Tennessee Valley Authority. The factors come from field data taken shortly after cleaning.
- FORL builds and tests run only on `rch` workers and `dsr` build hosts, never on GitHub-hosted runners (AGENTS.md §2). Work on `main`; no worktrees or side branches. Never edit another agent's uncommitted files.
- Closing needs the BD-022 evidence triple and a close-time receipt; never close over an open blocker (§72.2 rule 3).

## What is known already
All five texts were read with every digit covered. The words and the number of digits tell this much:
- **Humboldt Bay.** The new tubes with distilled water did better than the standard of the Heat Exchange Institute at all four places. Group A, at the outer edge of the bundle in both passes, did best and group D, beside the air cooler, worst, and the second pass better than the first. In the first pass group A lies at the very bottom, where FORL's law of rows gives it the least. So the order of the places already speaks against that law, and only the size of its error is open. After some days they fell and then stayed. All eight new tubes leave at 100 °F or more, as do the two old ones at the first place, and the other six old ones leave below it. None is at 100 °F when it turns. So FORL could see a miss as soon as it has its own outlets. Nothing in this rule, in the laws or in their settings changes after the settings are opened, not even then. The steam's temperature comes from the mean of six pressure gauges, four below the tubes and two above.
- **The twelve condensers.** Their factors lie below Kern's correction, a small negative power of the number of rows. Its exponent is covered; from memory it is −1/6. The report counts more than ten thousand tubes to a condenser. In two round bundles that would be 60 rows or more on average, and Kern's correction 0.5 or less. **So the factor for service will most likely come out below 0.5, where FORL's from the laboratory gives 0.75.** That the two laws differ is known, and so is the direction.
- **The Polish unit.** The authors' own formula, which is set on a reference state of the same condenser, misses the pressure by less than 10 in 100 at all five loads. In three measurements the water comes in below 10 °C. The steam's pressure is printed with one decimal of a kPa in the first table and with two in the second. Neither paper says where in the condenser it was measured, and the authors call it less certain than the water's temperatures.
- **What a judge of the steam's temperature can tell.** In a trial with invented sizes (two times 6,000 tubes in a pass, 30 by 28 mm, 9 m, water at 5 and 20 °C, half and full load) a factor of 0.75 instead of 0.5 moves the steam by only 0.3 to 0.8 K. So no limit on the steam alone can tell a good law from a bad one, and 0.1 kPa on the gauge is worth 0.4 to 0.8 K by itself. The coefficient can: on one invented tube the same two factors part it by 26 to 28 in 100, and the website session found 26 to 29 on a condenser of its own invention. It cannot tell 0.6 from 0.5 (12 to 13 in 100).
- FORL has no number for either plant yet.

## Scope
In: a factor for the bundle that the caller names, from the laboratory or from condensers in service; the steam's temperature at which a condenser takes a given heat; both judgments; the twelve factors as sourced figures.
Out: the refinery's own condenser and the weather of a year (the next bead), dirt that grows with time, air in the steam, the steam's speed between the tubes, and tubes with grooves. The documents name them as missing.

## Design and contracts
1. **The factor.** `Condenser` gets its factor from the caller instead of a number of rows. Two are offered: the laboratory's law with its rows, and the constant `IN_SERVICE`. The old field goes away in the same commit, so that no second way lingers.
2. **`IN_SERVICE`** is the arithmetic mean of four numbers, one for each design that the report itself names: Gallatin's first pair of units, Gallatin's second pair, Shawnee and Kingston. Each is the arithmetic mean of all factors printed for plain tubes of that design, of any metal. The factors for grooved tubes are not used.
3. **New tubes at Humboldt Bay.** The laboratory's law. Figure 2 shows the south one of two halves as a rectangle, with the steam from above and with a place of its own for each group in each pass. The rows above a tube are the depth of its group's middle below the rectangle's upper edge over the mean distance between tubes. That distance is the root of the rectangle's whole area, lanes and air cooler included, over the tubes in it. The tubes in it are half of the printed surface over the surface of one tube of the printed length. All four tubes of a group get the same rows, and each pass gets its own. The steam's temperature is the one that heads the table of the first run (line 532). Length and diameters are the printed ones, but if the tube area printed above that table lies up to 5 in 100 below length × circumference, it is taken as the surface of a pass, and the length follows from it. A gallon of distilled water weighs what FORL's water weighs at the inlet. The water's pressure is not printed and is taken as 2 bar, which hardly matters to a liquid. Admiralty brass conducts as the Copper Development Association prints it for C44300. Each pass is worked out from the temperature with which its water really enters it: the second pass starts at FORL's own turning temperature and not at the measured one.
4. **The plant's own water** is sea water. FORL knows only pure water. For those four tubes it gets the flow of pure water that takes up as much heat for each kelvin: gallons × printed density of salt water × its printed heat, over the printed heat of fresh water. The measured coefficient is worked out with the printed density and heat of salt water.
5. **The coefficient** of a pass is the water's flow × its heat × the logarithm of (steam − inlet) over (steam − outlet), over the tube's outer surface. It is worked out in the same way from FORL's temperatures and from the measured ones. The measured second pass starts at the measured turning temperature.
6. **The Polish condenser.** The factor for service at all tubes. Tubes, diameters, length, passes and water pressure as printed. If the printed surface equals number × length × circumference, a pass has the number over the passes. No metal was found in the covered words. If one of the two papers names it after all, that one is taken with a published conductivity, else admiralty brass. The heat is the measured flow of steam at the condenser times a fixed heat for each kilogram: rated water flow × its heat × the rated rise, over the rated flow of condensed steam. Both papers mean the steam that enters the condenser. If the first paper's largest flow is more than 1.3 times the second's rated flow or less than 0.7 times, they mean different things, and point 7 applies. The condensate leaves at the steam's temperature.
7. **If the two Polish papers print different powers for their unit,** or if none of the two condensers in the second paper has the power of the first, they are no judge of each other. Judgments 4 to 7 are then void, and the bead says so.
8. No dirt anywhere: the new tubes have none, and the factor for service was measured shortly after cleaning.

## How it will be judged (written before FORL has any number for either plant)
Opened after this rule is stamped, as settings, by line of the covered texts. `t81_humboldt`: 145, 177 to 184 (what the instruments can do), 197, 261 to 262, 401, 407, 497 to 506, 532 to 538 (the steam's temperature, density and heat of both waters, the tube's area), and of the table in lines 541 to 567 only the columns tube, flow and inlet. `t81_spiral`: 217 to 243. `t81_calc`: 247, 438 to 442, and its table of factors, lines 480 to 520, from the picture of the page. `t81_entropy`: 284 to 285, 431 to 530, 797 to 798. `t81_pan`: 461, 576, 638 to 640, and of the table in lines 478 to 500 only the rows power, steam flow, water flow and inlet. Covered until FORL's numbers are stamped: every other temperature and pressure of both plants, all coefficients, cleanliness and bundle factors of Humboldt Bay, and the whole second table of the Polish paper.
1. **New tubes with distilled water, blind.** Over the eight coefficients (four places, two passes) the root mean square of the misses, each in parts of the measured one, is at most 10 in 100. FORL's law knows no air, so the same number without the place beside the air cooler (D) is told with it.
2. **New tubes with the plant's water, blind:** the same over their eight coefficients, at most 10 in 100.
3. **Better than two rivals:** over the four places with distilled water, FORL's mean coefficient of both passes misses by less than the standard of the Heat Exchange Institute as the authors worked it out (the measured coefficient over their cleanliness factor). This half is nearly decided once the settings are open: the measured tubes beat the standard everywhere, so FORL has lost if it comes out below the standard, and wins above it unless it overshoots by twice the gap. And over all sixteen passes FORL misses by less than the middle of a handbook's range, 2,750 W/(m²·K), which did better than FORL in Almería. That is a weak rival here, because it is meant for tubes in service.
4. **The whole condenser's coefficient, blind.** Over the five loads at most 15 in 100. It is worked out as in point 5 of the design, over the whole surface, once from FORL's own state and once from the measured one, where the steam's temperature is the one that belongs to the measured pressure of the second table.
5. **What the refinery needs, blind.** Over the five loads the steam's pressure misses by at most 0.2 kPa as a root mean square. At the refinery's 5 kPa that is less than 1 in 100 of the work that its turbine's condensing part gives. FORL's temperature becomes a pressure through FrankenSim's saturation line. Measured is the pressure of the second table, with its two decimals.
6. **The new law beats the old:** in judgment 4 the factor for service misses by less than the laboratory's factor with the rows of a round bundle, as RC-33.36 counted them for Almería.
7. **Against the authors' formula,** a strong rival that knows a reference state of the same condenser: FORL's pressure misses by less, as a root mean square over the five loads. This decides only between the levels 2 and 3.
8. **Books:** the heat that the water takes and the heat that the steam gives agree to one part in 10⁹ in every state.
9. **Second calculation** in Python without FORL's code and with another set of equations for water: every temperature within 0.01 K, every coefficient within 2 in 1,000.
10. **Nothing else moves:** the day file stays the same to its last digit, and Almería's forecast of RC-33.36 comes out as it was posted.
- **Told, not judged:** the water's outlet of the Polish condenser, which says something about the heat for each kilogram and nothing about FORL's law; the steam's pressure if the condenser takes the heat that the water really took (measured flow × heat × measured rise); the printed temperature of the steam beside the one that belongs to its printed pressure; what 0.05 kPa on the gauge does to each measured coefficient; the sign of each mean miss; the old tubes and the dirt that their miss would mean; the new tubes with the factor for service, and with no factor; the Polish condenser with a metal of 45 W/(m·K), with each design's own factor, and with a minimum of dirt; how the coefficients fall into the order that the paper describes; and what the factor for service makes of Almería's 54 points, which are no blind test any more.
- **What follows.** The row "Steam condenser" goes to level 3 if judgments 1 and 4 to 7 hold, to level 2 if 4, 5 and 6 hold, and to level 1 if 1 or 4 holds. Otherwise it stays at level 0. Five loads of one condenser are one plant: the judgments 4 to 7 share one miss and are no four witnesses. Whatever level comes out, the documents say so.

## Inputs and dependencies
- RC-33.36 (condenser and its judge in Almería).

## Outputs and downstream consumers
- `crates/forl-flowsheet/src/condenser.rs`, a test, a reference script in `scripts/plant/`, an e2e script, new rows in `tests/fixtures/plant/`, `docs/twin.md`, `docs/delivery/bridge_plan.md`, evidence in `evidence/RC-33.80/`
- The next bead: the refinery's own condenser, which follows the weather through the cooling tower.

## Acceptance Criteria
- [ ] Judgments 1 to 10 are carried out as written, and a failure is reported as a failure.
- [ ] FORL's temperatures and coefficients for both plants are stamped before any covered temperature or pressure is read.
- [ ] Every number in the library has its source or is called invented or fitted, and every figure used stands in the figures' table with its page.
- [ ] The number of rows is gone from `Condenser`, and the documents say what is still missing: dirt over time, air, the steam's speed, and the refinery's own condenser.

## Gates, statistics and kill criteria
None. This bead holds no §66 gate key and decides no kill. It never asserts a current qualification.

## Test plan
### Unit and property tests
- `cargo test --locked -p forl-flowsheet --test condenser_service`: the judgments, the books, a steam temperature that rises with the heat and with the water's inlet, and refusals.
### End-to-end scripts
- `scripts/e2e/rc_33_condenser_service.sh OUT`: the test, the second calculation, and planted faults that both must find.
### Logging and evidence
- `log.jsonl` with `ts`, `step`, `check`, `ok`, `seconds` and what was counted; rule and forecast beside their stamps; the log of what was opened when.

## Failure modes, refusals and edge cases
- A factor that is not above zero, or no water: refused (110).
- No heat to take: the steam would be as cold as the water. Refused by name, never an endless search.
- A heat so large that the steam would leave the range of the tubes' laws: refused by the law's own range (106).
- Water in the tubes so slow that Gnielinski's law ends: refused (106), as before.

## Open questions, owner rulings and risks
- Risk: a new tube may condense in drops at first, which passes more heat than a film. The Humboldt paper itself suspects that. FORL would then come out too low, and the documents would say so without calling it proved.
- Risk: the factor for service rests on one owner's condensers from one report, and it hides air, oxide and the steam's speed in one number.
- Risk: the pressure in a condenser is hard to measure. The Polish authors say so themselves. At 2 to 4 kPa an error of 0.1 kPa is 0.8 to 0.4 K.
- Risk: the rows are read off a drawing. Between 20 and 40 rows the laboratory's factor changes by about 4 in 100, and the coefficient by less.

## Definition of done
All four criteria met on one commit, evidence recorded on it, the bead closed by the close procedure, README's status block made again.

## Provenance
The website session read the rule before its stamp. It found that the steam's temperature at Humboldt Bay was not named among the settings, that the water's outlet judges no law, that the old limit was as fine as the gauge, and five choices that still stood open. The three American reports were found on 26 December 2026 in OSTI's catalogue by their titles, the two Polish papers in OpenAlex by theirs. The owner asked for a twin "with truly real physics" and "with REAL data from REAL sources" (RC-33).
