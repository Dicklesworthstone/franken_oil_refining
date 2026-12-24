# RC-16: a stall that nobody saw, and a check that sees it

Code: commit `67a69d480e060b4db3e6de8496fc8aef5912c1e4`. The replay ran at `8a88aa9549137575eb538a4a805515a4da1b79c2`, which differs from it only in evidence and in the tracker. Native x86-64
Linux, on a clean clone.

| Criterion | Where it is shown |
|---|---|
| With no allocation log the check reports the stall, the last close and the number of days | `xtask lint wip --stall` reads the tracker alone. `the_command_needs_no_allocation_log` in `test_rc_16.txt` |
| As of 2026-12-18 02:00Z no stall, as of 03:00Z a stall | `stall.csv`, written by `scripts/e2e/rc_16_stall_guard.sh OUT`. It asks about each instant with the tracker as it stood in git then |
| The draft classifies each listed edge with its reason and test evidence, and gives the chain length for each option | `docs/adr/DRAFT-bet-18-stall.md`: nine edges, and seven rows of chain lengths |
| The owner's ruling, or its absence, is recorded, and no unruled option is applied | There is no ruling as of 2026-12-24. The draft says so. No edge, no exemption and no number of days was changed |

The older tests of the same command pass as before: `test_bd_037.txt` (15) and `test_bd_024.txt` (45).

**What the check found.** By the plan's rule BET-18 was falsified on 2026-12-18 at 02:26:04Z. The stall ended on 2026-12-22 with the closes that followed from the
owner's rulings. The last close in the closure is now BD-033, on 2026-12-24 at 18:39:05Z.

**Chain lengths.** They count the open beads on the longest path to each end, in the tracker of 8a88aa95. Two scripts of mine count the same. They
are not in the repository, and the numbers go stale with each close.

What this does not show:

- That a stall will be noticed. Nothing runs the check by itself yet. RC-03's nightly run is meant to.
- How agents' hours are shared between the phases. No source of hours exists, so the other two lines of the same rule have never been measured.
- That a classification is right. Each has its reason beside it, and the owner may see an edge differently.
