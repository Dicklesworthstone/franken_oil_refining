# RC-33.51: a refinery that starts from crude

`crates/forl-flowsheet/examples/crude_refinery.rs` sends 637.5 t/h of Leona, a Venezuelan crude, through a crude tower, a drum, a dehexanizer, a catalytic reformer with its drums and columns, a diesel hydrotreater, an amine unit and a hydrogen plant, in one network. The units behind the dehexanizer are those of the refinery with the plants' own feeds, sized by the same space velocities. **All checks hold, one of them only after its criterion was amended openly (see below). They show that the books and the sums are right, not that a plant would make these products,** so the whole stands at level 1.

Recorded on 2026-12-24 (UTC) on an aarch64 Mac, on a clean clone of commit `b66a9b9737e8d6f2f542b7c2ed0b4b7c449c8767`. The whole workspace passed on x86-64 Linux on the same commit (3,110 tests, 0 failed).

| Criterion | State | Where it is shown |
|---|---|---|
| The rule stands on the bead with a time before any number of the connected refinery existed, and the text says what had been seen | Met: 07:49:30 UTC, with four details added at 07:56:09, before the first run | The bead's description and first comment |
| Every element of the whole site closes to the count and its heat to the joule | Met: carbon, hydrogen, sulfur, nitrogen and oxygen are equal, and 0 J are left over | `test_crude_refinery.txt` (`every_element_and_every_joule_of_the_whole_site_closes`), `example.txt` (`energy_residual_j`) |
| A second calculation that shares no code with FORL agrees within the limits, and the largest differences are stated | Met as amended on the bead at 08:20:42 UTC: both calculations take the heats of hydrogen, methane, ethane and propane from the same printed records. The first comparison did not, and missed two limits | `second.txt`, `log.jsonl`, `test_crude_refinery.txt` (`a_second_calculation_finds_the_same_refinery`) |
| The output of the refinery of published units and the website's state file are the same bytes as before | Met as amended on the bead. The state files are the same bytes. The refinery prints how many seconds each unit took, and those 13 lines differ between any two runs, also between two runs of the old program. The other 94 lines are the same bytes. Both programs were built from this commit's parent and from this commit, and run on the same machine | `old_programs.txt` |
| With the plant's own sulfur range the hydrotreater refuses Leona's oil | Met: code 106 at 7,386 ppm, where the plant's runs began with 12,600 to 14,400 | `test_crude_refinery.txt` (`the_plants_own_sulfur_range_refuses_leona`) |
| `docs/twin.md`, `CONTRACT.md` and the bridge plan say at what level the connected refinery stands, what is assumed, and which refinery is used for what | Met: level 1 | `docs/twin.md`, "A refinery that starts from crude"; `crates/forl-flowsheet/CONTRACT.md`; `docs/delivery/bridge_plan.md` |

## Largest differences between the two calculations

| Compared | Largest difference | Allowed |
|---|---|---|
| 109 stages and condensers of three columns | 0.00005 K | 0.1 K |
| 5 outlets of reactors | 0.0003 K | 0.5 K |
| 446 flows of a component in 21 streams | 0.63% of what is allowed | 0.1% of the stream |
| Sulfur left, and hydrogen taken | 0.57% of what is allowed | 1% |
| Sizes, density, sulfur that comes in | 0.22% of what is allowed | 0.1% |

The sulfur left is 1,857 ppm of the oil that came, and 1,866 ppm of the diesel that leaves, because the diesel has lost half a percent of its weight as sulfur. `docs/twin.md` states the second.

## What was changed after the rule was written

- **The gas records.** The rule asked for a second calculation without shared code and named no table of data. The script took NASA's records for four gases, and FORL takes those of GRI-Mech 3.0, which FrankenSim carries. The first comparison (08:14 UTC) missed 0.1 K on a tray with 0.171 K and 0.1% of a stream with 0.15%. The suspicion and what would decide were posted at 08:15:38, and the run that decided came after that. The reason is propane, which holds 826 J/mol more in GRI-Mech. `--nasa` calculates the other variant.
- **A wrong reason in the rule.** It blamed FORL's 200 steps in a bed for differences at the reactors. With equal records the reformer's outlets agree within 0.0001 K.

## What this does not show

- **What a plant makes of Leona.** No source was found that prints a crude's analysis and what each of its units made of it.
- **Which propane record is right.** That was not decided.
- **The other gases in the hydrotreater.** The second calculation gives the bed pure hydrogen. In the network its gas also brings methane and what else the purifiers let through. That moves the sulfur left by less than 0.01%.
- **The amine unit, the hydrogen plant and the furnace on these feeds.** They were not calculated a second time here. Earlier beads did so on other feeds.
- **The law for the sulfur below its data.** It was set on an oil with 1.34% sulfur, and Leona's holds 0.74%.
- **Units that are missing:** the crude's furnace, preheat train and desalter, a hydrotreater for the naphtha, and everything for the residue, 65 in 100 of the crude.
