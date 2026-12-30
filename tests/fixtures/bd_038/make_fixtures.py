#!/usr/bin/env python3
"""BD-038 fixtures: a synthetic WK0 archive with real bytes, for `xtask archive verify`.

Writes, under this directory:
- stores/a, stores/b: two content-addressed stores (`blake3/<hh>/<hex>`, the capture tool's layout) holding every
  file of ten Captured rows;
- stores/b_flipped: store b with one byte flipped in WK0-03's first file (the liveness case: found and named);
- stores/a_missing: store a without WK0-07's second file;
- registries/: archive_snapshots.toml (ten honest rows in BD-002's schema, real file digests and manifests in the
  capture tool's canonical form) and a copy of the live milestones.toml;
- registries_tampered/: WK0-05's file list edited after capture, its manifests left as committed;
- registries_nine/: WK0-05 dropped, so nine of ten are accounted for;
- registries_source_gone_substitute/: WK0-10 SourceGone with no mirror, yet listing a file (refused by the parser);
- registries_quarantine/: WK0-08 marked `quarantine` on the row and WK0-09 on its part (BD-289's `tu` rows and parts);
- undesignated/registries/: the ten honest rows under a designation that names no store yet;
- stores/a_q, stores/b_q: stores a and b with WK0-08's and WK0-09's files under `quarantine/blake3/<hh>/<hex>`, the
  owner-only subtree BD-289's copy writes them to;
- machine-id.txt: a machine identifier for the CLI tests' declared `file:` source.

Needs Python 3.11+ and the `b3sum` CLI. Re-running rewrites the same bytes and never deletes anything. Run from the repository root:
`python3 tests/fixtures/bd_038/make_fixtures.py`.
"""
import pathlib
import shutil
import subprocess

HERE = pathlib.Path(__file__).resolve().parent
REPO = HERE.parents[2]
SOURCES = {1: "EPA-21", 2: "EPA-11", 3: "EPA-15", 4: "EPA-17", 5: "EPA-16", 6: "FED-14", 7: "FED-31", 8: "ST-01",
           9: "ASY-12", 10: "FED-25"}


def b3(data: bytes) -> str:
    return subprocess.run(["b3sum", "--no-names", "-"], input=data, capture_output=True, check=True).stdout.decode().strip()


def canonical(files):
    return "".join(f"{f['blake3']}  {f['byte_len']}  {f['part']}  {f['path']}\n"
                   for f in sorted(files, key=lambda f: (f["path"], f["blake3"])))


def content(n: int, i: int) -> bytes:
    return (f"FORL BD-038 fixture WK0-{n:02d} file {i}\n" * (3 + n + 2 * i)).encode()


def rows():
    out = []
    for n in range(1, 11):
        sid, src = f"WK0-{n:02d}", SOURCES[n]
        files = []
        for i in range(2):
            data = content(n, i)
            files.append({"path": f"example.invalid/{sid.lower()}/f{i}.bin", "byte_len": len(data),
                          "blake3": b3(data), "part": src, "data": data})
        out.append({"sid": sid, "src": src, "files": files})
    return out


def row_text(r, status="Captured", files=None, manifest=None, part_manifest=None, mirror=True, quarantine=None):
    files = r["files"] if files is None else files
    key = r["sid"].lower()
    terms = "blake3:" + b3(f"{key} terms".encode())
    m = manifest or "blake3:" + b3(canonical(files).encode())
    pm = part_manifest or "blake3:" + b3(canonical([f for f in files if f["part"] == r["src"]]).encode())
    gone = status == "SourceGone"
    lines = [
        "", "[[snapshot]]", f'snapshot_id = "{r["sid"]}"', f'source_ids = ["{r["src"]}"]',
        f'url = "https://example.invalid/{key}"', 'retrieved_utc = "2026-12-01T12:00:00Z"', f'status = "{status}"',
        f'missing = {["https://example.invalid/" + key + "/gone"] if gone else []}'.replace("'", '"'),
    ]
    if gone:
        lines.append('last_seen = "2026-11-15"')
        if mirror:
            lines.append('mirror = "https://mirror.example.invalid/' + key + '"')
    lines += [
        f'index_snapshot = "blake3:{b3((key + " index").encode())}"', f"index_count = {len(files)}",
        f"file_count = {len(files)}", f"byte_total = {sum(f['byte_len'] for f in files)}", f'manifest = "{m}"',
        'terms_url = "https://example.invalid/terms"', f'terms_snapshot = "{terms}"',
        f'rights_link = "Appendix I SRC:{r["src"]}"', 'intake = "file:///forl-fixture/intake"', 'stores = ["S-A", "S-B"]',
        "budget = {cores = 1, mem_gb = 4.0, wall_min = 30.0}", 'tools = {python = "3.15.0"}',
    ]
    if quarantine == "row":
        lines.append("quarantine = true")
    lines.append("files = [")
    for f in files:
        lines.append(f'  {{path = "{f["path"]}", byte_len = {f["byte_len"]}, blake3 = "{f["blake3"]}", part = "{f["part"]}"}},')
    part_missing = f'["https://example.invalid/{key}/gone"]' if gone else "[]"
    tail = f', mirror = "https://mirror.example.invalid/{key}"' if gone and mirror else ""
    tail += ", quarantine = true" if quarantine == "part" else ""
    lines += ["]", "parts = [",
              f'  {{part = "{r["src"]}", manifest = "{pm}", terms_snapshot = "{terms}", status = "{status}", '
              f'missing = {part_missing}{tail}}},', "]"]
    return "\n".join(lines) + "\n"


