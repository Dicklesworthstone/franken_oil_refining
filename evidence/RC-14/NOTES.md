# RC-14: which beads and gates stand behind each goal

Commit `a2f1274c9dfd935216741ddbe168ebab46ab079b`, on x86-64 Linux and aarch64 macOS, each on a clean clone.

`registries/goals.toml` has one row for each of the plan's 13 goals, 17 scenarios, 21 bets and 9 anti-goals. `xtask lint goals` reads the ids from
the plan itself, so a goal that the plan gains is a finding until it has a row.

| Criterion | Where it is shown |
|---|---|
| All rows resolve to real beads and gates | `<host>/rows.jsonl`: 60 rows, no finding. The lint also asks that a row names a bead that carries each of its gates |
| Removing a named bead or gate fails the lint and names the row | `nothing_that_a_row_names_can_go_missing` takes away every bead and every gate that the live register names, one at a time. `<host>/planted.txt` has a bead, a gate and a gate's label taken away through the command itself |
| A `scored` claim without a gate run fails | `only_a_gate_run_makes_a_gate_passed` and the twin "GOAL-02 claims to be scored" |
| The generated table is the same on two hosts | `<host>/table.md`, blake3 `9e27ad3e2c2627bd27f9675e21c65bf28ae0a5f4bf382bcf4d64ad5651808047` on both |

**The state of a row** is worked out from the records, and the register may claim less but not more: `scored` if the newest run on record of each of
its gates passes, against the gate as it is registered today; `slice landed` if one of its beads is closed or labelled `slice:landed`; `gated` if one of
its gates has a registered predicate; `designed` otherwise. When it landed, 8 rows had a slice landed, 41 were gated and 11 designed. This bead's own close raises two of the last, NS-17
and ANTIGOAL-09, which ask for such a register: 10, 41 and 9. No goal is scored.
A row that claims a landed slice also has to say in words what landed, and the table prints that.

**What the register shows.** For 11 of the 60 rows no registered gate decides: GOAL-01, NS-15, NS-17, BET-03, -04, -06, -07, -10, -14b, -16 and ANTIGOAL-09. Each of these rows says
what decides it instead, mostly a readout that a bead records. That is a finding for the owner, and no gate was made up to fill the gap. One of the 90 gates that are named,
MARKED-SEASON-CHECKS, is only cited by the plan and has no predicate.

**What this does not show**

- That finishing a row's beads would reach its goal. The mapping was judged row by row against the plan's text, by the session that wrote it.
- That a `slice landed` is a large slice. One closed bead of fifteen is enough, and the words beside it are the author's.
- That the register stays true by itself. Closing a bead that a row names can raise what the records show, and the lint does not ask for a higher claim.
