#!/usr/bin/env python3
"""Bounded and resumable backfill of publisher-dated WPSR editions.

An operator supplies a reviewed JSON manifest: {"release_urls": ["https://www.eia.gov/..."]}.
The exact official dated URLs are validated before any network access. This tool
does not infer release dates from a weekly cadence (holidays can shift releases)
and never treats reconstructed API history as original release evidence.

discover --start-year YYYY --end-year YYYY reads the official WPSR archive
index and emits release_urls plus its observation/digest provenance. The
entire discovery response can be saved as the manifest for plan/capture.
plan validates the whole manifest, verifies the existing evidence index, and
shows the work remaining. capture uses the same publisher evidence, content
addressing, and append-only index as wpsr_releases.py. Re-running skips only
verified editions containing every requested table; partial-table captures are
upgraded by fetching a complete edition. --limit bounds new attempts per run.
The result reports unresolved URLs rather than claiming an incomplete series
is complete. Requires explicit cores, memory and wall-time budgets.
"""
import argparse
import json
import math
import os
import sys
import urllib.parse

import eia_vintages as eia
import forl_forecast as ff
import wpsr_releases as wpsr

INDEX_URL = "https://www.eia.gov/petroleum/supply/weekly/archive/"
MAX_URLS = 10000
MAX_PER_RUN = 500


def manifest_urls(path):
    try:
        raw = ff.read_bytes(path)
        doc = json.loads(raw, object_pairs_hook=eia.unique_object)
    except (ValueError, UnicodeError, OSError):
        wpsr.unsupported("backfill manifest must be readable strict JSON")
    if (not isinstance(doc, dict) or set(doc) not in ({"release_urls"}, {"release_urls", "discovery"})
            or not isinstance(doc["release_urls"], list)
            or not 0 < len(doc["release_urls"]) <= MAX_URLS):
        wpsr.unsupported("manifest requires 1 to 10000 release_urls")
    provenance = doc.get("discovery")
    if provenance is not None:
        required = {"index_url", "index_blake3", "observed_utc", "start_year", "end_year"}
        if (not isinstance(provenance, dict) or set(provenance) != required
                or provenance["index_url"] != INDEX_URL
                or not isinstance(provenance["index_blake3"], str)
                or not provenance["index_blake3"].startswith("blake3:")
                or len(provenance["index_blake3"]) != 71
                or not all(char in "0123456789abcdef" for char in provenance["index_blake3"][7:])
                or type(provenance["start_year"]) is not int
                or type(provenance["end_year"]) is not int
                or provenance["start_year"] > provenance["end_year"]):
            wpsr.unsupported("invalid publisher-index discovery provenance")
        wpsr.instant(provenance["observed_utc"])
    urls = doc["release_urls"]
    if any(not isinstance(url, str) for url in urls) or len(urls) != len(set(urls)):
        wpsr.unsupported("release URLs must be unique strings")
    release_dates = {}
    for url in urls:
        release_date, _ = wpsr.page_url(url)
        if provenance is not None and not provenance["start_year"] <= release_date.year <= provenance["end_year"]:
            wpsr.unsupported("release URL falls outside its discovery-year range")
        if release_date in release_dates:
            wpsr.unsupported("two URLs claim the same release date")
        release_dates[release_date] = url
    return sorted(urls, key=lambda url: wpsr.page_url(url)[0])


def discover(start_year, end_year):
    """Use EIA's actual dated archive links; never synthesize weekly URLs.

    This result is directly usable as a capture manifest. The response is read
    at most once and rejects off-domain or malformed URLs. Individual pages
    still require the publisher identity checks in wpsr.capture.
    """
    today_year = ff.now().year
    if (type(start_year) is not int or type(end_year) is not int
            or not 2000 <= start_year <= end_year <= today_year):
        wpsr.unsupported("archive discovery years must be between 2000 and the current year")
    data, receipt = wpsr.fetch_bytes(INDEX_URL)
    if receipt["url"] != INDEX_URL or receipt["http_status"] != 200:
        wpsr.unsupported("unverified EIA WPSR archive index")
    page = wpsr.Page(data)
    if "Weekly Petroleum Status Report Archives" not in page.text:
        wpsr.unsupported("publisher archive index identity changed")
    found = {}
    for href in page.links:
        candidate = urllib.parse.urljoin(INDEX_URL, href)
        parsed = urllib.parse.urlsplit(candidate)
        if parsed.scheme != "https" or parsed.netloc != "www.eia.gov":
            continue
        if not wpsr.ARCHIVE_RE.fullmatch(parsed.path) or parsed.query or parsed.fragment:
            continue
        release, _ = wpsr.page_url(candidate)
        if not start_year <= release.year <= end_year:
            continue
        previous = found.setdefault(release, candidate)
        if previous != candidate:
            wpsr.ambiguous("publisher archive index links multiple pages for one release")
    if not found:
        raise ff.Refused(506, "input_missing_or_unreadable", 5,
                         detail="no dated publisher archive URLs found for requested years")
    return {"release_urls": [found[date] for date in sorted(found)],
            "discovery": {"index_url": INDEX_URL, "index_blake3": ff.b3(data),
                          "observed_utc": receipt["utc"],
                          "start_year": start_year, "end_year": end_year}}


