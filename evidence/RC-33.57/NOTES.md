# RC-33.57: a delayed coker behind Leona's vacuum residue

**The refinery cokes its residue now, every element closes, and the forecast of the liquids' hydrogen fails.** `forl_flowsheet::coker` gives coke and gas what was measured on eight residues in one pilot plant, and the liquids get what is left of every element. For Chevron's residue that leaves 11.59 wt% of hydrogen in the liquids. By their densities, read after the forecast was posted, it is 12.45: 0.85 too low where 0.5 was allowed. A plain copy of another pilot plant's ratio misses by 0.21. The unit is level 1.

Recorded on 2026-12-24 (UTC) on x86-64 Linux, on a clean clone of commit `59288f5803733953164410248957333d7755e9d8`. The whole workspace passed on the same host on the same commit (3,223 tests, 0 failed). Nothing of this bead ran on aarch64: the build host for it had no space left.

| Criterion | State | Where it is shown |
|---|---|---|
| The rule stands on this bead with a time before Chevron's hydrogen, densities and weights were opened, and the text says what had been seen | Met: 16:40:28 UTC. The analysis was opened at 16:40:53 | The bead's description |
| The forecast stands on this bead with a time before the two charts were read | Met: posted at 16:45:08 UTC, the charts opened at 16:45:27 | The bead's comments |
| Judgments 1 to 5 are carried out as written, and a failure is reported as a failure | Met. 1, 2 and 3 fail, 4 and 5 hold | `test_coker_unit.txt` |
| The unit holds no number without a source, except the choices that this rule names, and those carry their label | Met. The averages of gas and coke come from the report's charts, densities and the naphtha's sulfur from the patent, the hydrogen of oils from the law of 1929. That olefins count as propylene and the heaviest gases as hexane is this rule's choice, and the code says so | `labels.txt`; `crates/forl-flowsheet/src/coker.rs` |
| `crude_refinery` cokes its vacuum residue, and its mass, elements and energy close | Met | `test_crude_refinery.txt` |
| A second calculation that shares no code with FORL agrees within the limit above | Met: 92 numbers, at most 0.001 apart where 0.01 was allowed | `log.jsonl`, `second.txt` |
| `docs/twin.md`, `CONTRACT.md` and the bridge plan describe the unit, its level and what the older kernel still does, and name the older kernel as superseded | Met | `docs/twin.md`, "A coker behind Leona's vacuum residue, and the hydrogen in its liquids", and section 7; `crates/forl-flowsheet/CONTRACT.md`; `docs/delivery/bridge_plan.md` |

## The judgments

| | Found | Allowed | |
|---|---|---|---|
| 1. Hydrogen in Chevron's liquids, wt%, foretold blind | 11.59 for 12.45 | 0.5 apart | fails |
| 2. The same in four runs of a patent, not blind, root mean square | 0.73 | 0.5 | fails |
| 3. Rivals on Chevron: the feed's own hydrogen, and 1.22 times it as in the patent | miss by 2.42 and 0.21 | both above the unit's 0.85 | fails, the copy is better |
| 4. Books of the unit and of the refinery | equal to the count and to the joule | equal | holds |
| 5. Second calculation | 0.001 | 0.01 | holds |

## What was changed or found after the rule was written

- **Two choices that the rule left open.** The naphtha holds 0.111 times the sulfur content of the oil behind it, the average of the patent's four runs (0.090 to 0.160). The rule only says "as in the patent's runs". It was named on the bead before the network ran. In the network, coke has the heat capacity of graphite between 300 and 700 K as a straight line.
- **The camera of the drawing was fitted to 44 known points,** not to 34 as the judgment on the bead says. Corrected there.
- **Ash is refused.** The rule left the coke's ash out. The network lets no ash pass from one component to another, so the unit refuses a feed that has any. Leona's assay prints none beside nickel and vanadium.
- **Traces of naphtha in the residue** count by their elements. The two towers leave 0.012 kg/h of them in 195 t/h, and without that rule the unit would refuse this feed.

## What this does not show

- **That a real coker makes these products from Leona.** Nobody coked this residue. The yields have missed two residues of another pilot plant by 2.5 wt% of the feed (RC-33.55), and the sulfur in one residue's coke scatters by 10 in 100 about the average (RC-33.56).
- **Why the hydrogen is too low.** Chevron's analysis adds up to 97.9, the average gas holds much hydrogen, and the law of 1929 was set on oils that had not been cracked. Nothing here tells these apart. The "measured" hydrogen is itself that law at a measured density.
- **How nitrogen divides between the liquids.** No source says it. It goes like the sulfur.
- **The heat of a coker.** One number, 3.55 MW, stands for furnace, drums and coolers. It was not judged.
- **Anything about time.** The drums' cycle, steam, quench, recycle and the fractionator are not in this unit.
