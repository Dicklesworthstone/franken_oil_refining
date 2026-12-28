# RC-55: what it costs to look less often. Written before any month was played (22:50 EST, Dec 27, 2026)

- Program: `refinery_month --hours FILE wakes 100 30 8001`, months 8001 to 8100 of 30 days, the planner with its menu of eight settings. Nobody has played these months yet.
- Habits, each held against the planner that makes a new plan every morning: a new plan every 2, 3, 5, 7 and 10 days; a new plan when a ship is early or late, or after 10 days;
  the same, or when any price is 8, 6, 4, 3 or 2 percent off what the plan expected. A refused move always wakes it.
- Told for each: on how many mornings a month it made a plan, and the mean of what it earned more or less in the same month, with its 95% interval. All of them are told, also those that look bad.
- What I expect: planning once in ten days loses a few percent of what planning is worth over the usual manager, and waking for prices gets most of that back with about
  half of the mornings. I say so here so that it can turn out wrong.
- What it is not: a test of BET-10. That one is about AI agents, their words and a paired study with a frozen margin. This says how much there is to lose in this month at all.
- Tried before that, to see that the program works, and quoted nowhere: months 1 to 3 (and the tests' months 1 to 8).

Added 23:00 EST, before any declared month was played: the program is commit b581c1f87cc96012d2876f71e8a63bb08c6016fa, compiled to wasm (wakes1.wasm), with RC-33.89's hours file, started once a month.
Its Rust tests have not run yet. If one of them finds a fault that changes a month, these months count for nothing and new ones are declared. Months 1 and 2 have been tried.

Added 23:47 EST, Dec 27, 2026: months 8001 to 8100 count for nothing. A Rust test found a fault that changes months. The plan counts yields to the nearest
thousandth of the crude, which makes the coker naphtha about 1% too little. After four days asleep its tank was an hour fuller than planned, and the refinery stood for
that hour. The mended planner leaves room for what a plan can round while it sleeps. For a planner that looks every morning nothing changes.
New months: 8101 to 8200, 30 days, the same twelve habits, told in the same way, and beside them what the usual manager earns in the same months. Nobody has played
them. The program is commit 3b7a5fb8f3042b3757f1b177b4bb6f50b8d16058, built natively on aarch64 macOS. The first hundred stays in the evidence, as what the planner
with the fault did.
What I expect now is what the first hundred showed, with a little less lost by those who sleep three days or longer. It is no blind expectation any more.
