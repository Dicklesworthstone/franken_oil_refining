# What FORL's tail gas unit foretells for units that EPA had tested (RC-68)

Written before `covered.md` was opened. Its SHA-256 is 20e9c7503df3104cd977dfd75ed3cbed4bbbafc87c1180b34ed6dbc4770a7f53, made by a subagent that read the reports.
Read so far by the one who writes this: `inputs.md` alone, and 40 CFR 60.104, whose limit for such a plant is 250 ppm of sulfur dioxide, dry, without oxygen.

Calculated with `scripts/plant/tail_gas_reference.py`, the second calculation of the unit, by `blind.py`. The Rust program has not been compiled yet. If it
disagrees with the second calculation, this forecast is the second calculation's.

What goes in: the acid gas of the hypothetical plant of EPA-450/2-76-016a, table 3-1; beds, condensers and pressures of FORL's plant; solvent for the size of
FORL's plant. No tested plant's solvent, steam or temperature is known.

## Forecast

| | Central case | Over eight cases (solvent 0.7 and 2 times, steam 0.67 and 1 times, 6 K colder and 8 K warmer) |
|---|---|---|
| Sulfur in carbonyl sulfide and carbon disulfide behind the absorber, ppm dry | 1.4 | 1.4 to 1.6 in the six cases seen so far |
| Hydrogen sulfide behind the absorber, ppm dry | 270 | 113 to 5,300 in the same |
| Sulfur dioxide behind the incinerator, ppm dry at 0% oxygen | 235 | 100 to 4,600 in the same |

## Conditions

1. **The bed.** At plant C (SCOT, 14 February 1974), before the incinerator, the sulfur in COS and CS2 is between 0.5 and 4.2 ppm dry, a factor of 3 around 1.4.
   The equilibrium says so whatever the solvent does. A real bed that does not get there leaves more, and then this fails.
2. **The bed again.** The median of plants B, E and F (Beavon, the same kind of bed) lies between 0.5 and 4.2 ppm too.
3. **The solvent.** Hydrogen sulfide at plant C before the incinerator is between 90 and 810 ppm dry, a factor of 3 around 270.
4. **The solvent again.** The median sulfur dioxide of the SCOT plants E to J of EPA-450/3-83-014 is between 78 and 705 ppm dry at 0% oxygen.

If a report gives another basis, the number is converted with what the report prints, and if that cannot be done the condition is not judged.

## What this can and cannot show

- Conditions 3 and 4 are weak. The model's own range is a factor of 45 wide, so a hit says that the central case was a lucky or a sensible choice, not that the
  absorber is right. The law's limit of 250 ppm is as good a guess as FORL's 235, and it was set on tests like these. FORL cannot beat it here.
- Conditions 1 and 2 can fail and say something: they hang on the equilibrium alone.
- Whatever comes out, the unit stays at level 1.
