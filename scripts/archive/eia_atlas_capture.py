#!/usr/bin/env python3
"""BD-008.2: EIA-25 U.S. Energy Atlas petroleum layers — probe the withdrawn FeatureServer, discover ArcGIS Online
mirrors under a search plan logged before any copy is selected, judge every candidate against the four eligibility
criteria, freeze each eligible mirror, record each exclusion and a SOURCE_GONE receipt for every layer kind no mirror
covers, and hand BD-008 a child manifest for its WK0-05 row (BD-008 owns that row; this bead writes no registry row).

Rights: Appendix I `SRC:EIA-25` is A/RA {at,tu}, so every byte goes to the quarantine store only (FE-37: Fetch and
Retain; no Analyze or Fit until a UseGrant is recorded). Mirrors are copies (§49.9): a frozen layer stays a mirror
with its lineage; no current qualification is asserted.

Order, provable from the logs (one seq counter across capture.jsonl, search.jsonl and eligibility.jsonl):
  1  probe the official route (FeatureServer/22) and store what it answers, whatever it is;
  2  store the eligibility predicate and the search plan (scope, queries, UTC cutoff, predicate digest), log the plan
     digest, and only then run the first query;
  3  run every query, page by page, storing each page; append one record per query to search.jsonl; then log the
     digest of search.jsonl ("search_log") — selection reads only that logged list;
  4  evaluate every candidate (cutoff, then criteria 1-4) from stored inputs; one row per candidate;
  5  freeze each eligible mirror (item, terms, schema, every feature by object id, reconciled with the count);
  6  re-run the logged queries (metamorphic: the difference is recorded, never hidden);
  7  write the coverage per layer kind (held mirrors, or a SOURCE_GONE receipt naming every attempted mirror) and the
     handoff bundle with the child manifest.

Eligibility (DESIGN, from the bead's acceptance; the predicate object is archived and its digest logged in the plan):
  cutoff       the item was not modified after the plan's UTC cutoff (a candidate that changed during capture cannot be
               frozen as logged);
  criterion 1  family: the item's title or service name names one of the layer kinds of the three petroleum families
               (refinery; POL terminal = petroleum product terminal; pipeline = crude oil or petroleum product);
  criterion 2  terms: the item's Terms of Use (licenseInfo) is non-empty, so it can be inspected and is stored;
  criterion 3  lineage: EIA is named in the item's credits or in the layer's Source values, and an as-of date is stated
               (in the item's text or its Period values); a missing as-of date fails (the bead's failure mode);
  criterion 4  consistent: the layer answers; its geometry, its required fields and their units match the kind's EIA
               edition schema; it covers the edition's national extent (west of -117 and east of -77 degrees: a state
               or regional clip is a derived extract, not a copy); and its as-of dates agree with each other.
  Eligible only if all five pass; the reason names the first that fails. Every criterion's result is on the row.

Subcommands:
  capture   --quarantine-intake DIR --evidence DIR [--queries-file F] [--page-size N] ...
  check     --quarantine-intake DIR --evidence DIR [--output F]
            The named check, "mirror eligibility evidence check": re-hashes every object and checks its signature;
            recomputes the search lists and every eligibility row from the stored bytes; checks the order, the probe
            record, freeze completeness and reconciliation, coverage and receipts, terms and the rights link.
            Exit 0 clean, 5 a problem, 8 a digest mismatch; 2 refused before work.
"""
import argparse
import calendar
import html
import json
import os
import re
import stat
import sys
import time
import urllib.parse

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import forl_archive as fa  # noqa: E402

BEAD, SNAPSHOT, SOURCE, PARENT = "BD-008.2", "WK0-05", "SRC:EIA-25", "BD-008"
CHECK_NAME = "mirror eligibility evidence check"
OFFICIAL = "https://services7.arcgis.com/FGr1D95XCGALKXqM/arcgis/rest/services/Petroleum_Refineries_US_EIA/FeatureServer/22"
SEARCH_API = "https://www.arcgis.com/sharing/rest/search"
CONTENT_API = "https://www.arcgis.com/sharing/rest/content/items"
EIA_TERMS = "https://www.eia.gov/about/copyrights_reuse.php"
RIGHTS = {"appendix_i_row": "SRC:EIA-25", "d10_v2_rights": "A/RA {at,tu}",
          "capture_mode": "quarantine: Fetch, Retain (FE-37); no Analyze or Fit until a UseGrant",
          "sources_toml": "row pending BD-035"}
TYPE_FILTER = ' type:"Feature Service"'
QUERIES = [  # the search plan's queries; each is logged and digested before the first one runs
    {"id": "Q01", "q": '"Petroleum Refineries" EIA', "kinds": ["refinery"]},
    {"id": "Q02", "q": "Petroleum_Refineries_US_EIA", "kinds": ["refinery"]},
    {"id": "Q03", "q": '"Petroleum Product Terminals"', "kinds": ["petroleum_product_terminal"]},
    {"id": "Q04", "q": "PetroleumProduct_Terminals_US_EIA", "kinds": ["petroleum_product_terminal"]},
    {"id": "Q05", "q": '"POL Terminals"', "kinds": ["petroleum_product_terminal"]},
    {"id": "Q06", "q": '"Crude Oil Pipelines" EIA', "kinds": ["crude_oil_pipeline"]},
    {"id": "Q07", "q": "CrudeOil_Pipelines_US_EIA", "kinds": ["crude_oil_pipeline"]},
    {"id": "Q08", "q": '"Crude Oil Trunk Pipelines"', "kinds": ["crude_oil_pipeline"]},
    {"id": "Q09", "q": '"Petroleum Product Pipelines" EIA', "kinds": ["petroleum_product_pipeline"]},
    {"id": "Q10", "q": '"Petroleum Products Pipelines"', "kinds": ["petroleum_product_pipeline"]},
    {"id": "Q11", "q": "PetroleumProduct_Pipelines_US_EIA", "kinds": ["petroleum_product_pipeline"]},
]
CAPACITY = ["AD_Mbpd", "VDist_Mbpd", "CaDis_Mbpd", "HyCrk_Mbpd", "VRedu_Mbpd", "CaRef_Mbpd", "Isal_Mbpd", "HDS_Mbpd",
            "Cokin_Mbpd", "Asph_Mbpd"]
