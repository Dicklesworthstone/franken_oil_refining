# RC-49: an AI agent runs the refinery for a month

Commit `64434a50068a060cfa9b378d02754114b0cfd3b0`, a draft of the landed one, `ea4d64ec93436b730d3cf219b96b8f91b87da8b5`, and the tests ran at `6e60649cd24f8389d20fc02ddbc81753ab98b44d`, the next one. The landed one stands on newer commits of the other session, which tell where the water stands in a boiler's drum. No program of the month uses them, and the rest of what differs is text.
x86-64 Linux with 128 threads shared with other work, and an Apple M4 Pro. Release builds. `lane=synthetic gate_eligible=false`.

| Criterion | Where it is shown |
|---|---|
| A month through the server and the same orders over two pipes end in the same world, on x86-64 and on aarch64 | `x86_64-linux/`, `arm64-darwin/`: what `scripts/e2e/rc_49_mcp.py` wrote, and `checks.txt`: what it said, eight checks without a problem on each. `orders.txt` is the same file on both, and so is every number of the month (world `409557657faf0e77`, 8,215,709 dollars). What differs are the handles and the sealed month, which are drawn anew each time |
| A morning with a refused order does not begin and leaves no trace; orders for another day do not count | the same two folders, and `test_refinery_mcp.txt`. In a sealed month the refinery itself can still refuse a setting overnight. The day has begun then and its sales count, as the contract says |
| A game that ends early or answers nonsense never passes for a finished month | `test_refinery_mcp.txt` |
| The official Python library plays a month in its three ways | `official49.txt`, by `official.py`, with `mcp` 2.3.0: the newest revision, the older handshake, and asking first. One world, `475b71127c5842ee` |
| A sealed month shows its commitment first, and its secret makes it again | the last two lines of each `said.jsonl`: commitment `a32db948…` and secret on x86-64, `7cc914c1…` on aarch64. `refinery_month sealed check SECRET` makes the commitment from the secret, which is one of the eight checks |
| One seat for each month, its own rules, a second beginning refused, a month without a player counts | `test_agent_seat.txt`, and month 8 below |
| One AI agent plays a declared set once | `set/fixed.json` was written before the first month (SHA-256 `96e680b6…`). It has no stamp: only its date on the author's machine says so, 09:14:18 EST on December 27, 2026, and the digests of the programs in it. It calls the model `sonnet`, and `tools.jsonl` has the full name that each agent's program told. `set/set.jsonl` is what the set said, `agents.jsonl` what each agent said and ordered, `count.txt` a second count |
| Contract, GOAL-07, NS-04, bridge plan | in the commit named above |

`planted.txt`: twelve faults were planted in the server and the seat, one after another. The tests noticed all twelve.

## The declared set

Claude Sonnet 5.6 played ten months of ten days on 2026-12-27, each month by a new agent that had the three tools and nothing else (`tools.jsonl`: what each agent's program said of itself when it began). Its words, the model, the months, the rival (`plans ahead`) and the digests of the programs stand
in `set/fixed.json`. The seeds were drawn by the set, committed to by a digest and given away at its end.

**The set cannot tell.** Beside `plans ahead` the agent earned 597,691 ± 2,163,791 made-up dollars less a month (95%, Student's t, ten months).

| Month | The agent | `plans ahead` | Difference |
|---:|---:|---:|---:|
| 1 | 2,862,841 | 2,791,101 | 71,740 |
| 2 | 3,685,302 | 3,229,227 | 456,075 |
| 3 | 10,859,281 | 10,695,321 | 163,960 |
| 4 | 7,739,720 | 7,258,473 | 481,247 |
| 5 | 11,876,105 | 11,817,672 | 58,433 |
| 6 | 8,391,950 | 7,767,192 | 624,758 |
| 7 | 7,991,603 | 7,601,836 | 389,767 |
| 8, nobody sat down | 2,119,193 | 11,307,857 | −9,188,664 |
| 9 | 9,241,803 | 8,746,572 | 495,231 |
| 10 | 3,710,703 | 3,240,160 | 470,543 |

**Month 8.** The account under which the agents ran had used up its limit for the week, so this agent never said a word. By the set's rule a month without a player counts, and it was not played again. The refinery ran on by itself.

**What was worked out afterwards.** In the nine months that were played the agent was ahead each time, by 356,862 ± 157,951 dollars, 5% of what the planner earned. Nobody had declared that number, so it is a hint and no result. A
new set would have to be declared to show it, with a rule for an account that is used up.

**Why it was ahead when it played.** FORL's managers choose among eight settings. The agent asked for others first, 11 to 24 of them on the first morning, and in all nine months it took one that is not among the eight and kept it for all
ten days. That says more about the eight settings than about its trading: a planner that looks for its settings by itself would be the harder rival.

The agents' own logs name the machine and the account, so only `agents.jsonl` is kept, which `agents.py tidy` made from them. `count.py`, the second count, read the logs themselves.

`python3 agents.py replay agents.jsonl set/set.jsonl GAME` plays all ten months again from the agents' orders and the seeds, over two pipes and without the server. `replay.txt`: money, tanks, hours and the digest of the world are
the same in each.

## What this does not show

- Ten days are a short month. Nothing here says how the agent does over thirty.
- One model with one short instruction. The set says nothing about other models or other words.
- The prices are invented, and the money too.
- The server is one script for one game. It has no roles, no receipts and no registry of commands. BD-200 stays open.
