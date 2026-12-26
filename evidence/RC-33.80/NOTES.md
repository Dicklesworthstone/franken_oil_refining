# RC-33.80: the condensers of two real power plants

**A condenser in service is foretold, new tubes are not.** FORL hits the steam's pressure in the condenser of a Polish 200 MW unit within 0.163 kPa over five loads where 0.2 were allowed, and what the condenser passes for each kelvin within 14.61 in 100 where 15 were. New tubes at Humboldt Bay are missed by 11.40 in 100 with distilled water and by 27.70 with sea water where 10 were allowed, and by 110.73 if the paper's table is taken as printed. By the stamped rule the steam condenser stands at level 2. It stood at 0.
**The refinery's day is untouched.** Its own condenser still has a fixed 0.05 bar.

Recorded on 2026-12-26 (UTC) on a clean clone of commit `84aeb96280b10615907010ef807dc2319dab29be` on x86-64 Linux. That is the commit of RC-33.81, which follows this bead's own and changes no model and no example. The day and the test of the condensers also ran on aarch64 macOS, on the same commit. The whole workspace passed on x86-64 on `9f58202c`, which holds the code of RC-33.80 to .82 together (3,704 tests, 0 failed).

| Criterion | State | Where it is shown |
|---|---|---|
| Judgments 1 to 10 are carried out as written, and a failure is reported as a failure | Met. 1, 2, 3 and 7 fail | `judged.md`; `rule.md` and `forecast.md` with their stamps; `judge_output.txt`; `test_condenser_service.txt`; `service_log.jsonl`; `older_numbers_moved.txt` |
| FORL's temperatures and coefficients for both plants are stamped before any covered temperature or pressure is read | Met | `forecast.md` with its stamps, and the times in `opened.txt` |
| Every number in the library has its source or is called invented or fitted, and every figure used stands in the figures' table with its page | Met | `labels.txt`, `check_figures.txt` |
| The number of rows is gone from `Condenser`, and the documents say what is still missing: dirt over time, air, the steam's speed, and the refinery's own condenser | Met | `crates/forl-flowsheet/src/condenser.rs`; `docs/twin.md`, "The condenser of a real power plant" |

## The judgments

| | Found | Allowed | |
|---|---|---|---|
| 1. New tubes, distilled water, eight coefficients | 11.40 in 100 | 10 | fails |
| 2. New tubes, sea water, eight coefficients | 110.73 in 100 as printed, 27.70 mended | 10 | fails |
| 3. Better than the Heat Exchange Institute's standard, distilled water | 9.78 against 12.18 in 100 | FORL smaller | holds |
| 3. Better than a handbook's 2,750 W/(m²·K), all sixteen | 78.71 against 58.30 in 100 as printed, 21.18 against 23.52 mended | FORL smaller | fails as printed |
| 4. The whole condenser, five loads | 14.61 in 100 | 15 | holds |
| 5. The steam's pressure | 0.163 kPa | 0.2 | holds |
| 6. The law for service against the laboratory's | 14.61 against 49.13 in 100 | FORL smaller | holds |
| 7. Against the formula of the unit's authors | 0.163 against 0.049 kPa | FORL smaller | fails |
| 8. Heat of steam and water | 7.6e-12 | 1e-9 | holds |
| 9. Second calculation: 170 temperatures, 130 coefficients, 40 pressures | 2.6e-03 K, 2.3e-04 and 5.0e-05 | 0.01 K, 2e-3 and 2e-3 | holds |
| 10. Numbers of the refinery's day that moved, 300,288 in all | 0 | 0 | holds |

Judgment 3 asks for both rivals, so it fails as the paper prints its table. Judgment 10 also asks that Almería's posted forecast stays as posted. `test_condenser.txt` finds it again.
The day keeps the digest `cc6596691c6e5a9b8cff8d09018e1adec4ec9fb42e44c6c7b472ec65d1283f40` on x86-64 and on aarch64. `judge_output.txt` is what the stamped judge printed, on the stamped numbers, and `judge_output_mended.txt` the same with the two cells in their right rows. The test judges again with FORL's own code beside it, whose equations for water differ a little from the second calculation's. The two part only in the last digit, such as 11.39 and 11.40.

## The order in which things happened

| UTC, 26 December 2026 | |
|---|---|
| 06:47:22 and 06:47:23 | The rule is stamped by both authorities |
| 06:49:58 and 06:49:59 | The settings are opened: tubes, water's flow and first temperature, the steam's temperature, the condenser's sizes and the unit's loads |
| 07:08:07 | FORL's 340 numbers are stamped |
| 07:08:12 and 07:08:13 | The measured temperatures and pressures are opened |
| 07:08:59 | The stamped program judges |

## What this does not show

- **That FORL's condenser is right in general.** Five loads of one condenser are one witness. Judgments 4 to 7 are four looks at the same miss.
- **That judgment 4 would hold with a better gauge.** The pressures are printed to one decimal of a kPa. If they were all 0.05 kPa lower the miss would be 9.9 in 100, if they were 0.05 higher 19.4.
- **That the factor 0.484 fits any condenser.** It is the mean of four designs that range from 0.42 to 0.56. The designs alone would move the Polish miss from 5.2 to 26.3 in 100.
- **What dirt does over time.** After about forty years in service the tubes at Humboldt Bay would need 14.0 to 84.7·10⁻⁵ m²·K/W of dirt to explain what they pass. FORL has no law for that.
- **Air, the steam's speed and drops instead of a film.** The authors at Humboldt Bay think that new tubes condensed partly in drops.
- **The refinery's own condenser,** which still stands at 0.05 bar whatever the weather is.

## Said openly

- **Humboldt Bay's table has two cells in the wrong rows.** The turning temperature of D2 stands in the row of D3 and the other way round. As printed, the old tube D3 leaves colder than it turned, in steam that is warmer than both. The printed table counts, the mended one is told.
- **One line that the rule names as a setting stayed covered.** Its number repeats an answer, the mean factor of the bundle. FORL did not need it.
- **The order of the places was known to go against FORL.** Words in the report, read before the rule, say that the best place is the one that FORL's law of rows puts last.
- **The conductivity of admiralty brass comes from a maker's sheet.** The page of the Copper Development Association refuses programs.
- **The invented condenser of the trial runs** has the tubes, length, passes and flow of the real one. No answer went into it, but the unit may have been met before.
- **The authors' formula is three times better.** It is set on a known state of this very condenser and returns the largest load to the last digit.
- **The older law still fails in Almería.** With the new factor it would miss by 2.17 K instead of 2.56 there. Those answers were known, so that judges nothing.
