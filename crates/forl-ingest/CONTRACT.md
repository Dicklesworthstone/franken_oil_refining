# `forl-ingest` contract

Layer V (services and adapters), codename Fenceline. First slice scheduled at M0 (§48–§50; §49.4, §49.6, §49.9;
BD-062). FORL dependencies: `forl-src`, `forl-store`, `forl-claim`, and `forl-runtime` for the job's budget (§60.3, erratum E-M1-13). forl-types items come through
`forl-src`'s re-exports, because §60.3 gives this crate no edge of its own to forl-types.

## Charter

This is the ingest framework every public-data family parser builds on (BD-063..BD-069, BD-312, BD-348). Bytes go
in and typed, stamped observations come out. Nothing falls back silently: wrong catalogue, wrong digest, missing
input, unsupported schema, corrupted identifier and lookahead each refuse with their own code (FE-06; INV-DATA-02).

## API (BD-062)

- `id`: `Cell`, `IdShape` (`IdCharset`, `IdWidth`), `ExternalId`, `StrictIdError`. Identifiers are read from
  original text cells only. Scientific notation, a decimal point, digit grouping, a numeric cell, surrounding
  whitespace, a charset violation or a width violation (lost leading zeros) refuses 511.
- `table`: `ParserId` (`name@version`), `TableSchema` of `Column`s (`ColumnKind::Text` or `Id(IdShape)`, required
  or optional), `Table`, `Record`. Input is UTF-8 RFC 4180 CSV. An unknown, moved, duplicated or missing required
  column, a ragged record, malformed quoting, a bare CR or non-UTF-8 bytes refuses 902. No other parser is tried. Cells
  keep their exact text.
- `vintage`:
  - `AvailabilityInterval` (earliest, latest, `AvailabilityBasis`), with admission on the late end;
  - `ReleaseEvidence`, which binds a release's availability to its payload digest, moves an embargo to its lift,
    and refuses 510 `vintage_not_observed` for bytes that are not the release's;
  - `FetchReceipt`/`FetchSpec`;
  - `PayloadKind` (`ObservedPayload` or `ReconstructedLatest`), `IngestVintage` and `SelectionMode`;
  - `VintageLedger`, covering:
    - republication: receipts accumulate; release evidence is never displaced by a first fetch, and the earliest
      evidence of the same kind is kept; re-recording a vintage is idempotent. Folding requires the same parser,
      every accepted source-scoped alias remains reserved, and its bytes, parser and lineage cannot be rebound;
    - correction: `supersedes` plus new bytes, and a correction always outranks the file it corrects. Every folded
      alias remains a valid correction target, with the selected ledger's links normalized to the retained row.
      Ambiguous matching correction lineages require an explicit predecessor. Individual durable captures keep
      the original caller's correction citation;
    - `as_known_at` (confirmation): among the observed payloads the mode can read by `t_dec` and that nothing
      readable supersedes, the one of the last release. `PubliclyAvailableAtTime` reads from the release evidence's
      late end, and `RecordedBySystem` from FORL's own receipt or the end of an embargo. The order is that of the
      releases, so an old file that is fetched late stays old. Bytes that a release brought again count from that
      release. Without release evidence the fetch is the only date there is. A mirror's bytes do not count beside the
      publisher's own file under the same release label. A `ReconstructedLatest` stand-in for a release knowable at
      `t_dec` and later than the release found refuses 510 `vintage_not_observed`. Otherwise the read refuses 510
      `observation` or `vintage_not_observed`;
    - `as_known_at_exploratory`: labelled, and never gate-eligible.
