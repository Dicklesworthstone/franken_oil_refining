"""Durable progress for a CSB crawl; retained corpus bytes are never fetched again on resume."""
import json
import os
import re
import threading
import urllib.parse

import forl_archive as fa

SCHEMA = "forl.archive.csb-progress.v1"
KINDS = {"terms", "investigation", "linked_page", "document", "video", "listing:completed", "listing:recommendations"}


def directory(a, intake):
    return os.path.join(intake, "csb-progress", fa.b3_bytes(a.snapshot_id.encode()))


def read_object(intake, digest, size=None):
    if not isinstance(digest, str) or not re.fullmatch(r"[0-9a-f]{64}", digest):
        fa.refuse(505, "digest_mismatch", 8, reason="invalid CSB object digest")
    path = fa.blob_path(intake, digest)
    try:
        with open(path, "rb") as fh:
            raw = fh.read()
    except OSError:
        fa.refuse(506, "input_missing_or_unreadable", 5, object=path)
    if fa.b3_bytes(raw) != digest or (size is not None and len(raw) != size):
        fa.refuse(505, "digest_mismatch", 8, object=path)
    return raw


def sync_object(intake, digest):
    """Persist the CAS object before a checkpoint can acknowledge its fetch."""
    path = fa.blob_path(intake, digest)
    with open(path, "rb") as fh:
        os.fsync(fh.fileno())
    for folder in (os.path.dirname(path), os.path.join(intake, "blake3"), intake):
        fa._fsync_dir(folder)


def verify_prior(a, intake, prior, rows):
    if (sum(r["snapshot_id"] == a.snapshot_id for r in rows) != 1
            or prior.get("index_kind") != "crawl" or prior.get("source_ids") != [a.source_id]
            or prior.get("url") != a.base.rstrip("/") + "/investigations/completed-investigations/"
            or prior.get("terms_url") != a.terms_url or prior.get("rights_link") != a.rights_link
            or prior.get("intake") != "file://" + intake or len(prior.get("parts", [])) != 1
            or prior["parts"][0]["part"] != a.source_id or prior["parts"][0].get("intake")):
        fa.refuse(902, "registry_load_rejected", 2, reason="resume requires the original CSB capture context")
    checked = fa.inspect_snapshot(prior, intake, allow_missing_terms=not prior.get("terms_snapshot"))
    if not checked["contents_verified"]:
        fa.refuse(505 if checked["exit"] == 8 else 506, "partial_capture_unverified", checked["exit"],
                  snapshot_id=a.snapshot_id, problems=checked["problems"])
    if prior.get("status") == "Partial" and prior.get("stores"):
        fa.refuse(902, "registry_load_rejected", 2, reason="resume cannot replace an already copied Partial snapshot")


