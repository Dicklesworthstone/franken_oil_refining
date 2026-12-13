#!/usr/bin/env python3
"""Freeze publisher-archive history as replayable derived model input.

freeze --series PET.SERIES.W --as-of UTC --mode MODE --ledger DIR --store DIR
    emits a locator to redirect to a JSON file and pin as input_manifest in a new
    question with input_format="wpsr-archive-series".
inspect --locator FILE --ledger DIR --store DIR
    verifies the immutable inventory, rederives observations from publisher
    artifacts, and checks subsequently recorded editions for known conflicts.

Both operations require --cores, --mem-gb and --wall-min. The manifest is a
DerivedInputManifest assembled at the real current time. It is not a publisher
HTTP response or an ObservedPayload. Availability belongs to each verified raw
release bundle, selected in the explicitly declared mode at the historical
cutoff. Captures added later never expand a frozen input series.

The source-index prefix and selected bundle identities are frozen. Rewriting
that prefix, losing raw evidence, or discovering a conflicting edition refuses
replay. This module does not change models, minimum history, preregistration,
existing questions, admission, or qualification.
"""
import argparse
import json
import math
import os
import sys

import eia_vintages as eia
import forl_forecast as ff
import wpsr_history as history
import wpsr_releases as releases

FORMAT = "wpsr-archive-series"
PARSER = "forl.wpsr-model-input@1"
SCHEMA = "forl.wpsr.model-input.v1"
ARTIFACT_KIND = "DerivedInputManifest"
SELECTION_KEYS = {"series", "as_of", "mode", "start", "end", "unit", "region", "observation_kind"}
LOCATOR_KEYS = {"blake3", "bytes", "source_id", "format", "parser", "artifact_kind", "utc", "time_basis", "selection"}
MANIFEST_KEYS = {"schema", "format", "parser", "artifact_kind", "source_id", "assembled_utc",
                 "inventory_snapshot_utc", "selection", "source_entries", "selected_bundles", "history_blake3"}


def mismatch(detail):
    raise ff.Refused(505, "digest_mismatch", 8, detail=detail)


def equal(left, right):
    return ff.canonical(left) == ff.canonical(right)


def selected_bundles(report):
    return [{"period": row["period"], **row["bundle"]} for row in report["observations"]]


def reconstruct(bundles, selection):
    report = history.history_from_verified(
        bundles, selection["series"], selection["as_of"], selection["mode"],
        selection["start"], selection["end"], selection["unit"])
    if any(report[key] != selection[key] for key in ("series", "unit", "region", "observation_kind")):
        mismatch("derived input identity differs from its raw publisher observations")
    return report


def validate_selection(selection):
    if not isinstance(selection, dict) or set(selection) != SELECTION_KEYS:
        releases.unsupported("derived input selection is incomplete or has unknown fields")
    if not isinstance(selection["series"], str) or not selection["series"] or any(ord(c) < 32 for c in selection["series"]):
        releases.unsupported("derived input series must be a nonempty publisher identifier")
    if selection["mode"] not in releases.MODES:
        releases.unsupported("derived input requires an explicit availability mode")
    releases.instant(selection["as_of"])
    for key in ("start", "end"):
        if selection[key] is not None:
            releases.day(selection[key])
    if selection["start"] is not None and selection["end"] is not None and selection["start"] > selection["end"]:
        releases.unsupported("derived input reporting-week range is reversed")
    if (any(not isinstance(selection[key], str) for key in ("unit", "region", "observation_kind"))
            or selection["unit"] not in {"percent", "thousand barrels"}
            or selection["region"] not in {f"PADD {number}" for number in range(1, 6)}
            or selection["observation_kind"] not in {"ReportedPercent", "PeriodEndStock"}):
        releases.unsupported("derived input has an unsupported unit, region or observation meaning")


