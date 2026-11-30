# BD-014 evidence: the WK0 forecast-ledger skeleton (IW-18; §10.2, §52.4, §52.7; OPEN-DEL-01, OPEN-RET-04)

The skeleton was run end to end on 2026-11-30 (UTC 08:48) by `scripts/e2e/bd_014_ledger_skeleton.sh`. It ran
against two real time-stamping authorities, with no mocks, and exited 0.

## What exists now

| Path | What it is |
|---|---|
| `forecasts/wk0/format.json` | The WK0 ledger's format, declared before any registration (08:48:38 UTC). It fixes the body schema `forl.forecast.v1`, the canonical encoding (sorted-key UTF-8 JSON, decimals as strings), `id = BLAKE3("forl.forecast.commitment.v1" ‖ body)`, the genesis, the SHA-256 imprint algorithm, the two TSAs with archived anchors, the pinned oracle and the counting rule. The ledger has no registrations; BD-015 makes them. |
| `forecasts/wk0/tsa/{digicert,freetsa}/anchor.pem` | The archived trust anchors. |
| `scripts/forecast/forl_forecast.py` | The ledger tool. `check` is the named `forecast skeleton receipt verifier`. |
| `scripts/forecast/tsp_verify.py` | The independent RFC 3161 verifier: a stdlib DER and CMS parser with RSA PKCS #1 v1.5 and ECDSA P-256/384/521. It shares no code with OpenSSL. |
| `evidence/BD-014/sample_ledger/` | The e2e's sample ledger, which has its own genesis. It holds two registrations of `tests/fixtures/bd_014/sample_draft.json`, their tokens, chains, requests, commit index, envelopes and event log. |
| `evidence/BD-014/forecast.jsonl` | The `forecast` profile: one line per registration. |
| `evidence/BD-014/check_output.json` | The check's output: exit 0, no problems. |
| `tests/fixtures/bd_014/real/` | Registration 1's real tokens, chains and anchors, plus planted variants with their recorded outcomes. |

## Decisions taken as defaults (DESIGN, for the owner)

- **OPEN-RET-04, the two TSAs:**
  - DigiCert: `http://timestamp.digicert.com`, anchor DigiCert Trusted Root G4, RSA.
  - FreeTSA: `https://freetsa.org/tsr`, anchor Free TSA Root CA, with an ECDSA P-384 signer.
  - These are the pair mining's `forecasts/fy2026/` used, which plan §52.4 cites. They have different operators and
    different trust roots.
  - The DigiCert anchor fetched from `cacerts.digicert.com` is byte-identical to the macOS system root. FreeTSA's
    root has no second source and is recorded from `freetsa.org/files/cacert.pem`.
  - If the owner rules otherwise, a new format declares the new set before any registration that uses it.
- **Accuracy:**
  - Neither TSA's tokens carry an accuracy field, and neither policy text is archived here.
  - The declared fallback is a conservative 60 s per TSA, recorded on every receipt with its source.
  - A larger bound only moves the proven commit time later; it never back-dates.
  - The owner may replace it with each TSA's stated policy accuracy.
- **The pinned oracle** is `OpenSSL 4.1.0 23 Oct 2026`. Any other build is refused (`oracle_version_mismatch`, exit
  2).
- **The counting rule** follows the bead. A receipt counts only when both verifiers verify it. TSAs are independent
  only when they differ in id, operator and anchor.
- **`timestamp_policy` labels:** `TwoIndependentTsa`, `SingleTsaPlusGit`, and `Insufficient` for no verified receipt,
  or one receipt without a public commit.
- **A public commit hash** must be reachable from `origin/main` and must hold the body and its tokens byte for byte.
  The commit time is never read.

## The e2e run

| Seq | Registration | Receipts | Commit | Policy | Counted | Lead | Proven commit time |
|---|---|---|---|---|---|---|---|
| 1 | `blake3:3e4f284c…f2a3` | DigiCert and FreeTSA, both genTime 08:48:39Z | `cc1fd02` | TwoIndependentTsa | yes | Forecast | 08:49:39Z (genTime + 60 s) |
| 2 | `blake3:424e7b78…6ca8` | DigiCert only (one token withheld, step 7) | `29f1c72` | SingleTsaPlusGit | no | Forecast | 08:49:42Z |