- `observe`: `PublicObservation` and `ObservationSpec`. A `Table` records the BLAKE3 of the bytes it was parsed
  from. `observe` refuses 510 `vintage_not_observed` when those are not the vintage's bytes, and refuses a rights
  label that does not carry the vintage's source (INV-DATA-07). A table parsed under a different parser name or
  version refuses 902 even if the raw bytes match. Every value carries its vintage, a
  `QuadTemporalStamp<UtcInstant>` whose `available` is the vintage's, its lane, evidence class, optional event class
  and rights label. An observation is never `Pending`; an empty cell is `Unknown`. Output is in canonical order
  (subject, key, record). World lanes are refused. This is a trusted stamping primitive: callers supply its rights
  and recording time. The verified query below derives both and checks Analyze at the tenant-facing boundary.
- `admit`: `Gatekeeper` (catalogue, grants, revocations), `UseScope`, `FetchPermit`, `Fetched`, `Stores`, and
  `Admitted` (`StoredPayload` or `QuarantineReceipt`), plus `read_input`. The order is: catalogue lookup (forl-src's
  508), `use_decision(Fetch)`, the fetch (`fetch` below, or the caller's own), the terms compare (forl-src's 514), BLAKE3,
  `use_decision(Retain)`, the stamp check, then the CAS put and the vintage record through `SourceCatalog::append_vintage`. A payload
  retained under a `QuarantineCapture` grant goes to the quarantine store only, and the pipeline ends there. Only a
  `StoredPayload` parses, reading back through CAS (forl-store's 505 tampered, 506 missing). Only a 2xx response
  body is admitted. A `FetchPermit` is taken away by `admit`: one permit, one payload. `StoredPayload::parse` verifies storage and syntax, but does not itself authorize Analyze.
- `holdout` (BD-345, partial): the stratum-3b blind holdout (§49.8 step 3).
  - **Partitions.** `SealSalt` is secret: it has no `Clone` and its `Debug` is redacted, and only its commitment
    is public. A `PartitionRule` is either:
    - `SealedHash`: withhold the lowest 20% of `BLAKE3(salt ‖ id)` order, rounded up, over strict ids; a salt that
      does not open the commitment is refused; or
    - `Listed`: years, states or a prior vintage.
  - **Splitting.** `universe` gives the family's canonical key set (511 and 902 before anything is written).
    `Withholding` is either `Whole { key }` (whole payloads) or `Records { column, shape }`: a table's records go
    to the side their key falls on, byte for byte under the original header (`HOLDOUT_SPLITTER`, RFC 4180).
  - **Sealing.** `seal` writes the withheld side to the custody store only and the rest to the authoring store. A
    probe blob first shows that the two stores do not share a CAS. It returns `Sealed` (`SealRecord` and the two
    `Manifest`s) or a `StratumGap`. A gap writes nothing: a listed key absent from the corpus, nothing withheld,
    or nothing left to author on.
  - **Reads.** `AuthoringView` opens only over the committed authoring manifest. It reads only the authoring
    store, refuses any other locator or blob with 506 (`OutsideAuthoringView`), and logs the refusal (a blob as
    `cas:<hex>`, its domain-tagged CAS digest): the leakage probe.
    `Manifest::of` rebuilds the manifest from published entries, so an author needs the public record and the authoring
    store, and nothing from the custodian.
  - **Counting and unseal.** `SealRecord::commitment` is what the two TSAs stamp. `SealRecord::counts` is
    `TimestampPolicy::TwoIndependentTsa`: receipts from two different TSAs under two different roots over the
    commitment, each verified by every named verifier, each dated strictly before authoring starts even if the TSA's
    clock is as wrong as it may be. `TimestampReceipt::check` reads a receipt from the token itself
    (`check_time_stamp`), and `seal_records stamped` does so for an entry of `holdouts/`. TSA names compare trimmed and
    case-insensitively, and one token claimed under two names invalidates the seal. `SingleTsaPlusGit` never
    counts. `verify_unseal` checks the offered id set against the committed universe digest, reopens the salt,
    recomputes the partition against the committed digest, and re-hashes custody (forl-store's 505 or 506). It
    does not judge the receipts: the caller re-verifies them and requires `counts` first.
  - **Rights.** Custody never changes a manifest entry's `RightsLabel`.
- `forecast_ledger` (BD-049, partial): `Wk0Forecast::read` reads a registration of week 0 into forl-claim's
  `Commitment`. The bytes stay as they are, because the time stamps cover them, and their id is that of
  `forecasts/wk0/format.json`. The reader knows each field and refuses any other (902). `frozen_cutoff` finds the
  question in the frozen set that the registration names by digest, and refuses an answer to another series, unit or
  time. `Wk0Admission::read` holds what the ledger's envelope says about each token to the token itself. A token counts
  only if both verifiers of the envelope accept it and `check_time_stamp` does too. An envelope that gives it another
  time or accuracy is refused. `tests/bd_049_ledger.rs` holds all registrations in `forecasts/wk0` to the admission
  that the Python ledger wrote.
  - **In the journal.** `ForecastLedger` writes each registration as one record: its exact body, its tokens, the
    verifiers' findings, its reader and the digest of what that read (forl-types' `ForecastEntry`). The format and the
    question sets are records before it. Nothing typed is stored. Each `rebuild` reads the bytes again, follows the
    chain from the format's genesis, looks for the baselines beside a forecast and for the one it replaces, checks
    every signature under its tokens and judges it anew. What does not fit refuses the journal (902), and so does a blob that is damaged (505) or gone (506).
    A baseline is a registration that names none beside it. A correction is by the same author and on the same question (902).
  - **Late ones.** A forecast that came too late (510) or that its contract cannot score (213) keeps its place, because
    the next one names it. Its `Standing` has the reason, and it never counts. What counts is week 0's rule: in time,
    two independent receipts and a public commit.
  - **Written once.** No entry corrects another, and the same files a second time write nothing. A backup carries
    the tokens, because the record holds them and does not only name them.
  - **What it does not prove.** The roots are those of the format that lies in the journal. Whoever writes a journal of
    their own can put a format with roots of their own into it, so compare its digest with that of
    `forecasts/wk0/format.json`. That a commit is public is read from the envelope. `examples/forecast_store.rs` migrates `forecasts/wk0`, lists what a journal holds and
    takes a forecast with its tokens out again, and `scripts/e2e/bd_049_forecast_store.sh OUT` has `openssl ts` check
    every token that came out, and plants faults.
- `rfc3161` (BD-049): `check_time_stamp(token, body, root)` checks an RFC 3161 token over the SHA-256 digest of `body`
  and returns its time and accuracy. It follows the signature, the certificate that the signature names, and the
  certificates up to the key whose SHA-256 digest is `root`, each valid when the time was stamped.
  - **Its place.** It is the third verifier beside `openssl ts`, the verifier of record, and the Python one. It can
    only take a verdict away: a token that those two did not accept never counts because this one does. It links no
    crate, so §60.3's admission of a CMS crate stays open, and it handles no secret, so it does not hide how long it takes.
  - **What it knows.** RSA from 2,048 to 8,192 bits with PKCS #1 v1.5, ECDSA over P-384, SHA-2, and DER with one spelling for each
    value. Everything else is refused: other curves, lists of revoked certificates, unsigned attributes, a critical
    extension that it does not read. The token has to carry the root's certificate, as those of DigiCert and FreeTSA do. It
    does not ask whether a certificate was revoked, and it does not compare the nonce with the request.
  - **Evidence.** `tests/bd_049_time_stamps.rs` checks every archived token and changes bytes in them. It also checks 51 tokens of
    made-up authorities, 39 of them with one thing wrong: a certificate that had run out, a key for another purpose, an
    authority that is none, a second signer. `scripts/forecast/make_time_stamp_cases.py` makes them.
    `scripts/forecast/compare_time_stamp_verifiers.py` holds it to the other two over those tokens and over any number of
    changed ones: whatever it accepts, they accept with the same time.
- `error`: `IngestError::to_refusal`. 506, 510 (`observation`, `vintage_not_observed`), 511 and 902 are raised as
  `forl-ingest`. 505, 506 from CAS, 508, 514, 903, 915 and 919 are relayed with their own raise sites, as are forl-claim's 213 and 510 `registration`. Caller defects (`Misuse`,
  `NoData`, `Stamp`) and `SealInvalid` (a seal that does not count; its family is a 3b gap) have no catalogue row and
  return `None`.

