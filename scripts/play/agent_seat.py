#!/usr/bin/env python3
"""Seats an AI agent in a declared set of months, so that FORL measures it like any other program (RC-49).

    refinery_month help enter > FOLDER/rules.txt
    refinery_month enter MONTHS DAYS -- agent_seat.py FOLDER AGENT [ARGUMENTS]

`refinery_month enter` starts its program once for each month and speaks with it over two pipes. An agent speaks the Model Context Protocol instead. So this
program starts AGENT, a command that knows how to begin an MCP server, and the agent's server is `refinery_mcp.py` with this file as its game:

    refinery_mcp.py agent_seat.py --join {seat}

`{seat}` stands for the place where the two meet and is filled in wherever it stands in the ARGUMENTS. What the agent prints goes into a file of its own in FOLDER.

Each month has one seat, and whoever leaves it cannot come back. So an agent cannot play a month twice and keep the better one. If the agent ends before the month
does, the refinery runs on and the month counts. It needs Python 3.11 and Unix sockets."""

import os
import pathlib
import socket
import subprocess
import sys
import tempfile
import threading

# After the month the battery waits five seconds for its program.
LAST_WORDS_S = 3


def pump(source, sink):
    """Bytes from one file to another as they come, until either of them ends."""
    try:
        while part := os.read(source, 1 << 16):
            while part:
                part = part[os.write(sink, part) :]
    except OSError:
        pass


def hang_up(seat):
    """Says that nothing more will come from this side."""
    try:
        seat.shutdown(socket.SHUT_WR)
    except OSError:
        pass


def join(place):
    """The agent's side: the game's lines on standard output, the player's from standard input, and the rules beside them."""
    seat = socket.socket(socket.AF_UNIX)
    try:
        seat.connect(place)
    except OSError:
        sys.exit("this month is over or has begun already. A set of months gives each of them to its agent once")
    sys.stderr.write(pathlib.Path(place).with_name("rules.txt").read_text(encoding="utf-8"))
    sys.stderr.flush()

    def says():
        pump(0, seat.fileno())
        # The player has gone, and the game should know it at once.
        hang_up(seat)

    threading.Thread(target=says, daemon=True).start()
    pump(seat.fileno(), 1)


def sit(folder, agent):
    """The battery's side, between the game's two pipes and the agent."""
    rules = (folder / "rules.txt").read_text(encoding="utf-8")
    with tempfile.TemporaryDirectory(prefix="seat-") as meets:
        pathlib.Path(meets, "rules.txt").write_text(rules, encoding="utf-8")
        place, door = os.path.join(meets, "seat"), socket.socket(socket.AF_UNIX)
        door.bind(place)
        door.listen(1)
        number, log = 1, None
        while log is None:
            try:
                log = (folder / f"month-{number}.txt").open("xb")
            except FileExistsError:
                number += 1
        with log:
            words = [word.replace("{seat}", place) for word in agent]
            child = subprocess.Popen(words, stdin=subprocess.DEVNULL, stdout=log, stderr=log, start_new_session=True)
            seat = None
            door.settimeout(0.2)
            while seat is None and child.poll() is None:
                try:
                    seat, _ = door.accept()
                except TimeoutError:
                    pass
            # Nobody else may come in: from here on `--join` finds no one.
            door.close()
            if seat is None:
                print(f"the agent of month {number} ended with code {child.returncode} and never sat down", file=sys.stderr)
                return
            seat.setblocking(True)

            def plays():
                pump(seat.fileno(), 1)
                # No more lines will come: the refinery runs on without a player.
                os.close(1)

            threading.Thread(target=plays, daemon=True).start()
            pump(0, seat.fileno())
            hang_up(seat)
            try:
                child.wait(LAST_WORDS_S)
            except subprocess.TimeoutExpired:
                child.terminate()


if __name__ == "__main__":
    if len(sys.argv) >= 3 and sys.argv[1] == "--join":
        join(sys.argv[2])
    elif len(sys.argv) >= 3:
        sit(pathlib.Path(sys.argv[1]), sys.argv[2:])
    else:
        sys.exit("usage: agent_seat.py FOLDER AGENT [ARGUMENTS]   or   agent_seat.py --join SEAT")
