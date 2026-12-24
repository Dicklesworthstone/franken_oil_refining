log:study
# RC-33.62, first amendment of the rule

Written on 24 December 2026 at 20:53 UTC. No value of a crude day has been read. What has been seen: which hours settled, how many passes they took, which hours were refused and why, and one stream of hour 11 from pass to pass. `br` is lent to another session, so two outside time stamps stand in for the date on the bead.

## What happened
The first program refused the day. Two causes, and they have nothing to do with each other:

1. **Hour 11 went round in a circle of 13 passes.** The hydrotreater of `published_refinery.rs` counted the share of sulfur that it removes in billionths. One billionth of that hour's sulfur is 25 µmol. It takes 75 µmol of hydrogen. A little less returning hydrogen made the bed remove one part less, so 67 µmol more hydrogen left it, and the search never came to a stream that repeats itself exactly. Measured in pass 193: 8 µmol less hydrogen into the bed, 67 more out of it, 25 less hydrogen sulfide.
2. **Hours 16 to 23 were refused by the hydrotreater's law.** It holds for 2.1 to 2.34 volumes of oil per hour and volume of bed. The bed keeps its size, and a growing flow of diesel leaves that range.

Two suspects were named before anything was measured, and both were wrong: the amine absorber's stopping rule and the hydrotreater's own. A step out of circles, built into the network's search, did not free hour 11 and was taken out again.

## What changes
1. **Design 2, the diesel.** Every hour a fifth of a percent **less** diesel is drawn, not more. This keeps the hydrotreater inside its law for the whole day. It is as invented as before. With the old count of billionths, 22 hours of this path settled. Hours 3 and 8 had not after more than 100 s, when all others were done within 76 s.
2. **The count.** The hydrotreater counts its removed share in 10^15 parts instead of 10^9. One part is then far less than a micromole. The bed's equations, its search and its limits stay as they are.
3. **Judgment 6, the older files.** The finer count moves last digits in `plant_state` and `published_refinery` too. The judgment now reads: every number of the older files stays within 1 part in 10^8 of the largest number of its quantity in the file. That covers what RC-33.61 moves in the columns as well. The rows, the names, the units and the sources stay the same to the letter. `crude_tower_state` has no hydrotreater and stays the same to the byte.
4. **One more kind of header line.** `# unknown` names a place and says what nobody prints about it, such as the diameter of both towers. The rule did not list it.

Judgments 1 to 5 stay as they are worded.

## What is added
A test feeds the bed 150 flows of hydrogen, each 20 µmol below the last. What the bed takes may move by at most 12 µmol from one to the next: one micromole of sulfur for each of the four cuts, and three of hydrogen for each of sulfur. With the old count this test has to fail.
