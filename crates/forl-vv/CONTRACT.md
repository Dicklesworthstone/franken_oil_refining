# `forl-vv` contract

Layer T (verification and tools), codename Crosscheck. In the workspace since M0 (§56, §60.3, §64 to §66; BD-086).

## Charter

Which gate holds which claim, what a run of a gate settles, and the lints that keep the gate register, the claim rows, the runs on record and the beads in agreement. The crate runs no gate: a gate passes by its own run.

## API

The rows are `forl-registry`'s: `Gates` (`registries/gates.toml`), `GateRuns` (`registries/gate_runs.toml`) and `read_claims` (`forl-claims.json`). `xtask check-forl-claims`, built with xtask's feature `vv`, reads the files and prints what this crate finds. A `Fault` names the rule, the row and what was found there.

- `claims::check(rows, registers)`: every gate and arm due by `ROWS_PHASE` (M0) has a row (`claims/no-row`), and no row speaks of a crate or a gate of a later phase (`claims/early-row`, `claims/unknown-crate`; §65.4 lint 6). A row binds registered gates (`claims/unknown-gate`) that have a predicate (`claims/no-predicate`) and are of its own kind (`claims/two-kinds`). A row that states a number has a gate of its kind among those that must pass (`claims/control-only`), and it names every crate that the register gives as an owner of its gates (`claims/owner`). For each gate, the row or the register names a planted defect and an honest control (`claims/one-sided`). A run that a row cites is a finished run of that gate and arm under today's predicate (`claims/run`). A row claims no more determinism and no wider host scope than the weakest of its crates and all they depend on has shown, foundations included (`claims/ceiling`). A row that another one replaced holds no gate, and the other one is in the file (`claims/superseded`).
- `claims::state(row, registers)`: what a row may be cited as today, by §65.3's table (`GateState::derive`) from the runs that it cites. A cited run that failed makes the row `Refused`. A row that is not implemented in full is never `Green`, whatever its gates say.
- `claims::before_the_run`: an arm whose crate comes in a later phase is `NotApplicable`; one whose crate is due and missing is `Pending`.
- `lpred::beads` reads the tracker's export. `lpred::runs` and `lpred::acceptance` (L-PRED): a run on file names a registered gate and arm, and a bead that copies a clause of a predicate copies its numbers too.
- `lpred::oracles` and `lpred::schedules` (L-PRED for `registries/oracles.toml`; BD-093): an oracle is used at a registered gate, arm and phase, and a bead that says at which phase an oracle is `SourceVerified` or `Executable` agrees with its row. A sentence counts with the first phase after the word, and with the gate between the two if it names one.
- `oracles::settles(row, wanted, run)`: a run settles a comparison with an oracle only at an arm where the row lets code run against it. The run of an arm that only checks the source is refused with 601 `gate_run_scope_mismatch`. `oracles::receipts` finds a receipt in the register that no passed run of that gate and arm backs; `claims::check` asks it. `claims::state` keeps a row `Ungated` as long as an oracle that it names in `corpus_refs` cannot be compared at one of the gates that must pass.
- `odds::check`: for a gate that counts hits, both chances that the register states follow from its rule, and they keep §66.1's limits: 0.80 or more at `p_good`, 0.10 or less at `p_bad`. `odds::may_run` refuses a run of a statistical gate whose chances nobody has declared: 715 `operating_characteristic_undeclared`, exit 3. `check-forl-claims --import` asks it for every record. A record declares them by naming its study in `study_decl`.
- `readiness::ReceiptPredicate`: which runs have to be on record before something may start (`AllOf`, `AnyOf`, `Observe`, `When`). A closed bead is no run. `readiness::OnRecord::verdict` says what a gate reads now: every scope and configuration in which it was ever run counts with the run that ended last, and one that failed fails the gate. A setting that is no longer used is let go by a later run on file that reads `NotApplicable`.
- `runs::GateRunRef` is `forl-wire`'s frame. `Wanted::covered_by` refuses a run that differs from the claim in gate, predicate, arm, scope, configuration, revision or window: 601 `gate_run_scope_mismatch`, exit 8, naming the fields. `runs::additions` writes the rows for records that the file lacks, and `runs::lost` finds a run that is gone or changed.
- `selection::select(evidence)`: which core closure FORL builds on (BD-281; §59.2, §66.2). It reads the committed stack lock, BD-040's dispositions and each host's records, and gives G-SUB-RESOLVE's verdict clause by clause for each host, the path (`direct`, or `f-tool` with the admitted slices) and the decision on KILL-FLG-01. A record whose first line does not name the committed lock is an error, and so is another host's record or a disposition for another toolchain than the lock's. A clause without an honest run is pending, and so is a host whose runs did not come to their end: their last line says that every step held, and names the host's other records by their digests. A claimed slice that did not give the reference's results on both hosts is refused (`selection/slice`). `Selection::records` writes the runs for `gate_runs.toml`. Both gates are about both hosts, so no run says `Pass` before both have shown their part. `xtask select-closure` reads and writes the files.

