# The rule of RC-47's second trial, before its first cargo is run

The first trial failed. Its rule (`rule.md`, SHA-256 20949d7424ffc550b70a295108b71d4bb76d0585314b22ac1c6d91dca1c63de9, stamped on December 27, 2026) asked for 170 to 190 of 200 worths inside their range, and 168 were. Seventeen
lay below, thirteen above, and two had no range: one of the fourteen other refineries that make it had no price, because its exact fractions outgrew 128 bits. That result stands and is told beside this one, whatever comes out here. The first rule says: "A second trial needs a new rule, a new seed and a new stamp, and both are told." This
is that rule.

**What is new.** One number. The half width of the range is 1.871 times the root of the sum of squares, where it was 1.645 times. 1.645 is the value for a normal distribution. 1.871 comes from the first
trial: for each of its 200 cargos the distance of the worth from the middle of its range, in units of that root, a cargo without a range infinitely far away, and of these distances the 181st smallest, rounded up to a thousandth. (With n cargos
it is the one whose number is 0.9 (n + 1), rounded up: split conformal prediction.) With it 181 of the first 200 lie inside. That shows nothing, because they made the number.

**What is tried.** `refinery_month crude trial 200 SEED`, from the program of commit cf1346482e59ba938f0149e8646cb58772d14100 (SHA-256 of the program: a42205853d35ab1c588dffcb53f3cfc2cca79b07d92a8ee91669b8b11c322ed5). The seed is no choice: it is the number that the first 15 hexadecimal digits of the SHA-256 of DigiCert's
answer to the stamp of this file make. So nobody knows it before the file is stamped. The trial runs in slices (`crude trial 200 SEED FIRST LAST`), all from the same program. Together they hold each parcel from 1 to 200 once, and each slice draws
all 200 first, so a parcel is the same in every slice.

**Everything else is as in the first rule:** what a cargo is (seven misses with a spread of 0.094, a month of its own, a landing on day 0 to 11, 40, 50 or 60 hours of oil), where 0.094 comes from, what the true worth is, how the middle of the
range is made from the papers and the fourteen other refineries, and how the yields are rounded. The program differs from the first one by that number and by work on other commands: it stands on the newest commits of the month.

**When it passes.** Between 170 and 190 of the 200 worths lie inside their range, the ends counted in. A cargo that no mixture can use, or whose exact fractions outgrow 128 bits even with the coarsest yields, has no price and counts as outside, and so
does each cargo of a month in which one of the fourteen others has none. If the count is anything else, this trial has failed too. It is told with its number, the range is then told as one that was never shown to hold 90 in 100, and there is no third trial with
another width for these cargos and this planner.

**How sharp this is.** The width comes from 200 cargos, so it is itself uncertain: what it holds in truth lies around 90 in 100 with a spread of 2.1. Counted with that, the trial passes 93 times in 100, ends below 170 5 times and above 190 3 times. If the range
holds 85 or 95 in 100 in truth, it still passes 55 times in 100. So a pass does not prove 90.

**Told beside the count, whatever it is:** how many worths lie below their range and how many above, the half widths, how many of these 200 the first width of 1.645 would have held, how many settings each cargo left to run, how often the yields had to be rounded
more coarsely than to a millionth, and each parcel with its line.

**What was seen before.** The first trial's 200 cargos and the eight of the pilot. After the first trial a straight line through the seven misses was fitted to its 198 cargos with a range. It explains 98 in 100 of the variance. Nearly all of it comes from one miss: a cargo whose part
above 550 °C is heavier by one spread is worth 0.78 dollars a barrel less. The five cargos that leave only 14 of the 24 ways to run the refinery all lie below their range. Nothing was changed because of this but the width. If the first width had held 90 in 100 in truth, 168 or
fewer of 200 would have come up 5 times in 1,000, so it was too narrow and not only unlucky.

**What a pass does not show.** The cargos are drawn with the same spread that the range is made with. So a pass says that the range is right for this refinery, this planner and such misses. It does not say that real cargos of Merey lie so far from their papers, that
the refinery is a real one (it is at level 1, and its rule for mixtures lost its blind test), or that anybody pays these prices.
