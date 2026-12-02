# `forl-store`

## Charter

The provisional §62.3 journal accepts a typed schema identifier, time stamp, rights label, optional correction sequence and body bytes. The caller supplies an existing durable local directory on a filesystem supporting file locks, hard links and directory fsync. The store holds an exclusive OS lock on the segment until the handle is dropped.

## API

`Journal::create` creates a new journal. `Journal::open` requires an existing segment and verifies the chain from genesis. `append` checks the expected head and returns the next sequence and digest after log fsync. It stores up to 4 KiB inline. Larger bodies go to a domain-separated BLAKE3 CAS. Publication uses a synced temporary file, an atomic no-replace hard link to the digest name and a directory fsync. A failed log write or fsync requires reopening to resolve its outcome. Corrections append new records citing an earlier sequence.

`read` checks frame integrity against the indexed digest and verifies any referenced blob. CAS byte and length mismatches return 505. Absent or unreadable blobs return 506 with the expected digest. A stale head returns 502. Recovery refuses complete corrupt frames with 505 and preserves the observed bytes. It truncates a partial final frame and appends a hash-chained recovery record with the discarded length. A synced repair intent makes the event recoverable even if the process stops during truncation. An interrupted CAS put can leave an unreferenced temporary file or blob.

`Journal::project_as_of` rebuilds a caller-owned projection up to a retained sequence and digest. It delivers data events in sequence order only when both the availability and recording cutoffs include them. It verifies each visited frame and resolves visible CAS bodies before delivering their bytes. A projector receives the schema, rights label, temporal stamp and correction target to apply its own domain rules. Time-axis and world mismatches retain the typed 109 refusal.

## Invariants

Record identities derive exclusively from the canonical fields, sequence and previous digest. The writer never samples wall time or host identity to derive a record digest. The caller-supplied stamp is recorded. The provisional single-segment framing bounds encoded record metadata and inline payload together at 8 MiB. Blob reads and puts operate on in-memory byte slices.

`StoreError::to_refusal` and `CasError::to_refusal` expose catalogue-backed outcomes
with the registered code, subcase, exit, remedy and original diagnostics. Relayed
type errors retain `forl-types` as their raise site. Store-local corruption keeps
`mid_log_corruption` and its no-truncation remedy; missing inputs, mismatched bodies
and stale anchors remain distinct. An unclassified operating-system write failure,
invalid local argument or indeterminate append returns `Ok(None)`, leaving the
original error for the caller to handle. This is never a success or retry decision.
Inconsistent carried type-error metadata returns an adapter error.

`Journal::verify_snapshot` opens an offline segment read-only under a shared lock, checks the full sequence and hash chain against a caller-retained anchor and verifies the bytes of every referenced CAS body. Verification preserves partial tails for inspection. A valid chain with a different head returns 502.

`Journal::backup_to` copies the locked live segment and its reachable CAS bodies into an existing durable directory and returns the verified head. Retain that anchor independently. `Journal::restore_verified` opens an offline backup read-only and publishes a writable copy in a separate directory. Both operations verify the copied chain and destination CAS bytes before publishing the segment. They refuse to replace an existing segment. An interruption before publication can leave staging bytes and durable CAS objects, and a retry can reuse the directory. After a publication error, verify any visible segment against the expected anchor before treating it as a completed copy.

## Consistent cuts of coupled journals

`Journal::append_coupled` stores a logical log ID, an operation digest, an event role, and the original payload schema and bytes under a versioned envelope. Each effect names three exact records, one each for authorization, reservation and token spend. The ordinary append path supplies the hash chain, CAS publication and durable acknowledgement.

`ConsistentCutWitness::capture` accepts the caller's named journal handles and retained heads. It verifies each prefix and its reachable bodies, checks the log identity in every data record, and matches each dependency by log, sequence, digest, operation and role. Unknown data schemas refuse because the verifier cannot classify their effects. Tail recovery records are recognized. Missing, misbound or out-of-prefix evidence returns 502. The sorted heads commit to the validated dependency edges through the journal chains. `encode` emits a transportable witness, and `verify` compares it with an independently specified set of named prefixes after recomputing closure. Subsequent appends leave a retained prefix verifiable.

The caller owns the intended set of participating logs, the shared operation identity, and the meaning of the payload. This proves recorded causal closure. Authorization policy evaluation, token uniqueness, dispatch and external acknowledgements belong to their producers (§44.11). This provisional event schema covers effects that require token spend.

## Registry file loading (BD-034.2, partial)

`load_registry::<S>(dir, installed)` reads `<dir>/<name>.toml` and returns forl-registry's typed rows, with the path read and the plain BLAKE3 of the bytes parsed. `load_named` does the same by name and returns the row count, and `load_all` covers every registry forl-registry has a schema for. `installed_phase(dir)` reads `current` from `milestones.toml` through the same loader. forl-registry stays bytes-in (S0). This module is the S1 file side of §60.2's split. The crate re-exports `Milestone`, the source catalogue's schema (`Sources`, `SourcesRows`, `SourceRecord`) and, in the module `archive_rows`, the WK0 archive register's (`ArchiveSnapshots` and its row types), and in `source_tokens`, the catalogue parser's token lists and `obligation_id_ok`, so forl-src, whose §60.3 dependencies are `types` and `store` only, loads `sources.toml` and `archive_snapshots.toml` through this loader without its own edge to forl-registry (BD-035).

A registry whose phase is not installed is `RegistryLoad::NotInstalled`, decided before its file is opened, with no rows. A missing or unreadable file of an installed registry is 506 `input_missing_or_unreadable`, raised by `forl-store`. A parser rejection relays forl-registry's 902 `registry_load_rejected` (exit 5) unchanged, with `forl-registry` as the raise site. Its text names the registry's canonical file, the row and the lint id, which are the same ones `xtask lint registries` reports for those bytes. The error's `Display` adds the file actually read. Tests: `cargo test -p forl-store --test bd_034_2_registry`, run against the live `registries/` and `tests/fixtures/bd_034_2/`.

## Budget and remaining scope

This is a partial BD-034.1 delivery. Segment rotation, checkpoints and MMR proofs, orphan collection and runtime-region admission remain open. BD-034.2 owns vintages, schema migration locking and fsqlite projections; of its scope only registry file loading is delivered. Registry qualification remains open under ADR-017. The §60.3 budget is 8–12 kLOC.
