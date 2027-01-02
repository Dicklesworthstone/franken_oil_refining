# `forl-vv` contract

Layer T (verification and tools), codename Crosscheck. In the workspace since M0 (§56, §60.3, §64 to §66; BD-086).

## Charter

Which gate holds which claim, what a run of a gate settles, and the lints that keep the gate register, the claim rows, the runs on record and the beads in agreement. It also reads the plan's beads and says what a tracker lacks of them. The crate runs no gate: a gate passes by its own run.

## API

The rows are `forl-registry`'s: `Gates` (`registries/gates.toml`), `GateRuns` (`registries/gate_runs.toml`) and `read_claims` (`forl-claims.json`). `xtask check-forl-claims`, built with xtask's feature `vv`, reads the files and prints what this crate finds. A `Fault` names the rule, the row and what was found there.

- `claims::check(rows, registers)`: every gate and arm due by `ROWS_PHASE` (M0) has a row (`claims/no-row`), and no row speaks of a crate or a gate of a later phase (`claims/early-row`, `claims/unknown-crate`; §65.4 lint 6). A row binds registered gates (`claims/unknown-gate`) that have a predicate (`claims/no-predicate`) and are of its own kind (`claims/two-kinds`). A row that states a number has a gate of its kind among those that must pass (`claims/control-only`), and it names every crate that the register gives as an owner of its gates (`claims/owner`). For each gate, the row or the register names a planted defect and an honest control (`claims/one-sided`). A run that a row cites is a finished run of that gate and arm under today's predicate (`claims/run`). A row claims no more determinism and no wider host scope than the weakest of its crates and all they depend on has shown, foundations included (`claims/ceiling`). A row that another one replaced holds no gate, and the other one is in the file (`claims/superseded`).
- `claims::state(row, registers)`: what a row may be cited as today, by §65.3's table (`GateState::derive`) from the runs that it cites. A cited run that failed makes the row `Refused`. A row that is not implemented in full is never `Green`, whatever its gates say.
- `claims::before_the_run`: an arm whose crate comes in a later phase is `NotApplicable`; one whose crate is due and missing is `Pending`.
- `lpred::beads` reads the tracker's export. `lpred::runs` and `lpred::acceptance` (L-PRED): a run on file names a registered gate and arm, and a bead that copies a clause of a predicate copies its numbers too.
- `lpred::oracles` and `lpred::schedules` (L-PRED for `registries/oracles.toml`; BD-093): an oracle is used at a registered gate, arm and phase, and a bead that says at which phase an oracle is `SourceVerified` or `Executable` agrees with its row. A sentence counts with the first phase after the word, and with the gate between the two if it names one.
- `oracles::settles(row, wanted, run)`: a run settles a comparison with an oracle only at an arm where the row lets code run against it. The run of an arm that only checks the source is refused with 601 `gate_run_scope_mismatch`. `oracles::receipts` finds a receipt in the register that no passed run of that gate and arm backs; `claims::check` asks it. `claims::state` keeps a row `Ungated` as long as an oracle that it names in `corpus_refs` cannot be compared at one of the gates that must pass.
- `plan::read(text)` and `Plan::check` (BD-036.1): the packages, beads, triggers and day-one list of the plan's Part XI as records. A line of another form is an error with its number. `check` finds a bead or package that is twice there, an edge to one that is not (`beads/unknown`), to one that is listed later (`beads/order`) or that belongs to a later phase (`beads/phase`), and a day-one list that differs from the beads that wait for nothing (`beads/day-one`).
- `import::import(plan, tracker)` and `import::verify`: one issue for each record, found by its external reference, and then every edge that is missing. `Tracker` is the trait behind which the issues are. Whoever waits for a split epic also waits for its last child (§72.2 rule 7); the parts of a bead that is no epic stand side by side. A package's order is words in its card and no edge. A closed issue is never written to, a description that somebody wrote stays, and what the tracker has beyond the plan is reported and left alone. The title and the priority are the plan's: one that differs is replaced, and the report says what it was. A bead that the plan makes conditional is deferred once, and whoever opens it later keeps it open.
- `odds::check`: for a gate that counts hits, both chances that the register states follow from its rule, and they keep §66.1's limits: 0.80 or more at `p_good`, 0.10 or less at `p_bad`. `odds::may_run` refuses a run of a statistical gate whose chances nobody has declared: 715 `operating_characteristic_undeclared`, exit 3. `check-forl-claims --import` asks it for every record. A record declares them by naming its study in `study_decl`.
- `readiness::ReceiptPredicate`: which runs have to be on record before something may start (`AllOf`, `AnyOf`, `Observe`, `When`). A closed bead is no run. `readiness::OnRecord::verdict` says what a gate reads now: every scope and configuration in which it was ever run counts with the run that ended last, and one that failed fails the gate. A setting that is no longer used is let go by a later run on file that reads `NotApplicable`.
- `runs::GateRunRef` is `forl-wire`'s frame. `Wanted::covered_by` refuses a run that differs from the claim in gate, predicate, arm, scope, configuration, revision or window: 601 `gate_run_scope_mismatch`, exit 8, naming the fields. `runs::additions` writes the rows for records that the file lacks, and `runs::lost` finds a run that is gone or changed.
- `selection::select(evidence)`: which core closure FORL builds on (BD-281; §59.2, §66.2). It reads the committed stack lock, BD-040's dispositions and each host's records, and gives G-SUB-RESOLVE's verdict clause by clause for each host, the path (`direct`, or `f-tool` with the admitted slices) and the decision on KILL-FLG-01. A record whose first line does not name the committed lock is an error, and so is another host's record or a disposition for another toolchain than the lock's. A clause without an honest run is pending, and so is a host whose runs did not come to their end: their last line says that every step held, and names the host's other records by their digests. A claimed slice that did not give the reference's results on both hosts is refused (`selection/slice`). `Selection::records` writes the runs for `gate_runs.toml`. Both gates are about both hosts, so no run says `Pass` before both have shown their part. `xtask select-closure` reads and writes the files.