The other steps:
- Step 8 verified registration 1's tokens against a copy with one flipped byte, and both verifiers refused: "message
  imprint does not match the committed bytes".
- Step 9's check re-verified the chain from genesis, every receipt with both verifiers (they agree on all three
  real tokens) and both envelopes.

These records are a skeleton sample. Their segment is `bd-014-sample`, and they are never in `forecasts/wk0`, so they
count toward nothing.

## Findings

1. **OpenSSL ignores the SignerInfo `signatureAlgorithm`.** OpenSSL 4.1.0 `ts -verify` accepts a real token whose
   SignerInfo signature-algorithm OID has been replaced:
   - for the EC token (FreeTSA), by the unassigned `1.2.840.10045.4.3.9`;
   - for the RSA token (DigiCert), by `id-pSpecified` (`1.2.840.113549.1.1.9`), which names no signature
     algorithm.

   It verifies with the signer key's own algorithm. The independent verifier refuses both as unsupported. Because a
   receipt counts only when both verify, such a token never counts, and the check reports `verifier_disagreement`
   (exit 8).

   For BD-049 (the M0 Rust verifier): agree with the oracle on every real token, as here, and keep this strictness.
   `tests/fixtures/bd_014/real/manifest.json` records each planted variant's outcome under both verifiers.
2. **The other planted variants fail with both verifiers:** a truncated CMS ("unparseable") and one flipped bit in
   the signature ("CMS signature does not verify").
3. **An absolute local path reached two envelopes.**
   - OpenSSL's warning text, stored as each receipt's `oracle_detail`, named the chain file by absolute path. That
     path contains the operator's account name.
   - The e2e's own commit `29f1c72` pushed registration 1's envelope before the usual pre-commit scan, and
     registration 2's envelope carries the same string.
   - Envelopes are write-once, so both stay as written.
   - The fix: the oracle now runs from the ledger root with relative paths, and any absolute prefix is cut. A test
     asserts that no ledger file or report holds an absolute local path. The report was regenerated scrubbed.
   - Removing the string from public history needs the owner's approval for a history rewrite.

## Tests

`scripts/forecast/test_bd_014.py` has 27 cases. Twenty-three are ledger cases against real local OpenSSL TSAs, for
RSA, P-384, P-256, a twin sharing a root, one with a stated 60 s accuracy and one whose certificate expires seconds
after issuance. They commit to a real git origin. Four cases use the real tokens. They cover:
- the happy path and counting;
- a flipped byte, a wrong chain, and unverifiable CMS;
- the differential, including the planted disagreement;
- the imprint algorithm (declared, recorded, changed with and without a record);
- one token plus a commit; two tokens without a commit; an unpushed commit; same-root TSAs;
- cutoff equality (510); a post-start receipt making a Nowcast without touching the body; a failed receipt;
- contract and representation refusals (213);
- the chain (removed, reordered, altered); no edit path; canonical-encoding properties;
- the role-only author and personal-data refusals; the schema and ledger-assigned fields;
- a missing anchor (506); a certificate that expires after issuance (verified at genTime);
- an undeclared budget (919); an unpinned oracle.

## Digests

| Object | Digest |
|---|---|
| `check_output.json` (exit 0) | `blake3:d7211ebb8bc17a6017a6801ebef80202795d0cd6ba512fddd79597dda346c387` |
| `forecast.jsonl` (2 lines) | `blake3:5cd7102e279aaa75701e52ae91eb74f019e523168034bea0d63175141a553c94` |
| `forecasts/wk0/format.json` | `blake3:3205f82c35bbce777cb75e1be4a23e8ede309805fbf63630fd1ab4f8172138d1` |
| `sample_ledger/format.json` | `blake3:b8c5b0b8d5f6ef1b87d924ae649c2a95c8000b195868f997bfe0e1c6fd4409c2` |
| `tests/fixtures/bd_014/real/manifest.json` | `blake3:95b81e4e6e7e699241011e4443162d63e3f0eb08b5342cf8a00e406384858f10` |
| WK0 genesis | `blake3:f13fa1fcf74f9489f43657c41fd175bfabaf1e0c09bdcf7a42ccea03a02ec87f` |
