#!/usr/bin/env python3
"""Lets an AI agent run the refinery for a month through the Model Context Protocol (RC-49).

    refinery_mcp.py PROGRAM [ARGUMENTS]

PROGRAM is the built example `refinery_month`, with what belongs in front of its command, such as `--hours FILE`. An agent's program starts this one, sends
JSON lines to its standard input and reads JSON lines from its standard output. It needs Python 3.11 and nothing else.

It adds no rule to the game and knows none: every number comes from `refinery_month play`, which plays the same month if the same orders come over two pipes.
It adds two things for a player that cannot take a word back. If the game refuses one of a day's orders, none of them counts and the day does not begin. And
orders name their day, so that the same ones sent twice do not run two days.

It speaks revision 2026-07-28 of the protocol, which has no handshake, and the older ones that begin with `initialize`. A month has a handle that each call
names, because the protocol has no session. This is not the project's own MCP server (`forl-mcp`, BD-200): it has no registry, no authority and no receipts,
and it goes when that server can play a month.
"""

import json
import os
import secrets
import subprocess
import sys
import tempfile
import time

MODERN = "2026-07-28"
OLDER = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"]
META = "io.modelcontextprotocol/"
SERVER = {"name": "forl-refinery-month", "version": "0.1.0"}
OPEN_MONTHS = 4
DAYS = 60

HOW = (
    "You run a made-up oil refinery for a month and try to earn more than its own managers did. refinery_begin opens a month, tells its rules and shows the first "
    "morning. Each refinery_day gives that morning's orders and brings the next morning. After the last day of a month of your own it says what you earned, what the others earned in "
    "the same month, and what nobody could have passed. The rules say if it is another kind of month. Prices, ships and tanks are invented. The refinery's hours are computed unit by unit from published models, and no plant has checked the whole."
)
TOLD = (
    "The rules speak of lines that a player writes. refinery_try writes `try`, and refinery_day writes `run`, `sell` and then `done`. If one order is refused "
    "at once, refinery_day lets the day begin with none of them."
)
MONTH = {"type": "string", "description": "The handle that refinery_begin gave."}
SETTING = "Kerosene/diesel/gas oil from the crude tower in thousandths of the usual flows, as in 1100/1000/1000, and if you like the hydrotreater's inlet in kelvins, as in 1100/1000/1000+3."
TOOLS = [
    {
        "name": "refinery_begin",
        "title": "Begin a month",
        "description": f"Opens a month at the refinery and returns its handle, its rules, what stays the same all month (its days, the usual hour, the tanks' room, the jetty's daily limits, all "
        f"in tons) and the first morning (tanks, prices, how the refinery is set). It can take a minute. At most {OPEN_MONTHS} months stay open: one more closes the one that waited longest. "
        "A month lives as long as this server runs.",
        "inputSchema": {
            "type": "object",
            "additionalProperties": False,
            "properties": {
                "number": {"type": "integer", "minimum": 0, "default": 1, "description": "Picks the prices and the ships. The same number brings the same month."},
                "days": {"type": "integer", "minimum": 1, "maximum": DAYS, "default": 30},
                "sealed": {"type": "boolean", "default": False, "description": "Hides how active the hydrotreater's catalyst is. The month's end tells it."},
            },
        },
    },
    {
        "name": "refinery_day",
        "title": "Give a morning's orders",
        "description": "Gives this morning's orders and lets the day begin. Returns the next morning, or after the last day the result. If anything is wrong with the orders, nothing "
        "happens, the day does not begin, and the answer says why. Only in a sealed month the refinery can still refuse a setting later: the next morning then has it under `refused`, and the "
        "sales count. No orders at all is allowed: the refinery then runs on as it is set and sells nothing.",
        "inputSchema": {
            "type": "object",
            "additionalProperties": False,
            "required": ["month", "day"],
            "properties": {
                "month": MONTH,
                "day": {"type": "integer", "minimum": 0, "description": "The day of the morning that these orders are for, as that morning gave it. The first is 0."},
                "sell": {
                    "type": "object",
                    "additionalProperties": {"type": "integer", "minimum": 0},
                    "description": 'Whole tons of each product to sell this morning, as in {"diesel": 2400, "gasoline": 3000}. If the tank holds less, all of it goes.',
                },
                "run": {"type": "string", "description": f"A new setting, from this morning on. {SETTING} Leave it out to run on as before."},
            },
        },
    },
    {
        "name": "refinery_try",
        "title": "Ask what a setting would make",
        "description": "Says for each setting what one hour would make in tons, the diesel's sulfur and the power left over, or why the refinery refuses it. Nothing changes and no time "
        "passes. Each setting that nobody asked for before can take half a minute. In a sealed month it answers for the usual catalyst.",
        "inputSchema": {
            "type": "object",
            "additionalProperties": False,
            "required": ["month", "settings"],
            "properties": {"month": MONTH, "settings": {"type": "array", "minItems": 1, "maxItems": 4, "items": {"type": "string", "description": SETTING}}},
        },
        "annotations": {"readOnlyHint": True},
    },
]