## Durable capture and replay (BD-062, provisional)

`DurableVintageLedger` records complete individual captures over the existing
provisional journal and CAS. Its `append` consumes an analysis `StoredPayload`
and a `CaptureProof` of its exact `IngestVintage`, `FetchReceipt` and optional
`ReleaseEvidence`. Quarantine receipts cannot enter this API. It retains parser
identity, route, mirror, opaque key reference, terms snapshot, receipt digest,
effective release bounds and basis, evidence digest, reconstructed-latest label,
correction citation, admitted bytes, rights and the original admission anchor.
Release evidence is caller-supplied evidence; persistence does not authenticate
a publisher or perform a network fetch.

The owned S0 `IngestCaptureRecord` is re-exported through the existing forl-src
edge. The runtime reader resolves its parser name/version against an explicit
installed registry; an unknown parser or capture schema refuses 902 without
leaking strings into static identifiers. The format remains provisional and
does not constitute the durable-schema freeze or migration qualification.

`append` requires the exact expected journal head. It validates the original
source-vintage admission, exact bytes, complete receipt, time stamp, rights and
correction lineage, stages the projected ledger, then appends the capture. The
projection becomes visible only after the journal acknowledges that append.
Failure leaves the projection unchanged. An indeterminate journal write requires
reopening the journal before another write. Admission and capture are two explicit
steps: a crash can leave an admitted payload without a capture, and a legacy
`(source, vintage, blob)` row alone never establishes historical availability.

