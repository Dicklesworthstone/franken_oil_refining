# BD-001 evidence: the owner-ruling registry and packet (WP-WK0-01; §69.1–§69.4, §70.2 rule 7, §70.13, P-02)

The owner packet was generated and delivered on 2026-11-30 (09:06 UTC), before Commit 1, as P-02 requires. It needs
no ruling: every default governs until an ADR records one. This bead asserts no ruling and no qualification.

## What exists now

| Path | What it is |
|---|---|
| `registries/owner_rulings.toml` | The single home of owner-ruling state (§69.1). It holds 27 rows, listed below. |
| `docs/owner/packet.md` | The owner packet, generated from the registry (never hand-edited). It opens with the §69.2 ruling queue, in blocked-artifact order with date-bound asks first (OPEN-DATA-03, 2026-12-15). Then come the durable-output blockers, one section per ruling, the lead-ratified row, the superseded record and a table of row digests. |
| `docs/owner/rulings_rendering.md` | The WK0 owner-ruling rendering (§70.2 rule 7): the six blockers, each with its beads, held artifact, effective default, status and default digest. BD-280 reads it at WK0, and `forl doctor --rulings` (BD-101.2) must reproduce it byte for byte. |
| `scripts/owner/owner_rulings.py` | The named `owner-rulings Day-1 checker` (`check`), the renderer (`render`) and the delivery receipt (`deliver`, `verify-delivery`). It is Python stdlib plus `b3sum` and needs no workspace build. |
| `scripts/owner/build_owner_rulings.py` | Built the first registry from the plan. It refuses to overwrite. |
| `tests/fixtures/bd_001/` | Two planted fixtures: a `Ruled` row without its ADR file, and OPEN-R1-04 with `owner_role = "owner"`. Each is resealed, so its planted defect is its only defect. BD-032 replays them. |
| `evidence/BD-001/checker.jsonl` | The checker's gate-profile records: the honest run, the planted run, and the liveness record (planted defect `rejected`, honest control `accepted`, with the verifier and trust-root digests, host and budget used). |
| `evidence/BD-001/delivery.jsonl` | The `human`-profile receipts: `packet_generated` and `packet_delivered`. Each records the role (delivery lead, to the owner), UTC, the BLAKE3 of the TOML, the packet and the rendering, every default digest in force, and every row digest. |
| `evidence/BD-001/e2e_output.jsonl` | `scripts/e2e/bd_001_owner_packet.sh`: steps 1–5, all `ok`. |

The 27 rows are:
- the 21 OPEN-OWN rulings;
- the owner-routed OPEN-DATA-03 (alias OPEN-DEL-02), OPEN-DEL-01, OPEN-DEL-03 and OPEN-SEC-01;
- the lead-ratified OPEN-R1-04;
- OPEN-SEC-02 as an evidence-linked `Superseded` record.

## How the rows were made

- **Text is verbatim from the plan.** Each OPEN-OWN row's question, options, fail-closed default, deciding evidence
  and blocks come from §69.2's item table. Its decider, decide-by, recommendation, cost of the default and
  reversibility come from the ruling queue. Bold markers are removed, because the `durable_output_blocker` flag
  carries them. A test asserts that every OPEN-OWN default equals the plan's cell.
- **Other sources:**
  - OPEN-OWN-17's cost is the §69.4 list.
  - OPEN-DEL-01/-02/-03 text is from §70.16, and OPEN-SEC-01/-02 text from §63.9.
  - OPEN-DATA-03's question is from Part VII.
  - OPEN-R1-04's text is from §0.8 (ADR-005, ADR-017) and §62.1.
- **Lead wording is labelled.** Where the plan gives no wording, the row's `sources` table says "lead wording". These
  are the options of the rows minted outside §69.2, and the lead row's recommendation.
