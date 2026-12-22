# BD-031: refusal registry, catalogue and lints

`scripts/e2e/bd_031_refusals.sh` on commit `ab34add`: all six steps pass. Host: the dsr build host, native aarch64 macOS,
on a clone of that commit with `CARGO_PROFILE_DEV_OPT_LEVEL=1`. x86-64 was not run.

| File in `aarch64-apple-darwin/` | What it holds |
|---|---|
| `lint_registries.txt` | The registries load as typed rows |
| `test_xtask_bd_031_coverage.txt` | Every §60.9 code, EDR key and P1 key is registered, and every row follows its Owner cell |
| `test_forl_registry_bd_031_roundtrip.txt` | Rows survive a write and a read unchanged |
| `lint_refusals.txt` | INV-OWN-07 on the live tree: no finding. The notes at the end list arms the lint cannot pair |
| `test_xtask_bd_031.txt` | Each planted defect with the rule that failed it, and the honest controls |
| `test_xtask_bd_031_routes.txt` | Route classes against §60.9's text, and the planted routes |
| `test_forl_types_bd_031.txt` | 267 round-trip rows, one JSON line per row and subcase, and the catalogue tests |
| `test_forl_types_bd_031_payload.txt`, `test_forl_types_bd_031_adapters.txt` | Payload types, the four §41.8 goldens and the typed-error conversions |
| `generate_check.txt`, `test_xtask_bd_031_catalogue_order.txt` | The committed catalogue is what the generator writes |
| `catalogue_digest.txt` | BLAKE3 of the catalogue and its two inputs |
| `lint_fix_routes.txt`, `test_xtask_bd_031_open_routes.txt` | Live remedies: 262 resolve, 5 are open |
| `digests.txt` | BLAKE3 of the files above |

The script wrote its output outside the clone. In `digests.txt` the host's folder was replaced with this folder's path; the
digests are unchanged and match the files.

## An independent check on 2026-12-22, and what changed

A fresh reader compared every criterion with the code at `3e1c90b` and found gaps. All are fixed in `b48162e`:

- 209 and 605 had the wrong owner, and 513 lacked forl-public. A test now compares every row with its Owner cell.
- 34 of the 48 legacy spellings had no alias row.
- The lint accepted 514 at exit 8, because 8 is the 5xx default.
- Several raiser cases of the test plan had no test, and the logs named no failing rule.

The same reader checked again after `b48162e` and found one more mismatch: 510's Owner cell limits three crates to one
subcase each, and the registry let them raise others. `ab34add` corrects it. The new check fails with 11 findings on the
old catalogue, and the subcase table now rejects an extra raiser as well as a missing one.

## How two criteria are read

- **Raisers outside the Owner cell.** The criterion names them, and the test holds each with its source: xtask for 505 and
  506, forl-recon for 851, forl-wire for 915, and forl-ingest for 510 `observation`. 802 is owned by forl-arena, because
  its cell says that forl-market never raises it. This is the lead's reading, recorded in the lead log; the cells stay as
  printed.
- **511's conversion.** Its remedy retries the refusing verb with a corrected field, and `forl-types` cannot know that verb.
  The caller supplies it; without it the conversion refuses `FixNeedsRoute`. 902, 505 and 112 convert without help.

## What is still open, and where

- **Five remedies name a verb that comes after the refusal.** ADR-030 lists them and leaves them to the owner. BD-196.3 owns
  the check against the live verb registry (ruling A).
- **Many remedies are marked provisional.** Where §60.9 gives none, `plan_text` says that the mapping is this registry's.

Nothing here asserts a gate or a current qualification.
