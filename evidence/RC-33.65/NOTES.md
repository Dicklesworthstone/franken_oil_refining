# RC-33.65: refusals that lost their code on the way up, and a severity card with two amounts for one hydrogen

**A cracker asked to burn outside its card's box now refuses with 106. A flash, a search for a temperature and a network's unit give one code for each of 19 errors. The reformer's severity card reports the hydrogen that it makes.** No code, subcase or raiser was added to the registry.

Recorded on 2026-12-25 (UTC) on x86-64 Linux, on a clean clone of commit `656c178808a33ba256c2d48c4e4a0e6674d639ec`. The whole workspace passed on the same host on the same commit (3,378 tests, 0 failed). Nothing of this bead ran on aarch64: the build host for it had no space left.

| Criterion | State | Where it is shown |
|---|---|---|
| A regenerator outside its CO/CO2 or O2 range refuses with 106 and `forl-unitops` as raiser; a ratio that is no number has no code | Met, at seven points outside and three that are no numbers | `cracker_coke_and_limits.txt` |
| Each of 19 errors that a flash can meet gives the same code from the flash, from the search for a temperature and from the network's unit | Met | `test_refusal_codes.txt` |
| `ReactionError::NegativeInventory` and `AttributedReactionError::NegativeInventory` give the same code and subcase | Met: 105, `extent_drives_species_negative` | `test_refusal_codes.txt`, `bd_057_reactions.txt` |
| The severity card's cubic feet of hydrogen are the hydrogen that it makes, within 1 part in 10^4, at 81 points of octane, pressure and feed | Met | `reformer_units_and_yield.txt` |
| With the old line put back in the search for a temperature, the new test fails | Met | `planted.txt` |
| No code, subcase or raiser is added to `registries/refusals.toml`, and `xtask lint refusals` passes | Met: the commit does not touch that file | the commit's list of files, `lint_refusals.txt` |

## What has to be told

- **Someone else found it.** The session that builds the website read the unit models on 24 December 2026 and named these places. They were read again in the code before anything was changed.
- **The severity card's reported hydrogen changed.** At the ordinary point of `bd_115_reformer.rs` it was 1,281 cubic feet per barrel by the old formula and is 1,144 now. Nothing else in the workspace reads it. The card's amounts of material are what they were, but its share of liquid by mass moves with the reported share of hydrogen.
- **All coefficients of that card are still invented.** One formula of the two is gone, and with it 11 of the 88 invented numbers in the unit models. Which of the two was nearer to a real reformer was not looked at.
- **A place left open.** In 15 crates 79 variants wrap an error with a code in a type that gives none itself. They hand out the wrapped error, so nothing is hidden, but the caller must look inside. The planner's `ScenarioError` gives a code for one variant and none for a wrapped model error; it belongs to the website session, which was told.

## What this does not show

- That each code is the right one for its event. The registry decides that, and three entries of it wait for the owner (E-WK0-01 to E-WK0-03).
- That every caller acts on the codes.
