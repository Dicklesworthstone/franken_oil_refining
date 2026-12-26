# Forecast of RC-37, written on 26 December 2026 before months 4001 to 4100 were played

One hundred sealed months of 30 days, numbers 4001 to 4100, each played by the same managers: `refinery_month sealed 100 30 4001`, built from commit
`0e81228c4f28671040f50b86e6cb30aada763c56`. All money is made up, in millions of dollars a month.

| What | Foretold mean | Kept if the measured mean lies between |
|---|---|---|
| `learns the catalyst` less `plans ahead` | 4.46 | 3.79 and 5.12 |
| `learns the catalyst` less `feels its way` | 0.32 | 0.16 and 0.48 |
| `is told the catalyst` less `learns the catalyst` | 0.16 | 0.08 and 0.24 |

And the 95% intervals of the first two (paired by month, Student's t) lie above zero.

**How it was made.** `foretell.py`, from the tables `active.tsv` and `heat.tsv` that were measured before anything was built, the tons of `settings.jsonl` and
the usual prices. It knows no walk of prices, no tanks, no jetty and no ships. Every day everybody asks for the setting that sells for most among those that were
not refused yet. Which catalyst each month has follows from its number (`catalysts.jsonl`), and was looked up beforehand.

| Catalyst | As the book's, K hotter | Months | Learns less believes | Learns less feels | Told less learns |
|---|---|---|---|---|---|
| 0.7533 | -9.6 | 10 | 20.41 | 1.35 | 0.70 |
| 0.7896 | -8.0 | 7 | 20.48 | 1.42 | 0.76 |
| 1.0000 | +0.0 | 15 | 0.00 | 0.00 | 0.00 |
| 1.1873 | +5.9 | 12 | 1.52 | 0.71 | 0.05 |
| 1.3304 | +9.9 | 11 | 1.49 | 0.00 | 0.05 |
| 1.3382 | +10.2 | 8 | 1.49 | 0.00 | 0.05 |
| 1.3513 | +10.5 | 11 | 1.49 | 0.00 | 0.05 |
| 1.3884 | +11.5 | 18 | 1.49 | 0.00 | 0.05 |
| 1.4560 | +13.2 | 8 | 1.05 | 0.04 | 0.04 |

**What was already seen.** Months 3001 to 3025, five days each, were played twice, and are no part of the hundred.

- The first time was with a draft whose coldest inlet was always refused and whose planners asked again for what had been refused. The planner that
  learns was 0.46 above the one that believes the book and 0.19 above the one that feels its way, in five days.
- While that was mended a third fault came in: after a refusal the planners could hold the setting that ran twice, the solver took no such problem, and
  until the end of the month they only sold. It was seen in two games of ten days (months 1 and 3007) and is mended.
- The second time was with the commit named above: 0.505 [0.125, 0.884] and 0.243 [0.031, 0.456] in five days, and 0.124 [0.031, 0.218] for being told. The
  program was not changed after that.

This forecast's own model was changed once, after the second trial. It had let the sulfur fall with heat along one straight line in the logarithm, for every
setting alike, and foretold 0.27 for the second line of the table. Three trial months with the catalyst 0.7896 showed that `feels its way` needs one
step more there. The table `heat.tsv`, measured before the month was built, says so too: 6 K hotter that catalyst still leaves 2,016 ppm, and the
straight line had said 1,985. Now the model reads that table. The other two lines moved by 0.01 at most.

Of months 4001 to 4100 only the catalysts were looked up. The bands, ±15% for the first line and ±50% for the other two, were chosen before the second trial.

**The files that it was made from**, SHA-256:

```text
bc6517c690ae591334b336cca9355fb50924dd7a39a354bd47de221435a04be8  foretell.py
a11a84993ea75bc8290e4dc3f7d9f59e8b8179ac214b86fe1f297e0026e747f8  active.tsv
d978666f8dc75eda688292a1b14be8ee2c10520d7d5c9f647cd0b285f650c719  heat.tsv
384406e156956ae2fe5e85a8a589d047d263d7303f9c01eaa653e247a076b2ca  settings.jsonl
7235a112ba0e44d3443623f18c24027af638b3f140dd04ba402f405e45ea7bc0  catalysts.jsonl
```

**What would not be a success of learning.** If `feels its way`, which has no model, earned as much as the planner that learns, then the hidden number
would not need a model to find it. The table is printed whatever comes out.
