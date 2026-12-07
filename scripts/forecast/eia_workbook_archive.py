"""First-fetch capture and verified selection for EIA's public publisher workbooks."""
import os
import urllib.parse

import eia_vintages as eia
import forl_forecast as ff
import wpsr_releases as transport

FORMAT = "eia-publisher-workbook"


def capture(ledger, store, *, url, source_id, parser, validate):
    """Callers construct the edition URL and validate the publisher's content identity."""
    parsed = urllib.parse.urlsplit(url)
    if parsed.scheme != "https" or parsed.netloc != "www.eia.gov" or parsed.query or parsed.fragment:
        eia.unsupported("expected a fixed HTTPS EIA workbook URL")
    data, response = transport.fetch_bytes(url, source_name="EIA workbook")
    validate(data)
    receipt = dict(response, **transport.put(data, store), source_id=source_id, format=FORMAT, parser=parser,
                   availability_basis="FirstFetch", payload_kind="ObservedPayload")
    eia.append_receipt(os.path.join(ledger, "inputs.jsonl"), receipt)
    return receipt


def select(ledger, store, cutoff, *, url, source_id, parser):
    """Authenticate the latest completed observation of this exact source and URL."""
    try:
        limit = ff.epoch(cutoff)
    except (TypeError, ValueError):
        eia.unsupported("expected a UTC archive cutoff")
    if limit > ff.epoch(ff.iso(ff.now())):
        raise ff.Refused(510, "lookahead_violation", 3, detail="workbook cutoff is in the future")
    visible = {}
    for row in eia.read_receipts(os.path.join(ledger, "inputs.jsonl")):
        if (row.get("url"), row.get("source_id"), row.get("format")) != (url, source_id, FORMAT):
            continue
        try:
            stamp = ff.epoch(row.get("utc"))
        except (TypeError, ValueError):
            eia.unsupported("workbook receipt has an invalid completion time")
        if stamp <= limit:
            visible.setdefault(stamp, []).append(row)
    if not visible:
        raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                         detail="no observed workbook by the cutoff", url=url)
    tied = visible[max(visible)]
    first = tied[0]
    for row in tied:
        if (row.get("http_status"), row.get("time_basis"), row.get("availability_basis"), row.get("payload_kind")) != (
                200, "response_complete", "FirstFetch", "ObservedPayload"):
            raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                             detail="workbook receipt lacks first-fetch evidence")
        if row.get("parser") != parser or type(row.get("bytes")) is not int or row["bytes"] <= 0:
            eia.unsupported("wrong workbook parser or invalid byte count")
        if (row.get("blake3"), row["bytes"]) != (first.get("blake3"), first.get("bytes")):
            raise ff.Refused(505, "digest_mismatch", 8, detail="conflicting EIA workbooks at one completion time")
    return eia.load_locator(first, store), first
