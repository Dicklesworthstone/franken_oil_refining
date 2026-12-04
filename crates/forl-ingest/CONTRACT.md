# `forl-ingest` contract

Layer V (services and adapters), codename Fenceline. First slice scheduled at M0 (§48–§50; §49.4, §49.6, §49.9;
BD-062). FORL dependencies: `forl-src`, `forl-store`, `forl-claim` (§60.3). forl-types items come through
`forl-src`'s re-exports, because §60.3 gives this crate no edge of its own to forl-types.

## Charter

This is the ingest framework every public-data family parser builds on (BD-063..BD-069, BD-312, BD-348). Bytes go
in and typed, stamped observations come out. Nothing falls back silently: wrong catalogue, wrong digest, missing
input, unsupported schema, corrupted identifier and lookahead each refuse with their own code (FE-06; INV-DATA-02).

## API (BD-062, partial)

- `id`: `Cell`, `IdShape` (`IdCharset`, `IdWidth`), `ExternalId`, `StrictIdError`. Identifiers are read from
  original text cells only. Scientific notation, a decimal point, digit grouping, a numeric cell, surrounding
  whitespace, a charset violation or a width violation (lost leading zeros) refuses 511.
- `table`: `ParserId` (`name@version`), `TableSchema` of `Column`s (`ColumnKind::Text` or `Id(IdShape)`, required
  or optional), `Table`, `Record`. Input is UTF-8 RFC 4180 CSV. An unknown, duplicated or missing required column,
  a ragged record, malformed quoting, a bare CR or non-UTF-8 bytes refuses 902. No other parser is tried. Cells
  keep their exact text.
- `vintage`:
  - `AvailabilityInterval` (earliest, latest, `AvailabilityBasis`), with admission on the late end;
  - `ReleaseEvidence`, which binds a release's availability to its payload digest, moves an embargo to its lift,
    and refuses 510 `vintage_not_observed` for bytes that are not the release's;
  - `FetchReceipt`/`FetchSpec`;
  - `PayloadKind` (`ObservedPayload` or `ReconstructedLatest`), `IngestVintage` and `SelectionMode`;
  - `VintageLedger`, covering republication (earliest evidenced release kept), correction (`supersedes`, new
    bytes), `as_known_at` (confirmation: the latest observed payload with `availability.latest ≤ t_dec` that the
    mode admits; 510 `observation` or `vintage_not_observed` otherwise) and `as_known_at_exploratory` (labelled,
    never gate-eligible).
- `observe`: `PublicObservation` and `ObservationSpec`. Every value carries its vintage, a
  `QuadTemporalStamp<UtcInstant>` whose `available` is the vintage's, its lane, evidence class, optional event class
  and rights label. An observation is never `Pending`; an empty cell is `Unknown`. Output is in canonical order
  (subject, key, record). World lanes are refused.
- `admit`: `Gatekeeper` (catalogue, grants, revocations), `UseScope`, `FetchPermit`, `Fetched`, `Stores`, and
  `Admitted` (`StoredPayload` or `QuarantineReceipt`), plus `read_input`. The order is: catalogue lookup (forl-src's
  508), `use_decision(Fetch)`, the fetch (the caller's), the terms compare (forl-src's 514), BLAKE3,
  `use_decision(Retain)`, then the CAS put and the vintage record through `SourceCatalog::append_vintage`. A payload
  retained under a `QuarantineCapture` grant goes to the quarantine store only, and the pipeline ends there. Only a
  `StoredPayload` parses, reading back through CAS (forl-store's 505 tampered, 506 missing).
- `error`: `IngestError::to_refusal`. 506, 510 (`observation`, `vintage_not_observed`), 511 and 902 are raised as
  `forl-ingest`. 505, 506 from CAS, 508 and 514 are relayed with their own raise sites. Caller defects (`Misuse`,
  `NoData`, `Stamp`) have no catalogue row and return `None`.

## Not yet (BD-062 stays open)

- The network fetch through `AccessDecl` routes, the key store (`KeyRef` only, never in logs), mirror-on-block with
  the mirror's terms joined to the label, and the terms-page fetch.
- The job budget (919 `job_budget_undeclared`). forl-runtime raises it and is not in this crate's §60.3 row; how it
  is wired here is open.
- The Tier-B repository scan (Tier-B bytes are fetched at run time and never committed).
- Durable vintage-ledger records. The ledger is in memory, and forl-store records only `(source, vintage, blob)`.
- `IngestSchedule`, `SubjectRef`/`PropKey` typing, the declared revision envelope on reconstructed values, and
  `evidence/BD-062/`.

## Invariants

- `#![forbid(unsafe_code)]`.
- No float carries an identifier: a typed numeric cell is held as its rendered text and refused.
- A payload's availability comes only from evidence bound to its digest, or from FORL's first fetch. A later
  revision never inherits an earlier release's availability (§49.6 witness).
- A `ReconstructedLatest` vintage never satisfies a confirmation read.
- Parsing is pure given bytes and schema. The same bytes give the same records and observations.

## Determinism

C1-intent pure functions over bytes and sorted maps (`BTreeMap`). The fetch receipt digest is BLAKE3 over
length-prefixed fields under the tag `forl.ingest.fetch_receipt.v1`. File IO is only `read_input` and forl-store's
journal.