def locator(manifest, object_id):
    return {**object_id, "source_id": releases.SOURCE, "format": FORMAT, "parser": PARSER,
            "artifact_kind": ARTIFACT_KIND, "utc": manifest["assembled_utc"], "time_basis": "derived_assembly",
            "selection": manifest["selection"]}


def freeze(ledger, store, series, as_of, mode, start=None, end=None, unit=None):
    """Retain the exact inventory and derived selection; publish no synthetic fetch receipt."""
    entries = eia.read_receipts(os.path.join(ledger, releases.INDEX))
    snapshotted = ff.iso(ff.now())
    bundles = releases.verify_entries(entries, store)
    report = history.history_from_verified(bundles, series, as_of, mode, start, end, unit)
    selection = {"series": series, "as_of": as_of, "mode": mode, "start": start, "end": end,
                 **{key: report[key] for key in ("unit", "region", "observation_kind")}}
    validate_selection(selection)
    assembled = ff.iso(ff.now())
    if (releases.instant(snapshotted) > releases.instant(assembled)
            or releases.instant(as_of) > releases.instant(assembled)
            or any(releases.instant(bundle["captured_utc"]) > releases.instant(snapshotted) for bundle in bundles)):
        raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                         detail="manifest assembly cannot precede its evidence or selection cutoff")
    manifest = {"schema": SCHEMA, "format": FORMAT, "parser": PARSER, "artifact_kind": ARTIFACT_KIND,
                "source_id": releases.SOURCE, "assembled_utc": assembled, "inventory_snapshot_utc": snapshotted,
                "selection": selection, "source_entries": entries, "selected_bundles": selected_bundles(report),
                "history_blake3": ff.b3(ff.canonical(report))}
    result = locator(manifest, releases.put(ff.canonical(manifest), store))
    # A concurrent capture may have completed while the immutable selection was
    # assembled. Check for conflicts before returning its locator to the caller.
    verify(result, ledger, store)
    return result