`rebuild(journal, through, parsers)` validates a retained journal prefix, including
all capture proofs and correction ancestry. `captures()` retains individual
events even when unchanged republications fold into one selected vintage.
`catch_up` publishes no partial projection if any later entry refuses. Wrong or
future admission anchors, a foreign journal anchor, altered receipt fields,
missing rights, inconsistent time stamps and unsupported capture versions refuse.
Unrelated schemas and journal tail-recovery records advance the watermark.

The `through` anchor bounds journal knowledge by sequence and digest. The raw
`ledger()` view retains `VintageLedger`'s publication/fetch-time semantics; it does
not apply a recording-time cutoff by itself. `as_known_at(source, decision_at,
recorded_through, mode)` rebuilds the source's view from captures recorded by the
independent inclusive cutoff, then applies public-release or original-fetch-time
selection. A fetch at time 30 recorded at time 60 cannot enter a view recorded
through time 40. A correction whose parent is absent from that temporal view
refuses. A reconstructed-latest stand-in still cannot satisfy confirmation reads.

The self-contained capture deliberately duplicates raw bytes already in source
CAS: this makes the payload reachable by the existing backup traversal, which
does not recursively interpret legacy source-vintage bodies. This is an in-memory
provisional capture implementation, not a streaming or production-scale fetch
runner. `read_payload` revalidates the retained event, admission and receipt;
cached success never hides a missing CAS body (506) or altered bytes (505). Reads
continue to carry their rights and require the caller's ordinary use-grant checks.

## Verified observation queries (BD-062)

`DurableVintageLedger::query_observations` composes the historical selection,
affirmative-use and parser paths into one read. Its `ObservationQuery` names the
source, decision time, independent inclusive recording cutoff, selection mode,
exact `TableSchema`, and `ObservationFields`. The separate `AnalysisUse` names
the tenant, purpose, use time, optional series/territory and explicitly observed
current terms digest. Historical selection does not backdate the Analyze act or
silently reuse a fetch's old terms snapshot.

