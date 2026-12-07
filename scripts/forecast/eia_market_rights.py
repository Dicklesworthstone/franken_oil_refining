"""Scoped Internal analysis of retained EIA market tapes (plan §49.3 / §52.4).

This small adapter accepts explicit, finite, evidenced Analyze grants for exact
spot-query payloads. It does not infer permission from a capture, an old `uses`
row, or a federal website hosting third-party values. Native grants, fitting,
redistribution and publication remain separate operations.
"""
import os
import re

import forl_forecast as ff

SCHEMA = "forl.eia.market-use-grant.v1"
PURPOSES = ("Commercial", "NonCommercial", "Research", "Regulatory")
GRANT_FILE = "use_grants.jsonl"
TERMS_FILE = "source_terms.jsonl"
GRANT_KEYS = {"schema", "id", "source_id", "grantee", "purpose", "territory", "query_url",
              "payloads", "actions", "valid_from", "valid_until", "basis"}
RIGHTS = {
    "SRC:EIA-15": "Third-party spot values; Internal only; analysis requires an evidenced Analyze grant",
    "SRC:EIA-17": "US federal public domain (EIA own-survey retail), attribution and API-key obligations",
}


def unsupported(detail):
    raise ff.Refused(902, "input_schema_unsupported", 5, detail=detail)


def identifier(value):
    return (isinstance(value, str) and bool(value.strip()) and value == value.strip()
            and not any(ord(c) < 32 or ord(c) == 127 for c in value) and "*" not in value)


def source_policy(source_id):
    if source_id not in RIGHTS:
        return None
    spot = source_id == "SRC:EIA-15"
    return {"source_id": source_id, "tier": "TierC" if spot else "TierA",
            "rights_code": "FR" if spot else "RA", "family": "F7" if spot else "F7r",
            "obligations": (["ThirdPartyValues", "Attribution", "NoRawRedistribution", "NoDerivedRedistribution"]
                            if spot else ["Attribution", "KeyRequired"]),
            "visibility": "Internal", "public_artifact_eligible": False,
            "public_forecast_eligible": False, "qualification_asserted": False}


def require_internal(source_id, visibility):
    if source_id in RIGHTS and visibility != "Internal":
        raise ff.Refused(513, "publication_guard_refused", 7, source_id=source_id,
                         subcase="internal_family", detail="market-tape analysis and its derivatives remain Internal")


def instant(value, name):
    try:
        return ff.epoch(value)
    except (ValueError, TypeError):
        unsupported("invalid market grant UTC field " + name)


def payload_key(loc):
    if (not isinstance(loc, dict) or set(loc) != {"blake3", "bytes"}
            or not isinstance(loc["blake3"], str)
            or not re.fullmatch(r"blake3:[0-9a-f]{64}", loc["blake3"])
            or type(loc["bytes"]) is not int or loc["bytes"] < 0):
        unsupported("market evidence and payload scopes require an exact BLAKE3/byte-count locator")
    return loc["blake3"], loc["bytes"]


def validate_grant(row):
    # Imported at call time: eia_vintages attaches these restrictions while parsing.
    import eia_vintages as eia
    if set(row) != GRANT_KEYS or row["schema"] != SCHEMA or row["source_id"] != "SRC:EIA-15":
        unsupported("expected exactly the fields of an EIA spot market-use-grant v1")
    if any(not identifier(row[key]) for key in ("id", "grantee", "territory")):
        unsupported("grant identity, grantee and territory must be explicit; wildcards are unsupported")
    if row["purpose"] not in PURPOSES or row["actions"] != ["Analyze"]:
        unsupported("this grant adapter supports one declared purpose and exactly Analyze")
    if not isinstance(row["query_url"], str):
        unsupported("grant query_url must be an exact keyless EIA query")
    eia.query(row["query_url"], row["source_id"])
    if not isinstance(row["payloads"], list) or not row["payloads"]:
        unsupported("grant scope must enumerate retained payloads")
    keys = [payload_key(loc) for loc in row["payloads"]]
    if len(keys) != len(set(keys)):
        unsupported("duplicate payload scope in market grant")
    if instant(row["valid_from"], "valid_from") >= instant(row["valid_until"], "valid_until"):
        unsupported("market grant validity must be a finite, nonempty interval")
    basis = row["basis"]
    if (not isinstance(basis, dict) or set(basis) != {"kind", "evidence"}
            or basis["kind"] not in ("Contract", "WrittenConsent", "CounselOpinion")):
        unsupported("market Analyze grants require retained contract, consent or counsel evidence")
    payload_key(basis["evidence"])
    if basis["evidence"]["bytes"] == 0:
        unsupported("empty permission evidence cannot establish an Analyze grant")
    return row


def grants_at(ledger):
    import eia_vintages as eia
    grants = {}
    for row in eia.read_receipts(os.path.join(ledger, GRANT_FILE)):
        schema = row.get("schema")
        if not isinstance(schema, str) or not schema.startswith("forl.eia.market-use-grant."):
            # Legacy source-level `uses` rows do not convey this scoped permission.
            continue
        validate_grant(row)
        prior = grants.get(row["id"])
        if prior is not None and ff.canonical(prior) != ff.canonical(row):
            raise ff.Refused(505, "digest_mismatch", 8, grant=row["id"],
                             detail="one market grant id has conflicting immutable records")
        grants[row["id"]] = row
    return list(grants.values())


