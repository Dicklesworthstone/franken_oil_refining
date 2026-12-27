# Does FORL's refinery earn when real refiners earned?

Written on 27 December 2026, before the judge's numbers were opened.

## The judge

Figure 6 of "Performance Profiles of Major Energy Producers 2009" (U.S. Energy Information Administration, February 2011, page 16 of the PDF
`https://www.eia.gov/finance/performanceprofiles/pdf/020609.pdf`): the line "Gross Margin", dollars of 2009 a barrel of petroleum product sold, for the
U.S. refining and marketing of the companies of the agency's Financial Reporting System. The years 1983 to 2009, 27 of them. The line is read out of the PDF's own
vector drawing. The report's table 14 prints the values of 2008 and 2009: the reading must meet both within 0.25 dollars, or it is not used.

Gross margin, by the agency's definition, is what the products bring less what the raw materials cost. It holds what the companies earn by selling at
their own pumps, which FORL's refinery does not have. So the levels may differ, and the judgment is on how the margin moves from year to year.

## What is judged

`forecast.tsv`, SHA-256 in the last section, made by `forecast.py` from three things only:

- FORL's kept hour at the usual setting 1000/1000/1000 (tons of every product out of 637.5 t of Leona crude), which was settled without any price;
- EIA's monthly prices: landed cost of imported crude of 20.1 to 25.0 degrees API (Leona has 24), and refiners' prices for resale of propane, gasoline,
  jet fuel, No. 2 fuel oil and residual fuel oil above 1% sulfur;
- tons a barrel from table MM-1 of 40 CFR part 98, and the GDP deflator of the Bureau of Economic Analysis.

Coker naphtha counts as gasoline by the barrel, coke counts nothing, bought natural gas is not counted. A month in which any price is withheld is left out
for both sides (January 2003, January to March 2005).

**The rival** is the 3-2-1 crack spread, which the trade itself uses for a refiner's margin: two barrels of gasoline and one of No. 2 diesel less three of
crude at the refiners' average cost, out of the same tables, the same months and the same deflator.

## The judgment

Over the 27 years:

- **A.** The correlation of FORL's margin with the judge is higher than the rival's.
- **B.** With one constant added to each side's margin, the one that fits it best, FORL's root mean square miss is smaller than the rival's.
- **C.** The same miss is also smaller than the spread (root mean square about the mean) of the judge itself, so FORL says more than "every year like the average".

FORL passes when A, B and C all hold. Otherwise it has failed, and that is what will be written. Nothing in the two columns is changed afterwards. Also
reported, without any weight: how often each side has the direction of the change from one year to the next right.

## What the author knew

The author had seen both columns of `forecast.tsv` and none of the judge's numbers. While looking for the judge, the captions and the empty form of tables 13
and 14 were read with every number masked, and one sentence that says that the net margin of 2009 was negative, for the only time in the survey, and that the price
of products fell by almost 41 dollars a barrel in that year. That 2004 to 2007 were good years for refiners is common knowledge.

## The files

SHA-256 of `forecast.tsv`: 6efca7d5d59780ab5136c055a98d2425b955a15e291c9091252fc7e7e3ff303e
SHA-256 of `forecast.py`: 3a6826deab9cb419d761c222e01bedb8a9a20d7e6b0389c5d1c8c55b877e6068
