#!/usr/bin/env python3
"""Hold forl-ingest's time-stamp verifier to `openssl ts -verify` and to `tsp_verify.py` (BD-049).

Usage: compare_time_stamp_verifiers.py TIME_STAMPS OUT [CHANGED]

TIME_STAMPS is the built example of forl-ingest, OUT a new folder, CHANGED how many changed tokens to try (default 400).

Every token in `forecasts/wk0` has to hold for all three, at the same time. Then come tokens with one changed byte, with a
piece cut out, twice in or over another body, the same ones on each run. Whatever the Rust verifier accepts, the other
two have to accept too, with the same time. It may refuse what they accept, because it knows fewer forms; each such
case is counted by its reason. FORL_OPENSSL names another openssl. Exit: 0 if that holds, 8 if not.
"""
import collections
import json
import os
import pathlib
import random
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from decimal import Decimal

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import tsp_verify as tv  # noqa: E402

WEEK0 = HERE.parents[1] / "forecasts/wk0"


def changed(token, rng):
    """One change that a careless reader might not see."""
    at = rng.randrange(len(token))
    kind = rng.choice(("bit", "bit", "bit", "byte", "cut", "twice", "swap"))
    if kind == "bit":
        return token[:at] + bytes([token[at] ^ 1 << rng.randrange(8)]) + token[at + 1:]
    if kind == "byte":
        return token[:at] + bytes([rng.randrange(256)]) + token[at + 1:]
    end = min(len(token), at + rng.randrange(1, 40))
    if kind == "cut":
        return token[:at] + token[end:]
    if kind == "twice":
        return token[:end] + token[at:]
    return token[:at] + token[at:end][::-1] + token[end:]


def main():
    if len(sys.argv) not in (3, 4):
        sys.exit(__doc__)
    tool, out = pathlib.Path(sys.argv[1]).resolve(), pathlib.Path(sys.argv[2])
    many = int(sys.argv[3]) if len(sys.argv) == 4 else 400
    out.mkdir(parents=True)
    authorities = {}
    for tsa in json.loads((WEEK0 / "format.json").read_text())["tsas"]:
        anchor = WEEK0 / tsa["anchor"]
        authorities[tsa["id"]] = (tsa["anchor_spki_sha256"], anchor, tv.pem_certs(anchor.read_text()))

    cases = []  # name of the authority, body, token
    for line in (WEEK0 / "ledger.jsonl").read_text().splitlines():
        ident = json.loads(line)["id"].removeprefix("blake3:")
        body = WEEK0 / "registrations" / f"{ident}.json"
        for name in sorted(authorities):
            cases.append((name, body, WEEK0 / "receipts" / ident / f"{name}.tsr"))
    real, rng = len(cases), random.Random(3161)
    for number in range(many):
        name, body, token = cases[rng.randrange(real)]
        if number % 20 == 0:
            other = rng.choice([c for c in cases[:real] if c[1] != body and c[0] == name])
            cases.append((name, other[1], token))
            continue
        path = out / f"{number:05}.tsr"
        path.write_bytes(changed(token.read_bytes(), rng))
        cases.append((name, body, path))

    listed = out / "list.tsv"
    listed.write_text("".join(f"{authorities[name][0]}\t{body}\t{token}\n" for name, body, token in cases))
    ran = subprocess.run([tool, listed], capture_output=True, text=True)
    ours = [line.split("\t") for line in ran.stdout.splitlines()]
    if ran.returncode or len(ours) != len(cases):
        sys.exit(f"{tool} answered {len(ours)} of {len(cases)}: {ran.stderr}")

    def reference(case):
        name, body, token = case
        said = subprocess.run([os.environ.get("FORL_OPENSSL", "openssl"), "ts", "-verify", "-data", body, "-in", token, "-CAfile", authorities[name][1],
                               "-untrusted", chain(name, token)], capture_output=True, text=True)
        python = tv.verify(token.read_bytes(), body.read_bytes(), authorities[name][2])
        when = int(Decimal(python["gen_time_epoch"]) * 10**9) if python["verified"] else None
        return said.returncode == 0 and "Verification: OK" in said.stdout + said.stderr, when

    chains = {name: next((WEEK0 / "receipts").glob(f"*/{name}.chain.pem")) for name in authorities}

    def chain(name, token):
        beside = token.with_name(f"{name}.chain.pem")
        return beside if beside.exists() else chains[name]

    with ThreadPoolExecutor(8) as pool:
        theirs = list(pool.map(reference, cases))

    faults, stricter, accepted = [], collections.Counter(), 0
    for number, (case, (issued, more), (openssl, python)) in enumerate(zip(cases, ours, theirs)):
        what = f"{case[2]} over {case[1].name}"
        if issued != "-":
            accepted += number >= real
            if not openssl or python != int(issued):
                faults.append(f"only the Rust verifier accepts {what}: openssl {openssl}, python {python}, ours {issued}")
        elif number < real:
            faults.append(f"a real token does not hold: {what}: {more}")
        elif openssl or python is not None:
            stricter["openssl" * openssl, "python" * (python is not None), more] += 1
    refused = many - accepted
    print(f"{real} real tokens; {many} changed ones, of which the Rust verifier refuses {refused} and accepts {accepted}")
    for (first, second, why), number in sorted(stricter.items()):
        print(f"{number} refused that {' and '.join(filter(None, (first, second)))} accept: {why}")
    print("\n".join(faults[:20]) or "whatever it accepts, the other two accept with the same time")
    sys.exit(8 if faults else 0)


if __name__ == "__main__":
    main()
