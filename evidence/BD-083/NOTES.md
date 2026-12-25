# BD-083: the signer, and that nothing depends on it

Code: `d194ea4f`. Nothing here claims a current qualification of a gate.

| Criterion | Where it is shown |
|---|---|
| `forl-signer` is a separate binary | `the_signer_has_no_library` |
| No reverse path from an agent's program, by `cargo tree` and by `check-deps` on every target | step 2 in each host's `e2e.jsonl`; `summary.json` names both programs; the test `xtask/bd_025::nothing_depends_on_the_signer` |
| A mint without the presence step writes nothing; with it, a dev key comes out | steps 3 and 4 |
| Every key and signature carries the dev class, and the algorithm is Ed25519 | step 4; `authority.jsonl` |
| Three production operations refuse 304 `custody_adr_missing`, exit 7, and name themselves | step 5; `refusal.jsonl` |
| The class `NonDurableDev` is the one that the store's append hook reads | the class is `forl_types::KeyClass`. The hook and its test `dev_key_durable_append_304` are BD-059's and do not exist yet |
| Planted: an agent's program that links the signer is found | step 2, both planted workspaces, by `check-deps` (exit 8, on all three targets) and by the scan |
| A failed presence step is 303 `presence_step_missing`, exit 7 | step 3; `mint_without_presence_fails_and_presence_missing_303` |

Records: `x86_64-unknown-linux-gnu/` and `aarch64-apple-darwin/`, each written by `scripts/e2e/bd_083_signer_custody.sh` on a host of that architecture, in a clean checkout of the commit.
The times in `authority.jsonl` are the script's own fixed times. The keys were made for the run and are gone with its temporary folder; step 6 looks for the private seed in every other file
and in all that the program said on either stream.

## Read by somebody else

The other session that works in this repository built an earlier draft of this change, probed the program and found eight holes. `CHANGELOG.md`, section 65, lists what changed for them.

It then read the mended draft `1f0301d4` without running it, and found no defect and three small points: an attestation could stay behind without its key, and half a file as well; two logs with
one name gave another exit code without a terminal; and `verify-artifact` said nothing of time. All three are mended in this commit.

It read `asked.rs`, `wire.rs`, `presence.rs`, `main.rs`, `custody.rs` and `CONTRACT.md` in full, and `keys.rs` and `sign.rs` without all of their tests. Nobody but the author has read `scan.rs`,
`tests/bd_083.rs`, the example, the end-to-end script, the rule in `check-deps`, or the mend of the last three points. So for two of its eight findings, the dependency rule and the script, there
is no second pair of eyes on the answer.

## Planted faults

`faults.txt` lists every change of one line in `crates/forl-signer/src`, each a check left out or a comparison turned, and what the tests then said. They notice 216 of 217 that compile. The one left over
changes nothing: before the first row there is nowhere to put a key.
In the first round they missed 81 of 195. The changes are of a dozen simple kinds. They show that the tests hold the code to what it does, not that this is what it should do: the eight holes
above were found by reading, after the tests had already noticed all but one planted fault.

## Not covered

- **There is no agent's program yet.** `forl-cli` and `forl-fsim-worker` do not exist. The scan reads the whole workspace for the first (`empty`: no package names the signer) and has no manifest
  to read for the second (`absent_uncreated`). What is shown today is that nobody in the workspace names the signer, and that the check finds the two planted programs that do.
- **The presence step is a stub.** It keeps out a pipe, a file and an environment variable. A program that opens a terminal of its own and types the challenge back passes, and step 4 is such a
  program. BD-222 replaces it.
- Whoever can read the key file can sign without the signer. The keys are for development, and every artifact says so.
- `cargo tree` in the scan sees the host's target and the default features. `check-deps` is the check that counts, and `CONTRACT.md` says what it does not see: the website's two workspaces,
  source files taken in by path, and another crate that signs with keys of its own.
- The signer has no clock: the caller names the times, and an artifact with a time long past can be made. Whether one is still valid, and whether its key may sign for its role, is for its
  verifiers to say (BD-081, BD-101).
