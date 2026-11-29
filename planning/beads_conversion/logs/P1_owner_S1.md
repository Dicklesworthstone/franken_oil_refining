# P1 owner questions · slice S1

Each item keeps the plan's stated fail-closed default, and the bead behaviour under that default is written into the
named beads. P1 decided none of these. People appear only by role.

| Item | Default applied | What the owner must decide | Beads that carry the default |
|---|---|---|---|
| G01-12 (OPEN-OWN-03, pilot target and sponsor) | `p_pilot = 0` and M2′ resourced. Outreach starts in week 0, the spine and §5.4 reading; errata E35 align §68.1 F7, §69.2 and §L.2 | The pilot target and sponsor (20–80 kb/d regional or specialty, mid-size complex independent, Canadian, or none), and whether a signed NDA and sponsor open the M2-PILOT branch | BD-016 forl-pilot-uvj; BD-280 forl-wk0exit-iek |
| G01-15 (OPEN-OWN-15, ratify the four premises) | `attribution = lead_default` on the NONGOAL rows, ADR-022 and the data-lane schema. The `owner_rulings.toml` row reads `Default` and BD-020 proceeds | Ratify or amend the four premises after reviewing attribution; a `Ruled{adr}` row then replaces the default | BD-020 forl-lockadr-jwd; BD-001 forl-own-qh0 |
| G02-2 (OPEN-OWN-16, verification compute budget) | 32 core-hours nightly, with per-job receipts; RG0 and RGR on every PR. KILL-VV-COST is measured from WK0 and binds from M1 (§67.2) | The nightly compute budget. The value also sets the KILL-VV-COST trigger and the BET-VV-04 row proposed in E20 | BD-026 forl-ci-ao7 |
| G02-43 (OPEN-QTY-01 / OPEN-OWN-04, public VCF equations) | Ship none as "standard". Public MPMS equations give only `non-custody` results; custody grade needs a user hook with licensed tables | Which public VCF equations ship, and whether API MPMS 11.1 is licensed | BD-044 forl-vcf-dtu; BD-043 forl-qty-tci |
| G02-Q1 (§59.6 EDR C12, orchestrator and DSR adoption) | No parallel release system before evaluation, so DSR is not adopted. The delivery-lead role names the CI runner as the orchestrator in the project `AGENTS.md`. Until then, receipts record the runner actually used and BD-026 cannot close | Whether to adopt DSR (after evaluating it against the local/remote worker and artifact-provenance contracts), and the orchestrator recorded in `AGENTS.md` and the engineering contract | BD-026 forl-ci-ao7 |

Related owner-routed items cited by S1 rulings, unchanged and with their defaults in force: OPEN-DATA-03 / OPEN-DEL-02
(archive stores, by 2026-12-15; BD-001, BD-002, BD-289), OPEN-DATA-02 (counsel's state rows; BD-375, BD-015 F8),
OPEN-DEL-01 (two timestamp receipts; BD-014, BD-015) and OPEN-OWN-18 (registry lock; BD-029, BD-034.2).
