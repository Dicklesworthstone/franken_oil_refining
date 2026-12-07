# EIA market tapes: capture, historical reads and revisions

`scripts/forecast/eia_vintages.py` retains complete EIA API-v2 responses and
replays the exact payload visible at a requested archive cutoff. The market
extension supports two distinct sources:

| Source | Route and frequency | Observation | Output policy |
|---|---|---|---|
| `SRC:EIA-15` | `/v2/petroleum/pri/spt/data/`, daily | `DailySpotPrice` | Third-party values, Tier C, Internal F7; an evidenced, scoped Analyze grant is required to read prices |
| `SRC:EIA-17` | `/v2/petroleum/pri/gnd/data/`, weekly | `WeeklyRetailPrice` | EIA retail survey, Tier A with attribution and API-key obligations; F7r remains Internal |

The source identifier, route and frequency must agree. Spot data cannot be
relabelled as retail or as the public WPSR source. The existing weekly petroleum,
monthly petroleum and crude-import paths remain available.

## Capture a complete response

Provide `EIA_API_KEY` in the environment. The key is added only to the outgoing
request; retained query URLs and receipts omit it. Use a bounded query that fits
in one complete response. A response whose declared total exceeds the returned
rows is refused: stitching changing API pages would not establish one immutable
publisher release.

For example, define a query with an explicit date window:

```sh
FORL_SPOT_QUERY='https://api.eia.gov/v2/petroleum/pri/spt/data/?frequency=daily&data%5B0%5D=value&start=2026-11-01&end=2026-11-30&offset=0&length=5000'

python3 scripts/forecast/eia_vintages.py fetch \
  --source-id SRC:EIA-15 --url "$FORL_SPOT_QUERY" \
  --ledger "$FORL_FORECAST_LEDGER" --store "$FORL_FORECAST_INPUTS" \
  --cores 1 --mem-gb 1 --wall-min 5
```

Point the store to an operator-controlled archive outside the git repository.
Successful capture writes the raw object under its BLAKE3 digest and appends a
receipt to `inputs.jsonl`. The receipt records source, keyless query, parser,
byte count, digest, completed-response time and source restrictions. A failed,
incomplete or credential-echoing response does not enter the archive.

For spot prices, capture is quarantine retention. It does not authorize analysis
or fitting. Negative finite prices, publisher missing-value markers, original
unit strings and actual observation dates are preserved. Intake does not convert
units, invent missing sessions, or fill prices forward.

## Authorize an Internal spot read

Spot analysis reads versioned records from the ledger's `use_grants.jsonl`.
Each record uses schema `forl.eia.market-use-grant.v1` with exactly these fields:

| Field | Meaning |
|---|---|
| `schema`, `id`, `source_id` | Schema above, unique grant identifier, and `SRC:EIA-15` |
| `grantee` | One explicitly named caller, matching `--principal` |
| `purpose` | One of `Commercial`, `NonCommercial`, `Research`, `Regulatory`; exact match to `--purpose` |
| `territory` | One explicit territory string, matching `--territory`; no wildcard |
| `query_url` | The exact keyless URL in the capture receipt |
| `payloads` | A nonempty list of exact `{ "blake3": ..., "bytes": ... }` payload locators |
| `actions` | Exactly `["Analyze"]` in this implementation |
| `valid_from`, `valid_until` | Explicit UTC instants; the finite interval is `[valid_from, valid_until)` |
| `basis` | `{ "kind": "WrittenConsent", "evidence": { "blake3": ..., "bytes": ... } }`, also accepting `Contract` or `CounselOpinion` |

The basis document must already be retained in the same content-addressed store.
The command verifies its bytes against the recorded digest and length. Record
only the permissions the actual document grants; the implementation checks the
declared scope and evidence integrity, not the legal meaning of the document.

The record is deliberately narrower than the plan's complete native `UseGrant`
model. Legacy rows containing only `source_id` and `uses`, arbitrary extra fields,
wildcards, `PublishedTerms` bases and other action sets cannot authorize these
spot reads. Duplicate JSON members are refused, and conflicting reuse of an
existing grant ID is refused.

