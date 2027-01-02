# `forl-store`

## Charter

The provisional §62.3 journal accepts a typed schema identifier, time stamp, rights label, optional correction sequence and body bytes. The caller supplies an existing durable local directory on a filesystem supporting file locks, hard links and directory fsync. The store holds an exclusive OS lock on the first segment until the handle is dropped.

## At a glance (BD-034)

- **Inputs.** A folder on a local disk, a record's schema id, stamp, rights label, correction target and body, the anchor its writer last read, and for a registry the folder of its file.
- **Outputs.** Anchors, verified records and bytes, the MMR root with its proofs, checkpoints, projections and their digests, verified copies. A read returns verified bytes or refuses.
- **Determinism class C0.** Equal records in equal order give equal record digests, MMR roots and projection digests on aarch64 and x86-64. The files of the database are not covered, only what they hold.

| Refusal | Raised when | Exit | Remedy |
|---|---|---|---|
| 502 `stale_anchor` | the head moved after the writer read it, a projection or a copy is of another log, a coupled cut lacks a record it depends on | 6 | read the anchor again |
| 505 `digest_mismatch` | a record, a blob or the checkpoint is not what its digest says; subcase `mid_log_corruption` when a log is opened | 8 | supply the bytes; for the log, restore a verified backup |
| 506 `input_missing_or_unreadable` | the log, one of its segments, a blob or an installed registry's file is not there or cannot be read | 5 | supply it |

| Invariant | Held by |
|---|---|
| INV-STORE-01, the log is append-only | no function takes a record to change or remove. Opening truncates one thing, a tail that reads as a final frame that was never complete, and records how many bytes that was. Zeros from the start of a frame to the end of the log read so too, up to the length of the longest frame, and nothing in the log tells whether whole records stood there. A published checkpoint does: then the log refuses and stays as it is |
| INV-STORE-02, projections are rebuilt from the log | `rebuild` and `check_projection`; a checkpoint carries the projection's digest |
| INV-STORE-03, no secret enters a record or a blob | the scan before each write, and `taint_lint` over the field names |
| INV-STORE-04, no wall time, trace or host in an identity | `taint_lint` over the field names |

`cargo test -p forl-store --features fsqlite --test bd_034` and `scripts/e2e/bd_034_store.sh` hold the two halves of the crate against each other: one half's log under the other's projection, whole, damaged, torn and moved.

## API

`Journal::create` creates a new journal. `Journal::open` requires an existing segment and verifies the chain from genesis. `append` checks the expected head and returns the next sequence and digest after log fsync. It stores up to 4 KiB inline. Larger bodies go to a domain-separated BLAKE3 CAS. Publication uses a synced temporary file, an atomic no-replace hard link to the digest name and a directory fsync. A record that cites a blob from inside its body (a vintage, a migration) is written only after the store has read that blob back and synced it and its directory itself. A failed log write or fsync requires reopening to resolve its outcome. Corrections append new records citing an earlier sequence.

`Journal::rotate` begins a new segment: the file `journal.provisional.000001` and so on, beside the first one. It begins with a `SegmentHeader`, which holds its number, the sequence of its first record and the digest of the record before it, and with the header's digest. The header's file is synced before it gets its name. The chain goes on across segments, and neither a record nor the MMR root depends on where one ended. A place in the log, as 505 names it, counts through all files. `open` holds every header against the records before it. A segment that ends in the middle of a record is damage (505) unless it is the last one, and a missing segment with a later one behind it is a missing input (506). If the last ones are missing, only a published checkpoint shows it. §62.3 gives no size for a segment, so nothing rotates by itself. A copy of a log is always one segment.

`write_job` runs the writer as a job in `StoreRegion`, with the capabilities of that row (§58.4). A job without a `JobBudget` is refused (919). Each commit is charged for its bytes against the quota of `$BIG_SCRATCH` before one of them is written, and refused if they do not fit (903). Both refusals are `forl-runtime`'s. A commit is an open obligation until the log has acknowledged it. Nothing in it waits, so a cancellation is heard before it, and then nothing was written, or after it, and then the record is there with its digest. A job that was cancelled gives no result, so whoever asks for the same commit again reads the log first. `Journal`'s own functions do the same work without a job, for callers that have no runtime; nothing makes them use one.

