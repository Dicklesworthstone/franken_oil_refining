"""The checks of bd_062_ingest_framework.sh. Usage: bd_062_ingest_framework.py PROGRAM OUT SCAN, from the repository's folder."""
import datetime
import http.server
import json
import os
import pathlib
import shutil
import subprocess
import sys
import threading

PROGRAM, OUT, SCAN = str(pathlib.Path(sys.argv[1]).resolve()), pathlib.Path(sys.argv[2]), sys.argv[3]
GIVEN = pathlib.Path("tests/fixtures/bd_062")
SECRET, IN_ADDRESS = "e2e/key+1", "e2e%2Fkey%2B1"
MAY, JULY, IN_2017, TODAY = "2025-05-11T00:00:00Z", "2025-07-01T00:00:00Z", "2017-06-01T00:00:00Z", "2026-12-01T00:00:00Z"
APRIL_30, JUNE_30 = "2025-04-30T14:30:00Z", "2025-06-30T14:30:00Z"
held, asked, busy = [], [], [True]
files = {path.name: path.read_bytes() for path in GIVEN.iterdir() if path.suffix in (".csv", ".html")}
# A capture of this size stands in a blob of its own. A small one stands in the journal.
files["large.csv"] = files["april.csv"] + b"".join(b"%012d,%d\n" % (110100000000 + n, n) for n in range(2000))


class Server(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        asked.append(self.path)
        path, _, query = self.path.partition("?")
        name, status = path.rpartition("/")[2], 200
        if path.startswith("/data/") and query != f"api_key={IN_ADDRESS}":
            status = 401
        elif path.startswith("/data/closed/"):
            status = 403
        elif path.startswith("/data/busy/") and busy:
            status = 503 if busy.pop() else 200
        elif name not in files:
            status = 404
        body = files[name] if status == 200 else b"no"
        self.send_response(status)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *_):
        pass


def check(step, name, ok, told):
    held.append(bool(ok))
    line = {"ts_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds"), "step": step, "check": name, "ok": bool(ok), **told}
    with open(OUT / "e2e.jsonl", "a", encoding="utf-8") as log:
        log.write(json.dumps(line) + "\n")
    print(f"{step:2} {name:34} {'ok' if ok else 'FAILED'}  {json.dumps(told)[:150]}", flush=True)


def program(command, store, **words):
    """Runs it once. Returns its exit, its last line, and who was asked meanwhile."""
    before = len(asked)
    (OUT / store).mkdir(exist_ok=True)
    words = {"registries": OUT / "registries", "root": OUT / store, "classified": TERMS, **words}
    done = subprocess.run([PROGRAM, command, *(f"{name}={value}" for name, value in words.items())], capture_output=True, text=True, check=False)
    lines = [json.loads(line) for line in done.stdout.splitlines()]
    for line in lines:
        kind = "refusals" if line["profile"] in ("refusal", "error") else "ingest"
        with open(OUT / f"{kind}.jsonl", "a", encoding="utf-8") as log:
            log.write(json.dumps({"store": store, "command": command, **line}) + "\n")
    return done.returncode, lines[-1] if lines else {"what": done.stderr.strip()[-200:]}, asked[before:]


def fetch(store, name, where="", **words):
    address = f"{HERE}/data/{where}{name}?api_key={{key}}"
    return program("fetch", store, **{"keys": OUT / "keys", "address": address, "terms": f"{HERE}/terms.html", "vintage": name.removesuffix(".csv"), "clock": APRIL_30, **words})


def refused(step, name, got, exit_code, code, subcase=""):
    status, said, _ = got
    check(step, name, (status, said.get("code"), said.get("subcase")) == (exit_code, str(code), subcase), {"exit": status, **{key: said.get(key) for key in ("code", "subcase", "raised_by", "what")}})


def digest(name):
    return program("digest", "digests", file=OUT / "served" / name)[1]["digest"]


