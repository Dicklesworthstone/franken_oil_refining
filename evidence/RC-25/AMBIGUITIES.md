# Places where the preregistered words allow two readings

Every program choice below was made from the words. The numbers for the other readings were computed afterwards.
Losses are CRPS in the unit of the series (percent, or thousand barrels), to six decimals.

## The program's own numbers (for comparison)

| question | forecast | SeasonalNaive | Persistence | forecast - SeasonalNaive |
|---|---|---|---|---|
| F1-PADD1-utilization | 2.389333 | 2.724167 | 1.300095 | -0.334833 |
| F1-PADD2-utilization | 2.694708 | 1.298083 | 1.133417 | 1.396625 |
| F1-PADD3-utilization | 0.984042 | 1.121167 | 0.620833 | -0.137125 |
| F1-PADD4-utilization | 2.391750 | 1.996417 | 1.605917 | 0.395333 |
| F1-PADD5-utilization | 8.482333 | 1.940917 | 4.631219 | 6.541417 |
| F2-PADD2-crude-stocks | 3048.105348 | 3800.125374 | 2001.344713 | -752.020026 |
| F2-PADD2-distillate-stocks | 573.783557 | 904.578530 | 2485.572500 | -330.794974 |
| F2-PADD2-gasoline-stocks | 657.519505 | 909.515891 | 2286.507158 | -251.996386 |
| F2-PADD3-crude-stocks | 9305.614626 | 3641.592810 | 6038.405605 | 5664.021816 |
| F2-PADD3-distillate-stocks | 764.044665 | 1251.734654 | 567.031462 | -487.689989 |
| F2-PADD3-gasoline-stocks | 1906.436252 | 1077.609618 | 1461.255526 | 828.826634 |

## 1. Point masses and outcomes beyond the grid

Words: "no extrapolation: probability 0.05 at or below q05 and 0.05 at or above q95, as point masses at q05 and q95".

Program: the two masses are part of the distribution. F is 0 below q05 and 1 from q95 on. The integral runs over every x,
so an outcome beyond the grid pays for its distance. Reason: the words say where the probability is. A CRPS of a
distribution integrates over all x. "No extrapolation" speaks of the distribution, not of the integral.

Reading B: "no extrapolation" also stops the integral at q05 and q95. Only two numbers change (the PADD 5 utilization
forecast, 85.8 below q05 = 87.5, and PADD 2 distillate Persistence, 26756 above q95 = 26660). This is not a proper score.

| question | forecast | SeasonalNaive | Persistence | forecast - SeasonalNaive |
|---|---|---|---|---|
| F1-PADD5-utilization | 6.782333 | 1.940917 | 4.631219 | 4.841417 |
| F2-PADD2-distillate-stocks | 573.783557 | 904.578530 | 2389.572500 | -330.794974 |

Reading C: the outer 0.05 masses are dropped and the levels rescaled to 0..1. The words "as point masses" forbid it.

| question | forecast | SeasonalNaive | Persistence | forecast - SeasonalNaive |
|---|---|---|---|---|
| F1-PADD1-utilization | 2.077572 | 2.377490 | 1.098707 | -0.299918 |
| F1-PADD2-utilization | 2.645859 | 1.163374 | 0.986440 | 1.482485 |
| F1-PADD3-utilization | 0.867876 | 0.987860 | 0.522428 | -0.119985 |
| F1-PADD4-utilization | 2.142284 | 1.799897 | 1.425206 | 0.342387 |
| F1-PADD5-utilization | 8.941152 | 1.826132 | 4.916190 | 7.115021 |
| F2-PADD2-crude-stocks | 3092.393288 | 3563.000827 | 2027.695155 | -470.607539 |
| F2-PADD2-distillate-stocks | 528.100042 | 811.404025 | 2639.435185 | -283.303983 |
| F2-PADD2-gasoline-stocks | 603.402124 | 808.875475 | 2393.413715 | -205.473351 |
| F2-PADD3-crude-stocks | 9753.993721 | 3139.419275 | 6266.836475 | 6614.574446 |
| F2-PADD3-distillate-stocks | 670.230080 | 1117.384492 | 500.600493 | -447.154412 |
| F2-PADD3-gasoline-stocks | 1884.818263 | 950.222209 | 1442.578774 | 934.596054 |

