# What the measurement says about the rule (26 December 2026, 00:46 EST)

Measured with throwaway programs a3e71913 (`active`) and 3b04c239 (`heat`) on x86-64: 64 and 72 hours of the refinery. The files are `active.tsv` and `heat.tsv`.
`judge.py` works out the money.

| Question | Answer |
|---|---|
| 1. Does the limit bite? | Yes. At the usual setting the diesel has 1,861 ppm. Below about 94% of the usual activity it passes 2,000 ppm, at 75% it has 2,520 |
| 2. Is there a way out at 75%? | Yes, 9 K hotter: 1,935 ppm at the usual flows, 1,933 at 1200/950/1000. The three flows alone make up for a few percent only |
| 3. Does knowing pay 280 USD/h? | Yes, 10,500 USD/h over the three activities. The best fixed choice of somebody who knows nothing loses as much, so it is no question of being careful |
| 4. Is there a sourced cost of heat? | Yes. 52 t (Bandar Abbas) at 11.3 USD/lb of 2020 for NiMo on alumina (PNNL-33622, table 4) is 1.30 M USD a charge. The 2011 diesel unit used 1.1 F of its 30 F a month, and 5.6 F while it ran 14 F more severely |

**So it is built.** What was not foreseen: a strong catalyst is no gift. It takes up so much hydrogen that less than 156 Nm3 of gas pass over each m3 of oil, and
there the plant's runs end. At 135% the usual flows run only below about -2 K. Every catalyst has its own window of temperatures, about 9 K wide.

**What it rests on.** The upper edge of the window is the end of what was tried at Bandar Abbas, not a law of nature. Where it lies decides part of the 10,500
USD/h: the 135% catalyst costs a wrong guess 2,162 USD/h, the 75% catalyst 29,389. The step from 1.1 to 5.6 F a month by 14 F is one unit's, and reading it as a
law of temperature (a factor of 1.23 for each K) is my own step. The prices are invented.