class Wrong(Exception):
    """What the player can mend. It goes back as the answer of a tool."""


class Lost(Wrong):
    """The game is gone, or nobody knows any more what it took. The month goes with it."""


class Fault(Exception):
    """What only the player's program can mend: an error of the protocol."""

    def __init__(self, code, message, data=None):
        super().__init__(message)
        self.error = {"code": code, "message": message} | ({"data": data} if data else {})


def one_word(setting):
    """A setting goes into a line of the game, so it may not bring a second word or a second line."""
    if len(setting) > 40 or len(setting.split()) != 1 or not setting.isprintable():
        raise Wrong(f"{setting[:40]!r} is no setting. {SETTING}")
    return setting.strip()


class Month:
    """One game of `refinery_month play` at the other end of two pipes."""

    def __init__(self, program, number, days, sealed):
        self.errors = tempfile.TemporaryFile()
        command = [*program, *(["sealed"] if sealed else []), "play", str(number), str(days)]
        self.game = subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=self.errors, encoding="utf-8")
        self.facts, self.morning = {}, None
        try:
            self.next_morning(self.facts)
            self.days = int(self.facts["days"])
        except Exception:
            self.close()
            raise

    def hear(self):
        line = self.game.stdout.readline()
        return json.loads(line) if line else None

    def ask(self, line):
        self.game.stdin.write(line + "\n")
        self.game.stdin.flush()
        answer = self.hear()
        if answer is None:
            raise Lost(self.ended())
        return answer

    def beside(self):
        """What the game wrote beside its lines: at first the rules of just this month. Read without moving the place where the game writes on."""
        return os.pread(self.errors.fileno(), 1 << 20, 0).decode("utf-8", "replace").strip()

    def rules(self):
        """The game writes them before its first line. Over a network they may still come after it."""
        for _ in range(50):
            if said := self.beside():
                return said
            time.sleep(0.1)
        return ""

    def next_morning(self, facts):
        """Reads on to the next morning. What comes before it goes into `facts`."""
        while (line := self.hear()) is not None:
            if "day" in line:
                self.morning = line
                return
            facts.update(line)
        raise Lost(self.ended())

    def ended(self):
        """What to say of a game that says nothing more."""
        try:
            self.game.wait(10)
        except subprocess.TimeoutExpired:
            pass
        self.close()
        last = " / ".join(self.beside().split("\n")[-6:])
        return f"the game ended with code {self.game.returncode}: {last[-400:] or 'it said nothing'}"

    def close(self):
        try:
            self.game.stdin.close()
        except OSError:
            pass
        self.game.stdout.close()
        self.game.terminate()
        self.game.wait()

    def day(self, day, sell, run):
        nothing = "The day has not begun, and none of these orders counts. "
        if day != self.morning["day"]:
            raise Wrong(f"{nothing}It is the morning of day {self.morning['day']}, and they are for day {int(day)}")
        limits, problems = self.facts["jetty_tons_a_day"], []
        for product, tons in sell.items():
            if product not in limits:
                problems.append(f"No product is called {product}. There are {', '.join(limits)}")
            elif tons > limits[product]:
                problems.append(f"sell {product} {int(tons)}: the jetty loads at most {limits[product]:.0f} tons of it in a day")
        if problems:
            raise Wrong(nothing + ". ".join(problems))
        # A setting that the game refuses changes nothing there, and no sale has been sent yet.
        if run is not None:
            answer = self.ask(f"run {one_word(run)}")
            if why := answer.get("error") or answer.get("refused"):
                raise Wrong(f"{nothing}run {run}: {why}")
        for product, tons in sell.items():
            if tons and "sells" not in (answer := self.ask(f"sell {product} {int(tons)}")):
                raise ValueError(f"it did not take a sale within the jetty's limit: {answer}")
        held = self.morning["tank_tons"]
        sold = {product: min(tons, held[product]) for product, tons in sell.items() if tons}
        self.game.stdin.write("done\n")
        self.game.stdin.flush()
        told = {"day_done": self.morning["day"], "sold_tons": sold}
        ends = []
        while (line := self.hear()) is not None:
            if "day" in line:
                self.morning = line
                return told | {"morning": line}
            ends.append(line)
        if self.game.wait() != 0 or day != self.days - 1:
            raise Lost(f"{self.ended()}. That was day {int(day)} of {self.days}, the first being 0")
        results = {line["manager"]: line for line in ends if "manager" in line}
        told["over"] = True
        if results:
            told |= {"you": results.pop("you"), "others": list(results.values())}
        else:
            told["result"] = "This month is one of a declared set. What it earned is told when all of them are over."
        for line in ends:
            # The lines without a manager are the secret of a sealed month and the lane. The month's number stands in every result.
            told |= {} if "manager" in line else {name: what for name, what in line.items() if name != "month"}
        return told