Grant validity is evaluated at the actual read time, including a second check
after the evidence is verified. A historical `--as-of` controls data selection;
it cannot revive an expired grant. A grant cannot be borrowed by another caller,
purpose or territory. History requires authorization for every contributing
payload, although separate compatible grants may cover different payloads.

## Select a historical payload

Use the capture receipt's completed-response `utc` or a later explicit cutoff:

```sh
python3 scripts/forecast/eia_vintages.py as-of \
  --source-id SRC:EIA-15 --url "$FORL_SPOT_QUERY" \
  --ledger "$FORL_FORECAST_LEDGER" --store "$FORL_FORECAST_INPUTS" \
  --as-of "$FORL_DATA_CUTOFF" \
  --principal research-desk --purpose Research --territory US \
  --cores 1 --mem-gb 1 --wall-min 5
```

Optional `--series`, `--period` and repeated `--facet FIELD VALUE` narrow the
returned observations. Use the exact series identifiers from the captured
payload; the tool does not select a preferred market or infer a region.

Selection uses the latest complete capture at or before the cutoff and rechecks
the retained raw bytes. Earlier payloads remain available after revisions. A
cutoff before the first completed capture refuses with 510. Availability is
`FirstFetch`; an old observation date does not establish when the publisher
originally released that value. The tool does not assert a publisher release
identity or retrospectively backdate uncaptured history.

For retail reads, use `SRC:EIA-17` with a weekly `/pri/gnd/data/` query. The source's
federal survey basis permits the Internal analysis path without a third-party
spot grant. Its F7r restriction remains attached independently of its Tier-A
source rights.

## Inspect revisions

The `history` command compares adjacent complete captures of the same exact
query for an explicit observation period:

```sh
python3 scripts/forecast/eia_vintages.py history \
  --source-id SRC:EIA-15 --url "$FORL_SPOT_QUERY" \
  --ledger "$FORL_FORECAST_LEDGER" --store "$FORL_FORECAST_INPUTS" \
  --as-of "$FORL_DATA_CUTOFF" --period 2026-11-30 \
  --principal research-desk --purpose Research --territory US \
  --cores 1 --mem-gb 1 --wall-min 5
```

Results distinguish appearance, revision and disappearance, and retain both
capture references. Equal decimal spellings such as `2.10` and `2.1` are the same
numeric observation; a unit change is a revision. A missing observation remains
missing. Neither history nor `as-of` rewrites the archive or forecast ledger.

## Output restrictions and review signals

The capture receipt, normalized observations, reports and revision leaves carry
`source_policy`. Spot policy retains `ThirdPartyValues`, `Attribution`,
`NoRawRedistribution` and `NoDerivedRedistribution`. Retail policy retains
`Attribution` and `KeyRequired`, together with the independent Internal F7r
restriction. Public artifact and public forecast eligibility are false for both
market feeds; `--visibility Public` refuses with 513 before network or archive
reads. Market routes are not admitted by the public F1/F2 weekly model selector.

`use_authorization` identifies the current Analyze decision and its retained
evidence. Changed source terms set `terms_review.status` to `ReviewRequired`.
A changed page does not automatically revoke an independently supported contract
or written consent; this subset accepts no new `PublishedTerms` grant. These
behaviors follow comprehensive-plan §49.3's separate permission and output
restriction rules.

This API implementation contributes to BD-312.2. XLS intake, TCEQ events, native
cadence wiring, fitting and public promotion remain separate work. Neither these
reports nor the tests assert a native data or forecast qualification gate.

## Regression coverage

`scripts/forecast/test_eia_market_tapes.py` covers positive capture and historical
reads, negative prices, original units, source separation, complete-history
permission scope, expired and borrowed grants, duplicate authority records,
tampered evidence, terms review, public refusal and CLI context propagation. It
uses synthetic payloads through the actual capture, CAS and as-of paths.

The existing `test_bd_312_1.py` suite checks the weekly, monthly and import
workflows that share this parser and archive. Follow the repository's applicable
execution policy when running verification.