## 2. `support`: "[0, inf)"

Program: the score integrates over the real line. All registered quantiles and all outcomes are non-negative, so the
integrand is zero below 0. Truncating at 0, or renormalising to the support, gives the same number for all eleven.
The program refuses a negative quantile or outcome. The support has no effect on these scores.

## 3. `interpolation`: "piecewise linear between adjacent registered quantiles"

Program: the quantile function is linear between levels. That is the same as a linear CDF between the points
(q_k, level_k). The two wordings give one distribution. Equal neighbouring quantiles would be a jump. None of the
grids of the eleven questions has a tie. No second number.

"At or below q05" could suggest mass spread below q05. "As point masses at q05" rules that out. No second number.

## 4. `rule` CRPS and `weights` "uniform"

Program: CRPS of the completion, unweighted in x. Reason: the rule says CRPS and `score_name` says "CRPS of the
registered quantile completion". "uniform" reads as a uniform weight over x.

Other reading: "uniform" means equal weights 1/19 on the 19 quantile scores (plan section 10.5 calls that the weighted
quantile score, WQS, and keeps the name CRPS away from it).

| question | forecast | SeasonalNaive | Persistence | forecast - SeasonalNaive |
|---|---|---|---|---|
| F1-PADD1-utilization | 2.484211 | 2.847895 | 1.356842 | -0.363684 |
| F1-PADD2-utilization | 2.826842 | 1.359474 | 1.184211 | 1.467368 |
| F1-PADD3-utilization | 1.027368 | 1.175263 | 0.646842 | -0.147895 |
| F1-PADD4-utilization | 2.498421 | 2.086316 | 1.668947 | 0.412105 |
| F1-PADD5-utilization | 8.823158 | 2.033158 | 4.871579 | 6.790000 |
| F2-PADD2-crude-stocks | 3206.657895 | 3970.594737 | 2111.152632 | -763.936842 |
| F2-PADD2-distillate-stocks | 600.421053 | 947.305263 | 2605.573684 | -346.884211 |
| F2-PADD2-gasoline-stocks | 686.226316 | 950.031579 | 2401.284211 | -263.805263 |
| F2-PADD3-crude-stocks | 9766.642105 | 3795.289474 | 6353.500000 | 5971.352632 |
| F2-PADD3-distillate-stocks | 795.521053 | 1308.605263 | 593.310526 | -513.084211 |
| F2-PADD3-gasoline-stocks | 2006.200000 | 1123.542105 | 1535.268421 | 882.657895 |

## 5. Which row of the CSV answers a series

Program: Frequency "Weekly", Date 2026-12-11, Release_Date 2026-12-16. Reason: the series ends in ".W", the question
says "Weekly", and the horizon is one report week.

Other reading: the "4-Week" row (a four-week average). The words speak against it.

| question | forecast | SeasonalNaive | Persistence | forecast - SeasonalNaive |
|---|---|---|---|---|
| F1-PADD1-utilization | 2.359333 | 2.781595 | 1.394381 | -0.422262 |
| F1-PADD2-utilization | 2.979083 | 1.426208 | 1.135042 | 1.552875 |
| F1-PADD3-utilization | 0.928417 | 1.201792 | 0.645417 | -0.273375 |
| F1-PADD4-utilization | 2.137250 | 1.701871 | 1.461371 | 0.435379 |
| F1-PADD5-utilization | 4.737533 | 4.276750 | 1.591000 | 0.460783 |
| F2-PADD2-crude-stocks | 1991.547700 | 4750.611960 | 1052.748213 | -2759.064260 |
| F2-PADD2-distillate-stocks | 682.570341 | 844.760291 | 1062.197632 | -162.189950 |
| F2-PADD2-gasoline-stocks | 1377.046245 | 818.927288 | 1262.153288 | 558.118957 |
| F2-PADD3-crude-stocks | 6507.164529 | 3465.171085 | 3392.810242 | 3041.993444 |
| F2-PADD3-distillate-stocks | 744.762882 | 1544.666889 | 541.672476 | -799.904007 |
| F2-PADD3-gasoline-stocks | 3038.174051 | 1269.811077 | 839.105928 | 1768.362974 |