class Server:
    def __init__(self, program):
        self.program, self.months = program, {}
        # A client that begins with `initialize` never says its revision again.
        self.older = False

    def month(self, handle):
        if handle not in self.months:
            raise Wrong("No month has this handle. It is over, it was closed because newer ones came, or the server began anew. refinery_begin opens another")
        # The one that waited longest stands first.
        self.months[handle] = month = self.months.pop(handle)
        return month

    def call(self, name, given):
        if name == "refinery_begin":
            number, days = int(given.get("number", 1)), int(given.get("days", 30))
            month = Month(self.program, number, days, given.get("sealed", False))
            while len(self.months) >= OPEN_MONTHS:
                self.months.pop(next(iter(self.months))).close()
            handle = f"month-{secrets.token_hex(8)}"
            self.months[handle] = month
            told = {"month": handle, "through_these_tools": TOLD, "rules": month.rules()}
            return told | month.facts | {"morning": month.morning}
        month = self.month(given["month"])
        try:
            if name == "refinery_try":
                asked = [f"try {one_word(setting)}" for setting in given["settings"]]
                return {"hours": [month.ask(line) for line in asked]}
            told = month.day(given["day"], given.get("sell", {}), given.get("run"))
        except (Lost, OSError, ValueError, KeyError) as why:
            self.months.pop(given["month"]).close()
            raise Lost(f"This month is lost, and its handle with it. {why if isinstance(why, Lost) else repr(why)}") from None
        if "over" in told:
            self.months.pop(given["month"]).close()
        return told

    def tool(self, params):
        name, given = params.get("name"), params.get("arguments") or {}
        tool = next((tool for tool in TOOLS if tool["name"] == name), None)
        if tool is None:
            raise Fault(-32602, f"Unknown tool: {name}")
        try:
            fits(given, tool["inputSchema"], "arguments")
            told, wrong = self.call(name, given), False
        except Wrong as why:
            told, wrong = {"error": str(why)}, True
        except (OSError, ValueError, KeyError) as why:
            told, wrong = {"error": f"the game cannot be played: {why!r}"}, True
        text = json.dumps(told, ensure_ascii=False)
        return {"content": [{"type": "text", "text": text}], "structuredContent": told, "isError": wrong}

    def answer(self, method, params):
        meta = params.get("_meta") or {}
        if method == "initialize":
            self.older = True
            asked = params.get("protocolVersion")
            return {
                "protocolVersion": asked if asked in OLDER else OLDER[0],
                "capabilities": {"tools": {}},
                "serverInfo": SERVER,
                "instructions": HOW,
            }
        revision = meta.get(f"{META}protocolVersion")
        if revision is None and self.older:
            older = {"ping": lambda: {}, "tools/list": lambda: {"tools": TOOLS}, "tools/call": lambda: self.tool(params)}
            if method not in older:
                raise Fault(-32601, f"Method not found: {method}")
            return older[method]()
        if revision is None:
            raise Fault(-32602, f"Invalid params: _meta has no {META}protocolVersion, and nobody has sent initialize")
        if revision != MODERN:
            raise Fault(-32022, "Unsupported protocol version", {"supported": [MODERN], "requested": revision})
        if not isinstance(meta.get(f"{META}clientCapabilities"), dict):
            raise Fault(-32602, f"Invalid params: _meta has no {META}clientCapabilities")
        keeps = {"ttlMs": 3_600_000, "cacheScope": "public"}
        if method == "server/discover":
            told = {"supportedVersions": [MODERN], "capabilities": {"tools": {}}, "instructions": HOW} | keeps
        elif method == "tools/list":
            told = {"tools": TOOLS} | keeps
        elif method == "tools/call":
            told = self.tool(params)
        else:
            raise Fault(-32601, f"Method not found: {method}")
        return {"resultType": "complete"} | told | {"_meta": {f"{META}serverInfo": SERVER}}

    def line(self, line):
        """The answer to one line, or nothing if it wants none."""
        try:
            said = json.loads(line)
        except (ValueError, RecursionError):
            return {"jsonrpc": "2.0", "id": None, "error": {"code": -32700, "message": "Parse error"}}
        # Several messages in one line were allowed until 2025-06-18.
        if self.older and isinstance(said, list) and said:
            return [answer for one in said if (answer := self.message(one)) is not None] or None
        return self.message(said)

    def message(self, said):
        number = None
        try:
            if not isinstance(said, dict) or said.get("jsonrpc") != "2.0" or not isinstance(said.get("method"), str):
                raise Fault(-32600, "Invalid Request")
            if "id" not in said:
                return None
            number, params = said["id"], said.get("params", {})
            if not isinstance(params, dict) or not isinstance(params.get("_meta") or {}, dict):
                raise Fault(-32602, "Invalid params: an object is wanted")
            return {"jsonrpc": "2.0", "id": number, "result": self.answer(said["method"], params)}
        except Fault as fault:
            return {"jsonrpc": "2.0", "id": number, "error": fault.error}

    def serve(self, hears, says):
        try:
            for line in hears:
                if line.strip() and (answer := self.line(line)) is not None:
                    # Written in ASCII, because a client may name half a letter that has no bytes of its own.
                    says.write(json.dumps(answer).encode() + b"\n")
                    says.flush()
        except BrokenPipeError:
            # Nobody listens any more. What waits in the buffer goes nowhere, or Python would try once more at its end.
            os.dup2(os.open(os.devnull, os.O_WRONLY), says.fileno())
        finally:
            for month in self.months.values():
                month.close()