The read first revalidates the complete retained prefix through the ledger's
watermark, including CAS bytes, admission proofs and correction ancestry. It
resolves only parser identities already installed when the ledger was built.
It then rebuilds the cutoff-filtered vintage view of the schema's table: the
source's captures under that parser name, since a source can have several tables
with releases of their own. The selected parser version must match the supplied
schema exactly; an older parseable
vintage or another schema is never used as a fallback. Reconstructed-latest
payloads cannot satisfy this confirmation path.

Supporting evidence consists of the selected canonical row, its transitive
correction ancestry, and their folded captures within the recording cutoff.
Each actual capture's original vintage identity must receive an affirmative
Analyze decision. A grant for the retained canonical id is not substituted for
a grant covering a folded alias. This conservative provenance closure preserves
the rights of the evidence used to establish the correction. The current
catalogue label, all supporting retained labels, and every Analyze grant's output
are joined by set union. A later alias outside the recording cutoff contributes
no rights, receipt or recording time; an unrelated vintage contributes nothing
to the selected result. Current-use catalogue and grant restrictions still apply
when querying historical data.

An `ObservationRead` owns its immutable `ObservationReadContext`, selected
`IngestVintage`, ordered `AnalyzedCapture` proofs, joined rights and observations.
The context records the exact journal watermark, source, both historical cutoffs,
selection mode and current-use scope. Each proof retains the original capture,
including raw alias/correction citation, receipt, release evidence, admission
anchor and retained rights, together with the grant id and its output label.
The canonical selected row retains normalized correction links. Observation
`recorded` is the latest recording stamp in that supporting evidence, including
ancestors; caller-supplied journal stamps need not be monotone. The invocation's
use time is recorded separately as `context().analyzed_at()` and cannot precede
the required evidence. Observation availability remains the selected vintage's
evidenced bound. This does not append a new observation event to the journal.

All grants succeed before the exact table is parsed and the family period
callback runs. Any denial, malformed input, parser mismatch, missing/corrupt
blob, or invalid period returns no partial read and leaves journal/projection
unchanged. Values remain exact text for family parsers to type; missing columns
emit nothing and empty cells remain `Unknown`. Caller-supplied period, lane and
evidence classification still require family qualification. This API neither
authenticates a publisher nor implements a network runner, holdout authoring
procedure, streaming query engine or durable observation schema.

`as_known_at` remains a cached metadata selection primitive, and `read_payload`,
`StoredPayload::parse` and `observe` remain lower-level trusted operations. Use
`query_observations` to obtain authorized, verified historical observations.

`tests/observation_queries.rs` exercises the complete admission/capture/reopen/read
path, old and corrected answers, folded-id grants, monotone rights, late-alias
isolation, exact parser binding, current-use revocation and terms changes,
nonmonotone correction stamps, first-fetch selection, reconstructed refusal,
cached-CAS corruption, strict identifiers, and failure without partial output.
The runnable example uses openly labelled synthetic fixture assertions, not a
sealed or qualified source-family corpus:

```text
cargo test --locked -p forl-ingest --test observation_queries
cargo run --locked -p forl-ingest --example archived_observations -- /tmp/forl-observation-demo
```

`tests/durable_vintages.rs` covers reopen equality, folded republication aliases,
correction visibility, exact release evidence including embargo-transformed
bounds, independent recording cutoffs, stale and invalid anchors, unsupported
parsers, forged records, missing/corrupt CAS, backup reachability and torn-tail
recovery. Native validation commands are:

```text
cargo test --locked -p forl-types --test ingest_capture
cargo test --locked -p forl-ingest --test durable_vintages --test bd_062
```

## Fetching a source (BD-062)

`fetch(job, gatekeeper, keys, outside, stores)` runs §49.4's steps 1 to 6 for one payload and returns every request it
made, also when it ends in a refusal. It asks in this order and stops at the first no:

