# RC-66: which setting of the refinery earns the most at real prices

`lane=synthetic gate_eligible=false`: the prices are real, the refinery is not.

| Acceptance criterion | Shown by |
|---|---|
| A calculation by hand gives the same dollars and the same winner, and equal prices rank the settings by barrels alone | `test_worth.txt` |
| A second calculation from the hour's rows and the survey's file finds the same dollars within 1e-9 and the same winners | `test_worth.txt` |
| A setting that a law of the plant refuses is named with its code, the others are ranked, and a refusal of all or of the usual one sets the exit code | `test_forl.txt`, and `calls.txt` with a fifth and with all of the crude being Merey |
| The answer says what is not in it | `calls.txt` |

- `calls.txt` is the installed command (`cargo install --locked --path crates/forl-cli --features refinery`), called as anybody would call it, with every exit code.
- **The winner is not advice.** Setting H draws the most kerosene, and nothing here looks at the kerosene's quality. Three rules for its freezing point were tried and lost (RC-36), so FORL cannot say whether H's kerosene may go into an aeroplane. The command says that it does not look.
- The settings are the eight that FORL has tried, and no search for a better one was made between or beyond them.
- Knowing a month's prices beforehand is not a plan: the count of months tells what would have been best in hindsight.
