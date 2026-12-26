# RC-33.82, forecast for the condenser at Qinshan and for unit 8

Made on 26 December 2026 with the settings that the stamped rule names (sha256 of the rule 8fee3958ae8bb5e2bc7231b9330048399c7841e585802a700240bae897b71cb0). None of the tests' coefficients, cleanlinesses and pressures has been read, and no temperature of the steam in unit 8.
The numbers stand in `qinshan/forecast.tsv` (sha256 ac81f6290f5f833abc2021706a038cd71da6c092dbd7b71c1e86024e3cd8b483). `forecast83b.py` (sha256 fd010fb060575a5cefee2c81d9b6bd5a2c9a38617c8ce64b1b9001ad4a984cf9) made them. `judge83.py` judges them, as the rule has it.

## Changed since the rule, before any answer was read
- Unit 8's area, length, flow and speed lead with two passes to a tube 32.13 mm wide. The rule allows 19 to 32 mm, and no number of passes leads there. The limit was drawn too tight by 0.13 mm. The two passes are taken. Unit 8 judges nothing.
- The program also works out what the covered digits of the answers already say. That should have been done before the rule was stamped.

## The settings agree with each other
- Heat over flow, 4.07 MJ/(m³·K) and rise: 1.0025 in the design, 1.0089 and 1.0030 in the tests. All are within 5 in 100 of 1.
- The paper's equations, with its cleanliness of 0.85, give 2880.7 W/(m²·K) at the design, where the paper prints 2880.
- The design leads to 54710 m² and to 40205 tubes side by side.
- At the design 15 in 100 of the coefficient are worth +0.392 kPa if it is too low and -0.266 if it is too high. So 0.2 kPa is a tighter limit than 15 in 100.

## What is foretold
Coefficients in W/(m²·K), pressures in kPa.

| | design | | first test | | second test | |
|---|---|---|---|---|---|---|
| | coefficient | pressure | coefficient | pressure | coefficient | pressure |
| **FORL** | 2974 | 4.834 | 2986 | 4.789 | 2866 | 3.928 |
| the design kept | 2880 | 4.900 | 2880 | 4.864 | 2880 | 3.919 |
| the better informed guess | 2880 | 4.900 | 2916 | 4.838 | 2734 | 4.015 |
| FORL with the laboratory factor | 3818 | 4.417 | 3844 | 4.366 | 3678 | 3.561 |
| FORL with titanium of 16.4 W/(m·K) | 2886 | 4.895 | 2899 | 4.851 | 2785 | 3.980 |
| FORL set to be right at the design | 2880 | 4.900 | 2892 | 4.856 | 2776 | 3.986 |

FORL knows nothing of this condenser but its tubes, and passes +3.2 in 100 of the design's coefficient. The factor that would be right there is 0.4626. FORL's own from twelve American condensers is 0.4839.
Unit 8: on every day FORL's steam stands 1.6 to 3.2 K above the leaving water, 2.6 K on the mean.

## What the covered digits say already
- The first test's coefficient lies 10.0 to 99.9 below the design's, so between 2780 and 2870. FORL's is then 4.1 to 7.4 in 100 too high.
- In the second the ratio of the cleanliness has two digits before the point, a loss of at least 10 in 100. So its coefficient is at most 2460, and FORL's is at least 16.5 in 100 too high.
- The next two hold if the paper's pressures follow from its coefficients. **Judgment 3 is then lost.** The better informed guess lies nearer than FORL in both tests, whatever the coefficients are, and the condenser cannot reach level 3 here.
- **Judgment 2 is then lost as well.** FORL's pressure is then at least 0.083 kPa too low in the first test and 0.307 in the second, 0.225 as a root mean square, where 0.2 is allowed.
- **Judgment 1 is open.** It holds only if the second test's coefficient is at least 2372 to 2391, depending on the first. So it lies on a narrow edge, and I expect it to fail.
