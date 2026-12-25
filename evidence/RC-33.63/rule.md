# RC-33.63 · The crude is warmed by what leaves the towers: a preheat train, set on one refinery and judged on two others
> Phase M1 · Reality check 2026-12-22 · Owner crate forl-flowsheet · Priority P1

## Purpose and value
The owner asked on 22 December 2026 for a far more ambitious, detailed and realistic digital twin: real physics, real data, and 3D scenes that behave like a refinery. In FORL's refinery from crude the oil enters its heater at 30 °C, and water and air cool every product of both towers. No refinery works so. Before the heater the crude passes a chain of exchangers and takes the heat of the products, the pumparounds and the residues. That chain is the largest group of equipment around a crude tower, it decides how much fuel the heater burns, and a scene without it is wrong at first sight. This bead builds the chain, sets its one free number on a refinery in Gothenburg, and foretells the heater's inlet at refineries in Suez and in South Africa.

## Background and governing rules
- **What has been read before this rule was written.** The three sources below with every digit covered: titles, row names, equations, and how many digits a number has. Of FORL's own data the crude tower of 15,300 t/day is known (RC-33.5, Radu and others 2022), whose desalter runs at 145 °C and whose heater takes the crude at 221 °C. That crude heaters are often fed at somewhere between 200 and 300 °C is general knowledge and was known.
- **The refinery that sets the number.** C. Andersson, master's thesis, Chalmers 2025, on St1's refinery in Gothenburg: for each exchanger of the train both temperatures and the heat capacity rate of both sides. Some temperatures come from sensors, some from an infrared thermometer on the outside of the pipe, which gives "a general idea" in the thesis's own words. That is enough to set a number and too little to judge one.
- **The refineries that judge.** Abo-mousa and others 2023 (Suez Oil Petroleum Company; streams and the drawing of the train in the supplement, the heater's inlet in the paper). The paper prints two columns, the plant's own state ("base case") and the same state as a commercial simulator gives it. **The plant's own column judges.** The authors simulated the plant before they printed its streams, so some of the stream table may be calculated, and the document will say so. J. J. Mammen, master's thesis, CPUT 2014 (a South African refinery; temperatures and heats from the process flow sheet, so a design and not a measurement, and it will be called that).
- FORL builds and tests run only on `rch` workers and `dsr` build hosts, never on GitHub-hosted runners (AGENTS.md §2).
- Work on `main`; no worktrees or side branches. Never edit another agent's uncommitted files.
- Closing needs the BD-022 evidence triple and a close-time receipt; never close over an open blocker (§72.2 rule 3).

## Scope
A module `train` in forl-flowsheet, figures of the three refineries, a test, a second calculation without FORL's code, the train in FORL's refinery from crude and in its day for a scene, a script, and documents. Not here: fouling over months (the thesis plots it, a bead of its own), pressure drop, the drum that takes light gases off between two parts of the train, the area of an exchanger, and the exchangers of other units. The thesis prints the geometry of five shells, and a law for one shell could have been judged on it. That is given up here: the temperatures of those shells stand in the table that this bead opens, and an infrared thermometer is too rough a judge.

## Design and contracts
1. **One exchanger** is a counterflow exchanger with a number of transfer units N, counted on the side with the smaller heat capacity rate. Its heat follows from N, both rates and both inlet temperatures by the textbook law for counterflow. No side can pass the other's inlet temperature. **What counts as one exchanger** is a place where one hot stream meets the crude, as the plant prints it in one row or one box: a group of shells that the plant prints as one is one, however many shells it has, and single shells that it prints apart are several.
2. **The train** is the plant's own arrangement: which hot stream meets the crude where, which hot stream passes two exchangers one after the other, and where the crude is split. This is an input, read from the plant's table or drawing. A split without printed shares is an equal one. Heat capacity rates are the plant's own numbers. Hot streams that meet no crude are left out. A hot stream that meets the crude twice enters the second exchanger as the first one leaves it, as calculated. If it warms something else before or between, it enters with the temperature that the plant prints there. At a desalter or a drum the crude's temperature changes by as many kelvin as the plant prints between the exchangers on both sides of it. Where a plant prints how much vapor leaves at a drum, the crude's heat capacity rate falls by that share of its mass; where it prints two rates, both are used.
3. **One number for all.** Every exchanger has the same N. It is set once, so that the last exchanger in Gothenburg gives the crude the temperature that the thesis prints there. Everything else in Gothenburg is then a result. If no N reaches that temperature, N is the one with the least root mean square miss over all temperatures of the crude in that train, and this is told as a failure of the law.
4. **In FORL's refinery** the hot streams are those that the two towers' trays give: kerosene, both diesels, gas oil, the pumparounds, both vacuum gas oils and their pumparounds, and the vacuum residue. The atmospheric residue goes hot to the vacuum tower's heater. The crude meets them in the order of their temperatures, with Gothenburg's N. The oils' heat follows FORL's own records over the whole range and not a constant capacity, so an exchanger is counted in steps. Heat is booked in whole joules, taken from one stream and given to the other.
5. **The desalter** stands behind the exchanger that first brings the crude to the temperature at which Gothenburg's stands. The order of the streams stays the same. Its own losses are left out.

## How it will be judged (written before any digit was read)
1. **Suez, the way without a naphtha stabilizer.** The heater's inlet, foretold with Gothenburg's N from the hot streams' rates and inlet temperatures and the crude's. Allowed: 15 K. **And it must beat three rivals:** the heater's inlet of Gothenburg; the hottest stream's inlet less the distance that Gothenburg has there; and the same share of the most heat that the crude could take from these hot streams without a temperature crossing anywhere, if exchangers cost nothing (pinch analysis with no smallest difference).
2. **Suez, the way with a stabilizer:** the same.
3. **South Africa:** the same, as a comparison with a design.
4. **Each exchanger of the two judges:** the heat of each one foretold, as root mean square of the misses in 100 of the train's mean heat per exchanger. Allowed: 40. The rival gives every exchanger the same heat, the foretold sum divided by their number, and must be beaten. I expect this one to be hard, since real exchangers are not all of one size.
5. **FORL's refinery.** Heat closes to 0 J, no exchanger lets heat run from cold to hot, and a second calculation in Python gives every temperature within 0.01 K.
- **Told, not judged:** N; each exchanger of Gothenburg; the 145 and 221 °C of the tower of RC-33.5, which were known before; how much less heat FORL's heaters need, and what that means in fuel.
- **What follows.** If 1 and 2 hold and beat the rivals, the train is level 3. If only some of them do, level 2 at most. If neither holds, level 1, and FORL's refinery uses it all the same, with its miss written beside it.

## Inputs and dependencies
- RC-33.60 (the refinery from crude), RC-33.62 (its day, tray by tray), RC-33.54 (the vacuum tower).

## Outputs and downstream consumers
- `crates/forl-flowsheet/src/train.rs`, `crates/forl-flowsheet/tests/preheat_train.rs`, `scripts/plant/preheat_train_reference.py`, `scripts/e2e/rc_33_preheat_train.sh`
- new rows in `tests/fixtures/plant/`, `docs/twin.md`, `crates/forl-flowsheet/CONTRACT.md`, `docs/delivery/bridge_plan.md`, evidence in `evidence/RC-33.63/`
- The website's session draws from the state file: the exchangers with both temperatures at each end.

## Acceptance Criteria
- [ ] Judgments 1 to 5 are carried out as written, and a failure is reported as a failure.
- [ ] Every number in the library has its source or is called a fit, and every figure used stands in the figures' table with its page.
- [ ] FORL's refinery from crude and its day for a scene have the train, and no older number is left standing in the documents beside a new one.
- [ ] `docs/twin.md` says which arrangement is the plant's, which is FORL's own, and what the train leaves out.

## Gates, statistics and kill criteria
None. This bead holds no §66 gate key and decides no kill. It never asserts a current qualification.

## Test plan
### Unit and property tests
- `cargo test --locked -p forl-flowsheet --test preheat_train`: the judgments, the law's ends (N of zero, equal rates, a rate of zero), no crossing of temperatures, heat to the joule, a stream that passes two exchangers.
- `cargo test --locked -p forl-flowsheet --test crude_refinery --test crude_state` hold the refinery and its day.
### End-to-end scripts
- `scripts/e2e/rc_33_preheat_train.sh` runs the test, the second calculation and the figures' check, and plants one fault for each of them.
### Logging and evidence
- One JSON line per check with `ts`, `check`, `ok` and what was counted.

## Failure modes, refusals and edge cases
- A hot stream colder than the crude where they meet: the exchanger passes nothing and says so. Heat never runs backwards.
- The crude begins to boil in the last exchangers. The plants' constant rates leave that out, FORL's own records do too, and the document says so.
- The plants print rounded temperatures. The misses are told with the rounding beside them.
- A drawing can be read in two ways. The reading stands in the figures' table with a note, before the forecast is laid beside the answer.

## Open questions, owner rulings and risks
- No owner's ruling is asked for here. The paper on Suez is CC BY-NC-ND, and the two theses print no licence. So single numbers are taken with their source, and no table or drawing is copied.
- The risk is that one number is too little for three refineries of different age. Then the rule says so, and the number per kind of stream would need a rule of its own.

## Definition of done
Every criterion above is met, or amended openly in this text, with its evidence in `evidence/RC-33.63/`. The whole suite is green on the commit or on one with the same code, and a close-time receipt exists. A forecast that misses its limit and is told as a miss does not keep the bead open. A refusal-only path never closes it.

## Provenance
The owner's wish of 22 December 2026 for a far more detailed and realistic twin; RC-33 in `docs/delivery/bridge_plan.md`. Not a §72 plan row: if the owner adopts it into the plan, add the row in `planning/plan_parts/` and regenerate.
