# Successive WK0 forecast rounds

The existing WK0 build, registration, admission and replay commands can consume a
new immutable question document for each reporting round. The round generator
makes that document from a frozen template and an explicit release schedule. It
preserves the offered cohort and forecast policy, assigns fresh question IDs, and
fixes the input cutoff before any new drafts are built.

Supported families are F1 (PADD utilization), F2 (PADD end-of-week stocks), and
F3 (CER regional weekly utilization). Their source, series, measurement, units,
aggregation, region, rounding, baseline set, primary baseline and other question
policy remain those of the template. In particular, an F2 stock keeps its
end-of-week aggregation; it is not turned into a weekly flow or average.

The weekly round on EIA's report has a command that does all of it: see
[the standing weekly round](standing_round.md).

This workflow generates questions. The normal WK0 commands still perform model
fitting, registration, timestamp verification, admission and scoring. A generated
document or successful freeze makes no qualification or counted forecast claim.

## Describe the exact template

Start from the existing question set or a previous generated round:

~~~sh
python3 scripts/forecast/wk0_rounds.py describe \
  --template "$FORL_ROUND_TEMPLATE" \
  --cores 1 --mem-gb 1 --wall-min 5
~~~

The result provides the BLAKE3 of the exact template bytes, question IDs and
source identities, old target weeks and reporting horizons. The schedule must
bind this digest and assign **every** template question exactly once. There is
no implicit subset selection. A deliberately different offered cohort needs
its own explicit template and digest.

The existing preregistration policy is read from the chosen ledger and checked
against its recorded digest. New rounds cannot change its proper-score rule or
primary baseline. The ordinary registration path retains responsibility for
independently verifying the preregistration's timestamp receipts.

## Declare the schedule

The schema is forl.forecast.round-schedule.v1.

| Field | Meaning |
|---|---|
| schema | The exact schema identifier above. |
| round_id | New stable identity: 1–80 letters, digits, periods, underscores or hyphens; first character is alphanumeric. |
| template_blake3 | Exact template commitment returned by describe. |
| inputs_as_of | Explicit UTC cutoff for information available to every question in this round. |
| releases | Explicit release declarations covering the complete template cohort once. |
| input_manifests | Optional map from template question ID to a verified WPSR derived-input locator. |

Each release declaration has:

| Field | Meaning |
|---|---|
| questions | Template IDs sharing this declaration. |
| target_week | Reporting date in YYYY-MM-DD form. |
| horizon | Explicit UTC start and end of the reporting period. |
| release_due | Explicit UTC resolving deadline, strictly after the period ends. |
| release | Human-readable resolving-release description. |
| cutoff_source | published_schedule or declared. |
| cutoff_note | Reviewed calendar provenance or explanation of the declared cutoff. |
| utc_boundary_adjustment_seconds | Optional explicit start and end adjustments; each must be exactly -3600, 0 or 3600. |

The following illustrates the structure for a template containing one F1
question. The dates are an operator-declared example, not a publisher calendar.
Use the exact IDs and digest of the chosen template, and reviewed release
deadlines and provenance for the actual round.

~~~json
{
  "schema": "forl.forecast.round-schedule.v1",
  "round_id": "2030-example-02",
  "template_blake3": "blake3:<exact template digest from describe>",
  "inputs_as_of": "2030-01-07T11:00:00Z",
  "releases": [
    {
      "questions": ["F1-PADD3-template"],
      "target_week": "2030-01-18",
      "horizon": {
        "start": "2030-01-12T05:00:00Z",
        "end": "2030-01-19T05:00:00Z"
      },
      "release_due": "2030-01-25T15:00:00Z",
      "release": "Declared example resolving release for week ending 2030-01-18",
      "cutoff_source": "declared",
      "cutoff_note": "Illustrative operator deadline; replace with reviewed production provenance"
    }
  ]
}
~~~

A new target must advance its template by a positive whole number of weeks.
F1/F2 target Fridays and F3 targets Tuesdays. The horizon retains its template's
relative endpoints as the target advances. A whole-day shift cannot redefine
the reporting period while retaining the same source identity.

For a reviewed civil-time transition, declare the necessary endpoint adjustment,
for example:

~~~json
"utc_boundary_adjustment_seconds": {"start": 0, "end": 3600}
~~~

Omission is normalized to zero adjustments. The tool does not infer daylight
saving transitions, holidays, publisher release dates or grace periods.

The schedule may group several IDs under one release. The output normalizes
release and question ordering for deterministic reuse. Unknown fields,
duplicate JSON members, duplicate assignments, missing questions and unknown
question IDs are refused.

## Preview and freeze

Ensure the ledger has already been initialized and preregistered. Retain the
needed source inputs with the existing fetch or WPSR archive commands.

~~~sh
python3 scripts/forecast/wk0_rounds.py preview \
  --template "$FORL_ROUND_TEMPLATE" \
  --schedule "$FORL_ROUND_SCHEDULE" \
  --ledger "$FORL_FORECAST_LEDGER" \
  --store "$FORL_FORECAST_INPUTS" \
  --cores 1 --mem-gb 1 --wall-min 5

