# `forl-src` contract

Layer S1, codename Fenceline. Created at WK0 by BD-021 as an empty skeleton (§60.4). BD-035 (`forl-src-g8d`) is
implementing it; this file names the charter, the API, the invariants and the budget, per §60.7. `xtask lint scope`
(L-9) maps module families to this charter once it exists.

## Charter

`SourceCatalogRow`, vintages, the `LicenceObligation` records and licence catalogue, the obligation-aware rights derivation (`RightsOps`: `derive`, `publishable_public`; §49.3), and the WK0 archive. (plan §60.3)

## Status (BD-035, partial)

Delivered: the rights layer of §49.3 and the affirmative-use layer (FE-37), with refusals 508, 509, 513 and 514;
the source catalogue: `registries/sources.toml` (242 rows, D10-v2), its typed parse in `forl-registry`, its load
through `forl-store`, `SourceCatalogRow`, §49.2 typed `cadence`, `publication_lag`, `history_start`, and `access`
declarations (`src/schedule.rs`, lossless over all 242 CSV rows), and 508 `UncataloguedSource`; the WK0 archive types
of §49.7, decoded from `registries/archive_snapshots.toml`, with 508 `UncataloguedSource` for a capture of an
uncatalogued source; source vintages with `VintageKind` (`ObservedPayload` vs `ReconstructedLatest`), recorded through
`forl-store` only for catalogued sources and labelled with their catalogue rights; and `scripts/e2e/bd_035_rights.sh`.

Not delivered, so BD-035 stays open:

- the fields the CSV and Appendix I do not hold (`terms_snapshot`, `archive`, `m0_core`, `licensed_standard`,
  `essential_for`) and the per-row `UseGrant` records §49.3 keeps beside each row in `registries/sources.toml`;
- `evidence/BD-035/` and cross-ISA aarch64 verification (blocked upstream by BD-021 / BD-002 / BD-031).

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
- `SourceCatalog::require(digest)` refuses 915 for a request that was written for another `sources.toml`.
- `SourceCatalog::row(&SourceId)` is the lookup; a source with no row is 508 with reason `UncataloguedSource`
  (INV-DATA-06).
- `SourceCatalog::quarantine_capture_grants(principal, valid_from)` gives §49.3 use rule 2's default for every `tu`
  row (72 today): a `QuarantineCapture` grant of `Fetch` and `Retain` to the quarantine store's rights-review principal
  (lead decision P3-L4), with id `quarantine:<source id>` (a naming choice of this crate; the plan gives none). Rows
  with known terms get none.
- The decode maps exactly the tokens forl-registry's parser accepts (P3 C02): `CATALOGUE_TIERS` (Appendix I's five
  tiers; `TierD` is a tenant's licensed data, LANE-PILOT, M2+, never a catalogue row) plus `none`, `RIGHT_CODES` (no
  `PrivateNoEgress`), and every `SourceFamily`, `SourceHealth`, `VerificationMethod`, `Consumer` and obligation code.

`src/archive.rs`: the WK0 archive (§49.7).

- `ArchiveRegister::load(registries, installed)` reads `archive_snapshots.toml` (BD-002 owns the schema) through
  `forl-store` (506 when missing) and forl-registry's parse, which checks BD-002's row rules and raises 902
  `registry_load_rejected`: `archive/duplicate-row`, `part-unlisted`, `duplicate-part`, `status-disagrees`,
  `captured-with-missing`, `local-source-unlisted`, `no-parts` and `duplicate-store`. `ArchiveError::to_refusal`
  relays either; forl-src never raises 902 (ruled P2R-R1).
- `ArchiveSnapshot { snapshot_id, source_ids, url, retrieved_utc, files, parts, manifest, terms_snapshot, stores,
  status, .. }`, with the rest of the capture's fields (missing items, `last_seen`, `mirror`, the index digest and
  counts, the terms URL, rights link, intake, budget, tools and the capture tool's extra keys) kept as parsed. The
  decode destructures BD-002's row exhaustively, so a new schema field fails to compile here rather than being
  dropped. Parts are `ArchivePart { part, manifest, terms_snapshot, status: PartStatus, capture }`; files are
  `ArchivedFile { path, byte_len, blake3, part }`.
