#!/usr/bin/env python3
"""RC-25: a second scorer for the forecast ledger, by an author who had not seen the first (wk0_registrations.py).

  score  --ledger DIR --store DIR                     every loss as an exact fraction
  chain  --ledger DIR                                 every id, digest and link again
  stamps --ledger DIR --openssl PROGRAM               both time stamps of every registration, offline
  tamper --ledger DIR --store DIR --openssl PROGRAM   is a change noticed? In copies that go away afterwards

Exit: 0 good, 8 a check failed, 2 wrong use. It was written from the registrations' own words, and
evidence/RC-25/AMBIGUITIES.md lists where those allow a second reading. Never import the first scorer here.
"""
import argparse
import csv
import datetime as dt
import hashlib
import io
import json
import re
import shutil
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from decimal import Decimal
from fractions import Fraction
from pathlib import Path

ID_DOMAIN = b"forl.forecast.commitment.v1"
GENESIS_DOMAIN = b"forl.forecast.genesis.v1"
# The contract words this program implements. Other words are refused, not guessed.
CONTRACT = {
    "atoms": [],
    "interpolation": "piecewise linear between adjacent registered quantiles",
    "ordering": "ascending; non-crossing",
    "representation": "quantiles",
    "score_name": "CRPS of the registered quantile completion (tails and interpolation as above)",
    "score_version": "1",
    "support": "[0, inf)",
    "tails": "no extrapolation: probability 0.05 at or below q05 and 0.05 at or above q95, "
             "as point masses at q05 and q95",
    "weights": "uniform",
}
WPSR_FAMILIES = ("F1", "F2")
CER_RELEASE = "crude-runs-weekly.csv: the first update that contains the week ending %s"


class CheckFailed(Exception):
    pass


class WrongUse(Exception):
    pass


def require(condition, message):
    if not condition:
        raise CheckFailed(message)


# ---------------------------------------------------------------- basics

def b3(data):
    done = subprocess.run(["b3sum", "--no-names", "--num-threads", "1"], input=data, capture_output=True)
    if done.returncode != 0:
        raise CheckFailed("b3sum failed: " + done.stderr.decode(errors="replace").strip())
    return "blake3:" + done.stdout.decode().strip()


def _no_float(text):
    raise ValueError("a float is refused: " + text)


def load_json(data):
    return json.loads(data, parse_float=_no_float, parse_constant=_no_float)


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"),
                      ensure_ascii=False, allow_nan=False).encode("utf-8")


def jsonl(path):
    return [load_json(line) for line in path.read_bytes().splitlines() if line.strip()]


def frac(value):
    return "%d/%d" % (value.numerator, value.denominator)


def emit(value):
    print(json.dumps(value, ensure_ascii=False))


# ---------------------------------------------------------------- the score

def crps(levels, values, outcome):
    """Integral over x of (F(x) - 1{x >= outcome})^2, exactly.

    F is the registered completion: mass levels[0] at values[0], mass
    1 - levels[-1] at values[-1], and F linear from (values[k], levels[k]) to
    (values[k+1], levels[k+1]). Equal neighbouring values give a jump.
    Outside [min(values[0], y), max(values[-1], y)] the integrand is 0.
    """
    def cdf_piece(left, right):
        """F at both ends of an open interval that holds no grid value."""
        if right <= values[0]:
            return Fraction(0), Fraction(0)
        if left >= values[-1]:
            return Fraction(1), Fraction(1)
        for k in range(len(values) - 1):
            a, b = values[k], values[k + 1]
            if a <= left and right <= b:
                slope = (levels[k + 1] - levels[k]) / (b - a)
                return levels[k] + slope * (left - a), levels[k] + slope * (right - a)
        raise AssertionError("interval not covered")

    points = sorted(set(values) | {outcome})
    total = Fraction(0)
    for left, right in zip(points, points[1:]):
        f_left, f_right = cdf_piece(left, right)
        step = 1 if left >= outcome else 0
        g0, g1 = f_left - step, f_right - step
        total += (right - left) * (g0 * g0 + g0 * g1 + g1 * g1) / 3
    return total


def relative_skill(loss, baseline_loss):
    if baseline_loss == 0:
        return None
    return 1 - loss / baseline_loss


