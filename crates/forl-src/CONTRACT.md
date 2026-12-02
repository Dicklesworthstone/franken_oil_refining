# `forl-src` contract

Layer S1, codename Fenceline. Created at WK0 by BD-021 as an empty skeleton (§60.4). BD-035 (`forl-src-g8d`) is
implementing it; this file names the charter, the API, the invariants and the budget, per §60.7. `xtask lint scope`
(L-9) maps module families to this charter once it exists.

## Charter

`SourceCatalogRow`, vintages, the `LicenceObligation` records and licence catalogue, the obligation-aware rights derivation (`RightsOps`: `derive`, `publishable_public`; §49.3), and the WK0 archive. (plan §60.3)

## Status (BD-035, partial)

Delivered: the rights layer of §49.3 and the affirmative-use layer (FE-37), with refusals 508, 509, 513 and 514;
and the source catalogue: `registries/sources.toml` (242 rows, D10-v2), its typed parse in `forl-registry`, its load
through `forl-store`, `SourceCatalogRow`, and 508 `UncataloguedSource`.

Not delivered, so BD-035 stays open:

- §49.2's typed `cadence`, `publication_lag`, `history_start` and `access` declarations (the CSV text is carried
  verbatim until they are derived), and the fields the CSV and Appendix I do not hold: `terms_snapshot`, `archive`,
  `m0_core`, `licensed_standard` and `essential_for`;
- the `UseGrant` records §49.3 keeps beside each row in `registries/sources.toml`;
- source vintages through `forl-store`;
- the WK0 archive types (`ArchiveSnapshot`, `ArchivedFile`, `ArchivePart`, `StoreLocator`, `SnapshotStatus`) and the
  `archive_snapshots.toml` decode;
- the e2e script `scripts/e2e/bd_035_rights.sh` and `evidence/BD-035/`;
- an aarch64 run.

## API

`src/catalogue.rs`: the source catalogue (§49.2).

- `registries/sources.toml` is written only by `scripts/registry/import_sources.py`: every RR5 CSV column verbatim,
  plus Appendix I's D10-v2 Rights and FORL cells. The import refuses to write unless Appendix I's copied columns (P,
  Ver, Status) agree with the CSV row for row and its rows reproduce Appendix I's count table; `--check` reports
  drift.
- A payload obligation in the catalogue names its own source (`at:SRC:EIA-01`, `k:SRC:EIA-01`, `3p:SRC:EIA-15`),
  except share-alike, whose payload is the licence where the CSV names it (`sa:ODbL-1.0` for GEO-04,
  `sa:CC-BY-NC-SA-4.0-IGO` for INT-04) and otherwise the source (`sa:SRC:GEO-15`), which fails closed: two
  share-alike sources conflict unless they share the licence id.
- `SourceCatalog::load(registries, installed)` reads the file through `forl-store` (506 when it is missing) and
  forl-registry's parse (902 `registry_load_rejected` on an unknown field, an unknown schema version or classifier,
  a bare R5 id, or a row rule: `sources/family-prefix`, `duplicate-row`, `row-count`, `tier-right`,
  `duplicate-obligation`, `duplicate-consumer`). `CatalogueError::to_refusal` relays either; forl-src never raises
  902.
- `SourceCatalogRow { source_id, family, health, verification, priority, tier, redistribution, obligations,
  consumers, csv }`. `tier` is `None` for Appendix I's "— (no data)"; `rights()` gives the `SourceRights`, and
  `terms_unverified()` is the `tu` test. `health` is the first word of the status head ("active but stale" is
  `Active`, "archived/active" is `Archived`).
- `SourceCatalog::row(&SourceId)` is the lookup; a source with no row is 508 with reason `UncataloguedSource`
  (INV-DATA-06).

`src/licence.rs`: tiers, obligations and lanes.

- `LicenceTier` (the FE-23 classes) and `RedistributionRight` (R1 §4.6).
- `LicenceObligation`, the eleven §49.3 obligations. The licence catalogue is a closed grammar over
  `LicenceObligationId`, so a `RightsLabel` resolves without global state:
  - `at:<notice>`, `sa:<licence>`, `nc`, `nr`, `nd`, `nf`, `3p:<owner>`, `cp`, `tu`, `sl:<statute>` and `k:<key>`;
  - the prefixes are Appendix I's codes, plus `nr` and `nf` for the obligations the TIER-C and REF tiers imply;
  - `resolve(&o.id()) == Ok(o)` for every obligation, and every other id is `UnknownObligation`.

  This grammar is an implementation choice, provisional: the plan names the records but not their ids.
- `SourceRights`, a row's `tier/right {obligations}` cell. It gives the row's label, adding the tier's implied
  obligations, and its lane.
- `admit` (§49.8 (g)): A, B-at or B-sa carrying a blocking obligation (`tu`, `3p`, `nc`, `cp`, `sl`, `nd`) is
  LANE-CAL-C, and the tier is not demoted. §49.8 (g) names A and B-attribution only; B-sa is included here, fail
  closed.

`src/rights.rs`: `RightsOps for forl_types::RightsLabel`.

- `derive(kind, inputs)` returns the union of the inputs, so it is monotone (INV-DATA-07). The checks per kind:
  - `Fit`: a `NoFit` input refuses 509 (rule 1).
  - `Pack`: any tenant or wall refuses 508, and so does any obligation other than `Attribution` and `KeyRequired`.
  - `RedistributeDerived`: a `NoDerivedRedistribution` input refuses 509; otherwise the `Pack` checks apply.
  - `Transform`: no check.

  An obligation id outside the catalogue refuses 508 for every kind except `Transform`, which carries it.
