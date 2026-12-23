# RC-33.36: a steam condenser from the laws of water alone

The forecast fails by a factor of five. FORL calculated how warm the cooling water leaves a pilot condenser in Almería from published laws of film, bundle and tube and FrankenSim's water, with nothing fitted. The forecast was posted on the bead before the answers were read. It misses the outlet of 54 points by 2.56 K (root mean square), where the rule allows 0.5 K. A handbook's middling coefficient misses by 2.43 K, and one coefficient fitted to sixteen of the points by 0.91 K. So condensers stay at level 0.

Tested on 2026-12-23 on x86-64 Linux, on a clean clone of commit `adb7031380c633b1e0c0e9e484d07b577780967f`. The whole workspace passed on the same commit (2,895 tests, 0 failed). It was not run on aarch64. The tests pass when the numbers are those that the documents state, so a green test here means that the law still fails by as much.

| Criterion | State | Where it is shown |
|---|---|---|
| The forecast stands on the bead, with its time, before the answers were read | Met: posted at 19:35:25 UTC, read at 19:35:44 UTC on 2026-12-23. SHA-256 `07470a3426de92acb9698f7ada0b77f0782eac7c38275dcc6611f2cf3a8159e1` | The bead's comments. `e2e_rc_33_condenser.txt`: the file in the repository still has it |
| Every value of the table is found in the source's own files, and the sources, their licences and their attribution are recorded | Met: 55 rows, the same characters | `check_figures.txt`, `tests/fixtures/plant/sources.tsv` |
| The judged number is reported beside all three rivals and every variant, misses first, and the steam flow and the plant's own heat balance too | Met | `test_condenser.txt`, the section "A steam condenser from the laws of water alone" in `docs/twin.md` |
| Heat balances at every point, every refusal has a test, FrankenSim's two laws agree with FORL's, and a second calculation without FORL gives the same numbers | Met | `test_condenser.txt`, `e2e_rc_33_condenser.txt`, `log.jsonl`, `referee/` |
| `docs/twin.md` states the outcome, and the level follows only from the rule | Met: level 0 | `docs/twin.md` |

## Numbers

| Miss of the water's outlet, K | All 54 | First campaign, 16 | Second, 15 | Third, 23 | The last two |
|---|---|---|---|---|---|
| **The law, nothing fitted** | **2.555** | 2.046 | 3.475 | 2.130 | 2.741 |
| The water leaves as warm as the steam | 3.463 | 2.842 | 4.442 | 3.110 | 3.694 |
| Handbook, 2,750 W/(m²·K) | 2.428 | 2.219 | 3.296 | 1.825 | 2.511 |
| One coefficient fitted to the first campaign, 1,297 | 0.910 | 0.813 | 1.247 | 0.687 | 0.948 |

Variants over all 54: no factor for the bundle 2.624, Nusselt's own 2.333, no fouling 2.689, 96 tubes in each pass 3.229, with the entrance of the tubes 2.598.

The condenser passes 770 to 1,880 W/(m²·K) and the law 1,740 to 3,490. The law condenses 1.34 times the steam that was measured. The plant's own heat balance closes within 0.94 to 1.15.

## Where the laws come from

- **`referee/`** is a program inside FrankenSim's tree at FORL's pinned revision. It asks FrankenSim's `fs-multiphase` for the film and `fs-convection` for the tube at all 55 points and wrote `tests/fixtures/plant/condenser_reference.tsv`. FORL has its own small copy of the two laws, because those crates bring FrankenSim's finite elements with them.
- FrankenSim's card for the tube asks for the ratio of length to diameter to check its range. The first run stopped because the program did not state it. The number does not depend on it.
- The crude preheat exchanger had Gnielinski's law already. It now stands once, in `forl_thermo_bridge::tube`, and both use it.
- A test with a tube of 60 m found a fault: once the water was as warm as the steam, the film law refused. Now nothing more passes there.

## What was looked at after the answers were known

None of this is a forecast.

- At the 22 points where the condensate leaves less than 0.6 K colder than the steam, the plant has 3.0·10⁻⁴ m²·K/W more resistance than the law, with a spread of 0.3. That is fourteen times the maker's fouling. Where the condensate leaves 1.5 K colder or more it is 6.1·10⁻⁴.
- Fouling fitted to the first campaign makes the law miss the other two by 0.93 K, and one fitted coefficient misses them by 0.95 K.

## What this does not show

- **What is wrong in the real condenser.** Dirt, air in the shell, or condensate standing between the tubes would each do it. The records cannot tell them apart.
- **That the laws are wrong for one clean tube.** They agree with FrankenSim's, and they were measured on single tubes and clean bundles.
- **How the tubes stand.** The thesis does not print it. The factor for the bundle assumes a round one on a square pitch.
- **Whether the law with a resistance for dirt foretells a condenser.** All three campaigns are used up. It takes another condenser.
- **Any refinery condenser.** They condense hydrocarbons more often than steam, and are far larger.