"Change from Prior Week" rows are changes, not levels. They are not a reading.

## 6. Does "first release" hold for a capture made six days later

The release was 2026-12-16 15:30 UTC. The capture is 2026-12-22 12:31 UTC. The bundle records the publisher's
Last-Modified of 2026-12-16 14:39:18 GMT and a status "UnmodifiedSinceRelease". The next release was not yet out.

Program: accepts the capture. Reason: "first release" names the edition, not the moment of capture.
Limit: the evidence is the publisher's own header. Nothing independent shows that the bytes of 12-22 are those of 12-16.

Other reading: only bytes captured at release time count. Then all eleven questions are pending and there is no score.

A later vintage differs in one series. The release of 2026-12-23 (weekly value minus change from prior week) implies
26755 for PADD 2 distillate on 12-11, against 26756 in the first release. The other ten imply the same value. The
registrations name FirstRelease, so the program uses 26756. A later-vintage reading would change that one question.

## 7. Rounding of published values

Program: the outcome is the published decimal, exactly as written ("93.8", "104030.0"). Reason: the words name the
release, and the release is what resolves. Percent values carry one decimal and stocks are whole thousand barrels,
which agrees with `decimals` (1 and 0) in questions.json.

Other reading: the publisher's rounding stands for an interval (93.75 to 93.85) of an unrounded truth. No words support
it and no unrounded value is published. No second number.

## 8. Which baseline is primary

Program: SeasonalNaive. The preregistration names it for F1 and F2 in the Forecast lead class. Every forecast and every
baseline registration of the eleven agrees. The program fails (exit 8) if they disagree.

Other reading: "seasonal-naive where §10.3 lists it" could be read per question as "the stronger baseline listed".
The words do not say that. The Persistence losses are in the table at the top, and the program prints them.

F3: Persistence, and there is no second reading. The preregistration names it for both lead classes and
`baselines_listed` holds Persistence only. All three forecasts say `baseline.kind` and `baseline.primary`
"Persistence" and list that one registration. All three baseline registrations say kind Persistence, primary true.
questions.json says the same. The forecaster is a seasonal random walk; that is the forecast's model, not a baseline.

## 9. Relative skill: when it is undefined, and of what the family figure is

The program prints null where the baseline loss is 0, because the ratio does not exist there. Plan section 10.5 says "only when S_baseline exceeds the segment's declared
minimum denominator". No minimum is declared in the registrations or the preregistration. The program uses 0.
No baseline loss is 0 or near it.

The family line gives 1 - mean(S) / mean(S_baseline), as section 10.5 writes it: F1 -0.865723, F2 -0.403132.
The mean of the per-question skills is another number: F1 -0.879798, F2 -0.182374.

The rules do not say how questions are combined. Neither the preregistration nor the registrations name a weight,
a pooling unit or a family figure. A family mean, and a skill made from means, is a description only. It is not a
registered result. The F2 mean shows why: it adds crude, gasoline and distillate stocks, all in thousand barrels, and
crude dominates it.

## 10. Which time is the cutoff

