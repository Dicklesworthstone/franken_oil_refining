# BD-008.2 fixtures

`scripts/archive/test_bd_008_2.py` serves a fixture ArcGIS site from these files over real HTTP and runs
`scripts/archive/eia_atlas_capture.py` against it.

| File | What it is |
|---|---|
| `queries.json` | Four search-plan queries, one per layer kind (refinery, petroleum product terminal, crude oil pipeline, petroleum product pipeline). Each is shaped like a live query and is passed with `--queries-file`. |
| `items.json` | 16 candidate items and the 15 services they point at. The item metadata is shaped like the live ArcGIS Online items read on 2026-11-30: credits (`accessInformation`), Terms of Use (`licenseInfo`), an "as of" statement in the description, and the service URL. The layer schemas are the real ones: the EIA refinery schema with its `_Mbpd` capacity fields and `Period_`, the terminal schema with `State_Name`, and the pipeline schema with `Opername` and `Pipename`. Feature values (names, capacities, coordinates) are fixture values. Item ids are the MD5 of each item's `fixture_name`, which gives 32 hex characters like an ArcGIS id. |

Each item tests one thing:

| `fixture_name` | Expected |
|---|---|
| `honest_ref_2021`, `honest_ref_2020` | Eligible. Two editions of the refinery layer; both are frozen, and neither is "the original". |
| `honest_terminal`, `honest_crude`, `honest_products` | Eligible: one honest mirror for each other kind. |
| `no_terms` | Criterion 2: its Terms of Use field is empty. |
| `no_lineage` | Criterion 3: EIA is named neither in its credits nor in its Source values, and no as-of date is stated. |
| `hifld_terminal` | Criterion 3: HIFLD-lineage POL terminals are not EIA's layer. |
| `non_petroleum` | Criterion 1: "State Crude Oil Reserves" is not a refinery, terminal or pipeline layer. |
| `renamed_fields` | Criterion 4: the capacity fields are renamed and lose their `_Mbpd` units, like a live copy seen on 2026-11-30. |
| `units_as_text` | Criterion 4: the capacity fields are stored as text. |
| `state_clip` | Criterion 4: a one-refinery Michigan clip, which is not national. |
| `points_to_official` | Criterion 4: the item points at the withdrawn service, which answers 499. |
| `edition_conflict` | Criterion 4: the description says 2021, and `Period_` says 2019. |
| `modified_after_cutoff` | The cutoff: modified in 2100, so after the plan's UTC cutoff. |
| `rerun_only` | Returned only when a query is re-run (`rerun_changes`). The re-run records it, and it is never judged. |

Owners are fixture usernames. One of them, `student@example.edu_fixture`, is shaped like the e-mail-address
usernames seen live, on a reserved example domain. The test asserts that no owner username reaches an evidence file:
evidence keeps each owner's BLAKE3 digest and the archived file that holds it.

The test also builds two routes in memory: the official route (an HTML services page, then
`{"error":{"code":499,"message":"Token Required",...}}` with HTTP 200, as live) and EIA's copyright and reuse page.

Each option below makes its case:

| Option | What it does |
|---|---|
| `no_terminal_mirror` | X2 #9 mixed coverage: refinery and pipelines held, POL terminal `SOURCE_GONE` naming `hifld_terminal`. |
| `all_fail` | No eligible mirror: every kind is `SOURCE_GONE`, and the child status is `SourceGone`, never an empty `Captured`. |
| `official_live` | The route answers with a layer, so it is captured as the official layer. |
| `rerun_changes` | The re-run differs, and the difference is recorded. |
| `no_terms` | The EIA terms page is 404. |