def verify(input_locator, ledger, store):
    """Reconstruct the pinned history, auditing new evidence without adding points.

    This function acquires only the existing source-index read lock; callers may
    already hold the forecast registration lock. Never cache its result across
    commands, since newly recorded conflicting publisher evidence must be seen.
    """
    if not isinstance(input_locator, dict) or set(input_locator) != LOCATOR_KEYS:
        releases.unsupported("derived input locator is incomplete or has unknown fields")
    expected = {"source_id": releases.SOURCE, "format": FORMAT, "parser": PARSER,
                "artifact_kind": ARTIFACT_KIND, "time_basis": "derived_assembly"}
    if any(input_locator[key] != value for key, value in expected.items()):
        releases.unsupported("derived input locator format, parser or artifact identity changed")
    if type(input_locator["bytes"]) is not int or input_locator["bytes"] < 1:
        releases.unsupported("derived input locator byte count must be a positive integer")
    validate_selection(input_locator["selection"])
    try:
        manifest = json.loads(eia.load_locator(input_locator, store), object_pairs_hook=eia.unique_object)
    except (ValueError, UnicodeError):
        releases.unsupported("malformed derived input manifest")
    if not isinstance(manifest, dict) or set(manifest) != MANIFEST_KEYS:
        releases.unsupported("derived input manifest fields are incomplete or changed")
    manifest_expected = {"schema": SCHEMA, "format": FORMAT, "parser": PARSER,
                         "artifact_kind": ARTIFACT_KIND, "source_id": releases.SOURCE}
    if any(manifest[key] != value for key, value in manifest_expected.items()):
        releases.unsupported("derived input manifest schema, parser or source changed")
    validate_selection(manifest["selection"])
    object_id = {key: input_locator[key] for key in ("blake3", "bytes")}
    if not equal(input_locator, locator(manifest, object_id)):
        mismatch("derived input locator differs from its immutable manifest")
    assembled = releases.instant(manifest["assembled_utc"])
    snapshotted = releases.instant(manifest["inventory_snapshot_utc"])
    if snapshotted > assembled or assembled > releases.instant(ff.iso(ff.now())):
        raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                         detail="derived input snapshot or assembly time is in the future")
    if releases.instant(manifest["selection"]["as_of"]) > assembled:
        raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                         detail="derived input cutoff was after its assembly")

    entries = manifest["source_entries"]
    frozen = releases.verify_entries(entries, store)
    if any(releases.instant(bundle["captured_utc"]) > snapshotted for bundle in frozen):
        raise ff.Refused(510, "lookahead_violation", 3, subcase="vintage_not_observed",
                         detail="derived input snapshot predates a source capture")
    report = reconstruct(frozen, manifest["selection"])
    if (not equal(manifest["selected_bundles"], selected_bundles(report))
            or manifest["history_blake3"] != ff.b3(ff.canonical(report))):
        mismatch("derived input selection differs from rederived publisher evidence")

    current = eia.read_receipts(os.path.join(ledger, releases.INDEX))
    if len(current) < len(entries) or not equal(current[:len(entries)], entries):
        mismatch("source-index history no longer matches the frozen manifest prefix")
    # Validate all new entries before examining their declared weeks, so a forged
    # index target_week cannot hide a conflicting bundle from the audit.
    additions = releases.verify_entries(current[len(entries):], store)
    known = frozen + additions
    for week in {row["period"] for row in report["observations"]}:
        releases.select_verified(known, week, manifest["selection"]["as_of"],
                                 manifest["selection"]["mode"], series=manifest["selection"]["series"])
    # This is a derived view. ObservedPayload belongs to the archived publisher
    # leaves, not to this manifest or its reconstructed multi-edition document.
    result = {key: value for key, value in report.items() if key != "payload_kind"}
    result.update(artifact_kind=ARTIFACT_KIND, format=FORMAT,
                  manifest={**object_id, "parser": PARSER, "assembled_utc": manifest["assembled_utc"],
                            "inventory_snapshot_utc": manifest["inventory_snapshot_utc"],
                            "selection": manifest["selection"]})
    return result


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("command", choices=("freeze", "inspect"))
    parser.add_argument("--ledger", required=True)
    parser.add_argument("--store", required=True)
    parser.add_argument("--locator", help="inspect: JSON locator emitted by freeze")
    parser.add_argument("--series")
    parser.add_argument("--as-of")
    parser.add_argument("--mode", choices=releases.MODES)
    parser.add_argument("--start")
    parser.add_argument("--end")
    parser.add_argument("--unit")
    for flag in ("cores", "mem-gb", "wall-min"):
        parser.add_argument("--" + flag, type=float)
    args = parser.parse_args(argv)
    try:
        if any(value is None or not math.isfinite(value) or value <= 0
               for value in (args.cores, args.mem_gb, args.wall_min)):
            raise ff.Refused(919, "job_budget_undeclared", 2, detail="positive cores, memory and wall time required")
        if args.command == "freeze":
            if args.locator or not args.series or not args.as_of or not args.mode:
                releases.unsupported("freeze requires --series, --as-of and --mode")
            result = freeze(args.ledger, args.store, args.series, args.as_of, args.mode,
                            args.start, args.end, args.unit)
        else:
            if not args.locator:
                releases.unsupported("inspect requires --locator")
            if any(value is not None for value in (args.series, args.as_of, args.mode, args.start, args.end, args.unit)):
                releases.unsupported("inspect uses the selection frozen in its locator")
            try:
                declared = json.loads(ff.read_bytes(args.locator), object_pairs_hook=eia.unique_object)
            except (ValueError, UnicodeError):
                releases.unsupported("malformed derived input locator JSON")
            result = verify(declared, args.ledger, args.store)
        print(json.dumps(result, sort_keys=True, indent=1))
        return 0
    except ff.Refused as exc:
        print(json.dumps(exc.record(), sort_keys=True))
        return exc.exit_code


if __name__ == "__main__":
    sys.exit(main())