## Invariants

- `#![forbid(unsafe_code)]` at the crate root (L-11).
- No file, network, process or clock. The tests read the repository's own registers as constants.
- An `Indeterminate`, `Pending` or `NotApplicable` run is never a pass.
- `forl-claims.json` holds no state. `GateState` is worked out from what is on record.

## What a clean run does not prove

- That a gate was run, or that a planted defect was tried. The rows of M0 cite no run yet, so none of them is `Green`.
- That two beads with the same threshold in different words agree. `lpred::Copies::unjudged` lists the pairs that nobody can compare this way; `check-forl-claims` prints their number.
- That the chances of a gate with another rule than counting are right. The register names the gates whose study has to declare them, and a record only has to name that study: nobody opens it here.
- That every gate that rests on chance is marked. `gen_gates.py` finds them by words in their predicates and fails when one is in none of its lists. A gate that samples and uses none of those words is not found.
- That every host was asked. `OnRecord::verdict` knows only the settings that are on file; which ones a gate needs is for its predicate to say.
- That no run was taken away between two commits. `check-forl-claims --before FILE` compares, and no lint calls it with the parent's file yet (BD-088).
- That a bead's words about an oracle agree where a sentence names several oracles or no phase, or says what must not be. `lpred::Schedules::passed_over` counts them, and `check-forl-claims` prints their number.
- That a claim names every oracle that it rests on. No row of M0 names one, so nothing is held back by the rule yet.
- That kill rules declare their chances. They are not in this register.

## Differences from the bead

- **29 gates leave their chances to the study, and two that count (`G-CVC-02`, `G-M1-RECON`) state no `p_bad`.** The plan does so, and the register copies the plan. Until a study declares them, no run of theirs is taken in.
- **`claim_class` is not in a row.** §65.2 has it beside `kind`, and each follows from the other, so only `kind` is written.
- **Nothing has shown a determinism class yet.** Until BD-090 brings the measured ones, every crate counts as `C4Uncontrolled` on one host, and every row claims just that.
- **The rows `INV-RT-03`, `PD-01` and `PD-08`** are due at M0 and have no predicate in the plan. They are held, without a claim row.
- **L-GATE is not here.** `xtask lint gates` runs from week 0 on, and this crate begins with M0, so the rules are `forl_registry::lgate`.
- **The plan's table of oracles (§64.7) and the beads' words are compared with the register, not generated from it** (BD-093). BD-093's manifest of a phase names crates and features, and a row names only crates.
- **BD-036.2's snapshot form** of L-GATE and L-PRED does not exist, so nothing here is compared with it.

## Determinism

C0 across architectures for every check but `odds`, which compares floating-point sums with the plan's rounded numbers and allows 0.0006.

## Budget

Capped together with `xtask` at 15% of the workspace's lines (§60.3 "cap", §60.8). `registries/loc_budget.toml` gives this crate 3,000 lines at M0.

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "lints", paths = ["src/lpred.rs", "src/odds.rs"], forbid_imports = ["claims", "runs"] },
  { name = "runs", paths = ["src/runs.rs", "src/readiness.rs"], forbid_imports = ["claims", "lints"] },
  { name = "selection", paths = ["src/selection.rs"], forbid_imports = ["claims", "lints", "runs"] },
  { name = "oracles", paths = ["src/oracles.rs"], forbid_imports = ["claims", "lints"] },
  { name = "claims", paths = ["src/claims.rs"] },
]
```
