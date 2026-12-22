#!/usr/bin/env python3
"""Look every figure of tests/fixtures/plant up in the document it was copied from.

    python3 -I scripts/plant/check_figures.py --papers DIR [--fetch]

DIR holds one file per source, named by its id. --fetch downloads the missing ones, each to its own file. A file that is
not the recorded one, byte for byte, fails, unless the source is marked `varies`: some archives print the time of the
download into the document. A figure passes when it is printed on the page recorded beside it; for a
source without pages, when it is printed anywhere. That catches a wrong digit. It cannot tell a right number copied from
the wrong row. Exits 1 and lists every failure. Needs pdftotext for the PDFs.
"""
import argparse
import csv
import hashlib
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
CLIENT = "Mozilla/5.0 (compatible; public-records-archive-capture/0.1)"


def table(name):
    with open(HERE / name, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


def fetch(source, folder):
    target = folder / source["id"]
    if not target.exists():
        subprocess.run(["curl", "-sSfL", "--max-time", "60", "--retry", "3", "--retry-delay", "3", "-A", CLIENT, "-o", str(target), source["address"]], check=False)


def pages(path):
    data = path.read_bytes()
    if data.startswith(b"%PDF"):
        return subprocess.run(["pdftotext", "-layout", str(path), "-"], capture_output=True, text=True, check=True).stdout.split("\f")
    return [re.sub(r"\s+", " ", re.sub(r"<[^>]+>", " ", data.decode("utf-8")))]


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("--papers", type=Path, required=True)
    ask.add_argument("--fetch", action="store_true")
    asked = ask.parse_args()
    sources = {s["id"]: s for s in table("sources.tsv")}
    if asked.fetch:
        asked.papers.mkdir(parents=True, exist_ok=True)
        with ThreadPoolExecutor(2) as pool:
            list(pool.map(lambda s: fetch(s, asked.papers), sources.values()))
    text, wrong = {}, []
    for name, source in sources.items():
        path = asked.papers / name
        if not path.exists():
            wrong.append(f"{name}: no file")
        elif source["sha256"] not in ("varies", hashlib.sha256(path.read_bytes()).hexdigest()):
            wrong.append(f"{name}: not the recorded file")
        else:
            text[name] = pages(path)
    figures = table("figures.tsv")
    for f in figures:
        if f["source"] not in text:
            continue
        there = text[f["source"]]
        page = there[0] if f["page"] == "-" else there[int(f["page"]) - 1]
        if not re.search(rf"(?<![\d.]){re.escape(f['printed'])}(?![\d])", page):
            wrong.append(f"{f['case']} {f['quantity']}: {f['printed']!r} is not on page {f['page']} of {f['source']}")
    for line in wrong:
        print(line)
    print(f"{len(text)} of {len(sources)} sources read, {len(figures)} figures, {len(wrong)} failures")
    return bool(wrong)


sys.exit(main())
