#!/usr/bin/env python3
"""Holds refinery_mcp.py to the protocol and to the game's words (RC-49).

The game here is a stand-in of forty lines that takes the same words as `refinery_month play` and makes a digest of every order that counts. So these tests
show what the server sends and when. They say nothing about a refinery: `scripts/e2e/rc_49_mcp.py` plays the real one, over pipes and through the server."""

import json
import pathlib
import subprocess
import sys
import tempfile
import unittest

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import refinery_mcp  # noqa: E402

GAME = r'''
import hashlib, json, os, sys
args = sys.argv[1:]
sealed = args[0] == "sealed"
_, month, days = args[1:] if sealed else args
if month == "13":
    sys.exit("thirteen is no month")
def say(line):
    try:
        os.write(1, (json.dumps(line) + "\n").encode())
    except BrokenPipeError:
        pass  # Like the real game, it plays on when nobody listens any more.
print("the rules of the stand-in", "and of a sealed month" if sealed else "", file=sys.stderr, flush=True)
if month == "12":
    print("Warning: this is no JSON", flush=True)
    sys.stdin.read()
counts, tanks, setting = hashlib.sha256(month.encode()), {"crude": 9000.0, "diesel": 500.5, "coke": 200.0}, "1000/1000/1000"
if sealed:
    say({"commitment": "c0"})
say({"days": int(days), "usual_hour_tons": {"diesel": 10.0}, "jetty_tons_a_day": {"diesel": 600.0, "coke": 300.0}, "ship_tons": 1.0})
for day in range(int(days)):
    say({"day": day, "tank_tons": tanks, "usd_a_ton": {"diesel": 710.0, "coke": 90.0}, "hours_run": 24 if day else 0, "set": setting, "refused": []})
    run, sells = None, {}
    for line in sys.stdin:
        word, *rest = line.split()
        if word == "done":
            break
        if word == "sell" and rest == ["coke", "99"]:
            print("a line that is no JSON", flush=True)
        elif word == "sell":
            sells[rest[0]] = sells.get(rest[0], 0) + int(rest[1])
            say({"sells": {rest[0]: sells[rest[0]]}})
        elif rest[0].startswith("9999"):
            say({"error": "from 800 to 1200"})
        elif rest[0].startswith("800") and not (sealed and word == "run"):
            say({"setting": rest[0], "refused": "the coker: too light"})
        elif rest[0] == "1/1/1":
            sys.exit("the stand-in broke")
        else:
            run = rest[0] if word == "run" else run
            say({"runs": rest[0]} if sealed and word == "run" else {"setting": rest[0], "tons_an_hour": {"diesel": 11.0}})
    if month == "11":
        sys.exit(0)  # Too early, and without a word.
    setting = run or setting
    counts.update(repr((day, setting, sorted(sells.items()))).encode())
    tanks = {name: max(tons - sells.get(name, 0), 0) + 100 for name, tons in tanks.items()}
if sealed:
    say({"catalyst": 1.25})
# Month 7 is one of a declared set, which tells its player nothing at the end.
ends = sys.stderr if month == "7" else sys.stdout
for manager in ("you", "usual", "plans ahead"):
    print(json.dumps({"month": int(month), "manager": manager, "earned_usd": 1000, "world": counts.hexdigest()}), file=ends)
print(json.dumps({"lane": "synthetic", "gate_eligible": False}), file=ends)
'''


class Client:
    """Speaks to a server over its standard input and output, as an agent's program does. `game` is the game's command."""

    def __init__(self, game, modern=True):
        command = [sys.executable, "-I", "-B", str(HERE / "refinery_mcp.py"), *map(str, game)]
        self.server = subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE)
        self.modern, self.number = modern, 0

    def send(self, line):
        self.server.stdin.write(line.encode() + b"\n")
        self.server.stdin.flush()

    def hear(self):
        return json.loads(self.server.stdout.readline())

    def ask(self, method, params=None, meta=None):
        self.number += 1
        params = dict(params or {})
        if self.modern:
            params["_meta"] = {"io.modelcontextprotocol/protocolVersion": "2026-07-28", "io.modelcontextprotocol/clientCapabilities": {}} if meta is None else meta
        self.send(json.dumps({"jsonrpc": "2.0", "id": self.number, "method": method, "params": params}))
        answer = self.hear()
        assert answer["jsonrpc"] == "2.0" and answer["id"] == self.number, answer
        return answer

    def tool(self, name, **given):
        told = self.ask("tools/call", {"name": name, "arguments": given})["result"]
        assert json.loads(told["content"][0]["text"]) == told["structuredContent"], told
        return told["isError"], told["structuredContent"]

    def end(self):
        if self.server.stdin.closed:
            return None
        self.server.stdin.close()
        rest = self.server.stdout.read()
        self.server.stdout.close()
        return self.server.wait(20), rest


