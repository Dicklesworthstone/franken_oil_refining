# The rule of RC-47's trial, before its first cargo is run

A cargo of Merey is not what its papers say. `refinery_month crude` gives a range in which the worth of 90 in 100 such cargos should lie. This trial counts how often it does.

**What is tried.** `refinery_month crude trial 200 SEED`, from the program of commit 6122bc946ba19e13ce26a5bdae2712cd893ab841 (SHA-256 of the program: df67c9ac1a241b510353de0aafd9badad49da35a03c5558c21b4c0aa9c79fd7e). The seed is no choice: it is the number that the first 15 hexadecimal digits of the
SHA-256 of DigiCert's answer to the stamp of this file make. So nobody knows it before the file is stamped. The trial runs in slices (`crude trial 200 SEED FIRST LAST`), all from the same program. Together they
hold each parcel from 1 to 200 once, and each slice draws all 200 first, so a parcel is the same in every slice.

**What a cargo is.** Seven misses, each a draw of a normal distribution around nothing with a spread of 0.094: how much heavier or lighter than its papers, by the logarithm, the cargo's part is
that boils below 100 °C, from there to 200, to 250, to 343, to 550 °C and above, and how much more or less sulfur each of its oils holds. The six parts are then brought back to 100. Density, weight and volume
stay as on the papers. Every cargo has its own month of the game (its prices and its late ships), lands on a day from 0 to 11, and would last the refinery 40, 50 or 60 hours.

**Where 0.094 comes from.** Two laboratories printed cuts of crudes with the same name: Urals, Arab Medium and Basrah Heavy (Energies 2022, 15, 7765, and Processes 2023, 11, 1879). The logarithms by
which the eighteen pairs differ have a root mean square of 0.094, with the borders at 100, 180, 240, 360 and 540 °C
that the second one printed; the finer cuts of the first are divided where they hold such a border. Merey's own cuts are put where their middles lie. Three crudes are few, one cut of Urals makes a third of the squares, none of them is Merey, and nobody compared the sulfur, which gets the same spread.

**What is true.** For each cargo the whole refinery runs on two mixtures, 15 and 30 in 100 of that cargo with its own crude, at each of the month's eight settings. A setting that FORL refuses for a mixture is left out. The month is planned twice in exact fractions, with the
parcel and without it. Yields are rounded down to a millionth, or to a hundred-thousandth or a
ten-thousandth where the exact fractions would outgrow 128 bits, and always alike in both plans. The parcel's worth is the middle between the two proven bounds, at prices after the fuel certificates of 2026, in dollars for a barrel of the papers.

**The range** is made from the papers alone. The refinery runs on the papers' Merey and on fourteen others, in which one of the seven misses is 0.094 up or down. The middle is the papers' worth, moved by the mean of
each pair of sides. The half width is 1.645 times the root of the sum of squares of half the difference of each pair. It is the same for every cargo of one month, day and size.

**When it passes.** Between 170 and 190 of the 200 worths lie inside their range, the ends counted in. A cargo that no mixture can use has no price and counts as outside, and so does each
cargo of a month in which one of the fourteen others has none. If the count is anything else, the trial has failed, and it is told
with its number. The range is not changed afterwards to fit it. A second trial needs a new rule, a new seed and a new stamp, and both are told.

**How sharp this is.** If the range truly holds 90 in 100, the trial passes 987 times in 1,000. If it holds 85 or 95 in 100, it still passes 55 times in 100. So a pass does not prove 90. Told beside the count, whatever it is: how
many worths lie below their range and how many above, the half widths of the ranges, how many settings of the refinery each cargo left to run (`ways`, of 24), how many FORL refused for each of the fourteen others (from one run of `refinery_month crude`; it is the same in every month), how often the yields had to be rounded more coarsely than to a millionth, and each parcel with
its line.

**Steps.** The plan goes in steps of two days. A parcel that lands on an odd day counts from the next step.

**What was seen before.** Eight cargos of seed 7, twice. They do not count, and seed 7 is not used again. The first attempt ended after four of them: the exact fractions of three
outgrew 128 bits, and three had no range. FORL then learned to round the yields more coarsely where that happens. In the second attempt all eight had one: two needed a hundred-thousandth,
one a ten-thousandth. Seven of the eight worths lay inside, one above (68.72 dollars where the range ended at 68.60), none below. The worths differ from the papers' by -0.47 to +1.58 dollars, and
half a range is 1.34 to 1.56 wide. Neither the spread of 0.094 nor the factor 1.645 nor the bounds of 170 and 190 were changed after that.

**What a pass does not show.** The cargos are drawn with the same spread that the range is made with. So a pass says that a straight line through seven misses is good enough for this refinery and this planner. It
does not say that real cargos of Merey lie so far from their papers, that the refinery is a real one (it is at level 1, and its rule for mixtures lost its blind test), or that anybody pays these prices.