# Edition schemas (DESIGN): the refinery fields are RR5's key-field list for EIA-25; the terminal and pipeline fields
# are the schema common to the EIA-credited mirrors seen on 2026-11-30. "A|B" accepts either spelling; matching is
# case-insensitive and ignores a trailing "_" (shapefile exports rename PERIOD to Period_).
PREDICATE = {
    "version": "BD-008.2 eligibility predicate v1",
    "families": {"refinery": ["refinery"], "pol_terminal": ["petroleum_product_terminal"],
                 "pipeline": ["crude_oil_pipeline", "petroleum_product_pipeline"]},
    "kinds": {
        "refinery": {"family": "refinery", "title": r"refiner", "geometry": "esriGeometryPoint",
                     "fields": ["site_id", "Company", "Corp", "Site", "State", "PADD", *CAPACITY, "Source", "Period",
                                "Latitude", "Longitude"],
                     "unit_fields": CAPACITY, "units": "thousand barrels per day (field suffix _Mbpd), numeric",
                     "source_form": "EIA-820 Refinery Capacity Report"},
        "petroleum_product_terminal": {
            "family": "pol_terminal", "title": r"\b(?:petroleum|products?|pol|fuels?)\s+(?:\w+\s+){0,2}terminals?\b",
            "geometry": "esriGeometryPoint",
            "fields": ["Company", "Site", "State|State_Name", "PADD", "Source", "Latitude", "Longitude"],
            "unit_fields": [], "units": "no unit-bearing field in this edition's schema",
            "source_form": "EIA-815 derived"},
        "crude_oil_pipeline": {"family": "pipeline", "title": r"\bcrude(?:\s+oil)?\s+(?:\w+\s+){0,2}pipelines?\b|\bpipelines?\W+crude\b",
                               "geometry": "esriGeometryPolyline", "fields": ["Opername", "Pipename"],
                               "unit_fields": [], "units": "no unit-bearing field in this edition's schema",
                               "source_form": "EIA Energy Atlas"},
        "petroleum_product_pipeline": {"family": "pipeline", "title": r"\bpetroleum\s+products?\s+pipelines?\b",
                                       "geometry": "esriGeometryPolyline", "fields": ["Opername", "Pipename"],
                                       "unit_fields": [], "units": "no unit-bearing field in this edition's schema",
                                       "source_form": "EIA Energy Atlas"},
    },
    "kind_order": ["refinery", "petroleum_product_terminal", "crude_oil_pipeline", "petroleum_product_pipeline"],
    "eia": r"(?i)energy information administration|\bEIA\b",
    "national_extent": {"xmin_at_most": -117.0, "xmax_at_least": -77.0,
                        "sr": "WGS84: the extent query (outSR=4326), else the layer's own extent if WGS84 or Web Mercator"},
    "names": "title and service or layer name split into words (CamelCase and _ or - separate words); case-insensitive",
    "numeric_types": ["esriFieldTypeDouble", "esriFieldTypeSingle", "esriFieldTypeInteger", "esriFieldTypeSmallInteger",
                      "esriFieldTypeBigInteger"],
    "rules": ["cutoff: item.modified <= plan cutoff", "1 family: title or service name names a kind",
              "2 terms: licenseInfo non-empty", "3 lineage: EIA named in credits or Source values, and an as-of date stated",
              "4 consistent: layer answers; geometry, fields and units match; national extent; as-of dates agree"],
}
MONTHS = {m: i for i, m in enumerate(["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"], 1)}
ASOF_RE = re.compile(r"(?i)\bas\s+of\s+(jan|feb|mar|apr|may|jun|jul|aug|sept?|oct|nov|dec)[a-z]*\.?\s*"
                     r"(?:(\d{1,2})(?:st|nd|rd|th)?\s*,?\s*)?(\d{4})\b")
SERVICE_RE = re.compile(r"^(.*?/(?:FeatureServer|MapServer))(?:/(\d+))?/?$", re.I)
CRITERIA = ["cutoff", "family", "terms", "lineage", "consistent"]


def canon(obj):
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=True).encode()


def predicate_digest():
    return "blake3:" + fa.b3_bytes(canon(PREDICATE))


def plain(text):
    return re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", " ", text or ""))).strip()


def as_of_dates(text):
    out = []
    for mon, day, year in ASOF_RE.findall(text or ""):
        d = f"{year}-{MONTHS[mon.lower()[:3]]:02d}" + (f"-{int(day):02d}" if day else "")
        if d not in out:
            out.append(d)
    return out


def norm(name):
    return (name or "").lower().rstrip("_")


def has_field(fields, spec):
    names = {norm(f.get("name")) for f in fields}
    return any(norm(alt) in names for alt in spec.split("|"))


def field_of(fields, spec):
    by = {norm(f.get("name")): f for f in fields}
    return next((by[norm(alt)] for alt in spec.split("|") if norm(alt) in by), None)


def words(s):
    """'PetroleumProduct_Terminals_US_EIA' -> 'Petroleum Product Terminals US EIA'."""
    return re.sub(r"[_\-]+", " ", re.sub(r"(?<=[a-z])(?=[A-Z])", " ", s or ""))


def lonlat_extent(inputs):
    """The layer's extent in degrees: the outSR=4326 extent query, else the layer's own extent when it is WGS84 or
    Web Mercator; None when neither is available."""
    ext = (inputs.get("extent") or {}).get("extent") or {}
    if isinstance(ext.get("xmin"), (int, float)) and isinstance(ext.get("xmax"), (int, float)):
        return ext["xmin"], ext["xmax"]
    le = (inputs.get("layer") or {}).get("extent") or {}
    sr = le.get("spatialReference") or {}
    wkid = sr.get("latestWkid") or sr.get("wkid")
    if not (isinstance(le.get("xmin"), (int, float)) and isinstance(le.get("xmax"), (int, float))):
        return None
    if wkid in (4326, 4269):
        return le["xmin"], le["xmax"]
    if wkid in (3857, 102100, 102113, 900913):
        return tuple(x / 6378137.0 * 180.0 / 3.141592653589793 for x in (le["xmin"], le["xmax"]))
    return None


def kind_of(item):
    text = words(item.get("title")) + " | " + words(item.get("name"))
    for k in PREDICATE["kind_order"]:
        if re.search(PREDICATE["kinds"][k]["title"], text, re.I):
            return k
    return None


def json_or_none(data):
    try:
        return json.loads(data)
    except (TypeError, ValueError):
        return None