def grid_of(reg, name):
    contract = reg["contract"]
    for key, words in CONTRACT.items():
        require(contract.get(key) == words,
                "%s: contract field %r is not the one this scorer implements" % (name, key))
    require(reg["rule"] == {"name": "CRPS"}, name + ": rule is not CRPS")
    dist = reg["dist"]
    require(dist["kind"] == "quantiles", name + ": not a quantile grid")
    require(dist["levels"] == contract["grid"], name + ": levels differ from the contract grid")
    levels = [Fraction(t) for t in dist["levels"]]
    values = [Fraction(v) for v in dist["values"]]
    require(len(levels) == len(values) and len(levels) >= 2, name + ": grid length")
    require(levels[0] == Fraction(1, 20) and levels[-1] == Fraction(19, 20),
            name + ": tails words name q05 and q95, the grid does not")
    require(all(a < b for a, b in zip(levels, levels[1:])), name + ": levels not ascending")
    require(all(a <= b for a, b in zip(values, values[1:])), name + ": quantiles cross")
    require(values[0] >= 0, name + ": quantile outside the support")
    return levels, values


# ---------------------------------------------------------------- loading

def read_ledger(ledger):
    """Registrations in ledger order, each with its own id checked."""
    regs = {}
    for entry in jsonl(ledger / "ledger.jsonl"):
        ident = entry["id"]
        require(re.fullmatch(r"blake3:[0-9a-f]{64}", ident), "malformed id in ledger.jsonl")
        path = ledger / "registrations" / (ident[7:] + ".json")
        require(path.is_file(), "registration %s: file is missing" % ident)
        raw = path.read_bytes()
        require(b3(ID_DOMAIN + raw) == ident,
                "registration %s: id does not match its bytes" % ident)
        require(ident not in regs, "registration %s: listed twice" % ident)
        regs[ident] = load_json(raw)
    return regs


def blob(store, digest):
    """A file of the archive, by its digest, checked."""
    require(re.fullmatch(r"blake3:[0-9a-f]{64}", digest), "store: malformed digest")
    path = store / digest[7:]
    require(path.is_file(), "store: %s is missing" % digest)
    data = path.read_bytes()
    require(b3(data) == digest, "store: the bytes of %s do not have that digest" % digest)
    return data


class Releases:
    """Captured WPSR releases, read from the archive by digest."""

    def __init__(self, ledger, store):
        self.store = store
        self.entries = jsonl(ledger / "wpsr_releases.jsonl")
        self.cache = {}

    def blob(self, digest):
        return blob(self.store, digest)

    def find(self, target_week, release_date):
        hits = [e for e in self.entries
                if e["target_week"] == target_week and e["release_date"] == release_date]
        require(len(hits) <= 1, "two captures for week %s: none is chosen" % target_week)
        return hits[0] if hits else None

    def rows(self, entry):
        digest = entry["bundle_blake3"]
        if digest not in self.cache:
            # Bundles hold floats in fields that are not used here.
            bundle = json.loads(self.blob(digest))
            require(bundle["target_week"] == entry["target_week"]
                    and bundle["release_date"] == entry["release_date"],
                    "bundle %s: week or release date differs from wpsr_releases.jsonl" % digest)
            payload = bundle["evidence"]["payloads"][0]
            require(payload["url"].endswith(".csv"), "bundle: first payload is not the CSV")
            text = self.blob(payload["blake3"]).decode("utf-8-sig")
            self.cache[digest] = list(csv.DictReader(io.StringIO(text)))
        return self.cache[digest]


def outcome_of(reg, releases):
    """The published value as text, or None where no release is captured."""
    series = reg["target_series"]["series"]
    match = re.fullmatch(r"PET\.(.+)\.W", series)
    require(match, "series %s is not a weekly EIA series" % series)
    release_date = reg["resolution"]["release_date"]
    require(reg["resolution"]["vintage_rule"] == {"kind": "FirstRelease"}, "vintage rule")
    week = reg["target_series"]["instance"]
    require(week.startswith("week ending "), "instance is not a week")
    week = week[len("week ending "):]
    entry = releases.find(week, release_date)
    if entry is None:
        return None
    rows = [r for r in releases.rows(entry)
            if r["Sourcekey"] == match.group(1) and r["Frequency"] == "Weekly"
            and r["Date"] == week and r["Release_Date"] == release_date]
    require(len(rows) == 1, "%s: %d weekly rows, need exactly one" % (series, len(rows)))
    row = rows[0]
    require(row["Suppression_Flag"] == "", series + ": value is suppressed")
    require(row["Units"] == reg["quantity"]["unit"], series + ": unit differs")
    return row["Value"]


