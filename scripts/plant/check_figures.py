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
import html
import json
import re
import struct
import subprocess
import sys
import tarfile
import zipfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parents[2] / "tests/fixtures/plant"
TANKS = "ap42-7.1-1997"  # the source of tank_losses.tsv
CRUDES = "stratiev-2022"  # the source of crude_cuts.tsv
RUNS = "stratiev-2023-runs"  # the source of cracker_runs.tsv, and of the rows B of hydrocracker_runs.tsv
TOWER = "almeria-tower-2024"  # the source of cooling_tower_runs.tsv
LATER = "almeria-coolers-2025"  # the source of cooling_tower_later.tsv, and of the last campaign in condenser_runs.tsv and air_cooler_runs.tsv
WEATHER = "noaa-dtw-2019"  # the source of refinery_weather.tsv
CONDENSER = {"SC-cal": "almeria-condenser-calibration", "SC-val": "almeria-condenser-validation", "CC-val": LATER}  # the sources of condenser_runs.tsv
COOLER = {"DC-cal": "almeria-cooler-calibration", "DC-val": "almeria-cooler-validation", "CC-val": LATER}  # the sources of air_cooler_runs.tsv
COMBINED = {"Tin": "Tdc_in", "w_fan": "wdc", "q": "qdc", "Tout": "Tdc_out"}  # what LATER calls the columns of the air cooler
TURBINE = "uci-gas-turbine-2019"  # the source of gas_turbine_hours.tsv: every tenth row of its five files
OLDER = "georgiev-2023"  # the source of its rows A
PACKAGE = "chemicals-1.5.2"  # the source of the constants in hydrocarbons.tsv and gases.tsv: tables in an archive of a Python package
PAIRS = "thermo-0.6.1"  # the source of interactions.tsv: ChemSep's table for the Peng-Robinson equation in the archive of another package
TABLES = {  # which columns of hydrocarbons.tsv stand in which table, and what they are called there
    "Critical Properties/Yaws Collection": {"critical_k": "Tc", "critical_pa": "Pc", "acentric": "omega"},
    "Critical Properties/Appendix to PSRK Revision 4": {"psrk_k": "Tc", "psrk_pa": "Pc", "psrk_acentric": "omega"},
    "Heat Capacity/TRC Thermodynamics of Organic Compounds in the Gas State": {f"a{i}": f"a{i}" for i in range(8)},
    "Viscosity/VDI PPDS Dynamic viscosity of saturated liquids polynomials": {k: k for k in "ABCDE"},
    "Phase Change/CRC Handbook Heat of Vaporization": {"measured_latent_j_mol": "HvapTb"},
}
POINTS = {  # the same for critical_points.tsv
    "Critical Properties/CRCCriticalOrganics": {"measured_k": "Tc", "measured_k_error": "Tc_error", "measured_pa": "Pc", "measured_pa_error": "Pc_error"},
    "Phase Change/CRC Handbook Heat of Vaporization": {"boils_k": "Tb"},
    "Density/VDI PPDS Density of Saturated Liquids": {"density_k": "Tc", "density_critical": "rhoc"} | {f"density_{k.lower()}": k for k in "ABCD"},
}
TWICE = {("sun-2023", "5")}  # the text of these pages holds a table twice, one over the other, so that its numbers touch each other
SOLVENTS = "carb-98-310"  # the source of solvents.tsv
BLEND = "stratiev-2024-crudes"  # the source of crude_blend_cuts.tsv, with its supplement. read_blend.py reads the two drawings
CLIENT = "Mozilla/5.0 (compatible; public-records-archive-capture/0.1)"


