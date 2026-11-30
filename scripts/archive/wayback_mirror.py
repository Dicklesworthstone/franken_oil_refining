#!/usr/bin/env python3
"""Capture Internet Archive (Wayback Machine) copies of objects a snapshot row lists as missing, as a labelled mirror.

Plan rules kept (§49.7 kill and fallback; §49.9; bead BD-003): a dead URL is logged SOURCE_GONE with the mirror tried,
and nothing is substituted. A mirror copy is kept with its provenance and never replaces the original. So this tool
never touches the snapshot row in registries/archive_snapshots.toml and never counts toward G-DATA-SNAP-00. It writes a
supplementary mirror manifest and JSONL under <evidence>/supplementary/wayback-<utc>/, and stores the bytes in the
same content-addressed intake.

Per missing URL: query https://archive.org/wayback/available, then fetch the closest snapshot's original bytes with the
`id_` form (https://web.archive.org/web/<timestamp>id_/<url>), which returns the archived bytes without the Wayback
page wrapper. Usage:
  wayback_mirror.py --snapshot-id WK0-10 --registry registries/archive_snapshots.toml --intake <intake> --evidence evidence/BD-003
"""
import argparse
import json
import os
import sys
import urllib.parse

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import forl_archive as fa  # noqa: E402


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    for k in ("--snapshot-id", "--registry", "--intake", "--evidence"):
        p.add_argument(k, required=True)
    a = p.parse_args(argv)
    try:
        intake = fa.valid_intake(a.intake, create=False)
    except fa.Refusal as r:
        return r.code
    row = next((r for r in fa.load_registry(a.registry) if r["snapshot_id"] == a.snapshot_id), None)
    if row is None or not row.get("missing"):
        print(json.dumps({"mirrored": 0, "note": "no missing objects"}))
        return 0
    out = os.path.join(a.evidence, "supplementary", "wayback-" + fa.utcnow().replace(":", ""))
    log = fa.Log(os.path.join(out, "capture.jsonl"))
    log.write(event="mirror_start", snapshot_id=a.snapshot_id, mirror="web.archive.org", missing=len(row["missing"]),
              tools=fa.tool_versions(), counted_in_snapshot=False)
    files, unmirrored = [], []
    for u in row["missing"]:
        meta, data = fa.fetch("https://archive.org/wayback/available?url=" + urllib.parse.quote(u, safe=""))
        closest = (json.loads(data).get("archived_snapshots", {}).get("closest") or {}) if data else {}
        if closest.get("status") != "200" or not closest.get("timestamp"):
            unmirrored.append(u)
            log.write(event="mirror_unavailable", original_url=u, availability=closest or meta)
            continue
        src = f"https://web.archive.org/web/{closest['timestamp']}id_/{u}"
        m, body = fa.fetch(src)
        if body is None:
            unmirrored.append(u)
            log.write(event="mirror_unfetched", original_url=u, mirror_url=src, **m)
            continue
        h = fa.store(intake, body)
        files.append({"path": "web.archive.org/" + closest["timestamp"] + "/" + fa.path_of(u), "byte_len": len(body),
                      "blake3": h, "part": "mirror:web.archive.org"})
        log.write(event="mirror_fetched", original_url=u, mirror_url=src, wayback_timestamp=closest["timestamp"], **m,
                  byte_len=len(body), blake3=h, intake_locator=f"blake3/{h[:2]}/{h}",
                  note="mirror copy kept with provenance; the original wins; not counted in the snapshot")
    md = fa.manifest_digest(files)
    fa.write_text_atomic(os.path.join(out, "manifest.txt"), fa.canonical_manifest(files))
    fa.write_text_atomic(os.path.join(out, "manifest.blake3"),
                         f"{md}  {a.snapshot_id}-mirror-wayback  files={len(files)}  unmirrored={len(unmirrored)}\n")
    log.write(event="mirror_end", manifest=md, mirrored=len(files), unmirrored=unmirrored)
    print(json.dumps({"mirrored": len(files), "unmirrored": len(unmirrored), "manifest": md, "dir": out}, sort_keys=True))
    return 0 if not unmirrored else 5


if __name__ == "__main__":
    sys.exit(main())