# ---------------------------------------------------------------- CER (F3)

def cer_url(reg):
    urls = {i["url"] for i in reg["segment"]["inputs"] if i["source_id"] == "SRC:CA-13"}
    require(len(urls) == 1, "the registration does not name one CER file")
    return urls.pop()


def cer_captures(ledger, url):
    """The captures of the file, oldest first."""
    hits = [r for r in jsonl(ledger / "inputs.jsonl") if r.get("url") == url]
    return sorted(hits, key=lambda r: utc(r["utc"]))


def cer_outcome(reg, ledger, store):
    """("pending", None), ("resolved", percent as written) or ("unresolved", why).

    The resolving file is the first capture, by its time, that has a row for the
    week and the region. Later captures are later vintages and are not looked at.
    """
    series = reg["target_series"]["series"]
    match = re.fullmatch(r"CER crude-runs-weekly\.csv; Region=(.+); Percent Of Capacity", series)
    require(match, "series %s is not a CER series" % series)
    region = match.group(1)
    require(reg["quantity"]["region"] == region, series + ": the registration names two regions")
    instance = reg["target_series"]["instance"]
    require(instance.startswith("week ending "), "instance is not a week")
    week = dt.date.fromisoformat(instance[len("week ending "):])
    require(reg["resolution"]["vintage_rule"] == {"kind": "FirstRelease"}, "vintage rule")
    require(reg["resolution"]["release"] == CER_RELEASE % week.isoformat(),
            series + ": the release words are not the ones this scorer implements")
    week_over = utc(reg["quantity"]["horizon"]["end"])
    for capture in cer_captures(ledger, cer_url(reg)):
        name = "CER capture of %s" % capture["utc"]
        require(capture["source_id"] == "SRC:CA-13" and capture["http_status"] == 200,
                name + ": not a good answer of that source")
        text = blob(store, capture["blake3"]).decode("utf-8-sig")
        reader = csv.DictReader(io.StringIO(text))
        require({"Week End", "Region", "Percent Of Capacity"} <= set(reader.fieldnames or ()),
                name + ": a column is missing")
        rows = list(reader)
        # A renamed region must not look like a week that has not come yet.
        require(any(r["Region"] == region for r in rows),
                "%s: no row at all is named %s" % (name, region))
        hits = [r for r in rows if r["Region"] == region
                and dt.datetime.strptime(r["Week End"], "%m/%d/%Y").date() == week]
        if not hits:
            continue
        require(utc(capture["utc"]) >= week_over,
                "%s: it has the week ending %s before that week was over" % (name, week))
        require(len(hits) == 1, "%s: %d rows for %s, week ending %s"
                % (name, len(hits), region, week))
        value = hits[0]["Percent Of Capacity"]
        if value == "":
            return "unresolved", "the first file with the week (captured %s) has no percent" % capture["utc"]
        require(re.fullmatch(r"\d+(\.\d+)?", value or ""),
                "%s: percent %r is not a non-negative decimal" % (name, value))
        return "resolved", value
    return "pending", None


# ---------------------------------------------------------------- score

