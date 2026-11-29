#!/usr/bin/env python3
"""Generate Appendix I rows from planning/research/R5_public_data_catalog.csv.

CSV-derived columns (id, dataset, form, publisher, grain, cadence, lag, history, status, priority, verification) are
copied mechanically (truncated at a word boundary). The Rights and FORL-consumer columns are D10 DESIGN assignments
encoded below (classifier D10-v1), so the counts reproduce (DR-X1-17).
Usage: python3 -I gen_appendix_i.py <csv> <out_md> <out_stats>
"""
import collections
import csv
import re
import sys

# ---------------------------------------------------------------- rights (D10-v1, DESIGN, fail-closed)
# cell = (tier, right, obligations)
#   tier: A, B, C, D, '-' (no data)
#   right: RA RedistributableWithAttribution | FR FetchAtRunOnlyNoBundle | SA ShareAlikeIsolatedStore
#          IM InternalMetricsOnlyNoBytes | RO ReferenceOnlyNoDerivedFit | PN PrivateNoEgress | '-' none
#   obligations: at attribution/citation, k key/registration/login, 3p third-party values inside,
#                nc non-commercial, sa share-alike, cp copyright with no open licence, tu terms unverified,
#                nd no derived redistribution
R = {}


def put(ids, tier, right, obl):
    for i in ids:
        R[i] = (tier, right, obl)


def rng(prefix, a, b, skip=()):
    return [f"{prefix}-{n:02d}" for n in range(a, b + 1) if n not in skip]


put(rng("EIA", 1, 30), "A", "RA", "at,k")
put(["EIA-15", "EIA-16", "EIA-28"], "B", "FR", "3p,at")
put(["EIA-25"], "A", "RA", "at,tu")            # Atlas withdrawn; mirror copies carry mirror terms
put(rng("FED", 1, 42), "A", "RA", "")
put(["FED-02"], "A", "RA", "at")                # raw FERC PD; PUDL outputs CC-BY-4.0 (check) -> carry 'at'
put(["FED-06"], "A", "RA", "tu")                # tariff text authored by carriers
put(["FED-11"], "B", "FR", "cp")                # NPMS: viewer output only, GIS restricted
put(["FED-12", "FED-15", "FED-16", "FED-17", "FED-36"], "A", "RA", "k")
put(["FED-38"], "A", "RA", "at,k,3p")
put(["FED-41"], "C", "IM", "3p")                # CME
put(["FED-42"], "A", "RA", "k")                 # fair access, declared User-Agent
put(rng("EPA", 1, 35), "A", "RA", "")
put(["EPA-29", "EPA-30"], "A", "RA", "k")
put(["EPA-31"], "B", "FR", "cp")                # RMP: OCA access limits by statute (CSISSFRRA)
put(["EPA-34"], "A", "RA", "k,3p")
put(rng("ST", 1, 45), "B", "FR", "at,tu")       # state/district records: no explicit licence (OPEN-DATA-02)
put(["ST-16", "ST-19", "ST-36"], "C", "IM", "tu")   # operator-run websites, terms vary
put(rng("CA", 1, 10), "A", "RA", "at")          # Statistics Canada Open Licence
put(rng("CA", 11, 18) + ["CA-20"] + rng("CA", 23, 26), "A", "RA", "at")  # OGL-Canada
put(["CA-19"], "B", "RA", "at,tu")              # Crown; reproduction permitted with attribution
put(["CA-21"], "C", "IM", "nc,tu")              # Crown; non-commercial typical (unverified)
put(["CA-22"], "C", "IM", "3p,tu")              # Kalibrate inside
put(["CA-27"], "B", "FR", "cp")
put(["CA-28", "CA-29", "CA-30", "CA-31"], "B", "FR", "cp")
put(["CA-32", "CA-35"], "C", "IM", "nc")        # Petrinex
put(["CA-33", "CA-34"], "A", "RA", "at")        # OGL-Alberta
put(["CA-36"], "B", "FR", "tu")
put(["CA-37"], "A", "RA", "at,tu")              # OGL-BC catalogue; permit docs Crown/MV
put(["CA-38", "CA-39"], "A", "RA", "at")        # OGL-Ontario
put(["CA-40", "CA-41"], "B", "RA", "at")        # CC BY 4.0 -> Tier B attribution-only (DR-X1-17)
put(["CA-42", "CA-43", "CA-44"], "B", "FR", "cp,tu")
put(["CA-45"], "C", "IM", "nc")                 # crudemonitor
put(["CA-46", "CA-47"], "B", "FR", "cp")
put(["ASY-01", "ASY-02", "ASY-03"], "C", "IM", "cp")
put(["ASY-04"], "REF", "RO", "cp,nd")   # FE-23: distinct class, never fitted
put(["ASY-05", "ASY-07", "ASY-08", "ASY-16"], "-", "-", "")
put(["ASY-06", "ASY-10"], "C", "IM", "tu")
put(["ASY-09"], "A", "RA", "at,tu")
put(["ASY-12"], "A", "RA", "tu")                # licence wording from memory
put(["ASY-13"], "A", "RA", "at")                # per-record provenance: XOM-sourced records -> C
put(["ASY-14"], "A", "RA", "at")
put(["ASY-15"], "B", "RA", "at")                # CC BY 4.0
put(["INT-01", "INT-03"], "B", "FR", "tu")
put(["INT-02"], "B", "FR", "k,tu")
put(["INT-04"], "C", "IM", "nc,sa")             # mixed; fail-closed to the strictest component
put(["INT-05"], "B", "FR", "at,tu")
put(["INT-06", "INT-07"], "B", "FR", "cp,tu")
put(["INT-08", "INT-09"], "B", "FR", "tu")
put(["INT-10"], "C", "IM", "3p")
put(["GEO-01", "GEO-02"], "A", "RA", "tu")      # per-layer terms
put(["GEO-04"], "B", "SA", "at,sa")
put(["GEO-05"], "B", "RA", "at,tu")             # CC BY unless noted; some BY-SA
put(["GEO-07"], "B", "FR", "at,k")              # VNF DUL
put(["GEO-08"], "C", "IM", "nc")
put(["GEO-09"], "A", "RA", "at,k")
put(["GEO-10", "GEO-11", "GEO-12"], "A", "RA", "at")
put(["GEO-13", "GEO-14", "GEO-19"], "A", "RA", "")
put(["GEO-15"], "C", "IM", "nc,sa")
put(["GEO-16"], "-", "-", "tu")
put(["GEO-18"], "C", "IM", "3p")
put(["GEO-20"], "B", "FR", "tu")
put(["GEO-21"], "B", "FR", "at,tu")