def evaluate(item, inputs, cutoff_ms):
    """One candidate's eligibility from the search-result item and the stored inputs. Pure: the check reruns it on
    the archived bytes. inputs: {"service": json|None, "layer": json|None, "layer_id": int|None, "extent": json|None,
    "distinct": json|None, "errors": {name: text}}."""
    c = {k: {"pass": None, "detail": ""} for k in CRITERIA}
    mod = item.get("modified")
    c["cutoff"] = {"pass": isinstance(mod, (int, float)) and mod <= cutoff_ms,
                   "detail": f"modified {mod}, cutoff {cutoff_ms}"}
    kind = kind_of(item)
    c["family"] = {"pass": kind is not None,
                   "detail": f"names {kind}" if kind else "title and service name name no refinery, POL terminal or pipeline layer"}
    lic = plain(item.get("licenseInfo"))
    c["terms"] = {"pass": bool(lic), "detail": f"licenseInfo {len(lic)} characters" if lic else "licenseInfo empty"}
    k = PREDICATE["kinds"].get(kind) if kind else None
    layer, errors = inputs.get("layer"), inputs.get("errors") or {}
    fields = (layer or {}).get("fields") or []
    distinct = [f.get("attributes", {}) for f in ((inputs.get("distinct") or {}).get("features") or [])]
    src_vals = sorted({str(v) for d in distinct for kk, v in d.items() if norm(kk) == "source" and v not in (None, "")})
    per_vals = sorted({str(v) for d in distinct for kk, v in d.items() if norm(kk) == "period" and v not in (None, "")})
    text = " ".join([item.get("title") or "", item.get("snippet") or "", plain(item.get("description"))])
    text_asof = as_of_dates(text)
    data_asof = []
    for v in per_vals:
        data_asof += [d for d in as_of_dates(v) if d not in data_asof]
    credits = item.get("accessInformation") or ""
    eia_where = [w for w, s in (("credits", credits), ("source_values", " ".join(src_vals)))
                 if re.search(PREDICATE["eia"], s)]
    as_of = (text_asof or data_asof or [None])[0]
    c["lineage"] = {"pass": bool(eia_where) and as_of is not None,
                    "detail": ("EIA named in " + ", ".join(eia_where) if eia_where else "EIA named in neither credits nor Source values")
                    + "; " + (f"as of {as_of} ({'item text' if text_asof else 'Period values'})" if as_of else "no as-of date stated")}
    if k is None:
        c["consistent"] = {"pass": None, "detail": "not evaluated: no family"}
    else:
        why = []
        for name, j in (("service", inputs.get("service")), ("layer", layer)):
            if isinstance(j, dict) and "error" in j:
                e = j["error"]
                why.append(f"{name} answers error {e.get('code')} {e.get('message')}")
        why += [f"{n}: {t}" for n, t in sorted(errors.items())]
        if layer is None and not why:
            why.append("no layer named for the family")
        if not why:
            if layer.get("geometryType") != k["geometry"]:
                why.append(f"geometry {layer.get('geometryType')}, edition {k['geometry']}")
            miss = [s for s in k["fields"] if not has_field(fields, s)]
            if miss:
                why.append("fields missing: " + ", ".join(miss))
            bad_units = [s for s in k["unit_fields"] if has_field(fields, s)
                         and field_of(fields, s).get("type") not in PREDICATE["numeric_types"]]
            if bad_units:
                why.append("unit fields not numeric: " + ", ".join(bad_units))
            ext = lonlat_extent(inputs)
            ne = PREDICATE["national_extent"]
            if ext is None:
                why.append("extent unavailable")
            elif not (ext[0] <= ne["xmin_at_most"] and ext[1] >= ne["xmax_at_least"]):
                why.append(f"extent {ext[0]:.1f} to {ext[1]:.1f} degrees is not national")
            if len(per_vals) > 1:
                why.append(f"Period has {len(per_vals)} distinct values")
            months = {d[:7] for d in text_asof[:1] + data_asof}
            if len(months) > 1:
                why.append("as-of dates disagree: " + ", ".join(sorted(months)))
        c["consistent"] = {"pass": not why, "detail": "; ".join(why) or "geometry, fields, units, extent and as-of agree"}
    first = next((n for n in CRITERIA if c[n]["pass"] is not True), None)
    reason = None
    if first:
        num = {"cutoff": "cutoff", "family": "criterion 1 (family)", "terms": "criterion 2 (terms)",
               "lineage": "criterion 3 (lineage)", "consistent": "criterion 4 (consistent)"}[first]
        reason = f"{num}: {c[first]['detail']}"
    return {"item_id": item.get("id"), "kind": kind, "family": k["family"] if k else None,
            "criteria": c, "decision": "excluded" if first else "eligible", "reason": reason,
            "as_of": as_of, "edition": f"{kind}@{as_of}" if kind and as_of else None,
            "source_values": src_vals, "period_values": per_vals, "eia_credit": eia_where}


def owner_ref(owner, source):
    """An item owner is an ArcGIS username, often a person's e-mail address. Evidence in git keeps only its digest and
    where the archived name is (the item JSON in the quarantine store); the check re-derives the digest from there."""
    return {"digest": "blake3:" + fa.b3_bytes((owner or "").encode("utf-8")), "source": source, "field": "owner"}


def result_list_digest(results):
    lines = "".join(f"{r.get('id')}\t{r.get('modified')}\n" for r in sorted(results, key=lambda r: str(r.get("id"))))
    return "blake3:" + fa.b3_bytes(lines.encode())


def layer_urls(url, kind_pattern, service_json):
    """(service_url, layer_id) for the layer to judge: the item's own layer, or the service's layer named for the kind,
    or its only layer."""
    m = SERVICE_RE.match(url or "")
    if not m:
        return None, None
    if m.group(2) is not None:
        return m.group(1), int(m.group(2))
    lays = (service_json or {}).get("layers") or []
    named = [L for L in lays if re.search(kind_pattern, words(L.get("name")), re.I)]
    pick = named[0] if named else (lays[0] if len(lays) == 1 else None)
    return m.group(1), (pick.get("id") if pick else None)


# ── capture ──────────────────────────────────────────────────────────────────────────────────────────────────────
class Run:
    def __init__(self, a, store_dir, evidence):
        self.a, self.store_dir, self.ev = a, store_dir, evidence
        self.run_id = time.strftime("run-%Y%m%dT%H%M%SZ", time.gmtime()) + f"-{os.getpid()}"
        self.seq = 0
        self.files = {}
        self.logs = {n: open(os.path.join(evidence, n), "a", encoding="utf-8")
                     for n in ("capture.jsonl", "search.jsonl", "eligibility.jsonl")}
        self.cache = {}

    def write(self, log, **kw):
        self.seq += 1
        rec = {"utc": fa.utcnow(), "seq": self.seq, "run_id": self.run_id, "snapshot_id": SNAPSHOT,
               "source_id": SOURCE, **kw}
        self.logs[log].write(json.dumps(rec, sort_keys=True) + "\n")
        self.logs[log].flush()
        return rec

    def close(self):
        for fh in self.logs.values():
            fh.close()

    def put(self, path, data, part):
        h = fa.store(self.store_dir, data)
        prior = self.files.get(path)
        if prior and prior["blake3"] != h:
            fa.refuse(903, "path_reused_with_other_bytes", 5, path=path)
        self.files[path] = {"path": path, "blake3": h, "byte_len": len(data), "part": part}
        return h

    def get(self, url):
        if url in self.cache:
            return self.cache[url]
        time.sleep(self.a.delay)
        m, d = fa.fetch(url, timeout=self.a.timeout, attempts=self.a.attempts)
        self.cache[url] = (m, d)
        return m, d

    def take(self, url, path_stem, part, event="fetched", **kw):
        """Fetch one object and store it under a name that says what it is: .json when it parses, else .html when it
        looks like a page, else .bin. Returns (record, parsed-json-or-None)."""
        m, d = self.get(url)
        rec = {"url": url, "http_status": m.get("http_status"), "error": m.get("error"),
               "content_type": m.get("content_type"), "final_url": m.get("final_url")}
        j = None
        if d is not None:
            j = json_or_none(d)
            ext = ".json" if j is not None else (".html" if d[:600].lstrip().lower().startswith((b"<!doctype", b"<html", b"<"))
                                                else ".bin")
            path = path_stem + ext
            h = self.put(path, d, part)
            rec.update(path=path, blake3=h, byte_len=len(d))
        self.write("capture.jsonl", event=event, part=part, **rec, **kw)
        return rec, j


def query_url(layer_url, **params):
    return layer_url.rstrip("/") + "/query?" + urllib.parse.urlencode({"f": "json", **params})


