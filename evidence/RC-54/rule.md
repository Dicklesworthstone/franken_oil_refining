# RC-54: what another tank is worth. Written before any month was played (22:27 EST, Dec 27, 2026)

- Program: `refinery_month --hours FILE tanks 100 30 7001 48`, the planner with its menu of eight settings, months 7001 to 7100, 30 days each. Nobody has played
  these months yet.
- Things built, each by itself: 48 more hours of room for crude, LPG, gasoline, kerosene, diesel, coker naphtha, heavy oil, coke; all eight; a jetty that
  loads 90 usual hours of each product in a day and not 60; all of that together.
- Told for each: the mean of what the planner earns more in the same month, with its 95% interval, and the same for the ceiling.
- A tank "earns" if its interval lies above nothing. Eight tanks are looked at, so one of them would pass in about one trial in five by luck alone if none
  earned anything. The best one therefore plays a second hundred months, 7101 to 7200, and that second number is the one to quote for it.
- Tried before that, to see that the program works, and quoted nowhere: months 1 to 3.

Added 22:46 EST, still before any declared month was played: the program is commit c35b9928e9cabf11fd1bd3b74c23b9327a9b4f8c, compiled to wasm (tanks3.wasm), with the
hours file of RC-33.89's refinery (hours.tsv, 63,306 bytes). It is started once for each month (`tanks 1 30 MONTH 48`), because wasm has one thread, and `tanks_sum.py` adds
the months up. Its Rust tests have not run yet. If one of them finds a fault that changes a month, these hundred months count for nothing and new ones are declared.
Months 1 to 3 have been tried, as said above.