Program: `release_due` of the registration (for F1 and F2, the publisher's schedule). The token time plus the 60 s
accuracy bound of format.json must be before it.

Other reading: `segment.cutoff_pinned_utc`. Then all 90 tokens are late, because each was made a few seconds or minutes
after that instant. The word "pinned" and the field `frozen_utc` in questions.json show that it is the time at which
the cutoff was fixed, not the cutoff. For F3 and F6 (`cutoff_source` "declared") `release_due` lies after the end of
the target period. The F3 `cutoff_note` in questions.json adds that the first availability binds if it is earlier.
Neither point affects these tokens, which are older than the period.

## 11. What the commands do not cover

The captures in wpsr_releases.jsonl are not in the hash chain and carry no time stamp that these commands read.
Someone who changes the CSV, renames it to its new digest, rewrites the bundle and then the line in
wpsr_releases.jsonl would pass `score`. The same holds for the CER lines of inputs.jsonl: a line removed, added or
redated changes which file is "first". These lines are protected by the public git history alone.

The `forged_ledger` case of `tamper` changes one forecast after the fact and then makes all ids, digests, links and
file names again. `chain` and `score` pass on that copy. Only the time stamps notice. So a passing `chain` shows that
the ledger agrees with itself, not that it is the ledger that was registered. That needs `stamps`.

`chain` also cannot see entries cut from the end of ledger.jsonl together with their files.

## 12. F3 (CER, week ending 2026-12-15): decided before the outcome was captured

No capture held the week when these points were decided (2026-12-30). The newest captured file ends at 2026-11-17.
No second score can be computed yet.

Words of the registrations: "crude-runs-weekly.csv: the first update that contains the week ending 2026-12-15",
vintage rule FirstRelease, series "CER crude-runs-weekly.csv; Region=...; Percent Of Capacity".

**Which file.** The first capture of the registered URL, in the order of `utc`, whose file (checked by digest) has a
row for the week and the region. CSV dates are month/day/year. Region names must be equal to the letter: "Ontario",
"Quebec & Eastern Canada", "Western Canada", which is how the files write them. A file that has no row at all under
the region's name is an error (exit 8), so that a renamed region does not look like a week that is still to come.
Limit: we see captures, not updates. An update that nobody captured, and that was revised before the next capture,
cannot be told apart. The words say "update"; a capture is the only evidence of one.

**A file with the week for other regions only.** For this region the search goes on. Each question is about one
region. Other reading: that file is the first update with the week, and this region has no value.

**The row is there, its percent is empty.** The question is reported `unresolved`, with no number, and leaves the
family mean. Reason: the words choose the update by the week it contains, not by the number. That update is the
first release, and it has no value. A number from a later file would be a later vintage, which FirstRelease excludes.
Other reading: an update "contains the week" only when it has the number; then the first later file with a percent
resolves the question. The first scorer (`cer_runs.py`) reads it this second way. It is the one case in which the two would part,
and it was written down here before the week was published.

**Two rows for the week and region.** Exit 8, also when the two numbers are equal. The words name one value and no
rule to pick one. A person has to look. Other reading: equal numbers are one value.

**First file with the week captured after `release_due` (2027-01-04T05:00Z).** It resolves the question. Reason: the
release words name the first update that contains the week and set no last day. `release_due` is the cutoff for
registrations. `release_date` 2027-01-04 repeats it; the publisher has no schedule (`cutoff_note`). Other reading:
`release_date` is when the outcome is due, and a later file leaves the question void.

**The week in a file captured before the week was over** (before `horizon.end`, 2026-12-16T05:00Z). Exit 8. It is not
an outcome.

**Rounding. This one can change the score.** The CER file writes the percent with three decimals. questions.json says
`decimals`: 1 for F3, and the registered quantiles have one decimal. The registration itself does not say `decimals`.
Program: the outcome is the published number as written, not rounded. Reason: the registration names the column, and
no words say that the outcome is rounded. `decimals` has no stated meaning. Other reading: round the outcome to one
decimal before scoring. The two readings give different losses unless the third published decimals are zero.
The first scorer does not round either.