def quarantine_dir(path):
    real = fa.valid_intake(path, create=True)
    mode = stat.S_IMODE(os.stat(real).st_mode)
    if mode & 0o077:
        if os.listdir(real):
            fa.refuse("FE-37", "quarantine_not_private", 2, store=real, mode=oct(mode),
                      hint="the quarantine store is read by the rights-review role only: mode 0700")
        os.chmod(real, 0o700)
    return real


def freeze_layer(run, prefix, part, layer_url, layer_json):
    """Every feature of one layer by object id, reconciled with the count and the id list."""
    objs = []
    rc, cj = run.take(query_url(layer_url, where="1=1", returnCountOnly="true"), f"{prefix}/count", part)
    ri, ij = run.take(query_url(layer_url, where="1=1", returnIdsOnly="true"), f"{prefix}/ids", part)
    objs += [r["path"] for r in (rc, ri) if r.get("path")]
    count = (cj or {}).get("count")
    ids = sorted((ij or {}).get("objectIds") or [])
    oid_field = (ij or {}).get("objectIdFieldName") or (layer_json or {}).get("objectIdField") or "OBJECTID"
    got, problems = [], []
    for i in range(0, len(ids), run.a.batch):
        chunk = ids[i:i + run.a.batch]
        rb, bj = run.take(query_url(layer_url, objectIds=",".join(map(str, chunk)), outFields="*", returnGeometry="true"),
                          f"{prefix}/features-{i // run.a.batch:04d}", part)
        if rb.get("path"):
            objs.append(rb["path"])
        feats = (bj or {}).get("features")
        if feats is None:
            problems.append(f"batch {i // run.a.batch}: {rb.get('error') or (bj or {}).get('error') or 'no features'}")
            continue
        oids = sorted(f.get("attributes", {}).get(oid_field) for f in feats)
        if oids != chunk:
            problems.append(f"batch {i // run.a.batch}: answered {len(oids)} of {len(chunk)} requested ids")
        got += oids
    if not isinstance(count, int):
        problems.append("count unavailable")
    elif count != len(ids) or sorted(got) != ids:
        problems.append(f"count {count}, ids {len(ids)}, features {len(got)}")
    return {"objects": objs, "feature_count": len(got), "count": count, "id_count": len(ids),
            "object_id_field": oid_field, "reconciled": not problems, "reconcile_problems": problems}


