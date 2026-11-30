#!/usr/bin/env python3
"""Make tests/fixtures/bd_014/real/ from the live e2e run's first sample registration (BD-014).

Copies the committed body, both real tokens (DigiCert, FreeTSA) with their requests, the chains archived at issuance
and the trust anchors. Derives planted variants from each real token:
  - sigoid:    the SignerInfo signature-algorithm OID's last byte set to 0x09 (no signature algorithm);
  - truncated: the first two thirds of the response;
  - badsig:    one bit flipped in the last byte of the CMS signature value.
Each variant's outcome under both verifiers is recorded in manifest.json. The independent verifier must refuse every
one, and the receipt never counts. Where the pinned OpenSSL accepts a variant (it ignores the SignerInfo
signatureAlgorithm for an EC key), the manifest records that, and the check reports it as a disagreement.

Usage: make_real_fixture.py LEDGER_DIR REGISTRATION_ID OUT_DIR   (refuses if OUT_DIR exists; fixtures are never
overwritten)
"""
import json
import os
import shutil
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "..", "scripts", "forecast"))
import forl_forecast as fl  # noqa: E402
import tsp_verify as tv  # noqa: E402


def main(ledger, rid, out):
    if os.path.exists(out):
        print(json.dumps({"refused": True, "name": "fixture_exists", "path": out}))
        return 2
    L = fl.Ledger(ledger)
    os.makedirs(out)
    body = fl.read_bytes(L.body_path(rid))
    with open(os.path.join(out, "body.json"), "wb") as fh:
        fh.write(body)
    m = {"source": os.path.relpath(L.root), "registration_id": rid, "body": "body.json", "tsas": {}, "planted": []}
    d = L.receipt_dir(rid)
    for tsa in sorted(f[:-4] for f in os.listdir(d) if f.endswith(".tsr")):
        names = {"token": f"{tsa}.tsr", "request": f"{tsa}.tsq", "chain": f"{tsa}.chain.pem", "anchor": f"{tsa}.anchor.pem"}
        for key, src in (("token", f"{tsa}.tsr"), ("request", f"{tsa}.tsq"), ("chain", f"{tsa}.chain.pem")):
            shutil.copyfile(os.path.join(d, src), os.path.join(out, names[key]))
        shutil.copyfile(L.p(L.tsa(tsa)["anchor"]), os.path.join(out, names["anchor"]))
        m["tsas"][tsa] = names
        with open(os.path.join(out, names["token"]), "rb") as fh:
            good = fh.read()
        alg = tv.der_oid(tv.Token(good).sig_alg)
        i = good.rfind(alg)
        sigoid = bytearray(good)
        sigoid[i + len(alg) - 1] = 0x09
        badsig = bytearray(good)
        badsig[-1] ^= 0x01
        for kind, data, expect in (("sigoid", bytes(sigoid), "unsupported"),
                                   ("truncated", good[:len(good) * 2 // 3], "unparseable"),
                                   ("badsig", bytes(badsig), "signature does not verify")):
            name = f"{tsa}.planted-{kind}.tsr"
            p = os.path.join(out, name)
            with open(p, "wb") as fh:
                fh.write(data)
            chain = tv.pem_certs(open(os.path.join(out, names["chain"])).read())
            anchors = tv.pem_certs(open(os.path.join(out, names["anchor"])).read())
            r = tv.verify(data, body, anchors, chain)
            at = r.get("gen_time_epoch") or tv.Token(good).gen_time
            o = fl.oracle_verify(p, os.path.join(out, "body.json"), os.path.join(out, names["anchor"]),
                                 os.path.join(out, names["chain"]), int(float(at)))
            if r["verified"] or expect not in r["reason"]:
                print(json.dumps({"error": "a planted variant did not fail as designed", "file": name, "verifier": r}))
                return 8
            m["planted"].append({"file": name, "tsa": tsa, "kind": kind, "expect": expect, "verifier_reason": r["reason"],
                                 "oracle": o["verified"], "oracle_detail": o["detail"]})
    m["files"] = {f: fl.b3(fl.read_bytes(os.path.join(out, f))) for f in sorted(os.listdir(out))}
    m["oracle_version"] = fl.openssl_version()
    with open(os.path.join(out, "manifest.json"), "w") as fh:
        fh.write(json.dumps(m, indent=2, sort_keys=True) + "\n")
    print(json.dumps({"fixture": out, "tsas": sorted(m["tsas"]), "planted": [(p["file"], p["oracle"]) for p in m["planted"]]}))
    return 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:4]))