def cmd_score(args):
    ledger, store = Path(args.ledger), Path(args.store)
    regs = read_ledger(ledger)
    releases = Releases(ledger, store)
    prereg_bytes = (ledger / "preregistration" / "preregistration.json").read_bytes()
    prereg_id = b3(prereg_bytes)
    families = {f["family"]: f for f in load_json(prereg_bytes)["families"]}

    forecasts = {}
    for ident, reg in regs.items():
        if reg["segment"]["role"] == "forecast":
            qid = reg["segment"]["question"]
            require(qid not in forecasts, qid + ": two forecasts")
            forecasts[qid] = (ident, reg)
    for ident, reg in regs.items():
        require(reg["segment"]["question"] in forecasts,
                "registration %s: its question has no forecast" % ident)

    lines, summary = [], {}
    for qid in sorted(forecasts):
        ident, reg = forecasts[qid]
        family = reg["segment"]["family"]
        series = reg["target_series"]["series"]
        status, value = "pending", None
        if family in WPSR_FAMILIES:
            value = outcome_of(reg, releases)
            status = "pending" if value is None else "resolved"
        elif family == "F3":
            status, value = cer_outcome(reg, ledger, store)
        if status != "resolved":
            line = {"qid": qid, "series": series, "status": status}
            if status == "unresolved":
                line["reason"] = value
            lines.append(line)
            continue
        require(reg["segment"]["preregistration"] == prereg_id,
                qid + ": names another preregistration")
        lead = reg["segment"]["lead_class_intended"]
        primary = families[family]["primary_baseline"][lead]
        chosen = reg["baseline"]
        require(chosen["kind"] == primary and chosen["primary"] == primary,
                qid + ": primary baseline differs from the preregistration")
        require(sorted(chosen["registrations"]) == sorted(families[family]["baselines_listed"]),
                qid + ": baselines differ from the preregistered list")

        outcome = Fraction(value)
        require(outcome >= 0, qid + ": outcome outside the support")
        loss = crps(*grid_of(reg, ident), outcome)
        baselines = {}
        losses = {}
        for kind, other_id in sorted(chosen["registrations"].items()):
            require(other_id in regs, "%s: baseline %s is not in the ledger" % (qid, other_id))
            other = regs[other_id]
            require(other["segment"]["role"] == "baseline"
                    and other["segment"]["question"] == qid
                    and other["baseline"]["kind"] == kind
                    and other["baseline"]["primary"] == (kind == primary)
                    and other["target_series"] == reg["target_series"]
                    and other["resolution"] == reg["resolution"],
                    "%s: registration %s is not its %s baseline" % (qid, other_id, kind))
            losses[kind] = crps(*grid_of(other, other_id), outcome)
            baselines[kind] = {"id": other_id, "loss": frac(losses[kind])}
        skill = relative_skill(loss, losses[primary])
        lines.append({
            "qid": qid, "series": series, "outcome": value,
            "forecast": {"id": ident, "loss": frac(loss)},
            "baselines": baselines, "primary_baseline": primary,
            "difference": frac(loss - losses[primary]),
            "relative_skill": None if skill is None else frac(skill),
        })
        part = summary.setdefault(family, {"n": 0, "forecast": Fraction(0),
                                           "primary": primary, "baselines": {}})
        part["n"] += 1
        part["forecast"] += loss
        for kind, value_ in losses.items():
            part["baselines"][kind] = part["baselines"].get(kind, Fraction(0)) + value_

    for line in lines:
        emit(line)
    for family in sorted(summary):
        part = summary[family]
        n = part["n"]
        mean = part["forecast"] / n
        means = {k: v / n for k, v in part["baselines"].items()}
        skill = relative_skill(mean, means[part["primary"]])
        emit({"family": family, "questions": n, "mean_forecast_loss": frac(mean),
              "mean_baseline_loss": {k: frac(v) for k, v in sorted(means.items())},
              "primary_baseline": part["primary"],
              "mean_difference": frac(mean - means[part["primary"]]),
              "relative_skill_of_means": None if skill is None else frac(skill)})


# ---------------------------------------------------------------- chain

def cmd_chain(args):
    ledger = Path(args.ledger)
    fmt = load_json((ledger / "format.json").read_bytes())
    previous = b3(GENESIS_DOMAIN + fmt["ledger"].encode())
    require(previous == fmt["genesis"], "genesis: format.json does not follow its own rule")
    require(fmt["id"]["domain"].encode() == ID_DOMAIN, "format.json names another id domain")
    seen = set()
    for number, entry in enumerate(jsonl(ledger / "ledger.jsonl"), 1):
        ident = entry["id"]
        name = "registration %s (seq %d)" % (ident, number)
        require(re.fullmatch(r"blake3:[0-9a-f]{64}", ident), name + ": malformed id")
        path = ledger / "registrations" / (ident[7:] + ".json")
        require(path.is_file(), name + ": file is missing")
        raw = path.read_bytes()
        try:
            body = load_json(raw)
            encoded = canonical(body)
        except ValueError as error:
            raise CheckFailed("%s: not readable: %s" % (name, error))
        require(b3(ID_DOMAIN + encoded) == ident, name + ": recomputed id differs")
        require(encoded == raw, name + ": file is not in canonical form")
        require(hashlib.sha256(raw).hexdigest() == entry["sha256"], name + ": SHA-256 differs")
        require(entry["seq"] == number, name + ": sequence number differs")
        require(body.get("chain_prev") == previous,
                name + ": chain_prev does not name the registration before it")
        previous = ident
        seen.add(path.name)
    extra = sorted(p.name for p in (ledger / "registrations").glob("*.json") if p.name not in seen)
    require(not extra, "registration %s: a file that the ledger does not list" % (extra[:1],))
    emit({"command": "chain", "registrations": len(seen), "head": previous, "result": "ok"})