def fits(value, schema, where):
    """Holds a value against the few words of JSON Schema that the tools above use."""
    kind = schema.get("type")
    right = {
        "object": isinstance(value, dict),
        "array": isinstance(value, list),
        "string": isinstance(value, str),
        "boolean": isinstance(value, bool),
        "integer": isinstance(value, (int, float)) and not isinstance(value, bool) and value == value // 1,
    }
    if kind and not right[kind]:
        raise Wrong(f"{where}: {'an' if kind[0] in 'aeiou' else 'a'} {kind} is wanted, and not {json.dumps(value)[:80]}")
    if kind == "integer" and not schema.get("minimum", value) <= value <= schema.get("maximum", value):
        raise Wrong(f"{where}: {value} is outside {schema.get('minimum', '...')} to {schema.get('maximum', '...')}")
    if kind == "array":
        if not schema.get("minItems", 0) <= len(value) <= schema.get("maxItems", len(value)):
            raise Wrong(f"{where}: {schema.get('minItems', 0)} to {schema['maxItems']} of them, and not {len(value)}")
        for place, item in enumerate(value):
            fits(item, schema["items"], f"{where}[{place}]")
    if kind == "object":
        known, others = schema.get("properties", {}), schema.get("additionalProperties", True)
        for name in schema.get("required", []):
            if name not in value:
                raise Wrong(f"{where}: {name} is missing")
        for name, item in value.items():
            if name in known:
                fits(item, known[name], name)
            elif others is False:
                raise Wrong(f"{where}: there is no {name}. There are {', '.join(known) or 'none'}")
            elif isinstance(others, dict):
                fits(item, others, f"{where} {name}")


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit("usage: refinery_mcp.py PROGRAM [ARGUMENTS]")
    Server(sys.argv[1:]).serve(sys.stdin.buffer, sys.stdout.buffer)
