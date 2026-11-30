# BD-020: registry-lock ADR drafts and premise attribution

Bead `forl-lockadr-jwd` (P-01). The registry lock (ADR-017, single home §62.1) holds every durable schema until
ADR-003, ADR-004, ADR-005, INT-cc2-1..6, OPEN-C0BASIS-01 (together OPEN-OWN-18) and OPEN-R1-04 are ruled. This bead
writes the drafts the rulings will be made on. It decides no gate and no kill, freezes nothing and assigns no ADR
number: the lead numbers ADRs (§0.3; the next free number is ADR-030).

## The seven drafts (`docs/adr/drafts/`)

| Draft | Ratifier route | Unblocks | Wording |
|---|---|---|---|
| `DRAFT-prefix.md` | owner, OPEN-OWN-02 (default `forl-`) | BD-248, BD-053; crate and pack publication (lifts 914) | verbatim §0.8 ADR-001 |
| `DRAFT-refusal-registry.md` | lead, OPEN-R1-04 (P1 S1 G01-Q9) | BD-031, BD-059 | verbatim §0.8 ADR-005 |
| `DRAFT-time-triad.md` | lead, ADR-024 | BD-030, BD-060, BD-291 | verbatim §0.8 ADR-024 and ADR-003, plus the §25.1 `TimeTriad` |
| `DRAFT-component-ref.md` | owner, OPEN-OWN-18 | BD-029, BD-054 | lead summary of §14.3 and ADR-004 (INT-cc2-3) |
| `DRAFT-stream-state.md` | owner, OPEN-OWN-18 (after BD-058) | BD-054, BD-282 | verbatim §0.8 ADR-026, plus the §14.4 sketch |
| `DRAFT-world-index.md` | lead, FE-05 | BD-140, BD-141 | lead summary of §25.7 (FE-05) |
| `DRAFT-foil-ids.md` | lead, ADR-025 | BD-167 | verbatim §0.8 ADR-025 |

Each draft has TOML front matter between `+++` lines: `status = "Draft"`, `number = "unassigned"`,
`attribution = "lead_default"`, one ratifier route, `unblocks`, `waits_on`, `sources`, and the decision, why and
rejected fields. The body quotes the plan text verbatim. `scripts/owner/build_lock_drafts.py` builds every draft
from the assembled plan and refuses to overwrite. The tests rebuild them into a work directory and compare bytes, so
any drift between a draft and the plan fails.

The draft digests are in `check_output.json` (`drafts[].digest`).

## Premise attribution (`registries/premise_attribution.toml`)

Nine records:

- the seven §5.2 NONGOAL rows;
- ADR-022 (no fork of a sibling);
- `DATA-LANES`, the §49 lanes table (`LANE-PUB-A`, `-PUB-B`, `CAL-C`, `SYNTH`, `PILOT`).

Each record carries `attribution`, a premise key and a `policy` (action, decision, refusal). OPEN-OWN-15 is `Default`
in `registries/owner_rulings.toml`, so every record is `lead_default`. The policy never reads attribution: NONGOAL-01
refuses an OT write (`FORL-REF-401`) under either attribution, and a test checks this.

The four premises of OPEN-OWN-15, as premise keys:

| Premise key | Records |
|---|---|
| `no_real_time_control` | NONGOAL-01, NONGOAL-03 |
| `no_private_data_at_start` | DATA-LANES |
| `no_fork` | NONGOAL-06, ADR-022 |
| `loss_ordering` | no record yet |

NONGOAL-02, -04 and -05 carry `none`, and NONGOAL-07 carries `mor_case_boundaries`.

## What a ruling must contain (forward contract)

When OPEN-OWN-15 becomes `Ruled`, three things are required:

- The registry row gains `adr` and `adr_blake3`, the BLAKE3 of the ADR file. A differing digest fails with exit 8.
- The ADR names OPEN-OWN-15 and has a `Confirms:` line. That line lists record ids (such as `ADR-022`) or premise keys.
- `owner` attribution is valid only on a record whose id or premise is confirmed. Every other record stays
  `lead_default`.

Confirming the four premises does not cover NONGOAL-02, -04, -05 or -07. A full confirmation names them by id.
BD-001's checker accepts `adr_blake3` without a schema change. It was tested on a work copy of the registry with the
key added. The only rejection was `row_digest_mismatch`, which any row edit triggers; the ruling recomputes
`row_digest` as for any edit, so the row digest also covers `adr_blake3`. BD-032 should add the field to the
compiled schema.

## Checks and results

- Named check: "registry-lock draft and attribution check". It runs from `scripts/owner/lock_drafts.py`, standalone
  at WK0. BD-032 later ports it into `forl-registry`.
- Exit codes: 0 pass; 2 usage; 3 a rule failure; 5 unreadable input; 8 the ruling ADR's digest differs.
- `scripts/owner/test_bd_020.py`: 29 cases, all passing. They cover:
  - the honest drafts;
  - a missing draft, one without a ratifier, empty `unblocks`, a self-numbered draft, a freezing draft, an unknown
    bead and an unparseable draft;
  - the planted NONGOAL-03 `owner` attribution and its twin;
  - policy invariance;
  - `Ruled` on the four premises, on the full set and on ADR-022 alone (X2 #22);
  - an ADR file that is missing, a digest that differs and an unexpected status;
  - the builder's reproduction of the drafts.
- `scripts/e2e/bd_020_lock_drafts.sh` passes steps 1–5 (`e2e.jsonl`).
- The `gate` profile record (`gate.jsonl`) shows the planted defect rejected (exit 3) and the honest control accepted
  (exit 0). Its trust root is the owner registry's BLAKE3, `173572203e41…6f7b`.
- The OPEN-OWN-15 row digest read was `blake3:840144f8…d40d`.
- Fixtures are in `tests/fixtures/bd_020/`. `make_fixtures.py` writes them from the committed files and never
  overwrites differing bytes.

## Delivery

`delivery.jsonl` (`blake3:8df416ab56e46d66dc9f434bca8ae083383df70d2f67580ee8fffa898d98f527`) was written after the
drafts' commit `f861797f268bb7a8aaca8ad2a8b38c0a7082f5e1`. It holds the `human` profile records:

- one `draft_written` per draft, each with its BLAKE3;
- one `drafts_delivered` to the owner and lead roles through that commit on the public repository.

## Not done here

- No ADR is ruled, numbered or frozen.
- The runtime refusals the drafts anticipate are emitted later by their owner crates:
  - 914 `pack_prefix_unratified` (exit 7, `forl-matdb`);
  - 109 `SimTimeNs` overflow (exit 3, `forl-clock`);
  - 102 element closure (exit 3).
