# WK0 archive runbook

Bead BD-002 (plan §49.7, §69; OPEN-DATA-03, alias OPEN-DEL-02). This runbook covers how the ten WK0 corpora are
fetched, captured and copied to durable storage. Only locators are committed.

The tool is `scripts/archive/forl_archive.py` (Python 3.11+, standard library only, plus the `b3sum` CLI for BLAKE3).
Corpus-specific capturers in `scripts/archive/` (ICR, GHGRP, TRI, NEI, CSB, CESER, CEC, Canada, EIA Atlas) use the
same intake, registry and checks.

## 1. Fetch

For every object, record the URL, the UTC time, the HTTP status, the byte count and the BLAKE3 digest: the
`FetchReceipt` fields of §49.4. The capture writes one JSONL event per object to `evidence/<bead>/capture.jsonl`.

A dead URL is logged as `SOURCE_GONE` together with the mirror that was tried. Nothing is substituted or fabricated
in its place.

## 2. Capture (G-DATA-SNAP-00 arm 00a)

The capture writes content-addressed files to the archive intake (`intake/blake3/<aa>/<digest>`). It also writes the
corpus's row in `registries/archive_snapshots.toml`, with its files, parts, manifest and status. The intake is the
`[designation].intake` locator, and every row repeats it in its own `intake` field.

- **The manifest.** The list itself is written to `intake/manifests/`. Its digest is the BLAKE3 over the canonical file list, which has one line per object sorted by path, then digest:
  `<blake3>  <byte_len>  <part>  <path>`.
- **Row rules.** There is one row per WK0 number, and each source or sub-manifest is a `part`. A row is `Captured`
  only when every part is `Captured`. A second row for the same WK0 number, a file whose `part` is not listed, or a
  status that disagrees with the parts refuses with 902 `registry_load_rejected` (exit 5).
- **The check.** `forl_archive.py check --snapshot-id WK0-NN --intake <path> --registry registries/archive_snapshots.toml`
  re-derives the count, recomputes the manifest and re-hashes every object.
- **Scratch storage.** The intake is never on scratch storage, meaning `$BIG_SCRATCH`, `$BUILD_SSD` or a temporary
  directory. The capture refuses such an intake before it does any work.
- **No waiting.** Capture never waits on the OPEN-DATA-03 ruling (lead ruling FU-20).

## 3. Durable copies (arm 00b)

Two counted durable stores hold a copy of every snapshot. Under the OPEN-DATA-03 fail-closed default, the two stores
must meet all of these conditions:

- they are **independent devices**;
- they are on **different media**;
- **one is off-site**;
- both are **operator-owned**;
- **neither is on scratch storage**.

All five conditions are required.

The stores are listed in the registry's `[designation].stores`, one inline table per store:

| Field | Meaning |
|---|---|
| `store_id` | A short unique name, such as `S1`. |
| `locator` | `file://` plus the store's absolute mount path. A store that is reached over the network is mounted first. |
| `device_id` | The operator's label for the physical device, such as a serial number. Two stores never share one. |
| `media` | `hdd`, `ssd`, `tape`, `optical` or `cloud-object`, for example. Compared case-insensitively. |
| `offsite` | `true` for the copy kept away from the site. |
| `owner_role` | `operator`. |
| `sentinel_blake3` | Optional for `stores`, needed for the dry run. The BLAKE3 of a file `.forl-store-sentinel` at the store's root. Whenever the store is mounted, the check proves the mounted path is the designated device. |

```toml
stores = [
  { store_id = "S1", locator = "file:///<mount-of-store-1>/forl-archive", device_id = "<serial-1>", media = "hdd", offsite = false, owner_role = "operator" },
  { store_id = "S2", locator = "file:///<mount-of-store-2>/forl-archive", device_id = "<serial-2>", media = "ssd", offsite = true, owner_role = "operator" },
]
```

### Check the designation

```bash
python3 scripts/archive/forl_archive.py stores --registry registries/archive_snapshots.toml --output <report.json>
```

It exits 0 when the designation passes. Otherwise it refuses with one of these codes:

| Code | Raised when | Exit |
|---|---|---|
| 506 `scratch_store_designated` | The intake or a store lies under `$BIG_SCRATCH`, `$BUILD_SSD` or a temporary directory. | 5 |
| 506 `store_designation_insufficient` | Fewer than two stores; two stores with one `device_id`; every store on one medium; no off-site store; a store that is not operator-owned; or two mounted stores on one filesystem, whatever their labels say. | 5 |
| 902 `registry_load_rejected` | The table is missing or malformed. | 5 |
| 505 `digest_mismatch` | A mounted store's sentinel does not match. | 8 |

Both 506 subcases carry the fix `SupplyInput { field: store_locator }`. The report lists every problem it found, not
only the first.

### Dry run

The dry run copies one small file into each counted store, reads it back and re-hashes it:

```bash
python3 scripts/archive/forl_archive.py dryrun --registry registries/archive_snapshots.toml \
  --file <small-file> --output evidence/BD-002/dryrun.json --cores 1 --mem-gb 0.1 --wall-min 5
```

- **Before copying.** Every store must be mounted, the off-site one included, and the designation must pass `stores`.
  An unmounted store refuses with 506 `store_unreachable`.