`read` checks frame integrity against the indexed digest and verifies every blob that the record rests on: the one that holds its body, and the one that a vintage or a migration cites, also inside a coupled event. CAS byte and length mismatches return 505. Absent or unreadable blobs return 506 with the expected digest. A stale head returns 502. Recovery refuses complete corrupt frames with 505 and preserves the observed bytes. It truncates a partial final frame and appends a hash-chained recovery record with the discarded length. A final frame is partial when it is cut short, and also when the file already has its full length and the rest of the frame is zeros: a file system may keep a new length without the bytes. Zeros longer than the longest frame, zeros in the middle of a frame, and a complete final frame with any other wrong byte refuse with 505, because they cannot be told from damage to an acknowledged record. A synced repair intent makes the event recoverable even if the process stops during truncation. A frame that lies inside the torn record's own body, such as a copy of another journal, is no successor and does not block the repair. `open` writes the bytes of the last record once more and syncs them before it returns: the writer before may have failed to sync that record, and a system may count such pages as written although they never reached the disk.

An interrupted CAS put can leave a temporary file, and a commit that ends before its record leaves a whole blob that no record names. `Journal::sweep_blobs` removes the temporary files, after a record of schema `SWEEP_SCHEMA` with their number, their bytes and the number of unnamed blobs is acknowledged. A put holds a lock on its file, so a sweep leaves the file of a writer at work alone, also of another process. It names the whole blobs that no record reaches and removes none of them, since the records of other crates are opaque here. If there is nothing to remove, it records nothing.

Every sync of this crate goes through `src/steps.rs`, and the tests hold the order of the syncs of each operation to it.

`publish_checkpoint` writes the current head, the Merkle root over all records and an optional projection digest to a file beside the segments, by a synced temporary file and a rename. `open` holds that file against the records it has verified before it writes anything. A log that ends before its checkpoint, or holds other records there, refuses with 505, as does a damaged checkpoint file: a chain alone cannot show that its end is missing. The caller decides how often to publish. A journal without the file opens as before, so a lost checkpoint file is not noticed.

`Journal::project_as_of` rebuilds a caller-owned projection up to a retained sequence and digest. It delivers data events in sequence order only when both the availability and recording cutoffs include them. It verifies each visited frame and resolves visible CAS bodies before delivering their bytes. A projector receives the schema, rights label, temporal stamp and correction target to apply its own domain rules. Time-axis and world mismatches retain the typed 109 refusal.

## Invariants

No bytes that hold a private key in PEM armour or one of FORL's own secret markers enter a record or a blob (INV-STORE-03): the scan runs before anything is written. `RECORD_SCHEMAS` lists the fields of every record this store writes, and `forbidden_field` finds a field named like a secret (INV-STORE-03) or like the time on the wall, a trace or a host (INV-STORE-04). The test `taint_lint` holds the list to what the codecs write.

Record identities derive exclusively from the canonical fields, sequence and previous digest. The writer never samples wall time or host identity to derive a record digest. The caller-supplied stamp is recorded. The provisional framing bounds encoded record metadata and inline payload together at 8 MiB. Blob reads and puts operate on in-memory byte slices.

`StoreError::to_refusal` and `CasError::to_refusal` expose catalogue-backed outcomes
with the registered code, subcase, exit, remedy and original diagnostics. Relayed
type errors retain `forl-types` as their raise site. Store-local corruption keeps
`mid_log_corruption` and its no-truncation remedy; missing inputs, mismatched bodies
and stale anchors remain distinct. An unclassified operating-system write failure,
invalid local argument or indeterminate append returns `Ok(None)`, leaving the
original error for the caller to handle. This is never a success or retry decision.
Inconsistent carried type-error metadata returns an adapter error.