# ---------------------------------------------------------------- stamps

def utc(text):
    return dt.datetime.fromisoformat(text.replace("Z", "+00:00"))


def token_time(text):
    match = re.search(r"^Time stamp: (\w{3}) +(\d+) (\d\d):(\d\d):(\d\d)(?:\.\d+)? (\d{4}) GMT$",
                      text, re.MULTILINE)
    require(match, "token has no readable time")
    months = "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec".split()
    month, day, hour, minute, second, year = match.groups()
    return dt.datetime(int(year), months.index(month) + 1, int(day), int(hour),
                       int(minute), int(second), tzinfo=dt.timezone.utc)


def check_stamp(openssl, ledger, ident, tsa):
    """One token. Returns its time; raises CheckFailed with the token's name."""
    name = "registration %s, %s" % (ident, tsa["id"])
    try:
        body_path = ledger / "registrations" / (ident[7:] + ".json")
        folder = ledger / "receipts" / ident[7:]
        token = folder / (tsa["id"] + ".tsr")
        chain = folder / (tsa["id"] + ".chain.pem")
        anchor = ledger / tsa["anchor"]
        for path in (body_path, token, chain, anchor):
            require(path.is_file(), "%s is missing" % path.name)
        require(b3(anchor.read_bytes()) == tsa["anchor_blake3"],
                "root certificate differs from format.json")
        reply = subprocess.run([openssl, "ts", "-reply", "-in", str(token), "-text"],
                               capture_output=True)
        require(reply.returncode == 0, "token is not readable")
        stamped = token_time(reply.stdout.decode(errors="replace"))
        # Certificates are judged at the token's own time, so an old token stays checkable.
        verify = subprocess.run(
            [openssl, "ts", "-verify", "-data", str(body_path), "-in", str(token),
             "-CAfile", str(anchor), "-untrusted", str(chain),
             "-attime", str(int(stamped.timestamp()))], capture_output=True)
        require(verify.returncode == 0 and b"Verification: OK" in verify.stdout + verify.stderr,
                "openssl ts -verify refused it")
        body = load_json(body_path.read_bytes())
        cutoff = utc(body["release_due"])
        latest = stamped + dt.timedelta(seconds=int(tsa["accuracy_fallback_s"]))
        require(latest < cutoff, "token time %s is not before the cutoff %s"
                % (stamped.isoformat(), cutoff.isoformat()))
        return stamped, cutoff
    except CheckFailed as error:
        raise CheckFailed("%s: %s" % (name, error))
    except (OSError, ValueError, KeyError) as error:
        raise CheckFailed("%s: %s" % (name, error))


def cmd_stamps(args):
    ledger = Path(args.ledger)
    if shutil.which(args.openssl) is None:
        raise WrongUse("no such program: " + args.openssl)
    fmt = load_json((ledger / "format.json").read_bytes())
    tsas = fmt["tsas"]
    require(len(tsas) == 2 and tsas[0]["id"] != tsas[1]["id"], "format.json: need two TSAs")
    idents = [e["id"] for e in jsonl(ledger / "ledger.jsonl")]
    require(idents, "the ledger is empty")
    jobs = [(i, t) for i in idents for t in tsas]
    with ThreadPoolExecutor(max_workers=8) as pool:
        results = list(pool.map(lambda job: _try(check_stamp, args.openssl, ledger, *job), jobs))
    for result in results:
        if isinstance(result, CheckFailed):
            raise result
    version = subprocess.run([args.openssl, "version"], capture_output=True, text=True)
    emit({"command": "stamps", "registrations": len(idents), "tokens": len(results),
          "openssl": version.stdout.strip(),
          "earliest": min(r[0] for r in results).isoformat(),
          "latest": max(r[0] for r in results).isoformat(),
          "smallest_margin_s": int(min((c - s).total_seconds() for s, c in results)),
          "result": "ok"})