def cmd_capture(a):
    bud = fa.declared_budget(a)
    store_dir = quarantine_dir(a.quarantine_intake)
    os.makedirs(a.evidence, exist_ok=True)
    if os.path.exists(os.path.join(a.evidence, "handoff.json")):
        fa.refuse(902, "handoff_exists", 2, evidence=a.evidence,
                  hint="a handoff bundle is never rewritten: move the evidence directory aside for a new run")
    queries = QUERIES
    if a.queries_file:
        with open(a.queries_file, encoding="utf-8") as fh:
            queries = json.load(fh)
    tools = fa.tool_versions()
    tools["capturer"] = "scripts/archive/eia_atlas_capture.py"
    tools["capturer_blake3"] = fa.b3_files([os.path.abspath(__file__)])[os.path.abspath(__file__)]
    run = Run(a, store_dir, a.evidence)
    run.write("capture.jsonl", event="capture_start", bead=BEAD, store="file://" + store_dir, budget=bud, tools=tools)

    # 1  the official route: whatever it answers is recorded
    probes = []
    for suffix, stem in (("", "probe/featureserver22"), ("?f=json", "probe/featureserver22-f-json"),
                         ("/query?" + urllib.parse.urlencode({"where": "1=1", "returnCountOnly": "true", "f": "json"}),
                          "probe/featureserver22-count")):
        rec, j = run.take(a.official + suffix, stem, "probe", event="probe")
        rec["arcgis_error"] = (j or {}).get("error") if isinstance(j, dict) else None
        probes.append(rec)
    official_layer = json_or_none(_bytes_of(run, probes[1]))
    official_live = isinstance(official_layer, dict) and "error" not in official_layer and bool(official_layer.get("fields"))

    # terms: EIA's copyright and reuse page is the upstream terms snapshot
    trec, _ = run.take(a.eia_terms, "terms/eia-copyrights-reuse", "terms", event="terms")
    terms_snapshot = {"url": a.eia_terms, "path": trec.get("path"), "blake3": trec.get("blake3"),
                      "http_status": trec.get("http_status")}

    # 2  predicate and plan, digested before the first query
    pred_h = run.put("eligibility/predicate.json", canon(PREDICATE), "eligibility")
    cutoff_utc = fa.utcnow()
    plan = {"bead": BEAD, "scope": "ArcGIS Online public items, anonymous search", "search_api": a.search_api,
            "type_filter": TYPE_FILTER.strip(), "page_size": a.page_size, "sort": "created asc",
            "queries": queries, "cutoff_utc": cutoff_utc, "predicate": "blake3:" + pred_h,
            "selection": "only from the logged result lists; candidates de-duplicated by item id in query order"}
    plan_h = run.put("search/plan.json", canon(plan), "search")
    run.write("capture.jsonl", event="search_plan", plan_path="search/plan.json", plan_blake3=plan_h,
              cutoff_utc=cutoff_utc, predicate_blake3=pred_h, queries=len(queries))

    # 3  the queries, page by page
    def search(q, prefix):
        pages, results, total, start, n = [], [], None, 1, 0
        while True:
            url = a.search_api + "?" + urllib.parse.urlencode({"q": q["q"] + TYPE_FILTER, "f": "json", "num": a.page_size,
                                                                "start": start, "sortField": "created", "sortOrder": "asc"})
            if prefix == "search":
                m, d = run.get(url)
            else:  # the re-run never reads the cache
                time.sleep(a.delay)
                m, d = fa.fetch(url, timeout=a.timeout, attempts=a.attempts)
            j = json_or_none(d)
            if d is None or not isinstance(j, dict) or "results" not in j:
                pages.append({"url": url, "http_status": m.get("http_status"), "error": m.get("error") or "not a result page"})
                break
            path = f"{prefix}/{q['id']}-p{n:03d}.json"
            pages.append({"url": url, "path": path, "blake3": run.put(path, d, prefix), "byte_len": len(d)})
            results += j["results"]
            total = j.get("total")
            n += 1
            nxt = j.get("nextStart", -1)
            if not j["results"] or not isinstance(nxt, int) or nxt <= start or n >= a.max_pages:
                break
            start = nxt
        return pages, results, total

    logged = {}
    for q in queries:
        pages, results, total = search(q, "search")
        logged[q["id"]] = results
        run.write("search.jsonl", event="search_query", query_id=q["id"], q=q["q"] + TYPE_FILTER, kinds=q["kinds"],
                  pages=pages, total=total, result_count=len(results), result_list_digest=result_list_digest(results),
                  complete=all("path" in p for p in pages) and (total is None or len(results) >= total))
    slog = run_lines(os.path.join(a.evidence, "search.jsonl"), run.run_id)
    candidates = {}
    for q in queries:
        for r in logged[q["id"]]:
            candidates.setdefault(r["id"], r)
    run.write("capture.jsonl", event="search_log", search_log_blake3=fa.b3_bytes(slog), queries=len(queries),
              candidates=len(candidates))

    # 4  eligibility, from stored inputs
    cutoff_ms = utc_ms(cutoff_utc)
    rows = []
    for iid, item in candidates.items():
        inputs, refs = {"errors": {}}, {}
        kind = kind_of(item)
        pre = evaluate(item, inputs, cutoff_ms)
        if kind and pre["criteria"]["cutoff"]["pass"] and item.get("url"):
            k = PREDICATE["kinds"][kind]
            svc_url, _ = layer_urls(item["url"], k["title"], None)
            if svc_url is None:
                inputs["errors"]["service"] = f"url is not a feature service: {item['url']}"
            else:
                rs, sj = run.take(svc_url + "?f=json", f"candidates/{iid}/service", f"candidate:{iid}")
                refs["service"] = rs
                inputs["service"] = sj
                if sj is None:
                    inputs["errors"]["service"] = rs.get("error") or "service answer is not JSON"
                elif "error" not in sj:
                    _, lid = layer_urls(item["url"], k["title"], sj)
                    inputs["layer_id"] = lid
                    if lid is not None:
                        lu = f"{svc_url}/{lid}"
                        rl, lj = run.take(lu + "?f=json", f"candidates/{iid}/layer", f"candidate:{iid}")
                        refs["layer"], inputs["layer"] = rl, lj
                        if lj is None:
                            inputs["errors"]["layer"] = rl.get("error") or "layer answer is not JSON"
                        elif "error" not in lj:
                            re_, ej = run.take(query_url(lu, where="1=1", returnExtentOnly="true", outSR="4326"),
                                               f"candidates/{iid}/extent", f"candidate:{iid}")
                            refs["extent"], inputs["extent"] = re_, ej
                            dfields = [f["name"] for f in lj.get("fields") or [] if norm(f.get("name")) in ("source", "period")]
                            if dfields:
                                rd, dj = run.take(query_url(lu, where="1=1", outFields=",".join(dfields),
                                                            returnDistinctValues="true", returnGeometry="false"),
                                                  f"candidates/{iid}/distinct", f"candidate:{iid}")
                                refs["distinct"], inputs["distinct"] = rd, dj
        elif kind and pre["criteria"]["cutoff"]["pass"]:
            inputs["errors"]["service"] = "item has no service url"
        row = evaluate(item, inputs, cutoff_ms)
        row.update(owner=owner_ref(item.get("owner"), "search page (search/<query>-p<n>.json)"),
                   title=item.get("title"), url=item.get("url"),
                   layer_id=inputs.get("layer_id"), input_errors=inputs["errors"],
                   inputs={n: {kk: r.get(kk) for kk in ("path", "blake3", "http_status", "error", "url")} for n, r in refs.items()},
                   points_to_official=bool(item.get("url")) and urllib.parse.urlsplit(item["url"]).path.startswith(
                       urllib.parse.urlsplit(a.official).path.rsplit("/FeatureServer", 1)[0]))
        rows.append(run.write("eligibility.jsonl", event="eligibility", **row))

    # 5  freeze each eligible mirror (and the official layer, if it answers)
    freezes = []
    if official_live:
        fz = freeze_layer(run, "official/featureserver22", "official", a.official, official_layer)
        freezes.append({"official": True, "item_id": None, "kind": "refinery", "family": "refinery",
                        "owner": {"name": "U.S. Energy Information Administration", "source": "the publisher's own route"},
                        "service_url": a.official.rsplit("/", 1)[0],
                        "layer_ids": [int(a.official.rsplit("/", 1)[1])], "as_of": None,
                        "schema": [{"name": f.get("name"), "type": f.get("type"), "alias": f.get("alias")}
                                   for f in official_layer.get("fields", [])],
                        "attribution": "U.S. Energy Information Administration (the publisher's own route)",
                        "terms": terms_snapshot, "lineage": {"edition": "official route", "source_form": "EIA-820"},
                        "objects": [probes[1]["path"]] + fz["objects"], **{k: fz[k] for k in fz if k != "objects"}})
        run.write("capture.jsonl", event="freeze", part="official", item_id=None, reconciled=fz["reconciled"])
    for row in rows:
        if row["decision"] != "eligible":
            continue
        iid = row["item_id"]
        k = PREDICATE["kinds"][row["kind"]]
        ri, ij = run.take(f"{a.content_api}/{iid}?f=json", f"mirrors/{iid}/item", f"mirror:{iid}")
        lic = (ij or candidates[iid]).get("licenseInfo") or ""
        th = run.put(f"mirrors/{iid}/terms.html", lic.encode("utf-8"), f"mirror:{iid}")
        layer = json_or_none(_bytes_of(run, row["inputs"]["layer"]))
        svc_url, _ = layer_urls(row["url"], k["title"], None)
        fz = freeze_layer(run, f"mirrors/{iid}", f"mirror:{iid}", f"{svc_url}/{row['layer_id']}", layer)
        rec = {"official": False, "item_id": iid, "kind": row["kind"], "family": row["family"],
               "owner": owner_ref((ij or candidates[iid]).get("owner"), f"mirrors/{iid}/item.json"),
               "title": row["title"], "service_url": svc_url, "layer_ids": [row["layer_id"]],
               "as_of": row["as_of"], "edition": row["edition"],
               "schema": [{"name": f.get("name"), "type": f.get("type"), "alias": f.get("alias")}
                          for f in layer.get("fields", [])],
               "geometry_type": layer.get("geometryType"),
               "attribution": candidates[iid].get("accessInformation") or ("Source field: " + "; ".join(row["source_values"])),
               "terms": {"path": f"mirrors/{iid}/terms.html", "blake3": th},
               "lineage": {"eia_credit": row["eia_credit"], "source_values": row["source_values"],
                           "period_values": row["period_values"], "as_of": row["as_of"],
                           "edition": row["edition"], "expected_form": k["source_form"]},
               "eligibility_seq": row["seq"],
               "objects": [p for p in (ri.get("path"), f"mirrors/{iid}/terms.html", row["inputs"]["service"]["path"],
                                        row["inputs"]["layer"]["path"], row["inputs"].get("extent", {}).get("path"),
                                        row["inputs"].get("distinct", {}).get("path")) if p] + fz["objects"],
               **{kk: fz[kk] for kk in fz if kk != "objects"}}
        rec["freeze_digest"] = "blake3:" + fa.b3_bytes(canon(rec))
        freezes.append(rec)
        run.write("capture.jsonl", event="freeze", part=f"mirror:{iid}", item_id=iid, kind=row["kind"],
                  edition=row["edition"], feature_count=fz["feature_count"], reconciled=fz["reconciled"],
                  freeze_digest=rec["freeze_digest"], eligibility_seq=row["seq"])

    # 6  re-run the logged queries
    for q in queries:
        pages, results, total = search(q, "search-rerun")
        old = {r["id"] for r in logged[q["id"]]}
        new = {r["id"] for r in results}
        d0, d1 = result_list_digest(logged[q["id"]]), result_list_digest(results)
        run.write("capture.jsonl", event="search_rerun", query_id=q["id"], logged_digest=d0, rerun_digest=d1,
                  equal=d0 == d1, added=sorted(new - old), removed=sorted(old - new), pages=pages)

    # 7  coverage and the handoff
    kinds = {}
    for kname in PREDICATE["kind_order"]:
        held = [f for f in freezes if f["kind"] == kname and f["reconciled"]]
        attempted = [r["item_id"] for r in rows if r["kind"] == kname]
        entry = {"family": PREDICATE["kinds"][kname]["family"], "status": "held" if held else "SOURCE_GONE",
                 "mirrors": [f for f in freezes if f["kind"] == kname], "receipt": None}
        if not held:
            entry["receipt"] = {
                "status": "SOURCE_GONE", "kind": kname, "attempted_mirrors": attempted,
                "official_route": {"url": a.official, "observed": [{k_: p.get(k_) for k_ in ("url", "http_status", "arcgis_error", "blake3")}
                                                                   for p in probes]},
                "queries": [q["id"] for q in queries if kname in q["kinds"]],
                "reasons": {r["item_id"]: r["reason"] for r in rows if r["kind"] == kname and r["decision"] != "eligible"}
                | {f["item_id"]: "freeze not reconciled: " + "; ".join(f["reconcile_problems"])
                   for f in freezes if f["kind"] == kname and not f["reconciled"]}}
            run.write("capture.jsonl", event="SOURCE_GONE", part=kname, kind=kname, mirror=attempted,
                      official_route=a.official)
        kinds[kname] = entry
    fams = {}
    for fam, ks in PREDICATE["families"].items():
        st = [kinds[k_]["status"] for k_ in ks]
        fams[fam] = {"kinds": ks, "status": "held" if all(s == "held" for s in st)
                     else ("SOURCE_GONE" if all(s == "SOURCE_GONE" for s in st) else "partial")}
    allst = [kinds[k_]["status"] for k_ in kinds]
    child = "Captured" if all(s == "held" for s in allst) else ("SourceGone" if all(s == "SOURCE_GONE" for s in allst) else "Partial")
    elig_bytes = run_lines(os.path.join(a.evidence, "eligibility.jsonl"), run.run_id)
    files = sorted(run.files.values(), key=lambda f: f["path"])
    bundle = {
        "bead": BEAD, "parent": PARENT, "snapshot_id": SNAPSHOT, "source_ids": [SOURCE], "run_id": run.run_id,
        "role": "child manifest and evidence for BD-008's WK0-05 row (BD-008 writes the row)",
        "retrieved_utc": cutoff_utc, "store": "file://" + store_dir, "rights": RIGHTS, "terms_snapshot": terms_snapshot,
        "probe": probes, "official_live": official_live,
        "search": {"plan": {"path": "search/plan.json", "blake3": plan_h}, "cutoff_utc": cutoff_utc,
                   "queries": len(queries), "candidates": len(candidates)},
        "predicate": {"path": "eligibility/predicate.json", "blake3": pred_h},
        "eligibility": {"rows": len(rows), "eligible": sum(r["decision"] == "eligible" for r in rows),
                        "excluded": sum(r["decision"] != "eligible" for r in rows), "log_blake3": fa.b3_bytes(elig_bytes)},
        "kinds": kinds, "families": fams, "child_status": child,
        "qualification": "none asserted: every frozen layer is a third-party copy (§49.9), held as a mirror with its lineage",
        "files": files, "file_count": len(files), "byte_total": sum(f["byte_len"] for f in files),
        "manifest": fa.manifest_digest(files), "budget": bud, "tools": tools}
    manifest_text = fa.canonical_manifest(files).encode()
    bundle["manifest_object"] = "blake3:" + fa.store(store_dir, manifest_text)
    run.write("capture.jsonl", event="capture_end", child_status=child, files=len(files),
              bytes=bundle["byte_total"], manifest=bundle["manifest"],
              kinds={k_: v["status"] for k_, v in kinds.items()})
    run.close()
    fa.write_text_atomic(os.path.join(a.evidence, "handoff.json"), json.dumps(bundle, indent=1, sort_keys=True) + "\n")
    print(json.dumps({"child_status": child, "kinds": {k_: v["status"] for k_, v in kinds.items()},
                      "eligible": bundle["eligibility"]["eligible"], "candidates": len(candidates),
                      "files": len(files), "bytes": bundle["byte_total"], "manifest": bundle["manifest"]}, sort_keys=True))
    return 0


