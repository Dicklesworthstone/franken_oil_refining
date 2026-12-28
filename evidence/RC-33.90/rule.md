# RC-33.90 · An amine plant that moves: what comes out of the CO₂ plant beside the refinery at Mongstad, foretold through three changes and nine settings
> Phase M1 · Reality check 2026-12-22 · Owner crate forl-unitops · Priority P1

## Purpose and value
The owner asked on 22 December 2026 for a twin with real physics, real behavior and real dynamics from real data. `docs/twin.md` has a fourth level, "Moves: its response over time agrees with a record from a real plant". No part of the twin has reached it. The boiler of RC-33.86 came nearest and failed at high load.
An amine plant is the next part that is slow for a reason that can be calculated: solvent has to travel. Gas that changes at the absorber changes the stripper's product only after the solvent has gone through a sump, an exchanger and long pipes. FORL's refinery washes its gases with amine at rest in every hour. After this bead FORL has an absorber and a stripper in one loop that remember what is in them, and it can say how far their answer over time can be trusted.

## Background and governing rules
- **The judge.** R. M. Montañés, N. E. Flø and L. O. Nord, "Dynamic Process Model Validation and Control of the Amine Plant at CO2 Technology Centre Mongstad", [Energies 2017, 10, 1527](https://doi.org/10.3390/en10101527), CC BY 4.0. The plant stands beside the refinery at Mongstad in Norway and takes CO₂ out of the exhaust of the power station next to it, which burns natural gas. The solvent was monoethanolamine (MEA). The paper prints ten settings at rest (Table 3) and three tests in which one input was changed on purpose (Figures 5 to 7): less gas for 240 minutes, more gas for 400, less solvent for 360.
- **What was measured.** The CO₂ driven out with a flow meter behind the product's cooler. The CO₂ taken up is the difference of what the gas brings in and takes away. Its analyzers and flows are the plant's own.
- **The curves are vector drawings.** `scripts/plant/read_amine_moves.py` reads them from the file and needs no eye. The plant's curves are black, the authors' model red. The red ones stay unread.
- **The levels** stand in `docs/twin.md`. A unit has the highest level for which every lower one holds too.
- FORL builds and tests run only on `rch` workers and `dsr` build hosts, never on GitHub-hosted runners (AGENTS.md §2). Work on `main`; no worktrees or side branches. Never edit another agent's uncommitted files.
- Closing needs the BD-022 evidence triple and a close-time receipt; never close over an open blocker (§72.2 rule 3).

## What is known already
What was opened when stands in `opened.log`, and every leak in `leads.md`.
- **Opened as settings:** all sizes and inventories (Tables 1 and 2); gas, solvent, heat, gas analysis and packing height of the ten settings; the curves of gas, solvent and heat of the three tests.
- **Case 1 is spent.** Its five results were opened to set one number on them. The plant contradicts itself there: the gas side and the product say 0.95 kg/s, while the printed flow of solvent carries only 0.73 kg/s between the two printed loadings. So this rule judges CO₂ and no loading.
- **Cases 6 to 10 are not blind.** A program of mine printed a sentence that says how much of the CO₂ was taken out in them, about 85%. That makes about 0.75 kg/s each. FORL's forecast for them had been written down before (0.708, 0.715, 0.727, 0.751, 0.751), and nothing in the model has changed since. Cases 2 to 5 are blind.
- **Read in words, with the digits covered:** after less gas the product answers after a dead time with two digits of minutes and settles after a number of hours with one digit. The uptake answers without one. There is a dead time in the second test too. In the first five cases the reboiler's heat was the main change. In the second test the authors' model stays off in the uptake at the end, and a cut of the reboiler's heat flattens the product's answer. In one case at rest the authors' own model gives too little product. They set one factor for each column on case 1.
- So "late by some ten minutes or more" was known before FORL's sizes were typed in. FORL has nothing that was set on it.

## Scope
In: an absorber, a stripper with a reboiler, an exchanger, sumps and pipes in one loop with MEA, as a library; MEA's equilibrium, heat and speed from laboratories; ten settings and three tests; a second calculation; an example that lets gas, heat or solvent fall.
Out: the temperatures along the columns, which the paper prints too and which stay covered; loadings; the regulators; the refinery's own amine units, which wash out hydrogen sulfide with other amines and stay as they are; the electrical side.

## Design and contracts
1. **The loop.** The absorber's packing is cut into cells of one metre, the stripper's into eight. Each cell holds stirred solvent. Solvent runs down from cell to cell. The two sumps are stirred, the pipes and both sides of the exchanger hand on what went in first.
2. **Gas passes at once.** The gas between the packing weighs little beside the solvent. It leaves each cell at the solvent's temperature and with as much water as stands over it.
3. **CO₂ crosses** at a rate times the difference between its pressure in the gas and over the solvent. The rate is the one that Dugas measured on a wetted wall ([Texas 2009](https://hdl.handle.net/2152/7586), Table 4.4), fitted with five numbers on his 7 and 9 mol/kg. All of the packing's printed surface counts. No factor is set.
4. **Pressure and heat of CO₂ over MEA** come from one set of four constants, fitted on 49 pressures of [Wagner and others 2013](https://doi.org/10.1021/je301030z), 26 of Dugas and 100 heats of [Arcis and others 2011](https://doi.org/10.1021/je2002946). The solvent's heat is a function of its state, so nothing depends on the way it came. The choice between four, five and six constants was written down before the scores were seen.
   - The law gives about a fifth too little pressure near 120 °C, where the stripper works. It gives 3 kJ/mol too much heat on average, and 9 at 298 K.
5. **The exchanger** is a plate and frame one. Its conductance goes with the flow to the power 0.64, which [Kim measured between plates](https://doi.org/10.5772/32888) (equation 10). **One number is set on this plant:** 421.6 kW/K at case 1's flow, so that case 1 gives its 0.95 kg/s.
6. **Sizes as printed.** The twelve inventories add up to the printed 38.2 m³ of solvent. Read elsewhere, on the same plant: 31.0 wt% MEA, gas at 29.8 °C and 1.0313 bar, solvent at 37.0 °C ([SIMS 2022](https://doi.org/10.3384/ecp192016)); a stripper at 1.85 to 1.95 bar, of which FORL takes the middle ([2024](https://doi.org/10.3390/chemengineering8060114)).
7. **Not printed, chosen:** CO₂ and water in the gas of the three tests, 3.62 and 3.7 vol%, the middle of what Table 3 prints; a condenser at 25 °C; 1,010 kg of solvent in a cubic metre.
8. **The start.** The plant stands still in the mean of the first minute of gas, solvent and heat (of the first five in the third test, whose record begins at minute 1). Then it runs in steps of 15 s.
9. **In the library:** `forl_unitops::amine::moving::Plant` with `at_rest`, `step` and `holds`. It keeps CO₂ and heat to 1 part in 10⁹ of what flows through, in every step and also when everything jumps. It refuses sizes that cannot be, states outside the law's range, and a step in which the solvent would run through a whole pipe.
10. **The second calculation**, `scripts/plant/amine_moves_reference.py`, has the same equations typed again in another language, with its own solver. It tests the program and not the physics.
11. **Frozen.** No size, law, constant or setting changes after 27 December 2026, 17:42 UTC, except to mend an error that both programs prove. One was mended since: page 16 prints its figure twice, 2.3 points apart, and the first reading took the middle of the two copies. The third test's gas and solvent were 0.029 kg/s and its heat 11.6 kW too low.

## How it will be judged (written before the product of any other setting or test was read)
Order: this rule is stamped with its programs. Then the forecast is stamped. Then the reader writes the plant's curves and Table 3's line of the product into one file, and the judge compares. Both programs are named here:
- `scripts/plant/amine_moves_reference.py` `3088f2032b9c6f34abf12190f001462882ba658dc2055b05ebe04d3eb546982e`, `scripts/plant/read_amine_moves.py` `57e8f1dc398f787414bffe764be77d1f9b0191b19c583a55128b592acde9ac49`, settings `amine_moves_inputs.tsv` `1879d3cd92d1495f1c88e65f9edbc20434cfab7a37d9070dce53e1f618f92956`, `figures.tsv` `e7a9579de9bf408a05fc28a9351ca90b481b0f46ab016a4df4d3d3be1d9f4145`, `gaps.py` `59e773494e904b3735bc121151e5fb4a1d758ab950c65af20c7d3c99e1b9dc7f`.
- **Reading.** A curve has a value every quarter of a minute where its outline stands inside the frame. Where two pieces of it lie more than one point apart the place counts as not read (at most 3 of 1,600 places of a plant's curve). On page 16 the figure stands twice; a height is then the middle of both less half their distance.
- **Windows.** Record and forecast are averaged over 5 minutes, so that the noise of a flow meter counts little. A window counts if half of its places were read. A test in which fewer than 80 in 100 windows count is undecided, and undecided earns what a failure earns.
- **Movement.** Record and forecast are each taken about their own mean over those windows. The rule asks how the product moves. How far the two means lie apart is told, and judgment 6 judges it at rest. The axes of the plant's curves say kg/s, as FORL does.
- **Miss:** the root mean square of the difference, in 100 parts of the root mean square of the record's own movement. **Size:** the number by which the forecast has to be multiplied to miss least. **Late:** by how many whole minutes, up to 60 either way, it has to be moved to miss least.
- **Limits** are chosen. Another session read this rule before the stamp, brought the guess of judgment 4 and the condition of judgment 5, and asked for the four blind settings in judgment 6. Before the stamp eleven invented plants were judged as if they were real (below).
1. **The product follows the gas, blind.** In the tests with less and with more gas FORL misses the CO₂ driven out by at most 40 in 100 each.
2. **By as much and when, blind.** In both the size is 0.8 to 1.25, and FORL is early or late by at most 6 minutes.
3. **Nearer than five guesses.** In both FORL misses by at least 5 in 100 less than each of five guesses that know as much: the product stays; it goes with the gas; it goes with the reboiler's heat; it equals what FORL's absorber takes up at that moment; one stirred tank with all 38.2 m³ of solvent lies between uptake and product.
4. **Nearer than solvent that only travels.** The strongest guess has no chemistry and nothing fitted. The change of the gas goes through the printed volumes of the rich side: 3.8 m³ that do not mix, then one stirred tank of 16.5 m³. A change of the reboiler's heat drives out as much more or less until the solvent has gone round once, which is one stirred tank of 38.2 m³. Both are counted from FORL's start. Over both gas tests together (root mean square of the two misses) FORL misses by at least 5 in 100 less than this guess.
5. **Less solvent, blind.** In the third test at most 40 in 100, and nearer than each of the six guesses by 5. **Level 4 needs this only if the meter is quiet enough.** The program calculates how far the record's five-minute means scatter about their neighbours: the median of the absolute second differences, divided by 0.6745 and by √6. Below 0.0045 kg/s judgment 5 is needed, and also if too little of the record could be read. Otherwise it is told, and the row says that the meter was too restless for it.
6. **At rest.** Over cases 2 to 10 FORL misses the product by at most 8 in 100 (root mean square), over the four blind ones alone (2 to 5) by at most 8 too, and over all nine by at least 1 in 100 less than each of three guesses: case 1's product for each kilowatt of the reboiler; the share of the CO₂ that case 1 took out; case 1's product itself.
7. **The library.** The Rust plant returns the stamped forecast of every setting and every quarter of a minute within 2 units of its last digit (10⁻⁵ kg/s), on x86-64 and aarch64, and keeps CO₂ and heat to 1 part in 10⁹.
8. **The refinery stays as it is.** No byte of the day's file moves.
- **Told, not judged:** the uptake in all three tests. In the two gas tests the guess that it goes with the gas at once comes within 9 in 100 of ten of the eleven invented plants (31 in the other), so it could hardly tell FORL from a guess. In the third test it moves by only about 0.01 kg/s, and invented plants that differ from FORL's in one thing come out 6 to 87 in 100 apart there. Also told: how far the means lie apart; the guesses' misses in the four blind settings on their own; the misses with an exchanger that ignores the flow.
- **What a pass would prove.** Eleven invented plants went through this judge, each unlike FORL's in one thing and set on case 1 like it.
  - The two gas tests measure **how much solvent lies on the way**. A plant with a quarter less solvent than FORL fails judgment 4, one with half as much fails 1 to 4, one with half as much again fails 2 and 3. With a quarter more FORL still passes.
  - They also see two other things: a third of the speed of uptake and 3.40% CO₂ in the gas fail judgment 4. They do not see half the packing's surface, 29 wt% MEA, 150 kW lost to the air, pipes that mix, or an exchanger that ignores the flow. FORL passes 1 to 4 against each of these five.
  - **Judgment 3 hangs on one guess.** Where judgment 1 holds, hardly any guess but the one stirred tank can still beat FORL there: the other four lie 89 in 100 or more from its forecast.
  - **Noise.** FORL's own forecast and eight of the plants were judged 200 times each as if they were the record, with a meter that wavers for some five minutes at a time. At 0.01 kg/s a perfect model passes 1 to 4 in 88 of 100 draws, at 0.015 in 52, at 0.02 in 13. At 0.01 kg/s a plant with a quarter less solvent passes in 2, with a quarter more in 82, with half as much again in 4, with a third of the speed of uptake in 1.
  - **The third test is weak.** The product moves by only 0.013 kg/s there, nearly all of it with the reboiler's heat. At 0.005 kg/s of wavering a perfect model passes judgment 5 in 78 of 100 draws, at 0.01 in none.
  - **At rest the guess of the same heat for each kilogram is a strong one.** It lies 3.4 in 100 from FORL over the nine settings, so 1 or 2 in 100 decide judgment 6. Two of the eleven plants fail it. If Table 3 prints the product with two decimals, as it does for case 1, the rounding alone makes about 0.4 in 100.
- **What follows.** A new row "Amine plant with MEA, over time" goes to level 4 if judgments 1, 2, 3, 4 and 6 hold, and 5 too unless the meter was too restless for it. It goes to level 3 if 6 holds, and else to level 2. If judgment 4 alone fails, the row says that the solvent's travel explains the answer over time and that FORL's chemistry adds nothing to it. The row names the plant, the misses, the one number set on it, and which settings were not blind. If judgment 5 fails, the row says that the answer to less solvent is not covered. The refinery's own amine units keep their levels whatever comes out here.

## Inputs and dependencies
- RC-33.3 (amine equilibrium), RC-33.40 (water from FrankenSim), RC-33.86 (the form of this rule), RC-33.89.

## Outputs and downstream consumers
- `crates/forl-unitops/src/amine/moving.rs` and MEA in `amine/equilibrium.rs`, their charter entry and tests, `crates/forl-flowsheet/examples/amine_moves.rs`, `scripts/plant/amine_moves_reference.py`, `scripts/plant/read_amine_moves.py`, an e2e script, tables in `tests/fixtures/plant/`, `docs/twin.md`, `docs/delivery/bridge_plan.md`, evidence in `evidence/RC-33.90/`.
- The website can show the solvent travelling in real minutes.

## Acceptance Criteria
- [ ] Judgments 1 to 8 are carried out as written, and a failure is reported as a failure.
- [ ] Rule and forecast are stamped before the product of cases 2 to 10 or any curve of the plant's product or uptake is read.
- [ ] The example says after how many minutes the product has made half and nine tenths of its way when gas, heat or solvent falls by a fifth.
- [ ] The documents say what was set on the plant, which settings were not blind, how far the law of MEA misses, what a pass proves and what it does not cover.

## Gates, statistics and kill criteria
None. This bead holds no §66 gate key and decides no kill. It never asserts a current qualification.

## Test plan
### Unit and property tests
- `cargo test --locked -p forl-unitops --test plant_amine_moves`: CO₂ and heat are kept while everything jumps; the second calculation at rest and in motion; the uptake on the wetted wall; every refusal.
- `cargo test --locked -p forl-unitops --test plant_amine`: MEA's pressures beside the laboratories, and the older amines as before.
### End-to-end scripts
- `scripts/e2e/rc_33_amine_moves.sh OUT`: the test, the second calculation, the stamped forecast from Rust, the example, and planted faults that it must find.
### Logging and evidence
- `log.jsonl` with `ts`, `step`, `check`, `ok`, `seconds` and what was counted; rule and forecast beside their stamps; the log of what was opened when.

## Failure modes, refusals and edge cases
- Hydrogen sulfide over MEA, a loading above 0.8, a temperature outside 298 to 409 K, a flow or size that is not positive and finite, a step longer than a pipe: refused by name, never stretched.
- Dugas measured from 40 to 100 °C and at loadings of 0.23 to 0.50. Below 0.2 and above 0.55 the last value stays, and at the stripper's 120 °C the rate goes on in the law's line.

## Open questions, owner rulings and risks
- Risk: the three tests' gas may have held more or less CO₂ than Table 3's middle.
- Risk: the product's flow meter stands behind a cooler and a drum with a pressure regulator, whose lag FORL does not have.
- Risk: the plant loses heat to the air and holds heat in its steel. FORL has neither. The one number set on case 1 stands for the first.
- Risk: judgment 6 may fail against the guesses. The operators held the share of the CO₂ in cases 6 to 10 by hand, which is what one guess says.
- Risk: one plant is one plant. A Danish pilot plant's logs ([Zenodo 23377661](https://zenodo.org/records/23377661)) are noted as a second judge for a later bead.

## Definition of done
All four criteria met on one commit, evidence recorded on it, the bead closed by the close procedure, README's status block made again.

## Provenance
The paper was fetched on 27 December 2026. Every digit of its text was covered before it was read. Lines were opened by a program that logs them.
