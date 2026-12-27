# RC-33.86 · The first part that moves: a boiler's pressure over 50 minutes, foretold from its fire and its feed water, against a power station's own records
> Phase M1 · Reality check 2026-12-22 · Owner crate forl-thermo-bridge · Priority P1

## Purpose and value
The owner asked on 22 December 2026 for a twin with real physics, real behavior and real dynamics from real data. `docs/twin.md` has four levels above "Invented", and no part of the twin has ever reached the fourth: "Moves: its response over time agrees with a record from a real plant". Everything in the refinery is a chain of steady hours.
A boiler is the right place to begin. Its water and steel store heat, so its pressure answers a changed fire within minutes and not at once, and the laws behind it are two balances and the properties of water, which FrankenSim has. After this bead FORL can say how fast a steam main falls when a boiler loses its fire, and how far that answer can be trusted.

## Background and governing rules
- **The judge.** R. D. Bell and K. J. Åström, "Dynamic Models for Boiler-Turbine Alternator Units: Data Logs and Parameter Estimation for a 160 MW Unit", report TFRT-3192, Lund 1987 ([record](https://lup.lub.lu.se/record/8602296)). It prints six runs of an oil-fired power station with natural circulation. In each the regulators were off and one input was moved up and down like noise: fuel, feed water or the turbine's valve, each at a low and at a high load. One value every 10 s, plotted over 3,000 s.
- **The sizes** come from the same report and from K. J. Åström and R. D. Bell, "Drum-Boiler Dynamics", report TFRT-7577, Lund 1998.
- **Rights.** The cover pages allow one copy for private study and research and no passing on. The repository gets single numbers with their source and a thin excerpt, no page, no figure and no complete record.
- **The levels** stand in `docs/twin.md`. A unit has the highest level for which every lower one holds too.
- FORL builds and tests run only on `rch` workers and `dsr` build hosts, never on GitHub-hosted runners (AGENTS.md §2). Work on `main`; no worktrees or side branches. Never edit another agent's uncommitted files.
- Closing needs the BD-022 evidence triple and a close-time receipt; never close over an open blocker (§72.2 rule 3).

## What is known already
- **From memory, before anything was fetched:** the authors have a famous model of two balances, and an older one of third order that they fitted to this very plant. In the fitted one, as remembered and not checked, each kg/s of fuel moves the pressure by about 0.063 bar a second, steam goes with the pressure to the power 9/8, and one kilogram of fuel does as much as about 60 kg of feed water. FORL comes to 0.070 bar, a tenth more. So the size of the answer was not unknown when the limits were chosen, and it may have colored them. With FORL's law the remembered ratio of fuel to feed water would belong to feed water of about 220 °C, near the number that is set below.
- **From the words of the 1998 report:** its own models agree very well with the plant. A fit describes the pressure clearly better with more steel than the drawings give. The steam meter was corrected by a term with the pressure. Pressure moves little in the feed water runs.
- **The settings were read before the stamp** from the six figures 7 to 12 of appendix D: fuel and feed water of all runs, and steam of the two valve runs only. In the other four runs the valve stood still, so their steam flow follows the pressure and is an answer. Those panels were painted over before the pages were looked at.
- **The valve runs are not blind.** Their steam flow is a setting here, and steam flow over the valve's opening is the pressure's own movement. So their answer could be worked out from the settings. Nobody did that, but the flow was seen to sag by 2 to 3 in 100 between two jumps of the valve. The report says that the valve's position itself was only written down by hand.
- **One run was given up to learn from:** feed water at low load. Its pressure was opened to learn how the answers are drawn. It moves by 2.8 kg/cm². FORL's balances with feed water at the printed 300 °C move by 0.3. The 300 °C are measured behind the economiser, and an economiser gives its heat with the fire and hardly with the water: more water comes out of it colder. So the boundary belongs in front of it, where the report prints no temperature.
- **Even with the number set on it, FORL follows the given-up run badly:** it misses by 47 in 100 of the movement, moves 0.78 times as much as the plant, and fits best when moved by 70 s. Judgment 2 would fail there.
- **A trial with the measured steam flow** put in as it is ran away by 44 bar. A boiler whose steam is prescribed has no way back. Only a valve that lets more steam through at a higher pressure brings it back. That is why the valve's opening is the setting and not the flow.
- **The settings contradict each other in one place.** Table 1 says that the fuel was moved by ±0.56 kg/s at both loads. The figures show ±0.71 at low and ±0.52 at high load. FORL takes the figures.
- At high load steam and feed water do not balance on the meters: feed water about 106 kg/s, steam 94 to 106.

## Scope
In: the law of a vessel in which water boils, as a library; the six runs; a second calculation; the refinery's steam main when a boiler loses its fire.
Out: the water level, which swells when the pressure falls and needs the steam under water; the electrical output; the superheater; the regulators. The report prints level and output of the same runs, and they stay covered as judges for later beads.

## Design and contracts
1. **The law.** Everything that boils shares one temperature: water, steam and steel, in a fixed volume. It holds M kilograms and U joules. dM/dt = feed − steam. dU/dt = heat + feed · h(feed) − steam · h(dry steam). At each instant one pressure fits M and U. Water comes from FrankenSim (IAPWS SR1-86).
2. **Steam** leaves through the turbine's valve in proportion to the pressure and to the valve's opening.
3. **Heat** comes in proportion to the fuel. The plant stood still at each run's mean flows, and from that follows the heat for each kg of fuel. The loads support the proportion roughly: with the feed water of point 5 it comes to 21.2 to 21.7 MJ at low and 22.2 to 22.6 MJ at high load.
4. **Sizes as printed:** 37 + 37 + 11 m³ for drum, risers and downcomers; 300 t of steel at 650 J/(kg K); 40 t of water at the start; starting pressures 110, 110, 110, 125, 125 and 135 kg/cm².
5. **One number is set on this plant:** the temperature with which feed water enters, so that the miss on the given-up run is smallest. It comes to 240.77 °C, to 240.2 to 243.0 with another volume, less water or lighter steel, and to 237.7 and 241.6 from the first and the second half of that run. The other five runs are foretold with it, at both loads. It is an effective temperature: it stands for all that the economiser does, and an economiser gives somewhat more heat to more water, so the real water in front of it may be colder. It makes the forecast 1.26 and 1.33 times as large in the two fuel runs as the printed 300 °C would.
6. **The valve's two positions** follow from its jumps, during which the pressure stands still: the median ratio of the flow after and before 19 jumps in each run, 1.2304 at low and 1.0903 at high load.
7. **Time.** A sample is held for 10 s in the figures. A change that shows in one sample happened up to 10 s before it, so FORL's pressure in the middle of each 10 s belongs to that sample.
8. **In the library:** `forl_thermo_bridge::boiling::Vessel`. It refuses by name a vessel that runs dry or fills up, a pressure outside the range of the water's records, and steps too long for its own heat.
9. **In the refinery:** an example tells how the 40 bar main falls when the boilers lose their fire in the first hour of the day, while the users take steam in proportion to the pressure. Nobody printed how much water and steel the refinery's boilers hold. They get the judged boiler's, scaled by the steam they make, and also half and double of it, and the text says that these are borrowed.

## How it will be judged (written before the pressure of any other run was read)
Order: this rule is stamped with its programs. Then the forecast of all runs is stamped. Then the numbers printed at the axes are opened, on strips that end at the axis. Then the program reads the answers, and the overlays are looked at.
- **Programs**, sha256: `forecast87.py` `708c67bd0ec85a8611d9df6dec74d17cee089b4b3d83f837ea21e6f207d895da`, `judge87.py` `21719a1c8df9a15e91419a75053d349477b67b943d633c382f6cc9993f903d00`, `read_answers87.py` `f010d7f89a60483c83a840cb6c995d0700f4911e3ff4d987436c29f83da2dc2c`, `votes.py` `037f9f66f30dc64d3c3439c93b148405794872343da0dc0f801799545ded78c5`, `steps2.py` `0783d3836b8c01f261b539a2a3c5033a487fda99f425aa1879c3f5125c9654cd`; settings `inputs.tsv` `757bbd9e6115c9dbc1ddd949f21c98d5b52844fe3b565f88e9bae9470466d233`.
- **Reading.** The plant's pressure is printed five times for each run, each time beside another model of the authors. The five figures are laid over each other by their own axes. A place counts where the paper is black in at least four of the five.
  - Models of one plant can run on top of each other, and then their common line has as many votes as the plant's. So a sample has a value only if all its places lie together, within 0.2 kg/cm² or four dots beyond the thickest of them. Otherwise it has none, and all its places are written out.
  - On the given-up run that gives 285 of 300 values and 6 samples with places apart. A line that was drawn beside the plant's into copies of four or five of its figures was never taken for the plant's. If the plant's own line is lost in two of the five figures, the reader cannot tell any more and does take the wrong one. The overlays are looked at for that.
  - If the program refuses a figure, its box may be moved, and that is told. A value that the overlay shows on a model's curve or on a printed label is struck out by hand and listed, and every verdict is told with and without it. Whoever strikes it out knows the forecast.
- **Three ways.** Judgments 1 to 5 are made over the clear samples, then with every unclear sample at its place nearest to FORL's forecast, then at its farthest. Only what comes out the same three times counts. Otherwise the judgment is undecided.
- **Movement.** Forecast and record are both taken about their own means over the values read. The rule asks how the pressure moves. How far the two means lie apart is told.
- **Enough to judge:** in each run of a judgment at least 240 of 300 samples clear or unclear, and at least 150 clear. With fewer it is undecided, and undecided earns what a failure earns.
- **Limits** are chosen, in 100 parts of the plant's own movement (its root mean square about its mean). The given-up run leaves 0.33 kg/cm² unexplained even with the number that was set on it. Such noise alone costs 5 to 10 in 100 in the fuel runs, 8 to 19 in the valve runs and 33 to 58 in the feed water run at high load (200 draws each).
1. **Fire, blind.** Both fuel runs: miss at most 25 in 100. With that noise a forecast 1.15 times too large still passes in the trials, and one 1.67 times too large does not.
2. **Size and time, blind.** In both fuel runs the forecast is 0.8 to 1.25 times as large as the record (least squares), and misses least when moved in time by at most 30 s.
3. **Better than a guess.** In both fuel runs FORL misses by at most 50 in 100, and it is nearer by at least 5 in 100 of the movement than each of three guesses that know as much: the pressure stays; the pressure follows at once, because what the heat boils off leaves at once; the same law without steel. The guesses alone would prove little: FORL beat them against thirteen invented boilers with other physics, even against one whose steam does not follow the pressure. With the limit of 50 it fails there.
4. **Feed water at high load, blind.** Miss at most 60 in 100.
5. **The valve, not blind.** Both valve runs: miss at most 35 in 100.
6. **Does steam go with the pressure?** From the record alone: in both fuel runs steam flow goes with the pressure to a power between 0.8 and 1.2. The authors corrected their steam meter by a term with the pressure. If the figures show the meter as it was, the power may come out near one half, and this judgment fails without the law being wrong. The remembered 9/8 lies inside the limits, so this one is not blind either.
7. **The library.** `Vessel` in Rust returns the stamped forecast of all runs to 1 part in 10⁶, on x86-64 and aarch64, and closes both balances to 1 part in 10¹². Python and Rust use the same published equations of water, typed separately, so this tests the program and not the water.
8. **The refinery stays as it is.** No byte of the day's and of the year's file moves.
- **Told, not judged:** judgments 1 to 5 with the same limits for FORL with the printed 300 °C behind the economiser, where nothing at all is set on this plant; the miss with 89 m³ (the 1987 report's sizes); the amount of steel with which FORL would miss least in the fuel runs, beside the 300 t; the distance of the means.
- **What a pass would prove.** The runs measure one thing, the heat that the boiler stores for each bar, to about a fifth. They do not tell how water and steel share it: a boiler without steel and with twice the water would pass too, and so would one with half the steel, or nearly. A fire whose heat comes 30 s late passes, one of 60 s does not.
- **What follows.** A new row "Steam boiler, pressure over time" goes to level 4 if judgments 1, 2, 3 and 5 hold, to level 3 if 3 holds, and else to level 2. The row names the plant, the misses, the one number set on it, and that only the stored heat was tested. If judgment 4 fails, the row says that the answer to feed water is not covered. The refinery's own boilers stand at level 1 whatever comes out here, because their sizes are borrowed.

## Inputs and dependencies
- RC-33.40 and RC-33.73 (steam from FrankenSim), RC-33.70 (the refinery's boilers), RC-33.85.

## Outputs and downstream consumers
- `crates/forl-thermo-bridge/src/boiling.rs` with its charter entry and tests, an example in `crates/forl-flowsheet/examples/`, `scripts/plant/drum_reference.py`, an e2e script, tables in `tests/fixtures/plant/`, `docs/twin.md`, `docs/delivery/bridge_plan.md`, evidence in `evidence/RC-33.86/`.
- In the repository stand of each run the levels and jumps of its moved input and each tenth value of the pressure. A test foretells from those jumps and compares with that excerpt, so that anybody can repeat the judgment in short without the report.
- The website can show the pressure falling in real seconds.

## Acceptance Criteria
- [ ] Judgments 1 to 8 are carried out as written, and a failure is reported as a failure.
- [ ] Rule and forecast are stamped before the pressure of any of the five runs, or the steam flow of a fuel run, is read.
- [ ] The refinery's example says how long the main takes to lose a tenth of its pressure, for all three sizes, and that the sizes are borrowed.
- [ ] The documents say what was set on the plant, which runs were blind, how far the law misses, what a pass proves and what it does not cover.

## Gates, statistics and kill criteria
None. This bead holds no §66 gate key and decides no kill. It never asserts a current qualification.

## Test plan
### Unit and property tests
- `cargo test --locked -p forl-thermo-bridge --test boiling`: a vessel at rest stays at rest; more fire raises the pressure, more steam or colder water lowers it; both balances close; half the step gives the same curve; without steel it moves more; every refusal.
- `cargo test --locked -p forl-flowsheet --test boiler_moves`: the runs from their jumps against the excerpt, and the refinery's main.
### End-to-end scripts
- `scripts/e2e/rc_33_drum.sh OUT [INPUTS]`: tests, the second calculation, the example, and planted faults that it must find; with the settings of the runs at hand also the stamped forecast.
### Logging and evidence
- `log.jsonl` with `ts`, `step`, `check`, `ok`, `seconds` and what was counted; rule and forecast beside their stamps; the log of what was opened when.

## Failure modes, refusals and edge cases
- A vessel that boils dry or fills with water, a pressure above the critical one or below the triple point, a flow or a step that is not finite: refused, never stretched.
- A steam flow that is prescribed runs away over many minutes. The library says so where it takes one.

## Open questions, owner rulings and risks
- Risk: the heat given to the boiling water follows the fire with a delay of the furnace walls, which FORL does not have.
- Risk: the superheater's steel follows the pressure only in part, and the printed 300 t are all the steel there is.
- Risk: the feed water was warmer at high than at low load, as in most power stations, and FORL uses one temperature for both.
- Risk: one plant is one plant. A small electric steam generator with a measured pressure is noted as a second judge for a later bead.

## Definition of done
All four criteria met on one commit, evidence recorded on it, the bead closed by the close procedure, README's status block made again.

## Provenance
Both reports were delivered on 27 December 2026 by the library of Lund University. The scans were turned into text by a program on a build host, and every digit of the text was covered before it was read. What was opened, when and why stands in `opened.log`.
