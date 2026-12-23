# RC-33.18: does a factor on gas let the cracker foretell another plant?

No, and it is not adopted. Measured on 2026-12-23 on native aarch64 macOS, on a clean clone of commit `091c19f27047607f73351bdcda14157f6f8c2508`. The whole workspace passed there
(2,760 tests in 360 files, 0 failed) with eight `xtask` lints at exit 0. The tests ran with `CARGO_PROFILE_DEV_OPT_LEVEL=1`. Nothing was run on x86-64.

RC-33.17 found a third too little gas at a second plant. So a third factor was tried, on gas oil to gas, beside the activity and the factor on coke. The rule was written on the bead before
anything was calculated. The factor had to pass its parts 1, 3 and 4. Only part 4 holds.

B is the UOP unit in the Asia-Pacific region, C the residue cracker at Khartoum, D the design of Port Harcourt, which does not count.

| Part | Model | Rival | Holds |
|---|---|---|---|
| 1. Factors from B at C, sum of the misses in gasoline, gas and coke | 6.70 wt% | 6.16 | No |
| 1. Factors from C at B | 6.35 wt% | 5.93 | No |
| 2. Six other days of B, mean miss in gasoline | 2.74 wt% | 2.59 | No |
| 3. Outlet of C's riser, catalyst at 905 K | -32.87 K | -65.45 K, so 32.73 K is allowed | No, by 0.14 K |
| 4. The first plant with B's gas factor, mean miss in gasoline | 2.55 wt% | 3.43 without the factor | Yes |
| 5. B's bed with B's own factors, reported only | +194.5 K full burn, -35.7 K carried gas, +5.3 K without free oxygen | +47.6 K for a copy | - |

The rivals know the plant's conversion, as the model does. They hand it out in the other plant's shares. The three factors describe any one plant exactly (gas 2.290 at B, 1.778 at C, 2.314 at D;
coke 2.027, 2.202, 2.067). They carry over between B and the design D, and not between B and C. C cracks residue and B vacuum gas oil, so the factors seem to belong to the feed as well as to the unit.

| Criterion | State | Where it is shown |
|---|---|---|
| Every figure of plants C and D stands in `figures.tsv` with its page and kind, D as a design with the reason, and the script finds them | Met | 39 rows. `check_figures.txt`: 67 of 67 sources and 1,361 figures, no failure. D's products add up to the feed within 9 kg/h in 244,090, and its source is a training manual older than the refinery |
| All five parts of the rule are reported with the rival beside them, whatever they say | Met | The table above. `test_plant_cracker_gas.txt`, `rc_33_cracker_gas/.../log.jsonl` |
| A second calculation without FORL gives the same yields, outlet and bed temperature | Met | 282 numbers of `cracker_gas_reference.tsv`. SciPy's stand as the last number in every line of `test_plant_cracker_gas.txt`: the yields and the outlet agree in every printed digit, the bed within 0.04 K |
| The factor is adopted only if the rule is met. `docs/twin.md` states the outcome, and no older statement about the cracker contradicts it | Met | Not adopted. `card:fcc:l1` is unchanged. Section 3 of `docs/twin.md` |

## What has to be said about the work itself

- **The first run of part 4 used the wrong search.** It fitted the first plant's points with another search than RC-33.2, and that one slid to very active catalysts (factors of 2 to 6), where gasoline has already cracked
  further. The rule asks for the fit "as in RC-33.2", so that search was put in its place before part 4 was judged. Part 4 is the only part that holds, and it holds with the prescribed search only.
- Part 3 fails by 0.14 K, far less than anyone knows a riser's temperature. With 5% steam it fails by 2.5 K. At the second catalyst temperature that the paper prints (933 K) it would hold, with 13.5 and 16.1 K of 18.7 allowed. The rule named 905 K.
  With parts 1 and 2 failed, nothing hangs on it.
- Part 1 compares products scaled to the conversion, because B's weights leave 3.6 wt% unexplained. Without the scaling both directions fail as well (6.50 against 5.96, 7.79 against 7.36).

## Seen after the rule had failed

B's dry gas holds flue gas that the catalyst carried over. Taken out of each day's gas, the misses in part 2 shrink for both, to 1.59 for the model and 1.44 for the rival. The order stays.

## What this does not show

- That gas cannot be foretold. One factor on one step was tried at two plants and one design.
- What the feed does. Three plants and a design with four different feeds cannot separate the feed from the unit.
- A run on x86-64.

In the records, the build folder is written as `$CARGO_TARGET_DIR` and the output folder as `OUT`. Nothing else was changed.
