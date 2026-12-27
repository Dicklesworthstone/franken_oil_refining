"""check_law.py RFS_RS TEXT_2023 TEXT_2026 FLOW_2023 FLOW_2026: holds the percentages and dates in the crate against the two rules' own pages.

The texts are `pdftotext -layout` of the Federal Register's PDFs 2023-13462 (88 FR 44468) and of the rule of 1 April 2026 (91 FR 16388). In each the last row that
begins with a year and dots is that of table 1 to 40 CFR 80.1405(a), because the regulation's text stands at the end of a rule. FLOW is the same without -layout: there
the sentence about the day in force stands in one piece. It names instructions that come into force on other days, and the one that amends 80.1405 must not be among them."""
import datetime
import re
import sys

source, *texts = (open(name, errors="replace").read() for name in sys.argv[1:])
texts, flows = texts[:2], [" ".join(text.split()) for text in texts[2:]]
rows = re.findall(r"\((20\d\d), \[([\d, ]+)\], (set_\d)\)", source)
assert len(rows) == 4, rows
printed = {}
for name, text in zip(("set_1", "set_2"), texts):
    for line in text.splitlines():
        found = re.match(r"\s*(20\d\d) \.{20,}\s+([\d.]+)\s+([\d.]+)\s+([\d.]+)\s+([\d.]+)", line)
        if found:
            printed[name, found[1]] = [round(float(one) * 100) for one in found.groups()[1:]]
wrong = 0
for year, numbers, name in rows:
    ours = [int(one) for one in numbers.split(",")]
    good = printed[name, year] == ours
    wrong += not good
    print(f"{name} {year}: crate {ours}, printed {printed[name, year]}: {'equal' if good else 'DIFFERENT'}")
blocks = re.findall(r"let (set_\d) = \(\s*day\((\d+), (\d+), (\d+)\),\s*\"(\d+) FR (\d+) of ([\d-]+), in force ([\d-]+),", source)
assert [one[0] for one in blocks] == ["set_1", "set_2"], blocks
for (name, y, m, d, volume, page, of, force), text, flow in zip(blocks, texts, flows, strict=True):
    words = " ".join(text.split())
    published = datetime.date(int(y), int(m), int(d))
    wrong += of != published.isoformat()
    long = lambda day: f"{day:%B} {day.day}, {day.year}"
    head = f"/ Vol. {volume}, No. "
    for what, sought in (("published", long(published)), ("its volume", head)):
        times = words.count(sought)
        wrong += not times
        print(f"{name} {what}: '{sought}' stands {times} times in the rule")
    dates = re.search(r"DATES: This rule is effective on (\w+ \d+, \d+), except for (.*?)\. The incorporation", flow)
    others = [int(one) for one in re.findall(r"\b(\d{1,2})\b(?=,? (?:which|and \d+, which))", dates[2])]
    amends = [int(one) for one in re.findall(r"(\d+)\. Amend § 80\.1405\b", flow)]
    good = dates[1] == long(datetime.date.fromisoformat(force)) and len(amends) == 1 and amends[0] not in others
    wrong += not good
    print(f"{name} in force: {dates[1]}, except for instructions {others}; 80.1405 is amended by instruction {amends}: {'equal' if good else 'DIFFERENT'}")
    pages = sorted({int(one) for one in re.findall(r"^\s*(\d{5})\s+Federal Register /", text, re.M)} | {int(one) for one in re.findall(r"Rules and Regulations\s+(\d{5})\s*$", text, re.M)})
    good = pages and int(page) <= pages[0] <= int(page) + 1
    wrong += not good
    print(f"{name} begins on page {page}; the numbered pages of its text run from {pages[0] if pages else None} to {pages[-1] if pages else None}")
raise SystemExit(1 if wrong else 0)