class Plays(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.game = pathlib.Path(folder.name, "game.py")
        self.game.write_text(GAME, encoding="utf-8")

    def client(self, **how):
        client = Client([sys.executable, "-I", "-B", self.game], **how)
        self.addCleanup(client.end)
        return client

    def over_pipes(self, lines, month="5", days="3"):
        """The same orders to the game itself. Gives the digest of what counted."""
        said = "".join(f"{line}\n" for line in lines)
        done = subprocess.run([sys.executable, "-I", "-B", str(self.game), "play", month, days], input=said, capture_output=True, text=True, check=True)
        return next(line["world"] for line in map(json.loads, done.stdout.splitlines()) if line.get("manager") == "you")

    def test_a_month_through_the_tools_is_the_month_over_pipes(self):
        client = self.client()
        _, begun = client.tool("refinery_begin", number=5, days=3)
        month = begun["month"]
        self.assertEqual((begun["morning"]["day"], begun["jetty_tons_a_day"]["diesel"], begun["rules"]), (0, 600.0, "the rules of the stand-in"))
        self.assertEqual(client.tool("refinery_try", month=month, settings=["800/1000/1000", "1100/1000/1000"])[1]["hours"][0]["refused"], "the coker: too light")
        # Nobody ordered a setting yet, so the ones that were asked about change nothing.
        wrong, told = client.tool("refinery_day", month=month, day=0, sell={"diesel": 400, "coke": 0})
        self.assertEqual((wrong, told["day_done"], told["sold_tons"], told["morning"]["set"]), (False, 0, {"diesel": 400}, "1000/1000/1000"))
        # More than the tank holds is allowed: all of it goes.
        wrong, told = client.tool("refinery_day", month=month, day=1, sell={"diesel": 600}, run="1100/1000/1000")
        self.assertEqual((told["sold_tons"], told["morning"]["set"]), ({"diesel": 200.5}, "1100/1000/1000"))
        wrong, told = client.tool("refinery_day", month=month, day=2)
        self.assertEqual((wrong, told["over"], told["lane"], [other["manager"] for other in told["others"]]), (False, True, "synthetic", ["usual", "plans ahead"]))
        lines = ["sell diesel 400", "done", "run 1100/1000/1000", "sell diesel 600", "done", "done"]
        self.assertEqual(told["you"]["world"], self.over_pipes(lines))
        # The month is over, and its handle with it.
        wrong, told = client.tool("refinery_day", month=month, day=3)
        self.assertTrue(wrong and "refinery_begin" in told["error"])

    def test_a_day_with_a_wrong_order_does_not_begin_and_leaves_nothing_behind(self):
        client = self.client()
        month = client.tool("refinery_begin", number=5, days=3)[1]["month"]
        wrong_days = [
            (dict(sell={"diesel": 400, "petrol": 1}), "petrol"),
            (dict(sell={"coke": 100, "diesel": 601}, run="1100/1000/1000"), "at most 600 tons"),
            (dict(sell={"diesel": 1.5}), "integer"),
            (dict(sell={"diesel": -1}), "outside"),
            (dict(sell={"diesel": True}), "integer"),
            (dict(sell={"diesel": 100}, run="800/1000/1000"), "too light"),
            (dict(sell={"diesel": 100}, run="9999/1000/1000"), "from 800 to 1200"),
            (dict(run="1100/1000/1000\ndone"), "is no setting"),
            (dict(run="1100/1000/1000 now"), "is no setting"),
            (dict(sells={"diesel": 100}), "there is no sells"),
            (dict(sell={"\udcff": 1}), "No product"),
            # The same orders twice, or those of a day too far, do not count for this one.
            (dict(day=1, sell={"diesel": 100}), "the morning of day 0"),
        ]
        for orders, why in wrong_days:
            wrong, told = client.tool("refinery_day", **{"month": month, "day": 0} | orders)
            self.assertEqual((wrong, why in told["error"]), (True, True), (orders, told))
        self.assertIn("day is missing", client.tool("refinery_day", month=month)[1]["error"])
        for day in range(3):
            wrong, told = client.tool("refinery_day", month=month, day=day, sell={"diesel": 100})
        self.assertEqual(told["you"]["world"], self.over_pipes(["sell diesel 100", "done"] * 3))

    def test_a_sealed_month_passes_the_order_on_and_tells_the_secret_at_the_end(self):
        client = self.client()
        begun = client.tool("refinery_begin", days=1, sealed=True)[1]
        self.assertEqual((begun["commitment"], begun["rules"]), ("c0", "the rules of the stand-in and of a sealed month"))
        # The refinery may do what the book refuses, and what no refinery can be asked for is still refused.
        self.assertTrue(client.tool("refinery_day", month=begun["month"], day=0, run="9999/1000/1000")[0])
        wrong, told = client.tool("refinery_day", month=begun["month"], day=0, run="800/1000/1000")
        self.assertEqual((wrong, told["catalyst"]), (False, 1.25))

    def test_months_do_not_mix_and_the_fifth_closes_the_one_that_waited_longest(self):
        client = self.client()
        months = [client.tool("refinery_begin", number=number, days=2)[1]["month"] for number in range(4)]
        self.assertEqual(len(set(months)), 4)
        client.tool("refinery_day", month=months[0], day=0, sell={"coke": 7})
        # A month that cannot begin closes no other.
        self.assertTrue(client.tool("refinery_begin", number=13)[0])
        self.assertFalse(client.tool("refinery_try", month=months[1], settings=["1100/1000/1000"])[0])
        client.tool("refinery_begin", number=9)
        self.assertEqual([client.tool("refinery_try", month=month, settings=["1100/1000/1000"])[0] for month in months], [False, False, True, False])
        told = client.tool("refinery_day", month=months[0], day=1)[1]
        self.assertEqual(told["you"]["world"], self.over_pipes(["sell coke 7", "done", "done"], "0", "2"))

    def test_a_game_that_dies_is_told_and_the_server_lives(self):
        client = self.client()
        wrong, told = client.tool("refinery_begin", number=13)
        self.assertTrue(wrong and "thirteen is no month" in told["error"], told)
        month = client.tool("refinery_begin")[1]["month"]
        wrong, told = client.tool("refinery_try", month=month, settings=["1/1/1"])
        self.assertTrue(wrong and "the stand-in broke" in told["error"], told)
        self.assertTrue(client.tool("refinery_day", month=month, day=0)[0])
        self.assertFalse(client.tool("refinery_begin")[0])

    def test_a_month_that_breaks_is_lost_and_never_passes_for_a_finished_one(self):
        client = self.client()
        # The game leaves on the first of three days, with code 0.
        month = client.tool("refinery_begin", number=11, days=3)[1]["month"]
        wrong, told = client.tool("refinery_day", month=month, day=0)
        self.assertTrue(wrong and "day 0 of 3" in told["error"] and "over" not in told, told)
        # An answer that nobody understands in the middle of a day's orders: what the game took is not known, so nothing more may be asked of it.
        month = client.tool("refinery_begin", days=3)[1]["month"]
        wrong, told = client.tool("refinery_day", month=month, day=0, sell={"diesel": 100, "coke": 99})
        self.assertTrue(wrong and "This month is lost" in told["error"], told)
        wrong, told = client.tool("refinery_day", month=month, day=0, sell={"diesel": 50})
        self.assertTrue(wrong and "No month has this handle" in told["error"], told)
        # One whose first line is no JSON never begins, and its game does not stay behind.
        wrong, told = client.tool("refinery_begin", number=12)
        self.assertTrue(wrong and "cannot be played" in told["error"], told)
        left = subprocess.run(["ps", "-axo", "command"], capture_output=True, text=True, check=True).stdout
        self.assertNotIn(f"{self.game} play 12 ", left)

    def test_half_a_letter_and_a_client_that_leaves_do_no_harm(self):
        client = self.client()
        client.send('{"jsonrpc":"2.0","id":"\\ud800","method":"ping"}')
        self.assertEqual(client.hear()["id"], "\ud800")
        client.send('{"jsonrpc":"2.0","id":1,"method":"\\ud800"}')
        self.assertEqual(client.hear()["error"]["code"], -32602)
        client.tool("refinery_begin")
        client.server.stdout.close()
        client.send('{"jsonrpc":"2.0","id":2,"method":"ping"}')
        self.assertEqual(client.server.wait(20), 0)
        client.server.stdin.close()

    def test_the_newest_revision_needs_no_handshake(self):
        client = self.client()
        found = client.ask("server/discover")["result"]
        self.assertEqual((found["supportedVersions"], found["resultType"], found["capabilities"]), (["2026-07-28"], "complete", {"tools": {}}))
        listed = client.ask("tools/list")["result"]
        for told in (found, listed):
            self.assertTrue(told["ttlMs"] >= 0 and told["cacheScope"] == "public" and "io.modelcontextprotocol/serverInfo" in told["_meta"])
        self.assertEqual([tool["name"] for tool in listed["tools"]], ["refinery_begin", "refinery_day", "refinery_try"])
        self.assertEqual(client.ask("tools/call", {"name": "refinery_begin"})["result"]["resultType"], "complete")
        old = {"io.modelcontextprotocol/protocolVersion": "1900-01-01", "io.modelcontextprotocol/clientCapabilities": {}}
        error = client.ask("tools/list", meta=old)["error"]
        self.assertEqual((error["code"], error["data"]), (-32022, {"supported": ["2026-07-28"], "requested": "1900-01-01"}))
        self.assertEqual(client.ask("tools/list", meta={})["error"]["code"], -32602)
        self.assertEqual(client.ask("tools/list", meta={"io.modelcontextprotocol/protocolVersion": "2026-07-28"})["error"]["code"], -32602)
        self.assertEqual(client.ask("ping")["error"]["code"], -32601)
        self.assertEqual(client.ask("tools/call", {"name": "drop_tables"})["error"]["code"], -32602)

    def test_an_older_client_begins_with_initialize(self):
        client = self.client(modern=False)
        self.assertEqual(client.ask("tools/list")["error"]["code"], -32602)
        for asked, given in (("2025-06-18", "2025-06-18"), ("2031-01-01", "2025-11-25")):
            told = client.ask("initialize", {"protocolVersion": asked, "capabilities": {}, "clientInfo": {"name": "t", "version": "0"}})["result"]
            self.assertEqual((told["protocolVersion"], told["serverInfo"]["name"]), (given, "forl-refinery-month"))
        client.send('{"jsonrpc":"2.0","method":"notifications/initialized"}')
        self.assertEqual(client.ask("ping")["result"], {})
        self.assertEqual(set(client.ask("tools/list")["result"]), {"tools"})
        self.assertFalse(client.tool("refinery_begin")[0])
        self.assertEqual(client.ask("resources/list")["error"]["code"], -32601)
        # Two messages and a notification in one line, as it was allowed until 2025-06-18.
        ping, note = '{"jsonrpc":"2.0","id":"%s","method":"ping"}', '{"jsonrpc":"2.0","method":"notifications/cancelled"}'
        client.send(f"[{ping % 'a'},{note},{ping % 'b'}]")
        self.assertEqual([(answer["id"], answer["result"]) for answer in client.hear()], [("a", {}), ("b", {})])
        client.send(f"[{note}]")
        self.assertEqual(client.ask("ping")["result"], {})

    def test_noise_gets_an_error_and_a_notification_nothing(self):
        client = self.client()
        for line, code in (("{", -32700), ("[" * 100_000, -32700), ("[]", -32600), ('{"id":1,"method":"x"}', -32600), ('{"jsonrpc":"2.0","id":1,"method":"tools/list","params":[]}', -32602)):
            client.send(line)
            self.assertEqual(client.hear()["error"]["code"], code, line)
        client.send('{"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":1}}')
        client.send("")
        self.assertIn("result", client.ask("tools/list"))
        client.tool("refinery_begin")
        # It ends when nobody speaks any more, with a month still open.
        self.assertEqual(client.end(), (0, b""))

    def test_the_server_reads_every_word_of_its_own_schemas(self):
        words = set()

        def read(schema):
            words.update(schema)
            for item in [*schema.get("properties", {}).values(), schema.get("items"), schema.get("additionalProperties")]:
                if isinstance(item, dict):
                    read(item)
        for tool in refinery_mcp.TOOLS:
            read(tool["inputSchema"])
        self.assertEqual(words, {"type", "properties", "additionalProperties", "required", "minimum", "maximum", "minItems", "maxItems", "items", "description", "default"})
        for tool in refinery_mcp.TOOLS:
            for name, item in tool["inputSchema"]["properties"].items():
                if "default" in item:
                    refinery_mcp.fits(item["default"], item, name)


if __name__ == "__main__":
    unittest.main()
