# ADR-031: four owner rulings of 2026-12-29

- **Status:** accepted
- **Date:** 2026-12-29
- **Decider:** the project owner, in a question dialog of the working session, by choosing one of the options put to them
- **Beads:** BD-002, BD-289, BD-026, BD-027, RC-03.1

Each row gives the question as it was asked, in short, and the option chosen.

| # | Question | Ruling | Where it is applied |
|---|---|---|---|
| A | Where does the off-site copy of the archive go? Two verified copies exist, but both are on the owner's home network | To the rented server `hz4`, into a folder that only the owner's account can read, with every file checked against its checksum. A server that the owner rents counts as the owner's | `registries/archive_snapshots.toml`; `docs/delivery/wk0_archive.md`; `evidence/BD-002/` |
| B | May the size limits of three crates rise to the top of the ranges that plan §60.3 allows? | Yes: `forl-unitops` 32.0 to 40.0 kLOC (`BUDGET-AMEND-003`), `forl-flowsheet` 15.0 to 18.0 (`BUDGET-AMEND-004`), `forl-world` 11.0 to 14.0 (`BUDGET-AMEND-005`). The 15% cap on checking code stays as it is | `registries/loc_budget.toml`; `xtask/push_gate.toml` |
| C | Which tool is the project's one official system for builds and checks? | `dsr`, with the owner's x86-64 Linux build host and the owner's M4 Pro Mac. A nightly full check may run there, capped at 32 core-hours | `AGENTS.md` §2 |
| D | The push gate should judge 90% of commits in under three minutes. In the replay it was 18 of 27. Is it fast enough to count as done? | Yes. RC-03.1 closes with the miss written down as a miss | `evidence/RC-03.1/NOTES.md` |

## Limits of ruling A

- ADR-030 G left the off-site store open, because the workstation stands on the same local network as the original. This closes it.
- OPEN-DATA-03 keeps its default: two operator-owned copies on different media, one of them off-site, neither on scratch storage. The ruling names stores
  that meet it. So the row in `registries/owner_rulings.toml` stays `Default`, and `open_data_03` in the archive register too.
- The question did not ask which of the copies count. The implementer counts the owner's workstation (hard disks) and the rented server (SSD), because they
  are on different media. The copy on the external drive is on an SSD too; it stays as a third one that nobody counts. The owner can name another pair.
- The restricted files, 33 of 9,281, lie in a folder of their own in each store, and only the owner's account can open it.
- This names the stores. BD-289 still has to record its copy run for all ten corpora, one of which is not captured yet, and BD-038 has to check both
  stores from a second machine.

## Limits of ruling C

- The ruling names the orchestrator. BD-026 stays open until its lanes run, with budgets and receipts.
- `rch` stays allowed for single builds and tests. It fails closed, as before.
- The Mac takes part once its build drive has room again.

## Limits of ruling D

The three minutes were timed on a host that other builds kept busy, so the criterion itself was never measured on an idle one. No check was dropped to get
faster, and none may be for that reason later.