`Journal::verify_snapshot` opens an offline segment read-only under a shared lock, checks the full sequence and hash chain against a caller-retained anchor and verifies the bytes of every reachable blob: each large body, and each blob that a vintage or a migration cites, also inside a coupled event. Verification preserves partial tails for inspection. A valid chain with a different head returns 502.

`Journal::backup_to` copies the locked live log and its reachable blobs into an existing durable directory and returns the verified head. Retain that anchor independently. `Journal::restore_verified` opens an offline backup read-only and publishes a writable copy in a separate directory. Both operations verify the copied chain and destination CAS bytes before publishing the segment. They refuse to replace an existing segment, and refuse a directory that holds the checkpoint or a later segment of another journal. The records of other crates are opaque here, so a blob that only such a record or a manifest outside the log names is not copied (the blobs of `forl-ingest`'s holdout seal are of that kind), and neither is the checkpoint file. An interruption before publication can leave staging bytes and durable CAS objects, and a retry can reuse the directory. After a publication error, verify any visible segment against the expected anchor before treating it as a completed copy.

## Consistent cuts of coupled journals

`Journal::append_coupled` stores a logical log ID, an operation digest, an event role, and the original payload schema and bytes under a versioned envelope. Each effect names three exact records, one each for authorization, reservation and token spend. The ordinary append path supplies the hash chain, CAS publication and durable acknowledgement.

`ConsistentCutWitness::capture` accepts the caller's named journal handles and retained heads. It verifies each prefix and its reachable bodies, checks the log identity in every data record, and matches each dependency by log, sequence, digest, operation and role. Unknown data schemas refuse because the verifier cannot classify their effects. Tail recovery records and the records of a sweep are recognized. The blobs that a coupled payload cites are verified too. Missing, misbound or out-of-prefix evidence returns 502. The sorted heads commit to the validated dependency edges through the journal chains. `encode` emits a transportable witness, and `verify` compares it with an independently specified set of named prefixes after recomputing closure. Subsequent appends leave a retained prefix verifiable.

The caller owns the intended set of participating logs, the shared operation identity, and the meaning of the payload. This proves recorded causal closure. Authorization policy evaluation, token uniqueness, dispatch and external acknowledgements belong to their producers (§44.11). This provisional event schema covers effects that require token spend.

## Registry file loading (BD-034.2, partial)

`load_registry::<S>(dir, installed)` reads `<dir>/<name>.toml` and returns forl-registry's typed rows, with the path read and the plain BLAKE3 of the bytes parsed. `load_named` does the same by name and returns the row count, and `load_all` covers every registry forl-registry has a schema for. `installed_phase(dir)` reads `current` from `milestones.toml` through the same loader. forl-registry stays bytes-in (S0). This module is the S1 file side of §60.2's split. The crate re-exports `Milestone`, the source catalogue's schema (`Sources`, `SourcesRows`, `SourceRecord`) and, in the module `archive_rows`, the WK0 archive register's (`ArchiveSnapshots` and its row types), and in `source_tokens`, the catalogue parser's token lists and `obligation_id_ok`, so forl-src, whose §60.3 dependencies are `types` and `store` only, loads `sources.toml` and `archive_snapshots.toml` through this loader without its own edge to forl-registry (BD-035).

A registry whose phase is not installed is `RegistryLoad::NotInstalled`, decided before its file is opened, with no rows. A missing or unreadable file of an installed registry is 506 `input_missing_or_unreadable`, raised by `forl-store`. A parser rejection relays forl-registry's 902 `registry_load_rejected` (exit 5) unchanged, with `forl-registry` as the raise site. Its text names the registry's canonical file, the row and the lint id, which are the same ones `xtask lint registries` reports for those bytes. The error's `Display` adds the file actually read. Tests: `cargo test -p forl-store --test bd_034_2_registry`, run against the live `registries/` and `tests/fixtures/bd_034_2/`.

## Source vintages (BD-034.2, partial)

`Journal::append_vintage(expected, &Vintage { source, vintage, payload }, stamp, rights)` appends one record of schema `VINTAGE_SCHEMA` (`forl.store.vintage.v1`, a provisional name) naming a source, a vintage id and the CAS blob that holds the vintage's bytes. It reads the blob back first: a missing blob refuses 506, a damaged one 505, a stale anchor 502, and in each case nothing is appended. A vintage never overwrites another: a second vintage of the same period, or the same vintage with identical bytes, is a new record (§49.6, §49.9, §62.3).

`Journal::vintages_as_of(through, query)` replays the log's prefix through `through` with `project_as_of` and folds the vintage records visible at `query` (available and recorded cut-offs) into a `VintageIndex`, keyed by source and vintage with each key's records in log order. Records of other schemas are skipped. A vintage record whose body does not decode refuses 902; a malformed id in it refuses with the id's code. Each `VintageRecord` keeps its anchor, stamp, rights label and any correction target. Which vintage a reader means (`ObservedPayload` against `ReconstructedLatest`, `as_known_at`) belongs to BD-062 and BD-035.

`cargo test -p forl-store --test bd_034_2_vintage` covers two vintages of one period (both present at the head, only the first at an earlier `seq` or an earlier recorded cut-off, a non-vintage record between them skipped), identical bytes kept as two records, replay after reopen, the 506, 505 and 502 refusals with nothing appended, and a planted malformed vintage record refusing 902.

## Migration lock (BD-034.2, partial)

The lock implements §62.1's registry lock (ADR-017) over durable schemas. Its state lives in the log as records of
schema `MIGRATION_SCHEMA` (`forl.store.migration.v1`), and `Journal::migration_lock(through)` replays them into a
`MigrationLock`. For each domain (a `SchemaId` such as `forl.fixture.widget`) the lock holds the status
(`Provisional`, or `Frozen` with the version, the cited rulings and the freeze record's anchor), every version's
layout digest, and the migration record that admitted each post-freeze version.

- **Declaring a layout.** `Journal::declare_schema(expected, domain, layout, migration, stamp, rights)` behaves by
  the schema's state:
  - a new domain enters the lock as version 1, `Provisional`;
  - while the domain is provisional, a changed layout becomes its next version with no migration record required;
  - after the freeze, a changed layout without `migration` refuses 502 `schema_change_without_migration` (exit 6, fix
    `SupplyInput { field: migration_record }`);
  - with `migration` it is admitted as the next version, and the schema stays frozen. The migration record is a CAS
    blob that is read back first, so a missing blob refuses 506 and a damaged one 505;
  - the current layout again appends nothing.
- **The store's own schemas.** `Journal::declare_record_schemas(expected, stamp, rights)` declares every schema of `RECORD_SCHEMAS`,
  the vintage and the lock record among them. `record_layouts` makes each layout digest from the variants and their fields, in
  the order in which the codec writes them. A build whose codec has changed so gets a new version while the schema is
  provisional and a refusal 502 once it is frozen. Nothing declares them by itself yet: that is for the first journal that has
  to last.
- **Freezing.** `Journal::freeze_schema(expected, domain, rulings, stamp, rights)` freezes the current version. It
  requires every ruling in `REGISTRY_LOCK_RULINGS` (OPEN-OWN-18 and OPEN-R1-04, §62.1 and §69.4) to be `Ruled` with
  its ADR in the owner-ruling rows given. Otherwise it refuses 304 `freeze_without_ruling` (exit 7, fix
  `HumanAct(owner ruling)`) and names each ruling still pending. The §60.9 spellings `registry_lock_unratified` and
  `migration_lock_held` are exact aliases of that subcase in `registries/aliases.toml`. A freeze of an undeclared
  domain is a caller defect with no code, and freezing a frozen schema appends nothing.
- **What the lock does not gate.** The lock gates the freeze, not the writes. Records under a provisional schema keep
  appending, so the fixture lane keeps running. No version is ever dropped, so each version's decoder stays named
  while a record may cite it.
- **Replay.** A lock record whose body does not decode refuses 902. A well-formed record that contradicts the lock
  is `LockRecordRejected`, with no code: replay never repairs it. Examples are a version out of order, a freeze of an
  undeclared domain and a provisional change after the freeze.

Tests: `cargo test -p forl-store --test bd_034_2_migration`. They run against the live `registries/owner_rulings.toml`,
where both rulings are `Default`, and against a fixture copy of its rows that marks them `Ruled`. The file is never
changed.

## Projections (BD-034.2)

A projection is a cache of the log, never an authority (§62.1, §62.5, INV-STORE-02). The `Projection` trait:

- `watermark`: the anchor of the last record applied.
- `apply`: applies the record after the watermark. A record whose predecessor is not the watermark refuses with 502, so a projection never skips a record or mixes two logs.
- `settle`: called after each run of `apply`. A backend that writes a file commits there, one transaction for each run.
- `content`: everything the projection holds, as a `MemIndex` of the same anchor.

The digest and the parity check are taken over that content, so two backends at one anchor compare by what they hold and never by how they lay it out. `MemIndex::digest` is the canonical digest, and `MemIndex::first_difference` names the first table and key at which two projections differ.

`MemIndex` is the in-memory index. It is the KILL-STORE-01 fallback, and it is the read path while no fsqlite candidate is admitted (BD-294: "Without a candidate keep SQL absent and record Pending"). Its tables, in canonical order:

- the data records by sequence, each with its schema, stamp, rights label, correction target and body as the log holds it;
- the recovery events;
- the records of each schema;
- the corrections of each corrected sequence.

Its reads are `get`, `of_schema`, `corrections_of`, `schemas`, `recovered_tails` and `payload`. `payload` returns inline bytes, or reads and verifies the CAS blob. The digest covers the watermark and every table, so an index published record by record and one rebuilt from the log at the same anchor have the same digest. Its domain is `MEMINDEX_DIGEST` (`forl.store.memindex.v1`), a provisional name.

The projection operations on `Journal`:

- `rebuild(upto)` replays the log into a fresh projection.
- `catch_up(projection, through)` applies the records after the projection's watermark. A watermark the log does not hold, or one past `through`, refuses with 502. `catch_up_within` does the same for a job with a declared budget: a `WorkMeter` is charged one unit for each record before it is applied. A run that the meter stops ends with `StoreError::Stopped` at a true watermark, which a database file keeps, and the next job goes on from there. If the file could not keep it, the error is the file's and not `Stopped`.
- `publish(projection)` is step 6 of the durability order: it catches the projection up to the head.
- `check_projection(live)` rebuilds an index through the live watermark, holds the content of any backend against it, and returns the first table and key that differ, or `None` when the two agree.
- `index_as_of(through, query)` replays the data records visible at the available and recorded cut-offs into a fresh index whose watermark is `through`. Recovery events carry no stamp, so the view leaves them out.
- `read_at(projection, required)` serves the projection's content when its watermark is at or past `required`. Otherwise it replays the acknowledged tail through `required` onto a copy and serves that. A record acknowledged at step 5 is therefore visible to every later read while publication is pending, and the live watermark does not move. A required anchor the log does not hold refuses with 502. Waiting for publication within a job's wall budget is not built, so tail replay is the only path.

`cargo test -p forl-store --test bd_034_2_projection` covers these cases:

- **Rebuild parity at 10⁴ records:** mixed records over three schemas, with corrections and CAS bodies. Projections published after every append and after every 1,000 both equal the rebuild, by digest and by value. The query fixture set is checked against the generator, and the rebuild is unchanged after reopen.
- **Naming the mismatch:** the parity check names `records` and the key when an as-of view is passed off as the live projection, `watermark` for two logs that diverge, and `recovered` for a recovery event a view leaves out.
- **As-of:** reads by sequence, and by the recorded and available cut-offs.
- **Read after ACK, before publication:** the read returns the record by tail replay, the watermark is unchanged, and the same read after publication returns identical bytes.
- **Crash rebuild:** after a crash with two unpublished records and a torn tail, the rebuild agrees with a replay from the last published state.
- **Budget:** a rebuild of 100 records in jobs of 40 stops at 40 and 80 and ends equal to one done at one go.
- **Refusals:** out-of-order, repeated and foreign records are refused.

### The projection in a database file (feature `fsqlite`)

`SqlProjection` holds the same content in a database file, through fsqlite at 9433883bb3 (FD-02) with its feature `native` alone. It is built only with this crate's feature `fsqlite`. Nothing turns that on by itself: SQL stays absent until G-STORE-01 has admitted the candidate (BD-294), and `MemIndex` serves the reads until then.

- `Journal::sql_projection(key)` opens the file below the journal's folder and brings it up to the head. The engine first checks every page, and at the head the file is held against a replay of the log. One that is missing, damaged, cannot be written, has another layout, is of another log or differs in any row is thrown away and written again from the log, and the caller is told why. The log is never changed on the projection's account. Only files whose names begin with `index.` are removed from the folder, and what else lies there stays.
- One handle at a time has the file, by a lock that lasts as long as the handle. A second one is refused with `StoreError::Invalid`, and the file is left as it is.
- A run of records is one transaction, and the watermark goes with it. A run that fails leaves nothing behind and ends the handle: it answers nothing more, and the next opening writes the file again if it cannot be written.
- Its reads are those of the index (`get`, `of_schema`, `corrections_of`, `schemas`, `recovered_tails`, `count`, `payload`). They can fail, with `StoreError::Projection`, which has no refusal code: the remedy is to write the file again, not to ask anybody.
- A `ProjectionKey` encrypts the pages. It goes to the engine and nowhere else: no file of the store holds it, and no error or debug print shows it. The content and its digest are the same with and without a key. An encrypted file that is opened without a key is refused and left as it is, so a forgotten key writes no body in plain. Under another key the file is written again, encrypted with that one, and this is also how a key is changed. Files that are thrown away are unlinked, not wiped.
- The engine's connection can neither be sent to another thread nor shared with one, so a `SqlProjection` stays with the task that opened it. The compiler holds this.
- No as-of read is asked of the database. `index_as_of` replays the log.

`cargo test -p forl-store --features fsqlite --test bd_034_2_projection` covers rebuild parity at 10⁴ records against a second database and the index, every read of both backends side by side, damage done by hand (rows, tables, layout, whole files, a page that leads a search astray), each named and written again, a file of another log, a second handle, a run that the engine refuses in its middle and at its end, somebody's own file in the folder, a read between ACK and publication, a stop before the commit, a rebuild stopped by its budget, the empty log and the empty record, and the key, given, wrong and forgotten.

`scripts/e2e/bd_034_2_projection.sh` runs it on a real disk with 10⁴ records, one process a command. Python's own SQLite reads the same file, checks it and changes a field, publishers are killed with SIGKILL, and the digests of three as-of replays are held against `tests/fixtures/bd_034_2/as_of.json` on every host.

## Budget and remaining scope

Two fields of §62.3 are not stored. A record's `kind` follows from it: it is data, a correction if it cites an earlier sequence, or the event of a recovered tail. A blob has no media type: the schema of the record that names it says how to read it. A checkpoint has room for a signature, and nobody signs one yet. Whole blobs that no record names are found and kept. BD-034.2 owns vintages, schema migration locking and fsqlite projections; of its scope the evidence from both build hosts is open. Registry qualification remains open under ADR-017. The §60.3 budget is 8–12 kLOC.

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "log_core", paths = ["src/bodies.rs", "src/cas.rs", "src/checkpoint.rs", "src/cut.rs", "src/error.rs", "src/frame.rs", "src/journal.rs", "src/mmr.rs", "src/record.rs", "src/refusal.rs", "src/repair.rs", "src/segments.rs", "src/snapshot.rs", "src/steps.rs", "src/sweep.rs", "src/taint.rs", "src/writer.rs"], forbid_imports = ["projection"] },
  { name = "projection", paths = ["src/migration.rs", "src/projection.rs", "src/registry.rs", "src/sql.rs", "src/vintage.rs"] },
]
```
