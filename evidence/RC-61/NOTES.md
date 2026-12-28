# RC-61: what a barrel of Merey is worth to the refinery, and whether the market pays like that

**Lost, on all three counts.** `lane=synthetic gate_eligible=false`: the prices are real, the refinery is not.

| Judgment of `rule.md` | Found | Verdict |
|---|---|---|
| A. The mean of FORL's discount is within 30 in 100 of the mean gap | 2.521 and −0.376 dollars | FAILS |
| B. Yearly means correlate by 0.70 or more | −0.625 over 39 years | FAILS |
| C. The miss is smaller than that of one number and of one share of the price | 4.719 against 4.016 and 4.981 | FAILS |

- `rule.md` was stamped by DigiCert and FreeTSA on 28 December 2026 at 07:21:27 GMT. It names the SHA-256 of `forecast.tsv`, `forecast61.py` and `hours.txt`.
- The series was opened after that, at 07:21:34 and 07:21:38, by two readers who did not see each other's copy. Both used the same tool within four seconds, so it may have handed both the same stored page. All 480 cells agree: `tests/fixtures/eia_refiner_prices/heavier_crude.tsv`.
- The page's own title, as both readers gave it: "U.S. Landed Costs of Crude with API Gravity 20.0 degrees or less (Dollars per Barrel)". The rule goes by this name and not by the page's code, I000000208.
- **Why the heavier class was the dearer one is not explained.** Nothing here tests a reason.
- `judge61.py FORECAST PRICES HEAVY` applies the rule without FORL, and `judged.txt` is what it printed, with every year.
- The hours come from the command `forl refinery hour --merey N --json`, built from the commit before the sulfur plant (RC-60). `crates/forl-archetype/tests/worth.rs` runs them again with the plant: the forecast of each month comes out again within 0.00005 dollars, and within 0.008 with half as much Merey.
- What the project knew before stands in the rule. A plain download of the page's title was refused by the site ("Access Denied") before the stamp, and nothing was read by it.
- `rule.md` stays as it was stamped. There is no second try with this series.
