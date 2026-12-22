# ADR-030: the owner's week-0 rulings of 2026-12-22

- **Status:** accepted
- **Date:** 2026-12-22
- **Decider:** the project owner, in the working session of that day, by choosing one of the options put to them
- **Beads:** RC-08, BD-031, BD-196.3, BD-027, BD-002, BD-003, BD-009, RC-06, RC-07, RC-15.1

Each row gives the question as it was asked, in short, and the option chosen.

| # | Question | Ruling | Where it is applied |
|---|---|---|---|
| A | BD-031 must show that each entrant remedy resolves to an installed verb, but the verb registry comes with BD-196, which waits on BD-031 | The criterion moves word for word to BD-196.3 | Plan rows BD-031 and BD-196; both beads |
| B | The remedy lint has 28 findings | Point it at the live `registries/human_acts.toml`, register the missing acts, and mark the 15 verb remedies as raised from M1 | See "Limits of ruling B" |
| C | No crate is named as the raiser of 314 `planner_fitted_at_truth_theta` | `forl-arena`, the battery evaluator | §60.9; `registries/refusals.toml` |
| D | Raisers registered under erratum E-WK0-03 wait for ratification, and `forl-world` raises six codes that §60.9 gives to other crates | All of E-WK0-03 is ratified, and `forl-world` is registered for 510 `observation`, 702, 703, 704, 710 and 944 | §60.9; `registries/refusals.toml`; `LEAD_INTEGRATION_LOG.md` |
| E | 26 WK0 files cannot be served by their publishers, so two corpora can never be complete | A file counts as `SourceGone` when a second client confirms the failure and any Internet Archive copy is recorded. The gap stays listed | BD-003, BD-009, BD-013 |
| F | `forl-registry` and `xtask` are above their planned size | `BUDGET-AMEND-001` (11.0 kLOC) and `BUDGET-AMEND-002` (24.0 kLOC). The 15% ceremony cap stays and keeps reporting | `registries/loc_budget.toml` |
| G | Which two stores hold the archive's durable copies | The external 16 TB USB drive and the operator's Linux workstation | See "Limits of ruling G" |
| H | How the weekly forecast round gets EIA's past data, and where it runs | EIA's API with the owner's own key; the operator's Mac | RC-07 |
| I | May the round-1 scores be published | Yes, misses included | `docs/forecast/round_1_results.md` |
| J | Which description the public repository carries | "Early-stage Rust simulator of oil refining with exact material accounting, meant to become a gym where AI agents run whole refining companies. Synthetic plants only so far; nothing calibrated yet." | GitHub |

## Limits of ruling B

The question said that a remedy is marked M1 only after checking that no M0 command raises it. Ten of the 15 pass:

- 206 and its three `forl-warrant` subcases, 403 and its two subcases, and 404. No code raises them, `check()` has no step
  for them, and the first tasks that do raise them are M1 or later. Their rows stay registered at M0 (BD-080). This
  narrows P1 ruling S2 G05-I3, which put 403 and 404 at M0; BD-102 is changed to match.
- 405 `simulate_skipped_with_effect` and `loss_matrix_unsimulated`. The plan already raised them from M1.

Five do not pass. They stay findings of `xtask lint fix-routes`, and a test pins that list:

| Refusal | Who can raise it at M0 | Verb that its remedy needs, from M1 |
|---|---|---|
| 212 `transfer_validation_missing`, `transfer_validation_expired` | `forl-claim` | `study_declare` |
| 313 | `check()`, which `forl warrant release` runs | `investigate_open` |
| 406 | `check()`, which `forl warrant release` runs | `plan_solve` |
| 715 `operating_characteristic_undeclared` | `forl-vv` (BD-086) | `study_declare` |

Each needs either its verb at M0 or a remedy that works without one. That is the owner's choice, under RC-08.

Nine acts were missing from §44.7 and are registered. Each keeps the remedy's wording as its act text, admits no delegate
and covers no decision class. For three of them the plan names no role, so the role is marked [U]: releasing a
suspension, acknowledging an activation, and reviewing sanctions.

## Limits of ruling G

The option was put with a condition: it counts only if the workstation is in another building. It was then found to be on
the same local network as the Mac. Both copies are made and verified, but neither counts as the off-site one.
OPEN-DATA-03 therefore keeps its fail-closed default, and `registries/archive_snapshots.toml` names no store until an
off-site one is chosen.

## Not decided

- The reading of plan §49.3 behind one RC-01 test: a reader under a use grant is not a member of `tenants`.
- The build orchestrator (BD-026).
- Errata E-WK0-01 and E-WK0-02 on the §60.3 dependency cells.
