# RC-33.58: what a catalytic cracker leaves in its products

**Of four forecasts two hold and two fail.** Laws set on one industrial cracker and on fourteen feeds of a laboratory were posted before the answers of other sources were read. They know where Gulf's raw gas oil leaves its sulfur (off by 2.55 in 100, 8 allowed) and how much hydrogen the liquids of three laboratory feeds hold (off by 0.33 wt%, 0.4 allowed). They do not know how much more a hydrotreated feed converts (off by 7.59 wt%, 3 allowed), nor how much sulfur each single liquid holds (off by 47 to 79%, 30 allowed). `forl_flowsheet::cracker` holds what passed, and only that.

Recorded on 2026-12-24 (UTC) on x86-64 Linux, on a clean clone of commit `59288f5803733953164410248957333d7755e9d8`. The whole workspace passed on the same host on the same commit (3,223 tests, 0 failed). Nothing of this bead ran on aarch64: the build host for it had no space left.

| Criterion | State | Where it is shown |
|---|---|---|
| The rule stands on this bead with a time before the plant's balance was worked out and before the feeds and the answers were opened, and the text says what had been seen | Met: 17:31:56 UTC. The feeds were opened from 17:33:50. One sentence seen at about 17:31:50 is missing in the rule and stands in the forecast (below) | The bead's description and its first comment |
| The forecast stands on this bead with a time before the answers were read | Met: posted at 17:35:20 UTC, the answers read from 17:35:34 | The bead's comments |
| Judgments 1 to 5 are carried out as written, and a failure is reported as a failure | Met. 1 and 3 fail, 2, 4 and 5 hold | `test_cracker_products.txt` |
| Every number in the library has its source, and every figure used stands in the figures' table with its page | Met: 188 new figures from six sources. 120 of them stand in pictures and were read by eye | `labels.txt`, `check_figures.txt` |
| A second calculation that shares no code with FORL agrees within the limit above | Met: 46 numbers, at most 0.005 apart where 0.01 was allowed. The library's rounding makes that difference | `log.jsonl`, `second.txt` |
| `docs/twin.md`, `CONTRACT.md` and the bridge plan describe the laws and their levels, and say that 0.15 in the older examples has no source | Met | `docs/twin.md`, "Where a cracker leaves its sulfur, nitrogen and hydrogen", and section 7; `crates/forl-flowsheet/CONTRACT.md`; `docs/delivery/bridge_plan.md` |

## The judgments

| | Found | Allowed | |
|---|---|---|---|
| 1. Conversion of five hydrotreated feeds against the raw one, root mean square, blind | 7.59 wt%; "no difference" misses by 7.78 | 3, and better than the rival | fails |
| 2. Sulfur of Gulf's raw gas oil over four shares, blind but for the coke's | 2.55 in 100; over three shares 3.21, the laboratory's average 15.23 | 8, and better than the rival | holds |
| 3. Sulfur in Petro-Canada's light cycle oil, heavy cycle oil and gasoline, blind | −47%, +79%, −52% | 30% each | fails |
| 4. Hydrogen in three whole liquids, blind | 0.33 wt%; the feed's own hydrogen 0.51 | 0.4, and better than the rival | holds |
| 5. Second calculation | 0.005 | 0.01 | holds |

## What was changed or found after the rule was written

- **The conversion law is not in the library.** Design 1 put it there, with a refusal outside its range. It failed, so it stands in the test with that refusal, like the coker's law of 2002. The same goes for the contents of the single liquids. Said on the bead before the close.
- **The plant's sheet holds 119.8 in 100 of the feed's sulfur in its products.** The rule had said what to do then. So hydrogen sulfide's 42.25 is what the others leave, and not the plant's 65.
- **The coke's share in judgment 2 was no longer blind.** About six seconds before the rule was posted, a sentence below Gulf's table was read by mistake: the share "almost doubles" by desulfurizing. With the known 9 in 100 of the desulfurized feed that gives about 5. Without that share the other three are off by 2.77.
- **NIPER's Table IV had been read before the rule,** in a coarse picture that was thought to be unreadable. It sets laws here and judges none.
- **Three numbers in the posted judgment were rounded once too often:** 3.20 for 3.21, 15.22 for 15.23 and +80% for +79%. No verdict changes.
- **One thing to be told could not be told.** The hydrogen law was to be shown beside NIPER's measured hydrogen, if a density is printed. None is.

## What this does not show

- **That a plant's chimney sends out only 3 to 5 in 100 of the feed's sulfur.** Trade articles say [10 to 20](https://www.digitalrefining.com/article/1001464/sox-and-nox-emission-abatement-in-the-fcc) and [5 to 30](https://www.digitalrefining.com/article/1000803/control-of-air-emissions-from-fccu-regenerator-flue-gas), without a measurement. They were found after the judgment. A laboratory's bed and one riser
  stand against them. Measured chimneys have to decide.
- **That these shares hold for Leona's gas oils.** They hold 1.6 wt% of sulfur where the plant's feed held 0.56 and Gulf's oil 1.75. One oil at one place is one test.
- **Anything behind a hydrotreater.** There the shares are wrong by 15 in 100, as Gulf's own desulfurized oil shows.
- **That 98 in 100 of the nitrogen go with the coke.** It is what one plant's liquids do not hold. The laboratory's liquids held 11 to 30.
- **The makeup of the gas at another plant.** One plant's gas stands for all. The hydrogen test looks at it only through its 16.6 wt%.
- **A cracker in the network.** That is the next bead.
- **The count in `docs/twin.md`.** At this commit it says that the script compares 49 numbers with the second calculation. It compares 46. RC-33.60 corrects the
  sentence.
