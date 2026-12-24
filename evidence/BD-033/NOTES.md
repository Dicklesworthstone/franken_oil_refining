# BD-033: jobs, budgets, cancellation and entropy in `forl-runtime`

Commit `67a69d480e060b4db3e6de8496fc8aef5912c1e4`, on native x86-64 Linux and native aarch64 macOS, each on a clean clone. Script: `scripts/e2e/bd_033_runtime_budgets.sh`. Its
output is in one folder for each host. The tests and scenarios below are in `crates/forl-runtime/tests/bd_033.rs` if no other file is named.

| Criterion | Where it is shown |
|---|---|
| Retries are charged to one budget, exhaustion refuses 903 with exit 4 | `budget_exhaustion_refuses_903`, `a_retry_pays_for_its_scratch_again`; `refusal.jsonl`, `over-budget` |
| No budget: 919, exit 2 | `undeclared_budget_refuses_919`; `refusal.jsonl`, `undeclared`. The script refuses itself the same way if its own budget is not declared (`no-budget.txt`) |
| Disk quotas for both roots; a write past the quota refuses 903 and writes nothing; the parity check covers the nested types | `scratch_quota_charged`; `refusal.jsonl`, `scratch-overrun` and `no-build-ssd`; `live_workspace_job_budget_decl_parity_passes` in `xtask/tests/bd_045_parity.rs` |
| Cancellation drains a region and leaves no task | `cancel_drains_region_no_orphan`, `a_parked_child_is_drained_too`; in a real runtime `a_job_that_ended_leaves_no_task_behind` |
| The seed tree gives the same digests on both hosts | `seed_tree.txt` is the same file in both folders, and the script compares it with the committed golden |
| The vault's entropy is the system's, and only `ScenarioVaultRegion` has `RANDOM` | `entropy_production_binds_os`, `a_job_has_the_capabilities_of_its_region`; `doc.txt`, where three examples must not compile |
| The lab's injected entropy is reproducible | `lab_entropy_injection_reproducible`, `the_lab_draws_from_its_entropy_seed` |
| Another source in production refuses 719, `runtime_entropy_mismatch`, exit 3 | `entropy_mismatch_refuses_719`; `refusal.jsonl`, `entropy-planted`; `xtask lint refusals` passes |
| Only this crate names asupersync, and it forbids unsafe code | `xtask lint all --gate G-WS-01` passes |
| No wall time and no trace fingerprint in a record for C0 or C1 | `no_wall_time_in_records` runs the sweeps at two different times and compares the bytes |
| Evidence from both hosts | this folder. The whole workspace passed at this commit on both hosts too: 2,801 tests, and xtask's 395 |

**The lab.** Each scenario ran under the seeds 0 to 999, then along the reversals that asupersync's explorer derives from the first seed, and
then under a window of seeds that the commit chooses. No seed had failed before, so the list of failed seeds is empty. The counts are the same on both
hosts, and no run broke an invariant. A second run against its own receipt found as many kinds of schedule again.

| Scenario | Fixed runs | Kinds of schedule | Runs in the window | Kinds there |
|---|---|---|---|---|
| `drain` | 1,032 | 1 | 232 | 1 |
| `commit` | 1,130 | 3 | 327 | 3 |

**Planted faults.** 48 small faults went into the code one at a time, 24 on each host, and all were noticed: 46 by tests that fail, two by a test
that then never ends. That was one version earlier. Since then only comments, the contract's wording and the script's list of digests have changed.

**What was wrong before.** The code of 2026-12-03 passed its tests, and an independent reader found nine things that it did not do. A job's wall
limit never reached the runtime. The region of a job was a name that nothing looked at. Every stop was reported as a request of the user. The sweep
over the seeds 0 to 999 was one exploration that began at seed 0. The test for cancellation cancelled nothing. All nine are repaired. A second look
found two defects in the repair: a job that asked for another job waited for ever, and work that panicked under an obligation left it open. Both have
tests now. A third look found nothing that stands against closing.

What this does not show:

- No gate. G-RT-01 is BD-295's to run.
- Cores and memory are declared and not enforced. A job is stopped at its next checkpoint and not before; one that never asks runs on and only loses
  its result. `CONTRACT.md` lists what else a budget does not do.
- No simulation runs on this runtime yet. The season in `forl-world` works without asupersync, and so nothing uses strict-entropy mode.
- The ratchet on schedules says something for the scenario `commit` alone. In `drain` the tasks share nothing, so all its schedules are one class.
- `Cx::current()` can still draw random numbers in any region, because asupersync lets that go by the type. A job has to use the context it is given.