HEADER = """# BD-038 fixture: a synthetic WK0 archive register with real bytes (made by make_fixtures.py).

[designation]
open_data_03 = {status = "default", decide_by = "2026-12-15", adr = ""}
intake = "file:///forl-fixture/intake"
stores = [
  {store_id = "S-A", locator = "file:///forl-fixture/a", device_id = "fixture-dev-a", media = "ssd", offsite = false, owner_role = "operator"},
  {store_id = "S-B", locator = "file:///forl-fixture/b", device_id = "fixture-dev-b", media = "hdd", offsite = true, owner_role = "operator"},
]
"""


def write_registry(name, texts, header=HEADER):
    d = HERE / name
    d.mkdir(parents=True, exist_ok=True)
    (d / "archive_snapshots.toml").write_text(header + "".join(texts))
    shutil.copyfile(REPO / "registries" / "milestones.toml", d / "milestones.toml")


def write_store(name, rs, skip=(), flip=None, quarantine=()):
    root = HERE / "stores" / name
    for r in rs:
        for i, f in enumerate(r["files"]):
            base = root / "quarantine" if r["sid"] in quarantine else root
            p = base / "blake3" / f["blake3"][:2] / f["blake3"]
            if (r["sid"], i) in skip:
                if p.exists():
                    raise SystemExit(f"{p} exists but this store must lack it; this script never deletes, so remove it by hand")
                continue
            data = bytearray(f["data"])
            if flip == (r["sid"], i):
                data[0] ^= 0x01
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_bytes(bytes(data))


def main():
    rs = rows()
    write_registry("registries", [row_text(r) for r in rs])
    tampered = []
    for r in rs:
        if r["sid"] == "WK0-05":
            edited = [dict(f) for f in r["files"]]
            edited[1]["byte_len"] += 1
            committed_m = "blake3:" + b3(canonical(r["files"]).encode())
            committed_pm = "blake3:" + b3(canonical(r["files"]).encode())
            tampered.append(row_text(r, files=edited, manifest=committed_m, part_manifest=committed_pm))
        else:
            tampered.append(row_text(r))
    write_registry("registries_tampered", tampered)
    write_registry("registries_nine", [row_text(r) for r in rs if r["sid"] != "WK0-05"])
    write_registry("registries_source_gone_substitute",
                   [row_text(r, status="SourceGone", mirror=False) if r["sid"] == "WK0-10" else row_text(r) for r in rs])
    q = {"WK0-08": "row", "WK0-09": "part"}
    write_registry("registries_quarantine", [row_text(r, quarantine=q.get(r["sid"])) for r in rs])
    before, _, after = HEADER.partition("stores = [\n")
    no_stores = before + "stores = []\n" + after.partition("]\n")[2]
    texts = [row_text(r).replace('stores = ["S-A", "S-B"]', "stores = []") for r in rs]
    write_registry("undesignated/registries", texts, no_stores)
    write_store("a_q", rs, quarantine=set(q))
    write_store("b_q", rs, quarantine=set(q))
    write_store("a", rs)
    write_store("b", rs)
    write_store("b_flipped", rs, flip=("WK0-03", 0))
    write_store("a_missing", rs, skip={("WK0-07", 1)})
    # A declared machine-identity source for the CLI tests (`--machine-id-source file:...`).
    (HERE / "machine-id.txt").write_text("forl-bd038-fixture-verifier\n")
    print("ok")


if __name__ == "__main__":
    main()
