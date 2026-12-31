# Week-0 rulings packet

Every root of the first-season task chain is BD-002 (archive stores), BD-027 (size budget) or RC-08 (rulings A to D). The
build orchestrator, BD-026, sits three levels further on.

| By | Decision or action | State on 2026-12-22, or on the day it names | If nothing more happens |
|---|---|---|---|
| Done on 2026-12-29 | Name an off-site store for the archive (BD-002, OPEN-DATA-03) | Default. Met since 2026-12-29: the owner's workstation and a server that the owner rents each hold every registered file (ADR-031 A) | BD-289's recorded copy run and the check from a second machine (BD-038) are still to come |
| 2026-12-24 | Rule on files the publisher cannot serve (WK0 gap rule) | Ruled: ADR-030 E. Applied: a second client confirmed all 26 files gone, and 9 have an Internet Archive copy | Nothing is lost. Four NEI files are gone in the same way, but the ruling did not name them |
| 2026-12-31 | Allow the last EP 724 sweep (`scripts/e2e/bd_003_ep724.sh`) | Allowed. It runs on 30 or 31 December | The final 2026 state of that docket is not recorded |
| Now | Allow the round-1 captures (RC-05) | Allowed and under way. 11 of 14 questions are scored | Three CER questions stay open until the file with their week is fetched. The later that is, the weaker the proof of what was published first |
| Now | Allow the weekly forecast round, and choose its host (RC-07) | Ruled: ADR-030 H. It waits for the EIA key | One more round is lost every week |
| Now | Rule A to D (RC-08) | Ruled: ADR-030 A, B, C, D | - |
| Now | Sign `BUDGET-AMEND` (BD-027) | Ruled: ADR-030 F. Three more limits rose on 2026-12-29 (ADR-031 B). The share of checking code is under its 15% cap now, and the cap stays | - |
| Soon | Choose the remedy for five refusals whose verb comes later than the refusal (ADR-030, limits of B) | Default | `xtask lint fix-routes` keeps five findings, and BD-196.3 cannot close |
| Done on 2026-12-29 | Name the build orchestrator (BD-026) | Ruled: ADR-031 C. It is `dsr` | BD-026 stays open until its lanes run |
| Soon | Confirm the reading of plan §49.3, and rule on errata E-WK0-01 and E-WK0-02 | Default | One RC-01 test and two dependency cells rest on the lead's reading |
| Soon | Register `forl-world` as a raiser of 903 `work_budget_exhausted` (RC-09.1, `docs/delivery/gym_contract_map.md` R1) | Default | The first world runner passes on the 903 of `forl-flowsheet`, also when the work ran out between two intervals |
| After an off-site store is named | Allow the first seal on archive data (RC-20.1) | Default | No comparison with real crudes or official statistics |

The table is also §9 of `docs/delivery/bridge_plan.md`. `scripts/owner/wk0_rulings_check.py` keeps the two equal, and checks
that each state is one ADR-030 row or `Default`.

## What each ruling releases

Unfinished tasks that wait on the bead, directly or through others, counted in `.beads/issues.jsonl` on 2026-12-22. The
counts overlap: most of these tasks wait on several roots.

| Bead | Waiting | Of those, deferred |
|---|---|---|
| RC-08 | 533 | 22 |
| BD-031 | 529 | 22 |
| BD-002 | 527 | 22 |
| BD-027 | 515 | 22 |
| BD-026 | 506 | 22 |
| BD-003, BD-009 | 256 each | 10 |

## The four decisions of RC-08

| | Decision | Options | Recommended | Blocked without it |
|---|---|---|---|---|
| A | BD-031 must resolve remedies against a verb registry that BD-196 brings, and BD-196 waits on BD-031 | Move the criterion to BD-196.3; or split BD-196 so that its M0 part comes first | Move it | BD-031 and everything behind it |
| B | `xtask lint fix-routes` has 28 findings | Read the live acts, register the missing ones, and mark each remedy M1 where no M0 command raises it; or leave the findings | The first | BD-196.3 |
| C | 314 `planner_fitted_at_truth_theta` has no raising crate | `forl-arena`; or another crate | `forl-arena`, which BD-149.2 already names as the battery evaluator | BD-031's criterion on P1 rows |
| D | Raisers registered under E-WK0-03 wait for ratification, and `forl-world` raises six codes registered to others | Ratify and register; amend; or reject | Ratify and register | `xtask lint refusals` |

The owner took the recommendation in all four. ADR-030 holds the rulings and their limits. ADR-031 holds the four of 2026-12-29.

## Result

| Check | Before | After |
|---|---|---|
| `xtask lint refusals` | 11 open sites, all in `forl-world` | 0 |
| `xtask lint fix-routes` | 28 findings | 5, each waiting for the owner |
| §60.9 P1 subcases without a raiser | 1 | 0 |
