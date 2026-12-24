# DRAFT: what follows from the stall that BET-18 names

- **Status:** draft for the owner. It has no number, and nothing in it is in force.
- **Bead:** RC-16
- **Rule in question:** plan §70.2 rule 2. If no bead in the open M0/M1 blocker closure closes for more than 14 days, BET-18
  is falsified. The fallback is an ADR by the owner that re-scopes the blocked gate.

## What happened

**By that rule BET-18 was falsified on 2026-12-18 at 02:26:04Z, and nobody saw it.** Later closes do not undo that. `xtask lint wip` could
have told, but it refuses to run without an allocation log, and there is none. `xtask lint wip --stall` now needs the tracker alone. Asked about
the past, with the tracker as it stood in git then, it answers (`evidence/RC-16/stall.csv`):

| Asked about | Answer | Last close in the closure |
|---|---|---|
| 2026-12-18 02:00Z | no stall | 2026-12-04 02:26:04Z |
| 2026-12-18 03:00Z | stall, 14 days | the same |
| 2026-12-22 14:00Z | stall, 18 days | the same |
| 2026-12-24 18:48Z | no stall | 2026-12-24 18:39:05Z |

The stall ended on 2026-12-22 with three closes that followed from the owner's rulings (ADR-030). BD-033 closed on 2026-12-24. If no other bead
of the closure closes, the line falls again on 2027-01-07 at 18:39:05Z. Nothing runs the check by itself yet. RC-03's nightly run is meant to.

The people and agents were not idle. Code landed for beads that cannot close, because each waits for the verdict of the one before it.

## The nine edges

The nine are those that a minimum cut of the longest chains picked on 2026-12-22. An edge is **technical** here if the later code uses the earlier
code, and **evidence** if only the verdict of the earlier bead is missing. RC-16 also offers a test that is easier to pass: if the later code has
landed with passing tests while the earlier bead is open, the edge is evidence. By that test the three edges marked * would be evidence too. To
cut them as well would bring B1 below to 22, 10, 20 and 51.

"Passing tests" are those of the crate in the whole suite on 2026-12-24.

| Edge | Class | Reason | What the repository shows |
|---|---|---|---|
| BD-031 → BD-033 | technical, met | the runtime refuses with codes from the registry | The registry's rows landed on 11-30 and the runtime on 12-03. BD-031 closed on 12-22 and BD-033 on 12-24, so this edge no longer holds anything |
| BD-281 → BD-043.1 | evidence | BD-281 says whether `fs-qty` may be used directly or a worker has to stand in | `forl-qty` landed on 12-03 and has used `fs-qty` directly since 12-22, at a pinned revision. 12 passing tests, BD-281 open |
| BD-281 → BD-043 | evidence | the same | the same |
| BD-043.1 → BD-043.2 * | technical, met | `volume.rs` uses `BasisTag`, `QtyError` and `QtyLaw` from `unit.rs` | both are on main, in `forl-qty` with its 12 passing tests |
| BD-043.2 → BD-043.3 * | technical, met | `exact.rs` uses `VolumeBasis` from `volume.rs` | the same |
| BD-043 → BD-046 * | technical, met | `claim.rs` uses `Additivity`, `ExtBy` and `WeightBasis` from `forl-qty` | both are on main. `forl-claim` has 9 passing tests |
| BD-043 → BD-052 | not settled | BD-052 names five types of `forl-qty` and `registries/units.toml` as inputs, and the crate registry lets `forl-basis` use it. The code so far does not | `forl-basis` has 16 passing tests, and `forl-balance`, which builds on it, 111. But BD-052's composition of maps and its composite digest are not written, and they may need `forl-qty` |
| BD-046 → BD-052 | evidence, kept by a ruling | the crate registry has no edge from `forl-basis` to `forl-claim`, so the code may not use it | the same tests. Ruling S2 G03-I12 is binding: the edge "stays as an ordering edge" |
| BD-062 → BD-049 | technical, met in part | the forecast ledger is to live in `forl-ingest` | `forl-ingest` has 70 passing tests. BD-049's own code is not written, so the test by a landed crate is not possible here |

