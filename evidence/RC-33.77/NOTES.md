# RC-33.77: fifteen pumps of a real design foretold, and eight more pumps at FORL's towers

**Two of the three judgments on power fail.** FORL misses the listed power of 15 pumps of a crude and vacuum unit by 31.10 in 100 where 15 were allowed, and their sum by −17.37 where 10 were allowed. It is a little nearer than the flat number of the US Department of Energy, which misses by 32.65. So the pumps stay at level 1.

Recorded on 2026-12-26 (UTC) on a clean clone of commit `2f10b7412cc667bfab7d2f1f25cbe95024b13d82` on x86-64 Linux. The day, the test of the 15 pumps and the guard on the examples' mathematics also ran on aarch64 macOS, on the same commit. The whole workspace passed on x86-64 on `fbecae85`, which has the same code (3,631 tests, 0 failed).

| Criterion | State | Where it is shown |
|---|---|---|
| Judgments 1 to 8 are carried out as written, and a failure is reported as a failure | Met. 1 and 3 fail | `judged.md`; `rule.md` and `forecast.md` with their stamps; `test_unit_pumps.txt`; `unit_pumps_log.jsonl`; `older_numbers_moved.txt`; `time.txt` |
| The pairs of streams and FORL's powers for the judge's pumps are stamped before any power of the list is read | Met | `forecast.md` with its stamps, `streams.tsv`, and the times in `opened.txt` |
| Every number in the library has its source or is called invented, and every figure used stands in the figures' table with its page | Met. The library has no new number. The rises in pressure are figures of the judge's streams | `labels.txt`, `check_figures.txt` |
| The documents say what of the unit's electricity is still missing: fans, cooling, desalter, lights | Met | `docs/twin.md`, "Pumps at both towers, and fifteen pumps of a real design" |

## The judgments

| | Found | Allowed | |
|---|---|---|---|
| 1. Pump by pump, root mean square over 15 | 31.10 in 100 | 15 | fails |
| 2. Beside DOE's 70% | 31.10 against 32.65 | FORL smaller | holds |
| 3. The sum | −17.37 in 100, the rival −6.15 | 10 | fails |
| 4. Pumps that could be told from the streams | 15 of 16 | 12 | holds |
| 5. Books, 24 hours, 3,240 balances | 5.9e-16 | 1e-9 | holds |
| 6. Second calculation, the judge's pumps: 30 numbers | 2.8e-12 | 1e-4 | holds |
| 6. Second calculation, the day: 5,952 numbers | 4.6e-05, 0.0e+00 K | 1e-4 | holds |
| 7. Older numbers that moved, 297,288 in all | 48, only the sum of the pumps and what the turbine has left | none beside these | holds |
| 8. Time for the 24 hours | 1.05 times (1.03 and 1.06 in the two turns, processor time 1.08) | 1.10 times | holds |

The day has 299,400 numbers and the digest `615859f6b20347a3585c40e52419616c33f6bf42bb62233c9496d5060235fb83` on x86-64 and on aarch64.

## The order in which things happened

| UTC, 26 December 2026 | |
|---|---|
| 01:21:39 to 01:45 | The document and its drawings are looked at with every digit covered: names of streams, machines and consumers |
| 01:51:10 and 01:51:11 | The rule is stamped by both authorities |
| 01:57 to 01:59:53 | The table of streams and the text on pressures are opened |
| 02:01:09 and 02:01:10 | Pairs of streams and FORL's powers are stamped |
| 02:01:26 | The list of powers is opened |

## What this does not show

- **How a running pump behaves.** The judge is a designer's list. The document calls its consumptions provisional and does not say how they were found. The only meters that have judged FORL's pumps stand in Zambia's waterworks (RC-33.75), and they were missed by 38 in 100.
- **Why FORL is too low for the small pumps.** Below 140 m³/h its power is 32 to 52 in 100 under the list's. No cause was tested.
- **The pressure behind FORL's own pumps.** It is a copy of the design's rises. The crude tower's reflux has no pump of its own there, so FORL borrows the rise of the naphtha from the same place.
- **The rest of the unit's electricity.** Air coolers, the furnaces' fans, desalters, tracing and lights are in the list and not in FORL.

## Said openly

- **Digit counts told something before the forecast.** How many digits each power of the list has was seen while they were covered. The forecast says which two misses were certain by that: the stabilizer's reflux and the unstabilized naphtha.
- **Judgment 2 hangs on one pump.** Without the top pumparound FORL misses by 30.40 and the rival by 29.30. The list contradicts its own table of streams there: the liquid alone takes 154 kW, and the list gives its motor 135. It is scored as printed.
- **The stamped numbers have one digit after the point.** The test scores them so and gets 31.10 and 32.65. The unrounded ones gave 31.09 and 32.66.
- **With the regulation's stricter index of 0,10** the miss is 28.70 in 100 and the sum's −12.41. That was only told, and nothing was changed after the list was read.
- **The drawings of the unit** carry a notice that they are the designer's property. The ministry published them with the permit. Only names and numbers were taken, and no drawing is in this repository.