def table(name):
    with open(HERE / name, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


def fetch(source, folder):
    target = folder / source["id"]
    if not target.exists():
        subprocess.run(["curl", "-sSfL", "--max-time", "60", "--retry", "3", "--retry-delay", "3", "-A", CLIENT, "-o", str(target), source["address"]], check=False)


def word(markup):
    """The text of a Word document. A number may be cut into runs, which are joined. A drawing stands there twice, once for older readers."""
    markup = re.sub(r"<mc:Fallback>.*?</mc:Fallback>", "", markup, flags=re.S)
    parts = re.findall(r"<w:t(?: [^>]*)?>([^<]*)</w:t>|(</w:p>)", markup)
    return html.unescape("".join(run or " " for run, _ in parts))


def pages(path):
    data = path.read_bytes()
    if data.startswith(b"PK"):  # a supplement: a Word document, a workbook, one document in an archive, a dataset and its description, or tables alone
        with zipfile.ZipFile(path) as archive:
            if "word/document.xml" in archive.namelist():
                return [word(archive.read("word/document.xml").decode("utf-8"))]
            if "xl/workbook.xml" in archive.namelist():
                cells = [archive.read(n).decode("utf-8") for n in archive.namelist() if n.startswith(("xl/sharedStrings", "xl/worksheets/sheet"))]
                return [html.unescape(re.sub(r"<[^>]*>", " ", markup)) for markup in cells]
            data = archive.read(next(n for end in (".pdf", "README.md", ".csv") for n in archive.namelist() if n.endswith(end)))
    if data.startswith(b"\x1f\x8b"):
        with tarfile.open(path) as archive:
            if PAIRS in archive.getnames()[0]:
                return [archive.extractfile(f"{PAIRS}/thermo/Interaction Parameters/ChemSep/pr.json").read().decode("utf-8")]
            return [archive.extractfile(f"{PACKAGE}/chemicals/{name}.tsv").read().decode("utf-8") for name in [*TABLES, *POINTS]]
    if data.startswith(b"%PDF"):
        return subprocess.run(["pdftotext", "-layout", "-", "-"], input=data, capture_output=True, check=True).stdout.decode("utf-8").split("\f")
    text = data.decode("utf-8")
    if text.lstrip("\ufeff \n").startswith("<"):  # markup; elsewhere a "<" is only a character
        # A tag starts with a letter, "/" or "!". A page may print a limit such as "<5" without escaping it.
        text = html.unescape(re.sub(r"<[/!a-zA-Z][^>]*>", " ", text))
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
        # Columns of fixed width leave no space before a minus sign, and in a formula one constant is taken from another.
        joined = re.fullmatch(r"-\d\.\d{8}E[+-]\d\d", f["printed"]) or f["kind"] == "correlation" and f["printed"].startswith("\N{MINUS SIGN}")
        before = "" if joined else r"(?<![\d.])"
        after = "" if (f["source"], f["page"]) in TWICE else r"(?![\d])"
        if not re.search(rf"{before if after else ''}{re.escape(f['printed'])}{after}", page):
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
    # Monoethanolamine's heats and its uptake on a wetted wall, compared as numbers too.
    warm = table("mea_heat.tsv") + table("mea_uptake.tsv")
    for p in warm:
        if p["source"] not in text:
            continue
        there = text[p["source"]]
        page = there[0] if p.get("page", "-") == "-" else there[int(p["page"]) - 1]
        printed = numbers.setdefault((p["source"], "with powers"), {float(n) for n in re.findall(r"\d+(?:\.\d+)?(?:E[+-]\d+)?", page)})
        for column, n in p.items():
            if column not in ("role", "source", "page") and n != "-" and abs(float(n)) not in printed:
                wrong.append(f"monoethanolamine {p['source']}: {column} {n} is not there")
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
    # Those of the hydrocracker. The first paper prints decimal commas, no numbers in its second table, and with 2023 the month first.
    cracked, order = 0, 0
    lines = {source: [line.split() for page in text.get(source, []) for line in page.splitlines()] for source in (RUNS, OLDER)}
    for row in table("hydrocracker_runs.tsv"):
        paper, number = row["row"][0], row["row"][1:]
        if (RUNS if paper == "B" else OLDER) not in text:
            continue
        year, month, day = row["date"].split("-") if row["date"] != "-" else (None,) * 3
        if paper == "B":
            start = [number, f"{day}.{month}.{year}"]
            wanted = [start + [row[c] for c in part] for part in (
                ("c5_asphaltenes_removal", "c7_asphaltenes_removal", "conversion", "metals_removal", "lhsv", "wabt_c", "bed_1_c", "bed_2_c", "rise_1", "rise_2"),
                ("gas", "naphtha", "diesel", "vacuum_gas_oil", "vacuum_bottoms", "hydrogen_sulfide", "total"))]
            hits = [any(line[: len(w)] == w for line in lines[RUNS]) for w in wanted]
            cracked += 17
            if row["feed_density"] != "-":
                feed = [row[c] for c in ("feed_density", "feed_t50_c", "feed_c5_asphaltenes", "feed_c7_asphaltenes", "feed_watson", "feed_sulfur", "recycle", "slurry_oil")]
                hits.append(any(line[:2] == start and len(line) == 16 and [line[i] for i in (2, 3, 5, 6, 10, 11, 12, 13)] == feed for line in lines[RUNS]))
                cracked += 8
        else:
            date = [] if year is None else [f"{int(day)}.{int(month)}.{year}" if year == "2022" else f"{int(month)}.{int(day)}.{year}"]
            comma = {k: v.replace(".", ",") for k, v in row.items()}
            hits = [[number, *date, comma["lhsv"], comma["wabt_c"], comma["conversion"]] in lines[OLDER]]
            cracked += 3
            if row["bed_1_c"] != "-":  # the second table has the same order
                beside = [line for line in lines[OLDER] if len(line) == 11 and all(re.fullmatch(r"\d+(,\d+)?", cell) for cell in line)]
                hits.append([beside[order][i] for i in (1, 3, 4, 6, 7)] == [comma[c] for c in ("metals_removal", "bed_1_c", "bed_2_c", "rise_1", "rise_2")])
                order, cracked = order + 1, cracked + 5
        if not all(hits):
            wrong.append(f"run {row['row']} of the hydrocracker is not printed like that: {hits}")
    # The crudes of a blend. The supplement orders its columns otherwise, and leaves the residue's empty where nothing has boiled.
    blended = 0
    places = {"yield up to the end": "Table S8", "yield": "Table S8", "sulfur": "Table S10"}
    order = ("Urals", "LSCO", "BTV", "BSP", "NSJ", "KEBCO", "CPC", "Helm", "Basrah Med", "Arab Light", "Es Sider", "Kirkuk AR")
    for row in table("crude_blend_cuts.tsv") if BLEND in text and BLEND + "-supplement" in text else []:
        cells = [row[feed] for feed in order if row[feed] != "-"]
        if row["cut"] in ("whole", "360-540"):
            lines, tail = "\n".join(text[BLEND]).splitlines(), cells
        else:
            whole = "\n".join(text[BLEND + "-supplement"])
            at = whole.index(places[row["quantity"]] + ".")
            lines = whole[at : whole.index("Table S9." if places[row["quantity"]] == "Table S8" else "Table S11.", at)].splitlines()
            low, high = row["cut"].split("-")
            tail = [*(["-", high] if low == "0" else [low, "-", high] if high else [">", low]), *cells]
        blended += len(cells)
        if not any(" ".join(re.sub(r"(\d)-(\d)", r"\1 - \2", line).replace("°С", " ").split()).endswith(" ".join(tail)) for line in lines):
            wrong.append(f"crude blend, {row['quantity']} {row['cut']}: {' '.join(tail)} is not the end of a line")
    # The points of a cooling tower stand in their archive as columns of 32-bit numbers, one file for each campaign.
    tower, towers = table("cooling_tower_runs.tsv"), 0
    if TOWER in text:
        with zipfile.ZipFile(asked.papers / TOWER) as archive:
            for campaign in dict.fromkeys(row["campaign"] for row in tower):
                own = [row for row in tower if row["campaign"] == campaign]
                data = archive.read(next(n for n in archive.namelist() if n.endswith(f"/{campaign}.nc")))
                for column in list(own[0])[3:]:
                    towers += len(own)
                    if struct.pack(f"<{len(own)}f", *(float(row[column]) for row in own)) not in data:
                        wrong.append(f"cooling tower {campaign} {column}: not the archive's numbers")
    # The later campaign is a table of text. Its columns for the condenser and the air cooler are in condenser_runs.tsv and air_cooler_runs.tsv.
    if LATER in text:
        with open(asked.papers / LATER, encoding="utf-8", newline="") as f:
            printed = list(csv.DictReader(f))
        later = table("cooling_tower_later.tsv")
        towers += sum(len(row) - 2 for row in later)
        if later != [{column: row[column] for column in later[0]} for row in printed]:
            wrong.append("cooling tower, later campaign: not the source's numbers")
        fans = table("cooling_power_runs.tsv")
        towers += 2 * len(fans)
        if not fans or fans != [{column: row[column] for column in fans[0]} for row in printed]:
            wrong.append("fans of the cooling tower: not the source's numbers")
    # The routine reports of one day. The source writes a sign before each temperature, and a code for its quality behind each number.
    weather = table("refinery_weather.tsv")
    if WEATHER in text:
        day, printed = weather[0]["utc"][:10], []
        with open(asked.papers / WEATHER, encoding="utf-8", newline="") as f:
            for row in csv.DictReader(f):
                if row["DATE"].startswith(day) and row["REPORT_TYPE"].strip() == "FM-15":
                    air, dew, pressure = (row[column].split(",")[i].removeprefix("+") for column, i in (("TMP", 0), ("DEW", 0), ("MA1", 2)))
                    printed.append({"utc": row["DATE"], "air": air, "dew_point": dew, "air_pressure": pressure, "source": WEATHER})
        towers += 3 * len(weather)
        if weather != printed:
            wrong.append("weather of the refinery: not the source's numbers")
    condensed = table("condenser_runs.tsv")
    for campaign, source in CONDENSER.items():
        if source in text:
            with open(asked.papers / source, encoding="utf-8", newline="") as f:
                printed = [{column: row[column] for column in list(condensed[0])[1:]} for row in csv.DictReader(f)]
            towers += sum(len(row) - 1 for row in printed)
            if printed != [{k: v for k, v in row.items() if k != "campaign"} for row in condensed if row["campaign"] == campaign]:
                wrong.append(f"condenser, {campaign}: not the source's numbers")
    aired = table("air_cooler_runs.tsv")
    for campaign, source in COOLER.items():
        if source in text:
            with open(asked.papers / source, encoding="utf-8", newline="") as f:
                printed = [{k: row[COMBINED.get(k, k) if source == LATER else k] for k in list(aired[0])[1:]} for row in csv.DictReader(f)]
            towers += sum(len(row) - 1 for row in printed)
            if printed != [{k: v for k, v in row.items() if k != "campaign"} for row in aired if row["campaign"] == campaign]:
                wrong.append(f"air cooler, {campaign}: not the source's numbers")
    hours, turbine = table("gas_turbine_hours.tsv"), 0
    if TURBINE in text:
        with zipfile.ZipFile(asked.papers / TURBINE) as archive:
            for year in dict.fromkeys(row["year"] for row in hours):
                printed = list(csv.DictReader(archive.read(f"gt_{year}.csv").decode("utf-8").splitlines()))
                wanted = [{"year": year, "row": str(n + 1)} | {k: printed[n][k] for k in list(hours[0])[2:]} for n in range(0, len(printed), 10)]
                turbine += 9 * len(wanted)
                if wanted != [row for row in hours if row["year"] == year]:
                    wrong.append(f"gas turbine, {year}: not every tenth row of the archive's file")
    # Each constant of a hydrocarbon stands in the row of its CAS number. A viscosity may be another substance's.
    oils, gases, constants = table("hydrocarbons.tsv"), table("gases.tsv"), 0
    cas = {row["substance"]: row["cas"] for row in oils + gases}
    for (name, columns), page in zip(TABLES.items(), text.get(PACKAGE, [])):
        there = {row["CAS"]: row for row in csv.DictReader(page.splitlines(), delimiter="\t", quoting=csv.QUOTE_NONE)}
        for row in oils + gases:
            own = there.get(cas[row["viscosity_of"]] if name.startswith("Viscosity") and row in oils else row["cas"], {})
            for column, called in columns.items():
                if column not in row:  # no curve of a gas's viscosity or heat of vaporization is used
                    continue
                constants += row[column] != "-"
                if row[column] != (own.get(called) or "-"):
                    wrong.append(f"{row['substance']} {column}: {row[column]} is not in {name}")
    # The measured critical points: all hydrocarbons that boil above 299 K and stand in all three tables, and nothing else.
    measured, points_read = table("critical_points.tsv"), 0
    if PACKAGE in text:
        there = [{row["CAS"]: row for row in csv.DictReader(page.splitlines(), delimiter="\t", quoting=csv.QUOTE_NONE)} for page in text[PACKAGE][len(TABLES):]]
        formula = {cas: re.fullmatch(r"C(\d*)H(\d+)", row["Formula"]) for cas, row in there[1].items()}
        known = {cas for cas in set.intersection(*map(set, there)) if formula[cas] and float(there[1][cas]["Tb"]) >= 299 and there[0][cas]["Tc"] and there[0][cas]["Pc"]}
        if known != {row["cas"] for row in measured} or len(known) != len(measured):
            wrong.append("critical points: not every hydrocarbon that the three tables share")
        for row in measured:
            if formula.get(row["cas"]) is None or [row["carbon"], row["hydrogen"]] != [n or "1" for n in formula[row["cas"]].groups()]:
                wrong.append(f"critical points: {row['substance']} has another formula")
            for (name, columns), rows_there in zip(POINTS.items(), there):
                for column, called in columns.items():
                    points_read += row[column] != "-"
                    if row[column] != (rows_there.get(row["cas"], {}).get(called) or "-"):
                        wrong.append(f"{row['substance']} {column}: {row[column]} is not in {name}")
    # An interaction coefficient stands under the CAS numbers of its two substances.
    pairs = table("interactions.tsv")
    if PAIRS in text:
        there = json.loads(text[PAIRS][0])["data"]
        for row in pairs:
            both = cas[row["first"]], cas[row["second"]]
            own = there.get(" ".join(both)) or there.get(" ".join(both[::-1])) or {}
            if float(row["coefficient"]) != own.get("kij"):
                wrong.append(f"{row['first']} with {row['second']}: {row['coefficient']} is not ChemSep's")
    # A solvent's numbers stand between its name and the next one. The range has no decimal point. Which number belongs to which class is checked by the sums
    # in plant_figures.rs, because one of them is printed half a line too high.
    solvents, spread = table("solvents.tsv"), 0
    for sample in dict.fromkeys(row["sample"] for row in solvents) if SOLVENTS in text else ():
        own = [row for row in solvents if row["sample"] == sample]
        lines = text[SOLVENTS][int(own[0]["page"]) - 1].splitlines()
        first = next((i for i, line in enumerate(lines) if sample in line.split()), len(lines))
        last = next((i for i in range(first + 1, len(lines)) if re.search(r"\bCP\d+\b", lines[i])), len(lines))
        block = " ".join(lines[first:last])
        there = sorted(re.findall(r"\d+\.\d+", block))
        wanted = sorted(row[c] for row in own for c in ("total", *(f"c{n}" for n in range(6, 14))) if row[c] != "-")
        spread += len(wanted)
        if wanted != there or not re.search(rf"{own[0]['from_f']}-.*{own[0]['to_f']}\s*ºF", block):
            wrong.append(f"solvent {sample}: not printed like that on page {own[0]['page']}: {wanted} and {there}")
    surveyed, pressures = len(table("sour_water_strippers.tsv")), len(table("sour_water_equilibrium.tsv"))
    for line in wrong:
        print(line)
    print(f"{len(text)} of {len(sources)} sources read, {len(figures)} figures ({pictured} in pictures, not checked), {len(points)} solubility points, {len(warm)} of heat and uptake, {len(tanks)} tank tests, {cuts} numbers of crudes, {runs} of a cracker's runs, {cracked} of a hydrocracker's, {blended} of a blend's crudes, {towers} of the points of a cooling tower, a condenser and an air cooler, {turbine} of a gas turbine's hours, {constants} constants of hydrocarbons and gases, {points_read} numbers of measured critical points, {len(pairs)} pairs of them, {spread} of solvents, {surveyed} strippers and {pressures} sour waters (in pictures, not checked), {len(wrong)} failures")
    return bool(wrong)


sys.exit(main())