"Met" means that the earlier code is there. Its bead can still fail its review, and the later code may then have to change.

## Options

The length of a chain is the number of open beads on the longest path to the end, all counted alike. It says nothing about days.

| Option | First season runner (BD-159.1) | Command line (BD-101.1) | M0 exit (BD-104) | M1 exit (BD-213) |
|---|---|---|---|---|
| Today | 30 | 14 | 24 | 59 |
| **A**, until work may start | 20 | 8 | 20 | 49 |
| **A**, until beads may close | 30 | 14 | 24 | 59 |
| **B1**, the two edges from BD-281 | 25 | 10 | 20 | 54 |
| **B2**, also BD-046 → BD-052, against the ruling | 24 | 10 | 20 | 53 |
| **B3**, also BD-043 → BD-052 | 20 | 10 | 20 | 49 |
| **C** | 30 | 14 | 24 | 59 |

- **A. Work may start on a blocked bead when the code before it is on main with passing tests.** This allows what has been done anyway, and it is
  the only option that also frees BD-049, which makes the command line shorter. It lets no bead close earlier, so the line of 14 days would fall
  again. Work that starts this way may be lost if the earlier verdict goes the other way. The first row counts the nine edges only. The rule as worded
  would cover every edge like them.
- **B. Evidence-only criteria move to beads of their own, which block the exit of M0.** Beads can then close on their own code. No criterion is
  dropped. If BD-281's verdict turns out against the direct use of `fs-qty`, BD-043.1 has to be opened again, and every bead that closed on it
  has to be looked at.
- **C. No M1 work until M0 moves.** This follows the rule's intent most closely. All hands go to M0, nothing is built on a verdict that may still
  change, and the tracker shows what holds M0 up. It shortens nothing, and hands alone do not close the first beads of M0's three
  longest chains, BD-027, BD-026 and BD-002: each also waits for an answer below.

A can be combined with B. The M0 exit has no shorter chain than 20 under any of them. Under B the longest chain to it, and to the command line,
begins at BD-002.

**Recommended: B1.** It needs no ruling to be reversed and no guess about code that is not written. B2 and B3 can follow when BD-052's maps exist
and show whether they need `forl-qty`.

## Four more questions for the owner

1. **May `forl-unitops` grow past its signed 32,000 lines, and what becomes of the 15% cap on checking code?** BD-027 waits for both, and the
   longest chain to each of the four ends above begins there. At 8a88aa95 `xtask loc` counts 34,375 lines in that crate, 7.4% over its plan, and
   no `BUDGET-AMEND` covers them. The check fails for it, but it is not among the lints that run before a push. Checking code is 15.29% of all
   code (21,664 of 141,666 lines). ADR-030 F kept the cap, so either about 490 lines of `xtask` go, or the other crates grow by about 2,800.
2. **Which build orchestrator is the official one?** BD-026 cannot close until `AGENTS.md` names it. ADR-030 lists the question as not decided.
   The name alone does not close it: its two lanes, their budgets and its test are not written. Builds run on `rch` workers and `dsr` hosts now. The longest chain that begins at BD-026 is one bead shorter than the longest of all, and so is
   the longest that begins at BD-002.
3. **Where are the two durable archive stores?** BD-002 waits for their names (OPEN-DATA-03, due 2026-12-15). Under B it is the first bead on the
   longest chain to M0's exit.
4. **What counts as a source of agent-hours?** None exists, so the 15% and 25% lines of the same rule have never been measured. Lines changed
   per phase, which `xtask lint commits` counts, are not hours.

## Not decided

Everything above. Until the owner rules, the 14 days, the exemptions and all edges stay as they are, and no bead is closed to clear the
signal.
