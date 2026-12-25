# RC-33.69 · FORL's gas plant against a second real one: Bío Bío in Chile, as designed and on a day of operation
> Phase M1 · Reality check 2026-12-22 · Owner crate forl-flowsheet · Priority P1

## Purpose and value
The owner asked on 22 December 2026 for a twin with real physics and real data, and for no older versions that linger. FORL's refinery has a gas plant since RC-33.68, but only one real plant has judged its columns, and there the temperatures were 24 K off (RC-33.67). The values of that plant were industrial by the authors' word only. This bead holds the same columns against a second plant whose instruments and laboratory are named one by one: ENAP's refinery at Bío Bío. It prints what its designer foresaw and what was measured on a day of 2025. If FORL's columns hold there, the row "Gas plant" may rise. If they miss, it shows whether the miss of 24 K belongs to the columns or to the first paper.

## Background and governing rules
- **The judge.** Bárbara Beatriz Fariña Peña, engineering thesis, Universidad de Concepción, 2025 ([file](https://repositorio.udec.cl/bitstreams/c0cc4ccb-2c54-489f-8afc-59ff640707d1/download)). It models the gas plant of ENAP Bío Bío in Aspen HYSYS twice: with the basic engineering of UOP, and with a day of operation. A drum, a first absorber with two side coolers, a second absorber washed with cycle oil, a stripper, two debutanizers and two depropanizers.
- **What it prints as measured on the day:** flow, temperature and composition of the fuel gas behind the second absorber; the temperature of the gas between the absorbers; the temperature of the cycle oil that leaves the second absorber; the stripper's feed, top temperature, bottoms and boilup temperature; flows and compositions of the propane and butane products; the gasolines of both debutanizers.
- **What was seen before this rule was stamped.**
  - The whole text was read with every digit covered, tables and annexes included. No picture was looked at; of the figures only the words on their axes were read. How many digits a number has could be seen: the second absorber's number of stages has one digit among the design data and two in the annex of trays.
  - In words it says of the day, against the design: the fuel gas holds more C3 and C4 and less hydrogen sulfide, more nitrogen and carbon dioxide and less carbon monoxide; the first absorber has more liquid for its vapor than designed, the second one less; both the first absorber and the stripper weep; the stripper's bottom is cooler than designed, and ethane and hydrogen sulfide go down with its bottoms; the gasolines hold too much C4. So the direction of these five differences is known to me and is no forecast.
  - It says that the author's own simulation meets the design's flows within a percentage of one digit, and the day's temperatures less well.
- **Its terms.** The author reserves all rights: no part of the thesis may be reproduced. This repository therefore copies no table and no figure. It keeps single numbers with their page, and the feeds only as sums that FORL calculates from the printed streams. `check_figures.py --papers` reads the thesis again where a reader has it.
- The basic engineering is an internal document of ENAP and UOP that the thesis cites. FORL uses what the published thesis prints and nothing else.
- FORL builds and tests run only on `rch` workers and `dsr` build hosts, never on GitHub-hosted runners (AGENTS.md §2). Work on `main`; no worktrees or side branches. Never edit another agent's uncommitted files.
- Closing needs the BD-022 evidence triple and a close-time receipt; never close over an open blocker (§72.2 rule 3).

## Scope
The drum, both absorbers and the stripper of Bío Bío, calculated with the column of `staged.rs`, the substances of `hydrocarbons.rs` and the oil cuts of `petroleum.rs`, as one loop, once on the design's feeds and once on the day's; its figures; a test, a second calculation without FORL's code, a script, documents. Not here: debutanizers and depropanizers (their products' flows are told only as far as the four units fix them), tray hydraulics and weeping, the amine wash, the compressor.

## Design and contracts
1. **Substances.** Those of RC-33.67 with nitrogen, carbon monoxide and carbon dioxide, which `gases.tsv` holds already. Water is left out of every stream, because the equation of state has no water; the thesis's shares are then made to add up to one again. Oxygen and sulfur oxides are left out likewise, and what they are together is told. The one olefin with five carbon atoms is taken as 1-pentene, whichever isomer is printed.
2. **"C6+" is a lump.** In the gas streams and in the LPGs it is hexane. In the gasoline and in the cycle oil it is cut as in RC-33.67, cuts of about 12 K, along the one figure of boiling curves that the thesis has. That figure belongs to the day; for the design the same two curves are used from hexane's boiling point upward, and the thesis's shares below. On the day the gasoline's C4 and lighter are taken as designed and everything above from the curve, beginning at isopentane. The gravity of an oil follows from the design stream's printed mass and volume. Where the molar mass of the cuts together misses the printed one, the miss is told and nothing is fitted.
3. **Stages.** The thesis prints a number of stages for each column among the design data, and tray tables in an annex. If both numbers agree for a column, they are real trays. Then the number of ideal stages is the printed one times the middle of the overall efficiency that Pashikanti's thesis gives for such a column (Virginia Tech, 2011, table of theoretical stages: primary absorber 20 to 30%, primary stripper 40 to 50%, secondary absorber 20 to 25%), rounded to whole stages, and the reboiler is one more. If they do not agree, the design's number is taken as ideal stages. This is settled for each column alone.
4. **One loop for both.** The fresh feeds and the two recycles meet in the drum. Its gas goes up the first absorber (upper and lower tower as one column), the absorber's bottoms go back to the drum. The absorber's gas goes up the second absorber, whose oil leaves the plant. The drum's liquid is heated and goes down the stripper, the stripper's gas goes back to the drum. FORL finds both recycles; the printed ones are answers.
5. **Settings.** Printed for the design and used as printed: the drum's temperature and pressure, the columns' pressures (their mean, if the column takes one only), both washes with flow and temperature, the temperatures behind the two side coolers and the stages between which these stand (with fewer stages: the same part of the height), the stripper's feed temperature, and the temperature of what comes out of its reboiler. FORL's heats of the side coolers, the preheater and the reboiler are told beside the printed ones.
6. **The day.** Its fresh feeds are the thesis's eight, of which one is the water of the caustic washers. Its stripper is set by the day's measured temperature behind the reboiler, which an operator sets. The gasoline that washes the first absorber and the oil that washes the second one follow from the day's ratios of liquid to vapor, from the text or, if that has more digits, from the point of operation in the figure on that ratio. How the author defines the ratio is settled on the design, where both flows are printed: moles of the wash for each mole of the gas that enters, or of the gas that leaves, or of the drum's gas, whichever comes nearest to the design's printed ratio. The gasoline that goes past the first absorber into the drum is what the two debutanizers' measured gasolines, less the C4 that the text says they hold, have more of C5 and heavier than the wash and the feeds bring.
7. **What the day does not print** is taken from the design: the drum's temperature and pressure, the columns' pressures, the temperatures behind the side coolers, of both washes and of the stripper's feed. Each of them is named beside the forecast. If the thesis prints one for the day after all, that one is taken.
8. **Order.** Opened first: the tables of settings; the feeds of the design without the two columns of the recycles; the feeds of the day; the figure of the boiling curves; and from the tables of results only the rows that designs 5 and 6 name as settings, with the recycles' rows in the list of streams left covered. A small program shows the chosen rows and columns and nothing else, and what it showed is kept. The forecast for design and day is calculated, written down and stamped. Only then is the rest opened. Compositions that stand in bar charts are read off the picture, with the picture's scale, and carry the kind "measured, read off a chart".
9. **If the loop cannot be solved** as designs 3 to 7 set it, the setting that fails is named in the forecast, the nearest value that can be reached takes its place, and the judgment says so.

## How it will be judged (written before any digit was uncovered)
1. **Design, seven temperatures:** the first absorber's gas and its bottoms, the liquid into both side coolers, the second absorber's gas and its oil, and the stripper's gas: a root mean square miss of at most 5 K. The rival is a plant without columns, as in RC-33.67: each top as warm as the liquid that enters there, each bottom as warm as the gas that enters there, a side cooler's inlet as warm as the wash. FORL must be nearer.
2. **Design, the two recycles:** in the first absorber's bottoms and in the stripper's gas, C2, C3, C4 (each with its olefins) and hydrogen sulfide, eight flows, each as a part of what the fresh feeds bring of that group: a root mean square miss of at most 10 in 100. The rival is the same loop with one equilibrium stage in place of each column. FORL must be nearer.
3. **The day, fuel gas:** its flow within 5%, and the propane, propylene and C4 in it, in mol%, with a root mean square miss of at most 1.0. Two rivals: a sharp cut, in which nothing above C2 reaches the fuel gas; and a copy of the design, in which of each substance the same part of the fresh feed goes to the fuel gas as designed. FORL must beat both on the three contents.
4. **The day, four temperatures:** the gas between the absorbers, the fuel gas, the oil that leaves the second absorber and the stripper's gas: a root mean square miss of at most 5 K, and nearer than a copy of the design's four.
5. **Second calculation** in Python without FORL's code: every temperature within 0.01 K and every flow within 1 in 10^4.
6. **Books.** Each substance over each unit and over the loop within 1 in 10^8 of what enters, heat over each column within 1 in 10^9.
- **Told, not judged:** each miss alone; the author's HYSYS beside FORL's; the recoveries of C3 and C4 that the thesis gives for the day, because its simulator made them; the heats; the stripper's feed and bottoms on the day; the flows of propane and butane products; ideal stages at the low and at the high end of the efficiencies; either wash 10% smaller and 10% larger; the reboiler 5 K cooler and warmer; no gasoline past the first absorber; every printed interaction coefficient.
- **What follows.** The row "Gas plant" in docs/twin.md becomes level 2 if 3 and 4 hold with their rivals beaten, because a day's instruments weigh more than a designer's numbers; 1 and 2 are told with it, failed or not. Otherwise it stays at level 1. The gas plant in FORL's refinery keeps the settings of RC-33.68 in either case; what this plant teaches about them is told.

## Inputs and dependencies
- RC-33.67 (column, cuts, first judge) and RC-33.68 (the gas plant in FORL's refinery).

## Outputs and downstream consumers
- `crates/forl-flowsheet/tests/gas_plant_bio_bio.rs`, `scripts/plant/bio_bio_reference.py`, `scripts/e2e/rc_33_bio_bio.sh`
- single figures in `tests/fixtures/plant/`, `docs/twin.md`, `docs/delivery/bridge_plan.md`, evidence in `evidence/RC-33.69/`
- The next bead leads FORL's own dry gas to its own heaters. The inner diameters in the thesis's annex stay covered: they can judge the widths of a gas plant's towers later.

## Acceptance Criteria
- [ ] Judgments 1 to 6 are carried out as written, in the order of design 8, and a failure is reported as a failure.
- [ ] Every document says what was seen before the rule was stamped, which rows were opened before the forecast, and which of the day's settings are the design's.
- [ ] The repository holds no table and no figure of the thesis, only single numbers with their page and sums that FORL calculated, and says so.
- [ ] Every number in the library has its source or is called invented.

## Gates, statistics and kill criteria
None. This bead holds no §66 gate key and decides no kill. It never asserts a current qualification.

## Test plan
### Unit and property tests
- `cargo test --locked -p forl-flowsheet --test gas_plant_bio_bio`: the judgments, the books, twice the feeds with twice every flow and the same temperatures, more wash with less C3 in the gas, and a wash that is too small to be calculated.
### End-to-end scripts
- `scripts/e2e/rc_33_bio_bio.sh` runs the test, the second calculation and the figures' check, and plants one fault for each of them.
### Logging and evidence
- One JSON line per check with `ts`, `check`, `ok` and what was counted.

## Failure modes, refusals and edge cases
- A state outside the substances' or the cuts' range is refused with code 106, a column that does not settle with 107, and a column that asks for more than its feeds hold with 110. Nothing is stretched.
- Weeping trays part worse than sound ones. An ideal stage does not weep, so FORL may foretell less C3 in the day's fuel gas than there was. The thesis's words made me expect that, and nothing is corrected for it.
- The printed ratio of liquid to vapor has few digits. What a unit in its last digit does to the forecast is told.
- The day's analyses and flows need not close. The gap between what enters and what leaves is told for each substance that both sides print.

## Open questions, owner rulings and risks
- No owner's ruling is asked for here. That the thesis cites internal documents of ENAP and UOP is told to the owner.
- The risk is that the design is itself the output of a simulator with a like equation of state, so that judgments 1 and 2 say little about nature. That is why the day alone decides about the level.
- The day's temperature behind the reboiler is an input. That the stripper's bottom was cooler than designed is therefore known to FORL and no success of its own.

## Definition of done
Every criterion above is met, or amended openly in this text, with its evidence in `evidence/RC-33.69/`. The whole suite is green on the commit or on one with the same code, and a close-time receipt exists. A law that misses its limit and is told as a miss does not keep the bead open. A refusal-only path never closes it.

## Provenance
The owner's wish of 22 December 2026 for a far more detailed and realistic twin without older versions that linger; RC-33 in `docs/delivery/bridge_plan.md`. Not a §72 plan row: if the owner adopts it into the plan, add the row in `planning/plan_parts/` and regenerate.
