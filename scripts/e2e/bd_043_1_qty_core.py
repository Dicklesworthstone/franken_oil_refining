"""What bd_043_1_qty_core.sh has to find in the output of the programs that it ran. Exit 0 if it is there."""
import json
import pathlib
import re
import sys

REGISTRY, CONTRACT = "registries/units.toml", "crates/forl-qty/CONTRACT.md"


def records(path):
    with open(path, encoding="utf-8") as lines:
        return [json.loads(line) for line in lines if line.startswith("{")]


def demand(truth, said):
    if not truth:
        sys.exit(f"bd_043_1: {said}")


def loaded(path):
    seen = [r for r in records(path) if r.get("kind") == "registry" and r.get("registry") == "units"]
    demand(len(seen) == 1 and seen[0].get("verdict") == "loaded", f"the units: {seen}")


def ran(path):
    with open(path, encoding="utf-8") as text:
        counts = re.findall(r"^test result: ok\. (\d+) passed; 0 failed", text.read(), re.M)
    demand(counts and all(int(n) > 0 for n in counts), f"no test ran: {counts}")


def refusals(path):
    seen = {(r["code"], r["subcase"], r["exit"], r["raised_by"]) for r in records(path)}
    wanted = {
        (105, "", 3, "forl-qty"),
        (113, "", 3, "forl-qty"),
        (511, "strict_string_parse", 5, "forl-types"),
        (902, "canonical_decode_rejected", 5, "forl-types"),
    }
    demand(seen == wanted, f"got {sorted(seen)}")


def edit(folder):
    """A copy of both files in which a barrel has 42.0001 gallons, as a hand would write it."""
    for name in (REGISTRY, CONTRACT):
        text = pathlib.Path(name).read_text(encoding="utf-8")
        if name == REGISTRY:
            before, barrel = text.split('id = "bbl"\n')
            row, end, after = barrel.partition("\n[[")
            demand(row.count("scale = [9936705933, 62500000000]") == 1, "the barrel's scale is not there")
            row = row.replace("scale = [9936705933, 62500000000]", "scale = [9936729592, 62500000000]")
            text = f'{before}id = "bbl"\n{row}{end}{after}'
        copy = pathlib.Path(folder, name)
        copy.parent.mkdir(parents=True, exist_ok=True)
        copy.write_text(text, encoding="utf-8")


def found(path):
    text = pathlib.Path(path).read_text(encoding="utf-8")
    demand(f"{REGISTRY}: not what" in text, "the edited registry is not named")
    demand(f"{CONTRACT}: as the table says" in text, "the other file is not passed")


def confined(path):
    rows = [r for r in records(path) if r.get("kind") == "finding"]
    demand(rows and all(r["lint"] == "L-4" for r in rows), f"findings: {rows}")
    demand(all(r["crate"] == "forl-stream" and r["edge_to"] == "fs-qty" for r in rows), f"findings: {rows}")


if __name__ == "__main__":
    {f.__name__: f for f in (loaded, ran, refusals, edit, found, confined)}[sys.argv[1]](*sys.argv[2:])