def utc_ms(utc):
    return calendar.timegm(time.strptime(utc, "%Y-%m-%dT%H:%M:%SZ")) * 1000


def run_lines(path, run_id):
    """The bytes of one run's lines in an append-only log (earlier runs' lines are not part of its digest)."""
    out = b""
    with open(path, "rb") as fh:
        for line in fh:
            j = json_or_none(line)
            if isinstance(j, dict) and j.get("run_id") == run_id:
                out += line.rstrip(b"\n") + b"\n"
    return out


def _bytes_of(run, rec):
    if not rec or not rec.get("blake3"):
        return None
    with open(fa.blob_path(run.store_dir, rec["blake3"]), "rb") as fh:
        return fh.read()


# ── check ────────────────────────────────────────────────────────────────────────────────────────────────────────
def read_jsonl(path, run_id):
    out = []
    if os.path.exists(path):
        with open(path, encoding="utf-8") as fh:
            for line in fh:
                if line.strip():
                    rec = json.loads(line)
                    if rec.get("run_id") == run_id:
                        out.append(rec)
    return out


def cmd_check(a):
    store_dir = fa.valid_intake(a.quarantine_intake, create=False)
    hp = a.handoff or os.path.join(a.evidence, "handoff.json")
    problems, digest_problems = [], []
    with open(hp, encoding="utf-8") as fh:
        h = json.load(fh)
    files = h.get("files") or []
    by_path = {f["path"]: f for f in files}

    def blob(path):
        f = by_path.get(path)
        if not f:
            return None
        p = fa.blob_path(store_dir, f["blake3"])
        if not os.path.exists(p):
            return None
        with open(p, "rb") as fh_:
            return fh_.read()

    def js(path):
        return json_or_none(blob(path)) if path else None

    # manifest and objects
    if fa.manifest_digest(files) != h.get("manifest"):
        digest_problems.append("manifest digest does not match the file list")
    if (len(files), sum(f["byte_len"] for f in files)) != (h.get("file_count"), h.get("byte_total")):
        problems.append("file count or byte total does not match the file list")
    hashes = fa.b3_files([fa.blob_path(store_dir, f["blake3"]) for f in files])
    typed = 0
    for f in files:
        p = fa.blob_path(store_dir, f["blake3"])
        if hashes.get(p) != f["blake3"]:
            digest_problems.append(f"digest_mismatch: {f['path']}")
            continue
        if os.path.getsize(p) != f["byte_len"]:
            digest_problems.append(f"byte length mismatch: {f['path']}")
        with open(p, "rb") as fh_:
            why = fa.served_type(f["path"], fh_.read(2048))
        if why:
            problems.append(f"served_type_mismatch: {f['path']}: {why}")
        else:
            typed += 1
        if f["path"].endswith(".json") and json_or_none(blob(f["path"])) is None:
            problems.append(f"not JSON: {f['path']}")

    # terms and rights
    ts = h.get("terms_snapshot") or {}
    if not ts.get("path") or by_path.get(ts["path"], {}).get("blake3") != ts.get("blake3"):
        problems.append("terms_snapshot missing: EIA copyright and reuse page not archived")
    rights = h.get("rights") or {}
    if rights.get("appendix_i_row") != RIGHTS["appendix_i_row"] or rights.get("d10_v2_rights") != RIGHTS["d10_v2_rights"]:
        problems.append("rights link missing: Appendix I SRC:EIA-25 row and D10-v2 Rights cell A/RA {at,tu}")
    if not str(h.get("store", "")).startswith("file://") or "quarantine" not in rights.get("capture_mode", ""):
        problems.append("store is not the quarantine store (FE-37: tu bytes are quarantine-only)")

    # probe
    probes = h.get("probe") or []
    if not probes:
        problems.append("probe record missing for the official FeatureServer route")
    for p in probes:
        if p.get("http_status") == 200 and not p.get("path"):
            problems.append(f"probe record claims HTTP 200 without archived bytes: {p.get('url')}")
        if p.get("path"):
            f = by_path.get(p["path"])
            if not f or f["blake3"] != p.get("blake3"):
                problems.append(f"probe body not in the manifest with the logged digest: {p.get('url')}")
            else:
                j = js(p["path"])
                err = j.get("error") if isinstance(j, dict) else None
                if err != p.get("arcgis_error"):
                    problems.append(f"probe record's error does not match its archived body: {p.get('url')}")
    live = False
    if len(probes) > 1 and probes[1].get("path"):
        lj = js(probes[1]["path"])
        live = isinstance(lj, dict) and "error" not in lj and bool(lj.get("fields"))
    if bool(h.get("official_live")) != live:
        problems.append("official_live does not match the archived probe body")

    # order
    run_id = h.get("run_id")
    cap = read_jsonl(os.path.join(a.evidence, "capture.jsonl"), run_id)
    srch = read_jsonl(os.path.join(a.evidence, "search.jsonl"), run_id)
    elig = read_jsonl(os.path.join(a.evidence, "eligibility.jsonl"), run_id)
    plan_ev = [e for e in cap if e["event"] == "search_plan"]
    slog_ev = [e for e in cap if e["event"] == "search_log"]
    plan = js("search/plan.json")
    if len(plan_ev) != 1 or not isinstance(plan, dict):
        problems.append("search plan missing or logged more than once")
        plan = plan or {}
    else:
        pe = plan_ev[0]
        if pe["plan_blake3"] != h["search"]["plan"]["blake3"] or by_path.get("search/plan.json", {}).get("blake3") != pe["plan_blake3"]:
            problems.append("search plan digest differs between log, handoff and store")
        if any(s["seq"] < pe["seq"] or s["utc"] < pe["utc"] for s in srch):
            problems.append("a query ran before the search plan was digested")
        if plan.get("cutoff_utc") != pe.get("cutoff_utc") or any(s["utc"] < plan.get("cutoff_utc", "") for s in srch):
            problems.append("search cutoff is not the plan's UTC, or a query predates it")
    if plan.get("predicate") != predicate_digest() or h.get("predicate", {}).get("blake3") != predicate_digest().split(":", 1)[1]:
        problems.append("eligibility predicate differs from the one in the plan (predicate changed since capture)")
    if len(slog_ev) != 1:
        problems.append("search log digest missing")
        se = {"seq": 10 ** 9, "utc": "9999"}
    else:
        se = slog_ev[0]
        if fa.b3_bytes(run_lines(os.path.join(a.evidence, "search.jsonl"), run_id)) != se["search_log_blake3"]:
            problems.append("search.jsonl does not match its logged digest")
        if any(s["seq"] > se["seq"] for s in srch):
            problems.append("a query was logged after the search log was digested")
    for r in elig:
        if r["seq"] < se["seq"] or r["utc"] < se["utc"]:
            problems.append(f"selection before the search log was digested: {r.get('item_id')}")

    # search lists, from the archived pages
    candidates, qids = {}, [q["id"] for q in plan.get("queries", [])]
    srec = {s["query_id"]: s for s in srch}
    for qid in qids:
        s = srec.get(qid)
        if not s:
            problems.append(f"query {qid} has no search record")
            continue
        res = []
        for pg in s.get("pages", []):
            if pg.get("path"):
                j = js(pg["path"])
                if not isinstance(j, dict):
                    problems.append(f"search page unreadable: {pg['path']}")
                    continue
                res += j.get("results", [])
        if result_list_digest(res) != s["result_list_digest"] or len(res) != s["result_count"]:
            problems.append(f"query {qid}: logged result list does not match its archived pages")
        for r in res:
            candidates.setdefault(r["id"], r)

    # eligibility, recomputed
    cutoff_ms = utc_ms(plan.get("cutoff_utc", "1970-01-01T00:00:00Z"))
    rows = {}
    for r in elig:
        if r.get("item_id") in rows:
            problems.append(f"candidate judged twice: {r['item_id']}")
        rows[r.get("item_id")] = r
    if set(rows) != set(candidates):
        problems.append(f"eligibility rows {len(rows)} do not match the logged candidates {len(candidates)}")
    for iid, item in candidates.items():
        r = rows.get(iid)
        if not r:
            continue
        ins = r.get("inputs") or {}
        inputs = {"errors": dict(r.get("input_errors") or {}), "layer_id": r.get("layer_id")}
        for n in ("service", "layer", "extent", "distinct"):
            if n in ins:
                if ins[n].get("path"):
                    if by_path.get(ins[n]["path"], {}).get("blake3") != ins[n].get("blake3"):
                        problems.append(f"{iid}: input {n} not archived with its logged digest")
                    inputs[n] = js(ins[n]["path"])
                else:
                    inputs[n] = None
        e = evaluate(item, inputs, cutoff_ms)
        got = (r.get("decision"), r.get("reason"), r.get("kind"), r.get("as_of"),
               {k: v["pass"] for k, v in (r.get("criteria") or {}).items()})
        want = (e["decision"], e["reason"], e["kind"], e["as_of"], {k: v["pass"] for k, v in e["criteria"].items()})
        if got != want:
            problems.append(f"{iid}: eligibility row does not follow from the archived inputs")
        if (r.get("owner") or {}).get("digest") != owner_ref(item.get("owner"), "")["digest"]:
            problems.append(f"{iid}: owner digest does not match the archived search page")
        if r.get("decision") == "excluded" and not r.get("reason"):
            problems.append(f"{iid}: excluded without a reason")

    # freezes
    kinds = h.get("kinds") or {}
    frozen = {}
    for kname, entry in kinds.items():
        for fz in entry.get("mirrors", []):
            if fz.get("official"):
                continue
            frozen[fz.get("item_id")] = fz
            miss = [k for k in ("owner", "item_id", "layer_ids", "as_of", "schema", "attribution", "terms", "lineage")
                    if not fz.get(k)]
            if miss:
                problems.append(f"freeze record {fz.get('item_id')} missing: " + ", ".join(miss))
                continue
            r = rows.get(fz["item_id"])
            if not r or r.get("decision") != "eligible":
                problems.append(f"freeze of a candidate that is not eligible: {fz['item_id']}")
                continue
            if fz.get("eligibility_seq") != r["seq"] or not any(
                    e["event"] == "freeze" and e.get("item_id") == fz["item_id"] and e["seq"] > r["seq"] for e in cap):
                problems.append(f"{fz['item_id']}: freeze not logged after its eligibility row")
            body = dict(fz)
            body.pop("freeze_digest", None)
            if "blake3:" + fa.b3_bytes(canon(body)) != fz.get("freeze_digest"):
                problems.append(f"{fz['item_id']}: freeze digest does not match its record")
            if fz["as_of"] != r["as_of"] or fz["kind"] != r["kind"]:
                problems.append(f"{fz['item_id']}: freeze edition differs from its eligibility row")
            lay = js(r["inputs"]["layer"]["path"]) or {}
            if [s["name"] for s in fz["schema"]] != [f_.get("name") for f_ in lay.get("fields", [])]:
                problems.append(f"{fz['item_id']}: frozen schema differs from the archived layer")
            item_j = js(f"mirrors/{fz['item_id']}/item.json") or candidates.get(fz["item_id"], {})
            if not isinstance(fz["owner"], dict) or fz["owner"].get("digest") != owner_ref(item_j.get("owner"), "")["digest"]:
                problems.append(f"{fz['item_id']}: owner digest does not match the archived item")
            if blob(fz["terms"]["path"]) != (item_j.get("licenseInfo") or "").encode("utf-8"):
                problems.append(f"{fz['item_id']}: terms object differs from the item's licenseInfo")
            cnt = (js(f"mirrors/{fz['item_id']}/count.json") or {}).get("count")
            ids = sorted((js(f"mirrors/{fz['item_id']}/ids.json") or {}).get("objectIds") or [])
            oidf = fz.get("object_id_field")
            feats = []
            for p in sorted(x for x in fz.get("objects", []) if re.search(r"/features-\d{4}\.json$", x)):
                feats += [f_.get("attributes", {}).get(oidf) for f_ in (js(p) or {}).get("features", [])]
            ok = isinstance(cnt, int) and cnt == len(ids) == len(feats) and sorted(feats) == ids
            if ok != bool(fz.get("reconciled")) or (fz.get("reconciled") and fz.get("feature_count") != len(feats)):
                problems.append(f"{fz['item_id']}: feature reconciliation does not match the archived batches")
            for p in fz.get("objects", []):
                if p not in by_path:
                    problems.append(f"{fz['item_id']}: frozen object not in the manifest: {p}")
    for iid, r in rows.items():
        if r.get("decision") == "eligible" and iid not in frozen:
            problems.append(f"eligible candidate has no freeze record: {iid}")

    # coverage
    for fam, ks in PREDICATE["families"].items():
        if fam not in (h.get("families") or {}):
            problems.append(f"family missing from the handoff: {fam}")
    for kname in PREDICATE["kind_order"]:
        entry = kinds.get(kname)
        attempted = sorted(iid for iid, r in rows.items() if r.get("kind") == kname)
        if not entry:
            problems.append(f"layer kind missing from the handoff: {kname} (neither held mirrors nor a SOURCE_GONE receipt)")
            continue
        held = [f for f in entry.get("mirrors", []) if f.get("reconciled")]
        if entry.get("status") == "held":
            if not held:
                problems.append(f"{kname}: held with no reconciled mirror (never an empty Captured)")
        elif entry.get("status") == "SOURCE_GONE":
            rc = entry.get("receipt") or {}
            if not rc:
                problems.append(f"{kname}: SOURCE_GONE without a receipt")
            elif sorted(rc.get("attempted_mirrors") or []) != attempted:
                problems.append(f"{kname}: receipt does not name the attempted mirrors ({len(attempted)} attempted)")
            if held:
                problems.append(f"{kname}: SOURCE_GONE although a mirror is held")
            if not any(e["event"] == "SOURCE_GONE" and e.get("kind") == kname for e in cap):
                problems.append(f"{kname}: SOURCE_GONE receipt not logged")
        else:
            problems.append(f"{kname}: unknown status {entry.get('status')}")
    sts = [kinds.get(k, {}).get("status") for k in PREDICATE["kind_order"]]
    want_child = "Captured" if all(s == "held" for s in sts) else ("SourceGone" if all(s == "SOURCE_GONE" for s in sts) else "Partial")
    if h.get("child_status") != want_child:
        problems.append(f"child_status {h.get('child_status')} does not follow from coverage ({want_child})")

    # metamorphic re-run
    reruns = {e["query_id"]: e for e in cap if e["event"] == "search_rerun"}
    for qid in qids:
        e = reruns.get(qid)
        if not e:
            problems.append(f"query {qid} was not re-run")
        elif e["equal"] != (e["logged_digest"] == e["rerun_digest"]) or (e["equal"] and (e["added"] or e["removed"])):
            problems.append(f"query {qid}: re-run record is inconsistent")

    code = 8 if digest_problems else (5 if problems else 0)
    out = {"check": CHECK_NAME, "bead": BEAD, "snapshot_id": SNAPSHOT, "run_id": run_id,
           "child_status": h.get("child_status"), "kinds": {k: kinds.get(k, {}).get("status") for k in PREDICATE["kind_order"]},
           "candidates": len(candidates), "eligible": sum(r.get("decision") == "eligible" for r in rows.values()),
           "frozen": len(frozen), "objects_verified": len(files) - len(digest_problems), "objects_type_verified": typed,
           "manifest": h.get("manifest"), "problems": digest_problems + problems, "exit": code}
    text = json.dumps(out, indent=1, sort_keys=True) + "\n"
    if a.output:
        fa.write_text_atomic(a.output, text)
        print("output blake3:" + fa.b3_bytes(text.encode()))
    print(text, end="")
    return code


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sub = ap.add_subparsers(dest="cmd", required=True)
    c = sub.add_parser("capture")
    c.add_argument("--quarantine-intake", required=True)
    c.add_argument("--evidence", required=True)
    c.add_argument("--official", default=OFFICIAL)
    c.add_argument("--search-api", default=SEARCH_API)
    c.add_argument("--content-api", default=CONTENT_API)
    c.add_argument("--eia-terms", default=EIA_TERMS)
    c.add_argument("--queries-file")
    c.add_argument("--page-size", type=int, default=100)
    c.add_argument("--max-pages", type=int, default=20)
    c.add_argument("--batch", type=int, default=200)
    c.add_argument("--delay", type=float, default=0.25)
    c.add_argument("--timeout", type=float, default=90)
    c.add_argument("--attempts", type=int, default=3)
    c.add_argument("--cores")
    c.add_argument("--mem-gb")
    c.add_argument("--wall-min")
    k = sub.add_parser("check")
    k.add_argument("--quarantine-intake", required=True)
    k.add_argument("--evidence", required=True)
    k.add_argument("--handoff")
    k.add_argument("--output")
    a = ap.parse_args(argv)
    try:
        return cmd_capture(a) if a.cmd == "capture" else cmd_check(a)
    except fa.Refusal as e:
        return e.code


if __name__ == "__main__":
    sys.exit(main())