python3 scripts/forecast/wk0_rounds.py freeze \
  --template "$FORL_ROUND_TEMPLATE" \
  --schedule "$FORL_ROUND_SCHEDULE" \
  --ledger "$FORL_FORECAST_LEDGER" \
  --store "$FORL_FORECAST_INPUTS" \
  --cores 1 --mem-gb 1 --wall-min 5
~~~

Preview verifies the template, complete schedule, preregistration policy and
selected archive evidence without retaining a question document or creating
drafts. Its proposed creation time and digest are provisional.

Freeze performs the same checks under the existing exclusive registration lock.
It retains both the exact template bytes and the generated document in
question_sets/<digest>.json. Only a completely written and flushed object
becomes visible in the archive. The generated document includes its normalized
schedule, template and preregistration digests, source-to-new-question lineage,
actual creation time and input cutoff.

The actual clock supplies frozen_utc and each question's cutoff_pinned_utc.
The input cutoff cannot be later than creation time. A new freeze refuses when
any release deadline has arrived. It rechecks the live clock after validation,
after retaining the template, and immediately before atomically publishing the
staged new document. A backwards clock also refuses publication.

The result includes the retained document's questions_digest and questions_path,
round identity, creation time, input cutoff, template and schedule commitments,
new question IDs, and retained/reused flags. It also returns suggested terms,
build and register argument arrays using the exact retained question document
and the existing WK0 budget defaults.

Run terms before each round, then use the ordinary build and register paths.
The command arrays are returned for review; the round generator does not
execute them, contact a TSA or publish any forecast.

## Exact retries and later rounds

Reuse the same round_id, exact template and normalized schedule when retrying an
interrupted freeze. If the round was already retained, the tool verifies the
original document and returns its original bytes, digest and creation time.
This remains possible after the release deadline; no new round is created and
the original timestamp is not refreshed.

Changing a retained round's definition while keeping its identity refuses with
505. Use a new identity for a changed proposal. Concurrent identical freezes
serialize on the same registration lock and converge on one document.

For the next round, the previous generated document may itself be the template.
Advance its targets, supply the reviewed release calendar and new input cutoff,
and choose a new round_id. Earlier documents remain available by their original
digest. Source and generated question IDs are both recorded in the lineage.

A failed first publication may leave the validated source template retained.
It cannot expose an incomplete generated document.

## Frozen input selection

For ordinary archive inputs, each required URL must have a completed response
visible by inputs_as_of. Legacy request-start timestamps do not establish that
a payload was available at a bounded cutoff. The selected payloads are rehashed,
their lengths and source formats are checked, and the normal source parser
verifies the measurement series.

The selected observation anchor must precede the target by positive whole
weeks. Observations beyond the input cutoff, an already observed target and a
target off the source's weekly grid refuse. The normal model build remains
responsible for its longer training-history requirements.

The fixed cutoff is also carried in each generated question:

- Build uses it when --inputs-as-of is omitted.
- A conflicting build override refuses with 505.
- Registration checks the draft's frozen input binding.
- Replay and scoring verify the same binding and independently reselect its
  archive vintage.
- A later capture does not expand the older round's information set.

Questions without inputs_as_of retain the existing legacy behavior.

## WPSR derived model inputs

An F1/F2 question can explicitly use a locator emitted by
wpsr_model_inputs.py freeze. Put that complete locator under its template
question ID in input_manifests. The generator switches the new question to
input_format="wpsr-archive-series" and removes the ordinary input-URL list.

For a template already using derived inputs, supply the manifest explicitly
again for the new round. The selected series, region, units and observation
meaning must match the frozen question, and the manifest's selection.as_of
must equal the round's input cutoff.

Two different times remain separate: selection.as_of is the information cutoff
applied to publisher evidence, while the manifest's utc is its actual assembly
time. A historical selection can be assembled later and used by a genuinely new
round. Assembly may follow the selection cutoff, but must be no later than the
new round's actual creation. Neither time backdates a forecast registration.

The immutable manifest inventory, selected publisher bundles and raw evidence
are reverified through the existing WPSR model-input path. Missing evidence,
altered bytes, changed source-index prefixes and known release conflicts refuse.
The generated question retains the locator so subsequent builds and replays use
that same derived input.

## Verification and scope

The focused suite uses genuine archive hashes and policy bindings, explicitly
controlled clocks, concurrent freezes, and real WPSR capture/manifest fixtures.
Its signed integration initializes a real test ledger with two independent
local RFC 3161 authorities, freezes a generated round, ignores a later input
revision during build, registers the companion and entrant, publishes their
test commitments, admits them, and replays the original distributions.

~~~sh
python3 -m unittest discover -s scripts/forecast -p test_wk0_rounds.py -v
python3 -m unittest discover -s scripts/forecast -p test_frozen_questions.py -v
~~~

These are Python workflow checks. They do not constitute native Rust
qualification, a durable-schema owner ruling, live publisher-calendar
verification or closure of the wider forecast gates.
