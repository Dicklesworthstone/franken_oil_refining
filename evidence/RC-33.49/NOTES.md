# RC-33.49: three totals of a naphtha over carbon numbers, and the forecast fails

FORL's reformer works with paraffins, naphthenes and aromatics of each number of carbon atoms. An assay gives three totals at best, and a boiling curve. `carbon_numbers::spread` in forl-flowsheet fills the gap with the boiling points of pure substances and nothing fitted. It was judged by the weight that ends up at the wrong carbon number. **On 24 commercial solvents, foretold before they were read, that is 23.4 in 100, and on a patent's naphtha 17.3, where 10 was allowed in each.** The rival, which spreads every family as the normal paraffins boil, has 28.7 and 20.7. By the rule that is level 2.

Recorded on 2026-12-24 (UTC) on an aarch64 Mac, on a clean clone of commit `d1341db7e2587d80543ac6dd727d3c68e10c3c83`. The whole workspace passed on x86-64 Linux on `3774983` (3,082 tests, 0 failed), which has the same code of this bead on an older main: RC-12.2 lies between, and of code it touches `forl-world` only. The whole suite was not run again on the commit itself.

| Criterion | State | Where it is shown |
|---|---|---|
| The rule stands on the bead with a time before any value of the judges was read | Met: 06:03:31 UTC | The bead's description |
| The inputs and the forecast are posted before the carbon numbers are opened | **Met for the solvents** (posted 06:07:39, opened 06:08:10). **Not met for the patent's naphtha**, so the criterion was amended on the bead after the score: its carbon numbers were on the screen at 06:06:59, because a mask looked for "C5" and the page prints "C 5" | The bead's first comment, `digest.txt` |
| The law meets the curve and the totals, and refuses an empty curve, a falling one, negative totals and a cut that ends above 240 °C | Met. It also refuses more aromatics or naphthenes than boil where they can | `test_carbon_numbers.txt` |
| A second calculation without shared code gives the same shares, and the largest difference is stated | Met: at most 0.0027 in 100 apart on three naphthas, and 0.0311 from the posted shares of the solvents, which come from 2,000 slices of the curve | `test_carbon_numbers.txt` (`second_calculation`), `second.txt` |
| The score follows the rule | Met: it fails in both, and the rival is beaten in both | `score.txt`, `test_carbon_numbers.txt` |
| `docs/twin.md`, `CONTRACT.md` and the bridge plan say at what level the law stands and what it may be used for | Met: level 2, for joining a crude tower with a reformer where the totals were measured | `docs/twin.md`, "From three totals to carbon numbers"; `crates/forl-flowsheet/CONTRACT.md`; `docs/delivery/bridge_plan.md` |

## Numbers

| Weight at the wrong carbon number, in 100 | 24 solvents, foretold | Patent's naphtha | Typical feed | Asia-Pacific unit | Tehran, by moles |
|---|---|---|---|---|---|
| **The law** | **23.39, fails** | **17.29, fails** | 10.14 | 9.29 | 8.61 |
| Plain tiles, without the limits below pentane and hexane | 23.39 | 18.01 | 10.35 | 9.32 | 9.13 |
| Ruler of normal paraffins, the rival | 28.66 | 20.73 | 11.94 | 11.14 | 11.81 |

These are the posted program's numbers. It cuts the boiling curve into 2,000 slices. The library's closed formula gives 17.30, 10.12 and 9.28 for the first three naphthas, and so does that program with 60,000 slices.

The last three chose the rule. Eleven aromatic solvents, which do not judge: 25.85, and 75.55 for the ruler.

Reported beside it:

- **What the error does to a reformer.** With the patent's miss in its feed, the four beds of the Asia-Pacific unit cool by 247.4 K instead of 243.5, and hydrogen rises from 3.22 to 3.31 kg per 100 kg (`reformer.txt`).
- **Tiles that end some kelvin higher** would do better: 6 K brings the mean of the four naphthas from 11.3 to 8.9. Set on three and scored on the fourth it only falls to 10.3. This was looked at after the answers were known, and it is not used (`after.txt`).

## Changes to what was planned

- **The module is `carbon_numbers`,** not `naphtha`, because forl-thermo-bridge already has a `naphtha`.
- **The library has a closed formula.** The forecast was calculated by scaling rows and columns in turn, and that became the second calculation.
- **FORL's own conversion of a D86 curve refuses several solvents.** It keeps whole degrees, and their last tenth boils within one. The test uses the same published formula without that grid for them, and checks it against FORL's conversion on three naphthas.

## What this does not show

- **That the law tells one substance.** At the three naphthas that were compared group by group, paraffins with six carbon atoms come out at 52 to 91% of the measured weight, benzene at 60 to 85%, and cyclopentane at three to five times it.
- **How it does on a bottle of solvent.** The report prints the range of the grade. CP15 and CP16 have the same one and quite different contents.
- **How good the totals must be.** The three totals were measured in every case. An error of 11 points between the families costs a reformer six times as much cooling as this law's miss.
- **Cracked naphthas.** Olefins have no family here.
