# P1 owner questions · slice S3

Each item keeps the plan's stated fail-closed default. The bead behaviour under that default is written into the
named beads. Nothing here was decided by the P1 round.

| Item | Default applied | What the owner must decide | Beads that carry the default |
|---|---|---|---|
| OPEN-OWN-04 (method text and editions; G06-I8) | Licensed D4737/D5191 text and precision tables stay user-supplied. Fixture edition ids are labelled `fixture` and user-supplied edition hooks are provided. A row without an edition still fails to load. | Whether and how licensed ASTM editions (D5191, D4737 Procedure A, D613, D6890) are obtained and pinned, and which edition ids the registry carries. | BD-354 (forl-labscaf-15vj), BD-360 (forl-xt03-kow8) |
| OPEN-OWN-05 (G08-Q1d) | Internal evaluation only (§69.2: external agents stay internal until ruled; GATE-M6-EXT for certification). | The licence rider for hosted LLM agents and external-agent access and distribution terms. | BD-183.1 (forl-arena-1-8it7) and the G08 arena beads, as stated in stage 2 |
| OPEN-OWN-06 (G08-Q1a, F1-Q2) | LLM tool agents come first and RL goes in the annex. This is due before BD-159's audience freeze. | The first entrant audience for the season runner. | BD-159 (forl-gym-4rne) |
| OPEN-OWN-08 (G08-Q1b) | W1 Planning comes first. This is due before BD-150 and BD-184. | The first battery family and its primary utility. | BD-150, BD-184 (forl-studydecl-wn4s) |
| OPEN-OWN-12 (G08-Q1c) | The board stays private, the confirmation seed root stays server-side, and only the dev lane is public. | Board visibility and which lanes may be exposed publicly. | BD-183.1 (forl-arena-1-8it7) |
| OPEN-OWN-17 (G07-Q6) | Fail-closed (§69.2): the Clarabel spike runs in scratch or dev only, no production `Cargo.toml` links Clarabel, and `fsci-opt` and `fmine-lp` are the fallbacks. An unadmitted backend refuses 935 `opt_backend_not_admitted`. | Whether the Clarabel backend is admitted. | BD-130 (forl-g-opt-ad32) and the G07 opt beads, as stated in stage 2 |
| OPEN-OWN-18 (C0 encoding ratification; G06-I25, G06-Q14) | Element amounts are used, with no freeze before the property test. Any production write, freeze or receipt before ratification is refused with 502 `migration_lock_held` (exit 6). The refusal payload names OPEN-OWN-18, and only fixture-lane work proceeds. | Ratifying the C0 encoding, which lifts the migration lock. | BD-059 (forl-ssfreeze-o4q), BD-125 (forl-ledger-lkzl), BD-282 (forl-c0freeze-w46w; stays `deferred`, `conditional:owner-ruling`) |