- The decode types what the registry leaves as text: `ArchiveSnapshotId` (`WK0-01`..`WK0-10`); each source as an
  `ArchiveSource::Source(SourceId)` under `SRC:` (BD-002's capture tool writes R5 ids bare; §51 stores them only under
  `SRC:`), or `ArchiveSource::LocalManifest` for a quarantine-only `local:` sub-manifest; `retrieved_utc` as a
  `UtcInstant` (`parse_utc_instant`: ns since the epoch, a leap second counted as POSIX does); and each store id
  resolved to its `StoreLocator` in the designation. A row it cannot type (a WK0 number past 10, an undesignated
  store) is `ArchiveError::Inconsistent`, a defect rather than a refusal code. An instant outside `i64` ns never gets
  here: the registry's loader refuses it (902).
- `SnapshotStatus` is `Captured` only when every part is; otherwise a multi-part row is `Partial { missing }`, naming
  each part that is not `Captured`, and a one-part row takes its part's status. `SourceGone` repeats the row's
  `last_seen` and `mirror`.
- `ArchiveRegister::check_catalogued(&SourceCatalog)`: INV-DATA-06 for captures, 508 `UncataloguedSource` for the first
  archived source with no catalogue row.
- Not here: re-hashing bytes against each part's manifest and the union manifest (BD-038), and counting at least two
  durable stores per row, which waits on OPEN-DATA-03's designation.

`src/vintage.rs`: source vintages (§49.6, §49.9).

- `SourceCatalog::append_vintage(journal, expected, &Vintage { source, vintage, payload }, stamp)` checks the catalogue
  first: a source with no row refuses 508 `UncataloguedSource`, and a no-data row (no tier, so no rights) is
  `VintageError::NoData`, a defect rather than a code; in both cases nothing is appended. Otherwise it appends through
  forl-store's `Journal::append_vintage`, labelled with the row's `SourceRights::label()` (its obligations, those its
  tier implies, and the source), so a `tu` row's vintage carries `tu`. forl-store's refusals (502 stale anchor, 506
  payload missing from CAS, 505 damaged payload) are relayed by `VintageError::to_refusal`. Reads are forl-store's
  `Journal::vintages_as_of`.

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
  renders no notice and shows no grant, so it passes only a label without a source.