def _try(function, *args):
    try:
        return function(*args)
    except CheckFailed as error:
        return error


# ---------------------------------------------------------------- tamper

def copy_inputs(ledger, store, target):
    """Copy only what the other commands read."""
    new_ledger, new_store = target / "ledger", target / "store"
    new_ledger.mkdir()
    new_store.mkdir()
    for name in ("format.json", "ledger.jsonl", "questions.json", "wpsr_releases.jsonl",
                 "inputs.jsonl"):
        shutil.copyfile(ledger / name, new_ledger / name)
    for name in ("preregistration", "registrations", "receipts", "tsa"):
        shutil.copytree(ledger / name, new_ledger / name)
    for entry in jsonl(ledger / "wpsr_releases.jsonl"):
        digest = entry["bundle_blake3"][7:]
        shutil.copyfile(store / digest, new_store / digest)
        payload = json.loads((store / digest).read_bytes())["evidence"]["payloads"][0]["blake3"][7:]
        shutil.copyfile(store / payload, new_store / payload)
    for reg in read_ledger(ledger).values():
        if reg["segment"]["family"] == "F3":
            for capture in cer_captures(ledger, cer_url(reg)):
                digest = capture["blake3"][7:]
                shutil.copyfile(store / digest, new_store / digest)
    return new_ledger, new_store


def run_self(*arguments):
    return subprocess.run([sys.executable, "-I", "-B", str(Path(__file__).resolve()), *arguments],
                          capture_output=True, text=True)


def change_outcome(ledger, store):
    entry = [e for e in jsonl(ledger / "wpsr_releases.jsonl") if e["target_week"] == "2026-12-11"][0]
    bundle = json.loads((store / entry["bundle_blake3"][7:]).read_bytes())
    path = store / bundle["evidence"]["payloads"][0]["blake3"][7:]
    data = path.read_bytes()
    pattern = rb"(,W_NA_YUP_R10_PER,Weekly,)(\d+\.\d)"
    match = re.search(pattern, data)
    require(match, "tamper: the row to change was not found")
    old = match.group(2)
    new = old[:-1] + (b"0" if old[-1:] != b"0" else b"1")
    path.write_bytes(data[:match.start(2)] + new + data[match.end(2):])
    return "raw CSV %s: PADD 1 weekly utilization %s changed to %s, file name kept" % (
        path.name[:12], old.decode(), new.decode())


def forecast_of(ledger, start):
    for ident, reg in read_ledger(ledger).items():
        if reg["segment"]["question"].startswith(start) and reg["segment"]["role"] == "forecast":
            return ident, reg
    raise CheckFailed("tamper: no forecast for " + start)


def change_byte(ledger, store):
    ident, _ = forecast_of(ledger, "F1-PADD1-")
    path = ledger / "registrations" / (ident[7:] + ".json")
    data = bytearray(path.read_bytes())
    at = data.index(b'"values":["') + len(b'"values":["')
    old = chr(data[at])
    data[at] = ord("1") if old != "1" else ord("2")
    path.write_bytes(bytes(data))
    return "registration %s: byte %d changed from %s to %s" % (ident[:19], at, old, chr(data[at]))


def change_baseline(ledger, store):
    ident, reg = forecast_of(ledger, "F1-PADD1-")
    _, other = forecast_of(ledger, "F1-PADD2-")
    old = reg["baseline"]["registrations"]["SeasonalNaive"]
    new = other["baseline"]["registrations"]["SeasonalNaive"]
    path = ledger / "registrations" / (ident[7:] + ".json")
    path.write_bytes(path.read_bytes().replace(old.encode(), new.encode()))
    return "registration %s: primary baseline %s replaced by %s (PADD 2's)" % (
        ident[:19], old[:19], new[:19])


