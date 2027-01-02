# forl-types

## Charter

Piperack is the S0 owner of FORL identities and durable formats (§60.3).
It performs no I/O and has no execution-context dependency. The default
build includes domain identifiers and rights labels. A verifier may select
`--no-default-features --features verify-core` for the framing and hash API.

## API and canonical bytes

An encoder writes a minimal unsigned LEB128 byte length before each field,
in schema order. A decoder borrows slices from its input, refuses invalid
lengths before allocation, and rejects surplus bytes at `finish`. Each
typed reader checks its schema, fixed widths, domain values, and field count.
Fixed-width numeric fields are little endian. C1 schemas encode floating-point
values through `C1Float`, with one representation for NaN and one for zero.

`Digest32::of` uses the pinned FrankenSim `fs-blake3` leaf. Its preimage
is the tag as one canonical field followed by the canonical body. The text
parser accepts 64 lowercase hex characters. `Digest32::verify` recomputes
an asserted identity and returns both digests on mismatch (505).

The `digest-probe` feature reports each hash to a closure that the caller
installs for its own thread: tag, canonical bytes, digest, and whether the hash
re-checked a digest already held. Benchmarks and tests use it to count work. It
is off by default, changes no digest, and no program may depend on it.

`CanonicalRecord` binds a validated record codec to its fixed schema tag.
`Verified<T>` snapshots canonical bytes and their derived identity. It encodes
the supplied body once and never retains a mutable alias; `body()` decodes a
fresh value. `from_wire` validates the body, requires byte-identical re-encoding,
then checks the asserted digest. Normalizing a malformed input into another
record is refused (902), and domain-specific decode refusals remain typed.
The existing rights-label codec implements this contract without a wire change.

`bd_029_envelopes` covers forged identity, malformed frames, decoder normalization,
interior-mutable bodies and 10,000 generated records. `bd_029_hash_vectors` checks
all 35 official BLAKE3 vectors, streaming chunk boundaries and ambiguous-tag
regressions. The vector fixture pins its source commit and blob. Passing these
tests on one host does not establish two-ISA substrate qualification.

## Histories that only grow

`SharedMap` is a sorted map without a way to change or remove an entry. Its copies
share their entries: a copy costs one pointer, and a new entry copies the path to its
place, which grows with the logarithm of the map.

