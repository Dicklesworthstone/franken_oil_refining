# RC-33.77 · The pumps of a crude and vacuum unit: sixteen of a real design foretold one by one before its list of powers is read
> Phase M1 · Reality check 2026-12-22 · Owner crate forl-flowsheet · Priority P1

## Purpose and value
The owner asked on 22 December 2026 for a twin with real physics and real data, and for no older versions that linger. RC-33.75 gave FORL fourteen pumps. Its crude and vacuum unit needs 0.53 kWh for a tonne of crude with them, and Taranto's took 6.01 in 2005. What is missing most are the pumps that turn liquid around inside the unit: the reflux and the pumparounds of both towers, and the products that go to tanks. This bead adds them. No pump of a refinery has judged FORL's laws yet. The designer of a new crude and vacuum unit for Taranto lists the power of every pump by name, and that list judges here, pump by pump.

## Background and governing rules
- **What FORL has.** The day file holds flow, temperature and pressure of the reflux of both towers, of four pumparounds and of every side draw. No row says what drives them.
- **The laws** are those of RC-33.75: the least efficiency of new water pumps by Regulation (EU) No 547/2012 at an index of 0,40, and of motors of class IE3 by Regulation (EU) 2019/1781. Nothing about them changes in this bead. They missed the meters of Zambia's waterworks by 38 in 100, always too low, and the loads of 23 designed power plants by 18 in 100 with one slipped table set right.
- **The rival** is DOE's 70% for every pump and motor together (Pumping System Sourcebook, 2006).
- **The judge, every number covered.** The design of a new crude and vacuum unit for Eni's refinery in Taranto, which Italy's environment ministry published as document 3946. Snamprogetti drew its process.
  - The stream table on Urals crude: 151 named streams with flow, density, temperature and pressure.
  - Eight process drawings (documents 3952 to 3959) with the names of machines and streams.
  - The list "Consumo Utilities": the electric power that each pump takes, and the unit's total.
- **It is a design, not a meter.** The document calls the list provisional.
- FORL builds and tests run only on `rch` workers and `dsr` build hosts, never on GitHub-hosted runners (AGENTS.md §2). Work on `main`; no worktrees or side branches. Never edit another agent's uncommitted files.
- Closing needs the BD-022 evidence triple and a close-time receipt; never close over an open blocker (§72.2 rule 3).

## What is known already
- By counting covered digits: 16 pumps take ten kilowatts or more, and which ones. Twelve take three digits: crude to the desalter, crude behind it, the three pumparounds of the atmospheric tower, gas oil, atmospheric residue, unstabilized naphtha, the stabilizer's reflux, vacuum residue, and the two pumps of the vacuum tower that also serve its pumparounds. Four take two digits: kerosene, heavy naphtha, light naphtha, and water of one desalter stage. The others take less than ten. The total has four digits.
- Charge, density, yields and cuts of this design have been in FORL since a year of Taranto was foretold from its crude (RC-33.27).
- The names of the streams and of the machines on the drawings were read on 26 December 2026. No value was.

## Scope
In: pumps for the reflux and the pumparounds of FORL's two towers and for the products of its crude and vacuum unit that no pump lifts yet, hour by hour, and the turbine's account with them.
Out: fans, the cooling of condensers and products, desalter, tracing, lights, the pumps that other units have inside, part load, thick oils. They are named in the documents as missing.

## Design and contracts
1. **Which streams belong to a pump of the judge.** A pump stands between two streams of one family, by their letters, that carry the same flow, of which the later one has the higher pressure. The drawings must agree. The pairs are written down and stamped with the forecast. A pump whose pair cannot be told is named there and left out, before any power is read. Where one pump serves two streams, its flow is their sum.
2. **Flow, density and rise in pressure** come from those two streams. The density is that of the stream before the pump. Of a pair "A/B" one runs and one stands by.
3. **Power** is that of RC-33.75's `Lift`, without any change to a constant.
4. **FORL's own pumps.** Each new pump draws from its tower at the pressure of its tray, which the day file holds. The pressure behind it is a copy: the rise that the same service has in the judge's stream table. That is a setting of a plant, and its row says so.
5. **The turbine's account** gets the new pumps in the sum that is there already.

