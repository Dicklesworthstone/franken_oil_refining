"""lines.py BEFORE AFTER HOURS OUT: whole months with the menu of eight, played by the program before RC-53 and by the one after it: is every line the same, byte for byte?
Six managers, the player's own line and the ceiling. Eight months at a time. Writes one line for each month."""
import concurrent.futures
import hashlib
import pathlib
import subprocess
import sys
import time

before, after, hours, out = sys.argv[1:]
CALM = ["chrt", "-i", "0", "taskset", "-c", "32-63"]
SAID = ("run 1100/1000/1000\nsell gasoline 9000\nsell diesel 9000\nsell kerosene 9000\ndone\n" + "sell heavy-oil 9000\nsell lpg 9000\nsell coke 9000\nsell gasoline 9000\nsell diesel 9000\nsell kerosene 9000\nsell coker-naphtha 9000\ndone\n" * 40).encode()


def play(job):
    program, month = job
    done = subprocess.run([*CALM, program, "--hours", hours, "play", str(month), "30"], input=SAID, capture_output=True)
    return done.returncode, done.stdout


months = [*range(1, 9), *range(2001, 2009)]
jobs = [(program, month) for month in months for program in (before, after)]
with concurrent.futures.ThreadPoolExecutor(8) as pool:
    ended = dict(zip(jobs, pool.map(play, jobs)))
same = 0
with open(out, "x", encoding="utf-8") as file:
    for name, program in (("before RC-53", before), ("after it", after)):
        file.write(f"# {name}: program with SHA-256 {hashlib.sha256(pathlib.Path(program).read_bytes()).hexdigest()}\n")
    for month in months:
        old, new = ended[before, month], ended[after, month]
        equal = old == new and new[0] == 0
        same += equal
        file.write(f"month {month}: {'the same' if equal else 'DIFFERENT'}, {new[1].count(10)} lines, {len(new[1])} bytes, SHA-256 {hashlib.sha256(new[1]).hexdigest()}\n")
    file.write(f"{same} of {len(months)} months the same in every line\n")
print(time.strftime("%H:%M:%S"), f"lines done, {len(months) - same} missed of {len(months)}")