- **The structured overlay** is the decide-by beads (parsed from the plan's decide-by cell), the blocked beads, the
  readers and the refusal codes. It cites BD-001's own design and outputs lists:
  - 914 `pack_prefix_unratified` for OPEN-OWN-02;
  - 508 `licence_taint` for OPEN-OWN-04;
  - 935 `opt_backend_not_admitted` for OPEN-OWN-17;
  - 304 `freeze_without_ruling` for OPEN-OWN-18 and OPEN-R1-04.
- **The digests:**
  - `default_digest = BLAKE3(default text)`, where the text must be NFC with no surrounding space.
  - `row_digest = BLAKE3("forl.owner_rulings.row.v1\n" ‖ canonical JSON of the row without row_digest)`, with
    sorted keys and compact separators.
  - Beads that read a row by id and digest (BD-329, BD-335) compare against the packet's digest table.
- **ADR files** are expected at `docs/adr/ADR-<NNN>[-slug].md`, numbered from ADR-030 (P1 S1 G01-16). A `Ruled` row
  must name an existing ADR file that itself names the row. The plan fixes no directory, so this path is a DESIGN
  default for BD-032 to keep or change.

## What the checker enforces

- the schema;
- the §60.9 id grammar, with `OPEN-OWN-U<NN>` allowed only as an alias;
- every R1 alias that §69.2 lists, read from the plan file at check time (FE-24);
- OPEN-OWN-01..21 exactly once;
- the owner-routed rows, with OPEN-DEL-02 resolving to OPEN-DATA-03 and a second row under either id refused;
- exactly the six blockers (never OPEN-OWN-03);
- the default and row digests;
- `Ruled` only with its ADR file;
- OPEN-SEC-02 `Superseded` with evidence links that resolve;
- OPEN-R1-04 exactly once, with `owner_role = "lead"`, status `Default` or `Ruled` with its ADR, and blocking BD-059
  and BD-282;
- the queue ranks contiguous and date-bound asks first;
- bead ids present in the bead map;
- no e-mail address anywhere.

The checker exits 0 when it accepts, 3 on a schema rejection, 5 on missing input, and 8 on a digest mismatch. Each
rejection names the row, the field and the rule. The declared budget is cores 1, at most 256 MiB and at most 60 s.
The honest run used 0.5 s and about 29 MiB.

## Delivery

`packet_delivered` (09:06:27 UTC) records the delivery lead delivering to the owner through the public repository, at
commit `d0ab11c`, where `docs/owner/packet.md` is on `origin/main`. The packet is also named in the session report
to the owner. The owner's acknowledgement is not recorded. The receipt binds the 26 defaults in force by digest.

Two items are already past or at their gates, and the packet says so:
- **OPEN-DEL-01.** Its decide-by named BD-014, which closed today under the default (DigiCert and FreeTSA). A
  default, not a decision, governs, and BD-015 still waits.
- **OPEN-DATA-03.** The ruling is requested by 2026-12-15. Capture never waits on it.

## Tests

`scripts/owner/test_bd_001.py` has 37 cases, all passing. Each one runs the real script against the committed
registry, the plan and mutated copies under `tests/.work/`. They cover:
- the honest registry, the count and the id set;
- alias lookup and the emitter's round trip;
- plan-verbatim defaults;
- `Ruled` without an ADR, with its ADR, with an ADR that names another row, and with an ADR numbered before 030;
- an ADR on a `Default` row;
- each missing required field;
- empty options or question;
- the blocker flag on 03, and the flag missing on each of the six;
- three missing R1 aliases;
- the default digest; non-NFC text; the row digest;
- the three OPEN-SEC-02 defects;
- a duplicate id, and a duplicate under OPEN-DEL-02;
- unparsable ids and aliases;
- the OPEN-R1-04 cases (role, missing, `Ruled` without an ADR, blocks);
- a missing OPEN-OWN-21, and an unknown OPEN-OWN-22;
- the declared count; queue order;
- personal data; an unknown bead; unparsable TOML; a missing registry;
- byte-identical regeneration; the queue leading the packet; digests and "in force until ADR";
- the six blockers in the rendering; the lead row kept apart; a refused render;
- delivery: a verified receipt, an artefact changed after delivery, refusals of personal data, unknown roles and a
  stale packet, and a missing receipt.

## Digests

| Object | Digest |
|---|---|
| `registries/owner_rulings.toml` | `blake3:173572203e410009cf30b3f37359ca5c68f9da77e08530ef7420102d88c66f7b` |
| `docs/owner/packet.md` | `blake3:790299e4f113168fc178618414dd846fb355af581885a884e28eb44ad4669f14` |
| `docs/owner/rulings_rendering.md` | `blake3:d360c11fff704cc23583631de54815959455f0bddb8b7305976822e370ae4e7d` |
| `scripts/owner/owner_rulings.py` (the checker) | `blake3:622fec49150c52cb99fc6001c0c901d68aef3b9e1b5a3e4acb30f65bb2e07a3c` |
| `evidence/BD-001/delivery.jsonl` | `blake3:23703165d0f82b5f2b2ee3e3f6e2b3059c10d2b8a84018bf257265d7aa9e13f0` |
| `evidence/BD-001/checker.jsonl` | `blake3:e35642dc8f2b86a3b255e5b98fb1d8f23e07164a9f6f53a8728d3ceabd5a513c` |
| `evidence/BD-001/e2e_output.jsonl` | `blake3:a4e9d47f3225c4d4121cf346837a5f20f3134399ab7114d28f35ab6d13e78666` |
