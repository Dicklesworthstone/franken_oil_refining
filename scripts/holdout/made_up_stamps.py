#!/usr/bin/env python3
"""Stamps over a made-up seal, by made-up authorities, for `scripts/e2e/rc_20_seal.sh` (RC-20.1).

  made_up_stamps.py RECORD FOLDER

It writes into FOLDER: `seal.json` with the record, `format.json` with two authorities, and their tokens `one.tsr` and `two.tsr`.
Then what has to be refused: `other.json`, an entry that nobody stamped; `one_twice/`, the first token under both names;
`same_root.json` and `same_root/`, two tokens of the first authority. The keys are thrown away. It needs openssl 3.4 or later (FORL_OPENSSL).
"""
import json
import os
import pathlib
import sys
import tempfile

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "forecast"))
import make_time_stamp_cases as made  # noqa: E402
import tsp_verify as tv  # noqa: E402


def main():
    record, folder = pathlib.Path(sys.argv[1]).read_text(), pathlib.Path(sys.argv[2])
    entry = {"schema": "forl.holdout.entry.v1", "seq": 1, "record": record}
    seal = json.dumps(entry, sort_keys=True).encode()
    (folder / "seal.json").write_bytes(seal)
    (folder / "other.json").write_text(json.dumps({**entry, "seq": 2}, sort_keys=True))
    with tempfile.TemporaryDirectory() as work:
        one, two = (made.Authority(pathlib.Path(work) / name) for name in ("one", "two"))
        roots = [tv.pem_certs(by.root.read_text())[0].spki_digest() for by in (one, two)]
        first, second, again = (by.stamp(made.info(seal)) for by in (one, two, one))
    for path, tokens in [("", (first, second)), ("one_twice", (first, first)), ("same_root", (first, again))]:
        for name, token in zip(("one", "two"), tokens):
            (folder / path / f"{name}.tsr").write_bytes(token)
    for name, keys in [("format", roots), ("same_root", [roots[0], roots[0]])]:
        tsas = [{"id": who, "anchor_spki_sha256": key, "accuracy_fallback_s": "60"} for who, key in zip(("one", "two"), keys)]
        (folder / f"{name}.json").write_text(json.dumps({"tsas": tsas}))


if __name__ == "__main__":
    main()
