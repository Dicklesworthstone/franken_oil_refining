#!/usr/bin/env python3
"""RC-20.1: the chain of holdout seals, each stamped by two authorities before anybody writes the parser it guards.

  seal_ledger.py add RECORD         enters the public record of a seal and has both authorities stamp it; for good.
                                    An `add` that was cut off is finished by the same call.
  seal_ledger.py check              reads every entry back: the chain, both stamps, two independent authorities
  seal_ledger.py check --before UTC the same, and every entry was proven before this moment, such as the time of the
                                    parser's first commit

RECORD is what `cargo run -p forl-ingest --example seal_records -- seal ...` prints: digests and counts, no id, no salt.
The entries lie in `holdouts/0001/`, `holdouts/0002/` and so on (`--folder`). The authorities, their roots and the pinned
openssl are those of the forecast ledger (`--authorities`). A rehearsal names a ledger with local authorities there.
Exit: 0 done; 2 refused before work; 5 a missing or unreadable input; 8 a stamp, a digest or the chain does not hold.
"""
import argparse
import json
import os
import re
import sys
import time

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(REPO, "scripts", "forecast"))
import forl_forecast as ff  # noqa: E402
import wk0_registrations as wk  # noqa: E402

SCHEMA = "forl.holdout.entry.v1"
GENESIS = ff.b3(b"forl.holdout.genesis.v1")
DIGESTS = ("salt_commitment", "universe", "withheld_samples_digest", "sealed_manifest", "authoring_manifest",
           "authoring_blob", "commitment")
COUNTS = ("withheld_per_mille", "samples", "samples_withheld", "records_withheld", "records_released", "authoring_bytes")
WORDS = ("format", "family", "source", "vintage", "precedes", "custody", "id")


class Entry(ff.Ledger):
    """One seal. The forecast ledger's own code stamps and verifies it, against that ledger's authorities."""

    def __init__(self, folder, authorities):
        super().__init__(folder)
        self.authorities = os.path.abspath(authorities)

    def p(self, *parts):
        shared = parts[0] == "format.json" or parts[0].startswith("tsa/")
        return os.path.join(self.authorities if shared else self.root, *parts)

    def body_path(self, rid):
        return self.p("seal.json")

    def receipt_dir(self, rid):
        return self.p("receipts")

    def envelope_path(self, rid):
        return self.p("envelope.json")  # Nothing writes one: a seal is not admitted.


def fields(text):
    """The record's fields. Exactly these are allowed, so nothing else can slip into what is published."""
    out = {}
    for line in text.splitlines():
        name, _, value = line.partition(" ")
        if not value or name in out:
            raise ff.Refused(902, "input_schema_unsupported", 5, detail=f"the record's line `{name}` is empty or given twice")
        out[name] = value
    if set(out) != {*DIGESTS, *COUNTS, *WORDS}:
        raise ff.Refused(902, "input_schema_unsupported", 5, fields=sorted(set(out) ^ {*DIGESTS, *COUNTS, *WORDS}),
                         detail="the record has other fields than a seal's")
    if not all(re.fullmatch(r"[0-9a-f]{64}", out[k]) for k in DIGESTS) or not all(re.fullmatch(r"[0-9]+", out[k]) for k in COUNTS):
        raise ff.Refused(902, "input_schema_unsupported", 5, detail="a digest or a count of the record is malformed")
    if not 0 < int(out["samples_withheld"]) < int(out["samples"]):
        raise ff.Refused(902, "input_schema_unsupported", 5, detail="the seal withholds nothing or everything")
    return out


def entries(folder, authorities):
    names = sorted(os.listdir(folder)) if os.path.isdir(folder) else []
    if names != [f"{n:04d}" for n in range(1, len(names) + 1)]:
        raise ff.Refused(505, "digest_mismatch", 8, found=names, detail="the entries are not numbered one after the other")
    return [Entry(os.path.join(folder, name), authorities) for name in names]


def stamped(entry, before=None):
    """The entry's proof from its archived bytes; refused unless both authorities stamped it, and in time."""
    data = ff.read_bytes(entry.body_path(""))
    proof = wk.signed_prereg(entry, data, [t["id"] for t in entry.format()["tsas"]][:2])
    if before is not None and ff.epoch(proof["proven_commit_time"]) >= ff.epoch(before):
        raise ff.Refused(510, "lookahead_violation", 3, subcase="registration", proven=proof["proven_commit_time"],
                         before=before, detail="the seal is not older than what it guards")
    return data, proof["proven_commit_time"]


def check(folder, authorities, before=None):
    head, out = GENESIS, []
    for number, entry in enumerate(entries(folder, authorities), 1):
        data, proven = stamped(entry, before)
        body = json.loads(data)
        record = fields(body["record"])
        if (body["schema"], body["seq"], body["chain_prev"]) != (SCHEMA, number, head) or ff.canonical(body) != data:
            raise ff.Refused(505, "digest_mismatch", 8, seq=number, detail="the entry is not the chain's next link")
        out.append({"seq": number, "family": record["family"], "commitment": record["commitment"], "proven": proven})
        head = ff.b3(data)
    return {"entries": out, "head": head}


def add(path, folder, authorities):
    text = ff.read_bytes(path).decode()
    record = fields(text)
    chain = entries(folder, authorities)
    unfinished = chain and not all(os.path.exists(os.path.join(chain[-1].receipt_dir(""), t["id"] + ".tsr"))
                                   for t in chain[-1].format()["tsas"][:2])
    if unfinished:
        entry = chain[-1]
        if json.loads(ff.read_bytes(entry.body_path("")))["record"] != text:
            raise ff.Refused(505, "digest_mismatch", 8, detail="another seal was cut off: finish that one first")
    else:
        done = check(folder, authorities)
        if any(e["family"] == record["family"] for e in done["entries"]):
            raise ff.Refused(902, "write_once_exists", 2, family=record["family"], detail="this family is sealed already")
        number = len(chain) + 1
        entry = Entry(os.path.join(folder, f"{number:04d}"), authorities)
        body = {"schema": SCHEMA, "seq": number, "chain_prev": done["head"], "recorded": ff.iso(ff.now()),
                "imprint_alg": entry.format()["imprint_alg"], "record": text}
        ff.require_pinned_oracle(entry.format())
        wk.require_prereg_pair([(t["id"], t["operator"], t["anchor_spki_sha256"]) for t in entry.format()["tsas"][:2]])
        ff.write_once(entry.body_path(""), ff.canonical(body))
    for tsa in entry.format()["tsas"][:2]:
        if not os.path.exists(os.path.join(entry.receipt_dir(""), tsa["id"] + ".tsr")):
            ff.cmd_timestamp(argparse.Namespace(id="", tsa=tsa["id"], url=None), entry)
            time.sleep(1)
    return check(folder, authorities)


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--folder", default=os.path.join(REPO, "holdouts"))
    p.add_argument("--authorities", default=os.path.join(REPO, "forecasts", "wk0"))
    verbs = p.add_subparsers(dest="verb", required=True)
    verbs.add_parser("add").add_argument("record")
    verbs.add_parser("check").add_argument("--before")
    a = p.parse_args(argv)
    try:
        done = add(a.record, a.folder, a.authorities) if a.verb == "add" else check(a.folder, a.authorities, a.before)
    except ff.Refused as refusal:
        print(json.dumps(refusal.record(), sort_keys=True))
        return refusal.exit_code
    print(json.dumps(done, sort_keys=True))
    return 0


if __name__ == "__main__":
    sys.exit(main())
