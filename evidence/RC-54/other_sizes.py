"""other_sizes.py CHECKER PROOF: gives a month's proof at a refinery with other tanks to the checker that knows nothing of FORL's code, first as it is, and then with the usual sizes
written into it, one after the other. The proof comes from `refinery_month --hours FILE --tanks gasoline=168,jetty=90 proof 1 30 2`."""
import json
import subprocess
import sys

checker, proof = sys.argv[1:]
with open(proof, encoding="utf-8") as file:
    line = next(line for line in file if line.startswith('{"proof"'))


def ask(what, month):
    run = subprocess.run([sys.executable, "-I", "-B", checker], input=json.dumps(month) + "\n", capture_output=True, text=True, timeout=300)
    print(f"{what}: exit {run.returncode}: {(run.stdout + run.stderr).strip()[:400]}")
    return run.returncode


def with_room(month):
    tank = next(tank for tank in month["tanks"] if tank["name"] == "gasoline")
    tank["room_fg"] = tank["room_fg"] // 168 * 120


def with_jetty(month):
    month["jetty_fg"] = [fg // 90 * 60 for fg in month["jetty_fg"]]


codes = [ask("as it was printed", json.loads(line))]
for what, plant in (("with the usual gasoline tank written into it", with_room), ("with the usual jetty written into it", with_jetty)):
    month = json.loads(line)
    plant(month)
    codes.append(ask(what, month))
sys.exit(not (codes[0] == 0 and all(codes[1:])))
