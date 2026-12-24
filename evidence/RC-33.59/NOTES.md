# RC-33.59: what a cracker's regenerator sends up its chimney

**Of four forecasts three fail and one holds.** FORL's cracker had its coke's share of the sulfur from a laboratory. Held against commercial crackers it misses their sulfur dioxide by a factor of 1.59 (1.5 allowed) and one of two published base lines by 2.05 (1.5 allowed). The regenerator's heat balance misses the beds of six commercial runs by 34.9 K (12 allowed). An older pilot plant's split of the sulfur holds (3.21 in 100 off, 8 allowed). As the rule had said, the library's share is now the average of four plants, 4.34 in 100 instead of 3.25, and the regenerator stays at level 2.

Recorded on 2026-12-24 (UTC) on x86-64 Linux, on a clean clone of commit `59288f5803733953164410248957333d7755e9d8`. The whole workspace passed on the same host on the same commit (3,223 tests, 0 failed). Nothing of this bead ran on aarch64: the build host for it had no space left.

| Criterion | State | Where it is shown |
|---|---|---|
| The rule carries a time stamp from before any covered number was opened, and the text says what had been seen | Met: stamped at 18:02:07 UTC, the inputs opened at 18:02:25 | `rule.md` with its two stamps |
| The forecast carries a time stamp from before the answers were read | Met: stamped at 18:04:08 UTC, the answers opened at 18:07:27 | `forecast.md` with its two stamps |
| Judgments 1 to 5 are carried out as written, and a failure is reported as a failure | Met. 1, 2 and 4 fail, 3 and 5 hold | `test_cracker_chimney.txt`, `judged.md` |
| Every number in the library has its source, and every figure used stands in the figures' table with its page | Met: 82 new figures from five sources, four of them new | `labels.txt`, `check_figures.txt` |
| A second calculation that shares no code with FORL agrees within the limits above | Met: 90 numbers. The worst uses 0.0011 of what is allowed (0.5 ppm, 0.05 K, 0.01 for the rest) | `log.jsonl`, `second.txt` |
| `docs/twin.md`, `CONTRACT.md` and the bridge plan say which share holds for a plant, how far it can be off, and what the bed's balance is worth | Met | `docs/twin.md`, "What a cracker sends up its chimney, and how hot its regenerator gets"; `crates/forl-flowsheet/CONTRACT.md`; `docs/delivery/bridge_plan.md` |

## The judgments

| | Found | Allowed | |
|---|---|---|---|
| 1. Sulfur dioxide of three commercial runs without an added metal | a factor of 1.59; 15 in 100, the older example's number, 3.7 | 1.5, and better than the rival | fails |
| 2. Base lines of Lake Charles and Alma | factors of 1.30 and 2.05 | 1.5 each | fails |
| 3. Split of Healy and Hertwig's pilot plant into gas, liquids and coke | 3.21 in 100; the laboratory's average 15.23 | 8, and better than the rival | holds |
| 4. Dense bed of six commercial runs | 34.9 K; 698 °C for every bed 40.2 | 12 K, and better than the rival | fails |
| 5. Second calculation | 0.0011 of the limits | 1 | holds |

## What was changed or found after the rule was written

- **The bead is younger than its judgment.** The bead tool was lent to another session of this project that afternoon. Rule, forecast and judgment were stamped by DigiCert and FreeTSA instead, and posted unchanged later. Each `.tsr` file here is the answer of one authority to the SHA-256 of the file before it.
- **Lake Charles' formula has two readings.** It is printed in percent, and the rule reads it so: 2.50 in 100. If its authors meant fractions, which looks likelier, it is 4.26. Both are inside the allowed factor, and the average of the plants would be 4.96 instead of 4.34.
- **Heat above the bed was measured, and I read it only after the judgment.** For two of the six runs the patent prints how hot the gas enters the first cyclone, 77 and 24 K above the beds. That explains a tenth of the miss in those two. `amend.md` says so.
- **The bed of the first two runs has no such explanation.** Both regenerators are called conventional, and their gas still holds 5.0 and 5.6 mol% of carbon monoxide. To fit, the three hottest beds would need 24 to 28 MW that never reached them.
- **Two numbers of the first run come from the later patent.** US 4,153,535 leaves out its catalyst circulation and prints its feed rate as "49,2000". US 4,206,039 prints 29.1 short tons a minute and 49,200 barrels a day for the same run.
- **EPA's machine-read text garbles the pilot plant's split.** The scan was read by eye: 45 in 100 in the gas and 5 in the coke.

## What this does not show

- **The sulfur dioxide of a given plant.** The four shares behind 4.34 scatter by a factor of 1.5, and the average was made from these answers. Nothing blind stands behind it.
- **The bed of a commercial cracker.** A model that is 35 K off, where a copy of another plant is 40 K off, foretells little.
- **What the refineries measured beside these numbers.** The patent does not print the feed's density, the temperature of the air, the heat lost through the walls or whether the gas was analysed dry. Those were taken from elsewhere or assumed, and the test prints what each of them moves.
- **Sulfur trioxide.** The patent speaks of a minor proportion and prints none.
- **A cracker in the network.** That is the next bead.