def forge(ledger, store):
    """Change one forecast and repair everything that is ours to repair: ids, digests, links and file names."""
    target, _ = forecast_of(ledger, "F1-PADD5-")
    entries = jsonl(ledger / "ledger.jsonl")
    previous = b3(GENESIS_DOMAIN + load_json((ledger / "format.json").read_bytes())["ledger"].encode())
    renamed, lines = {}, []
    for entry in entries:
        old = entry["id"]
        path = ledger / "registrations" / (old[7:] + ".json")
        text = path.read_text(encoding="utf-8")
        for before, after in renamed.items():
            text = text.replace(before, after)
        body = load_json(text)
        body["chain_prev"] = previous
        if old == target:
            # Seven points lower: as if the forecaster had seen the outcome.
            body["dist"]["values"] = [str(Decimal(v) - 7) for v in body["dist"]["values"]]
        raw = canonical(body)
        previous = b3(ID_DOMAIN + raw)
        renamed[old] = previous
        path.rename(path.with_name(previous[7:] + ".json")).write_bytes(raw)
        (ledger / "receipts" / old[7:]).rename(ledger / "receipts" / previous[7:])
        lines.append(canonical({"id": previous, "seq": entry["seq"], "sha256": hashlib.sha256(raw).hexdigest()}))
    (ledger / "ledger.jsonl").write_bytes(b"\n".join(lines) + b"\n")
    return "registration %s: every quantile 7 lower, then all ids, digests and links made again" % target[:19]


def cmd_tamper(args):
    ledger, store = Path(args.ledger), Path(args.store)

    def judge(folder):
        """The exit code and the words of each command over a copy."""
        copy_l, copy_s = folder / "ledger", folder / "store"
        commands = {"chain": ["chain", "--ledger", str(copy_l)],
                    "score": ["score", "--ledger", str(copy_l), "--store", str(copy_s)],
                    "stamps": ["stamps", "--ledger", str(copy_l), "--openssl", args.openssl]}
        done = {name: run_self(*command) for name, command in commands.items()}
        return {name: (run.returncode, run.stderr.strip()) for name, run in done.items()}

    def one(case):
        name, change, _ = case
        with tempfile.TemporaryDirectory(prefix="rc25-tamper-") as folder:
            copies = copy_inputs(ledger, store, Path(folder))
            what = change(*copies)
            return name, what, judge(Path(folder))

    # What has to notice each change. The forger's ledger is sound in itself, so only the time stamps can tell.
    cases = (("none", lambda *_: "nothing", ()), ("outcome", change_outcome, ("score",)),
             ("registration_byte", change_byte, ("chain", "score", "stamps")),
             ("baseline_choice", change_baseline, ("chain", "score", "stamps")),
             ("forged_ledger", forge, ("stamps",)))
    with ThreadPoolExecutor(max_workers=len(cases)) as pool:
        results = list(pool.map(one, cases))
    wrong = []
    for (name, what, said), (_, _, expected) in zip(results, cases):
        noticed = {command: words for command, (code, words) in said.items() if code == 8}
        emit({"case": name, "changed": what, "noticed_by": noticed})
        broken = [command for command, (code, _) in said.items() if code not in (0, 8)]
        if broken or tuple(noticed) != expected:
            wrong.append(name)
    require(not wrong, "not noticed as it should be: " + ", ".join(wrong))


# ---------------------------------------------------------------- main

def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    sub = parser.add_subparsers(dest="command", required=True)
    for name, function, options in (
            ("score", cmd_score, ("ledger", "store")),
            ("chain", cmd_chain, ("ledger",)),
            ("stamps", cmd_stamps, ("ledger", "openssl")),
            ("tamper", cmd_tamper, ("ledger", "store", "openssl"))):
        command = sub.add_parser(name)
        command.set_defaults(function=function)
        for option in options:
            command.add_argument("--" + option, required=True)
    args = parser.parse_args(argv)
    try:
        for option in ("ledger", "store"):
            value = getattr(args, option, None)
            if value is not None and not Path(value).is_dir():
                raise WrongUse("not a folder: " + value)
        args.function(args)
    except WrongUse as error:
        print(str(error), file=sys.stderr)
        return 2
    except CheckFailed as error:
        print(str(error).replace("\n", " "), file=sys.stderr)
        return 8
    except (OSError, ValueError, KeyError, IndexError, TypeError) as error:
        print("check could not be completed: %s: %s" % (type(error).__name__, error),
              file=sys.stderr)
        return 8
    return 0


if __name__ == "__main__":
    sys.exit(main())
