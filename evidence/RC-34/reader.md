# A reader plays a month from the printed help alone

On 2026-12-25 an agent (Claude Sonnet) that had written nothing of this got the program, its `help` and no source, contract or other file of the
project. It was asked to play month 2 for 30 days, to earn as much as it could in at most three attempts, and to name every fault. It was started
by the session that wrote the program. The program was the draft before the mends below.

| Attempt | Earned, dollars |
|---|---|
| 1. Sells a day's make each day; both settings that it wanted were refused, so the refinery ran as usual | 17,196,231 |
| 2. More kerosene, mostly 1150/960/1000; sells at 1.5% above the usual price or when a tank fills up | 20,088,816 |
| 3. 1190/940/1030, and it waits for a slightly better price | 19,995,005 |

The simple managers in the same month: idle 729,570, as usual 17,390,341, follows the prices 18,592,242, waits for a price 19,379,293. The second and
third attempt knew the prices of that month from the first.

It could play from the help alone. What it found, and what was done:

| Finding | Done |
|---|---|
| `run` was answered "noted" even when the refinery refused it | `run` gets the same answer as `try`, at once |
| Room of the tanks and limits of the jetty were given in hours, without the tons | The first line has the usual hour, the room and the limits in tons |
| No schedule, size or price for the ships | In the help |
| The first setting, JSON, how prices move, when a sale counts, what MONTH is | In the help |
| Refusals showed names from the code | Two of the three kinds are in words now. The third keeps its name in brackets, for whoever looks for the cause |
| Figures in the refusals look wrong: all barely past the limit, 155.9989 against 156 | They were misleading. The solver steps back from a refused guess, so the figure is only how far it came. The refusal now names the side and the limit |
| No hint which flow to change | In the help |
| The simple managers' lines and four of their fields were not explained | In the help |
| Eight seconds of silence at the start | The help says that the first line can take half a minute |
| The program panics when the player closes the pipe before the end | It ends with a message and code 1 |
| Better settings than the managers' | Their menu now follows the edge at which the hydrotreater refuses |

## A second reader

Later that evening another agent (Claude Sonnet) got the mended program with its new help, under the same rules, and played month 5. That program was already the draft of
RC-35, which also prints a ceiling and what a planner earned.

| Attempt | Earned, dollars |
|---|---|
| 1. Sends tons with decimals, so every sale is an error | 403,483 |
| 2. Rounds one ton above the jetty's limit, so 150 sales are refused, and reads so only the next morning | 322,321 |
| 3. 1200/900/1150, sells at 1.5% above the usual price or when a tank fills up | 23,744,831 |

In the same month: idle 545,970, as usual 21,541,007, follows the prices 22,831,899, waits for a price 23,351,766. The third attempt beat them all. It had seen
the month's prices in two games before, and says that it made no use of them.

| Finding | Done |
|---|---|
| **A fault:** the second sale of a product in one morning was dropped without a word, although it was answered "noted". The runner lets one order for a tank win and tells the loser, and the program did not pass that on. The same held for a second `run` | Sales of a product add up, and the answer has the sum. The last setting counts. A test and the game over pipes do both |
| A sale beyond the jetty's limit was answered "noted" and refused the next morning | It is refused at once and does not count |
| Only whole tons are taken, and the help did not say so | It does, and the error shows an example |
| The last line of a game was no JSON | It is |
| The jetty's limits listed crude with 0 tons | Left out |
| Some fields of the last lines were not explained | `earned_usd` and `changes` are in the help now |
| Nothing said what the power left over is good for | The help says that nobody buys it |
| Refusals of the third kind still show a name from the code | It stays, for whoever looks for the cause. The help says when to expect it |

It could play from the help alone "mostly, not fully". The help after these mends has not been tried by a third reader.
