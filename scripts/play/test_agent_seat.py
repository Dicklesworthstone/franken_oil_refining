#!/usr/bin/env python3
"""Holds agent_seat.py to what a declared set of months needs: an agent plays its month once, and a month that it leaves still counts (RC-49).

The game is the stand-in of test_refinery_mcp.py, and the agents are short programs that speak the protocol. Everything between them is the real thing: the seat,
the socket, the server and the pipes."""

import json
import pathlib
import subprocess
import sys
import tempfile
import time
import unittest

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from test_refinery_mcp import GAME  # noqa: E402

PYTHON = [sys.executable, "-I", "-B"]
AGENT = """
import json, sys, time
sys.path.insert(0, sys.argv[1])
from test_refinery_mcp import Client
client = Client([sys.executable, "-I", "-B", sys.argv[1] + "/agent_seat.py", "--join", sys.argv[2]])
tell = lambda what: print(json.dumps(what), flush=True)
"""


class Seats(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = pathlib.Path(folder.name)
        self.game = self.folder / "game.py"
        self.game.write_text(GAME, encoding="utf-8")
        (self.folder / "rules.txt").write_text("the rules of the set\n", encoding="utf-8")

    def world(self, told):
        return next(line["world"] for line in map(json.loads, told.splitlines()[1:]) if line.get("manager") == "you")

    def month(self, agent):
        """One month of the set. Gives its fingerprint, what the seat said, what the agent printed, and the seconds that the seat took."""
        (self.folder / "agent.py").write_text(AGENT + agent, encoding="utf-8")
        begun = time.monotonic()
        game = subprocess.Popen([*PYTHON, self.game, "play", "7", "3"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        command = [*PYTHON, HERE / "agent_seat.py", self.folder, *PYTHON, self.folder / "agent.py", HERE, "{seat}"]
        seat = subprocess.Popen(command, stdin=game.stdout, stdout=game.stdin, stderr=subprocess.PIPE, text=True)
        game.stdin.close()
        game.stdout.close()
        told = game.stderr.read()
        game.stderr.close()
        self.assertEqual(game.wait(), 0, told)
        said = seat.stderr.read()
        seat.stderr.close()
        self.assertEqual(seat.wait(), 0, said)
        number = len(list(self.folder.glob("month-*.txt")))
        heard = (self.folder / f"month-{number}.txt").read_text(encoding="utf-8")
        return self.world(told), said, heard, time.monotonic() - begun

    def over_pipes(self, lines):
        said = "".join(f"{line}\n" for line in lines)
        done = subprocess.run([*PYTHON, self.game, "play", "7", "3"], input=said, capture_output=True, text=True, check=True)
        return self.world(done.stderr)

    def test_an_agent_plays_its_month_once_and_is_not_told_the_result(self):
        world, said, heard, seconds = self.month(
            """
begun = client.tool("refinery_begin")[1]
tell(begun["rules"])
tell(client.tool("refinery_begin", number=1)[1]["error"])
for day in range(3):
    wrong, told = client.tool("refinery_day", month=begun["month"], day=day, sell={"diesel": 100})
tell(sorted(told))
tell(client.tool("refinery_begin")[1]["error"])
time.sleep(60)
"""
        )
        self.assertEqual((world, said), (self.over_pipes(["sell diesel 100", "done"] * 3), ""))
        rules, during, last, after = map(json.loads, heard.splitlines())
        self.assertEqual((rules, last), ("the rules of the set", ["day_done", "over", "result", "sold_tons"]))
        self.assertTrue("has begun already" in during and "is over" in after, heard)
        # The agent would sleep on for a minute.
        self.assertLess(seconds, 30)

    def test_a_month_that_an_agent_leaves_runs_on_without_it(self):
        world, said, _, _ = self.month(
            """
begun = client.tool("refinery_begin")[1]
client.tool("refinery_day", month=begun["month"], day=0, sell={"diesel": 100}, run="1100/1000/1000")
"""
        )
        self.assertEqual((world, said), (self.over_pipes(["run 1100/1000/1000", "sell diesel 100", "done"]), ""))

    def test_an_agent_that_never_sits_down_has_played_a_month_without_orders(self):
        world, said, heard, _ = self.month("tell('I would rather not')\nsys.exit(5)\n")
        self.assertEqual(world, self.over_pipes([]))
        self.assertTrue("month 1 ended with code 5 and never sat down" in said and "rather not" in heard, said)
        # The next month has a file of its own.
        self.month("sys.exit(5)\n")
        self.assertEqual(len(list(self.folder.glob("month-*.txt"))), 2)


if __name__ == "__main__":
    unittest.main()