1. the job has a budget (forl-runtime's 919) and names the catalogue that is loaded (forl-src's 915);
2. the source has a row, and a grant permits `Fetch` (508);
3. the address is on a host that the row names, and its key is in the key store (506);
4. the terms page hashes to the digest that the row was classified by (514). It is read before the data is asked for;
5. the payload, from the publisher first and then from each mirror in turn (506 when nobody has it);
6. `Gatekeeper::admit`. A mirror's own terms join the payload's label.

- **Budget.** All requests of a job share its `JobBudget`: attempts (903) and time. No request may last longer than what is
  left, and an answer that comes after the end is not kept. The end of the time has no refusal code. Cores and memory are
  declared and not enforced here.
- **Again.** 408, 429, 500, 502, 503, 504 and no answer at all are asked again after 2, 4, 8 … seconds, up to `tries` times.
  Everything else is a last word. None of it changes the source's health, which is BD-316's.
- **Redirects** are an answer and are not followed, because they may lead to a host that the row does not name. A job gives
  the final address.
- **Keys.** An address has the word `{key}` where the key goes, and so has everything that is written down. `KeyStore` is a
  folder with one file for each key, which only its owner may read: `SRC:EIA-01` is the file `SRC+EIA-01`. Only the
  publisher gets the key. An answer that repeats it is refused (506), because it would carry it into the store.
- **Mirrors** are https, and the receipt names the one that answered. When the publisher answers later with other bytes, both
  payloads stay, and the publisher's is the one that is read if it is recorded with `superseding`.
- **The world** is behind the trait `Outside`. `Curl` is the real one: it runs the machine's `curl`, hands it the address
  through its standard input, and does not read the user's `.curlrc`. FORL links no HTTP or TLS crate for this.

`canonical_digest` is one digest for what a read says, without the record numbers, so the order of a file's rows does not
change it. `IngestSchedule` holds when a source is expected next; BD-316 watches it.

`scripts/e2e/bd_062_ingest_framework.sh OUT` runs `examples/ingest_run.rs` against a server on this machine, with real
files and real refusals. `tests/bd_062/repository.rs` looks for archived bytes of a source that is not of tier A among the
repository's files, by length and digest. It does not see an excerpt, nor a file that nobody archived.

## Not yet

- A job on a runtime: `fetch` blocks its thread. Its memory holds the whole payload.
- Migration qualification of the provisional capture schema, and capture bodies as streams.
- `SubjectRef` and `PropKey` as types, and the declared bound on later revisions of a reconstructed value.
- forl-store accepts a second vintage record under the same id. `VintageLedger::record` refuses it when the bytes differ.

## Sealing a family (RC-20.1)

`examples/seal_records.rs` seals a table with one row per record and prints the public record: digests and counts, no id,
no salt, no path. `scripts/holdout/seal_ledger.py add` enters that record in `holdouts/`, where each entry names the
one before it, and has DigiCert and FreeTSA stamp it. An entry is for good. `check --before UTC` shows that the seals
are older than a parser.

- **The custodian** makes the table and the salt inside a folder that only the owner's account can read, runs `seal`,
  then `audit`, then `add`. The custodian looks at record ids and column names, never at a value, and does not write
  the parser.
- **Backups.** `Journal::backup_to` copies what the log reaches. Only the seal's manifest names the sealed blobs, and it
  stands outside the log, so such a backup lacks them. Copy the custody folder whole, with the table and the salt,
  and run `audit` on the copy.
- **The author** gets the public record and the authoring store, runs `view`, and states in writing that they have not
  read the original. The withheld records can be downloaded by anybody from the publisher, so this statement is part of
  the proof.
- **What it does not prove.** Everything here runs under one account. The seal shows afterwards which records were
  withheld and since when; it cannot keep a determined author out.

`scripts/e2e/rc_20_seal.sh FOLDER` runs the path over a made-up table with planted faults, and
`--verify-only STORE` checks the real seals and changes nothing.