## Invariants

- `#![forbid(unsafe_code)]` at the crate root (L-11).
- No file, network, process or clock in the library. The tests read the repository's own registers as constants; `bd_158_3_store` writes a log into a folder of its own and asks `cargo tree`.
- Crates that may not know each other meet here, in tests behind the feature of their phase. Under `vv-m1`, `bd_141_draws` has `forl-gym-contract` and `forl-runtime`, and `bd_158_3_store` keeps the obligations of `forl-warrant` in the journal of `forl-store` (INV-WAR-19). `bd_158_season` takes a card of `forl-gym-contract` through the checker and keeps its record in that journal. `bd_360_gate` is the run of G-XT-03:M1: `forl-tankage`'s ledger blends a gasoline and a diesel, `forl-lab` says what four methods would report of them, and the gate has to tell that laboratory from five that are wrong in one place. In `inv_war_3`, which has nothing but documentation tests, 14 types of a season turn into neither an `AuthorityProof` nor an `EffectIntent` (INV-WAR-3).
- An `Indeterminate`, `Pending` or `NotApplicable` run is never a pass.
- `forl-claims.json` holds no state. `GateState` is worked out from what is on record.

## What a clean run does not prove

- That a gate was run, or that a planted defect was tried. The rows of M0 cite no run yet, so none of them is `Green`.
- That two beads with the same threshold in different words agree. `lpred::Copies::unjudged` lists the pairs that nobody can compare this way; `check-forl-claims` prints their number.
- That the chances of a gate with another rule than counting are right. The register names the gates whose study has to declare them, and a record only has to name that study: nobody opens it here.
- That every gate that rests on chance is marked. `gen_gates.py` finds them by words in their predicates and fails when one is in none of its lists. A gate that samples and uses none of those words is not found.
- That the plan says what somebody meant. `plan::read` holds the tables to their form and to each other.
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

- **`xtask beads import` needs the feature `vv`** (BD-036.1). xtask stands at its limit of lines and begins with week 0, and the rules need room, so they are here.
- **An import makes a short card, not the long descriptions** that `planning/beads_conversion` wrote. It leaves those alone.
- **Run it with `--dry-run` first on a tracker that people work in.** It then names every write. In FORL's own tracker some thirty priorities differ from the plan's, by rulings, and an import would put the plan's back.
- **A conditional bead is made as a deferred issue**, which `br ready` does not offer.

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
  { name = "plan", paths = ["src/plan.rs"], forbid_imports = ["claims", "lints", "runs", "selection", "oracles", "import"] },
  { name = "import", paths = ["src/import.rs"], forbid_imports = ["claims", "lints", "runs", "selection", "oracles"] },
  { name = "claims", paths = ["src/claims.rs"] },
  { name = "season", paths = ["src/inv_war_3.rs"], forbid_imports = ["claims", "lints", "runs", "selection", "oracles", "plan", "import"] },
]
```
