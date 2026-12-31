#!/usr/bin/env python3
"""RC-05: is every release that resolves forecast round 1 captured, and do the stored bytes still verify?

  round1_captures.py --ledger DIR --store DIR --questions FILE [--as-of UTC] [--output FILE]

Reads only; it fetches nothing and scores nothing. For each round-1 question it re-hashes and re-reads the stored
release, and gives the reporting week it found, when the bytes were captured, and which statement the capture supports:
  PubliclyAvailableAtTime  a late capture: the publisher's own statements bound when the bytes were first public
  RecordedBySystem         the bytes were in this archive at captured_utc, and nothing earlier is claimed
Status per question: Captured, Pending (its due time has not passed) or Missing (its due time has passed).
Canada's regulator names no release time. Its three questions have none here either: they are Pending until a file with the
week is captured, and `last_checked_utc` says when somebody last looked. Their `release_due` is the last moment to register.

Exit 0: nothing due is missing. Exit 8: something due is missing. Exit 5: a stored object is absent or does not verify.
"""
import argparse
import json
import os
import sys

import cer_runs as cer
import forl_forecast as ff
import wpsr_releases as wpsr

ROUND = "2026-11-30"


def wpsr_rows(questions, ledger, store, as_of):
    """F1 and F2: one verified WPSR edition per reporting week, present in this archive by as_of."""
    out = []
    for q in questions:
        found = wpsr.select(ledger, store, q["target_week"], as_of, "RecordedBySystem", series=q["series"])
        row = {"qid": q["qid"], "source_id": "SRC:EIA-03", "week": q["target_week"], "due_utc": q["release_due"]}
        if found:
            value = next(r for r in found["rows"] if r["series"] == q["series"])
            row.update(status="Captured", evidence_mode="PubliclyAvailableAtTime", provenance=found["provenance"],
                       captured_utc=found["captured_utc"], publicly_available=found["availability"],
                       bundle=found["bundle"], observed=value["value"], unit=value["unit"], first_sight_claimed=False)
        out.append(row)
    return out


def cer_rows(questions, ledger, store, as_of):
    """F3: the earliest capture of the CER file that holds the question's week."""
    log = os.path.join(ledger, "inputs.jsonl")
    with open(log, encoding="utf-8") as fh:
        captures = [json.loads(line) for line in fh]
    captures = [c for c in captures if c.get("format") == cer.FORMAT and ff.epoch(c["utc"]) <= ff.epoch(as_of)]
    read = []
    for c in sorted(captures, key=lambda c: c["utc"]):
        rows = cer.verified_capture([c], store)["rows"]
        read.append((c, {(r["region"], r["period"]): r for r in rows}))
    out = []
    for q in questions:
        week, region = q["target_week"], q["cer_region"]
        row = {"qid": q["qid"], "source_id": cer.SOURCE, "week": week, "due_utc": None,
               "registration_cutoff_utc": q["release_due"], "captures_checked": len(read),
               "last_checked_utc": read[-1][0]["utc"] if read else None,
               "latest_week_captured": max((p for _, rows in read for r, p in rows if r == region), default=None)}
        for c, rows in read:
            hit = rows.get((region, week))
            if hit and hit["percent_of_capacity"] is not None:
                row.update(status="Captured", evidence_mode="RecordedBySystem", captured_utc=c["utc"],
                           capture={"blake3": c["blake3"], "bytes": c["bytes"]}, observed=hit["percent_of_capacity"],
                           unit=hit["capacity_unit"], first_sight_claimed=False)
                break
        out.append(row)
    return out


def check(questions, ledger, store, as_of):
    rows = (wpsr_rows([q for q in questions if q["family"] in ("F1", "F2")], ledger, store, as_of)
            + cer_rows([q for q in questions if q["family"] == "F3"], ledger, store, as_of))
    for row in rows:
        passed = row["due_utc"] is not None and ff.epoch(row["due_utc"]) <= ff.epoch(as_of)
        row.setdefault("status", "Missing" if passed else "Pending")
    count = {s: sum(r["status"] == s for r in rows) for s in ("Captured", "Pending", "Missing")}
    return {"check": "forecast round-1 capture check", "round": ROUND, "as_of": as_of, "questions": len(rows),
            "count": count, "rows": rows, "qualification_asserted": False}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--ledger", required=True)
    parser.add_argument("--store", required=True)
    parser.add_argument("--questions", required=True)
    parser.add_argument("--as-of", default=None)
    parser.add_argument("--output")
    args = parser.parse_args(argv)
    try:
        with open(args.questions, encoding="utf-8") as fh:
            questions = json.load(fh)["questions"]
        report = check(questions, args.ledger, args.store, args.as_of or ff.iso(ff.now()))
    except ff.Refused as exc:
        print(f"round1_captures: {json.dumps(exc.record())}", file=sys.stderr)
        return 5
    except (OSError, ValueError, KeyError) as exc:
        print(f"round1_captures: unreadable input: {exc!r}", file=sys.stderr)
        return 5
    text = json.dumps(report, sort_keys=True, indent=1, ensure_ascii=False) + "\n"
    if args.output:
        with open(args.output, "w", encoding="utf-8") as fh:
            fh.write(text)
    for row in report["rows"]:
        print(f"{row['status']:9} {row['qid']:46} {row.get('observed', '-'):>9} {row.get('unit', '')}"
              + (f" (latest week captured {row['latest_week_captured']}, last looked {row['last_checked_utc']})" if row["status"] != "Captured" and "latest_week_captured" in row else ""))
    print(json.dumps(report["count"]))
    return 8 if report["count"]["Missing"] else 0


if __name__ == "__main__":
    sys.exit(main())