class Progress:
    def __init__(self, a, bud, intake, prior):
        self.intake = intake
        self.path = os.path.join(directory(a, intake), "checkpoint.json")
        self.lock = threading.Lock()
        self.config = {"snapshot_id": a.snapshot_id, "source_id": a.source_id, "base": a.base.rstrip("/"),
                       "terms_url": a.terms_url, "rights_link": a.rights_link,
                       "video_byte_budget": bud["video_byte_budget"], "registry": os.path.realpath(a.registry)}
        self.objects, self.frontier, self.videos = {}, {}, {}
        self.denominator = None
        self.retained = {}
        if os.path.exists(self.path):
            if not a.resume:
                fa.refuse(902, "registry_load_rejected", 2, reason="interrupted capture exists; use --resume")
            try:
                with open(self.path, encoding="utf-8") as fh:
                    state = json.load(fh)
                if state["schema"] != SCHEMA or state["config"] != self.config:
                    raise ValueError("checkpoint context differs")
                self.objects, self.frontier, self.videos = state["objects"], state["frontier"], state["videos"]
                self.denominator = state["denominator"]
                if not all(isinstance(x, dict) for x in (self.objects, self.frontier, self.videos)):
                    raise ValueError("invalid checkpoint maps")
                if not self.objects.keys() <= self.frontier.keys():
                    raise ValueError("objects outside the checkpoint frontier")
                for url, kind in self.frontier.items():
                    if not isinstance(url, str) or kind not in KINDS:
                        raise ValueError("invalid frontier")
                    parts = urllib.parse.urlsplit(url)
                    if url != a.terms_url and parts.netloc not in {
                            urllib.parse.urlsplit(a.base).netloc,
                            "csb.gov" if a.base.rstrip("/") == "https://www.csb.gov" else ""}:
                        raise ValueError("frontier outside the declared source")
                for url, item in self.objects.items():
                    if (set(item) != {"kind", "blake3", "byte_len"} or item["kind"] != self.frontier[url]
                            or not isinstance(item["byte_len"], int) or item["byte_len"] < 0
                            or not re.fullmatch(r"[0-9a-f]{64}", item["blake3"])):
                        raise ValueError("invalid captured object")
                for url, item in self.videos.items():
                    if (not isinstance(item, dict)
                            or not {"url", "published_size", "head_status", "mode"} <= set(item)
                            or set(item) - {"url", "published_size", "head_status", "mode", "budget_bytes", "budget_basis"}
                            or item.get("url") != url or item.get("mode") not in ("bytes", "metadata_only")):
                        raise ValueError("invalid video metadata")
                    if ("budget_bytes" in item and
                            (type(item["budget_bytes"]) is not int or item["budget_bytes"] < 0
                             or item.get("budget_basis") not in ("published_size", "retained_bytes"))):
                        raise ValueError("invalid video allocation")
            except (OSError, ValueError, KeyError, TypeError) as exc:
                fa.refuse(505, "digest_mismatch", 8, reason=f"invalid CSB progress: {exc}")
        elif a.resume and prior is None:
            fa.refuse(506, "input_missing_or_unreadable", 5, reason="no CSB capture to resume")
        if prior is not None:
            if prior["budget"].get("video_byte_budget") != bud["video_byte_budget"]:
                fa.refuse(902, "registry_load_rejected", 2, reason="resume must retain the declared video byte budget")
            self.retained = {f["path"]: {"blake3": f["blake3"], "byte_len": f["byte_len"]}
                             for f in prior["files"] if not f["path"].startswith("forl-index/")}
            if len(self.retained) != len([f for f in prior["files"] if not f["path"].startswith("forl-index/")]):
                fa.refuse(505, "digest_mismatch", 8, reason="duplicate paths in CSB manifest")
            if prior.get("terms_snapshot"):
                digest = prior["terms_snapshot"][7:]
                raw = read_object(intake, digest)
                self.retained[fa.path_of(a.terms_url)] = {"blake3": digest, "byte_len": len(raw)}
            for url, item in self.objects.items():
                original = self.retained.get(fa.path_of(url))
                if original and any(item[k] != original[k] for k in original):
                    fa.refuse(505, "digest_mismatch", 8, reason="checkpoint changed a retained object", url=url)
            old_denominator = prior["index_snapshot"][7:]
            if self.denominator is None:
                self.denominator = old_denominator
            elif self.denominator != old_denominator:
                old = json.loads(read_object(intake, old_denominator))["investigations"]
                current = json.loads(read_object(intake, self.denominator))["investigations"]
                if any(row not in current for row in old):
                    fa.refuse(505, "digest_mismatch", 8, reason="checkpoint shrank the original denominator")
            raw_index = read_object(intake, prior["investigation_index"][7:])
            for line in raw_index.splitlines():
                for item in json.loads(line).get("video_files", []):
                    if item.get("mode") in ("bytes", "metadata_only"):
                        self.videos.setdefault(item["url"], item)
        paths = {fa.blob_path(intake, item["blake3"]): item for item in self.objects.values()}
        observed = fa.b3_files(list(paths))
        for path, item in paths.items():
            if path not in observed:
                fa.refuse(506, "input_missing_or_unreadable", 5, object=path)
            if observed[path] != item["blake3"] or os.stat(path).st_size != item["byte_len"]:
                fa.refuse(505, "digest_mismatch", 8, object=path)
        if self.denominator is not None:
            read_object(intake, self.denominator)
        self.save()

    def save(self):
        state = {"schema": SCHEMA, "config": self.config, "objects": self.objects, "frontier": self.frontier,
                 "videos": self.videos, "denominator": self.denominator}
        fa.write_text_atomic(self.path, json.dumps(state, sort_keys=True) + "\n")
        fa._fsync_dir(os.path.dirname(self.path))
        fa._fsync_dir(os.path.dirname(os.path.dirname(self.path)))

    def remember(self, url, kind, item=None):
        with self.lock:
            self.frontier.setdefault(url, kind)
            if item is not None:
                self.objects[url] = dict(item, kind=self.frontier[url])
            self.save()

    def pin_denominator(self, digest):
        sync_object(self.intake, digest)
        self.denominator = digest
        self.save()

    def pin_video(self, row):
        self.videos[row["url"]] = row
        self.save()

