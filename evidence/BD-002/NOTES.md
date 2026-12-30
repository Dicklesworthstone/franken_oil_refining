# BD-002 evidence: the archive runbook and the two durable stores

The runbook is `docs/delivery/wk0_archive.md`, the tool `scripts/archive/forl_archive.py`, the designation the
`[designation]` table of `registries/archive_snapshots.toml`. The first part of this page is of 2026-12-29, when the owner
named the off-site store (ADR-031 A). The second is of 2026-12-01.

## 2026-12-29: two stores, each with every file

| Store | Where | Medium | Off-site |
|---|---|---|---|
| S1 | the owner's workstation, two mirrored disks | hard disk | no |
| S2 | a server that the owner rents | SSD | yes |

- **`stores` passes** on the register of this commit (`stores_check.json`, exit 0). It ran on the x86-64 build host, which
  mounts both stores with `sshfs`. The intake lies on another machine, so it reads `reachable: false` there; the check does
  not ask for more.
- **Every registered file is in each store** (`stores_hashed.txt`): 9,281 files, 9,886,053,507 bytes, of which 33 are
  restricted. Each file's BLAKE3 was computed anew from the store and equals the name it is kept under. `check_store.py` beside
  this page did it, under a declared budget, from the list of objects that `forl_archive.py` derives from the register. S2 was
  read on its own host, after each file had been dropped from that host's memory: 9.9 GB came from its disk. S1 was read over
  the mount, so its host may have answered from memory.
- **The restricted files** lie in a folder of their own in each store. No folder or file of it is open to another account;
  the same check looked at that.
- **The dry run** (`dryrun.json`, 2026-12-30, 08:27 UTC): one file of 3,172 bytes, written to each store and read back.
  Both copies carry the BLAKE3 `509c66822522272573fdaf2f47ceb04e23f0699112b6789ff5c7513f8ab031d4`.
- **A store has to prove itself.** Each holds a `.forl-store-sentinel`, whose BLAKE3 the register names. Without a match the dry
  run copies nothing: a mount that is gone leaves an empty folder, and a copy into it would read back equal from the wrong disk.
- **`scripts/archive/test_bd_002.py`: 16 cases, 0 failures** (`test_bd_002_py.txt`), with a second real disk for the case that
  needs one. `cargo test -p xtask --test bd_002` holds the live register to the default and plants seven that fall short
  (`test_bd_002.txt`, on `2e40c3d3`: 3 passed).

The owner named the workstation and the rented server. That these two are the pair that counts, and not the external drive, is
the implementer's choice, and ADR-031 says so. BD-038 reads both stores again from a second machine.

This names the stores and shows that they hold what the register lists. It does not assert G-DATA-SNAP-00: BD-289's recorded copy
run needs all ten corpora, and WK0-05 is not captured yet.

## 2026-12-01: the runbook and the tool

Written before a store was named; what it says is missing has come since. The runbook is `docs/delivery/wk0_archive.md`. The tool is `scripts/archive/forl_archive.py`,
with two new subcommands, `stores` and `dryrun`. The designation is the `[designation]` table of
`registries/archive_snapshots.toml`.

### What exists now

- **The runbook** covers fetch, capture (arm 00a), the durable copies (arm 00b), locators only, and the move when
  OPEN-DATA-03 is ruled. For the copies it states both conditions of the default: independent devices and
  different media, with one copy off-site, both operator-owned and neither on scratch.
- **The designation table.**
  - `open_data_03 = { status = "default", decide_by = "2026-12-15", adr = "" }`: the fail-closed default is in force.
  - `intake = "file:///Users/Shared/forl-archive/intake"`: the intake every WK0 capture has used.
  - `stores = []`: no counted store is designated yet. Only the owner can name the devices.

  A capture or merge rewrites the registry from its rows, and `publish_snapshots` now carries the table over
  unchanged. Before this change the rewrite would have dropped it.
- **`stores`** checks the designation. Its refusals:
  - 506 `scratch_store_designated` when the intake or a store lies under `$BIG_SCRATCH`, `$BUILD_SSD` or a temporary
    directory;
  - 506 `store_designation_insufficient` for fewer than two stores, a shared `device_id`, a single medium, no
    off-site store, a store not owned by the operator, or two mounted stores on one filesystem;
  - 902 `registry_load_rejected` for a missing or malformed table;
  - 505 `digest_mismatch` (exit 8) when a mounted store's optional sentinel file does not match.

  Every 506 and 902 refusal exits 5, and both 506 subcases carry `SupplyInput { field: store_locator }`. The
  one-filesystem rule compares `st_dev`, so two folders on one disk are refused whatever their labels say.
- **`dryrun`** declares its budget (919 otherwise) and refuses before copying unless the designation passes and every
  store is mounted. It then writes one small file to `<store>/forl-dryrun/<blake3>` by exclusive create, reads it
  back and re-hashes it. An existing copy is re-hashed, never overwritten.

### Checks run

- **`stores` on the live registry** (that day's `stores_check.json`, which today's has replaced; output
  `blake3:9dd854f0e87b0f93ca007f1246f3404aade8f19fbc7e043504b61466d11af4de`). It refuses with 506
  `store_designation_insufficient`, exit 5: "0 counted store(s) designated; at least two independent stores are
  needed". This is the honest current state, not a pass.
- **`scripts/archive/test_bd_002.py`: 15 cases, 0 failures** (Python 3.15.0, b3sum 1.8.7, on the dispatcher). The
  cases run the real tool in subprocesses; nothing is mocked.
  - The positive case copies to two real filesystems: the repository's disk and an external disk named in
    `FORL_TEST_SECOND_FS`. Both copies re-hash equal, a rerun reports both as `present`, and a planted wrong copy is
    refused with 505 and left byte-for-byte unchanged.
  - Without `FORL_TEST_SECOND_FS` that one case is skipped and says why. The other 14 need no second disk.
- **Archive regression after the registry-writer change: 151 cases in the BD-003 to BD-012 suites, 0 failures.** The
  suites are `test_bd_003` (23), `004` (17), `005` (10), `006` (16), `007` (19), `008_2` (17), `009` (6), `010` (13),
  `011` (14) and `012` (16).
- **Capture beads never wait on BD-002.** None of the 12 capture beads (BD-003 to BD-012, with BD-008.1 and BD-008.2)
  has a dependency edge to BD-002. The only dependents are BD-289 and BD-032.

### Not done, and why BD-002 stays open

- **The dry run on the designated stores.** It needs two operator-owned stores, independent and on different media,
  with one off-site, mounted on one machine. None exists in the registry, and only the owner can name the devices. The
  test's two-filesystem run exercises the code; it is not the bead's dry run.
- **The OPEN-DATA-03 ruling,** due by 2026-12-15. Until it comes, the default governs.
- **forl-registry's typed parse.** The plan's raise site for 902 is forl-registry (BD-032), and for the 506 store
  checks it is xtask's archive verifier (BD-038). As with the rest of the WK0 archive tooling, these day-one checks
  live in the standalone Python tool. The bead's `cargo test -p xtask --test bd_002` re-run comes when forl-registry
  can load this registry.

To close: the owner designates the two stores, or rules otherwise. Then `stores` passes, `dryrun` on one small file
passes with both copies equal, and its output (`evidence/BD-002/dryrun.json`) and digest are committed.
