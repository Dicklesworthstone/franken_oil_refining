# BD-037 fixtures (`cargo test -p xtask --test bd_037`)

Synthetic inputs for `xtask lint wip`, read with the live `registries/crates.toml` (xtask first WK0, forl-claim M0,
forl-arena M1).

- `issues.jsonl`: a six-bead tracker. The WK0 exit is open, so WK0 is current; the M0 and M1 exits block on x-m0
  (closed 2026-11-29) and x-m1 (open).
- `alloc_week.jsonl`: the week ending 2026-12-02T12:00:00Z. 84 agent-hours on x-wk0 (one charge by its `BD-901`
  reference) and 16 on x-m1 (M1, two phases ahead), so the AgentHours share is 16% and warns; 12.5 compute units on
  x-wk0. A 500-hour charge on x-m1 on 2026-11-20 lies outside the window and does not count.
- `research.jsonl`: one declared research allocation with its rationale, reported beside the share.