## Not yet (BD-049 stays open)

- New registrations in forl-claim's own bytes, and the entry through forl-public's frozen question (BD-073.4).

## Not yet (BD-345 stays open)

- **Real seals.** No family is sealed yet. Each seal must precede its parser's first authoring commit, with two
  RFC 3161 receipts obtained and verified through BD-014's procedure. For GHGRP, the per-year Envirofacts tables
  take the listed RY2022–2023 partition. Four WK0-02 payloads span every year: the EPA-14 summary zip, the
  parent-company file, the data-sets page and the Subpart C unit-fuel zip. They contain holdout years, so they stay
  withheld whole until the custodian derives a year-split authoring copy.
- **Custody that excludes authors.** Today separation is by store and API only. The custodian role, an OS-level
  read capability, and moving the WK0 intake's holdout bytes out of authors' reach are operator acts.
- **Durable `SealRecord` appends, `evidence/BD-345/`,** and the withheld prior vintages of the families that publish
  during M0.
- **A dedicated refusal code** for a read outside the authoring view. It needs a `refusals.toml` row; 506 is used
  meanwhile.
- **Payload kind at seal time.** `HoldoutPayload` names its vintage but not its `PayloadKind`, so "a reconstructed
  latest download is never sealed as an observed payload" is the caller's duty until the seal runner takes
  `IngestVintage`s.

## Invariants

- `#![forbid(unsafe_code)]`.
- No float carries an identifier: a typed numeric cell is held as its rendered text and refused.
- A payload's availability comes only from evidence bound to its digest, or from FORL's first fetch. A later
  revision never inherits an earlier release's availability (§49.6 witness).
- A `ReconstructedLatest` vintage never satisfies a confirmation read.
- Parsing is pure given bytes and schema. The same bytes give the same records and observations.

## Determinism

C1-intent pure functions over bytes and sorted maps (`BTreeMap`). The fetch receipt digest is BLAKE3 over
length-prefixed fields under the tag `forl.ingest.fetch_receipt.v1`. The holdout digests use the same encoding
under `forl.ingest.seal_salt.v1`, `forl.ingest.seal_withheld_keys.v1`, `forl.ingest.seal_universe.v1`,
`forl.ingest.seal_manifest.v1` and `forl.ingest.seal_record.v1`, so the same corpus seals to the same commitment. File IO is only `read_input` and forl-store's
journal.

## Module Charter (L-9)

Parsing (`id`, `table`, `error`) sits below the vintage ledger and admission (`vintage`, `observe`, `admit`) and the
stratum-3b holdout (`holdout`), and never imports them.

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "parse", paths = ["src/error.rs", "src/id.rs", "src/table.rs"], forbid_imports = ["ledger", "holdout"] },
  { name = "ledger", paths = ["src/admit.rs", "src/observe.rs", "src/vintage.rs"] },
  { name = "fetch", paths = ["src/curl.rs", "src/fetch.rs", "src/keys.rs"], forbid_imports = ["durable", "holdout", "forecast", "log"] },
  { name = "schedule", paths = ["src/schedule.rs"], forbid_imports = ["ledger", "fetch", "durable", "holdout", "forecast", "log"] },
  { name = "durable", paths = ["src/durable.rs", "src/durable/**/*.rs"] },
  { name = "holdout", paths = ["src/holdout.rs"] },
  { name = "log", paths = ["src/log.rs"], forbid_imports = ["ledger", "durable", "holdout", "forecast"] },
  { name = "time_stamps", paths = ["src/rfc3161.rs", "src/rfc3161/**/*.rs"], forbid_imports = ["ledger", "durable", "holdout", "forecast", "log"] },
  { name = "forecast", paths = ["src/forecast_ledger.rs", "src/forecast_ledger/**/*.rs"], forbid_imports = ["ledger", "durable", "holdout"] },
]
```
