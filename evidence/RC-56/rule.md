# RC-56: what standing orders are worth to a planner that sleeps. Written before any declared month was played (23:27 EST, Dec 27, 2026)

- Program: `refinery_month --hours FILE orders trial 100 30 9001`, months 9001 to 9100 of 30 days, the planner with its menu of eight settings. Nobody has played these months yet. The program is commit f2755e8f86b2a5b1e139b8c2f83255d65e6eb7b3,
  compiled to wasm (orders2.wasm), with the hours file of RC-33.89's refinery (hours.tsv, 63,306 bytes), started once for each month.
- Eleven ways to look: a plan every morning; a plan every 3, 5, 7 and 10 days that the planner follows day by day in between (as in RC-55); and a plan every 3, 5, 7, 10, 15 and 30 days with standing orders in between. An order says: sell all that the
  jetty takes in a day when the price is no less than what a ton is worth to the plan if it stays, and sell a day's make when the tank has no room for it. The refinery keeps its setting while the planner sleeps.
- Told for each: how many plans a month it made, and the mean of what it earned more or less than with a plan every morning in the same month, with its 95% interval. Also, for 3, 5, 7 and 10 days, what the orders earned more than the plan with the same sleep.
  All of it is told, also what looks bad.
- What I expect: orders give up less than plans at every length of sleep, and at ten days less than half as much. A single look a month with orders gives up less than a tenth of what planning is worth over the usual manager.
- What it is not: a test of BET-10. That one is about AI agents, their words and a paired study with a frozen margin.
- Tried before that, to see that the program works, and quoted nowhere: months 1 and 2 of 30 days. They gave me the expectation above.
- Its Rust tests have not run yet. If one of them finds a fault that changes a month, these months count for nothing and new ones are declared.

Added 23:47 EST, Dec 27, 2026: months 9001 to 9100 count for nothing. The planner that follows its plan while it sleeps had a fault, found by a test of RC-55: the plan
counts yields to the nearest thousandth of the crude, so after four days asleep the coker naphtha's tank was an hour fuller than planned, and the refinery stood for
that hour. The mended planner leaves room for what a plan can round while it sleeps.
New months: 9101 to 9200, 30 days, the same eleven ways to look, told in the same way, and beside them what the usual manager earns in the same months. Nobody has
played them. The program is commit 3b7a5fb8f3042b3757f1b177b4bb6f50b8d16058, built natively on aarch64 macOS. The first hundred stays in the evidence.
What I expect now, knowing the first hundred: orders beat the old plan after ten days, the two cannot be told apart after three, five and seven days, and one look a
month with orders gives up less than a tenth of what planning is worth.