## How it will be judged (written before the pumps exist)
Opened after this rule is stamped, as settings: the stream table and the text on pressures. Covered until FORL's numbers are stamped: every power of the list and every total.
1. **Pump by pump, blind.** For each of the 16 pumps that take ten kilowatts or more and whose pair can be told, FORL foretells the power. The root mean square of the misses is at most 15 in 100.
2. **Better than the rival** over the same pumps.
3. **The sum, blind.** The sum over the same pumps is within 10 in 100 of the list's.
4. **Enough of them.** At least 12 of the 16 pumps can be told. With fewer, 1 to 3 count as failed.
5. **Books:** in each of the 24 hours the shaft power of each pump equals the volume times the rise in pressure over its efficiency, and the sums equal the rows that name them, to one part in 10⁹.
6. **Second calculation** in Python without FORL's code: every power within 1 in 10⁴, for the judge's pumps and the 24 hours.
7. **Nothing else moves:** of the older day file only the sum of the pumps and what the turbine has left change.
8. **Time:** the 24 hours take at most a tenth longer than before.
- **Told, not judged:** the pumps below ten kilowatts; what fans, desalter and lights take of the list; FORL's crude and vacuum unit for a tonne of crude beside the design and beside Taranto in 2005; all pumps with the constants for an index of 0,10.
- **What follows.** "Pumps and their motors" stands at level 2 if 1 to 6 hold, else it stays at level 1. Level 3 is out of reach here: the judge is a designer's calculation, and the meters of RC-33.75 stay missed whatever the list says. The rises behind FORL's own pumps are copies.

## Inputs and dependencies
- RC-33.75 (pumps), RC-33.62 (day file), RC-33.73 (turbine), RC-33.76 (checks).

## Outputs and downstream consumers
- more pumps in `crates/forl-flowsheet/examples/pumps/`, their rows in `examples/crude_state.rs`, a test, more of `scripts/plant/pumps_reference.py`, an e2e script, new rows in `tests/fixtures/plant/`, `docs/twin.md`, `docs/delivery/bridge_plan.md`, evidence in `evidence/RC-33.77/`
- The website session gets the new pumps with pressures and power.

## Acceptance Criteria
- [ ] Judgments 1 to 8 are carried out as written, and a failure is reported as a failure.
- [ ] The pairs of streams and FORL's powers for the judge's pumps are stamped before any power of the list is read.
- [ ] Every number in the library has its source or is called invented, and every figure used stands in the figures' table with its page.
- [ ] The documents say what of the unit's electricity is still missing: fans, cooling, desalter, lights.

## Gates, statistics and kill criteria
None. This bead holds no §66 gate key and decides no kill. It never asserts a current qualification.

## Test plan
### Unit and property tests
- `cargo test --locked -p forl-flowsheet --test unit_pumps`: the judgments, the pairs of streams, and what a pump without a rise in pressure does.
### End-to-end scripts
- `scripts/e2e/rc_33_unit_pumps.sh OUT [DAY]`: the test, the second calculation, planted faults that both must find, and the day.
### Logging and evidence
- `log.jsonl` with `ts`, `step`, `check`, `ok`, `seconds` and what was counted; rule, pairs and forecast beside their stamps; the log of what was opened when.

## Failure modes, refusals and edge cases
- A pair whose pressure does not rise: no pump stands there, and the forecast says so.
- A pump above the regulation's range of 150 kW or 16 bar: the law is stretched, as in RC-33.75, and each such pump is named.
- An efficiency that is not above zero is refused (110 or 106, as RC-33.75's `PumpError`).

## Open questions, owner rulings and risks
- The drawings carry the designer's notice of property. Numbers are taken with their source, and no drawing enters the repository.
- Risk: the table's streams were calculated for one crude, and the list may be for another load. If the text shows that before the forecast, the rule's reading is told there.
- Risk: many designers print the motor's rated power, which is greater than what the pump takes. The list says "absorbed". If the numbers look rated afterwards, that explains a miss and does not mend it.

## Definition of done
All four criteria met on one commit, evidence recorded on it, the bead closed by the close procedure, README's status block made again.

## Provenance
Ministry document 3946 (va.mite.gov.it), found for Taranto's year (RC-33.27); its list of powers was noticed on 26 December 2026 while RC-33.75 was tested. The owner asked for a twin "with truly real physics" and "with REAL data from REAL sources" (RC-33).