server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Server)
threading.Thread(target=server.serve_forever, daemon=True).start()
HERE, TERMS = f"http://127.0.0.1:{server.server_address[1]}", "0" * 64
for folder in ("registries", "keys", "served"):
    (OUT / folder).mkdir()
for name, body in files.items():
    (OUT / "served" / name).write_bytes(body)
for name in ("sources.toml", "milestones.toml"):
    text = pathlib.Path("registries", name).read_text(encoding="utf-8")
    (OUT / "registries" / name).write_text(text.replace("https://api.eia.gov", HERE), encoding="utf-8")
key = OUT / "keys" / "SRC+EIA-01"
key.touch(mode=0o600)
key.write_text(SECRET + "\n", encoding="utf-8")
TERMS, APRIL, JUNE, OLD = (digest(name) for name in ("terms.html", "april.csv", "june.csv", "old_100.csv"))

status, said, who = fetch("one", "april.csv", release=f"{APRIL_30},{APRIL}")
check(1, "an honest table comes in", status == 0 and who == ["/terms.html", f"/data/april.csv?api_key={IN_ADDRESS}"], {"exit": status, "payload": said.get("payload"), "basis": said.get("basis")})
status, first, _ = program("read", "one", at=MAY, clock=TODAY)
check(1, "every observation has a vintage", status == 0 and first.get("observations") == first.get("with_vintage") == "2", {"exit": status, **first})
written = [path for path in OUT.rglob("*") if path.is_file() and path != key]
with_key = [str(path) for path in written if any(one.encode() in path.read_bytes() for one in (SECRET, IN_ADDRESS))]
check(1, "the key stands nowhere", not with_key and len(written) > 10, {"files": len(written), "with_key": with_key})

fetch("two", "april.csv", release=f"{APRIL_30},{APRIL}")
status, second, _ = program("read", "two", at=MAY, clock=TODAY)
check(2, "the same bytes, the same digest", status == 0 and second.get("digest") == first.get("digest"), {"digest": second.get("digest")})