# ---------------------------------------------------------------- FORL consumers (DESIGN)
# XW crosswalk/atlas · AC archetype compiler · AS assay layers · HC hindcast library · FL forecast ledger
# GZ Gazette (forl-rulebook) · EM forl-emissions · CT Contango (market) · NB Netback/logistics (forl-contract)
# RL reliability and event priors (IW-23) · GS forl-geo-sa · WF forl-workforce · PP public product · CX context
C = {}


def con(ids, codes):
    for i in ids:
        C[i] = codes


con(["EIA-01", "EIA-02"], "AC HC FL CT")
con(["EIA-03"], "HC FL PP")
con(["EIA-04", "EIA-05"], "AC HC")
con(["EIA-06"], "XW AC PP")
con(["EIA-07"], "XW AC")
con(["EIA-08"], "XW AC HC FL PP CVC")
con(["EIA-09"], "HC CVC")
con(["EIA-10", "EIA-11"], "CT HC")
con(["EIA-12"], "CT")
con(["EIA-13"], "AC HC")
con(["EIA-14"], "NB")
con(["EIA-15"], "CT FL")
con(["EIA-16", "EIA-18", "EIA-28"], "CT")
con(["EIA-17"], "CT HC")
con(["EIA-19"], "XW HC EM")
con(["EIA-20"], "XW")
con(["EIA-21"], "XW AC")
con(["EIA-22"], "FL CX")
con(["EIA-23", "EIA-24"], "CX")
con(["EIA-25", "EIA-26"], "XW")
con(["EIA-27"], "HC")
con(["EIA-29"], "AC")
con(["EIA-30"], "HC RL")
con(["FED-01"], "NB GZ")
con(["FED-02", "FED-03", "FED-04", "FED-05", "FED-06"], "NB")
con(["FED-07"], "GZ NB")
con(["FED-08"], "XW NB")
con(["FED-09"], "HC RL")
con(["FED-10"], "RL GZ")
con(["FED-11"], "XW")
con(["FED-12", "FED-13"], "RL WF")
con(["FED-14"], "RL HC")
con(["FED-15", "FED-16", "FED-17"], "CT HC")
con(["FED-18", "FED-20", "FED-21", "FED-22", "FED-24", "FED-28"], "NB")
con(["FED-19", "FED-23"], "XW NB")
con(["FED-25"], "NB HC")
con(["FED-26"], "RL HC PP")
con(["FED-27"], "NB HC")
con(["FED-29", "FED-30"], "CT HC")
con(["FED-31", "FED-32", "FED-33", "FED-34"], "HC")
con(["FED-35", "FED-38"], "CX")
con(["FED-36"], "CT WF")
con(["FED-37"], "WF")
con(["FED-39"], "CT")
con(["FED-40", "FED-41"], "CT")
con(["FED-42"], "XW HC PP")
con(["EPA-01", "EPA-02", "EPA-03", "EPA-27", "EPA-32"], "XW")
con(["EPA-04"], "XW GZ RL")
con(["EPA-05", "EPA-19", "EPA-20", "EPA-31"], "GZ RL")
con(["EPA-06", "EPA-07", "EPA-08", "EPA-09", "EPA-25", "EPA-26", "EPA-33", "EPA-34"], "GZ")
con(["EPA-10", "EPA-16"], "EM")
con(["EPA-11"], "XW EM AC")
con(["EPA-12"], "EM AC")
con(["EPA-13"], "XW EM AC")
con(["EPA-14"], "XW EM")
con(["EPA-15"], "XW EM")
con(["EPA-17", "EPA-18"], "AC EM")
con(["EPA-21", "EPA-22"], "AC")
con(["EPA-23"], "GZ FL")
con(["EPA-24"], "GZ CT")
con(["EPA-28"], "AC CX")
con(["EPA-29"], "XW RL EM")
con(["EPA-30"], "RL")
con(["EPA-35"], "GZ EM")
con(["ST-01"], "HC FL PP")
con(["ST-02"], "HC CT PP")
con(["ST-03"], "XW")
con(["ST-04", "ST-05"], "AC HC")
con(["ST-06", "ST-07"], "CT")
con(["ST-08", "ST-09", "ST-12", "ST-34"], "GZ")
con(["ST-10", "ST-11", "ST-13", "ST-33", "ST-35", "ST-32"], "GZ CT")
con(["ST-14"], "GZ EM")
con(["ST-15"], "EM XW")
con(["ST-16", "ST-19", "ST-23", "ST-36", "ST-22", "ST-28", "ST-37"], "RL")
con(["ST-17"], "RL HC PP")
con(["ST-18"], "RL")
con(["ST-20", "ST-24", "ST-26", "ST-30", "ST-41", "ST-43"], "AC EM")
con(["ST-21"], "RL PP FL")
con(["ST-25"], "RL HC FL PP")
con(["ST-27"], "XW")
con(["ST-29"], "CX")
con(["ST-31", "ST-38", "ST-39", "ST-40", "ST-42", "ST-44"], "GZ XW")
con(["ST-45"], "CT")
con(["CA-01", "CA-02"], "AC HC PP")
con(["CA-03"], "HC")
con(["CA-04", "CA-07", "CA-08"], "AC HC")
con(["CA-05", "CA-06"], "CT")
con(["CA-09", "CA-18", "CA-30", "CA-31", "CA-47"], "CX")
con(["CA-10", "CA-14"], "CT HC")
con(["CA-11", "CA-12"], "NB HC PP")
con(["CA-13"], "HC FL PP")
con(["CA-15", "CA-16"], "NB")
con(["CA-17", "CA-39"], "RL")
con(["CA-19", "CA-20", "CA-21", "CA-46"], "XW")
con(["CA-22", "CA-33"], "CT")
con(["CA-23", "CA-24", "CA-40"], "XW EM")
con(["CA-25", "CA-36", "CA-41"], "GZ CT")
con(["CA-26"], "AS")
con(["CA-27", "CA-34", "CA-37", "CA-38"], "GZ")
con(["CA-28"], "XW HC RL")
con(["CA-29"], "HC")
con(["CA-32", "CA-35"], "CX")
con(["CA-42", "CA-43", "CA-44"], "HC CT")
con(["CA-45"], "AS HC")
con(["ASY-01", "ASY-02", "ASY-03", "ASY-06", "ASY-10"], "AS(B)")
con(["ASY-04"], "AS(ref)")
con(["ASY-09", "ASY-12", "ASY-13", "ASY-14", "ASY-15"], "AS(A) CVC")
con(["ASY-05", "ASY-07", "ASY-08", "ASY-16"], "—")
con(["INT-01"], "CT HC")
con(["INT-02", "INT-03", "INT-04", "INT-08", "INT-09"], "CX")
con(["INT-05", "INT-06", "INT-07"], "CT CX")
con(["INT-10"], "CT")
con(["GEO-01", "GEO-02"], "XW")
con(["GEO-04"], "GS XW")
con(["GEO-05"], "NB XW")
con(["GEO-07", "GEO-09"], "GS RL FL")
con(["GEO-08", "GEO-10", "GEO-11", "GEO-12", "GEO-13", "GEO-14", "GEO-15", "GEO-18"], "GS")
con(["GEO-16"], "—")
con(["GEO-19", "GEO-20", "GEO-21"], "HC")