- `publication_verdict(&PublicRelease { lane, licence, rendered_notices, uses }, guard)` is rule 5 in full:
  - each rights clause refuses 508: the pilot lane, any tenant or wall, rule 3, any obligation outside
    {`Attribution`, `KeyRequired`, and `ShareAlike(L)` only under a release under `L`}, and an unrendered notice;
  - `uses` (`ReleaseUse`) names every input's source and vintage, and each needs a grant for `RedistributeDerived`, or
    `RedistributeRaw` where its bytes go out, for the product's purpose, territory and day. Each input is compared with the
    terms page of its own source. A source of the label that the release leaves out refuses 508 `use_grant_missing`, and the
    rest as `decide` says. What a grant asks for (a notice, a licence) binds the release like an input's own label. The
    registry of grants does not exist yet, so the caller brings them;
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
- `SourceCatalog::decide(grants, &UseRequest, &GrantContext)`, the same decision for a source of the catalogue, and the
  one that a user of a source asks for. 508 `UncataloguedSource` without a row. While the row's terms are unverified, only
  quarantine-capture grants count, so a grant that somebody wrote all the same opens nothing. For a row with verified terms
  they no longer count. The two functions above see no row.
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
- INV-DATA-06: no fetch without a catalogue row (508 `UncataloguedSource` from `SourceCatalog::row`, for the WK0
  captures from `ArchiveRegister::check_catalogued`, and for each recorded vintage from `SourceCatalog::append_vintage`;
  the fetch itself is BD-062's).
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
  revocation;
- `publishable_public_s0_closure` (X2 #38): `publishable_public` coerces to a function pointer over forl-types'
  `LaneTag` and `GuardCheck`, and `cargo tree -p forl-src -e normal` reaches neither `forl-claim` nor `forl-public`.

`cargo test -p forl-src --test bd_035_catalogue` covers the live catalogue and the fixtures in
`tests/fixtures/bd_035/` (written by its `make_fixtures.py`):

- 242 rows, classifier D10-v2, the content digest, and twenty non-empty CSV columns per row;
- Appendix I's per-family count table and its Total row, the B-at and B-sa rows, the 72 `tu` rows' split, and the
  verification totals, all transcribed from the plan;
- §49.2's OPEN-WDG-08 list: the 11 unverified P1 rows;
- lanes and refusals from catalogue rights: EIA-01 publishable, EIA-25 internal, GEO-04 under ODbL, a fit of ASY-04
  (509), a pack of a TIER-C state row (508), and a no-data row with no rights;
- 508 `UncataloguedSource`;
- the quarantine-capture defaults: one per `tu` row; BD-375's five P0 unknown-terms rows (ST-01, ST-02, ST-11, ST-25,
  ASY-12, transcribed from the plan) are exactly the catalogue's P0 `tu` rows, and each permits the principal's
  `Fetch` and `Retain` and refuses 508 for the principal's `Analyze` and `Fit` (`use_action_not_granted`) and for an
  analysis tenant (`use_grant_missing`); a known-terms row gets no default;
- the relayed 902 for an unknown field, a bare id, schema version 2 and a duplicate row, and 506 for a missing file;
- `sources_parser_token_parity`: the tier, right, family (with its id prefix), health, verification-method and
  consumer tokens the decode maps equal forl-registry's lists (re-exported by forl-store as `source_tokens`); every
  `LicenceObligation` variant's id passes forl-registry's `obligation_id_ok` under the right code list, and the two
  obligation grammars agree on 128 probes (each code bare, with token, empty and non-token payloads, and unknown
  codes).

`cargo test -p forl-src --test bd_035_archive` covers the live archive register and the synthetic `archive_*`
fixtures in `tests/fixtures/bd_035/`. The live register grows as BD-002's captures land, so its tests check rules and
the plan's facts, not counts:

- every live row decodes, its status follows its parts, its files and `local:` sources name listed parts, and its
  sources are under `SRC:`;
- WK0-01 is `SRC:EPA-21` and `SRC:EPA-22` (the 2011 ICR); WK0-02 carries `local:EIP-FOIA-RY2024`; the multi-source
  rows (WK0-01, -02, -05 and -09, where captured) have more than one part;
- every archived source has a catalogue row;
- the honest fixture's typing: bare ids under `SRC:`, the instant in ns, stores resolved, part and row statuses, the
  content digest;
- `archive_honest_ten_rows`: ten fixture rows, WK0-01..WK0-10, one each, decode with no refusal; WK0-10's
  `SourceGone` row repeats its own `last_seen` and mirror, and WK0-09's four parts give `Partial { [CA-03] }`;
- `archive_two_part_wk0_05`: WK0-05's two parts (`GEO-02`, `EIA-25`) each carry their own manifest and status; both
  `Captured` make the row `Captured`, and with `EIA-25` `Partial` the honest row reads `Partial`; WK0-02's `local:`
  sub-manifest is a part of its one row;
- the relayed 902 (file, row and lint id in the payload) for a status that disagrees with a `Partial` part (WK0-01)
  or a `SourceGone` part (WK0-05), a duplicate row (WK0-01, and a repeated WK0-09) and a file whose part is unlisted
  (WK0-03); the decode defects for an unknown store, a capture in 2300 and `WK0-11`; 508 for an uncatalogued capture;
  and 506 for a missing file.

`cargo test -p forl-src --test bd_035_vintage` covers vintages in scratch journals against the live catalogue: an
EIA-01 and an ST-01 vintage each carry their row's label (ST-01's with `tu`, EIA-01's without); `SRC:EPA-99` is 508
and a no-data row records nothing; a payload missing from CAS relays forl-store's 506.

The crate's unit tests cover `parse_utc_instant` (epoch values, impossible dates, the leap second, the `i64` range)
and the `WK0-01`..`WK0-10` grammar.

## Budget

10–14 kLOC (§60.3; mining §28.4 overrun protocol, §60.8). Every job it runs declares cores, memory and wall time
(§72.2 rule 8).

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "catalogue", paths = ["src/archive.rs", "src/catalogue.rs", "src/ids.rs", "src/schedule.rs", "src/vintage.rs"] },
  { name = "rights", paths = ["src/grant.rs", "src/licence.rs", "src/rights.rs"] },
]
```
