#!/usr/bin/env python3
"""RC-65 end to end: the same two days of a month, once at a terminal and once into a pipe.

    rc_65_terminal.py OUT FORL [OLDER WORDS...]

FORL is the program `forl` with the features `refinery` and `month`. The terminal is a real one, as the system makes it, and the player types an order only
when the program has asked for it. Another program that plays the same month, such as the example `refinery_month`, may stand behind it: into a pipe both have
to write the same bytes. OUT gets what the screen showed.
  It passes if the screen shows tables, no line for programs and no rules written for one, asks before every order and never after the last, and ranks the same players as the pipe. In
an open month their dollars have to be the same too. A sealed one hides another catalyst in every run, so there they may differ.

Exit 0 if it passes, 8 if not."""

import json
import os
import pathlib
import pty
import select
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor

MOVES = ["try 1100/1000/1000", "sell coke 100", "run 1100/1000/1000", "done", "done"]
# By oneself, beside FORL's managers, and up to what was possible: every kind of line that a play writes at its end.
PLAYS = [["play", "1", "2", "alone"], ["play", "1", "2"], ["sealed", "play", "1", "2", "alone"], ["sealed", "play", "1", "2", "ceiling"]]
# How long a screen may stand still, or a pipe take, before it counts as hanging. A sealed month works out a refinery of its own: half a minute, and several on
# a host that is busy with other work.
SECONDS = 900


def at_a_terminal(command):
    """What the screen shows, how often the program asked, how it ended, and what it said beside the tables."""
    ours, theirs = pty.openpty()
    game = subprocess.Popen(command, stdin=theirs, stdout=theirs, stderr=subprocess.PIPE)
    os.close(theirs)
    shown, asked, last = "", 0, time.monotonic()
    while time.monotonic() < last + SECONDS:
        if not select.select([ours], [], [], 0.5)[0]:
            if game.poll() is not None:
                break
            continue
        try:
            part = os.read(ours, 65536)
        except OSError:  # Linux says so when the program has gone.
            part = b""
        if not part:
            break
        last = time.monotonic()
        shown += part.decode(errors="replace").replace("\r\n", "\n")
        if shown.endswith("\n> "):
            if asked < len(MOVES):
                os.write(ours, f"{MOVES[asked]}\n".encode())
            asked += 1
    # Closing the terminal ends whoever still sits at it, and a program that has ended keeps its code.
    os.close(ours)
    try:
        code = game.wait(timeout=5)
    except subprocess.TimeoutExpired:
        game.kill()
        code = game.wait()
    return shown, asked, code, game.stderr.read().decode(errors="replace")


def ranking(shown):
    """The players and their dollars in the table at the end."""
    rows = shown.partition("What the month brought")[2].splitlines()[1:]
    rows = [(row[2:22].strip(), row[22:36].strip().replace(",", "")) for row in rows if row.startswith("  ") and row[2:3].strip()]
    return [(name, int(dollars)) for name, dollars in rows if dollars.lstrip("-").isdigit()]


def piped(command):
    try:
        run = subprocess.run(command, input="".join(f"{move}\n" for move in MOVES), capture_output=True, text=True, timeout=SECONDS)
    except subprocess.TimeoutExpired:
        return "", f"no end after {SECONDS} s"
    return run.stdout, run.returncode


def main():
    if len(sys.argv) < 3:
        print("usage: rc_65_terminal.py OUT FORL [OLDER WORDS...]", file=sys.stderr)
        return 9
    out, forl, older = pathlib.Path(sys.argv[1]), [sys.argv[2], "month"], sys.argv[3:]
    out.mkdir(parents=True, exist_ok=True)
    problems, checks = [], 0
    with ThreadPoolExecutor() as at_once:
        # A sealed month draws another secret in every run, so only an open one can be the same twice.
        before = at_once.submit(piped, older + PLAYS[0]) if older else None
        plays = [(play, at_once.submit(at_a_terminal, forl + play), at_once.submit(piped, forl + play)) for play in PLAYS]
    for play, screen, pipe in plays:
        name = "-".join(play)
        shown, asked, code, beside = screen.result()
        (out / f"{name}.txt").write_text(shown, encoding="utf-8")
        lines, piped_code = pipe.result()
        try:
            said = [json.loads(line) for line in lines.splitlines()]
        except ValueError:
            said = []
        earned = [(line["manager"], line["earned_usd"]) for line in said if "earned_usd" in line]
        rows = ranking(shown)
        if "sealed" in play:
            earned, rows = ([name for name, _ in ranked] for ranked in (earned, rows))
        found = {
            f"both end well, and they ended with {code} and {piped_code}": (code, piped_code) == (0, 0),
            f"it asks {len(MOVES)} times, and it asked {asked} times": asked == len(MOVES),
            "no line for programs is on the screen": bool(shown) and "{" not in shown,
            "beside the tables stands one line, that it is invented": beside.count("\n") == 1 and beside.startswith("The refinery is invented"),
            "every line in the pipe is one for programs": bool(said) and "tons in the tank" not in lines,
            "both rank the same players": bool(rows) and rows == earned and (len(rows) == 1) == (play[-1] in ("alone", "ceiling")),
            "the last word is that it is invented": shown.endswith("All of it is invented.\n"),
        }
        for part in ["You run this refinery.", "Day 0, the last is 1.", "tons in the tank", "An hour at 1100/1000/1000 makes", "100 t of coke go out today", "What the month brought"]:
            found[f"the screen says {part!r}"] = part in shown
        if before and play == PLAYS[0]:
            found["the older program writes the same bytes"] = before.result() == (lines, piped_code)
        checks += len(found)
        problems += [f"{name}: not so: {what}" for what, so in found.items() if not so]
    print("\n".join(problems) or f"{checks} checks, no problem")
    return 8 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
