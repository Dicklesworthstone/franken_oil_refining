# RC-33.81 · What warm water costs a turbine: 1,382 hours of a real power plant in January and July, foretold hour by hour
> Phase M1 · Reality check 2026-12-22 · Owner crate forl-flowsheet · Priority P1

## Purpose and value
The owner asked on 22 December 2026 for a twin with real physics and real data. On a hot day a refinery's cooling water is warmer, the steam behind its turbine condenses at a higher pressure, and the turbine gives less. FORL's refinery has none of that yet: its condenser stands at 0.05 bar in every hour. Before it follows the weather, the two laws that will decide its summer need a judge: the condenser of RC-33.80 and the last part of the turbine of RC-33.73. This bead holds both against hourly means of a real power plant, a whole July and most of a January, and against copies of what the plant did in January.

## Background and governing rules
- **The judge.** Laskowski, Smyk, Lewandowski and Rusowicz, "Cooperation of a Steam Condenser with a Low-pressure Part of a Steam Turbine in Off-design Conditions", American Journal of Energy Research 2015. Its section 4 shows hourly means from the control system of a power plant for a January and a July: the water's temperature before the condenser (figure 8), the steam's temperature in it (9), the enthalpy drop of the turbine's low-pressure part (10), its efficiency (11), the dryness behind it (12), the condenser's effectiveness (13), the flow of steam into it (14), its heat (15), and the power of the low-pressure part (16, and 17 over the steam's flow).
- **The charts are drawings and no pictures.** Every hour is a mark of its own whose corners stand in the file on a grid of 0.08 points. A chart is about 100 points high, so a mark can be read to about one part in a thousand of its axis.
- **What FORL has.** `Condenser` with the factor `IN_SERVICE`, from twelve American condensers (RC-33.80, level 2). `Part`, the line of Sun and Smith (2014) for the power of a part of a turbine over its flow, whose coefficients depend on the pressures before and behind it (RC-33.73, level 1: it hit two of four machines). Water and steam have FrankenSim's records.
- FORL builds and tests run only on `rch` workers and `dsr` build hosts, never on GitHub-hosted runners (AGENTS.md §2). Work on `main`; no worktrees or side branches. Never edit another agent's uncommitted files.
- Closing needs the BD-022 evidence triple and a close-time receipt; never close over an open blocker (§72.2 rule 3).

## What is known already
The paper was read with every digit covered, and the marks were counted by chart and colour without any position. That tells this much:
- **July has 744 marks in every chart, January 638.** Two colours part them. In figure 17 the colours are swapped.
- **The words say which way everything goes.** In July the water, the steam, the dryness and the efficiency of the low-pressure part are higher, its enthalpy drop and its power lower. The heat is a little higher, because a little more steam comes. The power rises with the flow of steam along a straight line in both months, with nearly the same slope. The warmer water costs less than 10 MW, for a rise in the water with two digits of degrees. The low-pressure part gives two digits of MW.
- **The authors warn of their own numbers.** The efficiencies are "relatively high", perhaps because the low-pressure part closes the balance of the whole turbine. So its power is worked out from other meters. They assume that the water's flow and the steam's state before the low-pressure part vary little. Their formula for the power is flow × isentropic drop × efficiency, so figure 10 is probably the ideal drop. A program will tell (point 4 of the design).
- **It is probably the unit of RC-33.80.** Two of the four authors also wrote the paper with its five loads and three the one with its tubes, both on a 200 MW unit, and this unit's power has three digits. So this is no second condenser, but 1,382 other hours of the first. In RC-33.80 FORL's steam was 0.7 to 1.4 K too cold at five loads, 1.1 K as a root mean square. The same is likely here.
- **What this judge can tell.** With an invented turbine (3 bar, 227 °C, 115 kg/s at most) on the Polish condenser, water of 23 instead of 4 °C costs 11 to 15 in 100 of the power by FORL's law and 16 by a constant efficiency, at 70 to 110 kg/s. In MW the constant efficiency puts the cost 14 to 77 in 100 higher, most at little steam. From the laboratory's factor of 0.74 to Kingston's 0.42 July's steam moves by 1.3 to 2.2 K, and from `IN_SERVICE` to Kingston's or to Gallatin's first pair by less than 0.8 K. So the power tells the turbine laws apart well, and the steam's temperature tells the factors apart only if it is read to a few tenths.
- **Where the limits come from.** Trials with invented loads and waters, in which FORL's laws are the truth, say what the copies would miss in July. January's coefficient is off by 1.1 to 1.6 K at 7,000 to 9,000 kg/s of water, where the gap between steam and leaving water is 3.5 K on average. So 0.8 K can tell the laws apart. January's efficiency is off by 4.4 in 100 of the power and puts the cost of warm water 18 in 100 too high, and January's line is off by 13 to 18 in 100 of the power. So the limits are 3 and 15. For judgment 1 the outcome is nearly known: 1.1 K at five loads of what is probably the same condenser, against 1.5 K.
- **One choice was made on that trial and not on the plant.** If the part's size is given as its nominal power, FORL's law lets its efficiency fall in July. If it is given as its greatest flow, the efficiency rises. The words of the paper say that it rises. The refinery's turbine has always been given by its flow, so this one is too, and that would have been the choice without those words.
- **The programs are written and ran once from end to end,** on an invented plant with other laws than FORL's: a condenser with one coefficient that grows with the water's temperature, and an efficiency that grows with the pressure behind the turbine. FORL's test found the steam before the part again (514.96 K for 515, and 2,400 Pa for each kg/s for 2,400). Of judgments 1 to 6 four held there and two failed, so they can go either way. SHA-256 of the reader `f41228282f4bfde6197101116bc47add73b789b9b8348a58539113bc81387ea4`, of the program that joins the charts `31f03cb4a1bfd3751a1a5619b9e63f4995e66a89e6d027937df587fddb082899`, of the one that judges `28c7a32b15bc1a4139c10a306120a5413b703b09e2647bc53cfe06ecd4a582fa`. If one has to change after this stamp, the bead tells what and why.

## Scope
In: both laws against both months, a stamped forecast for each step, the program that reads the hours, and an excerpt of them.
Out: the refinery's own condenser and a year of weather (the next bead), dirt that grows over a season, air, the turbine before its low-pressure part, and heat that the plant may sell in winter. The documents name them as missing.

## Design and contracts
1. **Reading the charts.** A program takes the marks of one chart and one month from the drawing's own numbers, in the order in which they are drawn, and turns places into values by the grid lines with the lowest and the highest label. The labels come from the chart's own text too, and there must be as many as grid lines. It writes a table and prints only how many marks it took. The k-th mark of a month is the same hour in every chart. The program compares each mark's place along the hours' axis with even steps from the first mark to the last. If one is off by more than half a step, that is a finding, and the marks are paired by their places instead. The lowest and the highest mark of each month in figure 8 must come within 1 °C of the four printed numbers in line 296. If one doesn't, the reading is wrong: it is mended before the first forecast, and the bead tells of it.
2. **The condenser.** Two are on file, both from Entropy 2016, 18, 444: that of a 200 MW unit, which RC-33.80 used, and one of the two of a 500 MW unit. They are tried in this order. A condenser is taken if this paper's design flow of water and its design flow of steam each lie within 5 in 100 of its rated ones and the design temperature of the water within 1 K. If neither fits, FORL's tubes get the diameters, length and passes of the 200 MW unit and as many tubes as this paper's design state needs with the factor `IN_SERVICE`. Judgment 1 is then void.
3. **First forecast, nothing set.** For every hour of both months the steam's temperature follows from the water's temperature and the steam's flow of that hour, the design's flow of water, and 2,257 kJ for each kilogram of steam, the rated heat of RC-33.80. If the condenser is another one, its own rated heat is taken.
4. **What January gives.** After the first forecast is stamped, January's marks are opened in all charts. Five numbers follow from them and nothing else:
   - the water's flow of a month: the median over its hours of the heat over the water's heat capacity and rise. The rise is effectiveness × (steam − water before). The paper defines its effectiveness as (water behind − water before) / (steam − water before), so the steam's temperature cancels, and the flow is a setting of the pumps and no answer. July's is worked out by a program from July's marks. It prints that one number and nothing else. What is left to foretell is then only the gap between the steam and the water that leaves.
   - the steam before the low-pressure part: the median of its pressure over the steam's flow, and the median of its temperature. Each hour's state follows from the steam's temperature and dryness behind the part, the drop, and the efficiency. If flow × drop comes nearer to January's power than flow × drop × efficiency, as a root mean square over January's hours, the drop is the real one, else the ideal one.
   - one factor for the condenser's bundle, so that January's mean steam temperature comes out right.
   - one factor on the turbine's power, so that January's mean power comes out right.
   Both factors are found together, with both laws solved together in every hour as in point 5. The part's greatest flow is the design's flow of steam. No other number is set.
5. **Second forecast, July.** For each of July's 744 hours FORL gets the water's temperature and the steam's flow of the hour, and January's numbers. Both laws are solved together: the steam that leaves the turbine brings the condenser its heat, and the condenser's temperature gives the pressure behind the turbine. The condensate leaves at the steam's temperature.
6. **Four copies.** They get the same settings as FORL, and each its one number in the same way as FORL's factors: so that January's mean comes out right.
   - the design's coefficient: one for the whole condenser, from the design state that the paper prints. It is set on nothing else and stands against the first forecast;
   - January's coefficient: one for the whole condenser and both months, with the heat that FORL's turbine leaves in the steam of the hour;
   - January's line: its power over the steam's flow, by least squares. Warm water costs nothing;
   - January's efficiency: one for the turbine, with the ideal drop to FORL's own pressure behind the part.
7. **Every hour counts.** No hour is left out for being odd. An hour that FORL refuses counts as a failure of the judgment that it belongs to. A July hour with more or less steam than any of January's stays in, and the lines go on straight for it. How many there are is told.
8. **What the repository keeps.** The journal calls the paper open access and reserves all rights. So no table of all hours goes into the repository. It gets the program that reads them from the paper's own file, that file's address and hash, and as an excerpt the first hour of every twelve and the sums that the judgments need. The evidence run judges over all hours.

## How it will be judged (written before FORL has any number for this plant)
Opened after this rule is stamped, as settings: of the covered text the number in line 20 (the unit's power), in lines 126 to 129 the design's flow and temperature of the water, pressure and temperature of the steam, and flow of steam, and the four numbers in line 296 (the range of the water's temperature, against which the reading of figure 8 is checked); the marks and the axes of figures 8 and 14. Nothing else of these lines is shown, because some share their line with labels of other charts. Opened after the first forecast is stamped: January's marks and the axes of figures 9 to 13, 15 and 16. Covered until the second forecast is stamped: July's marks in figures 9 to 13, 15 and 16, figure 17 with its two printed lines, figure 18, and every other digit of section 4.
1. **The condenser with nothing set, blind.** The steam's temperature misses by at most 1.5 K as a root mean square over January's 638 hours, and by at most 1.5 K over July's 744, and in each month by less than the design's coefficient does.
2. **Set on January, July is foretold.** Over July's 744 hours the steam's temperature misses by at most 0.8 K as a root mean square.
3. **Better than a copy.** In judgment 2 FORL misses by less than January's coefficient, over the whole month and on at least 21 of its 31 days. A day's miss is the root mean square of its 24 hours.
4. **July's power, blind.** Over July's hours the power of the low-pressure part misses by at most 3 in 100 as a root mean square, each miss in parts of the measured one.
5. **Better than two copies.** In judgment 4 FORL misses by less than January's line and by less than January's efficiency, against each over the whole month and on at least 21 of 31 days.
6. **What the warm water costs.** Measured: January's line through the measured powers, at each July hour's flow, less July's measured power. FORL's: the line through FORL's own 638 January powers, at the same flow, less FORL's July power. Both as means over July. FORL's comes within 15 in 100 of the measured one. If the measured mean is below 1 in 100 of the power, this judgment is void.
7. **Books:** what the steam brings to the turbine is its power plus what the water takes plus what the condensate keeps, to one part in 10⁹, in every hour.
8. **Second calculation** in Python without FORL's code and with other equations for water, for the excerpt's hours of both months and both forecasts: every temperature within 0.01 K, every power within 1 in 1,000.
9. **Nothing else moves:** the day file stays the same to its last digit, and the stamped forecasts of RC-33.73 and RC-33.80 come out as they were.
- **Told, not judged:** the five numbers from January and how far its hours scatter around them; the factor for the bundle beside `IN_SERVICE` and beside what RC-33.80's five loads would ask for; the factor on the power, which says how far the turbine's law is off when nothing is set; the sign of each mean miss; the misses at the ten coldest and the ten warmest hours; the mean gap between steam and leaving water, beside which judgment 2 stands; July with January's flow of water; judgments 4 and 6 once more with July's own two medians of the steam before the part, worked out after the second stamp, which shows how much of the cost was not the water's; the copies' own misses of the cost; both months with the laboratory's factor; the part's nominal power beside FORL's; and what the authors' own words say of the cost.
- **What follows.** A void judgment counts as not held. The row "Steam condenser" goes to level 3 if judgments 1, 2 and 3 hold. The new tubes that RC-33.80 missed stay in the row. If the 1.5 K of judgment 1 are missed in both months it falls to level 1, else it stays at 2; a void judgment 1 leaves it at 2. The row "Steam turbine" goes to level 2 if 4, 5 and 6 hold, else it stays at 1. It can't reach 3 here, because the law's own height was set on January. Both rows say that this is one plant, and probably the one of RC-33.80.

## Inputs and dependencies
- RC-33.73 (the turbine's law), RC-33.80 (the condenser and its factor).

## Outputs and downstream consumers
- A test in `crates/forl-flowsheet/tests/`, an excerpt of the hours and of both forecasts in `tests/fixtures/plant/`, the program that reads all hours from the paper's file, a reference script in `scripts/plant/`, an e2e script, `docs/twin.md`, `docs/delivery/bridge_plan.md`, evidence in `evidence/RC-33.81/`
- The next bead: the refinery's own turbine and condenser behind its cooling tower, over a year of Detroit's weather.

## Acceptance Criteria
- [ ] Judgments 1 to 9 are carried out as written, and a failure is reported as a failure.
- [ ] Each of the two forecasts is stamped before any mark that it is judged by is read.
- [ ] Every number in the library has its source or is called invented or fitted, and the excerpt of the plant's hours names the paper, the figures and how they were read.
- [ ] The documents say what is still missing: the refinery's own condenser, dirt over a season, air, and the turbine before its last part.

## Gates, statistics and kill criteria
None. This bead holds no §66 gate key and decides no kill. It never asserts a current qualification.

## Test plan
### Unit and property tests
- `cargo test --locked -p forl-flowsheet --test turbine_seasons`: the judgments, the books, a power that falls as the water gets warmer, and refusals.
### End-to-end scripts
- `scripts/e2e/rc_33_turbine_seasons.sh OUT`: the test, the second calculation, and planted faults that both must find.
### Logging and evidence
- `log.jsonl` with `ts`, `step`, `check`, `ok`, `seconds` and what was counted; rule and forecasts beside their stamps; the log of what was opened when.

## Failure modes, refusals and edge cases
- Steam that is wet before the low-pressure part: the turbine's law refuses it (106). If January's median state is wet, the forecast stops there and the bead says so.
- A turn between both laws that does not settle: refused by name (107), never an endless search.
- Water below 0.01 °C in January: refused by the water's own range (106), and counted as a failure.

## Open questions, owner rulings and risks
- Risk: the power of the low-pressure part closes the authors' balance of the turbine, so errors of other meters end in it. FORL's law can be right and still miss.
- Risk: a plant that sells heat in winter takes steam before the low-pressure part, and then January's steam before the part is no guide to July's.
- Risk: the condenser may be dirtier in July. FORL has no law for that, and its miss would then have the sign of too cold.
- Risk: the marks of one month could be drawn in another order than time. The places along the axis would show it.

## Definition of done
All four criteria met on one commit, evidence recorded on it, the bead closed by the close procedure, README's status block made again.

## Provenance
The paper was found on 26 December 2026 in OpenAlex's catalogue by its title and read with every digit covered. The owner asked for a twin "with truly real physics" and "with REAL data from REAL sources" (RC-33).
