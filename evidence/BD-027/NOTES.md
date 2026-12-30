# BD-027: every crate inside a budget, every module inside a charter

Code: `xtask/src/loc.rs`, `xtask/src/check_scope.rs`, `registries/loc_budget.toml`, the charter block of each crate's
`CONTRACT.md`. Measured on `2e40c3d3`, on an x86-64 build host.

- `loc.jsonl`: `xtask loc` on the live workspace, exit 0. 34 crates, 177,244 lines, no finding. Checking code is
  13.5% of them (23,993, all of it `xtask`). Six crates stand above 80% of their plan and are warned about.
- `check_scope.jsonl`: `xtask check-scope` on it, exit 0: 574 modules.
- `test_bd_027.txt`: `cargo test -p xtask --test bd_027`. 6 passed.

| Criterion | Where it is shown | Met |
|---|---|---|
| A row for every crate | `loc/missing-crate-row`; 0 findings live | yes |
| Warn at 80%; amendment at 100% | `thresholds_79_80_100_ceiling_amendments_and_program_freeze` | yes |
| Blocked at the ceiling, but for shrinking changes or an amendment | the same test | yes, see 1 |
| `forl-vv` and `xtask` within 15% | `ceremony_cap_15pct_…`; live share in `loc.jsonl` | yes |
| At most 3 kLOC for each bead; 12 kLOC on one bead fails | `validation_g02_q2_bead_size_…`; live over `.beads/issues.jsonl` | yes |
| The phases add up to the crate | the same test; `amended_lines_keep_to_the_range_and_to_the_size_of_a_bead` | yes, see 2 |
| Every counted bead names its crate and has a slice of its own | `loc/bead-without-owned-crate` | yes, see 3 |
| Planned numbers are measured or justified | `registries/loc_budget.toml` | yes, see 4 |
| A row without a number, a reason or in the wrong range fails before any threshold | `validation_g02_q2_…` | yes |
| `check-scope`: one family for every module, no forbidden import | `check_scope_l9_…` | yes |
| Exits 8, 2, 5 and 6; no `FORL-REF` | asserted in all of them | yes |

1. The exception for a shrinking change needs `--base`, a folder with the older tree. The push gate runs `loc` without it, so
   there a crate at its ceiling is stopped even by a change that makes it smaller. That errs on the safe side. The nearest
   is `xtask`, at 87% of its ceiling and at 100.0% of its plan (23,993 of 24,000 lines): one more module there needs a saving first.
2. An amendment raises a crate's number and does not say in which phase the new lines fall. The added test puts them into the
   crate's largest phase, where all five stay far under 3 kLOC for each bead. Put into a phase without a bead, they are found.
3. The lint checks the crate's name. That each bead can be verified alone is a matter of its text: all 722 beads that name a crate have acceptance criteria, and
   701 name the test, script or evidence that shows them. Of the other 21 (RC-35 to RC-66), 15 are closed on named records.
   Not counted are epics, the exit reviews, and beads that only measure or decide.
4. Several rows, such as `forl-flowsheet` and `forl-world`, give only the plan's own range as their reason. The two were too
   small, and ADR-031 B raised them. `forl-registry` stands above its range by the owner's word (ADR-030 F).

An independent reader went through the criteria on 2026-12-29, before the close; the figures were taken again on 2026-12-30. The notes above are what that reader asked for.
This does not assert G-VV-RGR-09 (BD-325) or a decision on KILL-VV-CEREMONY (BD-212).
