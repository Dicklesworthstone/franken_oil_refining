"""Annual reporting coverage from the TRI archive's existing, content-addressed aggregate profiles.

No facility records or held-out CSVs are needed. Report years mark the period being described. The
counts all belong to the indicated archive vintage and cannot establish what was known in each year.
"""
import json
import os
from decimal import Decimal

import forl_archive as fa


def snapshot_index(snapshot_id, page_refs, years, plus, template, objects, missing, stats):
    served = [{k: s[k] for k in ("year", "url", "blake3", "rows", "trifd_nonconforming", "naics_rows",
                                 "naics_subset_blake3", "columns")} for _, s in sorted(stats.items())]
    index_objs = sorted([{"url": o["url"], "part": o["part"], "kind": o["kind"], "ry": o["year"]} for o in objects]
                        + [{"url": m["url"], "part": m["part"], "kind": m["kind"], "ry": m["year"], "unfetched": True}
                           for m in missing], key=lambda o: (o["part"], o["kind"], o["url"]))
    return {"snapshot_id": snapshot_id, "pages": page_refs, "basic_years": years,
             "basic_plus": [{"ry": y, "url": u} for y, u in plus], "template": template, "objects": index_objs,
             "served": served}


def exact_index(events, sid):
    """Recreate the archive's original canonical index from the same page list and fetch receipts."""
    pages, objects, missing, stats, lists = {}, [], [], {}, []
    for event in events:
        if (event.get("snapshot_id"), event.get("source_id")) != (sid, "SRC:EPA-15"):
            raise ValueError("capture receipt belongs to a different snapshot or source")
        if event["event"] == "index":
            pages[event["part"]] = "blake3:" + event["blake3"]
        elif event["event"] == "page_lists":
            lists.append(event)
        elif event["event"] in ("fetched", "object_unfetched") and "ry" in event:
            obj = dict(event, year=event["ry"])
            if event["event"] == "object_unfetched":
                missing.append(obj)
            else:
                objects.append(obj)
                if obj["kind"] == "basic_data_file":
                    if obj["year"] in stats or obj["part"] != "EPA-15:BasicData":
                        raise ValueError("duplicate or misplaced Basic Data file")
                    stats[obj["year"]] = obj
    if len(lists) != 1:
        raise ValueError("expected one frozen capture page list")
    listed = lists[0]
    plus = [(p["ry"], p["url"]) for p in listed["basic_plus"]]
    return snapshot_index(sid, pages, listed["basic_years"], plus, listed["template"], objects, missing, stats)


def annual_series(index, query, first, last):
    counts = {s["year"]: s for s in index["served"]}
    yields = {y["ry"]: y for y in query["yields"]}
    if not counts or counts.keys() != yields.keys() or len(yields) != len(query["yields"]):
        raise ValueError("the captured national years and refinery subset years disagree")
    listed = index["basic_years"]
    if len(set(listed)) != len(listed) or not set(counts).issubset(listed):
        raise ValueError("served years disagree with the archived national listing")
    earliest, latest = min(listed), max(listed)
    first = earliest if first is None else first
    last = latest if last is None else last
    if first > last or first < earliest or last > latest:
        raise ValueError(f"select an inclusive range within {earliest}..{latest}")
    series = []
    for year in range(first, last + 1):
        if year not in counts:
            series.append({"year": year, "status": "missing"})
            continue
        s, y = counts[year], yields[year]
        national, refinery = s["rows"], y["rows"]
        if (type(national) is not int or type(refinery) is not int or not 0 <= refinery <= national
                or (refinery, y["subset_blake3"]) != (s["naics_rows"], s["naics_subset_blake3"])):
            raise ValueError(f"inconsistent counts or subset digest for {year}")
        prior = counts.get(year - 1)
        share = None if national == 0 else format(100 * Decimal(refinery) / national, ".4f")
        series.append({"year": year, "status": "reported", "national_records": national, "refinery_records": refinery,
                       "refinery_share_percent": share, "refinery_change_records": refinery - prior["naics_rows"] if prior else None,
                       "national_change_records": national - prior["rows"] if prior else None,
                       "source_url": s["url"], "payload": "blake3:" + s["blake3"],
                       "subset": "blake3:" + y["subset_blake3"]})
    return series


def reporting_trend(a):
    try:
        snapshots = [s for s in fa.load_registry(a.registry) if s["snapshot_id"] == a.snapshot_id]
        if len(snapshots) != 1:
            raise ValueError("expected exactly one selected snapshot")
        row = snapshots[0]
        if row["source_ids"] != ["EPA-15"] or not row.get("rights_link") or not row.get("terms_snapshot"):
            fa.refuse(508, "use_grant_missing", 7, source_id="SRC:EPA-15")
        parts = [p for p in row["parts"] if p["part"] == "EPA-15:BasicData"]
        if (len(parts) != 1 or parts[0].get("quarantine") or parts[0].get("intake")
                or parts[0].get("terms_snapshot") != row["terms_snapshot"]):
            fa.refuse(508, "use_grant_missing", 7, source_id="SRC:EPA-15")
        with open(os.path.join(a.evidence, "naics_query.json"), "rb") as f:
            raw = f.read()
        if "blake3:" + fa.b3_bytes(raw) != row["naics_query"]:
            fa.refuse(505, "digest_mismatch", 8, object="NAICS query")
        query = json.loads(raw)
        if (query["applied_to_archive"] is not False or
                (query["applies_to"], query["field_suffix"], query["value"]) != ("EPA-15:BasicData", "PRIMARY NAICS", "324110")):
            raise ValueError("expected the recorded primary-NAICS 324110 refinery query")
        with open(os.path.join(a.evidence, "capture.jsonl"), encoding="utf-8") as f:
            index = exact_index((json.loads(line) for line in f), a.snapshot_id)
        encoded = (json.dumps(index, indent=1, sort_keys=True) + "\n").encode()
        if "blake3:" + fa.b3_bytes(encoded) != row["index_snapshot"]:
            fa.refuse(505, "digest_mismatch", 8, object="reconstructed capture index")
        series = annual_series(index, query, a.from_year, a.through_year)
    except OSError as exc:
        fa.refuse(506, "input_missing_or_unreadable", 5, reason=str(exc))
    except (KeyError, ValueError, TypeError) as exc:
        fa.refuse(902, "input_schema_unsupported", 5, reason=str(exc))
    return {"source_id": "SRC:EPA-15", "snapshot_id": a.snapshot_id, "capture_started_utc": row["retrieved_utc"],
            "archive_index": row["index_snapshot"], "naics_query": row["naics_query"], "terms_snapshot": row["terms_snapshot"],
            "population": "National TRI Basic Data records with primary NAICS 324110",
            "unit": "reporting records", "series": series}
