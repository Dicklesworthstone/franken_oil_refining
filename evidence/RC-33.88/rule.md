# RC-33.88 · Water that swells: the level in a boiler's drum over 50 minutes, foretold from its fire and its feed water, against a power station's own records
> Phase M1 · Reality check 2026-12-22 · Owner crate forl-thermo-bridge · Priority P1

## Purpose and value
The owner asked on 22 December 2026 for a twin with real physics, real behavior and real dynamics from real data. RC-33.86 made the first part that moves, a boiler's pressure. The level in its drum is the harder half, and the one that trips boilers: when the fire grows, more steam stands under the water and the level rises although no water came; when the pressure falls, the same. An operator who reads only the level then does the wrong thing.
After this bead FORL can say how the level answers, from sizes that a drawing gives and from a law for bubbles that was measured elsewhere, and how far that answer can be trusted.

## Background and governing rules
- **The judge.** R. D. Bell and K. J. Åström, "Dynamic Models for Boiler-Turbine Alternator Units: Data Logs and Parameter Estimation for a 160 MW Unit", report TFRT-3192, Lund 1987 ([record](https://lup.lub.lu.se/record/8602296)). RC-33.86 used the pressure of its six runs. The same figures print the drum's water level in millimeters.
- **The sizes** come from K. J. Åström and R. D. Bell, "Drum-Boiler Dynamics", report TFRT-7577, Lund 1998.
- **The law for bubbles:** I. Kataoka and M. Ishii, "Prediction of pool void fraction by new drift flux correlation", Argonne National Laboratory 1986 ([report](https://www.osti.gov/servlets/purl/5349033)). It rests on pools of steam and water at 0.11 to 18.2 MPa in vessels of 0.030 to 0.48 m, and not on this plant.
- **Rights.** The cover pages of the two Lund reports allow one copy for private study and research and no passing on. The repository gets single numbers with their source and a thin excerpt, no page, no figure and no complete record.
- **The levels** of trust stand in `docs/twin.md`. A unit has the highest level for which every lower one holds too.
- FORL builds and tests run only on `rch` workers and `dsr` build hosts, never on GitHub-hosted runners (AGENTS.md §2). Work on `main`; no worktrees or side branches. Never edit another agent's uncommitted files.
- Closing needs the BD-022 evidence triple and a close-time receipt; never close over an open blocker (§72.2 rule 3).

## What is known already
- **From memory:** the authors' model of the level is well known and follows this plant well in their figures. I remember that it holds a time of about 12 s in which steam leaves the drum. I do not remember the size of any answer of the level.
- **From the words of the 1998 report,** read with every digit covered: the authors chose their law for the steam that leaves the drum because it fits these very experiments. The swell is larger at the lower load. After a step of fuel the level overshoots. The authors corrected their flow meters a little, within their accuracy, until the slow movement of plant and model agreed.
- **The pressure of all six runs is open** since RC-33.86, and the level hangs on it. FORL's pressure was 1.2 times too lively in the fuel run at high load, and it missed the feed water run at high load. So its level will be too lively there too.
- **One run was given up to learn from,** the same as before: feed water at low load. Its level was opened to learn how it is drawn. It moves by 51 mm (root mean square, its line taken off). FORL's first law had been run on its settings before and misses it by 30.9 in 100. The slow part fits: the two lines rise alike to 0.01 mm a minute. But the plant comes later than FORL and is smoother. **A plain water balance did better there** (25 in 100; 23 from the new start below).
- **Seven laws have met that run's level:** the cold of the feed water condensing steam in the drum, half of it, or none, each with feed water at 240.77 and at 300 °C, and an economiser. Each was also tried through a gauge set there, two also moved in time, and the first also with 40 t of water at the start.
- **Three explanations were tried on that run.** An economiser that holds 4 t of water takes the miss of its pressure from 47 to 18 in 100, but makes both fuel runs' pressure worse and does not remove the level's delay. It is left out. A gauge that follows the level with a time of 53 s takes the miss of the level from 31 to 17 in 100, but nobody printed such a time. It is left out and told beside. The third is the cold of the feed water. FORL's first law let it condense steam in the drum. If it goes down with the circulating water instead and delays the boiling in the tubes, the level misses by 21.8 in 100 with nothing set. That is taken in.
- **So the law was chosen on that run, and even so it wins nothing there:** the water balance misses by 22.9 in 100. Water that also swells as it warms misses by 21.1, and through a gauge of its own, 38.5 s, by 10.3. Feed water runs do not show the swell. The four runs with fire and valve must.
- **At high load** the drum could not hold the 40 t of water that RC-33.86 took from the report. The report says that the level's zero is the middle of the drum, so the water follows from that: 38.7 t at low and 34.8 to 35.1 t at high load.

## Scope
In: the law of a drum with riser tubes and downcomers as a library; the six runs; a second calculation; how the level in the refinery's own boilers would move when half of their fire is lost at once.
Out: the regulators; the electrical output, which stays covered as a judge for a later bead; carry-over of water with the steam.

## Design and contracts
1. **Pressure and water** follow RC-33.86's two balances with its settings and its one number, the feed water's effective 240.77 °C.
2. **Steam in the riser tubes.** The cold of the feed water mixes into the water of the drum and the downcomers and goes down with it. So the lowest part of the tubes only warms. Above it the fire makes steam, evenly with height, and it moves with the water, without slip. When the pressure falls, the tubes' water and their 100 t of steel make more.
3. **Circulation** follows from the difference in density: kg/s = √(200 · (water − steam) · 37 m³ · mean share of steam), with the 200 that the 1998 report prints for this plant. The authors say that their numbers come from construction data, some of them crude, and that these runs cannot tell the friction. At the start it is 912 to 917 kg/s at low and 923 to 991 at high load.
4. **Steam in the drum.** What leaves the tubes comes in under the surface. A falling pressure makes more, from the drum's and the downcomers' water and the other 200 t of steel. It rises through the water by the drift flux of a wide pool (the source's equations 16 and 40, made for slugs and caps of steam and for vessels wider than 30 bubble lengths, which is 4 cm here). Their limits hold: a viscosity number of 0.0008 to 0.0010 where 0.00225 is the most.
5. **The level** is the drum's water and the steam under its surface over 23 m². It begins in the middle of the drum, in a steady state at the run's mean flows.
6. **No number is set on this plant's level.** One choice is: that the cold goes down and does not condense steam in the drum. The feed water's temperature comes from RC-33.86 and was set on the given-up run's pressure.
   One oddity stays: the pressure takes the cold as mixed in at once, while the tubes feel it some 20 s later. So more feed water makes a little steam in the first 10 s. In a trial at low load 5 kg/s more feed water never lowers FORL's level. It rises by 4 mm in 30 s where the water alone would give 8.
7. **In the library:** a boiler with a drum in `forl_thermo_bridge::drum`, on the two balances of `boiling`. It refuses by name a drum that runs dry or full, a bubble law outside its range, steps too long, and tubes that only warm over more than half of their height. In the six runs they do so over 15 to 32 in 100 of it. Without any fire the law has no tube that boils and says nothing.
8. **In the refinery:** the example of RC-33.86 also tells how the level moves in the first minutes after half of the fire is lost. The sizes are borrowed, and it says so.

## How it will be judged (written before the level of any other run was read)
Order: this rule is stamped with its programs. Then the forecast of all runs is stamped. Then the numbers printed at the axes are opened, on strips that end at the axis. Then the program reads the answers, and the overlays are looked at.
- **Programs**, sha256: `forecast92.py` 0da13592e3cd2656, `judge92.py` 324db149d6e79b58, `read89.py` e8a9dfd786f7e51d (first 16 signs), the plant's own pressures from RC-33.86 in one file, `pressures91.tsv` 0c2e6935654f7da3, and from RC-33.86, unchanged, `forecast87.py` 708c67bd0ec85a86, `steps2.py` 0783d3836b8c01f2, `votes.py` 037f9f66f30dc64d, `read_answers87.py` f010d7f89a60483c. `judge92.py` prints the level as if judgment 6 held.
- **Reading.** As in RC-33.86: the plant's curve is printed five times for each run, each time beside another model, and a place counts where the paper is black in at least four of the five. Places count as one value if they lie within 6 mm or four dots beyond the thickest. On the given-up run that gives 267 of 300 values and 24 samples with places apart. A box may be moved if the program refuses a figure, and that is told. A value that the overlay shows on a model's curve or on a printed label is struck out by hand and listed, and every verdict is told with and without it.
- **A line is taken off** every level, foretold or read, over the values read. Two meters that differ by a constant 0.1 kg/s tilt a level by about 20 mm in 50 minutes, and FORL cannot know their difference. So the rule asks nothing about a steady drift. How far the lines differ is told.
- **Three ways.** Judgments 1 to 5 are made over the clear samples, then with every unclear sample at its place nearest to FORL's forecast, then at its farthest. Only what comes out the same three times counts. Otherwise the judgment is undecided, and undecided earns what a failure earns.
- **Enough to judge:** in each run of a judgment at least 240 of 300 samples clear or unclear, and at least 150 clear.
- **Blind means blind to the level.** The pressure of these runs was open, and FORL's is known to be 1.2 times too lively in the fuel run at high load.
- **The four guesses** know as much as FORL: "the level stays"; "only the water balance counts", with FORL's own flows; "warm water", where the water also swells as it warms, by 3.6 in 1,000 for each kelvin at 110 kg/cm², while the steam under it keeps its volume; and warm water through a gauge of its own, set on the given-up run (38.5 s). The last one knows more than FORL, for FORL has no gauge. Warm water was missing in the first draft. The website session's review found it.
- **Limits** are chosen, in 100 parts of the plant's own movement (root mean square, its line taken off).
1. **Fire, blind.** Both fuel runs: miss at most 35 in 100.
2. **Size and time, blind.** In both fuel runs the forecast is 0.75 to 1.33 times as large as the record (least squares), and misses least when moved in time by at most 30 s.
3. **Better than a guess, blind.** In both fuel runs FORL misses by at least 5 in 100 of the movement less than each of the four guesses.
4. **Steam under the water, blind.** In both fuel runs the level bends upward in the minute after the fire grows, by 0.5 to 2 times as many millimeters for each kg/s of fuel as FORL foretells. Most of that comes from the steam in the tubes, and a drum without steam in its pool mostly passes. The water balance bends it by nearly nothing, warm water by 0.3 of FORL's. It is the least squares slope of (rise in this minute − rise in the last) on (mean fire of this minute − mean fire of the last).
5. **The valve.** Both valve runs: miss at most 40 in 100, and by at least 5 less than each guess. Their steam flow is a setting here, and it was read.
6. **The library** returns the stamped forecast of all runs to 0.1 mm, on x86-64 and aarch64. Not closer, because FrankenSim takes the viscosity at the density of the newer steam standard and the forecasting program at that of the older one. In a trial a density that is off by 5 in 10,000 moves the level by up to 0.03 mm. The second calculation in Python shares no code with the library, but the same published equations.
7. **The refinery stays as it is.** No byte of the day's and of the year's file moves, and the pressures of RC-33.86's stamped forecast stay what they were.
- **Told, not judged:** the feed water run at high load, because all seven invented plants of the review came through a limit of 50 in 100 there, so it could not decide anything; the level that FORL's law gives when the plant's own pressure drives it, where the steam that leaves is what fire, feed water and the store of heat leave over, so that a miss of the flows is gone and the swell is left; the same limits with feed water at the printed 300 °C, where nothing at all is set on this plant's runs; the same for FORL's first law, with the cold condensing steam in the drum and a gauge of 53.4 s set on the given-up run; the authors' own law for the drum in FORL's frame, with their printed constants, which are opened only after the judgment; the distance of the lines.
- **What a pass would prove, from trials with invented plants on these settings, 40 draws each, with slow noise of 17 in 100 and holes as the reader leaves them.** Warm water whose steam never moves fails judgments 1 to 5 every time. A boiler whose drum holds no steam, only its tubes, always fails 3 and 5. One whose water goes round ten times as fast always fails 1 and 3. A gauge of 25 s always fails 5. **But bubbles that rise half as fast always pass, and at twice the speed 3 holds in 82 of 100 draws, so no judgment here tests the law for bubbles. Nor does any tell whether the cold condenses steam in the drum or goes down:** such a plant without a gauge reaches level 4 in 75 of 100 draws, and that choice rests on the given-up run alone. With feed water at 300 °C judgment 1 holds in 10 and 3 in none, so the one number that RC-33.86 set on a pressure matters here too.
- **RC-33.86 found that this plant's steam does go with about the root of its pressure** (0.41 and 0.51), if its steam meter tells the truth. FORL lets it go with the pressure. In the trial such a plant misses by 30 in 100 before any noise, because its water balance is another one. With noise judgment 1 holds in 20 of 100 draws, 3 in 2 and 5 in none, while 2 and 4 hold always. **So I expect 1, 3 and 5 to fail and 2 and 4 to hold.** The limits were not moved for that.
- **What follows.** A new row "Steam boiler, water level over time" goes to level 4 if judgments 1 to 5 hold, to level 3 if 3 and 4 hold, and else to level 2 if judgment 6 holds, for then a second solver returns the same numbers. If 6 fails too it stays at 1. The row names the plant, the misses, the numbers set on it and what was not tested. The refinery's own boilers stand at level 1 whatever comes out here.

## Inputs and dependencies
- RC-33.86 (pressure, readers, settings), RC-33.40 and RC-33.80 (water from FrankenSim, viscosity).

## Outputs and downstream consumers
- `crates/forl-thermo-bridge/src/boiling.rs` or a module beside it with its charter entry and tests, `crates/forl-flowsheet/examples/`, `scripts/plant/drum_reference.py`, an e2e script, tables in `tests/fixtures/plant/`, `docs/twin.md`, `docs/delivery/bridge_plan.md`, evidence in `evidence/RC-33.88/`.
- In the repository stand each tenth value of the level, beside the excerpt that RC-33.86 keeps of the moved inputs, so that anybody can repeat the judgment in short without the report.
- The website can show the level in the gauge glass in real seconds.

## Acceptance Criteria
- [ ] Judgments 1 to 7 are carried out as written, and a failure is reported as a failure.
- [ ] Rule and forecast are stamped before the level of any of the five runs is read.
- [ ] The refinery's example says how far the level falls or rises in the first minutes after half of the fire is lost, that the law cannot follow a boiler without fire, and that the sizes are borrowed.
- [ ] The documents say what was set on the plant, how far the law misses, that the judgments do not test the law for bubbles, and what a pass proves.

## Gates, statistics and kill criteria
None. This bead holds no §66 gate key and decides no kill. It never asserts a current qualification.

## Test plan
### Unit and property tests
- `cargo test --locked -p forl-thermo-bridge --test drum`: a boiler at rest keeps its level; more fire raises it at once though no water came; more feed water raises it more slowly than the water alone would; an opened valve raises it for the first seconds though water goes; the steam in the tubes is what the fire makes; half the step gives the same curve; every refusal.
- `cargo test --locked -p forl-flowsheet --test boiler_moves`: the runs against the excerpt, and the refinery's drum.
### End-to-end scripts
- `scripts/e2e/rc_33_drum.sh OUT [INPUTS]`: tests, the second calculation, the example, and planted faults that it must find; with the settings of the runs at hand also the stamped forecast.
### Logging and evidence
- `log.jsonl` with `ts`, `step`, `check`, `ok`, `seconds` and what was counted; rule and forecast beside their stamps; the log of what was opened when.

## Failure modes, refusals and edge cases
- A drum that runs dry or full, tubes that hold no steam or only warm over more than half their height, a bubble law outside its viscosity number: refused, never stretched.

## Open questions, owner rulings and risks
- Risk: a real drum has separators. Much of the steam may leave the riser tubes above the water and never stand in the pool.
- Risk: a real circulation answers with inertia, and steam slips past the water in the tubes. FORL has neither.
- Risk: the runs begin in the middle of a moving experiment, and FORL begins at rest.
- Risk: one plant is one plant.

## Definition of done
All four criteria met on one commit, evidence recorded on it, the bead closed by the close procedure, README's status block made again.

## Provenance
Both reports were delivered on 27 December 2026 by the library of Lund University, the bubble law by the Office of Scientific and Technical Information. What was opened, when and why stands in `opened.log`.