fetch("large", "large.csv")
# Nothing says when these were released, so they count from the moment that FORL fetched them.
status, whole, _ = program("read", "large", at=TODAY, clock=TODAY, mode="recorded")
blobs = [path for path in (OUT / "large/analysis/cas").iterdir() if files["large.csv"] in path.read_bytes() and path.stat().st_size > len(files["large.csv"])]
check(3, "before the damage it is read", (status, whole.get("observations"), len(blobs)) == (0, "2002", 1), {"exit": status, "blobs": len(blobs)})
blob = blobs[0]
shutil.copytree(OUT / "large", OUT / "gone")
changed = bytearray(blob.read_bytes())
changed[len(changed) // 2] ^= 1
os.chmod(blob, 0o600)
blob.write_bytes(changed)
refused(3, "a damaged blob", program("read", "large", at=TODAY, clock=TODAY), 8, 505)
(OUT / "gone/analysis/cas" / blob.name).unlink()
refused(4, "a missing blob", program("read", "gone", at=TODAY, clock=TODAY), 5, 506)
refused(4, "a missing key", fetch("one", "june.csv", keys=OUT / "served"), 5, 506)

for step, name, code in ((5, "renamed_column.csv", 902), (5, "missing_column.csv", 902), (6, "spreadsheet_id.csv", 511), (6, "lost_zeros.csv", 511)):
    status, _, _ = fetch(name, name)
    check(step, f"{name} is stored as it came", status == 0, {"exit": status})
    refused(step, name, program("read", name, at=TODAY, clock=TODAY, mode="recorded"), 5, code)

fetch("one", "june.csv", release=f"{JUNE_30},{JUNE}", corrects="april", clock=JUNE_30)
for at, vintage in ((MAY, "april"), (JULY, "june")):
    status, said, _ = program("read", "one", at=at, clock=TODAY)
    check(7, f"{vintage} is read on {at[:10]}", (status, said.get("vintage")) == (0, vintage), {"exit": status, "vintage": said.get("vintage"), "values": said.get("values")})
refused(7, "nobody says that it was public", program("read", "renamed_column.csv", at=TODAY, clock=TODAY), 3, 510, "vintage_not_observed")
refused(7, "june's bytes with april's digest", fetch("planted", "june.csv", vintage="june-2", release=f"{APRIL_30},{APRIL}"), 3, 510, "vintage_not_observed")
fetch("june-only", "june.csv", stands_for=APRIL_30, clock=JUNE_30)
refused(7, "a june fetch is no april", program("read", "june-only", at=MAY, clock=TODAY), 3, 510, "vintage_not_observed")
fetch("late", "april.csv", release=f"{APRIL_30},{APRIL}", clock=JUNE_30)
status, said, _ = program("read", "late", at=MAY, clock=TODAY)
check(7, "public in april, fetched in june", (status, said.get("vintage")) == (0, "april"), {"exit": status})
refused(7, "but not recorded by may", program("read", "late", at=MAY, clock=TODAY, mode="recorded"), 3, 510, "vintage_not_observed")
fetch("edr", "old_100.csv", release=f"2017-03-15T14:30:00Z,{OLD}", clock=TODAY)
status, said, _ = program("read", "edr", at=IN_2017, clock=TODAY)
check(7, "the archived 100 is read", (status, said.get("values")) == (0, "100"), {"exit": status, "values": said.get("values")})
fetch("edr-latest", "new_80.csv", stands_for="2017-03-15T14:30:00Z", clock=TODAY)
refused(7, "the latest 80 is not", program("read", "edr-latest", at=IN_2017, clock=TODAY), 3, 510, "vintage_not_observed")
status, said, _ = program("read", "edr-latest", at=JULY.replace("2025", "2027"), clock=TODAY, explore="yes")
check(7, "it may be explored, for no gate", (status, said.get("observed"), said.get("gate_eligible")) == (0, "false", "false"), {"exit": status, "gate_eligible": said.get("gate_eligible")})

check(8, "no such bytes in the repository", SCAN == "ok", {"test": "bd_062 repository", "log": "repository.log"})

for name, words, exit_code, code, subcase in (("no budget", {"budget": "none"}, 2, 919, ""), ("another catalogue", {"catalogue": APRIL}, 6, 915, ""), ("no grant", {"grant": "none"}, 7, 508, "use_grant_missing")):
    got = fetch("nobody", "april.csv", **words)
    refused(9, name, got, exit_code, code, subcase)
    check(9, f"{name}: nobody is asked", got[2] == [], {"asked": got[2]})
got = fetch("nobody", "april.csv", terms=f"{HERE}/other_terms.html")
refused(9, "other terms", got, 7, 514)
check(9, "other terms: no data is asked for", got[2] == ["/other_terms.html"], {"asked": got[2]})

status, said, who = fetch("mirror", "april.csv", "closed/", mirror=f"{HERE}/mirror/april.csv")
ok = (status, said.get("mirror"), who[1:]) == (0, "fixture-mirror", [f"/data/closed/april.csv?api_key={IN_ADDRESS}", "/mirror/april.csv"]) and "at:fixture-mirror" in said.get("licences", "")
check(10, "a mirror answers", ok, {"exit": status, "licences": said.get("licences"), "asked": [one.partition("?")[0] for one in who]})
refused(10, "nobody has it", fetch("nobody", "april.csv", "closed/", mirror=f"{HERE}/mirror/none.csv"), 5, 506)
status, said, who = fetch("busy", "april.csv", "busy/")
check(10, "a passing fault is asked again", status == 0 and len(who) == 3, {"exit": status, "requests": len(who)})

server.shutdown()
print(f"{sum(held)} of {len(held)} checks hold")
sys.exit(0 if all(held) else 1)
