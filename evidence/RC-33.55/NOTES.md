# RC-33.55: two vacuum residues in a pilot coker, foretold with their sulfur

**The yields hold, the split of the sulfur fails.** FORL's two published laws for a delayed coker were given the carbon residue, the sulfur, the furnace outlet and the drum pressure of two runs in a [patent of Sinopec](https://patents.google.com/patent/US6673234B2/en), and the products were foretold before they were read. Coke, liquid and gas miss by 2.54 wt% of the feed where 3 were allowed. The liquids were to hold 51.7 in 100 of the sulfur, and 32.3 and 32.7 were measured.

Recorded on 2026-12-24 (UTC) on x86-64 Linux, on a clean clone of commit `7d3541a08c1a6c7f907979f5d50b4a3fca26a1a2`. The whole workspace passed on the same host on the same commit (3,149 tests, 0 failed). Nothing of this bead ran on aarch64: the build host for it had no space left.

| Criterion | State | Where it is shown |
|---|---|---|
| The rule stands on this bead with a time before any table of the patent was opened, and the text says which numbers had been seen | Met: 15:34:42 UTC. The patent's inputs were opened at 15:35:45 | The bead's description |
| The forecast stands on this bead with a time before the yields and the products' analyses were opened | Met: posted at 15:37:25 UTC, answers opened at 15:37:29 | The bead's comments; `coker_runs_forecast.tsv` |
| Judgments 1 to 4 are carried out as written, and a failure is reported as a failure | Met. 1, 2 and 4 hold, 3 fails | `test_coker_runs.txt` |
| A second calculation that shares no code with FORL agrees within the limit | Met: 88 numbers, at most 0.00001 apart where 0.01 was allowed | `log.jsonl`, `second.txt` |
| The law refuses a run outside its range, and its three shares add up to all of the sulfur | Met. The yields' law refuses the patent's two runs with deasphalted oil | `test_coker_runs.txt` |
| `docs/twin.md`, `CONTRACT.md` and the bridge plan say how far the coker's yields and its sulfur may be trusted and what follows for a coker behind Leona's residue | Met | `docs/twin.md`, "Two residues in a pilot coker, foretold with their sulfur"; `crates/forl-flowsheet/CONTRACT.md`; `docs/delivery/bridge_plan.md` |

## The judgments

| | Miss, root mean square | Allowed | |
|---|---|---|---|
| 1. Coke, liquid and gas of both runs, wt% of the feed | 2.54 | 3 | holds |
| 2. Sulfur of the coke, in 100 of it. Not blind | 7.8 | 15 | holds |
| 3. Share of the feed's sulfur in the liquids, in 100 | 19.2 | 5 | fails |
| 4. Gary and Handwerk's yields, wt% of the feed | 3.77 | above 1 | holds |
| 4. The feed's content of sulfur in every product: coke, and share in the liquids | 26.0 and 32.4 | above 2 and 3 | holds |

## What was changed or found after the rule was written

- **The report mislabels a letter.** Table 32 calls its third variable the feed's sulfur in wt%. The rule took that over. It cannot be: the liquid would hold more sulfur than the feed. It is the space velocity. Posted on the bead at 15:35:39 UTC, before anything of the patent was opened. The feed's sulfur does not enter the law at all.
- **Level 2 and not 3.** The rule would have lifted the yields to level 3. It overlooked that `docs/twin.md` asks a model of that level to beat a copy of what it was set on. The authors' refinery with the nearest carbon residue, simply copied, misses the six numbers by 1.78, less than the law. Seen after the answers were known, and decided against the model.
- **A range that these runs left.** The rule wanted the sulfur shown as a range between the report's two feeds. Both measured runs lie outside it. The range that `docs/twin.md` gives, 32 to 60 in 100 in the liquids and 10 to 30 in the gas, spans the feeds and the runs.
- **A misprint in the patent.** Table 5 gives the coke of residue A 61 wt% of sulfur. The text says 6.1, and 1.56 times the 3.9 of another run.
- **Gasoline was added to the second calculation** after the answers were known. It is told and not judged.

## What this does not show

- **That a refinery's coker behaves so.** These are two runs of one pilot plant at one setting, printed to make another way of working look better.
- **Where the gas's sulfur is.** Nobody analysed the gas. Its share is what the other products leave.
- **What recycle does.** The pilot plant recycled a tenth of its feed. Neither law has a term for it.
- **Nitrogen, metals and hydrogen.** No measured split was found for the first. The others were not looked at.
- **Whether the patent's pressure is counted from vacuum.** It was read as gauge pressure. Read the other way, the yields would miss by 4.9 wt% of the feed.
