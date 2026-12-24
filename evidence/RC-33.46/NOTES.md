# RC-33.46: the real drum and recontactor behind the reformer of the example refinery

The refinery of published units no longer has a perfect separator behind its reformer. The drum and the two recontacting steps of RC-33.45 stand there, calculated with FrankenSim's equation of state. From the naphtha alone, the network gives a recycle gas that misses the plant's by 1.50 mol in 100 and a hydrogen-rich gas that misses it by 0.46, where 2.0 were allowed, and 165.6 t/h of liquid for 163.5 (+1.3%, 5% allowed). The perfect separator misses by 2.17 and 7.42. All of the rule holds. This was no blind test: the plant's analyses and the result of RC-33.45 were known before the rule was written, so no level rises.

Tested on 2026-12-24 (UTC) on x86-64 Linux, on a clean clone of commit `ef0e8ecf6ba970a5c638cc9e9619a8ebd0423534`. The whole workspace passed on `03821e1` (3,055 tests, 0 failed), the same change on an earlier main; three counts of the state file in `docs/twin.md` were brought up to date after that. It was not run on aarch64.

| Criterion | State | Where it is shown |
|---|---|---|
| The rule stands on the bead with a time before any drum was calculated with the outlet of FORL's own reformer, and says that the answers were known | Met: rule 03:19:07 UTC, first score 03:49 | The bead's description and first comment |
| The perfect separator behind the reformer is gone from the example, and nothing still calls it the current model | Met. It stays in one test, as the rival | `e2e_rc_33_published_refinery.txt`, `docs/twin.md` |
| The network settles, and every element and every joule is accounted for over each new unit | Met: 209 passes, 0 J left over | `e2e_rc_33_published_refinery.txt`, `test_published_units.txt`: `every_element_and_every_joule_is_accounted_for`, `a_drum_loses_nothing_and_refuses_what_it_does_not_know` |
| A second calculation that shares no code with FORL gives the same three drums from the reactors' outlet | Met for 3,072 numbers over 24 hours: at most 3.0e-11 of a stream's moles and 2.4e-10 of a step's heat apart. Both read the same constants | `network.txt` |
| Each new substance is held against measured vapor pressures, and the misses are stated | Met: ethylcyclohexane within 1.3%, n-propylcyclohexane within 2.3%, n-butylcyclohexane within 1.6%, and that one only at 1 bar | `test_hydrocarbons.txt`, `pure.txt` |
| The score follows the rule | Met: it holds | `test_published_units.txt`: `the_gases_from_the_naphtha_alone_against_the_plants` |
| The rows of the state file that the website reads keep their names and units | Met: no row changed its name or unit. The product "reformate" now leaves from `REFOIL.0`, where it left from `REFSEP.0` | `changed_rows.tsv`, `e2e_rc_33_state.txt` |
| The documents say what changed, what is still perfect and what is invented | Met | `docs/twin.md`, "One refinery out of ten of them"; `crates/forl-flowsheet/CONTRACT.md`; `docs/delivery/bridge_plan.md` |

## Numbers

| Share, mol% | Hydrogen | Methane | Ethane | Propane | Butanes | Pentane and heavier | Mol in the wrong place among 100 |
|---|---|---|---|---|---|---|---|
| Recycle gas, plant | 86.72 | 2.61 | 2.86 | 3.34 | 2.80 | 1.67 | |
| FORL | 87.98 | 2.39 | 2.64 | 3.59 | 1.89 | 1.51 | 1.504 |
| Perfect separator | 86.93 | 2.27 | 2.70 | 4.51 | 3.58 | 0 | 2.166 |
| Hydrogen-rich gas, plant | 94.06 | 2.40 | 1.78 | 1.10 | 0.50 | 0.16 | |
| FORL | 94.52 | 2.32 | 1.58 | 1.10 | 0.34 | 0.15 | 0.457 |
| Perfect separator | 86.93 | 2.27 | 2.70 | 4.51 | 3.58 | 0 | 7.421 |

Reported beside it, as the rule asked:

- **With the pentanes alone** the recycle gas would miss by 2.266 and fail, and the hydrogen-rich gas by 0.525.
- **The reactors:** the four beds end at +0.18, −0.63, −0.65 and −0.58 K against the loop with the perfect separator. Hydrogen made is 2,797.7 kmol/h instead of 2,807.6.
- **Heat and work** of the three steps: −107.09, −0.21 and −2.91 MW.
- **Seconds:** 21 to 22 on a busy machine, where the same run took 19.9 s before.

`changed_rows.tsv` lists the 550 rows of the state file's first hour that have another value than before. 201 rows are new, for `RECONTACT1`, `RECONTACT2` and `REFOIL`, and none is gone.

## What this does not show

- **That the reformer and its drums foretell a plant.** The analyses were known, and the reformer's three factors were set on this same unit.
- **Which count the plant's analyzer uses.** The verdict on the recycle gas depends on it.
- **The plant's own temperatures and pressures.** Those of the drums, and the hydrogen that goes round, are what the author entered in a simulator. The printed recycle gas is used once, to set the share of the drum's gas that goes back.
- **What the lumps are made of.** From six carbon atoms on, a lump stands for one or two substances in equal parts. That is assumed.
- **The reformate as a product.** It still holds its LPG and 63 kmol/h of hydrogen, because the two columns of RC-33.44 are not in the network yet.
