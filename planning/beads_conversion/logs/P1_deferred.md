# P1 deferred bead changes

Append-only. Each row is a change a P1 slice intends for a bead in an unfinished group (or an edge whose consumer is in one). Apply when the group is done.

| Slice | Ref | br id | Exact change | Reason |
|---|---|---|---|---|
| S1 | BD-274 | forl-m5exit-hrww | Add to Gates/Design: "KILL-M5-SCALE is decided by BD-335 (§70.17 decider); this exit records BD-335's decision record (Fired, NotFired or Pending) unchanged and never re-decides it." Keep the title. | P1 S1 G01-33 (principle 1: §70.17 decider table governs over the title). BD-274 is in G14 (unfinished). |
| S1 | BD-335 | forl-adopt5-09pz | Add to Gates/Outputs: "Decides KILL-M5-SCALE (§70.17); BD-274 records the decision." Add to Inputs: name each WK0 output it reads (rows of `registries/owner_rulings.toml`, `registries/archive_snapshots.toml`, the forecast index) as run-time inputs; an unnamed or absent row is refused before the run. | P1 S1 G01-33 and G01-Q11 (principles 1 and 6). G14 unfinished. |
| S1 | BD-329 | forl-seedpk-xi3l | Add to Inputs: name each WK0 output it reads (the `registries/owner_rulings.toml` rows and archive rows) by row id, as run-time inputs; an unnamed or absent row is refused before the run. | P1 S1 G01-Q11 (principle 6). G11 unfinished. |
| S1 | BD-242 | forl-m2exit-m7mv | Name the exit script in the Test plan as `scripts/e2e/bd_242_m2_exit.sh` (the name PHASE-M2 and PHASE-M2-PUBLIC already cite), or name another; then PHASE-M2 and PHASE-M2-PUBLIC are updated to the bead's name and their Guidance line removed. | P1 S1 G01-Q21 (principle 8: the exit bead's name governs). G11 unfinished; the phase-epic edit waits on it. |
| S1 | BD-235 | forl-p-exit-3ntt | Name the exit script as `scripts/e2e/bd_235_m2_pilot_exit.sh` (cited by PHASE-M2-PILOT) or another; then PHASE-M2-PILOT is updated to match. | P1 S1 G01-Q21. G11 unfinished. |
| S1 | BD-259 | forl-m3exit-2smt | Name the exit script as `scripts/e2e/bd_259_m3_exit.sh` (cited by PHASE-M3) or another; then PHASE-M3 is updated to match. | P1 S1 G01-Q21. G12 unfinished. |
| S1 | BD-268 | forl-m4exit-hqae | Name the exit script as `scripts/e2e/bd_268_m4_exit.sh` (cited by PHASE-M4) or another; then PHASE-M4 is updated to match. | P1 S1 G01-Q21. G13 unfinished. |
| S1 | BD-274 | forl-m5exit-hrww | Name the exit script as `scripts/e2e/bd_274_m5_exit.sh` (cited by PHASE-M5) or another; then PHASE-M5 is updated to match. | P1 S1 G01-Q21. G14 unfinished. |
| S1 | BD-288 | forl-m6exit-d6la | Name the exit script as `scripts/e2e/bd_288_m6_exit.sh` (cited by PHASE-M6) or another; then PHASE-M6 is updated to match. | P1 S1 G01-Q21. G14 unfinished. |
