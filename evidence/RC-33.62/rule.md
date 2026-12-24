# RC-33.62 · A day of the refinery that starts from crude, in one file for a 3D scene, with both towers tray by tray
> Phase M1 · Reality check 2026-12-22 · Owner crate forl-flowsheet · Priority P1

## Purpose and value
The owner asked on 22 December 2026 for a far more ambitious, detailed and realistic digital twin: real physics, real data, and 3D scenes that behave like a refinery. Two files feed scenes today. One is a refinery that buys its naphtha and diesel and has no crude tower (RC-33.7). The other is a single crude tower on a paper's crude (RC-33.15). Since RC-33.60 FORL has a refinery that takes crude through a crude tower, a vacuum tower, a coker and a cracker down to its products, and no scene can draw it. This bead writes its state over a day: every stream, both towers tray by tray, the dehexanizer stage by stage, the coker's drum, the cracker with its circulating catalyst, and all that stood in the older file.

## Background and governing rules
- **A scene may draw only what is in a state file**, and it shows the level of the model behind each number (RC-33.7). A number that nobody computed is an empty cell.
- **What has been seen before this rule was written.** The refinery's hour without changes (RC-33.60), the older state files, and the 35 runs of the cracker in Burgas. A first program for this file is running while this is written. Nothing of its output has been read.
- FORL builds and tests run only on `rch` workers and `dsr` build hosts, never on GitHub-hosted runners (AGENTS.md §2).
- Work on `main`; no worktrees or side branches. Never edit another agent's uncommitted files.
- Closing needs the BD-022 evidence triple and a close-time receipt; never close over an open blocker (§72.2 rule 3).

## Scope
One example that writes the file, the rows and trays that it shares with the two older examples, a checker without FORL's code, a test, a script, and documents. Not here: the scene itself (the website's session draws), a motion between two hours, sizes that no source prints, the fractionators behind coker and cracker, and a gas plant.

## Design and contracts
1. **The format** is `forl.plant-state` 1, as RC-33.7 wrote it down. New header keys: `run` (which dated run a unit follows in an hour) and `oil` (density and boiling range of each oil). A new kind of source, `table:FILE/COLUMN`, is printed like a figure. No reader of the older files has to change, and those files stay the same to the byte.
2. **The day.** Twenty-four hours, each solved in full. Every hour a fifth of a percent more diesel is drawn from the crude tower than in the hour before: invented, as in RC-33.15. The cracker takes temperatures, steam and yields of the first 24 dated runs of the plant in Burgas, one for each hour. Those runs lie one to eight weeks apart, and that they follow one another in hours is a choice that the file tells.
3. **Reactors and circuits keep their size**, the one that the usual hour asks for.
4. **Two layers.** The refinery's ledger counts molecules and oils in whole micromoles. The towers count slices of the crude's boiling curve in kilograms. A tower's product appears in both: as the refinery's stream behind its cooler, and as the tower's own stream before it. Their heats have different zeros, and so different names: `enthalpy` and `heat_content`.
5. **The heaters and coolers of the towers** are worked out from the towers' own heats: what warms the crude from 30 °C and the residue from 38 °C to the flash zone, and what cools all products to 38 °C.
6. **The cracker's catalyst** follows from the heat that the riser takes up and the plant's temperatures of bed and riser, as the test of RC-33.60 counts it.

## How it will be judged (written before the file was read)
1. **The books.** In every hour every element of every unit closes to the count, and heat and work to 0 J, worked out by a reader that shares no code with FORL.
2. **The trays.** Kilograms and heat over every tray, stripper, condenser and cooler of both towers close within 1 part in 10^9 of what the tower takes in.
3. **Two layers, one tower.** Each product weighs the same in both layers but for what the file names as moved, within 1 part in 10^9 of the feed. **And the heats agree:** all heat that the tower's layer puts in and takes out, summed, against the heat that the refinery's ledger books for the unit. The two use different records for the light molecules and different zeros. Allowed: 1 in 100 of what the tower's heater gives, in every hour, for each of the two towers. I expect it to hold and have calculated nothing.
4. **Printed numbers.** Every number that names a figure or a run is that figure or that run.
5. **An hour depends on no other.** Solved alone it gives the same bytes, and two runs of the whole day do.
6. **The older files** stay the same to the byte, but for the last digits that RC-33.61 moves in the columns.
- **Told, not judged:** how much each hour moves the towers and the cracker, the rows and empty cells, the time that a day takes.

## Inputs and dependencies
- RC-33.7 and RC-33.15 (the format and its checker), RC-33.60 (the refinery from crude), RC-33.61 (columns that settle fast enough for 25 solutions).

## Outputs
- `crates/forl-flowsheet/examples/crude_state.rs`, `crates/forl-flowsheet/examples/state/rows.rs`, `crates/forl-unitops/examples/state/tower.rs`
- `scripts/plant/check_state.py`, `crates/forl-flowsheet/tests/crude_state.rs`, `scripts/e2e/rc_33_crude_day.sh`
- `docs/twin.md`, both `CONTRACT.md`, `docs/delivery/bridge_plan.md`, evidence in `evidence/RC-33.62/`

## Acceptance Criteria
- [ ] Judgments 1 to 6 are carried out as written, and a failure is reported as a failure.
- [ ] Every row names its source, and every unit has the level that `docs/twin.md` gives it.
- [ ] The checker finds one planted fault for each of its checks.
- [ ] The file says which of its numbers are invented, among them the pace of the cracker's runs.
- [ ] `docs/twin.md` says what a scene can draw from this file, what is not in it and why, and which file is for what.

## Gates, statistics and kill criteria
None. This bead holds no §66 gate key and decides no kill. It never asserts a current qualification.

## Test plan
### Unit and property tests
- `cargo test --locked -p forl-flowsheet --test crude_state`: levels, equal rows in every hour, an hour by itself, the cracker's runs, fixed sizes, empty cells.
- `cargo test --locked -p forl-flowsheet --test plant_state` and `cargo test --locked -p forl-unitops --test plant_crude_state` hold the older files.
### End-to-end scripts
- `scripts/e2e/rc_33_crude_day.sh` writes the day twice, checks it, and plants the faults.
### Diagnostic logging
- One JSON line per check with `ts`, `check`, `ok` and what was counted.

## Failure modes and edge cases
- A reader could add `enthalpy` and `heat_content`. They have different names, and the header says so.
- The books know no liquid butane, so the crude's butane is priced as a gas although it lies in the liquid.
- A plant takes most of the crude's heat from its hot products. The file's heater holds both, since no source prints how they are divided.
- An hour in which a unit refuses ends the whole file with the hour's number. No row is left out silently.
- More diesel means less gas oil for the cracker. A reactor of fixed size then converts another share, and the file shows it.