- **The marker.** So does a store without its `.forl-store-sentinel`. When a mount is gone its empty folder stays, and a copy
  into that folder would read back equal from the wrong disk.
- **The copy.** Each copy goes to `<store>/forl-dryrun/<blake3>` by exclusive create. An existing copy is re-hashed and
  never overwritten. A copy that differs refuses with 505 `digest_mismatch` (exit 8).
- **Budget.** The job declares its cores, memory and wall time. Without them it refuses with 919
  `job_budget_undeclared` (exit 2).

### Copy and re-hash (BD-289)

Once the designation passes `stores` and the dry run, with both stores mounted:

```bash
FORL_MACHINE_ID_SOURCE=macos-platform-uuid FORL_JOB_CORES=4 FORL_JOB_MEM_GB=2 FORL_JOB_WALL_MIN=240 \
  scripts/e2e/bd_289_durable_copies.sh
```

The script runs the planted and honest controls (`scripts/archive/test_bd_289.py`), then
`forl_archive.py copy` on the real register:

- **Order.** Rows are copied in §49.7 capture order: EP 724 first, then CSB, CEC, GHGRP, HIFLD, ICR, TRI, NEI,
  CESER, StatCan and the assays.
- **Before any copy.**
  - A second row for one WK0 number refuses with 902.
  - The designation must pass, and every store must be mounted.
  - Each row's intake is re-hashed against its committed manifest. A row that differs refuses with 505 and is
    routed to its capture bead. Bytes are never repaired here.
- **The copy.** Each object is written to `<store>/.staging/`, fsynced and verified, then published under
  `<store>/blake3/<aa>/<digest>` without replacing any existing name. An existing object with other bytes refuses
  with 505 and is never overwritten. An interrupted run leaves only staging files: they are never counted, the
  rerun copies afresh, and the receipt lists them so the operator can remove them.
- **Quarantine.** `tu` rows and parts (`quarantine = true`: WK0-08, WK0-02's FOIA part and WK0-09's ASY-12) go
  under `<store>/quarantine/`, mode 0700, with files mode 0400. A store that cannot hold that boundary refuses
  them with 506 `store_designation_insufficient`. That includes a symbolic link, another identity's ownership, a
  filesystem without modes, an access-control list, or a volume mounted with ownership ignored. **On macOS an
  external drive is mounted with "Ignore ownership on this volume" on by default.** Turn it off in the drive's Get
  Info panel, or the quarantine rows are refused on that store.
- **The re-hash.** Each copy is re-hashed from the store, never from the intake: every file's BLAKE3 and length,
  each part's manifest, the row manifest and the file count.
- **Recording.** Only a store whose copy re-hashes equal is appended to the row's `stores`. No other field of the
  register changes, and the script checks that independently.
- **Evidence.**
  - `evidence/BD-289/copies.jsonl` gets one line per row and store.
  - `evidence/BD-289/receipt_<store>.json` is written for each store, with the copy machine's identity digest
    that BD-038 compares with its own.
  - Their BLAKE3 digests are appended to `evidence/BD-289/digests.txt`.

`forl_archive.py copy --rehash-only` re-hashes the stores each row already names without copying, for example
after a store comes back from off-site.

### Who copies and verifies

- **BD-289** copies every snapshot into both stores and re-hashes it, filling each row's `stores`.
- **BD-038** (`xtask archive verify`) re-hashes both stores from a second machine.
- **BD-013** records arm 00b.

## 4. Locators only

The repository keeps URLs, UTC times, BLAKE3 digests and locators. Archived bytes never go into git. The store
locators are data that the operator writes into the registry. They are never hardcoded in code or bead text.

## 5. When OPEN-DATA-03 is ruled

The day to decide was 2026-12-15. The default still governs: `open_data_03 = { status = "default", decide_by =
"2026-12-15", adr = "" }`. ADR-031 A names stores that meet it. The fail-closed default above governs, and the plan records that a default governs, not a
decision.

A ruling changes only which stores are used:

1. Set `status = "ruled"` and `adr` to the ruling's ADR.
2. Replace `stores` with the stores the ruling names.
3. Run `stores` and the dry run.
4. BD-289 copies the snapshots into the new stores and re-hashes them.
5. The M0 report records the move.

## Status on 2026-12-29

- **Intake.** `file:///Users/Shared/forl-archive/intake` is designated. It is operator-owned, it is not scratch
  storage, and every WK0 capture so far wrote to it. Restricted files lie beside it, in a folder of their own.
- **Stores.** Two are designated (ADR-031 A) and meet the default: S1 on hard disks in the owner's workstation, and S2
  on an SSD in a server that the owner rents, which is the off-site one. Their locators are the paths at which the x86-64
  build host mounts them with `sshfs`.
- **The checks.** The designation is sound: `stores` passes wherever the two are not mounted. On the build host it still
  refuses, and so does the dry run, because the disks of S1 had no room for its marker on that day.
- **What they hold.** Every file that the register lists: 9,281 files, 33 of them restricted. Each was hashed in each
  store and carries its own BLAKE3 as its name (`evidence/BD-002/stores_hashed.txt`).
- **What is missing.** BD-289's recorded copy run needs all ten corpora, and WK0-05 is not captured yet. BD-038 then
  hashes both stores again from a second machine.
