#!/usr/bin/env python3
"""BD-016: the pilot-packet content check (§72.2 rule 3), standalone at WK0. Stdlib only; BLAKE3 by the `b3sum` CLI.

  check-packet  the packet contains each required item (the four read-only exports, the air-gapped no-egress posture,
                the G-DATA-01..03 headings, the exact phrase "not offered before M5", the defaults in force and the
                positioning) and offers no external-write class, no data egress path and no `p_pilot` probability.
  check-log     the outreach log has only the keys role, act, utc and artefact_digest; every `role` is one of the
                packet's listed roles (never a personal name or an e-mail address); every `utc` is UTC; no
                `ot_review_passed` line exists (a pass is BD-229's).
  check         both, on the committed files.
Exit 0 pass, 1 rejected (the failing item is named on stderr). Roles only; no personal names.
"""
import argparse
import json
import os
import re
import subprocess
import sys
import tomllib

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
PACKET = os.path.join(REPO, "docs", "delivery", "pilot_packet.md")
LOG = os.path.join(REPO, "docs", "delivery", "pilot_outreach_log.jsonl")
EXPORTS = ["planning-model case", "historian extract", "LIMS extract", "reconciliation pack"]
HEADINGS = ["G-DATA-01", "G-DATA-02", "G-DATA-03"]
PHRASE = "not offered before M5"
ALLOWED_KEYS = {"role", "act", "utc", "artefact_digest"}
ACTS = {"packet_prepared", "packet_sent", "ot_review_request_prepared", "ot_review_opened", "response_received"}
UTC = re.compile(r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$")
DIGEST = re.compile(r"^blake3:[0-9a-f]{64}$")
EMAIL = re.compile(r"[\w.+-]+@[\w-]+\.[\w.-]+")
PPROB = re.compile(r"p_pilot\s*(?:≈|~|=|is|of|at)\s*(?:0?\.\d*[1-9]\d*|[1-9]\d*(?:\.\d+)?\s*%)")
OFFER = re.compile(r"\boffer(?:s|ed|ing)?\b[^.\n]*?\b(write access|real-time control|cloud egress|cloud upload|"
                   r"external[- ]write)\b", re.I)


def b3(data):
    return subprocess.run(["b3sum", "--no-names"], input=data, capture_output=True, check=True).stdout.decode().strip()


def block(text):
    m = re.search(r"```toml\n(.*?)```", text, re.S)
    return tomllib.loads(m.group(1)).get("packet", {}) if m else {}


def check_packet(text):
    rej = []

    def bad(item, detail):
        rej.append({"item": item, "detail": detail})

    pk = block(text)
    if not pk:
        bad("packet block", "no [packet] toml block")
    low = text.lower()
    for ex in EXPORTS:
        if ex.lower() not in low or ex not in (pk.get("exports_wanted") or []):
            bad(ex, f"the read-only export {ex!r} is missing")
    for t in ("air-gapped", "no-egress"):
        if t not in low or not any(t in p for p in (pk.get("posture") or [])):
            bad(t, f"the {t} posture is missing")
    for h in HEADINGS:
        if not re.search(rf"^#+ .*{h}", text, re.M):
            bad(h, f"no heading for {h}")
    if PHRASE not in text or PHRASE not in (pk.get("write_lane") or ""):
        bad(PHRASE, f"the exact phrase {PHRASE!r} is missing")
    for need in ("OPEN-OWN-03", "p_pilot = 0", "M2-PUBLIC", "coexist and parity-test"):
        if need not in text:
            bad(need, f"{need!r} is missing (defaults in force, positioning)")
    if not pk.get("roles"):
        bad("roles", "the closed list of role values is missing")
    if pk.get("offered_write_classes"):
        bad("external-write class offered", f"offered_write_classes = {pk['offered_write_classes']}")
    if pk.get("egress_paths"):
        bad("data egress offered", f"egress_paths = {pk['egress_paths']}")
    if pk.get("autonomy_milestone_offered") is not False:
        bad("autonomy milestone", "autonomy_milestone_offered must be false (NONGOAL-03)")
    for m in OFFER.finditer(text):
        before = text[max(0, m.start() - 14):m.start()].lower()
        if not re.search(r"\b(not|never|no)\s*$", before):
            bad("external-write or egress offered", f"prose offers it: {m.group(0)!r}")
    m = PPROB.search(text)
    if m:
        bad("p_pilot probability", f"the packet states p_pilot as a probability: {m.group(0)!r}")
    for bad_s in ("/Us" + "ers/", "/Vol" + "umes/"):
        if bad_s in text:
            bad("privacy", f"contains {bad_s}")
    if EMAIL.search(text):
        bad("privacy", "contains an e-mail address")
    return {"verdict": "rejected" if rej else "accepted", "rejections": rej, "roles": pk.get("roles", [])}


def check_log(lines, roles):
    rej = []
    for n, raw in enumerate(lines, 1):
        if not raw.strip():
            continue
        try:
            d = json.loads(raw)
        except ValueError:
            rej.append({"item": f"line {n}", "detail": "not JSON"})
            continue
        extra = set(d) - ALLOWED_KEYS
        miss = ALLOWED_KEYS - set(d)
        if extra:
            rej.append({"item": f"line {n}", "detail": f"key(s) {sorted(extra)} are not allowed (role, act, utc, artefact_digest only)"})
        if miss:
            rej.append({"item": f"line {n}", "detail": f"key(s) {sorted(miss)} missing"})
        role = d.get("role")
        if role not in roles:
            rej.append({"item": f"line {n}", "detail": f"role {role!r} is not one of the packet's roles {roles}"})
        if EMAIL.search(json.dumps(d)):
            rej.append({"item": f"line {n}", "detail": "contains an e-mail address"})
        if not UTC.match(str(d.get("utc", ""))):
            rej.append({"item": f"line {n}", "detail": f"utc {d.get('utc')!r} is not UTC (YYYY-MM-DDTHH:MM:SSZ)"})
        if d.get("act") not in ACTS:
            rej.append({"item": f"line {n}", "detail": f"act {d.get('act')!r} is not one of {sorted(ACTS)}"})
        if d.get("act") == "ot_review_passed":
            rej.append({"item": f"line {n}", "detail": "a passed review is BD-229's, never recorded here"})
        if not DIGEST.match(str(d.get("artefact_digest", ""))):
            rej.append({"item": f"line {n}", "detail": "artefact_digest is not blake3:<64 hex>"})
    return {"verdict": "rejected" if rej else "accepted", "rejections": rej}


def report(out):
    print(json.dumps(out, sort_keys=True))
    for r in out["rejections"]:
        print(f"REJECT {r['item']}: {r['detail']}", file=sys.stderr)
    return 0 if out["verdict"] == "accepted" else 1


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("cmd", choices=["check-packet", "check-log", "check"])
    ap.add_argument("--packet", default=PACKET)
    ap.add_argument("--log", default=LOG)
    a = ap.parse_args(argv)
    text = open(a.packet, encoding="utf-8").read()
    if a.cmd == "check-packet":
        return report(check_packet(text))
    roles = block(text).get("roles", [])
    lines = open(a.log, encoding="utf-8").read().splitlines()
    if a.cmd == "check-log":
        return report(check_log(lines, roles))
    p, l = check_packet(text), check_log(lines, roles)
    return report({"verdict": "accepted" if p["verdict"] == l["verdict"] == "accepted" else "rejected",
                   "rejections": p["rejections"] + l["rejections"], "packet_blake3": b3(text.encode()), "log_lines": len(lines)})


if __name__ == "__main__":
    sys.exit(main())
