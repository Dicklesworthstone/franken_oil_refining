# RC-33.64 · How wide and how tall the refinery's crude tower is, from its own trays and from towers that stand
> Phase M1 · Reality check 2026-12-22 · Owner crate forl-flowsheet · Priority P1

## Purpose and value
The owner asked on 22 December 2026 for accurate 3D models of a refinery with real data from real sources. FORL's day file gives every tray of both towers its temperature, its vapor and its liquid. It gives no width and no height: the source of the tower prints none, and RC-33.16 showed that ten printed capacity figures do not give one either. A scene must then invent the most visible thing in a refinery. This bead finds the size of a crude tower in two ways, from the vapor on FORL's own trays with a published flooding law, and from the towers whose builders print throughput and width. It holds both against real towers and puts the better one into the day file, called what it is.

## Background and governing rules
- **This is not a blind forecast, and nothing here may be called one.** Four web searches on 24 December 2026, between 23:21 and 23:25 UTC, gave away nearly every answer in their summaries. Known before this rule was written:
  - Rijeka: 600 t/h, 5.6 m internal diameter, over 44 m high, 48 trays, 265 t (Sulzer).
  - Pengerang: 300,000 barrels a day of medium-to-heavy sour crude, 10 m wide, 66 m high, 1,300 t (PETRONAS).
  - Nigeria: 650,000 barrels a day, 112.5 m long, 14.036 by 13.752 m over all, 2,250 t without 536 t of trays (Nairametrics, from the company).
  - Whitegate: four metres inside, 34 single-pass trays (digitalrefining 1001277). **Its throughput is not known.** It stands in the same article and was read only with its digits covered.
  - Visakhapatnam: a crude column of 76 by 9.3 by 9.93 m over all, throughput not seen. Vacuum columns: Moscow 12 m, Sincor 14.5 by 65 m, Visakhapatnam 63.3 by 13.1 by 14.3 m over all, Ponca City 15 ft and later 22 ft, Tyler's top 8 ft and later 10 ft, without their throughputs.
- **A count in my head came before this rule:** 600 t/h on 5.6 m are about 24 t/h for each square metre, and Pengerang at 0.85 t/m3 about 21 to 22. So it is known that one load for all towers will do well. The flooding law has not been calculated for any of these towers. RC-33.16 found that widths between 5 and 11 m follow from it for FORL's first tower, depending on what is assumed.
- **What makes it a test all the same:** the law has no number that is set on a tower's size, every choice stands below before the first calculation, and it must do better than a copy.
- FORL builds and tests run only on `rch` workers and `dsr` build hosts, never on GitHub-hosted runners (AGENTS.md §2).
- Work on `main`; no worktrees or side branches. Never edit another agent's uncommitted files.
- Closing needs the BD-022 evidence triple and a close-time receipt; never close over an open blocker (§72.2 rule 3).

## Scope
A module `width` in forl-flowsheet, figures of the towers, a test, a second calculation without FORL's code, width and height of the crude tower in the day file, a script, and documents. Not here: packed vacuum towers (their width is told from other towers' throughputs where both are printed, and judged by nothing), strippers, reactors, drums and exchangers, the thickness of a shell, and a tray's own drawing.