`History` is such a map with a digest over all its entries. The digest starts as that
of the history's tag over nothing. Each new entry gives `H(tag, head before, key,
value)`, so an entry is digested once and `head` costs nothing later. The head binds
every entry and the order in which they came: the same entries in another order have
another head. A state writes a history as two fields, the number of entries and the
head. The tag of a history belongs to its entries. The state that holds it has a tag of
its own.

`insert` of a known key returns false and changes nothing. A copy that is dropped
leaves no trace in the history it was taken from, so a step on a copy can be refused.

A build with debug assertions makes the head again from all entries at each use, up to
256 entries, and after that at every multiple of 256. It stops if the two differ.
`head_from_the_entries` does the same on request.

## Domain identities and rights

Validated ID types keep the original string. `KeyToken` is the strict text of a key
that another S0 crate defines (forl-qty's units and card ids wrap it). External-system parsers take
a text cell or reject coercion (511). `MovementId`, `LineupId`, `TicketId`, `TitlePointId`,
`CertificateId`, `HumanActId` and `PartyId` (`PTY-` and six digits) name what stands in a
movement ledger (section 20.5). Grade tokens require a `grade:` prefix
and a lowercase slug (112). A rights label unions tenants, walls, licence
obligations and source IDs independently. Its `forl.rights.v1` schema has
five fields in order: schema tag, tenants, walls, licences and sources.
Each set contains framed UTF-8 IDs in strictly increasing string order.
A duplicate or reordered input is malformed (902). Derivation policy and
catalogue lookups belong to `forl-src`.

Each typed ID has a canonical record that binds its kind to its exact validated
text. Unit-card references carry a complete semantic version; content references
bind their typed name to a digest. Decode errors preserve the distinction between
malformed framing (902), invalid identifiers (511), and grade-token errors (112).

## Evidence and authority descriptors

Determinism class, host scope, worker invariance, computation determinism,
encoding determinism and replay input scope are distinct typed records. Worker
counts and safety flags have one canonical sorted representation; decoders reject
duplicates and reordered fields. These descriptors record a claim and its scope;
classification rules and the evidence admitting a claim belong to later layers.
`NoAuthorityFlags` keeps all five authority flags private and permanently false,
and rejects any wire representation that asserts authority. Access classes, lane
tags and object-safe guard checks are available without adding IO to S0.

## Time and clock declarations

`SimTimeNs` identifies an instant relative to a world epoch. `UtcInstant` identifies an instant on the UTC axis.
`QuadTemporalStamp` keeps validity, collection, availability, recording and source vintage together.
Construction and decoding enforce the collection and availability ordering. As-of comparisons match the
axis and the simulated world before comparing availability. `AsOf<T>` supplies independent,
inclusive availability and ledger-recording cutoffs; `AxisAsOf` preserves those checks for dynamically
tagged stamps. A backfill cannot pass a ledger cutoff preceding its capture, and a withheld result
cannot pass an availability cutoff preceding release. These temporal checks do not establish vintage
eligibility, ledger-anchor membership or access rights.

Instant and duration arithmetic checks addition, subtraction, multiplication and negation for overflow.
Fixed clock periods must be positive and representable as an integral number of nanoseconds.
Stamps and clock declarations implement `CanonicalRecord` without changing their existing bytes,
so `Verified<T>` validates their domain constraints before accepting an asserted identity.

## Provisional ingest capture records

`IngestCaptureRecord` owns the versioned `forl.ingest.capture.v1` bytes for one
admitted fetch. It preserves the source and vintage, installed parser identity,
original admission anchor, complete fetch receipt fields, release evidence and
availability bounds, reconstructed-latest provenance, correction citation and raw
payload. The enclosing journal entry carries the temporal stamp and rights label.
Keeping the payload inside that entry's body makes ordinary journal/CAS backup
retain the provenance and bytes together.

The S0 codec has no IO or ingest-policy dependency. It rejects unknown versions,
malformed identities, reversed availability, a first-fetch basis presented as
release evidence, failed HTTP responses, self-corrections, truncated fields and
surplus bytes. Runtime readers still check the admission, installed parser, receipt
digest and rights. Parser strings remain owned until resolved by the runtime;
decoding does not manufacture static references. This is a provisional capture
format, with no schema-freeze or publisher-authentication claim. The
`ingest_capture` integration tests exercise exact roundtrips and decode failures.

## Provisional entries of the forecast ledger

`ForecastEntry` owns the `forl.forecast.ledger.v1` bytes: a document that registrations name by its digest, or a
registration with its exact body, its reader, the digest of what that read, the verifiers' findings and the tokens in
the order of their authorities. Each entry has one spelling. Unknown versions, empty parts, tokens out of order and
surplus bytes refuse. What an entry is worth is for `forl-ingest` to say.

## Registered refusal outcomes

`RefusalCode`, `ExitCode` and `RegistryRef` have strict parsers. A validated
`RefusalCatalogue` resolves a row and optional subcase into an immutable `Refusal`,
including its class, owner, registered raise site, effective exit and typed remedy.
The catalogue checks unique keys, owner/raiser consistency, family rules and
explicit exit exceptions. Subcase overrides leave the base row intact. Compatibility
aliases resolve to canonical identities but cannot be emitted as new failures;
reserved, unassigned and retired codes cannot be reallocated.

The authoring sources are `registries/refusals.toml` and `registries/aliases.toml`.
`python3 scripts/registry/generate_refusals.py` produces the compiled S0 catalogue;
`--check` detects drift without writing. The implementation slice contains 57 rows,
96 subcases, 14 exact aliases and 3 tombstones; the Rights rows 508, 509, 513 and 514
and the 508 subcases `use_grant_missing` and `use_action_not_granted` came with
forl-src's rights layer (BD-035), and the 13 material-crate rows (101–108, 110, 111,
917, 923, 924) with the refusal lint (BD-031). Every §60.9 P1 row except
`planner_fitted_at_truth_theta` (no raiser crate named) is registered, with its parent row (BD-031,
2026-12-02); xtask's `every_section_60_9_p1_row_is_registered` checks them against the plan.
New implementation choices for previously unspecified remedies are marked provisional
beside the plan-derived rows. S0 performs no file IO and adds no parser or serde dependency.

The canonical refusal record carries the resolved metadata as well as its registry
citation. Decoding resolves it again and rejects any disagreement, including a
forged exit, remedy or raise site even when the enclosing content hash is correct.
`FixKind` is a remedy template; required dynamic arguments such as the winning move
for `ReplanAfter` must be supplied by future action routing. This implements core
outcome metadata. The source-raise lint is `xtask lint refusals` (INV-OWN-07). The
complete catalogue and phase-aware executable fixes (BD-196.3's routes) remain
separate work.

Fallible `TryFrom` adapters convert ID, canonical decode, derived identity and
time errors into these registered outcomes. Nested descriptor, rights, time and
content-envelope errors retain the original subcase and raise site. Diagnostics
retain the offending identifier text, schema and field/offset, or asserted and
computed digests. Public legacy `IdError` metadata is checked against the catalogue;
inconsistent codes, subcases or exits are refused rather than silently rewritten.
Errors without a registered mapping return an explicit adapter error.

## The section 41.8 refusal payload

`RefusalPayload` is the payload a surface returns for a refusal: code, row key,
optional `SubcaseKey`, exit, the triggering fact, a `Fix` (`Verb(ActionCall)`,
`HumanAct { act, role }` or `None { why }`), alternatives and next actions, and a
`RegistryRef` derived from the code and subcase. It lives here, not in forl-surface,
because forl-warrant and the M0 CLI return it. Its JSON is read and written by a
strict std-only `JsonValue` (RFC 8259; no duplicate names; at most 1 MiB and 64
levels); objects keep their member order, and a `None` subcase is absent. Its
canonical form (`forl.refusal_payload.v1`) is a version byte and the compact JSON.

`check_registered` resolves the code, key, subcase and exit with the same rule as
`Refusal::new`. `RefusalPayload::try_from(&error)` converts each foundation error
whose registered remedy is a host remedy (112, 902, 505); a remedy that needs a
route, such as 511's `SupplyInput`, is refused until the caller supplies it through
`from_refusal`, which also refuses a fix that does not carry out the registered
remedy. The `Fix::None` JSON spelling, the verb and role grammars and the schema
name are provisional.

## Civil dates and the rows of two registries (BD-060)

`CivilDate` is a checked day of the proleptic Gregorian calendar in the years 1 to 9999, written `YYYY-MM-DD` and
nothing else. `PeriodCode` is one named period, `D:2027-03-14`, `M:2027-03`, `Q:2027Q1` or `RFS-CY:2027`; its text is its
identity and its canonical bytes. The two other forms that the plan names (`GHGRP-RY:`, `FA:`) refuse until the
bead that brings their calendar. A text that is neither refuses 511 `strict_string_parse`.

`CalendarRow`, `TzTransition`, `ClockRole`, `ClockRow` and `PriorityOrderRow` are what forl-registry reads
`registries/calendars.toml` and `registries/priority.toml` into, so that forl-clock can use the rows without
importing the parser. They carry no rule of their own: what a row may say is the registry's schema to refuse.
All arithmetic is in integers; the lengths of `ClockPeriod::lengths` are bounds, never a boundary.
`CalendarRow::season_years` gives the civil years that a row's daylight seasons cover, `civil_year` the year of an
instant at a fixed offset, and `is_role_name` the one spelling rule for a decision role, which the registry's schema
and forl-clock both ask.

## What a draw is keyed by (BD-141)

`WorldIndex` names one random draw of the worlds of a design: the design, one of the ten axes of §25.7, and a key of the
kind that the axis has. Calendar axes are keyed by a period and an item, `equipment` by the life of a machine, `instruments`
by the sample. `new` refuses a key of another kind, a market shock that is not of a day and a crude lot without a name.

- The key says neither which arm asks nor when, so two arms that ask for one draw get the same one. `next_life` is the key
  after a repair that makes a machine new; when the count is full there is none, and it never begins again.
- `encode` has a length before every part, so no two keys have the same bytes. forl-gym-contract's `StreamKey` adds the seed
  block and the season, and forl-runtime's seed tree makes a stream of its bytes.
- `carrier` is read as `logistics`. No other axis has a second name, and a price that an arm's volumes move is no axis.
- `AxisId::drawn_by` names the one crate that draws on an axis. The test `bd_141` holds the workspace's sources to it.

## Invariants and qualification

Byte and integer operations target C0ExactCrossIsa. Goldens are provisional
under ADR-017. Native two-ISA qualification, substrate admission and the
registry/schema ratification are outstanding.

## Budget

8–12 kLOC (§60.3).

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "codec_digest", paths = ["src/codec.rs", "src/digest.rs", "src/digest_probe.rs", "src/envelope.rs"], forbid_imports = ["refusals", "time"] },
  { name = "history", paths = ["src/history.rs"], forbid_imports = ["refusals", "time"] },
  { name = "ids_descriptors", paths = ["src/ids.rs", "src/descriptors.rs", "src/rights.rs", "src/event.rs"] },
  { name = "time", paths = ["src/civil.rs", "src/time.rs"], forbid_imports = ["refusals"] },
  { name = "world_index", paths = ["src/world_index.rs"], forbid_imports = ["refusals"] },
  { name = "ingest_capture", paths = ["src/ingest_capture.rs"], forbid_imports = ["refusals"] },
  { name = "forecast_entry", paths = ["src/forecast_entry.rs"], forbid_imports = ["refusals", "time"] },
  { name = "json_fields", paths = ["src/json_fields.rs"] },
  { name = "refusals", paths = ["src/refusal.rs", "src/refusal_adapters.rs", "src/refusal_catalogue_generated.rs", "src/refusal_payload.rs"] },
]
```