def inventory(ledger, store):
    """Authenticate *all* current publisher entries before reusing any one."""
    return wpsr.releases(ledger, store)


def complete_urls(bundles, urls, tables):
    selected = set(tables)
    known = {}
    for bundle in bundles:
        # An edition from the release host has no dated page; it never stands in for one here.
        page = bundle["evidence"].get("page", {}).get("url")
        if page not in urls:
            continue
        if selected.issubset(set(bundle["tables"])):
            known[page] = bundle
    return known


def work(ledger, store, urls, tables, limit, capture=False):
    known = complete_urls(inventory(ledger, store), set(urls), tables)
    outstanding = [url for url in urls if url not in known]
    chosen = outstanding[:limit]
    summary = {"total": len(urls), "previously_verified": len(known),
               "attempted": 0, "captured": 0, "failed": [], "remaining": outstanding,
               "selection": {"tables": list(tables), "limit": limit},
               "mode": "capture" if capture else "plan"}
    if not capture:
        summary["next_attempts"] = chosen
        return summary
    for url in chosen:
        summary["attempted"] += 1
        try:
            result = wpsr.capture(url, ledger, store, tables=tables)
            # Re-derive the newly published bundle from immutable raw evidence.
            # The producer may not mark an unverified bundle as a completed edition.
            row = {"bundle_blake3": result["bundle"]["blake3"], "bytes": result["bundle"]["bytes"],
                   **{key: result[key] for key in
                      ("source_id", "release_date", "release_label", "target_week", "captured_utc")}}
            verified, = wpsr.verify_entries([row], store)
            if (verified["evidence"]["page"]["url"] != url
                    or not set(tables).issubset(set(verified["tables"]))):
                raise ff.Refused(505, "digest_mismatch", 8,
                                 detail="captured WPSR edition differs from its requested manifest URL or tables")
        except ff.Refused as exc:
            # Do not continue after integrity, provenance or schema failures:
            # the publisher index may already contain an entry that needs review.
            if exc.exit_code == 8 or exc.code in (510, 902):
                raise
            summary["failed"].append({"url": url, "reason": exc.record()})
        else:
            summary["captured"] += 1
            known[url] = verified
    summary["remaining"] = [url for url in urls if url not in known]
    return summary


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("command", choices=("discover", "plan", "capture"))
    parser.add_argument("--manifest")
    parser.add_argument("--start-year", type=int)
    parser.add_argument("--end-year", type=int)
    parser.add_argument("--ledger", required=True)
    parser.add_argument("--store", required=True)
    parser.add_argument("--tables", type=int, nargs="+", default=list(wpsr.TABLES))
    parser.add_argument("--limit", type=int, default=100)
    for flag in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + flag, type=float)
    args = parser.parse_args(argv)
    try:
        if any(value is None or not math.isfinite(value) or value <= 0
               for value in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2,
                             detail="positive cores, memory and wall time required")
        if (not 1 <= args.limit <= MAX_PER_RUN or not args.tables
                or any(type(value) is not int or value not in wpsr.TABLES for value in args.tables)
                or len(args.tables) != len(set(args.tables))):
            wpsr.unsupported("limit must be 1..500 and tables must be distinct supported WPSR tables")
        if args.command == "discover":
            if args.manifest or args.start_year is None or args.end_year is None:
                wpsr.unsupported("discover requires --start-year and --end-year, without --manifest")
            out = discover(args.start_year, args.end_year)
            code = 0
        else:
            if not args.manifest or args.start_year is not None or args.end_year is not None:
                wpsr.unsupported("plan/capture require --manifest, without discovery year flags")
            urls = manifest_urls(args.manifest)
            out = work(args.ledger, args.store, urls, tuple(sorted(args.tables)), args.limit,
                       capture=args.command == "capture")
            code = 5 if out["failed"] else 0
        print(json.dumps(out, indent=1, sort_keys=True))
        return code
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())