- `confidentiality_view` (rule 4) gives an `Audience` (unrestricted, one tenant, or egress-free for two or more
  tenants) and the walls.
- `unpublishable` (rule 3).
- `publishable_public(lane, guard)`, the binding signature with S0 arguments only. It presents no release licence and
  renders no notice, so it fails closed on `Attribution` and `ShareAlike`.
- `publication_verdict(&PublicRelease { lane, licence, rendered_notices }, guard)` is rule 5 in full:
  - each rights clause refuses 508: the pilot lane, any tenant or wall, rule 3, any obligation outside
    {`Attribution`, `KeyRequired`, and `ShareAlike(L)` only under a release under `L`}, and an unrendered notice;
  - then the `GuardCheck` runs, and its refusal is 513.

  Observed-presentation checks (`ArchetypeSimulated` presented as observed) are the guard's (BD-073).
- `RightsRefusal`, whose `to_refusal()` gives the registered refusal raised by forl-src.

`src/grant.rs`: affirmative use.

- The grant types: `UseAction`, `UsePurpose`, `GrantBasis`, `ArtifactType`, `ArtifactScope`, `VintageRange`,
  `Territories`, `Revocability`, `Grantee` and `GrantSpec`.
- `UseGrant::new` validates a grant:
  - only a public-domain or open-licence grant may cover every tenant, so a grant is never borrowed;
  - a quarantine-capture grant names one principal and grants exactly `Fetch` and `Retain`;
  - actions, purposes and the interval are non-empty, and every condition is in the catalogue.
- `UseGrant::quarantine_capture`: the default for unknown terms, granted to the quarantine store's rights-review
  principal (lead decision P3-L4). What it retains carries `tu`.
- `use_decision(grants, tenant, source, vintage, action, purpose, at)`, the §49.3 signature, and
  `decide(grants, &UseRequest, &GrantContext)`, the full form. The decision:
  - with no unrevoked grant covering the tenant, source and vintage, refuses 508 `use_grant_missing`;
  - with a covering grant that lacks the action, purpose, interval, territory, series or artifact type, refuses
    508 `use_action_not_granted`;
  - when only grants resting on changed `PublishedTerms` would admit the act, refuses 514. `Irrevocable`, `Contract`,
    `WrittenConsent` and other grants stand.

  Grants are tried in id order. A permit's output label carries the grant's conditions and the source.
- `check_terms(source, classified, observed)`: 514 `TermsChanged` when the terms page's digest differs from the
  classified one.

Refusals (`registries/refusals.toml`, raised by forl-src at WK0, exit 7):

- 508 `licence_taint`, with subcases `use_grant_missing` and `use_action_not_granted`;
- 509 `derived_redistribution_prohibited`;
- 513 `publication_guard_refused`;
- 514 `source_terms_changed`.

## Invariants

- INV-DATA-03: rights travel with data (508, 509).
- INV-DATA-07: `derive` is monotone, with no de-taint (508).
- INV-DATA-08: public promotion uses only publishable rights (508).
- INV-DATA-09: the publication guard holds on every public artifact (513).
- INV-DATA-13: every use needs an affirmative `UseGrant`, and unknown terms admit only quarantine capture (508
  subcases).
- INV-DATA-06: no fetch without a catalogue row (508 `UncataloguedSource` from `SourceCatalog::row`; the fetch
  itself is BD-062's).
- Determinism: labels are sorted sets, and `use_decision` is a pure function of its arguments (the instant is an
  input; no clock is read).
- The repository keeps locators only; bulk bytes live outside git (§60.7).
- `#![forbid(unsafe_code)]` at the crate root (L-11, §60.5); `xtask lint unsafe` enforces it.
- FORL dependencies: forl-types and forl-store (the §60.3 "FORL deps" cell). Upstream: none. No K or V type appears
  in a signature: `LaneTag` and `GuardCheck` are forl-types' S0 types.

## Tests

`cargo test -p forl-src --test bd_035` covers:

- the catalogue round trip;
- `tier_obligation_lane`;
- 508 on packing TIER-C, and on an A row still carrying `tu`;
- 509 on derived redistribution and on fitting `SRC:ASY-04`;
- an unknown obligation failing closed;
- the 10⁴-case monotonicity property (seed `0xBD0035`), with a planted `tu`-dropping derive that it catches;
- egress-free mixed tenants, the rule-3 combinations, and rule 5 clause by clause, with the guard's 513;
- the §49.3 use-grant fixtures, scope edges and grant validation;
- both P3-L4 quarantine cases;
- 514 on a terms change, and the surviving `Contract`, `WrittenConsent` and irrevocable grants, with a planted
  revocation.

`cargo test -p forl-src --test bd_035_catalogue` covers the live catalogue and the fixtures in
`tests/fixtures/bd_035/` (written by its `make_fixtures.py`):

- 242 rows, classifier D10-v2, the content digest, and twenty non-empty CSV columns per row;
- Appendix I's per-family count table and its Total row, the B-at and B-sa rows, the 72 `tu` rows' split, and the
  verification totals, all transcribed from the plan;
- §49.2's OPEN-WDG-08 list: the 11 unverified P1 rows;
- lanes and refusals from catalogue rights: EIA-01 publishable, EIA-25 internal, GEO-04 under ODbL, a fit of ASY-04
  (509), a pack of a TIER-C state row (508), and a no-data row with no rights;
- 508 `UncataloguedSource`;
- the relayed 902 for an unknown field, a bare id, schema version 2 and a duplicate row, and 506 for a missing file.

## Budget

10–14 kLOC (§60.3; mining §28.4 overrun protocol, §60.8). Every job it runs declares cores, memory and wall time
(§72.2 rule 8).