## Design and contracts
1. **The load of a tray.** Vapor with its steam and liquid as they leave it, at its temperature and pressure, with FORL's own densities. The flow parameter and the speed at which it floods follow Fair's chart as Ujile and Iminabo (2014) print it, equations 10 to 12. The law is used whole, so the surface tension of each tray counts. It comes from Weinaug and Katz with the parachors of RC-33.16's test. The factor for foaming, 0.85 in Ujile's worked column, is left at one, because no source here gives it for a crude tower.
2. **The width** of a tray is the circle whose net area lets the vapor pass at 85 in 100 of that speed. 85 is the most that slides from an AIChE conference of 2016 allow ("Jet and downcomer flood < 85%", [P475188](https://www.aiche.org/system/files/aiche-proceedings/412141/papers/475188/P475188.pdf)). The net area is 0.88 of the circle, as in Ujile's worked column (4.64 of 5.27 m2).
3. **The distance between trays** is that of the same slides' table for two and more passes: 24 inches for a width of 3 to 20 feet, 30 inches above. For a tower with one pass the table says 30 inches from 10 feet on. The width and the distance must fit each other. If neither fits, the larger distance counts.
4. **The tower's width** is that of its widest tray. A real tower is often built in one width for all its trays, or narrower at its ends. The day file gives one width, and the width that each tray needs is told.
5. **Another plant's tower** has the load of FORL's tower times its throughput over FORL's. FORL's is the tower of RC-33.5 (15,300 t a day), because its temperatures are a plant's. Leona's tower and the second tower of RC-33.25 are told. Barrels become tonnes with the density of the crude of RC-33.5, 15,300 t a day in 745 m3 an hour.
6. **The copy.** The throughput for each square metre of a tower, as the geometric mean of the other towers in the judgment.
7. **Height.** 48 trays and 44 m in Rijeka. FORL's height is its own trays times the distance of design 3, plus what Rijeka has beyond its trays at the same distance. One tower sets it, so it is level 1 and called a copy.

## How it will be judged (written before anything was calculated)
1. **The width of Rijeka and of Pengerang** by designs 1 to 5. Allowed: 15 in 100 each.
2. **Nigeria:** the foretold width must lie below 13.752 m, the smaller side of what was shipped, and above 80 in 100 of it.
3. **Whitegate:** the throughput at which a tower of 4.0 m floods, by design 1 at 100 in 100 of flood. Its trays have one pass, so the table gives 30 inches between them for 13 feet. The article's own distance was not seen; if it prints one, that is told beside. The article prints a throughput that the tower reached before its trays were changed, and another at which it flooded afterwards. **The law must not lie below the first by more than 15 in 100.** This is the one number that is still covered.
4. **Against the copy:** the root mean square miss of the width over Rijeka, Pengerang and Whitegate, the last with the throughput that it reached. The law is worth more than a copy only if it misses by less. I expect the copy to win.
5. **Second calculation** in Python from the day file alone: every width within 1 mm.
- **Told, not judged:** the width that each tray needs; what moves the answer (80 in 100 of flood, 18 and 36 inches, 24 for Whitegate, 20 mN/m instead of each tray's own tension, 0.85 for foaming, the other two crude towers of FORL, 0.80 and 0.90 for the net area); heights; what one square metre of each vacuum tower carries where a throughput is printed; and the weights, for a scene.
- **What follows.** If 1 to 3 hold, the row "Width of a crude tower" gets level 2, and level 3 if 4 holds as well. If one of 1 to 3 fails, it is level 1. **The day file gets the width of whichever does better in 4**, the law or the copy, and says which it is.

## Inputs and dependencies
- RC-33.5 and RC-33.25 (two crude towers), RC-33.16 (the flooding law's equations and figures), RC-33.51 and RC-33.62 (Leona's tower and its day), RC-33.63 (the train in the same day file).

## Outputs and downstream consumers
- `crates/forl-flowsheet/src/width.rs`, `crates/forl-flowsheet/tests/tower_width.rs`, `scripts/plant/tower_width_reference.py`, `scripts/e2e/rc_33_tower_width.sh`
- new rows in `tests/fixtures/plant/`, `docs/twin.md`, `crates/forl-flowsheet/CONTRACT.md`, `docs/delivery/bridge_plan.md`, evidence in `evidence/RC-33.64/`
- The website's session draws the crude tower with this width, height and distance between trays instead of invented ones.

## Acceptance Criteria
- [ ] Judgments 1 to 5 are carried out as written, and a failure is reported as a failure.
- [ ] No document calls this a blind forecast, and each says what was known before.
- [ ] Every number in the library has its source or is called a fit, and every figure used stands in the figures' table with its source.
- [ ] The day file has the crude tower's width, height and distance between trays with their level and origin, and no older statement is left standing that there is none.

## Gates, statistics and kill criteria
None. This bead holds no §66 gate key and decides no kill. It never asserts a current qualification.

## Test plan
### Unit and property tests
- `cargo test --locked -p forl-flowsheet --test tower_width`: the judgments, Ujile's worked example, a load twice as large on an area twice as large, a tray without vapor, and refusals outside the chart.
- `cargo test --locked -p forl-flowsheet --test crude_state` holds the day file.
### End-to-end scripts
- `scripts/e2e/rc_33_tower_width.sh` runs the test, the second calculation and the figures' check, and plants one fault for each of them.
### Logging and evidence
- One JSON line per check with `ts`, `check`, `ok` and what was counted.

## Failure modes, refusals and edge cases
- A flow parameter or a distance outside the chart is refused with code 106 and never stretched.
- A builder's "width" may be outside or inside, or hold nozzles and saddles. Which one it is stands in the figures' table. Only Rijeka and Whitegate print an inside diameter.
- A refinery's capacity is not always its tower's. Where the source names only the refinery, the figure says so.
- Pengerang and Nigeria may split their crude before the tower. No source that is open here says how.

## Open questions, owner rulings and risks
- No owner's ruling is asked for here. Press releases and trade articles give single numbers with their source; nothing is copied.
- The risk is that the sample is small, and that all of it was built by the same rules of thumb. Then a copy is as good as physics, and the document says so.

## Definition of done
Every criterion above is met, or amended openly in this text, with its evidence in `evidence/RC-33.64/`. The whole suite is green on the commit or on one with the same code, and a close-time receipt exists. A law that misses its limit and is told as a miss does not keep the bead open. A refusal-only path never closes it.

## Provenance
The owner's wish of 22 December 2026 for a far more detailed and realistic twin; RC-33 in `docs/delivery/bridge_plan.md`. Not a §72 plan row: if the owner adopts it into the plan, add the row in `planning/plan_parts/` and regenerate.