VER = {("api-call", True): "API", ("fetched-page", True): "PAGE", ("search-snippet", True): "SNIP",
       ("search-snippet", False): "SNIP·U", ("memory-unverified", False): "MEM·U"}

FAMILIES = [("EIA", "US federal: EIA (DOE)"),
            ("FED", "US federal: FERC, PHMSA, OSHA, CSB, Census/USITC, USACE, BTS, STB, USCG, NOAA, DOE, BLS, Fed, "
                    "FHWA, CFTC, CME, SEC"),
            ("EPA", "US federal: EPA"), ("ST", "US states and air districts"),
            ("CA", "Canada: federal, provincial, industry"), ("ASY", "Crude assays"),
            ("INT", "Mexico, international, market"), ("GEO", "Geospatial, satellite and grid")]


def clean(s):
    return re.sub(r"\s+", " ", s.replace("|", "/")).strip()


def short(s, n):
    s = clean(s)
    if len(s) <= n:
        return s
    cut = s[: n - 1]
    if " " in cut[n // 2:]:
        cut = cut[: cut.rfind(" ")]
    return cut.rstrip(" ,;:(-") + "…"


def pub(p):
    m = re.search(r"\(([A-Z][A-Za-z&]{1,10})\)\s*$", p)
    if m:
        return m.group(1)
    return short(p, 26)


def status(s):
    s = clean(s)
    m = re.match(r"([a-zA-Z/\- ]+?)(?:[;:(]| - |$)", s)
    head = (m.group(1) if m else s).strip()
    return short(head, 22)


def rights(i):
    t, r, o = R[i]
    if t == "-":
        return "— (no data)" + (" {tu}" if o else "")
    return f"{t}/{r}" + (f" {{{o}}}" if o else "")


def main():
    src, out_md, out_stats = sys.argv[1:4]
    rows = list(csv.DictReader(open(src, newline="")))
    assert len(rows) == 242, len(rows)
    missing_r = [r["id"] for r in rows if r["id"] not in R]
    missing_c = [r["id"] for r in rows if r["id"] not in C]
    extra = sorted(set(R) - {r["id"] for r in rows})
    assert not missing_r and not missing_c, (missing_r, missing_c)
    out = []
    for fam, title in FAMILIES:
        fr = [r for r in rows if r["id"].split("-")[0] == fam]
        out.append(f"**I.{FAMILIES.index((fam, title)) + 1} {title}** ({len(fr)} rows)")
        out.append("")
        out.append("| ID | Dataset (form or series) | Publisher | Grain | Cadence · lag | From | Status | P | Ver | "
                   "Rights | FORL |")
        out.append("|---|---|---|---|---|---|---|---|---|---|---|")
        for r in fr:
            ds = short(r["dataset_name"], 64)
            form = clean(r["form_or_series_id"])
            if form and form.lower() not in ("n/a", "none", "-") and len(form) <= 34 and form not in ds:
                ds += f" ({form})"
            cad = short(r["frequency"], 28) + " · " + short(r["publication_lag"], 26)
            v = VER[(r["verification_method"], r["verified_on"] != "unverified")]
            out.append("| " + " | ".join([
                f"`SRC:{r['id']}`", ds, pub(r["publisher"]), short(r["granularity_entity"], 46), cad,
                short(r["history_start"], 20), status(r["status_2026"]), r["priority"], v, rights(r["id"]),
                C[r["id"]]]) + " |")
        out.append("")
    open(out_md, "w").write("\n".join(out))
    # stats
    st = []
    tiers = collections.Counter(R[r["id"]][0] for r in rows)
    p0 = collections.Counter(R[r["id"]][0] for r in rows if r["priority"] == "P0")
    rights_c = collections.Counter(R[r["id"]][1] for r in rows)
    tu = sum(1 for r in rows if "tu" in R[r["id"]][2])
    vers = collections.Counter(VER[(r["verification_method"], r["verified_on"] != "unverified")] for r in rows)
    pri = collections.Counter(r["priority"] for r in rows)
    st.append(f"tiers all {dict(tiers)}; P0 {dict(p0)}; rights {dict(rights_c)}; tu {tu}")
    st.append(f"ver {dict(vers)}; priority {dict(pri)}; extra ids in map {extra}")
    p0ids = [r["id"] for r in rows if r["priority"] == "P0"]
    st.append("P0 rights: " + "; ".join(f"{i} {rights(i)}" for i in p0ids))
    cons = collections.Counter(c for r in rows for c in C[r["id"]].split())
    st.append(f"consumers {dict(cons)}")
    st.append("max row len " + str(max(len(x) for x in out)))
    open(out_stats, "w").write("\n".join(st) + "\n")


if __name__ == "__main__":
    main()
