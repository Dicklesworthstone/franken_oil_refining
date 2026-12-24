# RC-33.56: where eight residues leave their sulfur in a pilot coker

**The forecast fails, and FORL now holds what was measured instead of a law.** A straight line in the feed's carbon residue, through the two residues that the University of Tulsa's lines of 2002 know, was to say where four new residues leave their sulfur. It misses by 13.75 in 100 of the sulfur where 5 were allowed. The law of 2002 as it stood in FORL misses six new residues by 12.18. The measurements are 92 runs of the same project's pilot coker, drawn as charts in its [final report](https://www.osti.gov/servlets/purl/889503).

Recorded on 2026-12-24 (UTC) on x86-64 Linux, on a clean clone of commit `0d6702ec70806380aa2b74c4feb8516b3fac68fe`. The whole workspace passed on the same host on the same commit (3,156 tests, 0 failed). Nothing of this bead ran on aarch64: the build host for it had no space left.

| Criterion | State | Where it is shown |
|---|---|---|
| The rule stands on this bead with a time before any number of the final report was opened, and the text says what its words had told | Met: 15:58:15 UTC. The inputs were opened at 15:58:37 | The bead's description |
| The forecast stands on this bead with a time before the charts were read | Met: posted at 15:59:25 UTC, the charts opened after that | The bead's comments; `coker_residues_forecast.tsv` |
| Judgments 1 to 6 are carried out as written, and a failure is reported as a failure | Met. All six fail. Of the gas only the hydrogen holds | `test_coker_residues.txt` |
| The points read from the charts return the parts that the charts print, or the difference is told | Met. 31 of the 32 printed parts come back. Petrobras' water is printed as 100% and read as 5 of 6: one cross is not drawn | `read_coker_charts.txt` |
| A second calculation that shares no code with FORL agrees within the limit | Met: 346 numbers, at most 0.000001 apart where 0.01 was allowed | `log.jsonl`, `second.txt` |
| The three invented numbers for hydrogen, nitrogen and sulfur in the coke are measured ones, and no text or label still calls them invented | Met for hydrogen and sulfur by the eight residues. Met for nitrogen by six runs of a patent, under the amendment below | `crates/forl-unitops/src/coker.rs`; `labels.txt` |
| `docs/twin.md`, `CONTRACT.md` and the bridge plan say what a unit behind Leona's residue may use, and replace what RC-33.55 said about the range | Met | `docs/twin.md`, "Eight residues in one pilot coker, and no law for their sulfur"; both `CONTRACT.md`; `docs/delivery/bridge_plan.md` |

## The judgments

| | Found | Allowed | |
|---|---|---|---|
| 1. The candidate on four new residues, in 100 of the sulfur | 13.75 | 5 | fails |
| 2. Its rivals: the average of the two known residues, and the nearer of them | 13.72 and 16.00 | both above 1 | fails, the average is as good |
| 3. The law of 2002 on six new residues | 12.18 | 5 | fails |
| 3. The range that RC-33.55 gave, 32 to 60 in the liquids and 10 to 30 in the gas | Chevron, Citgo, Petrobras and Suncor lie outside | none outside | fails |
| 4. Hydrogen per carbon in the coke, where 0.55 stood in FORL | 0.435 | within 0.05 | fails |
| 5. Nitrogen in the coke, in 100 of the feed's, where 60 stood in FORL | 108.0 | within 10 | fails, and cannot be |
| 6. Methane, ethane and hydrogen in the gas, mol%, foretold as 48, 14 and 11 | 33.7, 7.4 and 13.4 | within 5 | fails, hydrogen holds |

## What changed in FORL

- `forl_flowsheet::coker` holds the average of the eight residues, 30.68 / 38.66 / 30.66 in 100 in coke, liquid and gas, how far they scatter (9.9 / 5.8 / 5.9), and what an average of seven misses the eighth by (8.5).
- The law of 2002, `coker::sulfur_2002`, left the library. `crates/forl-flowsheet/tests/coker_law` keeps it for the tests that say by how much it fails.
- `CokeCompositionCard` holds 0.435 hydrogen per carbon for 0.55, 0.307 of the sulfur for 0.45 and 0.342 of the nitrogen for 0.60.
- Three of README's 117 example runs (`crude_slate`, `crude_bids`, `refinery_plan`) print other amounts because of it. Their recorded outputs in `tests/fixtures/readme/outputs.txt` are new. No choice in them changes, and none of the numbers that README itself shows.

## What was changed or found after the rule was written

- **Nitrogen comes from another source.** The rule wanted the measured average. That is 108.0 in 100, more than the feed holds. Two laboratories of the 2002 report differ by a factor of two on the nitrogen of two of the feeds. An amendment, posted at 16:15:18 UTC before US patent 5,286,371 was opened, let the patent's runs decide if all its shares lay between 0 and 100. They do: 0.8 to 59.8, on average 34.2. That is a weak number, and the older 0.60 is not refuted.
- **Equilon has no share of nitrogen.** The judgment on the bead gives 107.8 over six residues. `volk_2002_yields`, which the rule names, refuses Equilon, whose carbon residue lies above the end of the law. Over the other five it is 108.0. The verdict is the same.
- **1,341 marks are drawn, not 1,354.** The other 13 values are what is missing to a run's sum of 100, and `coker_charts.tsv` labels them `rest`. For 21 marks the run is not certain, labeled `unsure`. With or without these every judgment is the same.
- **Why the lines of 2002 give the liquids too much.** Seen after the answers: in the micro-coker behind them the liquid's sulfur was not measured but counted as what coke and gas did not hold (p. 110). Sulfur that got lost counts as liquid there. A likely reason, and no proof.

## What this does not show

- **Where one residue's sulfur goes.** The eight cokes hold between 15 and 49 in 100 of it. Nothing measured on the feeds was found that orders them.
- **That a refinery's coker behaves so.** All eight residues ran in one pilot plant. The two runs of another, from RC-33.55, lie 6.4 in 100 from the average, but they were known beforehand.
- **What temperature and pressure do.** The runs had two of each, and the charts do not say which mark belongs to which. An average over them is no value at one setting.
- **The share of the sulfur that was fed.** The report counts in 100 of the sulfur that it found in the products. The gas here includes what the plant's water held.
- **The sulfur in the feeds of Cerro Negro and Heavy Canadian.** The report prints neither their sulfur nor their carbon residue.
