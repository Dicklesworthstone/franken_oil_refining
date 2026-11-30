# BD-014 fixtures

`scripts/forecast/test_bd_014.py` uses these files. The `Ledger` tests make everything else they need at run time:
- a local PKI;
- real `openssl ts -reply` responders behind an HTTP server;
- a git repository with a bare `origin`.

| File | What it is |
|---|---|
| `sample_draft.json` | A registration draft with every field except those the ledger assigns (`recorded`, `chain_prev`, `imprint_alg`, `schema`, `axis`, `calibration`). It forecasts U.S. weekly refinery utilization (`SRC:EIA-03`, the WPSR for the week ending 2027-01-08) as quantiles, with a full scoring contract and a persistence baseline. Its author is a role (`Agent`, `bd-014-e2e`). Its segment marks it as a skeleton sample: it is never registered in `forecasts/wk0` and is not a BD-015 forecast. The e2e registers it twice in the sample ledger. |
| `make_real_fixture.py` | Builds `real/` from the e2e's first sample registration. It refuses if `real/` exists, so fixtures are never overwritten. |
| `real/` | The committed body, the real DigiCert and FreeTSA tokens with their requests, the chains archived at issuance, the trust anchors, and planted variants of each token. `manifest.json` lists every file's BLAKE3 and each planted variant's outcome under both verifiers. |

## The planted variants in `real/`

| Variant | What changes | Independent verifier | Pinned OpenSSL |
|---|---|---|---|
| `sigoid` | The SignerInfo signature-algorithm OID's last byte becomes 0x09. That is the unassigned `1.2.840.10045.4.3.9` for the EC token, and `id-pSpecified` for the RSA token; neither names a signature algorithm | refuses: unsupported | accepts both, because OpenSSL 4.1.0 ignores this field and verifies with the signer key's own algorithm (recorded in the manifest) |
| `truncated` | Only the first two thirds of the response | refuses: unparseable | refuses |
| `badsig` | One bit of the CMS signature value is flipped | refuses: the signature does not verify | refuses |

A receipt counts only when both verifiers verify it, so no planted variant ever counts. When they disagree, the
check reports `verifier_disagreement` and exits 8.
