#!/usr/bin/env python3
"""Look every figure and solubility point of tests/fixtures/plant up in the document it was copied from.

    python3 -I scripts/plant/check_figures.py --papers DIR [--fetch]

DIR holds one file per source, named by its id. --fetch downloads the missing ones, each to its own file. A file that is
not the recorded one, byte for byte, fails, unless the source is marked `varies`: some archives print the time of the
download into the document. A figure passes when it is printed on the page recorded beside it; for a
source without pages, when it is printed anywhere. That catches a wrong digit. It cannot tell a right number copied from
the wrong row. A page recorded as `image 316` means that the number stands in a picture, where only an eye can check it; the
last line counts those. The survey of sour water strippers and the tables of pressures over sour water are such pictures as a
whole. `plant_figures.rs` checks the survey against itself, and `plant_sour_water.rs` computes the printed pressures again. Exits 1 and lists every failure. Needs pdftotext for the PDFs.
"""
import argparse
import csv
import hashlib
import re
import subprocess
import sys
import zipfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
TANKS = "ap42-7.1-1997"  # the source of tank_losses.tsv
CRUDES = "stratiev-2022"  # the source of crude_cuts.tsv
RUNS = "stratiev-2023-runs"  # the source of cracker_runs.tsv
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
    if data.startswith(b"PK"):  # a supplement: one document in an archive
        with zipfile.ZipFile(path) as archive:
            data = archive.read(next(n for n in archive.namelist() if n.endswith(".pdf")))
    if data.startswith(b"%PDF"):
        return subprocess.run(["pdftotext", "-layout", "-", "-"], input=data, capture_output=True, check=True).stdout.decode("utf-8").split("\f")
    text = data.decode("utf-8")
    if text.lstrip("\ufeff \n").startswith("<"):  # markup; elsewhere a "<" is only a character
        text = re.sub(r"<[^>]+>", " ", text)
    return [re.sub(r"\s+", " ", text)]


def read(source, folder):
    """The pages of a source, or what is wrong with its file."""
    path = folder / source["id"]
    if not path.exists():
        return "no file"
    if source["sha256"] not in ("varies", hashlib.sha256(path.read_bytes()).hexdigest()):
        return "not the recorded file"
    return pages(path)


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
    with ThreadPoolExecutor(4) as pool:
        for name, found in zip(sources, pool.map(lambda s: read(s, asked.papers), sources.values())):
            if isinstance(found, str):
                wrong.append(f"{name}: {found}")
            else:
                text[name] = found
    figures = table("figures.tsv")
    pictured = sum(f["page"].startswith("image ") for f in figures)
    for f in figures:
        if f["source"] not in text or f["page"].startswith("image "):
            continue
        there = text[f["source"]]
        page = there[0] if f["page"] == "-" else there[int(f["page"]) - 1]
        # Columns of fixed width leave no space before a minus sign.
        before = "" if re.fullmatch(r"-\d\.\d{8}E[+-]\d\d", f["printed"]) else r"(?<![\d.])"
        if not re.search(rf"{before}{re.escape(f['printed'])}(?![\d])", page):
            wrong.append(f"{f['case']} {f['quantity']}: {f['printed']!r} is not on page {f['page']} of {f['source']}")
    # Solubility points are compared as numbers: the scan prints 26.40 where the table here has 26.4.
    points = table("amine_solubility.tsv")
    numbers = {}
    for p in points:
        if p["source"] not in text:
            continue
        there = text[p["source"]]
        key = p["source"], p["page"]
        if key not in numbers:
            page = re.sub(r"(\d) ?\. ?(?=\d)", r"\1.", there[0] if p["page"] == "-" else there[int(p["page"]) - 1])
            numbers[key] = {float(n) for n in re.findall(r"\d+(?:\.\d+)?", page)}
        for column in ("temperature_k", "strength", "h2s", "co2", "h2s_pressure", "co2_pressure"):
            if p[column] != "-" and float(p[column]) not in numbers[key]:
                wrong.append(f"solubility {p['source']} page {p['page']}: {column} {p[column]} is not there")
    # A tank test's numbers stand in the line that names the tank, on its page or among the parameters two pages before.
    tanks = table("tank_losses.tsv")
    for t in tanks:
        if TANKS not in text:
            break
        last = int(t["page"])
        lines = "\n".join(text[TANKS][last - 3 : last]).splitlines()
        own = [line for line in lines if re.match(rf"\s*{re.escape(t['test'])}\s", line)] or lines
        there = {float(n) for line in own for n in re.findall(r"\d+(?:\.\d+)?", line)}
        for column in ("vapor_pressure_psi", "diameter_ft", "predicted_lb_d", "measured_lb_d"):
            if t[column] != "-" and float(t[column]) not in there:
                wrong.append(f"tank {t['test']} page {t['page']}: {column} {t[column]} is not there")
    # A crude's numbers stand in one line of its page, in the order of the table. That each stands in its column is checked by the sums in
    # crates/forl-unitops/tests/plant_crude_cuts.rs.
    cuts = 0
    for row in table("crude_cuts.tsv"):
        if CRUDES not in text or row["nr"] == "0":
            continue
        wanted = " ".join(n for n in row["printed"].split() if n != "-")
        lines = [" ".join(re.findall(r"\d+(?:[.,]\d+)?", line)) for line in text[CRUDES][int(row["page"]) - 1].splitlines()]
        cuts += wanted.count(" ") + 1
        if not any(f" {wanted} " in f" {line} " for line in lines):
            wrong.append(f"{row['crude']} {row['quantity']}: not in a line of page {row['page']}")
    # A run of the cracker stands in two lines, one for each table of its source, and both begin with its number and its date.
    runs = 0
    for row in table("cracker_runs.tsv"):
        if RUNS not in text:
            break
        number, date, *values = row.values()
        for part in (values[:16], values[16:]):
            runs += len(part)
            wanted = " ".join([number, date, *part])
            if not any(wanted == " ".join(line.split()) for page in text[RUNS] for line in page.splitlines()):
                wrong.append(f"run {number} of the cracker: {wanted} is not a line of {RUNS}")
    surveyed, pressures = len(table("sour_water_strippers.tsv")), len(table("sour_water_equilibrium.tsv"))
    for line in wrong:
        print(line)
    print(f"{len(text)} of {len(sources)} sources read, {len(figures)} figures ({pictured} in pictures, not checked), {len(points)} solubility points, {len(tanks)} tank tests, {cuts} numbers of crudes, {runs} of a cracker's runs, {surveyed} strippers and {pressures} sour waters (in pictures, not checked), {len(wrong)} failures")
    return bool(wrong)


sys.exit(main())