def terms_review(ledger, source_id):
    import eia_vintages as eia
    rows = [r for r in eia.read_receipts(os.path.join(ledger, TERMS_FILE)) if r.get("source_id") == source_id]
    out = {"status": "NotRecorded", "permission_revoked": False}
    if not rows:
        return out
    for row in rows:
        if (row.get("kind") not in ("classification", "check")
                or not isinstance(row.get("text_blake3"), str)
                or not re.fullmatch(r"blake3:[0-9a-f]{64}", row["text_blake3"])):
            unsupported("invalid market source-terms snapshot")
        instant(row.get("utc"), "source_terms.utc")
    classified = next((r for r in reversed(rows) if r["kind"] == "classification"), None)
    latest = rows[-1]
    changed = classified is None or classified["text_blake3"] != latest["text_blake3"]
    out.update(status="ReviewRequired" if changed else "Unchanged",
               classified_text_blake3=classified["text_blake3"] if classified else None,
               latest_text_blake3=latest["text_blake3"], latest_utc=latest["utc"])
    # §49.3 rule 6: a footer change is not itself revocation of an independent basis.
    return out


def authorize_read(source_id, ledger, store, principal, purpose, visibility, *, query_url, captures, territory=None):
    if source_id not in RIGHTS:
        return None
    require_internal(source_id, visibility)
    if isinstance(ledger, ff.Ledger):
        ledger = ledger.root
    review = terms_review(ledger, source_id)
    checked = ff.iso(ff.now())
    if source_id == "SRC:EIA-17":
        return {"decision": "Permit", "source_id": source_id, "action": "Analyze", "checked_utc": checked,
                "basis": {"kind": "PublicDomain", "reference": "EIA own-survey retail (17 U.S.C. §105)"},
                "grant_ids": [], "evidence": [], "terms_review": review}
    if not identifier(principal) or purpose not in PURPOSES or not identifier(territory):
        raise ff.Refused(508, "licence_taint", 7, subcase="use_grant_missing", source_id=source_id,
                         detail="spot analysis requires an explicit principal, purpose and territory")
    required = set()
    for capture in captures:
        if capture.get("source_id") != source_id or capture.get("url") != query_url:
            raise ff.Refused(505, "digest_mismatch", 8, detail="market permission request differs from capture identity")
        required.add(payload_key({k: capture.get(k) for k in ("blake3", "bytes")}))
    if not required:
        raise ff.Refused(506, "input_missing_or_unreadable", 5, detail="market analysis has no captured payload")
    grants = grants_at(ledger)
    at = instant(checked, "checked_utc")
    context = [g for g in grants if g["grantee"] == principal and g["query_url"] == query_url
               and required.intersection(payload_key(p) for p in g["payloads"])]
    candidates = [g for g in context if g["purpose"] == purpose and g["territory"] == territory
                  and instant(g["valid_from"], "valid_from") <= at < instant(g["valid_until"], "valid_until")]

    def covered(selected):
        return {payload_key(p) for g in selected for p in g["payloads"]}

    def denied():
        raise ff.Refused(508, "licence_taint", 7,
                         subcase="use_action_not_granted" if context else "use_grant_missing",
                         source_id=source_id, detail="no currently valid scoped Analyze grant covers every selected payload")

    if not required <= covered(candidates):
        denied()
    import eia_vintages as eia
    for grant in candidates:
        eia.load_locator(grant["basis"]["evidence"], store)
    # Evidence IO must not let a grant expire between checking and reading prices.
    checked = ff.iso(ff.now())
    final_time = instant(checked, "checked_utc")
    selected = [g for g in candidates if instant(g["valid_from"], "valid_from") <= final_time
                < instant(g["valid_until"], "valid_until")]
    if not required <= covered(selected):
        denied()
    selected.sort(key=lambda g: g["id"])
    return {"decision": "Permit", "source_id": source_id, "action": "Analyze", "checked_utc": checked,
            "principal": principal, "purpose": purpose, "territory": territory, "query_url": query_url,
            "grant_ids": [g["id"] for g in selected],
            "payloads": [{"blake3": digest, "bytes": size} for digest, size in sorted(required)],
            "evidence": [{"grant_id": g["id"], "grant_blake3": ff.b3(ff.canonical(g)), "basis": g["basis"],
                          "valid_from": g["valid_from"], "valid_until": g["valid_until"]} for g in selected],
            "terms_review": review}


def label_result(result, source_id, authorization):
    policy = source_policy(source_id)
    if policy is None:
        return result
    result.update(source_policy=policy, use_authorization=authorization,
                  terms_review=authorization["terms_review"], visibility="Internal",
                  qualification_asserted=False)
    for row in result.get("rows", []):
        row["source_policy"] = source_policy(source_id)
    for change in result.get("changes", []):
        change["source_policy"] = source_policy(source_id)
        for side in ("before", "after"):
            if change.get(side) is not None:
                change[side]["source_policy"] = source_policy(source_id)
    return result
