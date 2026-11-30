# `forl-store`

## Provisional content-addressed storage

`BlobStore::open` receives an existing durable parent directory. It creates the CAS directory when needed and syncs its parent. The filesystem must support hard links, atomic link creation and directory fsync. Each successful `put(bytes)` returns a `CasRef` containing the domain-separated BLAKE3 digest and byte length. `read(reference)` returns the verified body. Reads and writes currently operate on in-memory bodies.

A writer creates a private temporary file, writes and fsyncs the bytes, publishes the complete inode under the digest name, removes the temporary name and syncs the directory before returning. Atomic no-replace publication supports concurrent writers. An existing digest name is verified against the input bytes and synced before reuse. A failed or interrupted publication can leave an unreferenced file. A retry verifies existing content before acknowledgement.

A content or length mismatch raises 505. An unreadable or missing referenced blob raises 506 and names its digest. Other I/O failures retain the path and underlying error. Host identity, process ID and temporary names do not enter the C0 digest.

## Remaining storage work

This is the CAS publication and verification slice of BD-034.1. The hash-chained writer, recovery records, reachability scan, checkpoints, migration lock, verified backups and fsqlite projection remain open. The §60.3 layer is S1 with an 8–12 kLOC budget. Durable schema qualification follows ADR-017.
