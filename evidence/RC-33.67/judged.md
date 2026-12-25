log:study
# RC-33.67, judged

Rule stamped at 02:48:42 UTC (DigiCert) and 02:48:43 (FreeTSA) on 25 December 2026, the forecast at 02:55:22 and 02:55:23. The plant's temperatures and products were opened at 02:55:55. All of it ran on commit `e20f85c8123773353d3dd0c7efede2425a8f13e7`.

| Judgment | FORL | Allowed or rival | |
|---|---|---|---|
| 1. Eight temperatures, root mean square | 24.03 K | 5 | **FAILS**, every one too warm |
| 2. Rival without a column | 24.03 K | 14.15 | **FAILS**, the rival is nearer |
| 3. Four products, root mean square | 1.50 t/h | 3.074, and the sharp cut's 1.92 | HOLDS |
| 4. The older column's numbers on its four judged columns | 5.0e-9 K, 5.0e-11 in shares | 1e-6 K, 1e-8 | HOLDS |
| 5. Second calculation without FORL's code | 4.6e-7 K, 6.4e-7 of a flow | 0.01 K, 1e-4 | HOLDS |
| 6. Books: substances over the plant, heat over each tower | 9.4e-10 of the feeds, 5.2e-10 of the heat | 1e-8, 1e-9 | HOLDS |

**Level 1**, as the rule says when 1 or 2 fails. Judgment 4 holds, so the new solver takes the older one's place.

| | Plant | Forecast | Rival | Miss |
|---|---|---|---|---|
| Absorber, top | 33.7 | 43.30 | 40.00 | +9.60 |
| Absorber, bottom | 45.6 | 48.61 | 40.00 | +3.01 |
| Reabsorber, top | 38.4 | 45.99 | 35.00 | +7.59 |
| Reabsorber, bottom | 43.3 | 51.75 | 40.00 | +8.45 |
| Desorber, top | 44.3 | 50.29 | 40.00 | +5.99 |
| Desorber, bottom | 56.3 | 119.53 | 91.67 | +63.23 |
| Stabilizer, top | 47.5 | 62.23 | 61.08 | +14.73 |
| Stabilizer, bottom | 187.4 | 199.09 | 194.77 | +11.69 |
| Dry gas | 19.128 | 20.39 | 19.65 | +1.26 |
| LPG | 49.395 | 47.84 | 47.48 | −1.55 |
| Gasoline | 65.136 | 65.06 | 68.43 | −0.08 |
| Oil from the reabsorber | 18.154 | 20.39 | 18.12 | +2.23 |

Temperatures in °C and K, products in t/h. The plant's values are industrial by the authors' word: the paper names no instrument, day or error.

## Known before
Table 1, the analysis of the compressed gas, was readable on a small picture of its page before the rule was stamped. The rule says so. It is an input. No temperature or product of the plant was seen.

## Told, not judged
- **The authors' own simulation** misses the plant by 1.37 K and 1.05 t/h. FORL differs from that simulation by 24.53 K and 0.94 t/h.
- **Without the desorber's bottom** FORL misses by 9.41 K and the rival by 7.08.
- **The plant's own flows** lack 1.864 t/h, which the paper prints as its loss.
- **What each open choice would change:**

| Choice | Temperatures, K | Products, t/h |
|---|---|---|
| as foretold | 24.0 | 1.50 |
| a drum of 35 °C instead of 40 | 23.4 | 1.50 |
| a drum of 45 °C | 24.7 | 1.50 |
| no side coolers | 26.1 | 1.49 |
| the printed pressures above the air's | 25.4 | 1.47 |
| Table 2's light oil, 79.974 t/h | 23.7 | 32.92 |
| boiling curves by weight | 24.0 | 1.50 |
| cuts of 6 K instead of 12 | 24.0 | 1.50 |
| critical data of Riazi and Daubert | 24.3 | 1.51 |
| coefficients between hydrocarbons too | 24.1 | 1.50 |

- **Found by FORL, and printed nowhere for the plant:** 102.2 t/h of gasoline go round, the reflux is 1.43 times the LPG, the reboilers give 12.3 and 20.9 MW, the condenser takes 10.9.

## Seen after the answers; changes no verdict
1. **The paper prints the desorber's bottom twice.** Table 4 has 56.3 °C, called industrial. Table A1, the authors' simulation, has the same liquid at 120.49 °C. FORL says 119.5. To boil at 56.3 °C, FORL's liquid would have to hold 20.5 mol% of ethane and ethylene, where Table 3 allows 0.7 of these and lighter gases.
2. **That is no evidence for FORL.** Table A1 comes from a simulation with the same equation of state. The verdict stays, and it would fail without that temperature too.
3. **All eight misses have the same sign.** A drum of 35 °C instead of 40 brings the miss down by 0.6 K only. Why the plant runs cooler is open.

## Corrections
1. **Cuts of 6 K** give 71 substances in the reabsorber. FrankenSim's equation takes 64, so FORL refuses them there with 106. That column of the table is the second calculation's.
2. **The rule promised a refusal with 110** for a column that is asked for more than its feeds hold. A condenser that is told to leave more vapor than comes in gets it. A light column that is told to draw more than its feed gets 106 (`NothingLeft`), as it has since RC-33.42.
