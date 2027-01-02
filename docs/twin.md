# The refinery twin: what is real, what is not, and what comes next

This is the only document that describes FORL's refinery as a twin of real plants. It covers the process units. The 3D
scene and the sulfur complex on the website belong to the website and are described in [`web/TWIN.md`](../web/TWIN.md). Where this file and an older
text disagree, this file is right; section 7 lists what it replaces.

Last changed: 2026-12-23.

## 1. The goal

A refinery model whose numbers come from published physics and public plant records, that says how wrong it is, and that a
3D scene can show without inventing anything. A reader should be able to follow any number back to a page in a paper, a
law of physics, or an openly stated assumption.

## 2. Five levels

A unit has the highest level for which every lower one also holds.

| Level | Name | Test |
|---|---|---|
| 0 | Invented | The constants were chosen to look right |
| 1 | Published | Every constant is traced to a page of a paper or table, and a script finds it there |
| 2 | Reproduced | The model returns the source's own results, or the results of an independent solver |
| 3 | Predicts | It predicts operating points of a real plant that were not used to set it, and comes nearer to them than the simplest guess that knows as much. The error is stated |
| 4 | Moves | Its response over time agrees with a record from a real plant |

The simplest guess is often a copy: "like the run it was set on". Level 3 has asked for that since an outside check of 2026-12-23 (RC-33.11,
`evidence/RC-33.11`). Before that, some units had been held against a copy and the cracker's riser had not. It lost its level 3 by it.

Four rules go with the levels:

- **Fitted and checked stay apart.** A plant that set a constant cannot also be the proof.
- **The kind of each figure is recorded.** Plant papers mix measured, design and simulated numbers. Only measured ones score
  a model.
- **Outside its range a model refuses.** It does not extrapolate quietly.
- **A check must be able to fail.** A NaN is the quietest fault. Every comparison with one is false, so 48 of the scripts that calculate the
  twin's numbers a second time once took it for no gap at all. `scripts/plant/check_planted.py` puts one in the first and the last
  number of every script's own table, and all of them refuse it (RC-33.76). It proves that a check can fail, not that it looks at everything.

A day of the refinery has the same digest on x86-64 Linux and on aarch64 macOS (RC-33.76). Before, 27 of its 297,288 numbers differed in the last
digit, because examples and the test files they share took powers, logarithms and cube roots from the platform's own library.
`crates/forl-flowsheet/tests/example_math.rs` keeps such calls out.

## 3. Where each unit stands

`registries/unit_cards.toml` says for every unit of FORL's refinery which model runs there, on which of these plants and papers it rests, and what it assumes. A receipt of the
unit names that row (BD-111).

| Unit | Level | Evidence | Next step |
|---|---|---|---|
| Delayed coker | 2 | The University of Tulsa correlation of 2002. It returns its authors' predictions within 0.1 wt% and misses their three refineries by 1.1 to 1.4 wt% on average. Those refineries set its industrial factors. For one of them the report prints a drum pressure of 35 to 50 psig, and 40 was picked because it returns the authors' result. A fourth refinery ran at a higher pressure than the correlation covers and is left out. Two residues in another pilot plant, foretold, come out within 2.5 wt% of the feed where 3 were allowed. A textbook's rule misses by 3.8, but a copy of the authors' nearest refinery by 1.8, so this is no level 3 | A term for recycle, and more cokers |
| Delayed coker, its sulfur | 1 | The average of eight residues in the pilot coker of the same university: 31 / 39 / 31 in 100 of the sulfur in coke, liquid and gas. They scatter about it by 10 / 6 / 6, so a unit shows a range. No law foretells one residue. A line in the carbon residue missed four new ones by 13.7 where 5 were allowed, and the lines of 2002, which FORL had before, miss six by 12.2 (RC-33.56) | Something measured on the feed that orders the residues, such as the kinds of its sulfur |
| Delayed coker in the network | 1 | The yields and the average sulfur above, with the coke and the gas that the same eight residues made, and the liquids get what is left of every element. The books close to the count. The hydrogen in the liquids, foretold for a new residue, came out 0.85 wt% too low where 0.5 was allowed, and it is too low in four runs of another pilot plant as well. Multiplying the feed's hydrogen by 1.22 is a better guess (RC-33.57, below) | A coker whose gas, coke and liquids were all analyzed for hydrogen |
| Steam methane reformer | 2 | Equilibrium from FrankenSim's gas data. The reformer card and the Gibbs solver agree within 0.02 mol%. A working ammonia plant is 20 K short of equilibrium | A second plant, to see whether 20 K holds |
| Steam reformer, tubes | 3 | Published kinetics, film and pressure drop, FrankenSim's gas properties, and diffusion inside the catalyst solved. SciPy gives the same outlet. Nothing is fitted. At the same ammonia plant the tubes take up 94 MW where a balance over the plant's own analyses gives 82, and the gas leaves 24 K too hot. When the plant cooled its walls by 20 K its outlet fell by 19.5 K, the model's by 19.6. That is a weak test: "it falls as much as the wall" is only 0.5 K off. The rate law is used above the temperatures and pressures it was measured at | A plant that prints the wall temperature along the tube |
| Shift beds | 2 | Three beds in a row with a cooler before each. In a bed carbon monoxide and steam come to rest with carbon dioxide and hydrogen, by FrankenSim's gas data, and no heat leaves it. Nothing is fitted. In the gas of a design study by NETL they convert 98.5% of the carbon monoxide, where NETL prints 97.2%, and leave 0.247 steam for each dry gas, where it prints 0.25 (RC-33.32). NETL's figures come from a simulation and not from a plant. A real catalyst stops short of rest, and the model has no size of a bed | A plant that prints its gas before and after the beds |
| Catalytic cracker, riser | 2 | Published constants, and SciPy gives the same outlet. Two factors belong to the unit. Fitted on any one of a plant's four operating points, they miss the other three by 3.0 to 4.3 wt% gasoline and 0.2 to 0.5 wt% coke on average. The outlet of one point is 32 K off. **A plain copy of the fitted point comes nearer** (RC-33.11): over the four ways to choose it, gasoline is 2.7 wt% off instead of 3.4 and the outlet 7 K instead of 13, and coke is 0.3 off either way. So the riser does not predict. **At a second plant the factors fail** (RC-33.17): with the activity set to that plant's conversion, gasoline comes out 9 wt% too high and gas 7 too low, where a plain copy of the first plant is 1 and 3 off. That plant's weights leave 3.6 wt% of the converted oil unexplained, which model and copy both hand out. **A third factor, on gas, does not mend it** (RC-33.18). It describes any one of three plants. But set on one it foretells another's gasoline, gas and coke worse than that plant's shares do (sum of the misses 6.7 against 6.2 wt%, and 6.4 against 5.9), and also the same plant's gasoline on another day (2.7 against 2.6). So the card does not have it. **It does not follow one plant from week to week either** (RC-33.21, below). Set on any one of 35 dated runs, it misses the others' conversion by 5.5 wt% and their gasoline by 9.7, where a copy of that run misses by 2.7 and 1.9. Only its coke is better, 0.16 against 0.29. With heat and gas set on the run too, conversion (4.9), gasoline (2.7) and the bed still lose, and coke still wins (RC-33.22) | A riser whose catalyst circulation answers to its outlet as a plant's does, and a plant that shows where its riser's heat goes |
| Catalytic cracker, regenerator | 2 | The heats come from FrankenSim's gas data and the first law closes. With the coke, hydrogen, air and catalyst to oil of 35 dated runs of a plant in Burgas it finds the bed of every run within 5 K, 2.7 typically (RC-33.21, below). The assumed heat loss decides nothing there. That plant works out its catalyst to oil from its own heat balance, so two balances agree, and nothing is foretold. **Together with the riser it foretells no plant's bed.** In Burgas it runs 271 K too hot on average, because the riser of the plant takes up twice the heat of the model's. With that heat set on a run, the beds of the others are missed by 23 K and by a copy by 13 (RC-33.22). With full burn and no cooler it runs 0 to 114 K hotter than the first plant, whose paper does not say how it burned. At a second plant, whose flue gas can be worked out, it is 455 K too hot with full burn and 231 K with that gas; a copy of the first plant is 48 K off (RC-33.17). Most of this seems to come from the riser. That was seen after the rule had failed: at the plant's own temperature the heat asks for 5.1 to 6.2 wt% coke, and the plant made 4.8 to 6.3 on six other days. With three riser factors set on that plant itself the bed is 5 K off with the carried flue gas and no free oxygen, 36 K too cold with free oxygen, and 195 K too hot with full burn (RC-33.18). **At a second refinery it does not foretell the catalyst** (RC-33.40, below). From Trecate's coke and temperatures it says 28.6 t/min and 50 t/h of steam, where the flow sheet prints 22 and 70 and 10% was allowed. Carbon monoxide that burns only in the boiler would explain the direction and not the amount. **Six runs of commercial crackers in a patent were foretold with a time stamp, and the beds are missed by 35 K**, where 12 were allowed (RC-33.59, below). Three come out 48 K too hot. A copy of Burgas's bed misses by 40 | A riser that makes the right coke and gas at a plant it was not set on, and a law for the carbon monoxide that leaves the bed or burns above it |
| Catalytic cracker, its sulfur and hydrogen | 2 | Where a raw gas oil's sulfur goes: 41 / 5 / 50 / 4 in 100 as hydrogen sulfide, in gasoline, in cycle oils and in the coke. It was set on one plant, and its coke first on fourteen feeds of a laboratory, 3.25 in 100. Foretold for a gas oil in Gulf's riser, that misses by 2.6 in 100 where 8 were allowed. Over the three shares that the laboratory's average knows it misses by 3.2, and that average by 15. The hydrogen that gas and coke leave in the liquids comes out 0.33 wt% off for three liquids, where 0.4 was allowed and the feed's own hydrogen is 0.51 off. Two more forecasts failed and are not in the library: how much more a hydrotreated feed converts, and how much sulfur each single liquid holds (RC-33.58, below). **The laboratory's share for the coke then failed against the chimneys of commercial crackers**, by a factor of 1.6 where 1.5 was allowed. It is the average of four plants now, 4.34 in 100, and they scatter by a factor of 1.5 (RC-33.59, below) | A plant whose sulfur adds up over all products, and measurements behind a hydrotreater |
| Catalytic cracker in the network | 2 | A cracker makes its own heat, so its coke follows from the first law: it has to warm and boil the oil, crack it and heat the air. **With heats of formation alone that fails.** Over 35 dated runs in Burgas the coke is off by 15.6 in 100 and the heat of cracking by 37, where 10 and 15 were allowed. With one number fitted to those runs, 440 kJ more in each kilogram of cracked oil, each run's coke follows from the others within 2.5 in 100 (a copy 4.1), and a second plant's comes out as 5.43 wt% where it burned 5.80 (a copy 5.02). What the number stands for is not shown, and with it the heat of cracking lies 24 in 100 above the plant's own figure. How much is converted is an input. Every element closes to the count (RC-33.60, below) | Cracked oils whose heat of combustion was measured, and a third plant |
| Catalytic reformer | 3 | Published kinetics (Krane 1959), and SciPy gives the same outlet. Three factors set on one day of an Iranian unit at 27 bar halve the misses at another plant's four beds at 11 bar: 9 K per bed on average instead of 15, and 17 wt% paraffins instead of 24 where the plant has 14. A copy of the Iranian unit's three temperature falls would be 34 K off. The other way round works too. The pressure and the hydrogen of the four beds were not measured: they come from the authors' simulation. The thesis prints those paraffins as 14.5 wt% in one table and as 2.0 in another, where paraffins and naphthenes seem to have changed places. Benzene stays a third too low. Its light gases are wrong in kind: of butanes FORL makes a third too few at this plant and 8 to 73% too many at the Iranian one, where methane is only half to two thirds of the measured (RC-33.47, below). Within one unit "the same make as last time" is the better forecast | A unit that prints its feed by carbon number, and equilibrium in Krane's steps |
| Hydrotreater, bed | 3 | A published pilot study's order and activation energy, in a bed that its own reactions heat. The rate belongs to the catalyst: the pilot's would leave 45 ppm of sulfur where Bandar Abbas's diesel unit left about 1,870. That number is worked out from the ratio of two marks in a drawing, because the drawing's axis cannot be right: it would put the feed at about a tenth of what the paper's table says. Set on one run of that unit, the law foretells another: 6 K cooler leaves 1.35 times as much sulfur (plant 1.28 to 1.41), a tenth less flow 0.81 times (plant 0.67 to 0.82). It does not know the gas rate or the pressure, which moved the plant by 27 to 44% and 7 to 13%. The pilot's own runs are missed by a factor of 1.4 | A published term for hydrogen sulfide, through which the gas rate acts, and one for pressure |
| Amine absorber and its regenerator, MDEA | 3 | Equilibrium fitted to published laboratory points, and SciPy gives the same outlet. Two factors set on one of a gas plant's three tests predict the other two: H2S of 1 to 4 ppm is off by a factor of 1.6 on average and 2.1 at worst, CO2 by 0.09 mol% and 0.14. Repeating the last test gives 2.2 and 0.12 on average, so for CO2 the model is only a little better. The two columns were judged together, by the treated gas and by the acid that the solvent took up. The plant prints neither the regenerator's lean loading nor its reflux, so those are not checked | A refinery absorber |
| Amine regenerator, DEA | 3 | The same law, FrankenSim's steam. Three factors set on one of a refinery's five runs predict the other four. On average H2S left in the solvent is off by a factor of 1.6, CO2 by 1.2 and the reflux by 1.2, and at worst by 2.7, 1.5 and 1.4. Repeating the run it was set on gives 2.0, 1.4 and 1.7 on average | A second plant |
| Crude column | 3 | Published vapor pressures, heats and molar masses on 42 trays and three side strippers. The plant has a fourth, for the light diesel, but the paper's flowsheet shows no steam in it, so it is left out here. Every cut and all heat balance on every tray, and SciPy gives the same tower. Nothing is fitted. At a refinery's tower of 15,300 t/day it misses twelve measured temperatures by 9 K and the 95% points of five products by 14 K (root mean square). The densities of its cuts follow what 37 other crudes have in common (RC-33.20, below). A guess from the crude's boiling curve alone misses them by 35 and 37 K. It is poorest at the three top trays; without them it is 22 K off and the tower 10. The worst: the lowest tray is 20 K too hot, and the gas oil's 95% point 27 K too low. The heat that the pumparounds take out and the strippers' steam were not measured: they come from the authors' simulation. At a second refinery, whose control room shows the pumparounds, it misses four trays by 12 K; the guess by 31, a copy of the first tower by 22 (RC-33.25, below) | A tower whose crude, products and pumparounds were measured on the same day |
| From a year's crude to its cuts | 1 | The published cuts of 37 crudes. A forecast for the refinery of Taranto in 2005, posted before its flows were read, misses six shares of the crude by 13.6 points, and "all crudes alike" by 11.7. Against a designer's printed cuts two crudes miss by 1.2 and 1.3 and a third by 2.7 (RC-33.27, below) | A refinery that prints its crude and its cut temperatures |
| A refinery's fuel and chimneys | 1 | Fuels analyzed at one refinery, and atoms. A forecast for Taranto in 2005, posted before the answers were read, misses eight numbers by 17.6%, where 10% was allowed. Heat comes within 1.2%, carbon dioxide within 4.4 and 10.8%, flue gas 23 and 13% too high, and an off-gas's heating value 41% too high. Official factors do worse (RC-33.28, below). At Trecate carbon dioxide of three years holds, 1.25% where 5% was allowed, and heat and chimneys fail (RC-33.38, below) | A refinery that prints the analysis of its own fuels beside a measured flow |
| A refinery's year as one network | 1 | The flows that Taranto printed for 2005: 116 lines between 53 boxes, and chimneys at their printed coordinates. The drawing does not close: 722 kt come from nowhere and 749 kt vanish, beside 6,419 kt that come in. A certificate proves that no reading of the lines without a number makes the sum of the two smaller. 7 of those follow from the others, 20 have only a range (RC-33.29, below) | A refinery whose drawing closes |
| Vacuum column | 2 | The crude column's laws and solver, with a second published law for the molar mass of the heaviest oil. SciPy gives the same flash and the same tower. Nothing is fitted. **It does not foretell its plant** (RC-33.19): after the rebuild of a real tower an equilibrium flash sends up 42 vol% of the crude as gas oil where the plant got 31, and "as before the rebuild" is 25. With the heaviest oil in finer cuts, a change made after that was seen, it is 35.5. **Nor a second one** (RC-33.53): on a small refinery's tower, foretold before its products were read, it misses the gas oil by 13.5 and 6.5 vol% of the feed where 5 were allowed, and beats a flash without trays. Two thirds of that feed's boiling curve had to be guessed. Details below | A tower that prints the oil that falls back into its flash zone |
| Column for light hydrocarbons | 2 | Every balance on every tray, FrankenSim's equation of state, constants of 40 substances from a published collection, O'Connell's published efficiency. Nothing is fitted. Four real columns were foretold before their answers were read, and all four miss by more than the 2.0 K that were allowed. A dehexanizer in Porvoo is missed by 5.7 K, because its feed was read as measured on the tray. A debutanizer is missed by 2.29 K, because the rule put a thermometer one tray too low. With both readings put right afterwards, the misses are 0.96 and 0.93 K. Behind a reformer, the second product column is missed by 2.90 K and the first by 16.0 K. The author's own simulation misses that first one by about 17 K. Behind FORL's own reformer both columns miss the plant's products, because the reformer makes too few butanes (RC-33.42 to RC-33.44 and RC-33.47, below) | A measured column whose source prints the feed's temperature, the place of each thermometer and the products of the same day |
| Drum and recontactor behind the reformer | 1 | Gas and liquid at rest by FrankenSim's equation of state, with the gas that goes round. Nothing is fitted. At one plant, whose analyses were known before, the hydrogen-rich gas comes within 0.16 mol in 100 and 1.4% of its weight. The recycle gas misses by 1.19 where 1.0 was allowed, and in both gases only a third to six tenths of the pentanes come out. The analyses may count everything heavier as pentane. A perfect separator misses by 3.7 and 9.3 mol in 100 (RC-33.45, below). Behind FORL's own reformer, from the naphtha alone, both gases stay within a wider rule of 2.0 mol in 100 (RC-33.46, below) | A plant that prints its gases beyond pentane, with the drum's measured temperature and pressure |
| Naphtha, spread over carbon numbers | 2 | Three measured totals and a boiling curve become paraffins, naphthenes and aromatics by carbon number. Each group owns the temperatures from the highest-boiling member of the group below to its own, by the CRC Handbook. Nothing is fitted. A forecast for 24 commercial solvents, posted before they were read, has 23.4 in 100 of the weight at the wrong carbon number, and a patent's naphtha 17.3, where 10 was allowed. The simplest guess, a ruler of normal paraffins, has 28.7 and 20.7 (RC-33.49, below). A reformer hardly notices the difference | A second naphtha whose boiling curve and carbon numbers were both measured on the same sample |
| Crude above the end of its assay | 2 | Riazi's distribution, fitted to the part of a crude's boiling curve that was measured, foretells the rest. Over 37 crudes whose last cuts were hidden it misses the weight that boils below 550 °C by 5.7 in 100 when it knows the curve up to 360 °C, and by 3.0 when it knows it up to 490 °C. Allowed were 3 and 1. The average of the other crudes misses by 5.7 and 2.1. One crude, foretold before its residue was read, holds within 0.8 vol%, on a single point (RC-33.52, below) | Crudes distilled beyond 550 °C |
| Crude tower in the network | 1 | The crude column above, fed with components of the network instead of slices of a boiling curve. Leona crude: the reformer's lumps below 200 °C, six measured cuts above, and its residue in three pieces. Every element closes to the count, and a second calculation gives the same trays and products. Nothing is fitted. No plant was found that prints a crude's analysis together with the composition of its tower's products, so nothing here was held against a measurement (RC-33.50, below). Below 57% of the usual crude its trays weep and the hour is refused (BD-111, below) | A plant that prints both |
| Vacuum tower in the network | 1 | The vacuum column above, behind the crude tower, with Luján's temperatures, pressures and cut points and Leona's residue in three pieces. Every element, nickel and vanadium with them, closes to the count, and a second calculation gives the same trays and products. The pieces' sulfur and density follow from the last two cuts, which foretold the next cut of 36 and 37 crudes within 9 in 100 and 0.0063 g/cm³. The gas oil's yield is given by the cut points, and nobody ran this crude through this tower (RC-33.54, below) | A plant that prints its crude's assay and its vacuum tower's products |
| Refinery from crude | 1 | One crude through both towers, coker, cracker, drum, dehexanizer, reformer, hydrotreater, amine unit and hydrogen plant, in one network, and since RC-33.70 the wash of its own gas. The units keep their own levels. Elements close to the count and heat to 0 J, and a second calculation from the assay to the reformer's products gives the same. No plant was found that prints a crude's analysis and what each of its units made of it (RC-33.51, below) | A plant that prints both |
| Refinery on another crude than its own | 1 | Merey mixed into Leona, in the refinery that was built for Leona: 0 to 36 in 100 in the usual hour, less at other settings of the crude tower. The reformer's inlets go down until its liquid holds as many aromatics as before. A second calculation agrees. Nobody has measured such a refinery, and every end so far is the end of a law and not of a plant | A refinery's own numbers on two crudes |
| Mixture of two crudes | 1 | Weights, volumes and contents add up. Twelve measured blends were foretold blind and missed: yields by 1.82 wt% where 0.9 was allowed, densities by 0.018 g/cm³ where 0.002, and equal parts do as well as the shares. Three of the twelve samples seem to hold hardly any of the crude that their label names. Mixtures of oils from two more laboratories miss the densities too, by 2.0 and 4.6 kg/m³ (RC-33.85). Yields and densities only: what the cuts hold was not tested | Measured blends from another laboratory |
| Viscosity of oils and of their mixtures | 1 | ln ln(v + 0.8) adds up by weight, and the line of ASTM D341 between measured temperatures. Nineteen measured mixtures of one pair of oils, diesel and kerosene from Tema, were foretold blind and missed by 13.8 in 100 where 3 were allowed. Of their densities and of 40 from Burgas, twelve pairs from three residues and four cutter stocks, volumes that add up miss 2.0 and 4.6 kg/m³ where 1 and 2 were allowed. The 48 viscosities that Burgas prints were calculated with the same rule and judge nothing | Measured mixtures of residue and cutter stock |
| Naphtha hydrotreater | 1 | Exchanger, charge heater, bed, drum with its hydrogen going round, and a stripper of 20 trays with a fired reboiler, in front of the reformer. FrankenSim's equation of state, the temperatures of a design in Kaduna, the reflux of a stripper in Balikpapan. Nothing is fitted, and a second calculation finds the same day. Of a forecast stamped before the heats were read, the charge heater holds: 1.0 in 100 from Kaduna's design, 7.9 and 19.4 below two tests in Detroit. The stripper's heater fails: 28 below Kaduna's, twice and three times what Detroit's burned. The bed removes nothing, because FORL's naphtha holds no sulfur (RC-33.72, below) | A unit that prints its stripper's reflux and feed temperature beside its heats |
| Gas plant | 1 | A drum, an absorber, a desorber, a stabilizer and a second absorber, every balance on every stage, FrankenSim's equation of state, published constants. Nothing is fitted. A forecast for a plant in China, stamped before the answers were read, misses its eight temperatures by 24.0 K, where 5 were allowed and a rival without any column misses by 14.2. Most of it is the foot of one tower, for which the paper prints 56.3 °C in one table and 120.5 in another. The four products come within 1.5 t/h, where 3.1 were allowed and a sharp cut misses by 1.9 (RC-33.67, below). The same columns, foretold for ENAP's refinery at Bío Bío in Chile, hold on the design (seven temperatures within 2.2 K, two recycles within 8.1 in 100) and on four temperatures of a measured day (4.0 K). They fail on that day's fuel gas: 15.5 in 100 too much, where 5 were allowed (RC-33.69, below). Since RC-33.68 it stands in FORL's refinery, behind its cracker and its coker | Trays that weep, and water. A measured day whose flows close. A main fractionator that takes the wash oil back |
| Sour water stripper | 2 | A published equilibrium (Wilson 1980) that returns the report's own results, in a column of trays; SciPy gives the same columns. Nothing is fitted but one tray efficiency. At the 11 towers of the 1972 survey without a condenser it is off by a typical factor of 6.5 in ammonia, where "every tower lets the same share through" is off by 5.0. One tower does that: without it the factors are 2.1 and 5.4. At the 9 with a condenser it is worse than that simple guess, 9.2 against 4.9. **Hydrogen sulfide is far worse**: typical factors of 970 without and 2,400 with a condenser, where the simple guess has 16. One tower in each group makes most of that, where the column leaves practically none and the plant left 5 and 0.1 ppm; four towers with a condenser come out 27 to 130 times too high. Without tower 47 the open ones stand at 4.9 against 16. (A typical factor weighs the large misses, by the root mean square of the logarithm. By the plain mean the open towers' ammonia is off by 3.0, like the guess.) So it does not predict yet | Towers whose steam and acids were measured, not worked out |
| Sulfur plant | 2 | A furnace, two beds and three condensers. What the gases become follows from free energies, with NASA's records, and SciPy finds the same. Nothing is fitted. Beside a refinery's plant in the Middle East it is 2 °C too cold behind the first bed and 59 °C in the furnace. That was no forecast (RC-60, below) | A plant whose temperatures and sulfur were not known here before |
| Tail gas unit | 1 | A bed at equilibrium that turns what the sulfur plant leaves into hydrogen sulfide, a quench, and one of FORL's amine circuits that sends it back. SciPy gives the same numbers. Nothing is fitted, and the solvent's flow and every temperature are chosen. EPA had such units tested in 1974 and 1982. The forecast for them held on hydrogen sulfide and on the chimney, where a factor of 3 was allowed and FORL's own range is ten times wider than that. It failed on carbonyl sulfide: 1.4 ppm, where three plants show 15 (RC-68, below) | A unit that prints its solvent, steam and temperatures beside its gas |
| Desalter | 1 | The salt that two crudes' assays print, and the water and the removal of one refinery in Southeast Asia. Its card's one free number is set on that refinery's design, so nothing is foretold (BD-112.1, below) | A desalter whose salt was measured before and behind it on several days, with its water and its temperature |
| Pressure-swing unit | 0 | Supplied removal curves. The two pressure-swing units of the refinery below recover 89% of the hydrogen, as IEAGHG prints for a steam reformer's gas. How they split the other gases is assumed | Set the curves on the plants below, and say what stays unknown |
| Gas-oil hydrocracker, deasphalter, extraction of lubricating oil | 0 | A vector of yields for each, as one plant or pilot plant printed them, and the atoms close what the vector leaves open. The hydrocracker's hydrogen was not told to it and comes out 6.9% below the plant's. The split of sulfur from one run puts the sulfur of another oil's better half within 4 to 14%. No yield is foretold: another oil is refused | Runs of one plant on several oils, so that a yield has a slope |
| Visbreaker | 0 | The yields of one run of Cartagena's refinery, brought from 101.6 to 100, and the atoms close them. Nobody told it what the residue holds: vanadium comes out 2.1% above the page, nitrogen 0.8% and sulfur 0.2% below. Nickel is 18% off, because 15% of it is missing on the page | Runs at several temperatures, and the gas of one |
| Asphalt still | 0 | Water for the oxygen that the air loses, and hardness by that oxygen, from one run at 200 °C in a stirred laboratory still. It foretells where a run at 250 °C softens within 1.7 °C. By the air alone the two are 9.7 °C apart. Two other stills harden by a half and by three quarters of what it says | Carbon dioxide, the oil that the air carries off, and a law for stills of other shapes |
| Alkylation | 0 | One isobutane for each olefin, and two for the 4.8% of the propylene that becomes propane. The isobutane comes out 2.0% and the alkylate 1.2% above the licensor's balance, and neither was told | A plant's own day, and the heats of the liquids |
| Polymerization | 0 | Unverified. 89% of every olefin joins another of its kind, which is what a pilot plant converted of propylene to a heavier product. What is made weighs what reacted | Everything: a plant's feed and products |
| A planner's view of each unit | 0 | Yields from two hours of this refinery, on Leona and with a fifth of Merey. A test holds the table against the refinery itself. Between the two no stream is off by more than 0.25%, and what comes of the naphtha by 2.63% | Vectors of a real planner, and levers in them |
| Isomerization | 0 | Two straight lines for each of Sisak's two reactors, through five printed points each. Four points foretell the fifth within 0.5 points in the first reactor and within 2.6 in the second. By NASA's data the first stands at 96% of equilibrium, and one of its points and that equilibrium foretell the other four within 0.3 | Methylpentanes, rings and benzene, and a kinetic model |
| Tanks | 0 | Stocks balance exactly. No loss to the air is computed | The EPA's loss equations, against the tanks below |
| Hydrotreater, ageing | 2 | The catalyst's activity falls and the heater follows. A closed form gives the same temperatures. Set on the first 216 days of a diesel unit it misses what came next: the unit's ageing rose from 1.1 to 5.6 °F a month when it made cleaner diesel, the model's did not | A record that prints temperature, sulfur and hydrogen day by day |
| Preheat train | 1 | Counterflow exchangers with one number of transfer units for all, in the arrangement that each plant prints. Set on Gothenburg, it put the crude before Suez's heater at 165 °C, where the plant has 253 and 15 K were allowed. Set on Suez after that, it put a South African design at 243 °C, where its table has 224: closer than all four rivals, and still a miss. One exchanger there is far smaller than the rest, and one number cannot know that. FORL's refinery uses the second number, in an arrangement of its own (RC-33.63, below) | A train whose temperatures were measured on both sides of every exchanger on one day, and the size of each exchanger |
| Width of a crude tower | 1 | A copy of three towers that stand: Rijeka, Pengerang and Whitegate carry 22 to 24 t/h of crude on a square metre. Each is found within 5 in 100 of its width from the other two. A flooding law was tried first and failed: with the load of FORL's first tower, as its rule said, it makes Rijeka 24 and Pengerang 17 in 100 too wide, where 15 were allowed, and lets Whitegate flood at 5,660 t a day, where it carried 7,080. With the load of the tower on Leona crude it comes within 9 in 100 of all three, which was seen only afterwards (RC-33.64, below) | A tower whose owner prints its width together with its crude |
| Heaters, heat for each barrel | 1 | What the heaters of FORL's refinery give to a barrel, burned as fuel of the composition that a laboratory found in Detroit, with the oxygen and the temperature of Detroit's stacks. A forecast, stamped before the answers were read, fails both ways. FORL's crude unit burns 61 to 168 in 100 more for a barrel than six tests there print, where 15 were allowed on average, and its reformer 25 to 34 in 100 less. A copy of another refinery's crude heater does no better, but another refinery's reformer does (RC-33.66, below). A design house's own numbers for four units, which are no measurement, lie above FORL's and above Detroit's, so for crude it is Detroit that stands alone, and the reformer is too low against both (RC-33.71, below) | A refinery that prints for one day how warm its crude comes to the heater, what it distills and what it burns |
| Preheat fouling | 2 | Panchal's law of 1999 in an exchanger that warms crude with residue. SciPy gives the same deposits. The published rate predicts no fouling at a refinery's two hottest exchangers. With that constant and the exchanger's area set on the first of three periods, the deposit in the other two is missed by 0.90 and 0.58 m² K/kW of up to 8. "It grows as it did the first time" misses by 1.10 and 0.62. The crude's outlet, which a thermometer read, is missed by 3.1 and 1.1 K, and by that copy by 1.8 and 1.2. So the law adds next to nothing yet. Polley's form is not confirmed | More exchangers of one train, so that temperature and speed can be told apart |
| Coke drum, wall | 2 | Conduction through steel and the coke behind it. FrankenSim and an exact solution give the same temperatures. Three constants set on one fill of a real drum miss its other fills by 42 °F in the middle one of 30 cases, and copying that fill misses by 50. On average they are 50 and 52 °F off | A drum whose fills print their feed and steam rates |
| Flue gas of a fired heater | 2 | Atoms of the fuel, dry air, the oxygen left over and the water in the air. Nothing is fitted. At one stack in Detroit with metered and analyzed fuel, a forecast posted before the answers were read misses flow, water and carbon dioxide by 2.5%, EPA's factors for natural gas by 3.4% (RC-33.30, below). At five more tests there nobody had analyzed the fuel, and the forecast failed: 12.4% where 10% was allowed, EPA's factors 13.0% (RC-33.33, below). Carbon dioxide fits, but every measured flow is higher than the printed heat input allows. So the level fell from 3 to 2 | Stacks with a fuel meter and a fuel analysis of the same day, and one that burns oil |
| Stack of a hydrogen plant | 3 | Hydrogen made, oxygen left over and the weather go in. Feed and operating point come from a design study, the distance from equilibrium and the furnace's share from the ammonia plant above, the purifier's recovery from a published correlation. FrankenSim's gas data, nothing fitted. At a hydrogen plant in Detroit a forecast posted before the answers were read misses flow, water and carbon dioxide of ten tests in ten years by 7.0%. The design study's own stack, scaled, misses by 19.5%, EPA's factors by 32.6% (RC-33.31, below). A copy of the first test does as well as the chain. **The refinery of this section has such a stack** (RC-33.32): with its own tubes, beds and purifier it misses the 54 numbers of 18 tests there by 9.5%, NETL's stack by 19.9%. That was no forecast, and the flow alone is missed by 12% | A plant whose reports print the feed, the fuel and the steam |
| Cooling tower | 2 | Poppe's equations, water and air from FrankenSim. Two numbers of the fill are fitted to sixteen points of a pilot tower in Almería. Two forecasts were posted before their answers were read. The first, for 114 other points of that record, misses the cold water by 0.65 K, where 1.0 K was allowed. The second, for 22 points of a later campaign, misses it by 1.33 K and fails. The best of four simpler rules misses by 1.95 and 1.96 K, and a constant approach, FORL's rule until now, by 8.9 and 9.7 K. The large misses sit where little water comes, and there the fill now refuses. Consumed water is 5.8 and 1.1% too little in sum (RC-33.34, RC-33.35, below) | A law of the fill that holds with little water, judged on points that were not read before. Then a refinery's tower |
| Steam condenser | 2 | Film, tube and water by published laws and FrankenSim's records, and what twelve condensers in service kept of the film. Nothing is fitted. The five loads of a Polish 200 MW unit were foretold and stamped before they were read: coefficient within 14.6 in 100 (15 allowed), steam's pressure within 0.16 kPa (0.2). The gauge's last digit could turn the first. Over a January and a July of what is probably the same unit the steam is missed by 0.88 and 1.47 K with nothing set (1.5 allowed), but one constant coefficient is as good in July and better once both are set on January (RC-33.81, below). At a third plant, Qinshan, two tests were foretold: the coefficient within 11.6 in 100 (15 allowed), the pressure 0.205 kPa off where 0.2 were allowed, and a guess that knows the design is better (RC-33.82, below). New tubes at Humboldt Bay, foretold with a laboratory's factor, are missed by 11 and 28 in 100 where 10 were allowed (RC-33.80, below), and the small condenser in Almería by 2.56 K where 0.5 was (RC-33.36, below) | Dirt that grows with time, and air in the steam. Behind the refinery's own turbine nothing measured stands beside it |
| Air cooler | 3 | Gnielinski's law inside the tubes, three rows against the air, water and air from FrankenSim. The conductance of the fins has two numbers, fitted to 27 points of a pilot cooler in Almería. A forecast for two later campaigns, posted before their answers were read, misses the water's outlet by 0.34 K at 22 points and by 0.29 K at 14, where 1.0 K was allowed. The best of five rivals, a rule of thumb with three fitted numbers, misses by 0.34 and 0.37 K, so the lead is thin. A constant approach misses by 4.7 and 6.0 K. Nine points with a faster fan than the fit had were refused (RC-33.37, below) | A refinery's air cooler, with its own points. Wind, and hot air that is drawn in again |
| Gas turbine | 1 | Morris's cycle, FrankenSim's gas data, a published efficiency of the compressor, and two numbers fitted to three years of one machine in Turkey. A forecast for the next two years, posted before they were read, misses the electricity by 1.4 and 1.9%, where 3% was allowed, but the exhaust of 2014 by 5.001 K, where 5 K was allowed. It was calculated with NASA's gas data. FORL's own miss is 4.905 K. A copy of the most alike hour comes nearer to the exhaust. From the first hours of 2014 on the plant's exhaust is some 4.5 K hotter than before at the same settings (RC-33.39, below) | A machine whose fuel is measured |
| Steam boiler, pressure over time | 3 | Everything that boils shares one temperature: water, steam and steel, in a fixed volume, with FrankenSim's water. The sizes are those that a 160 MW power station prints. One number was set on one of its six runs, the temperature with which feed water seems to enter; the other five were foretold and stamped before their pressure was read. The fire moved: missed by 9.4 in 100 of the pressure's movement at low load and by 31.6 at high load, where 25 were allowed. Three simple guesses miss by 61 and more. Only the heat stored for each bar was tested. The answer to feed water is not covered, missed by 84 where 60 were allowed (RC-33.86, section 6) | Level 4: at most 25 in 100 at both loads, and the runs of the valve judged without doubt |
| Steam boiler, water level over time | 1 | FAILED as a forecast. The law that was foretold and stamped missed all five judgments, by 53 to 106 in 100 of the level's movement, and is not in FORL. In its place stands the published law of Åström and Bell (Lund, 1998). Its authors had the same plant's records before them, so nothing about it is blind. It misses by 26 to 73 in 100. When the fire moves at high load, two plain guesses are still nearer than its 73.0: water that only swells as it warms (68.7) and the weight of the water alone (69.8) (RC-33.88, section 6). No scene may draw this level as realistic | Level 3: the records of another boiler, foretold, and nearer than water that only swells as it warms |
| Amine plant with MEA, over time | 2 | FAILED as a forecast. SciPy returns the same plant within 1 in 10⁷, but the CO₂ plant beside the refinery at Mongstad does not follow it. The rule and the forecast were stamped before its answers were read. When the gas changes, FORL misses the CO₂ driven out by 81 and 62 in 100 of its movement, where 40 were allowed and one stirred tank misses by 47 and 40. When the solvent falls, it misses by 26 and beats every guess. Over nine settings at rest it misses by 3.2 in 100, and "the same heat for each kilogram" by 2.1. One number is set on the plant | A plant whose record begins at rest |
| Steam boiler behind a gas turbine | 1 | The first law and one number for each boiler, the pinch, with FrankenSim's gases and steam. Three forecasts for the flow sheets of Trecate's turbine boiler, posted before they were read, all fail: the first law gives 17.8 and 25.4% more steam than the sheets, where 5% was allowed, and the pinch that would fit lies outside its range. The sheets leave 8 of 141 and 12 of 153 MW of the fuel's heat without a place (RC-33.41, below) | A boiler with measured gas and steam |
| Steam turbine | 1 | A published line of power over flow (Sun and Smith 2014) and FrankenSim's steam, for one machine with two taps and a condenser between three mains. Nothing is fitted. Of four real machines whose power was foretold before it was read, two are hit, by 0.9 in 100 in Taranto and by 7.7 in a sugar mill in Brazil. The other two are foretold about twice as strong as they are: 101 and 89 in 100 too much. One share of the ideal power for all, 73.9%, misses the four by 58.7 in 100 and the line by 67.3 (RC-33.73, below). For the last part of a fifth, set on its January, July's power is missed by 4.5 in 100 where 3 were allowed, and the cost of warm water is foretold as 6.1 MW where it was 4.2 (RC-33.81, below) | A machine that prints its steam, its taps and its power for the same hour, and a law for the loss of the steam that leaves |
| Machines that move gas | 1 | The work without losses from FrankenSim's Peng-Robinson gas, and one published efficiency for each kind of machine: 88% for pistons ([US Department of Energy, 2015](https://www.energy.gov/sites/prod/files/2015/08/f25/fcto_myrdd_delivery.pdf)), 0.74 polytropic for turbo machines ([US 10,724,793](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/10724793)). Nothing is fitted. The power of two real hydrogen compressors was foretold before it was read. FORL finds 16 in 100 more than their maker over his table, and 14 over three suction pressures, where 10 were allowed. With the efficiency of the other kind it would be 42. The maker calculated his powers and did not measure them. Nothing blind has judged the turbo machines |
| Pumps and their motors | 1 | Two laws of the European Union, each with a formula for the least efficiency of a new machine: [pumps](https://faolex.fao.org/docs/pdf/eur113548.pdf) over flow, head and speed, [motors](https://www.legislation.gov.uk/eur/2019/1781/annex/I/adopted) over power. Nothing is fitted. For 17 pumps of waterworks in Zambia the best efficiency was foretold before it was read. FORL misses it by 6.6 points where 5 were allowed, one flat number of the US Department of Energy by 7.5. The power on the meters of six groups is missed by 38 in 100, always too low, and the loads of 23 designed power plants 18 in 100 off where 10 were allowed. Fifteen pumps of a crude unit designed for Taranto are missed by 31 in 100 where 15 were allowed. The pressures behind FORL's own pumps are copies (RC-33.75, RC-33.77, below) | Pumps of a refinery that print flow, both pressures and current |
| Fans of cooling tower and air cooler | 1 | At full speed a tower's fans take a fixed share of the heat, the one that the designers of 21 power plants gave theirs. At a lower speed they follow the meter of a pilot tower in Almería. Nothing has judged these two. The law that was foretold before any power was read did not survive: a fan as good as [an energy code](https://lawfilesext.leg.wa.gov/Law/WAC/WAC%20%2051%20%20TITLE/WAC%20%2051%20-%2011C%20CHAPTER/WAC%20%2051%20-%2011C-403327.htm) asks of a new tower, with the cube of its speed. It misses 23 measured states of two pilot fans by 123 in 100 where 20 were allowed, the tower's fan alone by 62, the designed plants by a factor of six, and the pumps and fans of a cooling water unit designed for Taranto by 76 in 100 where 15 were allowed. A fixed power for the heat does worse in Almería and better in the power plants (RC-33.78, below) | The power of a great tower's fans over a season, from a meter |
| Cooling tower that draws its own air | 1 | The pull of warm damp air in a high shell against the shell's resistance finds the flow of air. Fill and equations are those of the row "Cooling tower". Two sizes are set on the formula that the designers of [two great towers in Opole](https://doi.org/10.3390/en15165969) made for the cooled water. A forecast for twelve classes of two measured years was posted before they were read. The cooled water is hit within 0.62 K where 2.0 were allowed. The lost water misses by 29 in 100 in calm air where 10 were allowed and by 20 over all classes where 15 were, always too high, and is no better than the authors' simple balance. The paper's own numbers contradict each other there (RC-33.79, below) | Wind. A tower whose lost water, heat and weather are measured together and fit together |
| Propane machine, as large as a heat pump's | 1 | A published law for piston compressors with hydrocarbons, motor included, on FrankenSim's propane. Nothing is fitted. Two measured heat pumps and thirteen machines of a maker's list were foretold and stamped before they were read. The electricity of the two is hit within 5.4 and 13.0 in 100 where 15 were allowed, and in Aachen the law knows more than one fixed efficiency. The thirteen it misses by 23.8 in 100 where 10 were allowed, most at ratios above 8, and three simpler guesses do better. FrankenSim's propane agrees with REFPROP's within 1.4 in 100 in heat and 0.2 K in boiling (RC-33.83, below) | A law that holds at high ratios, and measured machines of several sizes |
| Refrigeration of the refinery | 1 | A loop of propane takes the 2.02 MW that the cooling water is too warm for, with 464 kW of electricity in the usual hour and 1,004 in the warmest of 2019. How much colder the propane is than what it cools, 5 K, is invented. The machine's law is that of the row above, used at 45 times the size of the largest machine that judged it, and with 4.8 K less superheat than any point it was set on, which by its own formula is worth 0.006 of an efficiency of 0.62 (RC-33.83, below) | A measured refrigeration plant of a refinery, with pressures, flow and power |
| Fired heaters, coolers | 1 | The heat balances close. What a heater loses up its stack follows from the fuel, the oxygen in the flue gas and the stack's temperature. Since RC-33.70 the refinery from crude burns its own washed gas in its heaters, eleven since RC-33.72, with measured chimneys, and raises steam with the rest, and a second calculation agrees. No refinery was found yet that prints all of that together ("The refinery burns its own gas", below). What a refinery's heaters give to a barrel is held against Detroit in the row "Heaters, heat for each barrel". At the one crude heater with measured fuel that was found, this foretold 13% too little fuel on one day and 5% on the other, where 10% was allowed on each (RC-33.26, below). Heat transfer in heaters and in coolers with water outside the tubes comes from the caller | A heater whose crude was distilled on the day that its fuel was measured. Heat transfer from FrankenSim |

### Plants for the units that have no model of their own yet

A plant to compare with does not raise a unit's level. These wait in `tests/fixtures/plant/` until a model meets them (RC-33.5).

| Unit | Plant | What it prints | What is weak |
|---|---|---|---|
| Desalter | Two stages in Southeast Asia (Mani 2025), and phenol at a US refinery on five days (EPA 1977) | Temperature, wash water, pressure drops, voltage, salt and water before and after | Ranges, not runs. The maker of its chemicals wrote it |
| Sulfur plant with tail gas unit | 12.4 t/h of sulfur (Ibrahim 2023) | Both sour gases, the reactors' temperatures, sulfur, stack gas. The sulfur closes within 0.2% | The authors say "industrial" and do not say how it was measured. The stack gas is printed without sulfur, so the tail gas unit cannot be scored |
| Pressure-swing unit | 65,000 Nm3/h of steam reformer gas, ten beds (UOP 2023) | Pressure, carbon monoxide left, a measured hydrogen recovery of 91.5% after new adsorbent, over 87% before | One figure, from the maker. Another unit has design figures only |
| Residue hydrocracker | Two ebullated beds in Burgas, 69 dated runs from April 2022 to August 2023 (Georgiev 2023, Stratiev 2023) | Both temperatures and their rises, space velocity, conversion, metals removal, and for 40 runs yields and feed | Conversion is calculated from balances, and two tables of one paper differ by up to 9 wt%. The two papers disagree about the metals removal of two runs, 39.4 or 50.0% and 97.9 or 90.0%. No hydrogen flow is printed. A first law did not pass its rule (below) |
| Gas-oil hydrocracker | One day of a unit for 92 t/h in Asia (Chang 2011, figures 2.92 to 2.96) | Feed, eleven products with their sulfur and nitrogen, gas analyses, make-up hydrogen | They are what the authors typed into their simulator, already reconciled to 0.16%. The hydrogen in the oils is round (17, 15, 14, 13 wt%) and is not used. The gases show 1,146 of 1,950 kg/h of hydrogen sulfide |
| Deasphalter | Two pilot runs with butane and pentane (US 6,673,234, tables 1 to 3) | Yield, density, carbon residue and sulfur of residue, oil and asphalt | Both products of the first run hold 17% less sulfur than its residue. The printed hydrogen of both runs leaves the asphalt an impossible amount, so it is not used. No metals |
| Extraction of lubricating oil | Eight fractions of Kuwait crude with furfural (US 4,085,036, tables I and II) | Yield, gravity and sulfur of feed, raffinate and extract | Two of the eight miss their sulfur by 5 and 9.5%, the others by 2.2% at most. No gravity of the extract, no metals |
| Visbreaker | A performance run of the unit in Cartagena, Colombia (González 2010, table 2) | Yield, density and sulfur of six liquids, metals, nitrogen and carbon residue of the residue before and after | The liquids' yields are volumes. What the gas is made of isn't printed. The heavy gas oil's sulfur stands there as 22,715 wt% |
| Asphalt blowing | Five runs in small stills (US patent 9,447,327, tables 1 and 2); losses and seven fluxes of the National Bureau of Standards (Reports 7420 and 8660) | Air, oxygen left in the gas and softening point, several times in each run | The patent doesn't print what its asphalt is made of, nor how warm its liters of air are. The Bureau's losses are orders of magnitude |
| Alkylation | Phillips's own balance and a planning model's vector (Jechura 2019, two lectures), a pilot plant's ranges (Albright 1993, abstract) | Two feeds and four products, substance by substance, and the alkylate's density and octane numbers | The balance names no plant and no unit of weight, so it counts as design. The vector doesn't say whether it counts weights or volumes |
| Polymerization | Two long pilot runs with propylene over phosphoric acid (US patent 4,334,118, examples 1 and 2) | Conversion of propylene with and without alcohol in the feed, 89 and 69% | They made a product of ten carbons and more, not gasoline. Nothing is printed for butenes |
| Isomerization | The start-up of the unit in Sisak, Croatia, in January 2012 (Vuković 2013, tables 2 and 3) | Isopentane in the pentanes and 2,2-dimethylbutane in the hexanes at five outlet temperatures of each reactor | The feed and the methylpentanes aren't printed. The second reactor's outlet is printed 10 to 25 °C colder than its inlet |
| A whole refinery | Taranto in 2005, Falconara and Rome in 2004, Sarroch in 2003 (permit files of 2007 to 2010) | Taranto: every flow that its block diagram prints, the fuel, power, steam and water of each unit, and the chimneys. The others: crude and the charges of their towers | Yearly sums without temperatures. Of all flows, the files call only those of the chimneys measured. Some of Taranto's numbers contradict each other (below) |
| Tanks | 42 measured losses: 30 fixed roofs, 11 external floating roofs, one internal (EPA 1997) | Product, vapor pressure, diameter, deck, seal, loss a day, and the EPA's own prediction | For the external floating roofs, the EPA's equations give 0.43 to 3.15 times the loss that was measured |

`sources_rejected.tsv` lists what was read or tried and not used, with the reason. Most of what could be read is a simulation,
some of it presented as plant data.

### The crude tower at a second refinery

One tower is thin evidence. In 2024 Mohammed, Abdulla and Hussein printed two months of averages from the control room of Salahaldin 1 at Baiji in Iraq, under an
open licence: 333 m³/h of a heavier blend on 31 trays, with two side products and two pumparounds. The first tower takes 745 m³/h on 42 trays, with four and three.
The rule was written on the bead before the first calculation (RC-33.25): no law and no constant is changed, the four trays with a thermometer must be met within 15 K, and
better than by both rivals.

| °C | Plant | **Tower** | A guess without a tower | A copy of the first refinery's tower | The authors' own simulation |
|---|---|---|---|---|---|
| Top tray | 121.6 | 107.3 | 70.1 | 130.0 | 122.3 |
| Tray 3, where kerosene is drawn | 139.9 | 148.0 | 130.0 | 155.0 | 163.8 |
| Tray 22, where heavy gas oil is drawn | 269.4 | 251.8 | 248.9 | 307.0 | 266.4 |
| Bottom tray | 313.5 | 313.3 | 338.0 | 329.0 | 316.8 |
| Root mean square miss, K | | **12.0. Holds** | 30.7 | 22.1 | 12.2 |

- **Where it is wrong.** The top is 14 K too cold and tray 22 18 K too cold. The guess is poorest at the top. Without that tray it misses by 19 K and the tower by 11.
- **What the plant did not measure.** The shares of the three crudes are the authors' trial, chosen so that their simulation makes the plant's light product. With a tenth more
  Basrah crude in the blend the tower misses by 10.4 K, with a tenth less by 14.7.
- **What else the print leaves open** moves the miss to between 11.7 and 12.9 K: the feed 10 K cooler or hotter, steam to the kerosene, volumes measured hot, one Watson factor
  for each crude. Trays that reach only 0.7 of equilibrium make it 15.03, just outside the rule.
- **Looked at afterwards.** The condenser's own printed pressure is 110 kPa, and the model gives it the top tray's 120. With 110 the miss is 10.9 K.
- **What this does not show.** No quality of a product was measured there, so only temperatures are tested. The authors suspect the thermometer on tray 3.

`cargo test --locked -p forl-unitops --test plant_crude_second -- --nocapture` prints these numbers, and `scripts/e2e/rc_33_crude_second.sh OUT` compares them with SciPy's.

### The vacuum tower, before and after its rebuild

The vacuum tower of the Luján de Cuyo refinery in Argentina was rebuilt in 2000, and Hanson and Martin printed it in both states in 2002: the yields, the
boiling points at which its cuts part, the pressures, and the flash zone's temperature after the rebuild. The rule for judging the model was written on
the bead before anything was calculated: a flash at equilibrium, nothing fitted, all oil above 600 °C as one cut as in the crude tower.

| | Plant | The rule's flash | Finer cuts up to 680 °C, chosen after the rule had failed |
|---|---|---|---|
| Gas oil after the rebuild, vol% of the crude, at 720 °F and 15 mmHg | 31 | 42.4. **Fails**: it may miss by 3 points at most and must beat both rivals below | 35.5. Fails too |
| The temperature that the plant's 25 vol% needs before the rebuild, at 28 mmHg | Not printed. Between 690 and 750 °F, by the furnace's limit and the fall behind it | 691 °F. **Holds, by one degree** | 693 °F |

- **Two simple rivals do better.** "As before the rebuild" gives 25, and all oil that would boil at 720 °F and 15 mmHg if it were alone gives 29.8. The finer cuts
  beat the first of them and not the second.
- **What the curve leaves open.** The lightest oil of the feed is not printed. With a steeper curve there, the first number is 42.8 and the second 688 °F, just outside the
  range. Other Watson factors, 11.8 and 12.2, change them by 0.1 vol% and 0.1 °F. With the densities of RC-33.20, found later, the first number is 41.4 and the second
  694 °F, and with the finer cuts 35.0 and 696 °F. The verdict stays.
- **Why one cut was wrong here.** A sixth of the crude boils above 600 °C. As one cut it boils at 600 °C, and at the flash zone's temperature much of it goes up.
  In the crude tower almost none of it does, so there the same shortcut does no harm.
- **Where the rest may go.** With the plant's yields, 11% of the feed falls back into the flash zone as liquid. The flash counts most of it as gas oil. A
  tower of 1992 (Golden and Sloley) returned 12% of its feed that way. This was seen afterwards and proves nothing: the paper does not print the liquid.
- **Inside the tower five things are assumed**, since nobody printed them: ten stages, the two on which gas oil is drawn, a top at 60 °C, the cooling of the heavy oil that is
  pumped around by 120 K, and its heat, 0.7 of what the tower of 1992 took out for each kilogram of gas oil. With all of that heat the upper section runs dry. So the light gas oil's 394 °F and the heavy one's 570 °F are
  results without a check.
- **Behind the crude tower** of section 3 it runs as well: the residue of that tower, 326 t/h, is separated with every cut and all heat balanced on every stage.

`cargo test --locked -p forl-unitops --test plant_vacuum_tower -- --nocapture` prints these numbers, and `scripts/e2e/rc_33_vacuum_tower.sh OUT` compares them with SciPy's.
Droplets carried upwards, cracking, the furnace and the ejectors are not in it.

### A second vacuum tower, foretold from its feed

A small refinery's vacuum unit was surveyed and printed by [Osipov and others in 2021](https://www.mdpi.com/2227-9717/9/11/1865) (CC BY 4.0): 13 valve trays, the feed's analysis, and two ways of running, one that makes
tar for bitumen and one that makes tar for sale. The rule was on the bead before any number was read (RC-33.53). The inputs were opened first, then the forecast was posted, and only then the gas oil's flow
and the tar's analysis were opened. The tower gives off so much heat in the gas oil that is pumped back that tray 1 is as warm as the plant's top, and so much gas oil is drawn that 2 vol% of the feed still
fall onto the feed tray. Nothing is fitted to the plant.

| | Plant | Forecast | Allowed |
|---|---|---|---|
| Gas oil, tar for bitumen, vol% of the feed | 44.8 | 58.3. **Fails** | 5 |
| Gas oil, tar for sale | 54.9 | 48.4. **Fails** | 5 |
| Tar, ASTM D1160 at 6, 12, 23 and 34 vol%, °C | 460, 478, 506, 525 | 494, 503, 522, 538: 23.7 K, root mean square. **Fails** | 15 K |
| Tar, kg/m³ | 989.4 | 1002.4. **Fails** | 10 |
| Miss in the gas oil against two rivals, root mean square | | 10.6. A flash without trays misses by 25.2, the cut point of Luján by 36.0. **Holds** | beat both |

- **The order is wrong too.** The plant drew more gas oil with tar for sale, the forecast has less. In FORL the feed gives off almost the same vapor both times, 74.4 and 74.8 vol%: the second time it enters 4 K
  colder, but at 133 mm Hg in place of 155. The top is 27 K hotter the second time, so more oil leaves there and less is left to draw. Either the feed differed between the two or the sheets do not fit together. The paper prints one
  analysis of the feed, and no measured flow of the tar or of the oil at the top.
- **Two thirds of the feed's curve are a guess.** The plant's distillation ends at 32 vol% and 360 °C. Above that stands the law of RC-33.52, which had already failed on 37 crudes. It leaves 19 vol% of the feed above
  525 °C. Two thirds of the plant's tar boil above that, so the tar could be about 30 vol% of the feed at most. The authors' own simulation has 54. The feed is probably heavier at its end than the law says.
- **No other end of the curve saves the forecast.** A straight line above 32 vol% gives 49.6 and 39.4 vol% and a tar of 992 kg/m³: within the limit the first time and 15.5 off the second.
- **The tar boils too late at its light end** in every case that was tried, by 23 K or more at 6 vol%. The plant's tar keeps more light oil than FORL's trays leave in it. The curve above 32 vol% does not explain that.
- **What else moves it.** Trays that reach 0.3 of equilibrium in place of 0.503 change the gas oil by less than 0.3 vol%, and three times as much oil falling onto the feed tray by 2.6. The lowest tray is 330.0 and 326.5 °C
  where the plant measured 330 and 335.
- **Meters.** The paper does not say at which temperature its cubic metres count. They were taken as cold.

`cargo test --locked -p forl-flowsheet --test small_vacuum -- --nocapture` prints every number, and `scripts/e2e/rc_33_small_vacuum.sh OUT` compares them with a second calculation in Python, which agrees within 0.004 K
and 0.001 vol%. The conversion between D1160 and true boiling points is `forl_assay::d1160`.

**What follows for the vacuum tower behind Leona's residue** ("The vacuum tower behind it", below). On two real plants the tower missed the gas oil by 11 points of the crude and by 7 to 14 of the feed. It balances cuts
and heat, and at the second plant it beat a flash without trays. Its yields are no forecast. In the network it stands at level 1 and is given its cut points.

### The fuel of a crude heater

In June 1981 a contractor of the EPA measured heater 11H13 of a refinery in Bakersfield, California, for two days: flow, temperature and make-up of the gas in the stack, both
fuels, and every hour the crude's flow, temperatures and pressures (DeRosier and DaRos 1984, handwritten sheets). The law takes from this the oxygen, the stack's
temperature and the fuels, and gives the share of the fuel's heat that goes up the stack. The rule was written on the bead before the first calculation (RC-33.26): the heat fired, which is
what the crude takes up divided by the efficiency, must come within 10% on both days.

| | 18 June | 19 June | Root mean square miss |
|---|---|---|---|
| Heat fired, measured, MW | 12.41 | 11.36 | |
| **The law** | 10.77, 13.2% too low. **Fails** | 10.85, 4.5% too low | 9.9% |
| The habit: 80% of the fuel's heat reaches the crude | 10.17, 18.0% too low | 10.33, 9.0% too low | 14.3% |
| The nameplate, in proportion to the crude | 11.55, 7.0% too low | 11.55, 1.7% too high | 5.1% |
| Carbon dioxide in the dry gas, measured and by the law, % | 12.1 and 11.8 | 11.7 and 12.0 | |
| Water in the gas, measured and by the law, % | 15.9 and 11.6. **Fails**: 2 points were allowed | 16.5 and 12.4. Fails too | |

- **The level stays 0.** The law gives an efficiency of 75.5 and 76.2% of the higher heating value. It comes nearer than the 80% that FORL's example uses, but the heater's own nameplate does better.
- **What was not measured.** The crude's boiling curve. Every crude of RC-33.20 with nearly its density stood in, six on the first day and five on the second, and the median counts. The one that takes
  up the most heat brings the first day to 8.4%, inside the rule, the one that takes up the least to 19.1%. Losses of 1 or 4% through the walls, where 2 are assumed, give 14.3 and 10.8%. The
  air's temperature, the refinery's own stack thermometer, the shares of oil and gas and two digits that can be read in two ways move it by less than one point.
- **The water does not add up.** These two fuels cannot give 16%. Steam that breaks up the oil in the burners could, but it would have to be 1.7 kg for each kilogram of oil, and nobody printed any. A worked example for another crude heater has 0.35 (Al-Haj Ibrahim and Al-Qassimi 2008).
- **Between the days** the measured heat fell by 8.5%, while the crude's flow and its temperatures stayed within 0.4% and 1.5 °C. On the second day about a third of the air came in through lances 1.2 m above the fuel. The law
  has nothing that could follow, and foretells 0.7% more.
- **The measured heat has its own doubts.** The oil had no meter and comes from the carbon in the stack. From its sulfur instead, the heat is 12.45 and 11.72 MW. Looked at afterwards: the flow of dry gas and its
  oxygen alone mean 11.90 and 11.61 MW, and the law misses those by 9.5 and 6.5%. The rule had named the carbon, so the verdict stays.
- **One crude was too heavy for FORL.** The two heaviest cuts of Helm have gravities of 1.045 and 1.051, and FORL's laws ended at 1.044 then. The rule counts Helm, so the test weighed those cuts itself. Since
  RC-33.54 the laws end at 1.076 and take Helm as it is, with the same result. Without Helm the first day would miss by 12.5%.

`cargo test --locked -p forl-unitops --test plant_crude_heater -- --nocapture` prints these numbers, and `scripts/e2e/rc_33_crude_heater.sh OUT` compares them with a second calculation. That one
takes the gases' heats from NASA's records and FORL from FrankenSim's. They differ by about 1 in 8,000. The stack's temperature is an input: nothing here foretells it.

### The flue gas of a heater in Detroit

At Taranto the law for the flue gas gave 23 and 13% more than the refinery printed (RC-33.28, below), but with fuels from another refinery. RC-33.30 asked for a stack whose fuel is on record. Michigan's
environment agency publishes the stack tests of Marathon's refinery in Detroit. On 1 June 2022 an outside laboratory measured the common stack of two reformer heaters in three runs, and
[its report](https://www.deq.state.mi.us/aps/downloads/SRN/A9831/A9831_TEST_20220601.pdf) also holds the analysis of the fuel gas and the plant's log of both fuel meters.

The rule was written before a number was read, and the forecast was posted on the bead before the measured flow, water and carbon dioxide were. It knows the fuel, the meters, the oxygen in the dry flue gas and
the weather at [Detroit's airport](https://noaa-global-hourly-pds.s3.amazonaws.com/2022/72537094847.csv). The rivals are the factors for natural gas in EPA's
[method 19](https://www.ecfr.gov/current/title-40/part-60/appendix-Appendix%20A-7%20to%20Part%2060), with the same heat, oxygen and air, and methane that brings the same heat.

| | Measured in runs 1, 2, 3 | Forecast | Miss | EPA's factors | Methane |
|---|---|---|---|---|---|
| Dry flue gas, million cubic feet an hour | 1.77, 1.82, 1.87 | 1.751, 1.777, 1.803 | -1.1, -2.3, -3.6% | +0.6, -0.7, -2.0% | -0.8, -2.1, -3.4% |
| Water in the wet gas, % | 14.57, 14.76, 13.93 | 14.93, 14.90, 14.31 | +2.4, +1.0, +2.8% | +2.3, +0.8, +2.5% | +7.7, +6.1, +8.2% |
| Carbon dioxide in the dry gas, % | 8.56, 8.59, 8.46 | 8.38, 8.30, 8.23 | -2.1, -3.3, -2.7% | -4.8, -6.0, -5.3% | -6.6, -7.8, -7.1% |
| **Root mean square miss of the nine** | | | **2.5%** | 3.4% | 6.1% |

- **It holds here.** 10% was allowed, and both rivals miss by more. Five more tests at this refinery came out otherwise (next section). With the refinery's own heat input, which is net heat, EPA's factors would miss by 6.4%.
- **The margin is thin.** Only carbon dioxide makes it. In flow and water EPA's factors are nearer. The fuel is close to natural gas, so they have an easy task here.
- **The interheater was not judged and would have failed.** It was [tested on 7 June](https://www.deq.state.mi.us/aps/downloads/SRN/A9831/A9831_TEST_20220607.pdf), too far from the fuel sample by the rule, and its report prints heat but no fuel flow. The law misses its nine
  numbers by 21%: the flow is 12 to 14% too low, the water of two runs 35 and 48% too high.
- **That stack contradicts itself.** Whatever burned, the laboratory's oxygen and carbon dioxide ask for 14.6, 14.4 and 14.2% water there. It measured 11.0, 9.9 and 14.3. At the charge heater the same sum fits
  all three runs within 0.4 points.
- **Its flow may have a simpler reason.** For the printed heat it sends up 12% more dry gas than the charge heater, after a correction for its lower oxygen (6.3 against 6.8%). Four heaters share that stack. The public
  file of the report ends before the refinery's log, so it cannot be checked whether the printed heat covers all four.
- **The fuel sheet is dated 1 June 2021**, a year to the day before the test. That may be a typing error. In all six runs the gas took 2 to 3% less oxygen for each carbon dioxide than this fuel asks for. Either the
  fuel had become richer in carbon, or the analyzers were off on both days.
- **The water in the air counts.** Without it the law would have missed by 6.5% and lost to EPA's factors. `heater::flue` itself takes dry air. The test adds the water.
- **The other choices matter little.** The law misses by 2.3% with the fuel from the printed heat input instead of the meters, by 2.5% with heptane for the heaviest part of the gas, and by 2.9% with the refinery's own
  oxygen analyzer.
- **A measured stack beats the law.** Looked at afterwards: the first run, scaled for fuel and oxygen, foretells the other two within 1.9%. The law misses those by 2.8%, a plain copy by 3.2%.
- **What it says about Taranto.** A fault of 13 to 23% in the law itself is unlikely now. Taranto's fuels or its printed numbers are the likelier place. It is no proof, because those chimneys also burned fuel oil
  and the off-gas of hydrogen units, and this stack neither.

How much fuel a heater needs is another question, and there the law failed (the section before this one).
`cargo test --locked -p forl-unitops --test plant_detroit_heaters -- --nocapture` prints every number, and `scripts/e2e/rc_33_detroit_heaters.sh OUT` compares them with a second calculation.

### Five more heater stacks in Detroit, and the forecast fails

One stack on one day is little. The same refinery tested four more heaters in August 2020, and its coker heater again in November 2022, and measured the flow with a pitot tube. Nobody analyzed the fuel. RC-33.33 asked
whether the law still holds there. The rule was written before a number was read, and it said that the level falls if the law misses by more than 10%. The forecast was posted before flow, water and carbon dioxide were read.

The reports of 2020 print the heat input and the volume of the fuel. Heat over volume says how much hydrogen stands in the fuel: 4% at the coker heater, 62% at the gas oil heater, 30 and 44% at the two reformer heaters. The rest
of the gas keeps the proportions of June 2022. In November 2022 only the heat input is printed, so that gas counts as it was analyzed. The rival, EPA's method 19, gets the report's own fuel factor.

| Mean of all runs | Dry flow, cubic feet a minute | Water, % | Carbon dioxide, % | Miss of the law | Miss of EPA's method |
|---|---|---|---|---|---|
| [Coker heater, August 2020](https://www.deq.state.mi.us/aps/downloads/SRN/A9831/A9831_TEST_20200811.pdf) | 50,175 | 14.25 | 8.15 | -12.5, -0.6, +4.3% | -12.7, +0.9, -0.1% |
| [Gas oil heater, August 2020](https://www.deq.state.mi.us/aps/downloads/SRN/A9831/A9831_TEST_20200813.pdf) | 10,800 | 17.45 | 6.93 | -11.9, +1.6, -1.6% | -12.0, -17.0, +20.9% |
| [Reformer charge heater, August 2020](https://www.deq.state.mi.us/aps/downloads/SRN/A9831/A9831_TEST_20200818.pdf) | 28,875 | 14.68 | 8.60 | -25.9, +6.1, -0.6% | -23.8, +0.4, +1.6% |
| [Reformer interheater, August 2020](https://www.deq.state.mi.us/aps/downloads/SRN/A9831/A9831_TEST_20200819.pdf) | 23,550 | 15.40 | 8.85 | -24.1, +8.5, -7.6% | -20.0, -2.8, +0.4% |
| [Coker heater, November 2022](https://www.deq.state.mi.us/aps/downloads/SRN/A9831/A9831_TEST_20221128.pdf) | 50,167 | 11.97 | 9.57 | -5.0, +22.7, -2.7% | -3.5, +22.5, -5.3% |
| **Root mean square miss of the fifteen** | | | | **12.4%** | **13.0%** |

The misses stand in the order flow, water, carbon dioxide.

- **The flow is why it fails.** (The posted forecast came from the second calculation and misses by 12.3%. The two take the heat of the fuel from different sources.) Every measured flow is higher than the heat input allows, by the law and by EPA's method alike. Either the pitot tubes read high or the printed heat inputs are low. These reports cannot decide it.
- **At the two reformer heaters the heat input is the likelier fault.** Their reports print the same fuel factor for both, which contradicts their own heat and volume. That was noted before the answers were read. In June 2022 the
  charge heater sent up 29,500 to 31,200 cubic feet a minute with 140 million Btu an hour of metered and analyzed fuel. In August 2020 it sent up 28,900, and the report prints 112.
- **The make-up of the gas fits better.** Carbon dioxide is missed by 4.2%, where natural gas's factors miss it by 9.7%. The gas oil heater makes that difference. For its 62% of hydrogen the law gives the fuel factor that the report prints, within 0.3%.
- **One water contradicts its own report.** In November 2022 the laboratory's oxygen and carbon dioxide ask for 14.3% water, and it measured 11.97. In the other four tests the two agree within one point.
- **The variants change little.** The law misses by 11.3% with the hydrogen from the printed fuel factor, by 13.3% with June 2022's gas as analyzed, by 13.5% with methane, and by 12.0% with dry air. With the heat input read as net heat
  it would be 8.8%. That is no finding, because the gas oil heater's factor fits a gross heat. The charge heater of June 2022, scaled to each test, misses by 15.0%.
- **Two slips of ours.** The report of November 2022 also prints a firing rate for each run, in a table without a text layer. The forecast used the first run's for all three. With each run's own the flow would be missed by -4.1% instead
  of -5.0%. And the check that the printed flows come from the gas speed, not from the heat, was made after the score and not before it. They do.

`cargo test --locked -p forl-unitops --test plant_detroit_five -- --nocapture` prints every number, and `scripts/e2e/rc_33_detroit_five.sh OUT` compares them with a second calculation.

### The stack of a hydrogen plant in Detroit

Can FORL foretell what goes up the stack of a hydrogen plant when it knows only how much hydrogen was made? The refinery in Detroit has such a plant. An outside laboratory tested its stack ten times between
2014 and 2023, and Michigan publishes the reports ([the first one](https://www.deq.state.mi.us/aps/downloads/SRN/A9831/A9831_TEST_20140318.pdf); all ten stand in `sources.tsv`). They print the hydrogen of each test, but
neither the feed nor the fuel.

Everything else therefore comes from other plants, and nothing was fitted (RC-33.31):

| Step | Taken from |
|---|---|
| Natural gas, steam, temperatures, pressure, 97% of the carbon monoxide shifted | A design study by [NETL, 2022](https://www.netl.doe.gov/projects/files/ComparisonofCommercialStateofArtFossilBasedHydrogenProductionTechnologies_041222.pdf), case 1 |
| The gas leaves the tubes 20 K short of equilibrium | Measured at the ammonia plant in Kutina |
| 47.7% of the fired heat reaches the tubes | A balance over the same plant's meters and analyses |
| The purifier sells 89% of the hydrogen | A correlation of [IEAGHG, 2017](https://publications.ieaghg.org/technicalreports/2017-TR3%20Reference%20data%20and%20Supporting%20Literature%20Reviews%20for%20SMR%20Based%20Hydrogen%20Production%20with%20CCS.pdf) |
| The purifier's off-gas burns, and refinery gas brings the rest of the heat (42%) | The fuel sheet of the section before this one |

The rule was written before a number was read, and the forecast was posted before the measured flow, water and carbon dioxide were. As a first check the chain ran with all of NETL's own assumptions. It gave NETL's
streams within 1.5% (0.35% in the second calculation, with NASA's gas data).

| Test | Hydrogen, million cubic feet a day | Dry flow, 1,000 cubic feet a minute | Water, % | Carbon dioxide, % |
|---|---|---|---|---|
| | | measured, foretold | measured, foretold | measured, foretold |
| March 2014 | 52.5 | 104.0, 100.9 | 15.4, 16.4 | 17.9, 18.2 |
| March 2015 | 46.0 | 85.2, 85.0 | 15.3, 16.7 | 18.9, 19.0 |
| March 2016 | 59.1 | 127.0, 112.9 | 14.8, 16.5 | 18.2, 18.3 |
| March 2017 | 57.5 | 127.0, 110.5 | 14.7, 16.1 | 18.0, 18.2 |
| March 2018 | 56.0 | 106.0, 106.4 | 15.7, 16.5 | 18.2, 18.4 |
| March 2019 | 56.6 | 111.0, 106.3 | 14.7, 16.4 | 19.0, 18.7 |
| November 2019 | 58.9 | 113.0, 113.9 | 15.4, 16.2 | 17.7, 18.1 |
| October 2020 | 56.8 | 107.0, 109.8 | 15.9, 16.5 | 18.5, 18.1 |
| September 2021 | 55.9 | 116.0, 112.0 | 15.0, 16.4 | 17.7, 17.5 |
| July 2023 | 57.0 | 101.0, 110.8 | 21.1, 16.9 | 18.3, 18.0 |

| Root mean square miss | All thirty | Dry flow | Water | Carbon dioxide |
|---|---|---|---|---|
| **FORL's chain** | **7.0%** | 6.6% | 10.0% | 1.6% |
| NETL's stack, scaled by the hydrogen and set to the measured oxygen | 19.5% | 26.4% | 15.4% | 14.5% |
| EPA's factors for natural gas, with the heat of NETL's furnace | 32.6% | 32.0% | 8.3% | 45.7% |

- **It holds.** 10% was allowed, and both rivals miss by far more.
- **The largest miss is the water of July 2023**, 16.9 against 21.1%. Another table of the same report, at a lower load, prints 15.1 to 15.6%.
- **In the nine tests before that, the water comes out too high every time**, by 4 to 11% of its value. The cause is not known. EPA's factors are nearer in water.
- **The flows of 2016 and 2017 come out 11 and 13% too low.** A second test at most three days later found 119,000 and 117,000 cubic feet a minute there instead of 127,000.
- **The furnace's share decides it.** With the 68% of NETL's plant the chain would have missed by 20.3%. With pentane as the feed it would have missed by 10.5%. The other seven variants stay between 6.7 and 8.6%.
- **The laboratory repeats itself no better.** Looked at afterwards: eight reports hold a second test, one to three days later. The two tests of a report differ by 6.1% once hydrogen and oxygen are made equal. The chain
  misses the second tests by 7.1%.
- **A measured stack does as well.** Also looked at afterwards: the first test, scaled by hydrogen and oxygen, misses the nine later ones by 7.2%, and so does the chain. The chain needed no test of this plant for it.
- **The heat input fits where it was printed.** It comes out within 1.3% in 2014 and 2016 and 7 to 9% too high in the second tests of 2015 and 2021. The first test of 2015 prints 19% less than the chain asks for. That number
  does not fit the flow and oxygen in the same report, nor the 421.9 million Btu an hour printed for a test two days later.
- **What it does not show.** Which feed and which fuel the plant used. Anything about its steam. And whether another hydrogen plant would fit as well.

`cargo test --locked -p forl-unitops --test plant_hydrogen_stack -- --nocapture` prints every number, and `scripts/e2e/rc_33_hydrogen_stack.sh OUT` compares them with a second calculation.

### The cold water of a cooling tower

A refinery gives most of its waste heat to cooling water, and the weather decides how cold that water gets. Until now FORL took the wet bulb and added what the caller supplied. RC-33.34 replaces that with the physics of the tower, and tests it
on a real one: a pilot tower at the Plataforma Solar de Almería in Spain, whose operators published [147 steady points from three campaigns](https://zenodo.org/records/10806201) (Palenzuela, Roca and Serrano, CIEMAT, 2024). No refinery tower with
measured points was found. RC-33.35 then tried the same tower in a [later campaign](https://zenodo.org/records/17312546). The first forecast held and the second failed, so the tower is at level 2.

**The model.** Water falls through a fill and air rises past it. At each height the water loses heat by warming the air and by evaporating into it. The equations are Poppe's, as
[Giovannini and others](https://cris.unibo.it/retrieve/4c1df305-4a85-4722-957a-f040428dffba/Giovannini_2022_J._Phys.%20_Conf._Ser._2177_012009.pdf) print them: the evaporated water leaves the stream, and air that is fuller than saturated carries mist.
The ratio of heat to mass transfer is Bosnjakovic's, from [Erens and Dreyer](https://scielo.org.za/pdf/rd/v5/01.pdf). FrankenSim gives the boiling pressure of water and the heats of air and vapor. The fill has two fitted numbers, `Me = 1.290 (water/air)^-0.761`.

**The first test holds.** The rule was on the bead before any calculation. The two numbers were fitted to sixteen points of the first campaign, four water flows by four fan speeds. The forecast for the other campaigns was fixed there by its SHA-256 at 18:39:43 UTC on
2026-12-23, and the answers were read at 18:39:54. Level 3 asks for a root mean square miss of at most 1.0 K, and for less than each of four simpler rules, fitted to the same sixteen points.

| Cold water at the 114 points of the second campaign | Root mean square miss | Mean miss |
|---|---|---|
| **The tower** | **0.65 K** | +0.10 K |
| Warm water minus a power of the flow ratio times the distance to the wet bulb | 1.95 K | -1.75 K |
| A straight line in wet bulb, air, warm water and both flows | 5.54 K | -4.13 K |
| A constant share of the distance to the wet bulb | 6.58 K | -6.05 K |
| Wet bulb plus a constant, FORL's rule until now | 8.91 K | -7.84 K |

- **It holds.** 97 of the 114 points are within 1 K. The sixteen points of the fit had air of 33 to 40 °C, the 114 had 9 to 39 °C. The rules that learned from hot days alone fail on the cool ones, and the physics carries over.
- **Where it misses.** Below 8 m³/h of water the forecast is 1.1 K too cold on average, from 8 to 16 m³/h 0.7 K too warm, and above 20 m³/h it misses by 0.2 K (root mean square). One power law for the fill does not follow it over the whole range. The worst point is 2.1 K too cold.
- **The choices matter little.** Merkel's older and simpler equations miss by 0.66 K, a Lewis factor of one by 0.65, sea level instead of 503 m by 0.66, and separate exponents for water and air by 0.62.
- **One choice matters.** The dataset gives the air's flow as a curve of the fan's speed "in percent". Read that way, the same sixteen points are missed by 2.7 K and the forecast by 2.3 K. Read in hertz, with 50 Hz as 100%, the fit misses by 0.25 K. That was decided on the
  sixteen points, before the forecast.
- **Consumed water, judged by itself,** is 5.8% too little in sum, and 12.5% at a point on average (root mean square). The rule that all heat evaporates water gives 5.0% too much and 16.1%. So it passes, with a small margin. At the seventeen points of the third campaign the simple
  rule is the nearer one, 6.1% against 11.5%. One point consumed about twice what its heat can evaporate, so the meter may count more than evaporation.
- **The third campaign is no forecast.** The file of the first campaign holds the seventeen points of the third as well, and the second file one of them. That was found when the first file was opened for the fit, and the rule was changed on the bead before any calculation: only the points
  that stand nowhere else are judged. The seventeen are missed by 0.63 K.
- **The authors do better on their own tower.** Their abstract gives 0.87% for the cold water with Poppe's equations and 3.74% for the consumed water (mean absolute, [Serrano and others 2024](https://dspace.umh.es/handle/11000/35400)). FORL has 1.5 and 8.6% on the second campaign. The abstract does not say which points these
  are.

**The second test fails.** The same authors published 24 more points in 2026, measured from December 2024 to July 2025 on the same plant. One of them stands there twice, and in one the tower is off, so 22 are judged. Nothing was fitted again, and the rule was the
same. The forecast was posted at 19:04:50 UTC on 2026-12-23, and the answers were read at 19:05:01.

| Cold water at the 22 points of the later campaign | Root mean square miss | Mean miss |
|---|---|---|
| **The tower** | **1.33 K** | -0.54 K |
| Warm water minus a power of the flow ratio times the distance to the wet bulb | 1.96 K | -1.71 K |
| A straight line in wet bulb, air, warm water and both flows | 4.80 K | -4.30 K |
| A constant share of the distance to the wet bulb | 6.42 K | -5.28 K |
| Wet bulb plus a constant, FORL's rule until now | 9.68 K | -7.55 K |

- **It misses the limit of 1.0 K,** and so the tower falls to level 2. It is still nearer than the four simpler rules, and 18 of the 22 points are within 1 K.
- **Little water does it.** Three points have less water than the fit ever had: 5.9, 6.0 and 7.8 m³/h, where the fit begins at 7.9. They are 5.0, 2.3 and 1.8 K too cold. All three also bring hot water, of 40 to 54 °C, so these points cannot say which of the two is the cause.
- **The first test had shown it.** 14 of its 114 points had less water than the fit, and they were 1.1 K too cold on average. FORL let the law run on below its fit all the same. Now the fill of this tower carries the range of flows for which it was held against measurements, and the tower
  refuses outside it. Inside, the law misses by 0.51 K at 100 points of the first test and by 0.52 K at 19 of the second. Those two numbers are no forecast, because the limit was chosen when the answers were known.
- **New numbers would not help enough.** Fitted to these 22 points themselves, the law still misses by 1.00 K, and with an exponent each for water and air by 0.67 K. So the form of the law is too simple for little water. A better one can only be judged on points that nobody here has read.
- **Consumed water passes again,** 1.1% too little in sum and 11.0% at a point (root mean square). The rule that all heat evaporates water gives 11.1% too much and 16.8%.

What this does not show: another tower. The two numbers of the fill belong to this one, and a refinery's tower has another fill, far more water, and wind. Drift and blowdown are not in the model. The tower is not yet part of the refinery of this document.

The licence of the dataset contradicts itself. Its record page and its README say CC BY 4.0, and a file `LICENSE.md` in the archive holds the text of CC BY-SA 4.0. FORL uses it under CC BY 4.0, names the authors, and has not changed a number.

`cargo test --locked -p forl-flowsheet --test cooling_tower -- --nocapture` prints every number, and `scripts/e2e/rc_33_cooling_tower.sh OUT` compares them with both posted forecasts and a second calculation, which integrates along the height instead of the temperature.

### A steam condenser from the laws of water alone

The same plant in Almería has a surface condenser: 96 horizontal tubes of 3 m, steam outside, cooling water inside in four passes. Its operators published [31 steady points](https://zenodo.org/records/17312530) and 24 more with the
[combined plant](https://zenodo.org/records/17312546) (Palenzuela, Roca and Serrano Rodríguez, CIEMAT, 2026), and the tubes are printed in [Serrano Rodríguez's thesis](https://doi.org/10.5281/zenodo.18756029). RC-33.36 asked whether physics alone, with nothing
fitted, foretells how warm the cooling water leaves. **It does not. The forecast fails by a factor of five.**

**The model.** Steam condenses as a film on each tube (Nusselt), the lower tubes get the condensate of the upper ones (Eissenberg's measured factor, printed by
[Demirel 1980](https://calhoun.nps.edu/entities/publication/3e569ada-e5b1-4bed-bdab-4c7b41b8b053)), heat passes the metal and the maker's fouling, and the water takes it up by Gnielinski's law. Density, heats, viscosity and conductivity of the water come from
FrankenSim's IAPWS equations at every step along the tubes. The steam is pure and has one temperature.

**The test.** The rule was on the bead before any value was read. Steam temperature, water flow and inlet temperature were read first, the forecast was posted at 19:35:25 UTC on 2026-12-23, and the outlet temperatures were read at 19:35:44. Level 3 asked for a root
mean square miss of at most 0.5 K, and for less than each rival.

| Water's outlet temperature at 54 points | Root mean square miss | On the 38 points that no rival has seen | Mean miss |
|---|---|---|---|
| **The law, nothing fitted** | **2.56 K** | 2.74 K | +2.38 K |
| The water leaves as warm as the steam | 3.46 K | 3.69 K | +3.29 K |
| A handbook's coefficient, 2,750 W/(m²·K) | 2.43 K | 2.51 K | +2.22 K |
| One coefficient fitted to sixteen of the points, 1,297 W/(m²·K) | 0.91 K | 0.95 K | -0.08 K |

- **It is too warm at every point,** by 1.1 to 5.3 K. The real condenser passes 770 to 1,880 W/(m²·K) and the law 1,740 to 3,490, twice as much on average. A middling number from a handbook does better than the physics.
- **Too much steam condenses too,** 1.34 times what the plant measured, on average. The steam follows from the same heat, so this is the same failure and no second one.
- **No choice in the law would have saved it.** Without the bundle's factor it misses by 2.62 K, with Nusselt's own by 2.33, without fouling by 2.69, with the entrance of the tubes by 2.60, and with 96 tubes in each pass by 3.23.
- **The instruments are not the reason.** The heat of the condensed steam is 0.94 to 1.15 times the heat that the water took up, 1.02 on average.
- **The laws are not mistyped.** FORL's film and tube agree with FrankenSim's own `fs-multiphase` and `fs-convection` at all 55 points, and a second calculation in Python with another set of water equations gives the same outlets within 0.005 K.
- **What is missing, looked at when the answers were known.** At the 22 points where the condensate leaves less than 0.6 K colder than the steam, the plant has 3.0·10⁻⁴ m²·K/W more resistance than the law, nearly the same everywhere. That is what dirt does, and it would be
  fourteen times the maker's fouling. Where the condensate leaves 1.5 K colder or more it is 6.1·10⁻⁴. Air in the shell or condensate standing between the tubes would do that. The records cannot tell which.
- **Fitting the dirt is no better than fitting one number.** Set on the first campaign, a fouling of 2.9·10⁻⁴ inside the tubes misses the other two by 0.93 K, where one coefficient for everything misses them by 0.95 K.

So this law alone earned level 0. It says what a clean condenser without air could do, which is a limit and no forecast. The next section holds it, and a law for condensers in service, against two others. The dataset is under CC BY 4.0,
and no number was changed.

`cargo test --locked -p forl-flowsheet --test condenser -- --nocapture` prints every number, and `scripts/e2e/rc_33_condenser.sh OUT` compares them with the posted forecast, the second calculation and FrankenSim's laws.

### The condenser of a real power plant

A refinery's turbine ends in a condenser, and the colder it is the more power the turbine gives. FORL's condenser had failed in Almería, so RC-33.80 held it against two real ones, and gave it a second law for condensers in service.
**That law hits a Polish 200 MW unit: the steam's pressure within 0.16 kPa over five loads, where 0.2 were allowed. For new tubes the old law misses by 11 to 28 in 100 where 10 were allowed. By the rule that was stamped before, condensers rise from level 0 to level 2.**

**Two laws.** What a single tube condenses is Nusselt's film. In a bundle less of it is left, because condensate rains on the lower tubes, air gathers and steam has to find its way. The old law takes Eissenberg's factor from a laboratory, here 0.74 to 0.91.
The new one is what [twelve condensers of the Tennessee Valley Authority](https://www.osti.gov/servlets/purl/10156819) kept shortly after cleaning (Rabas, Argonne 1992): 0.56, 0.50, 0.45 and 0.42 for four designs, **0.484 on average**. Water, tube and metal are the same in both. Nothing is fitted to either judge.
FORL can now also find the steam's temperature by itself: the one at which the water takes just the heat that the steam brings.

**What was foretold.** Two outside authorities stamped the rule at 06:47:22 UTC on 26 December 2026 and 340 numbers at 07:08:07. The measured temperatures and pressures were read after that.

| Judgment | FORL's miss | Allowed | |
|---|---|---|---|
| New tubes with distilled water at [Humboldt Bay](https://www.osti.gov/servlets/purl/10173551), eight coefficients, old law | 11.4 in 100 | 10 | fails |
| New tubes with sea water there, eight coefficients | 110.7 in 100 as printed, 27.7 mended | 10 | fails |
| Better than the standard of the Heat Exchange Institute, distilled water | 9.8 against 12.2 in 100 | smaller | holds |
| Better than a handbook's 2,750 W/(m²·K), all sixteen | 78.7 against 58.3 as printed, 21.2 against 23.5 mended | smaller | fails as printed |
| Coefficient of the [Polish unit's](https://journals.pan.pl/Content/121377/PDF-MASTER/art03_final.pdf) condenser, five loads, new law | 14.6 in 100 | 15 | holds |
| Its steam's pressure | 0.163 kPa | 0.2 | holds |
| The new law against the old one there | 14.6 against 49.1 in 100 | smaller | holds |
| Against the formula of the unit's own authors | 0.163 against 0.049 kPa | smaller | fails |
| Heat of steam and water, all states | below 1e-9 | 1e-9 | holds |

| Load, MW | Steam, kPa: FORL | Measured | The authors' formula | Water's outlet, °C: FORL | Measured |
|---|---|---|---|---|---|
| 140 | 1.92 | 2.1 | 2.04 | 13.40 | 13.54 |
| 160 | 2.30 | 2.4 | 2.43 | 16.05 | 16.17 |
| 180 | 2.30 | 2.5 | 2.43 | 15.37 | 15.48 |
| 200 | 2.52 | 2.7 | 2.65 | 16.33 | 16.42 |
| 225 | 3.07 | 3.2 | 3.20 | 19.02 | 19.04 |

- **It holds narrowly, and the gauge could turn it.** FORL's coefficient is too high at every load, by 8 to 22 in 100, and its pressure always too low. The paper prints the pressure to one decimal of a kPa. If the true ones were 0.05 kPa lower, the miss would be
  9.9 in 100, and if they were 0.05 higher, 19.4, which fails. Five loads of one condenser are one plant and no five witnesses.
- **The authors' formula is three times better, and it may be.** It is set on a known state of this very condenser, and it returns the largest load to the last digit. FORL knows only the [sizes of the condenser](https://www.mdpi.com/1099-4300/18/12/444) and its rated heat.
- **The factor matters more than anything else.** With the laboratory's the pressure misses by 0.39 kPa. With the lowest of the four designs, Kingston, it would miss by 0.07, with the highest, Gallatin 1 and 2, by 0.26. A little dirt, as the maker of
  Almería's condenser allows it, would give 0.12, and a metal of 45 W/(m·K) 0.13. The papers name no metal. FORL takes [admiralty brass](https://www.metalalloyscorporation.com/pdf/admiralty-brass-tubes.pdf) with 111 W/(m·K).
- **The paper on Humboldt Bay has two cells in the wrong rows.** As printed the old tube D3 leaves colder than it turned, 86.4 after 87.0 °F, in steam of 120.85 °F. D2's turning temperature stands in D3's row and D3's in D2's. The verdicts count as printed. Mended, sea water still fails.

New tubes at Humboldt Bay turn and leave as warm as this, in °F, with steam at 120.85 and water at 58.2 to 58.8:

| Tube | Water | Turning: FORL | Measured | Outlet: FORL | Measured |
|---|---|---|---|---|---|
| A1 | distilled | 93.1 | 94.2 | 111.2 | 111.2 |
| A2 | sea | 93.0 | 92.9 | 111.2 | 109.3 |
| B1 | distilled | 92.9 | 89.4 | 110.5 | 108.0 |
| B2 | sea | 93.1 | 88.2 | 110.9 | 106.3 |
| C1 | distilled | 93.3 | 94.0 | 110.6 | 109.4 |
| C2 | sea | 93.4 | 92.2 | 110.8 | 106.5 |
| D1 | distilled | 93.6 | 90.9 | 110.9 | 108.7 |
| D2 | sea | 93.6 | 87.0 (printed in D3's row) | 111.1 | 105.3 |

- **On average the laboratory's factor is right there, place by place it is not.** The authors work out what each place keeps of the film: 0.80 on average, and FORL has 0.81. But they find 0.96 at the lowest place, where FORL's law of rows has its least, 0.77, and 0.65 at one in the middle.
  Rows of tubes alone do not order the places of a real bundle.
- **New tubes are a special case.** The authors think that steam condensed on them partly in drops, which passes more heat than a film. After about 80 days the bundle kept 0.55 of the film on average instead of 0.80. That is near the new law's 0.48, which is meant for such tubes.
- **Old tubes are dirty.** After about forty years in service they pass so little heat that 14 to 85·10⁻⁵ m²·K/W of dirt would have to lie on them. FORL has no law for dirt that grows.
- **In Almería the new law helps little.** Those answers were known, so this judges nothing: 2.17 K instead of 2.56, and a handbook's number has 2.43. That small condenser has more against it than large ones in service.
- **The authors' own coefficients** lie 2 in 100 below those that follow from their temperatures, flows and area. Against theirs the first miss would be 13.4 in 100.

**Known before, or done other than the rule says.** The report's words already said that the best place was the one that FORL's law puts last. One line that the rule names as a setting stayed covered, because its number repeats an answer. The page of the Copper
Development Association refuses programs, so the brass comes from a maker's sheet that prints the same number. The invented condenser on which the rule was tried has the tubes, length, passes and flow of the real one. No answer went into it, but that unit may have been met before.

A second calculation in Python, with other equations for water and another way along the tubes, finds the 340 foretold numbers within 0.003 K and 3 in 10,000. **Not here:** dirt that grows, air and the steam's speed.
The refinery's own condenser follows two sections below.

`cargo test --locked -p forl-flowsheet --test condenser_service -- --nocapture` prints every number, and `scripts/e2e/rc_33_condenser_service.sh OUT` runs it beside the second calculation.

### What warm water costs a turbine

On a hot day the river or the cooling tower gives warmer water, the steam behind a turbine condenses at a higher pressure, and the turbine gives less. RC-33.81 held FORL's condenser and FORL's turbine together against [1,382 hours of a real 200 MW unit](http://pubs.sciepub.com/ajer/3/1/3/ajer-3-1-3.pdf), a January and a July (Laskowski and others 2015).
**One of six forecasts holds. With nothing set on the plant FORL misses the steam's temperature by 0.88 K in January and by 1.47 K in July. Set on January, it misses July's steam by 1.18 K where 0.8 were allowed, and says that the warm water costs 6.1 MW where the plant lost 4.2. The condenser stays on level 2 and the turbine on level 1.**

**How the hours were read.** The paper prints no table. It shows nine charts with one mark for each hour, drawn as vectors. A program read their coordinates from the paper's file, to one part in 1,273 of an axis or finer. The authors reserve all rights, so the repository keeps the first hour of every twelve, 116 in all, and the programs that read the rest.

**What was foretold.** Two outside authorities stamped the rule at 16:10:19 UTC on 26 December 2026. The first forecast knew the water's temperature and the steam's flow of each hour, and was stamped at 16:13:14. Then January was opened, five numbers were taken from it, and the forecast of July was stamped at 16:28:42. July's marks were read after that.

| Judgment | FORL | Allowed, or the copy | |
|---|---|---|---|
| Steam with nothing set, January and July | 0.88 and 1.47 K | 1.5 K, and better than the design's one coefficient: 1.21 and 1.41 K | fails in July, by 0.06 K |
| July's steam, set on January | 1.18 K | 0.8 K | fails |
| Better than January's one coefficient | 1.18 K, better on 3 of 31 days | 0.84 K, 21 days | fails |
| July's power, set on January | 4.5 in 100 | 3 in 100 | fails |
| Better than January's line of power over steam, and than January's efficiency | 4.5 in 100, better on 31 and 25 of 31 days | 10.3 and 5.9 in 100, 21 days | holds |
| What the warm water costs, mean of July | 6.06 MW | 4.23 MW within 15 in 100 | fails, 43 in 100 too much |
| Heat of steam, power, water and condensate, every hour | 8.2e-12 | 1e-9 | holds |
| Second calculation, 580 temperatures and 348 powers | 0.0012 K and 0.000015 | 0.01 K and 0.001 | holds |

July's water is 11 K warmer than January's. The means of July, in °C and MW:

| | Steam | Power | Cost of the warm water |
|---|---|---|---|
| Measured | 34.68 | 42.22 | 4.23 |
| FORL, set on January | 33.82 | 41.24 | 6.06 |
| One coefficient and one efficiency, set on January | 34.48 | 39.88 | 6.56 |
| A line of power over steam, set on January | | 46.45 | 0 |

**Where the misses come from.** All of this was worked out after the judgments and changes none of them.
- **The rule mixed two meters that disagree.** It took the flow of water from the heat that the plant's meter gives the water, and the condenser's heat from the steam. In January the water takes 91.3 in 100 of what the steam still holds by its dryness, in July 103.5 (medians). So FORL's condenser was set on a January that does not close, and its factor came out at 0.590.
  With the steam's heat on both sides January gives 0.483, next to the 0.484 of the twelve American condensers. July's steam is then missed by 0.75 K, 0.04 on average, and one constant coefficient misses by 0.91 K. With the meter's heat on both sides FORL misses by 1.03 K and the coefficient by 1.63.
  Either way FORL's law comes nearer than a constant. That is hindsight, and the rule's own way is the one that counts.
- **July's steam came to the turbine a little hotter and at a higher pressure:** 172 instead of 168 °C, and 5 in 100 more pressure for the same flow. With that known FORL's power misses by 3.6 in 100 and its cost is 5.2 MW. So a good part of the cost that FORL gets wrong is not the water's.
- **The plant's turbine gets better in summer than FORL's does.** Its efficiency rises from 0.847 to 0.892, FORL's from 0.846 to 0.875. FORL's line of Sun and Smith knows no loss that shrinks when the steam leaves slower. The authors warn that this efficiency closes the balance of the whole turbine, so it carries every other meter's error.
- **FORL's power bends too much with the steam.** In January it is 5.0 in 100 too low at little steam and 4.6 too high at much. The factor on its height is 1.10.
- **The authors' own words agree with the measured cost.** They put it at around 5 MW for water about 10 °C warmer.
- **The laboratory's factor for the bundle would miss by 1.99 K in January and 2.74 in July.** The five loads of RC-33.80 ask for a factor of 0.40.

**Known before, or done other than the rule says.** The check of the reading failed at one of four ends: January's coldest hour has 6.99 °C where the paper says 9. A second program that measures pixels finds the same hour and the same number, so nothing was mended and no hour was left out.
The search for the condenser's factor broke off at its first try with real numbers and was mended before the second stamp. No law changed, and an invented plant gives the same 1,397 rows as before. The forecast said that the judgments on power would probably both fail. One of them held.

**Not in it:** a turbine's leaving loss, air in the condenser, dirt over a season, the turbine before its last part, and heat that the plant may sell in winter.

A second calculation in Python, with other equations for water and steam, finds both forecasts again for the 116 hours: 580 temperatures within 0.0012 K and 348 powers within 2 in 100,000.
`cargo test --locked -p forl-flowsheet --test turbine_seasons -- --nocapture` runs both laws over the 116 hours, and `scripts/e2e/rc_33_turbine_seasons.sh OUT` runs it beside the second calculation. For all hours `scripts/plant/turbine_seasons/replay.sh PAPER.pdf OUT`
reads the charts from the paper's file, foretells and judges again. Its programs are unchanged since the stamp.

### The refinery's own condenser, and a year of weather

Until RC-33.82 only a number stood behind the refinery's turbine: 0.05 bar, copied from Taranto, in every hour and in every weather. Now there is a condenser with tubes. Its pressure follows from the steam and from the cooling water, and the water from the tower in the hour's own air. So FORL can say what a hot day costs the refinery in electricity.
**The condenser's law was judged once more, at [Qinshan's third plant in China](https://doi.org/10.4236/epe.2013.54b108), by a forecast stamped before its tests were read. The coefficient is hit within 11.6 in 100, where 15 were allowed. The steam's pressure is missed by 0.205 kPa where 0.2 were allowed, and two guesses that know the design come nearer. The condenser stays on level 2.**
**In Detroit's air of 2019 warm water costs the usual refinery's turbine 0.96 GWh over the year, 1.3 in 100 of what the turbine's last part would give. Nobody has measured that.**

**What was foretold.** Two outside authorities stamped the rule at 17:51:12 UTC on 26 December 2026 and FORL's numbers for Qinshan at 17:57:54. The results of the plant's two tests were read after that. FORL was told the titanium tubes, the heat, the water's speed and both its temperatures, and as much area as the design's own coefficient asks for.

| | Design | First test | Second test | Miss over both tests |
|---|---|---|---|---|
| Coefficient as printed, W/(m²·K) | 2,880 | 2,825 | 2,483 | |
| FORL | 2,974 | 2,986 | 2,866 | 11.62 in 100 |
| Steam's pressure as printed, kPa | 4.90 | 4.89 | 4.20 | |
| FORL | 4.83 | 4.79 | 3.93 | 0.2053 |
| The design's coefficient, kept | 4.90 | 4.86 | 3.92 | 0.1995 |
| The design's coefficient, corrected with the paper's own equations for the water's speed and temperature | 4.90 | 4.84 | 4.01 | 0.1360 |

- **More than half of the miss may be dirt.** The authors charge 90 of the first test's coefficient and 253 of the second's to fouling. Given back, FORL lies 2.5 and 4.7 in 100 too high. That is hindsight and the authors' own split. FORL knew of no dirt, and neither did the two guesses.
- **From the design to the second test the coefficient falls by 13.8 in 100.** FORL sees 3.6 of that, from the colder water, and the paper's equations 5.1.
- **What other choices would have given:** the laboratory's factor for the bundle misses the coefficient by 42.5 in 100. A metal of 16.4 W/(m·K), which other makers print for this titanium, gives 8.8 in 100 and 0.158 kPa, and would have passed. So would a factor set on the design, with 8.5 and 0.153.
- **The forecast read too much into covered digits.** It said that the second coefficient is at most 2,460 and expected the first judgment to fail. The paper prints 2,483, because two percentages of one table are shares of different numbers, and the judgment held.
- **A condenser in bad condition is another matter.** Unit 8 of [a coal plant in Indonesia](https://irjiet.com/article_file/IRJIET10100221793283560.pdf) prints 28 days of a December. Its steam is 6.9 K warmer than FORL's on average, 4.7 at least and 9.4 at most. Its authors suspect dirt and air. Between 24 and 66·10⁻⁵ m²·K/W more resistance in the tubes would explain it. That unit judged nothing, and this repository keeps seven of its days.

**The condenser.** Tubes, length, metal and the two passes are those of the Polish unit above. Only their number is the refinery's own: 889 in a pass, the fewest that keep Taranto's 0.05 bar when the last part of the turbine is full and the water comes at 16 °C. That makes 1,508 m². Before the crude was washed 888 were enough. Each kilogram of water takes what warms it from 16 to 27 °C, so the flow follows the heat. Pressure and power are found together.

| 4 February 2019, hour of UTC | Steam, t/h | Pressure, kPa | Water in the tubes, m/s | Last part, MW | The same at a fixed 0.05 bar |
|---|---|---|---|---|---|
| 23, least steam | 22.3 | 3.86 | 0.5 | 3.15 | 3.00 |
| 0 | 58.9 | 4.59 | 1.4 | 8.41 | 8.31 |
| 3 | 82.6 | 5.35 | 2.0 | 10.61 | 10.71 |
| 11, most steam | 114.3 | 6.95 | 3.0 | 10.49 | 10.98 |

Over this day the turbine gives 0.05 MW less on average than the fixed pressure said. In the hours with little steam it gives more. The table is from before RC-68. Since then about 1.5 t/h less come to the condenser: 57.4 t in the first hour, and 20.8 to 112.7 over the day.

**The year.** The refinery stands in its usual hour, and Detroit's airport gives the air of each hour of 2019. While the fans can hold 16 °C they do. If they cannot, they run at full speed and the water gets as warm as it must.

| 2019 | Hours answered | With water above 16 °C | Mean water, °C | Warmest | Lost, MWh | Of that with water at the wet bulb |
|---|---|---|---|---|---|---|
| January to March | 2,156 | 27 | 16.0 | 19.1 | 2 | 0 |
| April | 720 | 143 | 16.3 | 20.4 | 11 | 0 |
| May | 743 | 447 | 17.9 | 24.5 | 75 | 12 |
| June | 720 | 686 | 20.2 | 26.2 | 161 | 42 |
| July | 736 | 736 | 23.2 | 28.9 | 280 | 151 |
| August | 740 | 740 | 21.8 | 26.9 | 228 | 90 |
| September | 717 | 712 | 21.1 | 26.5 | 194 | 60 |
| October | 656 | 290 | 17.2 | 26.1 | 43 | 10 |
| November and December | 1,456 | 32 | 16.0 | 17.9 | 2 | 0 |
| All answered hours | 8,644 | 3,813 | | 28.9 | 995 | 366 |

- **The hardest hour** began at 17:00 UTC on 19 July. The wet bulb stood at 27.1 °C, the water came back at 28.9, the steam condensed at 9.1 kPa, and the last part gave 8.34 MW instead of 9.01.
- **More than a third of the loss is the weather's.** No tower brings water below the air's wet bulb. With water as cold as that, though never under 16 °C, 0.37 GWh would still be lost. The rest is this tower's, which was sized on a day in February. One sized for summer would lose less.
- **More cells help a little.** With 3,603 cells instead of 3,278 the year loses 0.89 GWh instead of 1.00. That is the most that FORL answers for: with one more, each cell gets less water than any pilot tower ran with, and every hour is refused. The rule asked for twice the cells. The second calculation, stretched beyond what was measured, says 0.50 GWh for them.
- **The refinery never runs short in its usual hour.** After pumps, fans and the loop of propane 5.2 to 7.4 MW are left, in the 5,316 hours whose fans FORL can answer for. Running all fans at full speed whenever there is no frost would waste 0.77 GWh.
- **Every hour is counted once:** 5,316 answered, 3,328 answered but for the fans' power, because in frost FORL's moist air ends, none refused, 106 with incomplete reports only, 10 without a report. The sums are not scaled up for the missing ones.
- **Tables and numbers are those since the sulfur plant (RC-60),** whose steam lets more reach the condenser. The unit for its tail gas (RC-68) takes 1.5 t/h of that again, which they do not show. Nor do they show the desalter (BD-112.1), since which there is less steam: warm water now costs 0.92 GWh in the year, 0.34 of it the weather's, and 3.6 to 5.7 MW are left instead of 5.2 to 7.4. With RC-33.89 ("Nothing for free", below) the year lost 0.95 GWh, and 1.41 before a deaerator took its steam. The checks below are those of RC-33.82.
- **Remember RC-33.81.** At a real unit FORL overstated the cost of warm water by 43 in 100.

| Check | Found | Allowed |
|---|---|---|
| Heat of the condenser in 24 hours of the day, and in 8,644 of the year | 4.1 × 10⁻¹² and 4.5 × 10⁻¹² | 10⁻⁹ |
| Heat of the tower in the same hours of the year | 4.4 × 10⁻¹⁶ | 10⁻⁹ |
| Water above the air's wet bulb, least of all hours | 1.8 K | 0 |
| Warmer water never lowers the pressure and never raises the power | holds | 10⁻⁹ |
| Second calculation of the day, 552 numbers: pressures, powers, temperatures | 0.4 and 0.06 in 1,000, 0.0074 K | 2 and 1 in 1,000, 0.01 K |
| Second calculation of 119 hours of the year, 1,355 numbers, without the fans: the same | 0.4 and 0.2 in 1,000, 0.0077 K | 2 and 1 in 1,000, 0.01 K |
| The fans' power in the 24 hours of the day | 0.9 in 1,000 | 1 in 1,000 |
| The fans' power in 71 of the 119 hours | 1.4 in 1,000, and 8 hours above 1: **fails** | 1 in 1,000 |
| FORL's library against the stamped forecast for Qinshan: coefficient and pressure | 0.2 and 0.09 in 1,000 | 2 in 1,000 |
| Numbers of the day that moved and do not hang on the condenser | 0 of 300,288 | 0 |
| Time for the 24 hours | 1.02 times as long, over two pairs | 1.1 |

**The fans' power fails by the letter, and the reason is known.** FORL takes the heat of the gases in air from GRI-Mech's records and the script from NASA's. With GRI-Mech's in both, the fans agree within 6 in a million and the water within 0.00002 K. The rule allowed for no difference between two published tables, so the judgment stays a failure.

**Not here:** products that get warmer when the water does, and with them drums, columns and yields. Air in the steam, dirt that grows, the turbine's leaving loss, and another crude or load over the year are missing too.

`crates/forl-archetype/src/site/condensing.rs` has the condenser and `examples/weather_year.rs` prints the year, in about two minutes. `cargo test --locked -p forl-flowsheet --test condenser_qinshan --test condensing --test weather_year -- --nocapture` prints every number of the judgment, and `scripts/e2e/rc_33_condensing.sh OUT` repeats the second calculations, judges the whole year and plants faults that the checks must find.

### The water of an air cooler

Where water is short, or warm enough, a refinery cools with air. Fans blow it across finned tubes, and the weather decides again. The plant in Almería has such a cooler: 60 copper tubes with aluminium fins, 3.6 m long, through which the water passes three times. Its operators published
[54 steady points from two campaigns](https://zenodo.org/records/17312369), and the cooler also ran at 18 points of the [combined plant](https://zenodo.org/records/17312546) (Palenzuela, Roca and Serrano Rodríguez, CIEMAT, 2026). RC-33.37 fitted two numbers to the first campaign
and foretold the other two. **The forecast holds.** It is a pilot cooler. No refinery's with measured points was found.

**The model.** The water runs through three rows of tubes and the air crosses them one after the other, so that the coldest water meets the freshest air. Inside the tubes stands Gnielinski's law with FrankenSim's water. Copper, fins and air are one conductance, `37.6 (air / air at full speed)^0.787`
in W/(m·K) of tube. These are the two fitted numbers. The shape of the fins cannot give them, because the distance between the tubes is not printed. The air's flow follows from the fan's speed by the line that
[Serrano Rodríguez's thesis](https://doi.org/10.5281/zenodo.18756029) prints. The air is dry.

**The test.** The rule was on the bead before any value was read. First the settings and what comes in were read, then the outlet of the first campaign for the fit. The forecast was posted at 20:10:20 UTC on 2026-12-23, and the other outlets were read at 20:10:41. Level 3 asked for a root mean square miss
of at most 1.0 K, and for less than each rival, in each campaign by itself.

| Water's outlet temperature, root mean square miss | Second campaign, 22 points | Combined plant, 14 points |
|---|---|---|
| **The law, two fitted numbers** | **0.34 K** | **0.29 K** |
| A share of the distance between water and air that follows both flows, three fitted numbers | 0.34 K | 0.37 K |
| A straight line in air, water, fan and flow, five fitted numbers | 0.99 K | 1.56 K |
| A handbook's coefficient, 675 W/(m²·K) of bare tube | 1.80 K | 1.85 K |
| A constant share of the distance | 2.08 K | 2.82 K |
| The air plus a constant | 4.72 K | 6.02 K |

- **The lead over the best rival is thin.** In the second campaign it is 0.335 against 0.344 K. When the points are drawn again at random, the law is nearer in 59% of the draws there and in 90% at the combined plant. So the law is good to a third of a kelvin, but these points do not show that physics beats a rule of
  thumb that also knows both flows. The law needs one number less, and it can be asked about other tubes. That was not tested.
- **The cooler takes little off the water,** 0.8 to 10.4 K at these points. The miss is 7 and 9% of the heat.
- **Nine points were refused before the forecast,** five and four, because the fan ran faster than in the fit. The kernel may go a tenth beyond the flows of its fit and no further. The law would have missed them by 0.45 and 0.67 K. At one of them the plant's water leaves colder than the air that is printed for it, which no dry
  cooler can do.
- **Half blind at the combined plant.** Its outlets could have been worked out from columns that had been read for the tower. The second campaign was fully blind and holds by itself.
- **No choice in the law decides it.** Water that runs with the air misses by 0.41 and 0.38 K, 20 tubes in each pass by 0.34 and 0.29, air counted by volume by 0.36 and 0.27, and a third number for the water's flow by 0.34 and 0.35.

So air coolers stand at level 3, for this cooler and within the range of its fit. `air_cooler` in `forl-flowsheet` is the kernel. Another cooler needs its own two numbers. The dataset is under CC BY 4.0, and no number was changed.

`cargo test --locked -p forl-flowsheet --test air_cooler -- --nocapture` prints every number, and `scripts/e2e/rc_33_air_cooler.sh OUT` compares them with the posted forecast and the second calculation.

### A gas turbine, foretold two years ahead

A refinery can make its own electricity with a gas turbine, and the hot exhaust then raises steam. Trecate has such a machine. No refinery's hourly record was found, but a power plant in the north-west of Turkey published
[five years of one gas turbine](https://archive.ics.uci.edu/dataset/551/gas+turbine+co+and+nox+emission+data+set): 36,733 hours from 2011 to 2015 (Kaya, Tüfekci and Uzun, CC BY 4.0). RC-33.39 fitted two numbers to the first three years and foretold the last two. **The forecast fails, by a thousandth of a kelvin.** So the gas turbine is at level 1.

**The model.** The weather, the pressure behind the compressor and the temperature before the turbine go in. Air is compressed, methane burns until that temperature is reached, and the gas drives the turbine. This is the cycle of [Morris, NASA TM 78653](https://ntrs.nasa.gov/api/citations/19780022179/downloads/19780022179.pdf), with
FrankenSim's gas data (the posted forecast was calculated with NASA's, see below). The first nozzle of the turbine is choked, so the pressure behind the compressor gives the flow. Out come the exhaust's temperature and the electricity, and also air, fuel and exhaust gas, which the record does not have. Two numbers belong to this machine: the turbine's efficiency, 0.892,
and what its first nozzle lets through. The compressor's efficiency, 0.89, is read off a chart of [Kotowicz and others](https://www.czasopisma.pan.pl//Content/105639/PDF/02_paper.pdf).

**Why the compressor's number is a published one.** The first rule had three fitted numbers. On the years of the fit the third one ran to a compressor without any losses, which no machine has: a better compressor and a smaller machine look nearly alike in this record. The rule was changed on the bead before anything of 2014
or 2015 was read. The change made the law worse on the years of the fit (1.72 instead of 1.29 MWh). The three-number fit was posted and judged as well, and it fails too.

**The test.** Every tenth hour counts. The forecast was posted at 21:32:04 UTC on 2026-12-23, and the answers were read at 21:33:16. Levels 2 and 3 asked for a root mean square miss of at most 3% of the year's mean yield and 5 K in the exhaust, in each year by itself.

| Root mean square miss | Electricity 2014 | Electricity 2015 | Exhaust 2014 | Exhaust 2015 |
|---|---|---|---|---|
| **The law, two fitted numbers** | 1.89 MWh, 1.4% | 2.48 MWh, 1.9% | **5.001 K. Fails** | 4.66 K |
| The law, three fitted numbers | 1.52 MWh | 1.79 MWh | 5.005 K | 4.67 K |
| A straight line in all seven inputs, eight fitted numbers | 1.15 MWh | 2.05 MWh | 5.39 K | 6.18 K |
| A copy of the most alike hour of the first three years | 2.61 MWh | 3.60 MWh | 3.86 K | 4.18 K |
| A straight line in the best single input | 2.41 MWh | 2.06 MWh | 4.68 K | 5.65 K |
| The mean of the first three years | 13.54 MWh | 16.10 MWh | 5.10 K | 5.62 K |

- **The machine changed, or its instruments did.** In 2011, 2012 and 2013 the law's mean miss of the exhaust stays within 0.3 K. From the first hours of 2014 to the end of 2015 the plant's exhaust is 4.6 and 4.3 K hotter than the law says. The straight line in seven inputs is off by 5.2 and 5.6 K in the same direction. Nobody
  who had only seen the first three years could know it.
- **What may have happened, found after the answers were known.** If the gas before the turbine was 6.5 K hotter than recorded, both answers come back to where they were in the years of the fit, 1.9 K and 2.0 MWh. A worn turbine does not explain it. It would lower the electricity too, and that rose a little against the law. The temperature
  before a turbine cannot be measured directly. It is worked out from a cooler place in the machine ([Kurz and Brun](https://turbolab.tamu.edu/wp-content/uploads/2018/08/Tutorial_7.pdf), "Control Temperature"), so a new setting of the controls is one possible reason. The record does not say.
- **The miss is so thin that the choice of gas tables decides it.** The forecast was calculated with NASA's gas records. FORL has FrankenSim's, which are older. With the same two numbers FORL misses the exhaust of 2014 by 4.905 K, and with two numbers fitted anew it would miss by 4.997 K. On all 36,733 hours, with NASA's records,
  the miss is 5.020 K. All of this was calculated after the answers were known. The forecast that was posted before is the one that counts, and it failed.
- **It would not have reached level 2 in any of these cases.** Level 2 allowed only the straight line in seven inputs to come nearer than the law. The copy of the most alike hour and the line in one input do so as well.
- **For the electricity a straight line does as well as physics.** With eight numbers it misses by 1.2 and 2.0 MWh. The law has two, and it gives the fuel and the exhaust gas too. Nothing here can check those: at the middle hour the law has 407 kg/s of exhaust gas, 7.4 kg/s of methane and an efficiency of 36%.
- **Colder than anything seen.** Fitted only to hours at 15 °C and warmer and asked about the 70 hours below 5 °C, the law misses by 3.5 MWh and 4.3 K, the straight line in seven inputs by 1.7 MWh and 5.3 K, the copy by 6.9 MWh and 3.9 K.
- **Every hour instead of every tenth** gives the same picture: with both numbers fitted and judged on all 36,733 hours, the law misses the exhaust by 5.02 and 4.68 K and the electricity by 1.4 and 1.8%.

`gas_turbine` in `forl-flowsheet` is the kernel. Its numbers belong to this one machine, and it refuses settings outside those of the record. Guide vanes, starts and stops, and the carbon monoxide and nitrogen oxides of the same record are not in the model. No number of the dataset was changed.

`cargo test --locked -p forl-flowsheet --test gas_turbine -- --nocapture` prints every number, and `scripts/e2e/rc_33_gas_turbine.sh OUT` compares them with the posted forecast and the second calculation.

### The steam boiler behind a refinery's gas turbine

Trecate's gas turbine burns gas from its cracker, and a boiler behind it turns the hot exhaust into steam for the refinery. The [technical report of 2012](https://va.mite.gov.it/File/Documento/58677) (page 85) prints this pair in two states: the greatest power, reached at −18 °C, and the power of winter operation at 3 °C. RC-33.41 opened fuel, air, electricity and
the state of the water first, and foretold the steam. **All three steps fail, and the reason is on the sheets: 8 of 141 MW and 12 of 153 MW of the fuel's heat have no place there.** The report does not say whether anything on these sheets was measured, so the unit would stand at level 1 in any case.

**The model.** The first law over the turbine gives its exhaust from fuel, air, steam for the burner and electricity. In the boiler the gas first superheats and boils the water, then it warms the feed water. Where the boiling begins, the gas is some kelvin hotter than the boiling water. That number, the pinch, is the only one to fit. The generator's efficiency (98.6%) and the
heat lost to the surroundings (1% of the fuel for the turbine, 0.1% more with the boiler) come from [NETL's baseline study](https://netl.doe.gov/projects/files/CostandPerformanceBaselineforFossilEnergyPlantsVol5NatGasElectricityGenUnitsFlexOperation_050523.pdf). Gases and steam are FrankenSim's.

**The test.** The rule stood on the bead at 22:15:57 UTC on 2026-12-23. Each step was posted before its answer was read: at 22:17:59, 22:19:12 and 22:22:19, read at 22:18:04, 22:19:20 and 22:22:31.

| Step | Foretold | Printed | Miss | Allowed |
|---|---|---|---|---|
| 1. Winter's steam by the first law, with the chimney's 200 °C known | 71.6 t/h | 60.8 t/h | **+17.8%. Fails** | 5% |
| 2. Frost's steam and chimney by the boiler law | none: the pinch that fits the winter is 71.7 K, and the rule refuses more than 60 | 62.3 t/h, 200 °C | **Fails** | 3%, 5 K |
| 2. Rival: the winter's steam in proportion to the fuel, the same chimney | 66.3 t/h, 200 °C | 62.3 t/h, 200 °C | +6.5%, 0 K | |
| 3. Frost's steam by the first law | 78.1 t/h | 62.3 t/h | **+25.4%. Fails** | 5% |

- **What adds up.** The feed water is the sum of net steam, burner's steam and blowdown within 0.03 t/h. The gas in the chimney is the sum of air, fuel and burner's steam within 0.02%. The fuel's heat is the printed total.
- **The chimney is not the reason.** The refinery's study of the air ([page 19](https://va.mite.gov.it/File/Documento/58679)) prints the same chimney with its diameter, speed and temperature. That gives 526 t/h of gas at 205 °C, and the sheet has 528 t/h at 200 °C. To carry the missing heat, the gas would have to leave at 250 °C in the winter and 271 °C in the frost. The two documents
  may come from one drawing. I looked at this row only after the score, though I had opened it for RC-33.38.
- **The two states contradict each other.** The frost has 9% more fuel, 9% more electricity and 2% more gas, which must then be hotter. The chimney stays at exactly 200.0 °C, and the steam rises by 2.5%.
- **What else would change little.** With ethylene instead of methane as the fuel, the winter's forecast is 72.2 t/h. With the printed capacity of 47 MW instead of the net 46 MW it is 70.3, with NASA's gas records 71.7. If the burner's steam came from the refinery's network it would be 86.1, but the feed water shows that it does not.
- **What may be missing.** A second, colder user of the exhaust that the sheet leaves out would explain it, such as steam at a low pressure. The report mentions none.

`exhaust_boiler` in `forl-flowsheet` is the kernel. It takes a pinch between 3 and 60 K, and one has to be chosen for each boiler. None is fitted. `cargo run --locked -p forl-flowsheet --example turbine_with_boiler` puts an invented boiler with 15 K behind the Turkish turbine.

`cargo test --locked -p forl-flowsheet --test exhaust_boiler -- --nocapture` prints every number, and `scripts/e2e/rc_33_exhaust_boiler.sh OUT` compares them with the posted forecast and the second calculation. `scripts/plant/exhaust_boiler_reference.py --after` prints where the heat of both sheets goes.

### Four columns for light hydrocarbons

FORL had only a shortcut for the columns that part light hydrocarbons in a gas plant or behind a reformer. RC-33.42 to RC-33.44 calculate such a column tray by tray and foretold four measured ones, with nothing fitted.
**All four fail the rule of 2.0 K, the first two for something that I read wrongly.** In the first I took the feed's temperature for the one on its tray. In the second I put a thermometer one tray too low, and there it misses by 0.29 K more than allowed.
With both readings put right the same column misses by 0.96 and 0.93 K. That was found after the answers were known and is no forecast. The other two, behind a reformer, were to decide. One misses by 2.9 K and one by 16, so the unit stands at level 2.

**The model.** On each tray the balances of every substance and of heat close, and the vapor comes part of the way to equilibrium with the liquid. That part is O'Connell's number, [as Sloley prints it](https://www.chemicalprocessing.com/processing-equipment/separations-technology/article/11295414/distillation-properly-predict-tray-efficiency-chemical-processing):
0.503 times the liquid's viscosity in cP times the volatility of the two substances at the cut, to the power −0.226. The overhead condenses completely, or the condenser leaves as much vapor as it is told and is one more stage in equilibrium. So is the reboiler. Equilibrium, heats and the state of the feed are FrankenSim's, with the equation of state of Peng and Robinson. The constants of 40 substances, from hydrogen to n-undecane, come from the Python package
[`chemicals`](https://pypi.org/project/chemicals/), and in these columns no pair of substances has a constant of its own. Since RC-33.67 they run on the solver of the gas plant below, which finds the same.

**The rivals** have no trays. The sharp cut sends the substances overhead in the order of their boiling points. Fenske's formula parts them on as many perfect stages as the trays are worth, with endless reflux. In both the temperature rises evenly from top to bottom.

**A dehexanizer in Porvoo** ([Jakobsson and others 2002](https://skoge.folk.ntnu.no/prost/proceedings/distillation02/dokument/32-4.pdf), pages 4 and 5): 40 trays, 284 t/h of feed with 25 substances. The authors changed the analyses until the balances closed. The rule stood on the bead at 22:37:59 UTC on 2026-12-23, the forecast at 22:42:46, and the answers were read at 22:43:22.

| | Plant | Forecast | Sharp cut | Fenske | Afterwards: feed measured before a valve |
|---|---|---|---|---|---|
| Overhead, °C | 74.9 | 74.9 | 73.6 | 73.7 | 72.9 |
| Tray 34 | 85.6 | 93.6 | 83.6 | 83.7 | 85.8 |
| Tray 31 | 87.4 | 96.9 | 88.7 | 88.7 | 88.0 |
| Tray 4 | 125.3 | 127.5 | 133.9 | 133.8 | 125.1 |
| Bottoms | 139.8 | 137.9 | 140.6 | 140.5 | 139.7 |
| Root mean square miss, K (2.0 allowed) | | **5.70. Fails** | 4.04 | 4.01 | 0.96 |
| Wrong substances in 100 kg of distillate, kg (3.0 allowed) | | **7.89. Fails** | 7.40 | 6.35 | 1.44 |

- **Why it fails.** At 120.4 °C and the pressure of its tray, 40% of the feed is vapor. If the thermometer stands before a valve at 4 bar, 12% is, and the reboiler gives 17.8 MW instead of 9.1. The paper does not say where the thermometer stands. At 10 bar before the valve the numbers are nearly the same.
- **No other efficiency mends it.** From 0.5 to 1.0 the forecast's temperatures miss by 5.2 to 6.3 K. With the feed read as before the valve, the authors' own 0.75 gives 0.78 K, and perfect trays 0.52.

**A debutanizer in its test run of 27 August 2001** ([de Villiers, Wilkinson and Summers 2005](https://skoge.folk.ntnu.no/prost/proceedings/distillation10/DA2010%20Sponsor%20Information/Shell/2005_AIChE_spring_Application_of_ultra_high_capacity_ConSep_trays.pdf), pages 9 and 10): 29 trays, 1,696 t/d of feed with 12 substances, at a plant that the paper does not name. This rule, posted at 22:48:30 UTC, said that the feed keeps its heat from before the valve.
The forecast stood at 22:51:17, and the answers were read at 22:51:38.

| | Plant | Forecast | Sharp cut | Fenske | The authors' own simulation |
|---|---|---|---|---|---|
| Feed after its valve, °C (2.0 K allowed) | 69.3 | 70.3 | | | 69.5 |
| Overhead | 49.9 | 49.3 | 49.4 | 49.4 | 49.2 |
| Lower thermometer, by the rule on the lowest tray | 96 | 99.8 | 106.7 | 106.7 | 95 |
| Return from the reboiler | 109 | 108.0 | 108.8 | 108.8 | 108 |
| Root mean square miss of these three, K (2.0 allowed) | | **2.29. Fails** | 6.21 | 6.21 | 0.91 |
| Wrong substances in 100 mol of top product (1.0 allowed) | | 0.16. Holds | 0.29 | 0.29 | 0.20 |
| The same in the bottoms (1.0 allowed) | | 0.40. Holds | 0.65 | 0.65 | 0.40 |
| Afterwards: the miss with that thermometer on tray 3, K | | 0.93 | 5.03 | 5.03 | 0.91 |

- **The wrong tray.** The trays count from 30 down to 2, and the rule took the lower thermometer for that of tray 2. A footnote under the paper's table puts it on tray 3. Its digits were covered when the rule was written, and I overlooked it when I scored. On the bead I first posted another explanation and took it back at 23:17:00 UTC.
- **The balance says the same without the footnote.** What falls from the lowest tray becomes the bottoms and the reboiler's vapor. With the printed bottoms it boils at 97.7 °C at the least, so it cannot have 96.
- **How far the trays come.** O'Connell gives 0.70. The authors find 0.74 from this run and calculate 0.68 with the same correlation. With 0.64 all four counts of the rule would hold.
- **What the equation of state is worth.** An ideal solution misses the feed after the valve by 4.0 K instead of 1.0. In the column itself it changes little: 2.39 K instead of 2.29.
- **What was not measured.** The feed is the sum of the products, as in the authors' balance. The meter showed 7% more. The heat of reboiler and condenser is not printed for either column.

**Two columns behind a reformer** ([Pashikanti 2011](https://vtechworks.lib.vt.edu/handle/10919/28720), PDF pages 167 to 172 and 333 to 337). The first takes hydrogen, LPG and pentanes off the reformate. The second parts benzene and toluene from the xylenes.
**From the plant** come the three products of the first column with their analyses, the share that the second sends overhead (mean of six months) and the marks. **From the author's simulator** come the stages (27 and 36, each in equilibrium, so no efficiency enters), the feed's stage, the pressures and the reflux. If one of these is not what the plant does, the forecast misses for it.
The rule stood on the bead at 23:53:20 UTC on 2026-12-23. Two points were changed at 00:05:57, before any column was calculated. The thesis prints no temperature for the feeds, and a feed with hydrogen in it boils at no temperature. So the first feed enters at the temperature at which it would boil without its hydrogen, methane and ethane. The forecast stood at 00:33:10, and the page with the plant's temperatures was opened at 00:33:42.
Page 172 shows them as marks beside the author's curve. They were read by their pixels, which are 0.15 and 0.08 K high. The author's curve is so steep at the first condenser that it can be read there only within some 4 K.

| Mark, in stages from the condenser | Plant, °C | Forecast | Straight line | The author's own simulation |
|---|---|---|---|---|
| First column, 0 (the condenser) | 42.7 | 25.8 | 25.8 | about 18 |
| 0.74 | 92.8 | 67.4 | 62.6 | 68.6 |
| 6.06 | 119.9 | 111.4 | 105.4 | 120.2 |
| 27.27 | 221.1 | 225.4 | 231.0 | 224.2 |
| Root mean square miss, K (2.0 allowed) | | **15.96. Fails** | 19.39 | about 17 |
| Second column, 0.73 | 106.3 | 104.3 | 104.3 | 105.5 |
| 3.05 | 118.4 | 113.9 | 111.7 | 117.6 |
| 36.23 | 176.1 | 177.4 | 179.9 | 174.1 |
| Root mean square miss, K (2.0 allowed) | | **2.90. Fails** | 4.58 | 1.3 |

- **The rival is one straight line** from the dew point of the overhead to the boiling point of the bottoms. Both columns beat it, but the rule also wanted the 2.0 K.
- **The condenser's mark does not belong to the printed products.** At 42.7 °C the printed overhead would leave 6.7 t/h of vapor, and the thesis prints 3.3. Propane and the butanes stand in the printed vapor and LPG as they would at 22 to 33 °C, each at another one. A second cooler behind the thermometer would explain it, or another day. The thesis mentions neither.
- **The mark at 0.74** cannot stand between two stages, because there is none between the condenser and stage 1. It is probably the vapor above the highest tray. The forecast has 81.8 °C there and misses by 11 K. The straight line between stages was the rule, and it stays the score.
- **The mark at 6** depends on how warm the feed is. With a feed 20 K warmer the same column gives 119.9 °C there, but the first two marks do not move. No variant that I tried brings the first column below 14 K.
- **The second column** would hold with a feed 10 K warmer (1.29 K) or with 0.7 to 0.8 of the printed reflux (1.12 and 1.40 K). The thesis supports neither.
- **An ideal solution does better on the second column,** 1.82 K instead of 2.90. So the equation of state earns nothing there. In the first column it cannot be tried, because hydrogen has no vapor pressure.
- **The printed products** are one set, and the marks may belong to another month. The plant's paraffins stand one row too low in the thesis's table. Taken as printed the columns miss by 17.9 and 4.23 K.

**How good the constants are.** Against measured curves the vapor pressures miss by at most 1.6% at 1 bar, by 1.0% at 5 bar, by 1.3% at 20 bar and by 1.1% at 26 bar. Four substances are worse: n-propylcyclohexane by 2.3% at 5 bar, trans-1,3-dimethylcyclopentane by 3.8% at 1 bar, because its critical data are a copy of its 1,2 isomer's, n-propylcyclopentane by 3.3% at 5 bar and 10% at 20 and 26, and 1,2,4-trimethylbenzene by 1.3 and 2.5%.
Heats of vaporization of 29 substances agree with the CRC Handbook's within 2.0%, and that of ethylcyclohexane within 2.7%.
Two tables of the package have wrong rows. The Antoine row of 2,2-dimethylbutane holds the constants of 2,3-dimethylbutane, so another table's row is used for it. McGarry's table has ethylbenzene's and butylbenzene's constants under the numbers of ethylcyclohexane and butylcyclohexane, so those two rows are left out.

`light_column` in `forl-flowsheet` is the kernel. It refuses trays outside 1 to 26 bar, a feed that comes from above 60 bar, temperatures outside 230 to 620 K, and trays that come less than 0.1 or more than the whole way to equilibrium. `cargo run --locked -p forl-flowsheet --example light_column` shows what more reflux buys in an invented debutanizer.

`cargo test --locked -p forl-flowsheet --test light_column --test light_column_second --test light_column_reformer -- --nocapture` prints every number. `scripts/e2e/rc_33_light_column.sh OUT`, `scripts/e2e/rc_33_light_column_second.sh OUT` and `scripts/e2e/rc_33_light_column_reformer.sh OUT` compare them with the posted forecasts and the second calculation. `scripts/plant/light_column_reference.py --after` prints what was looked at afterwards.

### The drum and the recontactor behind a reformer

What leaves a reformer is cooled, and a drum parts it into gas and liquid. Most of the gas goes back to the reactors. The rest is compressed and meets the drum's liquid again at a higher pressure, so that the liquid takes up LPG and the hydrogen leaves cleaner. RC-33.45 calculates this with FrankenSim's equation of state, with nothing fitted. In the refinery of published units below it has taken the place of a perfect separator (RC-33.46).
**It fails its rule on the pentanes,** and this was no blind test: the plant's gas analyses were known before the rule was written. The unit stands at level 1.

**The plant** is again the one that [Pashikanti 2011](https://vtechworks.lib.vt.edu/handle/10919/28720) followed (PDF pages 280, 298 and 330 to 333). What leaves it as hydrogen-rich gas, vapor, LPG and reformate goes round with its own recycle gas until the drum gives back what it was assumed to receive. The printed recycle gas goes into nothing. The hydrogen-rich gas does: its amounts are part of what is parted, so its test only asks whether the steps part them as the plant does.
The author's simulator inputs, not plant readings, are the hydrogen that goes round (3.407 mol for each mol of naphtha) and the three temperatures and pressures: the drum at 30.9 °C and 8.2 bar, then 30.0 °C at 26 bar and 10.1 °C at 57 bar. He calls the recontactor's values approximate, and his two separators stand for more real ones. The rule stood on the bead at 03:04:14 UTC on 2026-12-24, and the first calculation followed at 03:05:59.

| Share, mol% | Hydrogen | Methane | Ethane | Propane | Isobutane | n-Butane | Isopentane | n-Pentane |
|---|---|---|---|---|---|---|---|---|
| Recycle gas, plant | 86.72 | 2.61 | 2.86 | 3.34 | 1.56 | 1.24 | 1.08 | 0.59 |
| calculated | 87.39 | 2.40 | 2.91 | 3.73 | 1.65 | 1.14 | 0.57 | 0.22 |
| Hydrogen-rich gas, plant | 94.06 | 2.40 | 1.78 | 1.10 | 0.31 | 0.19 | 0.11 | 0.05 |
| calculated | 94.02 | 2.35 | 1.81 | 1.20 | 0.33 | 0.19 | 0.07 | 0.02 |

| Count of the rule | Allowed | Recycle gas | Hydrogen-rich gas |
|---|---|---|---|
| Moles in the wrong place among 100 | 1.0 | **1.19. Fails** | 0.16. Holds |
| Propane to pentane, typical miss (root mean square of the logarithm) | 0.20 | **0.53. Fails** | **0.41. Fails** |
| Weight | 5% | | 12.58 t/h for 12.4, +1.4%. Holds |
| Rival: a perfect separator, moles in the wrong place | | 3.71 | 9.33 |
| Rival: the drum's gas without recontacting | | | 6.67 |

- **Found afterwards: the analyses may count everything heavier as pentane.** They end at pentane and add up to 100. The calculated gases also hold hexanes, benzene, toluene and more. Together with the pentanes that is 1.66 mol% of the recycle gas, where the plant prints 1.67, and 0.165 of the hydrogen-rich gas, where it prints 0.16. Counted like that, both gases would hold both counts, with 0.45 and 0.16 mol in 100 and typical misses of 0.07 and 0.06.
  The thesis does not say what the analyzer does, so the verdict stays.
- **What the drum's state does.** 5 K colder or warmer gives 1.39 or 1.01 wrong moles in the recycle gas, and 100 kPa less or more gives 1.04 or 1.32. The hydrogen-rich gas hardly moves.
- **Too much hydrogen stays in the liquid.** On its way to the first column the calculated liquid carries 17.9 mol/s. The plant's vapor and LPG hold 13.1. No pair of substances has a constant of its own here, and hydrogen may need one.
- **What it costs.** The first step gives off 0.29 MW more than its compressor puts in, and the second 3.28 MW.
- **57 bar is beyond every measured vapor pressure.** All critical pressures of these substances lie below 50 bar. Up to 26 bar the vapor pressures were compared with measured curves (below). Above that, the hydrogen-rich gas of this one plant is the only test.

`drum` in `forl-flowsheet` is the kernel. `cargo test --locked -p forl-flowsheet --test reformer_drum -- --nocapture` prints every number, and `scripts/e2e/rc_33_reformer_drum.sh OUT` compares them with the second calculation. `scripts/plant/reformer_drum_reference.py --after` prints what was looked at afterwards.

### A whole gas plant, held against a refinery in China

A gas plant parts a cracker's gas and its raw gasoline into dry gas, LPG and a gasoline that no longer boils over. FORL had only shortcuts for it. RC-33.67 calculates one whole: a drum and four towers, stage by stage,
with FrankenSim's equation of state. **Its forecast for a real one misses the towers' temperatures by 24 K where 5 were allowed, and holds on the four products: level 1.**

**The plant** ([Sun and others 2023](https://www.mdpi.com/2227-9717/11/7/2140), CC BY) stands in a refinery in China that the paper does not name. 86.4 t/h of compressed gas and 49.1 of raw gasoline come in, and 18.1 of a light oil that washes the dry gas.
The paper's Table 4 calls eight temperatures and four products industrial. They are industrial by the authors' word: no instrument, day or error is named.

**How it runs.** The gas meets the absorber's bottoms and the desorber's overhead in a drum at 40 °C. The drum's gas climbs the absorber, where raw gasoline and some of the finished gasoline wash propylene and butanes out of it. The drum's
liquid runs down the desorber, which boils ethane out of it. The stabilizer parts the rest into LPG and gasoline. The light oil takes the last gasoline out of the dry gas in a tower of its own.
**Told** are the feeds, the pressures, the stages and what each product may still hold, all from the paper. **Found** are how much gasoline goes round, the reflux, the heat of both reboilers, every temperature and every product. Nothing is fitted.

**What came first.** The rule was stamped by two outside authorities at 02:48:42 and 02:48:43 UTC on 2026-12-25, the forecast at 02:55:22 and 02:55:23, and the answers were opened at 02:55:55. The analysis of the gas had been seen before the rule, and the rule says so.
The paper does not say where the absorber's two side coolers stand. The rule put them after one and after two thirds of the stages, and the forecast made that the 7th and the 13th from the top. The drum's 40 °C is the rule's choice too.

**The rival** has no column. An absorber is as warm as its wash and its drum, a tower's end has the boiling or dew point of what should leave it, and the products are cut sharply between ethane and propylene and between butane and pentane.

| | Plant | Forecast | Rival | The authors' own simulation |
|---|---|---|---|---|
| Absorber, top, °C | 33.7 | 43.3 | 40.0 | 33.8 |
| bottom | 45.6 | 48.6 | 40.0 | 45.4 |
| Reabsorber, top | 38.4 | 46.0 | 35.0 | 38.2 |
| bottom | 43.3 | 51.7 | 40.0 | 42.5 |
| Desorber, top | 44.3 | 50.3 | 40.0 | 45 |
| bottom | 56.3 | 119.5 | 91.7 | 54.4 |
| Stabilizer, top | 47.5 | 62.2 | 61.1 | 47.3 |
| bottom | 187.4 | 199.1 | 194.8 | 190.6 |
| Root mean square miss, K (5 allowed) | | **24.0. Fails** | 14.2 | 1.4 |
| Dry gas, t/h | 19.13 | 20.39 | 19.65 | 19.12 |
| LPG | 49.40 | 47.84 | 47.48 | 48.52 |
| Gasoline | 65.14 | 65.06 | 68.43 | 64.06 |
| Oil from the reabsorber | 18.15 | 20.39 | 18.12 | 19.72 |
| Root mean square miss, t/h (3.07 allowed, 2 in 100 of the feeds) | | **1.50. Holds** | 1.92 | 1.05 |

- **All eight temperatures come out too warm.** Without the desorber's bottom the miss is 9.4 K, and the rival's 7.1. So the forecast fails either way, and on temperatures a calculation without any column comes nearer.
- **The paper contradicts itself where the miss is largest.** Its Table 4 has the desorber's bottom at 56.3 °C. Its annex has the same liquid, stream S14 of the authors' simulation, at 120.5 °C. FORL says 119.5. To boil at 56.3 °C, FORL's
  liquid would have to hold 20.5 mol% of ethane and ethylene, where the paper's Table 3 allows 0.7 of these and lighter gases. That was seen after the answers and changes nothing in the verdict. The annex is a simulation with the same equation of state, so it is no witness for FORL either.
- **That limit is printed twice too,** as 0.7 in Table 3 and as 7.0 in the text. The rule took the table's. The text's did not settle in the prototype.
- **The plant's own flows do not close.** 1.86 t/h are missing, which the paper calls its loss.
- **No choice that the paper leaves open saves the temperatures.** They miss by 23.4 K with a drum of 35 °C, 24.7 with one of 45, 26.1 without side coolers, 25.4 if the printed pressures are above the air's, 24.0 with cuts of 6 K instead of 12 or with the boiling curves read by weight,
  24.3 with other critical data (Riazi and Daubert) and 24.1 with coefficients between hydrocarbons as well. With the other flow of light oil that the paper prints, 80.0 t/h in Table 2, it is 23.7 K, but then the products miss by 32.9 t/h.
  The finer cuts, the other critical data and the further coefficients are the second calculation's numbers. FORL refuses the finer cuts in the reabsorber, where they make 71 substances.
- **What else it takes, by FORL:** 102.2 t/h of gasoline go round, the reflux is 1.43 times the LPG, the reboilers give 12.3 and 20.9 MW, the stabilizer's condenser takes 10.9 and the side coolers 0.55 and 0.50. The paper prints none of these for the plant.

**What is new underneath.** Thirteen gases and olefins stand beside the 40 light hydrocarbons, from the same collections of constants. A pair of them with at least one gas that is no hydrocarbon has ChemSep's coefficient for this equation of state, [as the Python package `thermo` prints it](https://pypi.org/project/thermo/0.6.1/).
Oils come as narrow cuts of their boiling curve: critical data by Lee and Kesler ([as printed in 2025](https://www.mdpi.com/2673-3994/6/2/36)), heats by the National Bureau of Standards, and an acentric factor with which the equation boils where the cut boils. FrankenSim's equation takes 64 substances at once, and what needs more is refused with 106.

**One solver for every column.** `staged` in `forl-flowsheet` runs any column with feeds on any stage, with or without condenser and reboiler, and with side coolers. It solves the balances of all stages at once by Newton's method, with FrankenSim's equation of state asked again until nothing moves.
The light columns above run on it too, and the solver that they had until RC-33.66 is gone. Their four judged columns give the same temperatures within 5e-9 K and the same shares within 5e-11, which is as finely as the older rows were written down (`light_column_rows.tsv`).

**What is not there:** water, the compressor, the sulfur that amines take out, trays that flood, stages that fall short of equilibrium.

`cargo test --locked -p forl-flowsheet --test gas_plant -- --nocapture` prints every number. `scripts/plant/gas_plant_reference.py --check` calculates all of it again without FORL and agrees within 2e-6 K, and `scripts/e2e/rc_33_gas_plant.sh OUT` runs both, looks every figure up in its source and plants faults that the checks must find.

### A second gas plant, in Chile, as designed and on a day of operation

Only one real plant had judged FORL's gas plant, and there its temperatures were 24 K off. RC-33.69 holds the same columns against a second one, ENAP's refinery at Bío Bío.
**On the design the forecast holds: seven temperatures within 2.2 K and two recycles within 8.1 in 100. On a measured day its four temperatures hold too, at 4.0 K. The fuel gas of that day fails: FORL makes 15.5 in 100 too much of it, with too little propylene and C4 in it. So the row stays at level 1.**

**The plant** ([Fariña Peña 2025](https://repositorio.udec.cl/bitstreams/c0cc4ccb-2c54-489f-8afc-59ff640707d1/download), Universidad de Concepción). A drum, a first absorber of 34 trays with two side coolers, a second absorber in which cycle oil washes the gas, and a stripper of 36 trays that boils ethane and hydrogen sulfide out of the liquid.
The thesis prints what the plant's designer foresaw and what was measured on 2 February 2025. Its author reserves all rights. So this repository holds none of its tables and figures, only single numbers with their page, sums that FORL calculated, and the two washes as flows that FORL calculated from printed flows and shares.

**How it runs.** Fresh gases and LPGs meet two recycles in the drum: the first absorber's bottoms and the stripper's gas. FORL finds both by going round until nothing moves. Nothing is fitted. The 34 trays count as 9 ideal stages and the 36 as 16 and the reboiler, by the middle of the efficiencies that
[Pashikanti 2011](https://vtechworks.lib.vt.edu/handle/10919/28720) gives for such columns. The second absorber has the 4 stages of the design.

**Whose settings.** Of the day the thesis prints the feeds, both ratios of liquid to gas and the temperature behind the reboiler. The drum's state, every pressure, and the temperatures of both washes, behind both side coolers and of the stripper's feed are the design's.

**What came first.** Two outside authorities stamped the rule at 06:50:52 UTC on 2026-12-25 and the forecast at 07:04:28. The answers were opened from 07:04:56 on. Before the rule the whole text had been read with every digit covered, and its words already said in which direction the day differs from the design: more C3 and C4 in the fuel gas,
trays that weep, a cooler reboiler. Between rule and forecast the settings and feeds were opened, and three flows of the design (the drum's gas, the gas between the absorbers, the fuel gas), to settle what the author means by the ratio of liquid to gas. None of them is judged.

| Design | Printed | Forecast | Without columns | The author's own simulation |
|---|---|---|---|---|
| First absorber, gas, °C | 47.7 | 46.2 | 37.8 | 49.1 |
| bottoms | 46.1 | 46.8 | 37.9 | 47.6 |
| Into the first side cooler | 45.5 | 46.2 | 37.8 | 48.4 |
| Into the second | 42.7 | 43.8 | 37.8 | 45.5 |
| Second absorber, gas | 41.0 | 43.6 | 32.2 | 41.7 |
| oil | 58.6 | 54.1 | 37.8 | 59.9 |
| Stripper, gas | 58.5 | 59.8 | 55.7 | 60.0 |
| Root mean square miss, K (5 allowed) | | **2.2. Holds** | 10.5 | 1.9 |
| Both recycles: C2, C3, C4 and hydrogen sulfide, miss in 100 of what is fed (10 allowed) | | **8.1. Holds** | 178, with one stage for each column | |

| The day | Measured | Forecast | Copy of the design | The author's own simulation |
|---|---|---|---|---|
| Gas between the absorbers, °C | 43.2 | 42.2 | 47.7 | 44.9 |
| Fuel gas | 46.8 | 51.7 | 41.0 | 48.8 |
| Oil from the second absorber | 43.2 | 47.5 | 58.6 | 42.9 |
| Stripper, gas | 55.2 | 59.7 | 58.5 | 55.4 |
| Root mean square miss, K (5 allowed) | | **4.0. Holds** | 8.7 | 1.3 |
| Fuel gas, kmol/h (5 in 100 allowed) | 294.9 | **340.5, +15.5 in 100. Fails** | 361.1 | 294.7 |
| Propylene in it, mol% | 3.70 | 1.94 | 6.87 | 3.67 |
| Propane | 0.90 | 0.64 | 1.09 | 0.59 |
| C4 and heavier | 5.90 | 3.56 | 2.31 | 6.40 |
| Root mean square miss, mol% (1.0 allowed) | | **1.70. Fails** | 2.77; a sharp cut 4.05 | 0.34 |

- **The day's measurements lose gas.** Hardly any nitrogen dissolves, so the fuel gas must hold what is fed. By the design it holds 99.6% of it, on the day 83%: 50.1 of 60.4 kmol/h. If every feed is made smaller until the nitrogen closes, the flow is 6.5 in 100 too small instead of 15.5 too large, and the contents miss by the same 1.7 mol%.
  That was calculated after the answers were known. It changes nothing in the verdict.
- **Too little propylene and C4 leave with FORL's fuel gas.** By the tray calculation in the thesis, trays of the first absorber and of the stripper weep on that day. FORL's stages are ideal and do not weep: its first absorber keeps 95.5% of the C3 and 92.6% of the C4, the author's simulation 87.8 and 68.9. FORL has not tested that explanation.
- **No choice that the thesis leaves open saves the fuel gas.** Either wash 10% smaller or larger, the reboiler 5 K cooler or warmer, both ends of the efficiencies, the other ratio of the second absorber: the flow stays 10.1 to 19.6 in 100 too large and the contents miss by 1.44 to 1.97 mol%.
  The temperatures hold with every one of them, by 2.1 to 3.9 K on the design and 3.6 to 4.8 on the day.
- **The recycles hang on the reboiler.** With a reboiler 5 K cooler they miss by 29 in 100, with one 5 K warmer by 71, and with a tenth less wash by 15.
- **The design's heats do not agree.** FORL's side coolers and the heater before the stripper need 2.1 to 2.3 times the printed heat, the reboiler 1.03 times. That is why the forecast said that the design's temperatures would probably fail. They did not, and the cause is open.
- **The thesis contradicts itself twice where FORL reads it.** The second absorber's ratio on the day is 0.05 in the text and 0.025 in the figure. The rule took the figure, which has more digits. The cycle oil's molar mass is printed as 28.11, and its own flows make it 199.6.
- **The gasolines measured behind the debutanizers hold 85 kmol/h less** of C5 and heavier than the wash and the feeds bring. The rule lets the surplus of those gasolines go past the first absorber. There is none, so nothing does.
- **"C4" in the rule is "C4 and heavier" in the thesis's chart.** The table compares like with like. With C4 alone the contents would miss by 2.42 mol%.
- **What it says about the plant in China.** There the same columns miss by 24 K, or by 9.4 without the one place that its paper prints twice. Here they stay within 5 K twice. So the columns alone do not explain that miss, and its cause stays open.

**What is new underneath.** A column's reboiler can be set by the temperature of what leaves it, as an operator does (`Limit::BottomsAt`). A row that runs dry while the column is being solved is now refused as such, with 106. Until then FrankenSim's equation refused the negative share and FORL passed that on without a code.
A reboiler, cooler or condenser outside the equation's 230 to 620 K is refused at once.

**What is not there:** water, trays that weep or flood, the debutanizers and depropanizers, the compressor, the amine wash. The gas plant in FORL's refinery keeps the settings of the plant in China.

`cargo test --locked -p forl-flowsheet --test gas_plant_bio_bio -- --nocapture` prints every number. `scripts/plant/bio_bio_reference.py --check` calculates 24 columns of numbers again without FORL and agrees within 2 parts in 10^11, and `scripts/e2e/rc_33_bio_bio.sh OUT` runs both, looks every figure up in its source and plants faults that the checks must find.

### The gas plant behind FORL's own cracker and coker

FORL's cracker and coker make about 73 t/h of gas, and until RC-33.68 that gas left the refinery as it came. Now the gas plant above stands behind both, and the refinery sells LPG and stabilized gasoline. The dry gas it washes and burns itself since RC-33.70, as the next section tells.
**It is the same plant that missed a real one by 24 K, so it stays at level 1.** Nothing here was held against a refinery.

| In FORL's usual hour | |
|---|---|
| Dry gas | 21.8 t/h, with 2.0 t/h of gasoline vapor and 1,574 kg/h of hydrogen sulfide |
| LPG | 50.6 t/h, with 1,739 kg/h of hydrogen sulfide |
| Gasoline | 97.5 t/h |
| Propane and propylene, butanes and butenes kept in the LPG | 95.7% and 97.3% |
| Gasoline that goes round | 85.4 t/h |
| Cycle oil that washes the gas | 24.6 t/h |
| Absorber, top and bottom | 45.1 and 47.1 °C |
| Second absorber | 52.8 and 55.3 °C |
| Desorber | 51.0 and 114.7 °C |
| Stabilizer, condenser and bottom | 42.3 and 175.5 °C |
| Reboilers | 13.0 and 22.6 MW |
| Condenser and side coolers | 14.4 and 1.4 MW |

- **The towers are borrowed.** Stages, pressures, limits and the oil that washes each kilogram of gas are those of the plant in China. That one takes in 86 t/h of gas, FORL's 73.
- **The oils are borrowed too.** FORL's cracker says which elements its liquids hold and what they weigh, and not where they boil. So they boil like the gasoline and the light cycle oil of the American cracker that FORL's copies, by that plant's measured curves
  ([Pashikanti 2011](https://vtechworks.lib.vt.edu/handle/10919/28720), Table 4.1). FORL's cycle oils hold the heavier part as well, which boils higher than that curve.
- **One change was needed underneath.** FORL's law for narrow cuts of an oil refused what boils below 310 or above 650 K or is denser than water. The gasoline and the cycle oil both go beyond. The range is now 300 to 700 K and gravities of 0.62 to 1.07.
  Against 51 pure hydrocarbons that boil between 301 and 616 K the law misses the measured critical temperature by 0.9%, the critical pressure by 4.2% and the molar mass by 4.2% (root mean square). Above 616 K nothing measured stands behind it.
- **What the wash oil takes up comes back.** The cracker's main fractionator would part them, and nobody calculates it here. So the oil is taken to come back clean, and the plant's heat holds what that costs.
- **The day** has 19.6 to 24.9 t/h of dry gas and 45.7 to 58.8 of LPG, as the cracker's runs change. The desorber's bottom goes from 111 to 121 °C with them. In no hour does the gas need more than 54 in 100 of the cycle oils to be washed.
- **Beside a real dry gas.** The American plant's holds 1.0 mol% of propylene and 0.3 of propane, FORL's 1.6 and 0.1 in the day's first hour. That plant's numbers were known before, it sweetens its gas, and a quarter of its gas is nitrogen and carbon oxides, which FORL's cracker does not put there. So this is no test.

| Check, with its limit stamped before the day's balances were read | Found | Allowed |
|---|---|---|
| Elements and heat of the whole refinery, usual hour and 24 hours | Equal to the count, 0 J | Equal, 0 J |
| A second calculation in Python from the four feeds, 281 numbers: temperatures | 5e-07 K | 0.01 K |
| The same: flows, substances and heats | 2e-07 | 1e-4 |
| Mass and heat of every tray, stage, drum and cooler of a day, 8,736 balances | 4e-12 | 1e-9 |
| Every number of the older day file | The same digits | The same digits |
| Time for the 24 hours, beside the program without the gas plant | 1.04 times | 1.25 times |

- **Two of these failed at first.** In the first day's file the drum lost 5 parts in 10^9 where 1 was allowed. The plant's loop stopped as soon as no flow moved by more than 1 part in 10^9 of all that comes in, and many small remainders add up. It now measures each substance
  against what comes of that substance, and stops at 1 part in 10^10. And the second calculation missed one temperature by 0.063 K: it did not know that FORL gives a cut denser than water the heat of one as dense as water, because the oils behind that law end there.
  The rule was stamped at 05:47:32 UTC on 2026-12-25. The first day had been checked before that, and all that had been read of it was that not every check passed. Which ones failed, and the second calculation's miss, were seen after the stamp.

`crates/forl-archetype/src/site/gas_plant.rs` holds the settings. `cargo test --locked -p forl-flowsheet --test gas_plant_unit -- --nocapture` prints every number, and `scripts/e2e/rc_33_gas_plant_unit.sh OUT` compares them with the second calculation, checks a day and plants faults that the checks must find.

### The refinery burns its own gas

FORL's refinery used to sell the gas that its cracker, its coker and its reformer make, and its heaters burned a gas measured in Detroit. Since RC-33.70 it does what a refinery does: it washes the hydrogen sulfide out of that gas, burns the gas in its heaters, and raises steam with the rest. There were nine heaters then, and RC-33.72 added two for the naphtha.
**It has more than enough of it: in the usual hour the eleven heaters take 62 of 100 parts. Nothing here was held against a refinery that prints its own gas, its fires and its steam together, so this is level 1.**

- **The gas.** The gas plant's dry gas comes with 3.8 in 100 of hydrogen sulfide by volume. A second one of FORL's amine circuits washes it, at the gas plant's pressure and five times side by side where the first one runs twice. The stabilizer's vapor and the tail gas of the hydrogen purifier join it: 23.6 t/h with 365 MW.
- **Three heaters came with RC-33.70.** The hydrotreater's feed is warmed by its own outlet up to 80 K below it, like the reformer's, and the heater gives the rest. The coker's heater gives what the vapors and the coke hold as they leave the drums, and the heat of coking. The cracker's warms its two feed oils from the 105 and 189 °C with which the preheat train lets them go, to 325 °C.
- **Two came with RC-33.72:** the naphtha hydrotreater's charge heater and the one under its stripper ("FORL treats its naphtha before the reformer", below).
- **Each chimney was measured** in Detroit, at a heater of the same service or the nearest one: how much oxygen its gas holds and how hot it is.
- **Steam** comes first from the cracker's flue gas, which is cooled from 698 to 240 °C as in Trecate, then from the hydrogen plant's furnace, then from boilers on the gas that is left. It has 38.5 bar above the atmosphere and 370 °C, also as in Trecate.

| In FORL's usual hour | Gives, MW | Burns, MW | Carbon dioxide, t/h |
|---|---|---|---|
| Crude tower's heater, with 1.5 MW for steam | 71.6 | 86.8 | 15.8 |
| Vacuum tower's | 18.5 | 22.4 | 4.1 |
| Reformer's four | 6.5, 6.4, 3.6, 2.4 | 8.0, 8.4, 4.7, 3.1 | 4.4 |
| Hydrotreater's | 7.2 | 8.6 | 1.6 |
| Coker's | 31.1 | 38.8 | 7.1 |
| Cracker's feed | 26.5 | 33.6 | 6.1 |
| Naphtha hydrotreater's two | 3.4, 5.6 | 5.1, 7.4 | 2.3 |
| Burner under the sulfur plant's tail gas (RC-60) | 0.3 | 0.5 | 0.1 |
| Boilers | 112.5 | 137.6 | 25.1 |

| Steam, t/h | |
|---|---|
| Raised by the cracker, the hydrogen plant's furnace, the sulfur plant and the boilers | 36.7, 9.9, 4.6 and 154.5 |
| Blown into towers, cracker and steam reformer | 34.6 |
| Condensed in the reboilers and before the sulfur plant's beds | 97.7 |
| Into the deaerator, which boils the boilers' water | 10.2 |
| Condensed behind the turbine | 63.2 |

On its way this steam turns a turbine and gives 26.8 MW ("FORL's steam turns a turbine before it heats", below). Machines for gas, pumps and fans use most of them.

Since BD-112.1 the crude is washed. It comes colder to its heater, and water that stayed in it boils there. So that heater gives 73.6 MW in the first hour, burns 91.0 and sends up 16.6 t/h of carbon dioxide. The tables of this section are older.

| Check, with the limit that RC-33.70 had stamped before anything was built | Found | Allowed |
|---|---|---|
| Elements over the wash, the mixed gas, the fires and the boilers, every hour | Equal to the count | Equal |
| Heat over the same | 0 J | 0 J |
| A second calculation in Python from the day file's gases and heats, 21,912 numbers in 24 hours: temperatures | 0.004 K | 0.01 K |
| The same: flows, heats and what a gas holds | 8e-05 | 1e-4 |
| Hydrogen sulfide in the gas that burns, the worst hour | 3.9 ppm | 162 ppm |
| The same, mean of the day | 3.8 ppm | 60 ppm |
| Hours in which the refinery's own gas is enough for all eleven heaters | 24 | told if fewer |
| With RC-33.70, numbers of the older day file that moved, other than the six older fires' heat, air, flue gas and losses | 0 | 0 |
| Time for the 24 hours with RC-33.70, beside the program before it | 1.14 times | 1.25 times |

The two limits for hydrogen sulfide are the law's for a refinery's fuel gas in the United States ([40 CFR 60.102a](https://www.ecfr.gov/current/title-40/section-60.102a)), over three hours and over a year.

**Beside real refineries, told and not judged:**

- **Taranto** burned 57.6 kg of fuel for each tonne of crude in 2005, a part of it oil. FORL's heaters and boilers burn 37.1 kg of gas. For a tonne of their own feed the crude and vacuum heaters take 11.1 kg where Taranto's took 9.7, the diesel hydrotreater's 5.1 for 6.4, the reformer's 29.0 for 64.5
  and the cracker's 9.9 for 37.3. FORL's reformer has the exchanger that spares its first heater most of its work, and of its cracker only the feed's heater is counted.
- **Detroit's** coker heater burned 130 thousand Btu for a barrel in August 2020, FORL's 112. Its gas oil hydrotreater's burned 28.5, FORL's diesel hydrotreater's 36.5. The heater of its cracker's feed burned 36 in September 2017, FORL's 77.
- **Detroit's boiler contradicts itself.** For a pound of steam it burned 2,032 Btu in March 2020 and 1,253 in March 2021. By FORL's law the second leaves enough for steam of 281 °C at that boiler's 600 psi, and the first more than steam of 800 °C holds. FORL's boilers burn 1,378. So that boiler lends FORL its chimney and judges nothing. The rule said so before its numbers were read.
- **Trecate's** cracker is built to raise 70 t/h of steam from its flue gas, FORL's raises 37.

**What the open choices move**, in the usual hour:

| Choice | Hydrotreater's heater, MW | Coker's, MW | Boilers, MW | Steam for the condenser, t/h |
|---|---|---|---|---|
| As built | 7.2 | 31.1 | 112.5 | 63.2 |
| The hydrotreater's exchanger comes within 48 instead of 80 K | 4.0 | 31.1 | 115.6 | 67.1 |
| No oil goes round the coker, instead of 29 in 100 | 7.2 | 23.2 | 120.6 | 73.5 |
| 10 in 100 go round | 7.2 | 26.0 | 117.8 | 69.9 |
| The coker's oil comes with 300 or 315 °C instead of 307.5 | 7.2 | 32.5 or 29.6 | 111.0 or 114.0 | 61.5 or 65.0 |
| Steam condenses 10 K above a reboiler instead of 15 | 7.2 | 31.1 | 112.5 | 63.1 |

Before the sulfur plant (RC-60) the steam could also condense 19 K above a reboiler. That is refused now: the plant's first heater asks for 234 °C, and the high main boils at 250.

- **The gasoline vapor brings most of the sulfur that still burns.** 2.0 t/h of cracked gasoline leaves as vapor with the dry gas. Its sulfur is no hydrogen sulfide, the wash does not take it, and the law's limit does not count it. It makes 22 times as much sulfur dioxide as the hydrogen sulfide that is left. Of that the twelve chimneys
  send up 7.8 kg/h, 12 g for a tonne of crude. The vapor is an oil without molecules here, so it passes by the column and is mixed in again behind it.
- **The LPG is not washed.** It keeps 1,739 kg/h of hydrogen sulfide.
- **A law beyond its end.** What the coker's vapors hold as they leave the drums at 441 °C comes from the Bureau of Standards' heats for oils, which end at 399 °C. For them it is used 42 K further.
- **That steam condenses 15 K above a reboiler is invented.** So are the 2 in 100 through each wall and the air's 20 °C.
- **Trecate's cracker boiler takes other temperatures.** Its sheet has flue gas of 720 °C and feed water of 230 °C. FORL's come with 698 and 125 °C.
- **The choice of records shows.** FORL takes the heats of the light gases from GRI-Mech 3.0. With NASA's records instead one small heat of the first hour moves by 1.8 in 100 and one temperature by 0.4 K.
- **Not here:** the heat that a refinery wins back from cooling the cracker's products, a flare, bought gas, tubes and burners, nitrogen oxides.

**What this corrected.** The first second calculation missed 312 numbers. It let the heat capacity of air below 300 K follow its record's curve, where FORL's fires keep the first kelvin's, and it took the rounded heat of water for the zero of the oils. Both are choices of FORL's ledger and stand in the script now.
FORL itself had priced the burners' air in two ways, which the day file's checker found, and had sized the wash on the day's first hour where the rule says the usual hour, which a test found. Both are mended. The rule let the older fires' fuel, flue gas and losses move and forgot to name their air, which moves with them.

`crates/forl-archetype/src/site/own_gas.rs` holds the settings. `cargo test --locked -p forl-flowsheet --test own_gas -- --nocapture` prints every number, and `scripts/e2e/rc_33_own_gas.sh OUT` adds the second calculation (`scripts/plant/own_gas_reference.py`) and the day, and plants faults that the checks must find.

### The refinery makes sulfur of its acid gases

Both amine circuits wash hydrogen sulfide out of FORL's gases. Until RC-60 it left the refinery as it was, 2.2 t in every hour. A refinery makes liquid sulfur of it, and now FORL's does too. A furnace burns a third of it. What burned and what did not become sulfur and water, first in the
flame and then over two beds of catalyst, and behind each of the three a condenser takes the sulfur out. A burner turns what is left into sulfur dioxide, and that goes up a chimney.

**In the usual hour the plant makes 2.01 t of sulfur, 97.0 in 100 of what comes, and 4.6 t of steam. The other three go up its chimney as 124 kg of sulfur dioxide. Nobody puts a conversion in: what the gases become follows from the free energies of 24 molecules. A second calculation agrees. The one real plant beside it is met behind the first bed and missed in the furnace: level 2.**

- **What the gases become.** FORL finds the mixture with the least free energy after [Gordon and McBride, NASA RP-1311](https://ntrs.nasa.gov/citations/19950013764), from NASA's own records of 24 gases and of liquid sulfur. The furnace and the beds have time enough to get there and lose no heat. In the condensers and heaters only sulfur's own molecules, S₂ to S₈, turn into each other.
- **The air** is sought so that two hydrogen sulfide are left for each sulfur dioxide behind the last condenser. With 5 in 100 more or less of it the plant makes less sulfur, and a test says so.
- **The heat.** The boiler behind the furnace and the three condensers make steam of the high main from the boilers' water, 3.4 MW. Steam of that main warms the gas before each bed.
- **The burner** is the refinery's thirteenth fire and burns its own gas like the others. Its chimney is that of the plant below: 652 °C, and 2.0% oxygen with 11.6% water.
- **What is invented:** the gas comes to the beds with 234 and 210 °C and leaves the condensers with 155 °C, and the pressure falls from 1.20 to 1.07 bar.

**Beside a real plant.** [Ibrahim and others (2023)](https://pmc.ncbi.nlm.nih.gov/articles/PMC9895022) print the feeds of a refinery's plant in the Middle East with 12.4 t/h of sulfur. They call its numbers industrial and do not say how each was measured. With those feeds and dry air FORL's plant finds:

| | FORL | The plant | Miss | Allowed |
|---|---|---|---|---|
| Behind the first bed, °C | 296.0 | 298 | 2.0 too cold | 15 |
| In the furnace, °C | 1,294 | 1,353 | **59 too cold** | 65 |

- **This is no forecast, although it was stamped like one.** Both temperatures have stood in FORL's own table of figures since RC-33.5. No number of the plant was set on them, but they could be known.
- **The stamped calculation missed the furnace by 66 °C and so failed by one.** It counted some moisture in the air. FORL's refinery burns with dry air everywhere, and so does the 59. A limit that is kept because the air was changed afterwards is not kept. Why the furnace is too cold is not known.
- **The second bed judges nothing.** The paper does not print how warm the gas comes to it.

**What it does to the refinery** on its day, 4 February 2019:

| | Before | Now |
|---|---|---|
| Hydrogen sulfide that leaves, t in the first hour | 2.2 | 0 |
| Steam from the sulfur plant, t in the first hour | | 4.6 |
| Power left after machines, pumps, fans and propane, first hour, MW | 5.1 | 6.0 |
| The same, mean of the day, MW | 5.6 | 6.0 |
| Hours in which the refinery buys electricity | 5 | 3 |
| All its chimneys, sulfur dioxide in the usual hour, kg | 313 | 437 |

- **The chimneys send out more sulfur dioxide than before,** because the hydrogen sulfide used to leave unburnt and stood among the products. Of the 437 kg the cracker's regenerator sends out 305.
- **Take the 97 in 100 as the most that two beds can recover** at these temperatures. FORL gives them all the time that they need, and a real bed has seconds.
- **Since RC-68 a unit cleans the tail gas** (next section), and those three in 100 come back. The numbers above are the plant's without it.
- **Not here:** the sulfur that leaves as a mist, the gas that liquid sulfur keeps, and ammonia, because this refinery has no stripper for its sour water.

| Check | Found | Allowed |
|---|---|---|
| Sulfur in the liquid and in the tail gas against both acid gases, the condensers' heat against the steam, the air, the chimney: 288 balances in 24 hours | 7.9e-11 | 1e-9 |
| Second calculation of the plant alone, 33 numbers | at most 2.2 millionths of what is allowed | 1e-6 of a number, 0.001 K |
| Second calculation of the whole gas system from both acid gases, 1,079 numbers in the first hour | 9.0e-05 of a number, 0.0035 K | 1e-4, 0.01 K |

`crates/forl-thermo-bridge/src/sulfur.rs` holds the gases and `crates/forl-archetype/src/site/sulfur.rs` the plant. `cargo test --locked -p forl-archetype --test sulfur -- --nocapture` prints the numbers. `scripts/plant/sulfur_reference.py` is the second calculation: it finds the same equilibrium as the top of a concave hill, and shares no line with FORL.

### A unit cleans the sulfur plant's tail gas

Two beds leave 3 in 100 of the sulfur, because the reaction goes no further at their temperatures. A refinery does not send that up a chimney. In the United States [40 CFR 60.104](https://www.ecfr.gov/current/title-40/section-60.104) allows such a plant 250 ppm of sulfur dioxide, dry and without the spare air. FORL's had 13,000 in the day's first hour.

**Now a third bed turns all of it back into hydrogen sulfide with the hydrogen that the furnace leaves, water washes the gas cold, and a small amine circuit takes the hydrogen sulfide out and sends it to the furnace again. In the usual hour 99.98 in 100 of the sulfur become a product, and 0.9 kg of sulfur dioxide go up the chimney where 124 kg went. That costs 1.1 MW of steam and 1.9 MW of cooling water.**

- **The circuit is the one that was set on the Signalta plant's tests** (RC-33.3), with its solvent and its steam for each kilogram of it. It had stood in the code since 22 December, and only a test used it.
- **What is invented:** the bed's inlet of 234 °C, the quench at 38 °C, 2.5 kg/s of solvent, four stages, and pressures from 1.06 to 1.03 bar.
- **The bed has all the time that it needs,** like the two before it.
- **Its water leaves as a product.** The quench takes out 0.92 t/h, most of the water that the sulfur plant makes. A refinery strips it of what it dissolves. Here it dissolves nothing.

**Held against tested plants.** For its rule EPA had such units tested, one of this kind and three of the kind with another solvent in 1974 ([EPA-450/2-76-016a](https://archive.org/details/micro_IA41159431_0332)), and six more until 1982 ([EPA-450/3-83-014](https://archive.org/details/micro_IA41159437_0032)). A helper copied the results into a closed file, and the forecast was written down with its hash before that file was opened ([evidence](../evidence/RC-68/result.md)). No outside clock stamped it.

| | FORL, ppm | Plants, ppm | Allowed | |
|---|---|---|---|---|
| Hydrogen sulfide behind the absorber, one plant | 270 | 197 | 90 to 810 | holds |
| Sulfur dioxide in the chimney, median of six | 235 | 176 | 78 to 705 | holds |
| Sulfur in carbonyl sulfide and carbon disulfide, median of three | 1.4 | 15.4 | 0.5 to 4.2 | **fails, 11 times too low** |
| The same at the first plant | 1.4 | not printed | 0.5 to 4.2 | not judged |

- **The two that hold prove little.** No report says how much solvent and steam a plant used. Over what is usual FORL gives anything from 30 to 4,600 ppm in the chimney. "The plant keeps the law" is as good a guess, and those tests made that law.
- **The one that fails was the one that could be judged.** Those three plants make their hydrogen by burning fuel gas with little air, so 6 in 100 of their gas is carbon dioxide. FORL's has next to none. With their carbon dioxide and hydrogen the same equilibrium gives 4 to 40 ppm. That was calculated after the answer was known and counts as an explanation, not as a hit.
- **So the unit stands at level 1.**

**What it does to the refinery** on its day, 4 February 2019:

| | Before | Now |
|---|---|---|
| Sulfur dioxide from the plant's chimney, usual hour, kg | 124 | 0.9 |
| Steam from the sulfur plant, first hour, t | 4.6 | 4.7 |
| Steam left for the turbine's condenser, first hour, t | 58.9 | 57.4 |
| Heat to the cooling tower, first hour, MW | 361.4 | 362.5 |
| Power left after machines, pumps, fans and propane, first hour, MW | 6.0 | 5.7 |
| The same, mean of the day, MW | 6.0 | 5.9 |
| Hours in which the refinery buys electricity | 3 | 4 |

- **In the first month of the game** all chimneys together send out 229 t of sulfur dioxide where it was 320. The carbon dioxide stays 80,579 t, because all of the refinery's gas is burnt either way. No manager earns a dollar more or less: the game has no price for sulfur dioxide.

`crates/forl-archetype/src/site/tail_gas.rs` holds the unit. `cargo test --locked -p forl-archetype --test sulfur -- --nocapture` prints the numbers, and `scripts/plant/tail_gas_reference.py` is the second calculation.

### FORL treats its naphtha before the reformer

A reformer's platinum catalyst is poisoned by sulfur, so a refinery treats its naphtha with hydrogen first. FORL's went to the reformer as it left the dehexanizer. Since RC-33.72 a naphtha hydrotreater stands between them: an exchanger that warms the feed with the bed's outlet, a charge heater, the bed, a drum whose
hydrogen goes round, a second exchanger, and a stripper of 20 trays with a condenser and a fired reboiler. FrankenSim's equation of state gives every heat.
**The charge heater was foretold well, for a design in Kaduna and for a real heater in Detroit. The stripper's heater was not, for either: level 1.**

**What was foretold.** The temperatures come from a [pinch study of the refinery in Kaduna](https://zenodo.org/records/11501360), Nigeria, and the trays and the reflux from the stripper of a [refinery in Balikpapan](https://e-journals.unmul.ac.id/index.php/TK/article/download/2234/1658), Indonesia.
Oxygen and temperature in the two chimneys are Detroit's of May 2017. With these FORL foretold the heat of both heaters. Rule and forecast were each stamped by two outside authorities, at 18:07:58 and 19:32:08 UTC on 25 December 2026. The printed heats were read after that.

| Heat into the tubes, Gcal for a tonne of naphtha | Foretold | Kaduna's design | Miss, 15 in 100 allowed |
|---|---|---|---|
| Charge heater | 0.0546 | 0.0540 | +1.0: holds |
| Stripper's reboiler heater | 0.0893 | 0.1245 | -28.2: **fails** |

| Heat of the fuel, thousand Btu for a barrel, Detroit | Foretold | From the chimney | Miss |
|---|---|---|---|
| Charge heater, [24 May 2017](https://www.deq.state.mi.us/aps/downloads/SRN/A9831/A9831_TEST_20170524.pdf) | 38.4 | 41.7 | -7.9 in 100 |
| Charge heater, [13 May 2022](https://www.deq.state.mi.us/aps/downloads/SRN/A9831/A9831_TEST_20220513.pdf) | 38.4 | 47.6 | -19.4 |
| Stripper's heater, [15 May 2017](https://www.deq.state.mi.us/aps/downloads/SRN/A9831/A9831_TEST_20170515.pdf) | 55.9 | 27.3 | +104.9 |
| Stripper's heater, [24 April 2018](https://www.deq.state.mi.us/aps/downloads/SRN/A9831/A9831_TEST_20180424.pdf) | 55.9 | 18.1, as printed | +208.2 |
| **Root mean square of the four** | | | **117 in 100, 25 allowed: fails** |

- **Better than two copies, and that says little.** Kaduna's printed heats behind Detroit's chimneys miss by 189 in 100. For both heaters together, May 2017, FORL is 37 in 100 too high, and what Taranto's unit burned in 2005 for each tonne is 39 too low.
- **At Kaduna more reflux is the larger part of it, not all of it.** FORL's stripper sends back 0.18 kg for each kilogram of feed, as Balikpapan's does. If reflux alone explained the miss, Kaduna's two condensers would have to take 6.51 million kcal/h. That was written down and stamped before their rows were read. They take 4.95, FORL's 2.36.
  So of the 4.15 that FORL's reboiler lacks, reflux gives 2.59: about 0.38 kg would be needed. Kaduna's stripper feed also takes 9 in 100 more heat for each kelvin than FORL's, which gives 0.77. The last 0.79 is open.
- **In Detroit it is the other way round, and no choice of reflux explains it.** With almost none, 0.03 kg, FORL still burns 45 thousand Btu for a barrel. Only a feed that comes warmer brings it down: from the 133 °C of Kaduna to about 200 °C, against bottoms of 237 °C, it burns 28. What Detroit's exchanger does is not printed.
- **A third unit sides with FORL.** [US patent 9,593,888](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/9593888) draws a usual unit, by its inventors' simulation. Its stripper's heater gives 1.73 times the heat of its charge heater. FORL's gives 1.64, Kaduna's 2.30, and Detroit's stripper heater burned less than its charge heater. The patent prints no flow, so only the ratio can be compared.
- **The meters agree with the chimneys to about a tenth.** With the gas that a laboratory analyzed in Detroit in June 2022, the metered fuel brings 38.1 and 43.1 thousand Btu a barrel to the charge heater and 30.6 and 19.3 to the stripper's.
- **Two riddles in Detroit's reports.** The report of 2022 calls about 60 million Btu an hour the firing rate of the vacuum heater. The metered gas of this very heater brings 59 as net heat, so the name is probably a slip. And the "stripper charge rate" of 2018 is 1.56 times that of 2017 on slightly less fuel, so the two may not count the same stream.

**What it does in FORL's usual hour:**

| | |
|---|---|
| Naphtha | 54.0 t/h, comes and goes with 127 °C |
| Feed before the exchanger, behind it, and into the bed | 39, 293 and 370 °C |
| Charge heater and reboiler | 7.5 and 12.3 MW at Kaduna's flow of 118.1 t/h, 3.43 and 5.61 MW here |
| Stripper, top and bottom | 138 and 237 °C, at 15.0 bar |
| Its condenser | 1.26 MW |
| Vapor from its top | 0.20 t/h, so the reformer would get 0.37 in 100 less naphtha |

| Check, with its limit stamped before the unit was built | Found | Allowed |
|---|---|---|
| Elements and heat of the unit, every hour | Equal to the count, 0 J | Equal, 0 J |
| A second calculation in Python, 3,312 numbers in 24 hours: temperatures | 0.003 K | 0.01 K |
| The same: flows and heats | 3e-06 | 1e-4 |
| Numbers of the older day file that moved outside what the rule names | 1,667 of 270,576 | 0 |
| Time for the 24 hours, beside the program before it | 1.00 times (0.93 and 1.08 in two rounds) | 1.25 times |

- **One check fails by the letter.** The rule named the header's gas, the boilers, the steam and the hydrogen that is sold as what may move. It forgot that two more fires share one gas with the nine older ones, and that each share is a whole number of atoms. So the older fires moved too, by at most 12 J and 0.00003 mol in an hour.
- **The bed changes nothing.** FORL's naphtha holds no sulfur and no olefins that hydrogen could take. Its sulfur, 0.06% at most, is left out of the crude's books, and the coker's naphtha is sold as it is. The unit shows what the treatment costs in heat, not what it removes.
- **What a coker's naphtha would do.** If a third of the feed were one with 30% of olefins, the bed would warm by 41 K and the charge heater would burn 18.0 instead of 38.4 thousand Btu for a barrel. Detroit's unit takes some, so its charge heater should burn less than FORL's. It burns more.
- **The reformer still gets the untreated stream.** The unit works on a copy of it, and the day file says so. The network counts molecules by their formulas and this unit spreads their isomers anew, which cools the naphtha by 0.2 K. That is why it is not passed on.
- **Open choices.** 100 normal m³ of hydrogen for each m³ of naphtha is invented. With 50 the charge heater burns 37.6, with 200 it burns 40.5. A reflux of 0.10 gives the stripper's heater 50.3, one of 0.30 gives 64.2.
- **Kaduna's reactor stands under 32.7 bar, FORL's heats are taken at 26,** the last pressure at which the equation of state was held against measurements. At Kaduna's own pressure the charge heater burns 38.7 and the stripper's 56.2.
- **The trays' efficiency came after the rule.** O'Connell's law needs a viscosity that hydrogen has not, and refused. So the stripper has the 90 in 100 that the paper on Balikpapan prints.
- **Not here:** what the bed removes, the sour gas and water, a splitter behind the stripper, tubes and burners.

`crates/forl-flowsheet/src/naphtha_treater.rs` is the unit, `crates/forl-archetype/src/site/naphtha_treater.rs` holds its settings. `cargo test --locked -p forl-flowsheet --test naphtha_treater -- --nocapture` prints every number, and `scripts/e2e/rc_33_naphtha_treater.sh OUT` repeats the second calculation, checks a day and plants faults that the checks must find.

### FORL's steam turns a turbine before it heats

FORL's boilers make more steam than the columns need, and it all came straight from 39.5 bar. A refinery lets its steam through a turbine first: some leaves half way and heats the columns, the rest goes on to a condenser. Since RC-33.73 FORL has three steam mains and one turbine between them, with two taps and a condenser. The pressures are those of the
[power plant beside the refinery in Taranto](https://va.mite.gov.it/File/Documento/247763). How much a machine gives comes from a published line of power over flow ([Sun and Smith 2014](https://www.aidic.it/cet/14/39/234.pdf)), and what steam could give at most from FrankenSim's steam tables. Nothing is fitted.
**In the usual hour it gives 26.8 MW. Held against four real machines the law hits two and is wrong by about a factor of two on the other two: level 1.**

**What was foretold.** Rule and forecast were each stamped by two outside authorities, at 20:15:54 and 20:18:10 UTC on 25 December 2026. The printed powers were read after that. The rival gives every machine 73.9% of its ideal power, the mean of three turbines in the law's paper.

| Power, MW | Foretold | Printed | Miss | The rival's miss |
|---|---|---|---|---|
| Taranto, the machine without a condenser, at its greatest flow | 8.07 | 8.00, nominal | +0.9 in 100 | -2.4 |
| Taranto, the machines with one tap and a condenser, at their greatest flows | 20.11 | 10.00, nominal | +101.1 | +92.5 |
| [Sugar mill in Brazil](https://pmc.ncbi.nlm.nih.gov/articles/PMC7375969), turbine without a condenser | 15.26 | 8.09, metered | +88.6 | +72.1 |
| The mill's turbine with a condenser | 26.67 | 24.76, metered | +7.7 | -4.7 |

- **All three judgments on them fail.** The two in Taranto miss by 71.5 in 100 together and the two in the mill by 62.9, where 10 were allowed. Over all four the law misses by 67.3 and the rival by 58.7, so eight coefficients did worse than one number.
- **Half of this was lost before anything was opened.** The count of digits of the covered numbers says that the mill's first turbine gives less than 10 MW. The forecast said so.
- **In Taranto the reading was wrong, not only the law.** The file prints the greatest flow in, at the tap and into the condenser: 80, 60 and 65 t/h. FORL's rule let 65 t/h go to the condenser. They seem to be limits one by one. With the tap at its own greatest flow FORL finds 10.72 MW, 7 in 100 above the nominal 10. That was calculated afterwards and saves nothing.
- **The mill's first turbine is weak by its own numbers.** Its steam comes out with 259 °C, where FORL's would have 107. That heat and its power agree with each other: it takes 43 in 100 of what the steam could give. The paper blames part load. By the law it would run above full load.
- **The law's paper does not return its own table.** For its three turbines at work it prints 9.05, 11.80 and 7.94 MW. The same law with the paper's coefficients gives 9.40, 12.88 and 8.70, and the machines gave 8.99, 11.88 and 8.01. The rule said this before it was stamped.
- **A design house reckons nearly the same as the rival.** Amec Foster Wheeler's report on ReCAP's refineries takes 75% for old machines. That one number misses the four by 60.4.

**The mains and who takes from them**, in the usual hour:

| Main | FORL | Taranto | Who takes from it |
|---|---|---|---|
| High | 39.5 bar, 370 °C | 60 bar, 471 °C | The steam reformer's feed 9.6 t/h, the reboiler of the reformate's stabilizer (230 °C), since RC-60 the sulfur plant's two heaters (234 and 210 °C), and since RC-68 the heater of the unit behind it (234 °C) |
| Middle | 14.8 bar, 264 °C | 14.8 bar, 322 °C | The reboilers of the reformate's splitter (169 °C) and of the gas plant's stabilizer (176 °C) |
| Low | 4.5 bar, 154 °C | 4.5 bar, 235 °C | The steam blown into the crude tower, the vacuum tower and the cracker, 25.0 t/h together, and the reboilers of the dehexanizer, the gas plant's desorber, both amine units and since RC-68 the one behind the sulfur plant (114 to 128 °C), and since RC-33.89 the deaerator, 10.2 t/h |
| Condenser | 0.047 bar, 32 °C, 87 in 100 of it still vapor. Since RC-33.82 this is the usual hour's, and it moves with steam and weather | 0.05 bar | 63.2 t/h |

| Part of the turbine | Steam, t/h | Power, MW | Of what the steam could give |
|---|---|---|---|
| High to middle | 186.9 | 9.71 | 76.5 in 100 |
| Middle to low | 146.3 | 8.06 | 80.7 |
| Low to the condenser | 63.2 | 9.01 | 77.2 |

| Check, with its limit stamped before the turbine was built | Found | Allowed |
|---|---|---|
| Heat of the steam against power and heat behind, 24 hours | 8.2e-15 of it | 1e-9 |
| Every kilogram is fed, condensed in a reboiler or sent to the condenser | 1.7e-16 of it | 1e-9 |
| A second calculation in Python with the steam tables typed in again, 22,968 numbers: temperatures | 0.0039 K | 0.01 K |
| The same: powers, flows and heats | 8.1e-05 | 1e-4 |
| Older numbers of the day file that moved, other than the steam of the seven reboilers and what is left over | 0 | 0 |
| Time for the 24 hours, beside the program before it | 0.95 times | 1.10 times |

- **A valve that the rule forgot.** The parts are as large as their flow in the usual hour was before RC-33.89, and over the day the steam for the condenser swings from 22.3 to 114.3 t/h. The rule did not say where steam goes that a part cannot swallow. In FORL it passes through a valve beside the part, does no work and keeps its heat. The power of the day lies between 16.4 and 28.7 MW.
- **FORL's low main is colder than Taranto's,** because FORL's boilers start 100 °C lower. The towers and the steam reformer keep the temperatures that their sources print for their steam, so the crude heater and the hydrogen furnace add 2.26 MW on the way, since RC-33.89.
- **26.8 MW are 42.0 kWh for a tonne of crude.** Taranto's units used 63.0 in 2005. What FORL's machines for gas and its pumps need of it stands in the next two sections.
- **What the choices move.** With every part a quarter larger the usual hour gives 26.0 MW. If the reboilers' steam came straight from the boilers, as it did before, it would give 22.1 MW and send 73.5 t/h to the condenser instead of 63.2.
- **A little too cold behind each part.** The law's power is that of the shaft, so what the bearings turn into heat counts as if the steam had lost it.
- **Not here:** turbines that drive a pump or a compressor, a generator, pipes, start, stop and wear. The condenser has had a size and cooling water since RC-33.82.

`crates/forl-flowsheet/src/steam_turbine.rs` holds the law and the mains, `crates/forl-archetype/src/site/own_gas.rs` the sizes. `cargo test --locked -p forl-flowsheet --test steam_turbine -- --nocapture` prints every number, and `scripts/e2e/rc_33_steam_turbine.sh OUT` repeats the second calculation, checks a day and plants faults that the checks must find.

### Machines move FORL's gas

FORL's units have always taken their gas at the pressure that they need, and nobody said who gives it. Since RC-33.74 eight machines do, and their power is set against the turbine's. Two published numbers say how good they are: machines with pistons need the work of a machine without losses over 0.88 ([US Department of Energy, 2015](https://www.energy.gov/sites/prod/files/2015/08/f25/fcto_myrdd_delivery.pdf)), and turbo machines lose about a quarter of their work in every small step of the pressure, a polytropic efficiency of 0.74 that a [patent](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/10724793) calls widely available. Heat, volume and entropy of the real gas are FrankenSim's. Nothing is fitted.
**In the usual hour the machines need 13.3 of the turbine's 26.8 MW. Held against the hydrogen compressors of a real refinery FORL asks for 16 in 100 too much, where 10 were allowed: level 1.**

**What was foretold.** The rule was stamped by two outside authorities at 21:42:16 UTC on 25 December 2026, FORL's own powers at 21:47:27. Only then were the printed ones read. They stand in an [article on two compressors of a hydrocracker](https://www.ogj.com/home/article/17220346/rerating-of-compressors-motors-debottlenecks-hydrocracker) in the American Midwest. Each has three steps with pistons. Their maker calculated the power for ten flows of hydrogen, and it is no measurement.

| Hydrogen, million cubic feet a day | Foretold, hp | Printed, hp | Miss | The rival's miss |
|---|---|---|---|---|
| 27.5, the machine as it stood, from the text | 2,939 | 2,735 | +7.5 in 100 | +31.8 |
| 27.5, the same machine in the table | 2,939 | 2,886 | +1.8 | +24.9 |
| 27.9 | 3,431 | 2,936 | +16.8 | +43.8 |
| 29.4 | 3,615 | 3,078 | +17.4 | +44.5 |
| 30.9 | 3,800 | 3,241 | +17.2 | +44.2 |
| 31.4 | 3,861 | 3,327 | +16.1 | +42.8 |
| 32.0 | 3,935 | 3,365 | +16.9 | +43.9 |
| 39.6 | 4,869 | 4,132 | +17.8 | +45.0 |
| 48.3 | 5,939 | 5,002 | +18.7 | +46.1 |
| 58.0 | 7,132 | 6,046 | +18.0 | +45.1 |
| 63.3 | 7,784 | 6,607 | +17.8 | +44.9 |

- **The table fails** with a root mean square of 15.95 in 100, where 10 were allowed. **So does a chart** with the power at three pressures before the machine: 13.97 in 100. FORL's power rises with that pressure, as the maker's does.
- **The right kind of machine is much nearer.** The rival gives the same machines the 0.74 of a turbo machine, and misses by 42.04.
- **The table shows no trace of the assumptions that the article names for it.** For all but the first machine it names a lower pressure before, a higher one behind, more loss in the dampers and 3% for safety. FORL took all four, which makes 15 in 100. Yet the maker's powers are 104 to 106 hp for a million cubic feet a day in every row of his table, the first one included. Without the four FORL finds 107. That was seen after the powers had been read, and it saves nothing.
- **The dampers cost a third of what FORL's rule makes of them.** With 5% lost, the maker's power for the same flow rises by 6.1 in 100 and FORL's by 19.5. If only the whole machine had two dampers and not each of its steps, it would be 6.5.
- **The turbine's law of RC-33.73 fails on a fifth machine.** A [refinery in Oklahoma](https://www.h2-tech.com/articles/2023/april-2023/maintenance-and-reliability/a-case-for-online-continuous-performance-monitoring/) measured a compressor and the steam of its turbine at two times. The law gives the turbine 63 and 66 in 100 more than its compressor took. The forecast said that this would fail, because the turbine's poor efficiency had leaked before. By now the law has hit two of five machines.

**The eight machines** in the usual hour. All steps of a machine raise the pressure by the same ratio, and none with pistons by more than a step of the machine in the article does.

| Machine | Gas, kg/s | From and to, bar | Steps | Hottest | Power, MW |
|---|---|---|---|---|---|
| Blower for the air of the cracker, turbo | 46.16 | 1.01 to 3.31 | 1 | 188 °C | 7.906 |
| Rich gas of cracker and coker, turbo | 20.18 | 3.4 to 12.4 | 2 | 79 °C | 2.931 |
| Recycle gas of the reformer, turbo | 6.75 | 8.2 to 12.4 | 1 | 69 °C | 0.921 |
| Net gas of the reformer to the first drum, pistons | 2.35 | 8.2 to 26.1 | 3 | 61 °C | 0.742 |
| The same to the second drum, pistons | 2.19 | 26.1 to 56.8 | 2 | 61 °C | 0.487 |
| Recycle gas of the gas oils' hydrotreater, turbo | 0.44 | 45.3 to 51.7 | 1 | 59 °C | 0.107 |
| Hydrogen for the gas oils' hydrotreater, pistons | 0.08 | 28.0 to 51.7 | 2 | 70 °C | 0.076 |
| Hydrogen for the naphtha's hydrotreater, pistons | 0.43 | 28.0 to 32.7 | 1 | 54 °C | 0.100 |
| All | | | 13 | | 13.269 |

| Check, with its limit stamped before the machines were built | Found | Allowed |
|---|---|---|
| Power against the heat that the gas gains, 24 hours | 1.1e-15 of it | 1e-9 |
| A second calculation in Python with the equation of state written anew, 40 numbers of the judges' machines and 1,920 of the day: temperatures | 0.000009 K | 0.01 K |
| The same: powers, flows and heats | 1.4e-06 | 1e-4 |
| Older numbers of the day file that moved, of 290,280 | 0 | 0 |
| Time for the 24 hours, beside the program before it | 1.04 times | 1.10 times |

- **13.5 MW are left.** Over the day the machines need 13.0 to 13.5 MW, and the turbine leaves between 3.1 and 15.3. This sets shaft against shaft: a motor and a generator between them would each keep some of it. FORL's pumps and the cooling tower's fans come on top (the next sections).
- **The blower's air.** It leaves the blower with 188 °C. FORL's cracker takes it with 191 °C, a number that was copied from [another plant](https://vtechworks.lib.vt.edu/handle/10919/28720) before the blower existed.
- **The gas plant's machine.** In the paper on [the plant in China](https://www.mdpi.com/2227-9717/11/7/2140) a simulator lets the rich gas leave its compressor with 105 °C. FORL finds 104.4 °C if one casing does all the work, and 76.2 °C with two casings and a cold drum between them. For the turbine that drives it FORL's law gives 209 °C behind it where the paper has 206.
- **The compressor in Oklahoma.** FORL gives it 141.5 and 142.6 °F behind it, where 143 and 144 were measured. Its power comes out 28 in 100 too low. Most of that is the flow: the paper's pounds are 30 in 100 more than its cubic feet of that gas hold. For each pound FORL is 6 and 7 in 100 too low.
- **Beside Taranto.** For a tonne of crude the machines need 20.8 kWh. All of Taranto's refinery took 63.0 from its wires in 2005. Blower and rich gas need 49.1 kWh for a tonne of the cracker's feed, and Taranto's cracker took 25.1 from its wires. Whether its large machines turn on steam was not looked up.
- **With the best machines.** With the 0.868 that [NASA](https://ntrs.nasa.gov/citations/19720011352) once calculated as the best for a centrifugal compressor the turbo machines would need 9.85 MW instead of 11.86.
- **Copied pressures do not always fit together.** The rich gas comes to its compressor with 3.4 bar, as in the plant in China. FORL's cracker blows its air in at 3.3 bar, as the one in Trecate, and nobody has computed what the gas loses on its way through riser, column and coolers. With a lower pressure before it the compressor would need more. The gas oils' recycle gets the ratio of the machine in Oklahoma, because its own loss of pressure is not known.
- **The drum between the two casings stays dry.** At 38 °C and 6.5 bar all of FORL's rich gas is still vapor, in every hour of the day. It holds little beyond four carbon atoms, and no water. The rule also made room for water and argon in the gases. None of the eight holds any.
- **Not here:** motors, generators, gears and bearings, part load, surge, and the size and speed of a machine.

`crates/forl-flowsheet/src/gas_machines.rs` holds the law, `crates/forl-archetype/src/site/gas_machines.rs` the eight machines. `cargo test --locked -p forl-flowsheet --test gas_machines -- --nocapture` prints every number, and `scripts/e2e/rc_33_gas_machines.sh OUT` repeats the second calculation, checks a day and plants faults that the checks must find.

### Pumps lift FORL's liquids

FORL's units have always got their liquids at the pressure that they need, and nobody said who lifts them. Since RC-33.75 fourteen pumps do, and the next section adds eight at the towers. Two laws of the European Union say how good they are, one for [pumps](https://faolex.fao.org/docs/pdf/eur113548.pdf) and one for [motors](https://www.legislation.gov.uk/eur/2019/1781/annex/I/adopted). Each prints a formula for the least efficiency that a new one must have. Nothing is fitted. Where nobody prints a pump's speed and stages, FORL takes those with the best efficiency.
**In the usual hour these fourteen need 4.37 MW, 2.80 of them for the cooling water of the whole refinery (RC-33.78, below). For 17 real pumps FORL misses the best efficiency by 6.6 points where 5 were allowed: level 1.**

**What was foretold.** The rule was stamped by two outside authorities at 22:54:21 UTC on 25 December 2026, FORL's numbers for every judge at 22:57:09. Only then were the printed ones read. The rival is one flat number of the [US Department of Energy](https://www.energy.gov/sites/prod/files/2014/05/f16/pump.pdf): pump and motor together turn 70% of the current into work on the liquid.

A [master's thesis at KTH](https://kth.diva-portal.org/smash/get/diva2:680071/FULLTEXT01.pdf) of 2013 went through the pumping stations of three water companies in Zambia. It prints the rated flow and head of the pumps, their best efficiency, and what gauges and meters showed.

| Pumps | Flow and head | Foretold | Printed | Miss, points | The rival's miss |
|---|---|---|---|---|---|
| Raw water, 1 and 2 | 676 m³/h, 20.3 m | 85.0 | 70 | +15.0 | +4.1 |
| High lift, 1 to 4 | 421 m³/h, 130 m | 84.4 | 79 | +5.4 | −6.1 |
| High lift, 5 | 833 m³/h, 126 m | 85.2 | 77 | +8.2 | −4.1 |
| Kabundi main, 1 and 2 | 450 m³/h, 31 m | 84.5 | 84 | +0.5 | −9.9 |
| Kabundi main, 3 to 5 | 691.2 m³/h, 67 m | 85.0 | 86 | −1.0 | −13.0 |
| Kabundi booster, 1 | 500 m³/h, 65 m | 84.6 | 78 | +6.6 | −4.7 |
| Kabundi booster, 2 | 350 m³/h, 80 m | 83.9 | 77 | +6.9 | −3.6 |
| Kasompe, 1 to 3 | 54 m³/h, 20 m | 77.2 | 76 | +1.2 | +3.2 |

- **The efficiencies fail, and still beat the rival.** The root mean square over the 17 pumps is 6.57 points, the rival's 7.54. The formula hits eight pumps by about a point. It knows only flow and head, so it cannot tell the good pump of 450 m³/h from the poor one of 676.
- **The meters fail worst.** For six groups of these pumps the thesis prints flow, pressure, current and voltage. FORL foretells 14 to 51 in 100 less power than they draw, 37.9 as a root mean square where 15 were allowed. The rival misses by 30.1. The thesis tells of pumps that run away from their best point, of worn parts inside and of valves kept half shut. FORL's law knows none of these, and how much each of them costs was not worked out.
- **Designed power plants fail too.** NETL's [cost baseline](https://www.osti.gov/servlets/purl/1893822) lists the pumps of 23 power plants and what they draw: 76 loads. FORL misses them by 18.4 in 100 where 10 were allowed, the rival by 13.4. Cooling water comes nearest, 7.5 in 100. For the feed pumps of the gas plants, which lift 2.4 km, FORL asks for too much, because its pumps end at seven stages. With fourteen the law would give the greatest of them 69.5% instead of 54.5.
- **One of NETL's tables has slipped by a row.** In plant B11A the cooling water pumps, which move 62,000 m³/h, draw 100 kW as printed. The numbers add up to the plant's own total only if each belongs to the row above it. The 18.4 counts them so. As printed FORL would miss by 593 in 100 and the rival by 679.
- **A pump with seven stages holds.** The Italian Aerospace Research Centre prints 63.5% for a [feed pump](https://zenodo.org/records/23676170) of 45 m³/h and 440 m. FORL foretold 60.3, with 5 points allowed.

**The fourteen pumps** in the usual hour. The pressure before a pump is that of the unit it draws from. Behind it stands the pressure of the next unit, and on top of that what a heater and exchangers on the way take: 5.5 and 2.3 bar, as printed for a [crude unit in Iraq](https://www.intechopen.com/online-first/76907) and copied for all others.

| Pump | Liquid, kg/s | From and to, bar | Head, m | Efficiency, pump and motor | From the wires, kW |
|---|---|---|---|---|---|
| Crude to its tower | 177.1 | 1.0 to 13.1 | 136 | 85.0, 96.0 | 289.5 |
| Residue to the vacuum tower | 115.6 | 2.1 to 5.5 | 36 | 84.4, 94.3 | 50.6 |
| Vacuum residue to the coker | 54.3 | 0.02 to 10.2 | 101 | 82.4, 94.8 | 68.6 |
| Gas oils to the cracker | 61.3 | 0.01 to 11.2 | 123 | 83.1, 95.2 | 93.3 |
| Diesels to their hydrotreater | 30.6 | 1.9 to 61.9 | 714 | 68.7, 96.0 | 324.3 |
| Naphtha to its hydrotreater | 15.0 | 2.2 to 40.5 | 523 | 64.9, 95.5 | 124.1 |
| Treated naphtha to the reformer | 15.0 | 15.0 to 22.6 | 103 | 76.4, 92.7 | 21.3 |
| The reformer's liquid to its second drum | 12.7 | 8.2 to 56.8 | 559 | 57.4, 95.5 | 126.6 |
| Amine to the hydrotreater's gas | 9.4 | 1.5 to 51.7 | 516 | 50.4, 95.3 | 98.7 |
| Amine to the fuel gas | 23.5 | 1.5 to 11.3 | 101 | 77.8, 93.5 | 31.9 |
| Cracked gasoline to the gas plant | 27.0 | 3.4 to 12.4 | 131 | 80.2, 94.2 | 46.0 |
| Feed water to the boilers | 57.4 | 2.3 to 39.5 | 404 | 80.1, 96.0 | 296.2 |
| Condensate from the turbine | 17.5 | 0.05 to 2.3 | 23 | 78.0, 89.3 | 5.6 |
| Cooling water | 7,783.6 | 1.0 to 4.0 | 30 | 84.7, 96.0 | 2,814.8 |
| All | | | | | 4,391 |

| Checked | Found | Allowed |
|---|---|---|
| Books of every pump, motor and the cooling water in 24 hours, 2,088 balances | 5.9 × 10⁻¹⁶ | 10⁻⁹ |
| Second calculation without FORL's code: 200 numbers of the judges' pumps | 4.6 × 10⁻¹² | 10⁻⁴ |
| The same for 3,840 numbers of the day | 4.6 × 10⁻⁵ | 10⁻⁴ |
| Older numbers of the day that moved, of 293,448 | 0 | 0 |
| Time for the 24 hours, beside the program before it | 1.02 times | 1.10 times |

- **Over the day** all pumps need 5.06 to 5.61 MW, with the eight at the towers. After them the turbine has 10.0 MW left in the best hour and lacks 1.9 in the last, in which the boilers raise the least steam.
- **Beside Taranto.** Pumps and machines for gas together need 29.0 kWh for a tonne of crude, where all of Taranto's refinery took 63.0 from its wires in 2005. Unit by unit the two cannot be compared yet. FORL's crude unit needs 1.8 kWh for a tonne and Taranto's took 6.0, and fans and the desalter's grids and pumps are missing in FORL. FORL's reformer needs 42.5 and Taranto's took 12.1. Whether Taranto's compressors turn on steam was not looked up.
- **What the choices move.** With pumps that just pass the law's weaker limit of 2013 all twenty-two would need 5.56 MW, with the rival's 70% 5.79, instead of 5.23. A quarter more or less lost in every exchanger moves it by 0.02.
- **Odd pumps.** Nothing charges FORL for a stage or for a slow motor, so it picks odd ones: the cooling water's has three stages at 242 turns a minute. Speed and stages in the state file are what the formula likes best, and no real pump's.
- **Two pumps of other papers.** For the feed pump of a [sugar mill in Brazil](https://pmc.ncbi.nlm.nih.gov/articles/PMC7375969) FORL gives 731 kW, the paper 711 with an assumed 70%. The [gas plant in China](https://www.mdpi.com/2227-9717/11/7/2140) prints the power of its two pumps but no pressure before them. So the rule's comparison with them cannot be made. The 4.7 kW of the first would lift its gasoline by 1.8 bar with FORL's pump.
- **What stretches the law.** It was made for clean cold water and for pumps up to 150 kW and 16 bar. FORL uses it for oil at 40 °C and warmer, and for up to 60 bar. Water has the density of FrankenSim's IAPWS-IF97 and so has the amine. An oil is counted with its density at 60 °F, however hot it is, and what a thick oil costs a pump is left out.
- **Not here:** the pumps inside the other units, spare pumps, part load and wear, thick oil, and the height of a unit.

`crates/forl-flowsheet/src/pumps.rs` holds both laws, `crates/forl-archetype/src/site/pumps.rs` all pumps of the refinery. `cargo test --locked -p forl-flowsheet --test pumps -- --nocapture` prints every number, and `scripts/e2e/rc_33_pumps.sh OUT` repeats the second calculation, checks a day and plants faults that the checks must find.

### Pumps at both towers, and fifteen pumps of a real design

The fourteen pumps above leave out the liquid that turns around inside the towers. Since RC-33.77 eight more lift it: the reflux of both towers, four pumparounds, the naphtha from the crude tower's head, and the kerosene. For the first time pumps of a refinery judge FORL's laws too. They belong to a crude and vacuum unit for 500 t/h that SnamProgetti designed for the refinery in Taranto. Italy's environment ministry published [its streams and a list of what every pump draws](https://va.mite.gov.it/File/Documento/3946).
**FORL misses the 15 powers by 31 in 100 where 15 were allowed, and their sum by 17 where 10 were allowed. The pumps stay at level 1.**

**What was foretold.** The rule was stamped by two outside authorities at 01:51:10 UTC on 26 December 2026. After that the flows, densities and pressures were read, and FORL's powers were calculated and stamped at 02:01:09 UTC. Only then was the list opened. How many digits each of its powers has was known before. The laws are those of the section above, and nothing in them was changed. The rival is again the US Department of Energy's 70% for pump and motor together.

| Pump | Flow and head | Listed, kW | Foretold | Miss in 100 | The rival's miss | Of the listed power the liquid gets, in 100 |
|---|---|---|---|---|---|---|
| Crude behind the desalter | 655 m³/h, 352 m | 721 | 596.6 | −17 | −4 | 67 |
| Heavy vacuum gas oil and its pumparound | 654 m³/h, 339 m | 654 | 558.1 | −15 | −1 | 69 |
| Crude to the desalter | 583 m³/h, 288 m | 600 | 482.7 | −20 | −7 | 65 |
| Middle pumparound | 738 m³/h, 204 m | 330 | 321.1 | −3 | +14 | 79 |
| Atmospheric residue | 329 m³/h, 142 m | 211 | 119.9 | −43 | −35 | 46 |
| Light vacuum gas oil and its pumparound | 226 m³/h, 298 m | 201 | 181.9 | −10 | 0 | 70 |
| Bottom pumparound | 681 m³/h, 117 m | 173 | 174.4 | +1 | +17 | 82 |
| Vacuum residue | 176 m³/h, 240 m | 147 | 127.1 | −14 | −6 | 66 |
| Top pumparound | 774 m³/h, 113 m | 135 | 188.6 | +40 | +63 | 114 |
| Gas oil | 192 m³/h, 228 m | 133 | 105.4 | −21 | −13 | 61 |
| The stabilizer's reflux | 50 m³/h, 459 m | 122 | 58.4 | −52 | −61 | 28 |
| Naphtha from the tower's head | 138 m³/h, 190 m | 120 | 65.1 | −46 | −42 | 41 |
| Heavy naphtha | 95 m³/h, 284 m | 96 | 65.4 | −32 | −30 | 49 |
| Light naphtha | 82 m³/h, 260 m | 81 | 52.6 | −35 | −34 | 46 |
| Kerosene | 59 m³/h, 224 m | 64 | 32.6 | −49 | −50 | 35 |

| Judgment | Found | Allowed | |
|---|---|---|---|
| Pump by pump, root mean square | 31.1 in 100 | 15 | fails |
| Better than the rival | 31.1 against 32.7 | smaller | holds |
| The sum, 3,130 against 3,788 kW | −17.4 in 100, the rival −6.1 | 10 | fails |
| Pumps that could be told from the streams | 15 of 16 | 12 | holds |

- **FORL's small pumps are too good.** The five that move less than 140 m³/h come out 32 to 52 in 100 too low. Of their listed power 28 to 49 in 100 reaches the liquid, where FORL's pumps pass on 57 to 75. For the two lower pumparounds of the crude tower, at about 700 m³/h, list and FORL agree within 3. The list doesn't say how its powers were found, and it was not found out here why it asks so much for the small ones.
- **The second judgment hangs on one pump.** Without the top pumparound the rival misses by 29.3 and FORL by 30.4.
- **The list contradicts its own streams there.** By the table of streams the liquid of the top pumparound alone takes 154 kW, and the list gives its motor 135. It is scored as printed.
- **It is a design and no meter.** The document calls the consumptions provisional. The list's powers make its printed sum to the last digit.
- **With the regulation's stricter index of 0,10** the miss would be 28.7 in 100 and the sum's 12.4.

**The eight pumps at FORL's towers** in the usual hour. The pressure before each is that of its tray. By how much it rises is a copy of the design: what the same service gets there. The design's crude tower has no pump for a reflux, so FORL's borrows from the pump that lifts the naphtha at the same place.

| Pump | Copied from | Liquid, kg/s | kg/m³ | From and to, bar | Head, m | Efficiency, pump and motor | From the wires, kW |
|---|---|---|---|---|---|---|---|
| Reflux of the crude tower | naphtha from the head | 22.1 | 688 | 1.85 to 14.6 | 188 | 78.5, 94.5 | 55.1 |
| Its top pumparound | the same | 87.9 | 681 | 1.87 to 9.0 | 107 | 84.5, 95.4 | 114.5 |
| Its middle pumparound | the same | 59.0 | 693 | 1.93 to 14.7 | 188 | 83.4, 95.6 | 136.8 |
| Its bottom pumparound | the same | 50.8 | 717 | 2.02 to 9.5 | 107 | 83.3, 94.8 | 67.4 |
| Naphtha from its head | the same | 17.8 | 772 | 1.85 to 14.6 | 168 | 77.0, 94.0 | 40.5 |
| Kerosene | the same | 13.1 | 830 | 1.93 to 15.5 | 166 | 74.4, 93.5 | 30.7 |
| Reflux of the vacuum tower | light vacuum gas oil | 38.6 | 829 | 0.01 to 22.5 | 277 | 79.8, 95.6 | 137.4 |
| Its pumparound | heavy vacuum gas oil | 65.8 | 826 | 0.02 to 24.9 | 307 | 81.4, 96.0 | 253.5 |

- **They need 0.84 MW together.** All twenty-two pumps take 5.23 with them. Of the turbine's 26.8 MW 8.3 are left after pumps and machines for gas.
- **FORL's crude and vacuum unit now needs 1.8 kWh for a tonne of crude.** The design lists 9.0, and Taranto's older unit took 6.0 in 2005. FORL's crude unit has no fans and lights yet, and its desalter uses no power. In the design's list the air coolers take 303 kW, the fans of both furnaces 250 and the desalters 64 of 4,498. It also has pumps for a stabilizer and for splitting the naphtha, and lifts its crude twice.
- **Not here:** the desalter's pumps, the pumps inside the other units, the coker's recycle, spare pumps, part load and thick oils.

`crates/forl-flowsheet/tests/unit_pumps.rs` holds the forecast against the list, and `scripts/e2e/rc_33_unit_pumps.sh OUT` repeats the second calculation, checks a day and plants faults that the checks must find.

### One cooling tower for the refinery, and what its fans take

FORL's refinery throws away 344 to 396 MW in condensers, coolers and cooled drums. Until RC-33.78 only the turbine's condenser and the coolers behind the machines for gas had water for that, and the water came from nowhere. Now a cooling tower takes all heat that its water can take. It is the tower of "The cold water of a cooling tower", 3,278 copies of Almería's pilot side by side, and it stands in the air that Detroit's airport measured on 4 February 2019, hour by hour. The water comes back at 16 °C, what evaporates is lost, and the fans turn as fast as the hour asks.
**What fans take was foretold before any power was read, and the law failed in all three places. Beside 23 measured states of a pilot plant it misses by 123 in 100 where 20 were allowed. The fans stand at level 1.**

**What was foretold.** The rule was stamped by two outside authorities at 02:48:51 UTC on 26 December 2026 and FORL's powers at 03:01:10 UTC. Only then the judges' powers were read. The law said: at full speed a fan is as good as [the energy code of Washington State](https://lawfilesext.leg.wa.gov/Law/WAC/WAC%20%2051%20%20TITLE/WAC%20%2051%20-%2011C%20CHAPTER/WAC%20%2051%20-%2011C-403327.htm) asks of a new cooling tower or dry cooler, at the code's own rating point. Its motor is as good as the European Union asks, and its power falls with the cube of the speed. The rival knows the same code and only the heat: so much heat for each horsepower.

| Judgment | FORL's miss | The rival's | Allowed | |
|---|---|---|---|---|
| Two fans of a [pilot plant in Almería](https://zenodo.org/records/17312546), 23 measured states | 123 in 100 | 247 | 20 | fails |
| Its tower's fan alone, five states | 62 | 452 | 20 | fails |
| Better than the rival, 23 states | 123 against 247 | | smaller | holds |
| The tower fans of 21 [designed power plants](https://www.osti.gov/servlets/purl/1893822) | 491 | 262 | 20 | fails |
| Pumps and fan of a cooling water unit [designed for Taranto](https://va.mite.gov.it/File/Documento/3946), 650 kW | +76 | +79 | 15 | fails |

- **Both parts of the law are wrong there.** Measured power falls much more slowly than the cube. At 40% of its full speed the tower's fan still takes 0.38 kW where FORL says 0.13. At full speed the dry cooler's fan takes 6 to 8 kW with the tower's beside it, and FORL says 16 to 17.
- **The power plants' fans take a sixth of what FORL foretold.** Their designers took one share of the heat for all 21, 3.66 W for each kilowatt. The code names the least that a new tower must reach, and the power on its nameplate. These great towers do far better.
- **Taranto's document contradicts itself.** One chapter lets two pumps run and the other one. With one pump FORL is 28 in 100 too high, which fails too.
- **The first judgment was lost before the rule was stamped, and nobody noticed.** The powers of twelve states had been seen with every digit covered. How many digits they have was enough to know it. The rule says "about ten rows" and draws no conclusion.
- **The forecast left the pilot tower's range in the power plants' air.** The law of the fill was fitted from 2.16 kg/s of water on, and there it was used at 1.9. The forecast doesn't say so.

**What the refinery's fans do instead.** The law that failed is not used. At full speed the fans take the designers' share, 1.41 MW for the 386 MW that it was built for, those of the hardest hour before RC-33.89. At lower speed the power falls with the 1.69th power of the speed, as the pilot tower's does. That was fitted to the 23 states after they had been read, and misses them by 6 in 100 (two cubes: 35). Nothing has judged either number.

| 4 February 2019, hour of UTC | Heat, MW | Wet bulb, °C | Fans' speed, in 100 | Fans, MW | All pumps, MW | Left of the turbine's power after the loop of propane too, MW |
|---|---|---|---|---|---|---|
| 0 | 362.5 | 7.2 | 75 | 0.88 | 5.26 | 5.7 |
| 4 | 364.0 | 5.8 | 67 | 0.72 | 5.29 | 8.6 |
| 10, coldest air | 353.2 | 3.7 | 57 | 0.54 | 5.17 | 4.9 |
| 11, most heat | 396.6 | 4.0 | 66 | 0.70 | 5.62 | 8.4 |
| 18, damp air and much heat | 377.0 | 8.5 | 95 | 1.29 | 5.41 | 8.0 |
| 20 | 348.1 | 8.8 | 85 | 1.06 | 5.11 | −0.6 |
| 23, dampest air, hardest for the tower | 345.2 | 9.7 | 96 | 1.32 | 5.07 | −4.0 |

- **In the last four hours the refinery has to buy electricity,** 0.6, 0.2, 3.7 and 4.0 MW. The boilers raise the least steam then, and in the last hour the turbine gives 16.2 MW. Over the day 5.9 MW are left on average. The table and these numbers are those since RC-68, whose unit takes steam and cooling water.
- **The cooling water's pump is now the greatest of all.** It lifts 7,500 to 8,620 kg/s by 30 m and takes 2.7 to 3.1 MW. Before, with the heat of two places only, it took 0.39 MW. The fans take a third of that.
- **The heat is more than was thought.** The rule says "more than 200 MW". Earlier counts looked at the coolers that the day file names. The main columns of coker and cracker and the coolers of light products are hidden in the net heat of their units. Taken from each unit's own balance, both towers, coker and cracker give 208 MW together, the turbine's condenser 35 and the gas plant 40.
- **The month that an agent plays (RC-34) counts these pumps and not the fans.** Its cooling water's pump lifts the water for all this heat too. Its power has no fans in it, because that month has no weather.
- **Two places are too cold for this water,** the condenser of the reformate's stabilizer (12 °C) and the second recontactor (10 °C). Since RC-33.83 a loop of propane serves them and gives its heat to this tower (next section).
- **All of this heat has a giver** since RC-33.89 ("Nothing for free", below). Until then the feeds of two columns and one smaller stream were warmed by nobody, both reformates left the refinery hot, and the pumps' work ended nowhere.
- **The tower loses 1.3 in 100 of its water to the air.** With drops and what is let go to keep the salt down, 436 to 502 t/h have to be made up, 0.71 t for a tonne of crude in the usual hour. NETL's rule of thumb would say 1.6 in 100: in this cold air more of the heat goes into warming the air.
- **Why this day.** The rule asked for the middle day of 2019 by wet bulb, 27 November. In the cells that this day needs, each would get less water than the law of the fill covers. So the next colder day was taken, as the rule provides.
- **What a summer day would do.** With a wet bulb of 23.0 °C no fan and no number of cells brings the water to 16 °C. RC-33.82 runs the tower and the turbine's condenser through every hour of 2019 (above).

| Check | Found | Allowed |
|---|---|---|
| Books of heat, water and air in 24 hours, 600 balances | 6.4 × 10⁻¹³ | 10⁻⁹ |
| Heat that the air takes beside the heat that the refinery gives, by two records of water's heat | 0.6 in 1,000 | 5 in 1,000 |
| Second calculation without FORL's code, 528 numbers of the day | 0.9 in 1,000 | 1 in 1,000 |
| Older numbers that moved, beside those of the cooling water's pump, the sum of the pumps and what the turbine has left | 0 of 299,400 | 0 |
| Time for the 24 hours | 1.06 times | 1.1 |

- **The two calculations part by up to 5 in 10,000 of the air,** because they take the heat of gases from two published sets of records, GRI-Mech's in FORL and NASA's in the script. With GRI-Mech's, read as FORL reads them, the script agrees to 3 in a million.
- **Not here:** air coolers (Taranto's design cools six services with air), the fans of heaters and boilers, plume, noise and chemicals, and how a real tower would be divided.

`crates/forl-flowsheet/src/fans.rs` holds the fans, `cooling_tower.rs` finds the air for a wanted temperature, and `crates/forl-archetype/src/site/cooling.rs` sets the tower under the refinery. `cargo test --locked -p forl-flowsheet --test cooling -- --nocapture` prints every number, and `scripts/e2e/rc_33_cooling.sh OUT` repeats the second calculation, checks a day and plants faults that the checks must find.

### Cold that water cannot give: a loop of propane

Two places in FORL's refinery are colder than its cooling water. The head of the reformate's stabilizer leaves its condenser at 12 °C, and the second recontacting drum stands at 10 °C. Until RC-33.83 the books took 4.74 MW away there and nobody did it. Now water cools the stabilizer's head to the 38 °C of every other cooler, which is 2.80 MW, and a loop of propane takes the other 0.92 MW and all 1.10 MW of the drum. Propane boils there, a compressor lifts its vapor, and the cooling water condenses it. In the usual hour that takes 464 kW of electricity.
**The compressor's law was foretold and stamped for two measured heat pumps and thirteen machines from a maker's list. The two heat pumps it hits within 5 and 13 in 100, where 15 were allowed. The list it misses by 24 in 100, where 10 were allowed, and three simpler guesses do better there. Level 1.**

**What was foretold.** Two outside authorities stamped the rule at 19:50:38 UTC on 26 December 2026 and the forecast at 19:51:43. The measured powers, heats and efficiencies were read after that. The law is that of Doughty and others for piston compressors with hydrocarbons, as [Müller and others](https://etkhpcorderapi.extweb.sp.se/api/file/3008) print it. It says which share of the electricity becomes work, from the two pressures and the vapor's superheat. FORL calculates the work from FrankenSim's propane. Nothing is fitted.

| Judgment | FORL's miss, in 100 | Allowed | |
|---|---|---|---|
| Heat that the propane gives and the water takes, [Aachen](https://zenodo.org/records/22097811), 170 of 195 states | 7.4 | 5 | fails |
| FrankenSim's propane beside REFPROP, 195 states: heat, work | 1.4 and 0.7 | 2 | holds |
| Boiling temperature, the same states | 0.20 and 0.05 K | 0.5 K | holds |
| Electricity of [thirteen Bitzer machines](https://zenodo.org/records/17599603), 669 to 757 points each | 23.8 | 10 | fails |
| Electricity measured in Aachen, and in [Barcelona](https://zenodo.org/records/5155136), 29 states | 5.4 and 13.0 | 15 | holds |
| Scatter in Aachen around the law's own mean, beside one fixed efficiency | 2.6 against 3.6 | smaller | holds |
| Better than three guesses on the maker's list | 23.8 against 10.2, 21.2 and 10.1 | smaller | fails |

- **On the list it goes wrong at high ratios of the pressures.** Between 2 and 8 the miss is 6 to 8 in 100, from 8 to 12 it is 17, and above 12 it is 65, on average with too much electricity. The refinery's loop has a ratio of 2.4.
- **The guesses that win** are a newer law by Müller and others (10.2), and one fixed efficiency of 0.62, the mean of the points on which the older law was set (10.1). FORL's own 88% for pistons with its motor misses by 21.2.
- **Size alone explains nothing.** The smallest machine is hit best, within 11 in 100, and two of middling size worst, with 39. The thirteen names are nine sizes, so the list is less than thirteen witnesses, and it holds a maker's polynomials and no measured points.
- **The first judgment fails in the meters too.** The authors' own heats from REFPROP miss their water's by 7.9 in 100.
- **Aachen's gauge could move its result.** The pressure before that compressor is known to 0.235 bar. With as much less, FORL is 9.5 in 100 too high on average, with as much more 1.8 too low, and as printed 3.6 too high.
- **The forecast expected the first judgment to hold.** The maker's list it called open and rather lost, the measured machines and the three guesses open.

**The refinery's loop.** Propane boils 5 K below the coldest of the two places. Nobody printed that distance for such a loop, so the 5 K are invented. The propane condenses at 38 °C.

| The propane, 26.0 t/h | Temperature, °C | Pressure, MPa | Density, kg/m³ | Vapor in it |
|---|---|---|---|---|
| Before the compressor | 5.1 | 0.552 | 12.0 | all |
| Behind it | 53.1 | 1.305 | 26.2 | all |
| Behind the condenser | 37.9 | 1.305 | 483 | none |
| Behind the valve | 5.1 | 0.552 | 45.8 | 24 in 100 |

| What if | Electricity, kW |
|---|---|
| As it stands, 4.3 times as much cold as electricity | 464 |
| 3 or 10 K instead of 5 | 428 or 559 |
| 5 K of superheat before the compressor | 458 |
| Cooling water 5 or 13 K warmer | 628 or 1,010 |
| A turbo machine of 74 in 100 with FORL's motor, as for the gas machines | 417 |

- **Over 4 February 2019** it takes the same in every hour, since the reformer runs alike in all of them. After it 5.9 MW of the turbine's power are left on average, and in the last four hours 0.2 to 4.0 MW have to be bought.
- **Over the weather of 2019** warm water makes it dearer: 603 kW on average in June, 721 in July, and 1,004 in the hardest hour, in which the propane condenses at 50.8 °C. The 8,644 answered hours add up to 4.65 GWh, 0.64 of them because of warm water. That is two thirds of what the turbine loses to it.
- **The machine is 45 times larger than any that judged the law.** It takes in 2,175 m³ of vapor an hour, and the largest one on the list sweeps 49. A refinery would use another kind of compressor. That is why the loop stands at level 1 whatever the law earns.
- **The vapor comes without superheat,** because it boils off a pool. The law was set on points with 4.8 K or more. By its own formula that is worth 0.006 of an efficiency of 0.62.
- **The liquid's density** is only as good as Peng and Robinson's equation, which was not judged here. The loop's electricity does not hang on it.
- **The drum needs more cold than its book says.** FORL's books of a drum count heat and work together. The cooler behind the last compressor for net gas has taken 48 kW of this drum's heat already, and the pump behind the first drum adds 121 kW that no book of the drum knows. Since RC-33.89 the propane takes both, 3.7 in 100 more cold than before. The other drums' books count the same way, and the heat for the cooling tower is mended there too.
- **The month that an agent plays (RC-34)** pays for this electricity too. Its seven other settings of the crude tower change it by less than 2 in 10,000.

| Check of RC-33.83 | Found | Allowed |
|---|---|---|
| Books of the loop, 24 hours and 8,644 of the year | 2.6 × 10⁻¹² and 6.5 × 10⁻¹³ | 10⁻⁹ |
| Electricity beside the least that any machine needs | 1.95 times, at least | 1 |
| Second calculation without FORL's code, 720 numbers of the day: flows and powers, temperatures | 8 × 10⁻¹⁰, 6 × 10⁻¹⁰ K | 2 in 1,000, 0.05 K |
| The same for 120 hours of the year, 480 numbers | 7 × 10⁻¹¹ | 2 in 1,000 |
| Tower, condenser and loop together in 119 hours, 1,831 numbers; the fans' power among them | 0.4 and 1.4 in 1,000 | 2 and 3 in 1,000 |
| FORL's library against the stamped forecast, 1,130 states | 3 × 10⁻⁹ | 2 in 1,000 |
| Older numbers of the day that moved | 527 of 300,624, all of the cooling water, its tower and pump, or sums with them | only those |
| Time for the 24 hours, over three pairs of runs | 0.97 times as long | 1.1 |

**Not here:** several stages with a drum between them, as [two](https://patents.google.com/patent/US7591149B2/en) [patents](https://patents.google.com/patent/US6691531B1/en) on such loops have, which would need less electricity. Cold that the products give back to a feed, a compressor of the right size, oil in the propane, leaks and frost are missing too.

A first timing gave 1.26. During it another calculation of mine ran on the same machine, so three new pairs were decided on before any of their numbers was seen.

`crates/forl-flowsheet/src/chiller.rs` holds the law with its range and refuses beyond it, and `crates/forl-archetype/src/site/cold.rs` the loop. `cargo test --locked -p forl-flowsheet --test cold -- --nocapture` prints every number of the judgment, and `scripts/e2e/rc_33_cold.sh OUT` repeats the second calculation, checks a day and a year, and plants faults that the checks must find.

### Nothing for free: every kilowatt has a giver and a taker

FORL's books close unit by unit, to the joule. They say how much heat a unit takes up, and they never asked who gives it. So the refinery warmed things for nothing. In the first hour of its day 16.7 MW came from nowhere, 14.1 to 20.8 over the day, and 5.1 MW of the pumps' work ended nowhere. Since RC-33.89 the whole site closes, from crude, gas, air and water at one border to products, chimneys, cooling tower and wires at the other.
All numbers here are those of that day, 4 February 2019, before the sulfur plant came (RC-60), and "first hour" is its first. The usual hour of the other sections is a run of its own, without that day, and its numbers differ a little.

**In each of the 24 hours what comes in and what leaves differ by 11 to 14 W, while 353 to 434 MW burn. A second calculation without FORL's code finds every line of that balance within 1 in 10⁹ of what burns. No plant judges it, so it raises no level.**

| What was free | MW, first hour | Who gives it now |
|---|---|---|
| The boilers' water, from condensate and fresh water to 125 °C | 7.28 | Steam from the low main, in a deaerator |
| The feeds of the dehexanizer and of the reformate's stabilizer, and the gas before the pressure-swing unit | 6.00 | Heavy reformate, diesel and kerosene that a cooler would take down anyway, and 0.09 MW of steam |
| Steam hotter than its main, for both crude towers, the cracker and the steam reformer | 2.30 | A coil in the crude heater, and one in the hydrogen furnace |
| Natural gas for the steam reformer at 500 °C | 0.97 | The same furnace's flue gas |
| The cracker's air, 2.8 K warmer than its blower leaves it | 0.14 | Still nobody. The balance names it |

**What it costs.** Nothing in the network moved but the two coolers for reformate that it gained. The crude heater burns more and the boilers as much less, because all of the refinery's gas is burnt either way.

| | First hour, before and now | Most steam | Least steam |
|---|---|---|---|
| Crude heater burns more, MW | 1.80 | 1.04 | 1.93 |
| Steam into the deaerator, t/h | 9.0 | 15.7 | 5.7 |
| The turbine gives, MW | 27.56, 25.15 | 28.46, 28.66 | 17.68, 15.53 |
| Left after machines, pumps, fans and propane, MW | 7.45, 5.13 | 8.06, 8.41 | −2.53, −4.56 |
| The cooling tower takes, MW | 367.0, 359.6 | 406.6, 392.9 | 348.0, 342.4 |

- **The refinery has to buy electricity in five hours of the day, where it was two.** On average 5.6 MW are left instead of 6.4. The hours lose very different amounts. In ten of them more steam comes to the turbine's last part than it can take, and the rest passes a valve. There the deaerator takes what gave no power anyway, and the refinery gains 0.26 to 0.39 MW. In five more hours that was so before and is no longer: they lose 0.1 to 1.6. The other nine lose 2.0 to 2.3.
- **The deaerator.** The turbine's condensate, the reboilers' and fresh water at 15 °C meet steam from the low main until all of it boils at 124 °C. The pump behind it warms the water by the last degree. In the first hour that takes 9.0 t/h of steam for 203 t/h of water. Every reboiler's condensate comes back, which no real refinery manages.
- **The same formula on a printed drawing.** The Idaho National Laboratory calculated the steam system of a refinery and printed each stream ([report](https://www.osti.gov/servlets/purl/2480855), Figure 9). From the other streams FORL's formula asks 1.277 kg/s of steam for that deaerator, and 1.277 are drawn. That is 7.8 in 100 of its water, where FORL's takes 4.4: half of FORL's water comes back from the reboilers with about 167 °C and gives heat, in the drawing 23 in 100 come back with 100 °C. Nobody measured the drawing, so it checks the arithmetic and no plant.
- **Four exchangers, the same in every hour.** Heavy reformate gives 1.62 MW and then diesel 2.39 to the stabilizer's feed. What diesel has left, 1.73 MW, goes to the dehexanizer's feed, and kerosene gives 0.18 to the gas. Hot and cold stay 15 K apart at twenty-one places along each (invented, as at the other exchangers). Steam gives the rest. The heavy reformate's cooler has nothing left to do.
- **Two coils.** In the crude heater the gas passes the steam coil with 397 °C and the crude's last tubes behind it with 366. Were the coil behind all of the crude's tubes, the gas would be colder than the steam has to become. In Trecate's crude heater the coil lies at the same place. In the hydrogen furnace the gas comes down from 896 to 753 °C and raises that much less steam.

**What still has no other end, line by line.** Their sum is almost nothing and would hide them, so `crude_state` prints each, and each kind must stay within 0.1 in 100 of what burns.

| Named line, MW | First hour | Why |
|---|---|---|
| Two records of steam | 0.24 from nowhere | The network knows steam as an ideal gas, the mains know it by IAPWS-IF97 |
| Warmer air for the cracker and the hydrogen furnace | 0.20 from nowhere | The first temperature is another plant's print, the second is invented |
| Warmth of the fuel | 0.36 thrown away | The fires count their gas from 27 °C on |

**What a closed balance proves.** Each heat has a giver and a taker. It doesn't prove how much it is: with both ends wrong by the same amount it stays closed. That is so for every fire but the boilers', for every reboiler and every exchanger. With the boilers it is not: steam and turbine follow from its duty, so there a mistake does show. If the crude heater's duty were a megawatt too large, it would burn more, the tower would take that megawatt, and nothing would show. These hold the duties:

| Duty | Held against | How closely |
|---|---|---|
| Crude heater and vacuum heater | What the trays and coolers of their columns say | 0.21 and 0.10 MW, the same in every hour. Column and network take light molecules from different records |
| The reformer's four | The reformer's own book, with its exchanger | 1 in 10⁹ |
| Coker, cracker, gas oil hydrotreater | The streams before and behind them, without FORL's code | 1 in 10⁴ |
| The naphtha treater's two | Its reactor and its column, without FORL's code | 3 in 10⁶ |
| The reboilers of dehexanizer, stabilizer and splitter, two in the gas plant, and the one behind the hydrotreater's wash, with four condensers | Their columns calculated anew from the streams before them, without FORL's code | 8 in 10⁹ |
| The reboiler behind the wash of the refinery's own gas | That wash calculated anew, without FORL's code | 1 in 10⁴ |
| The exchangers for the two feeds and the gas | Both their sides, without FORL's code | 3 in 10⁹ |

| Other water for the boilers, first hour | Steam into the deaerator, t/h | The turbine's last part gives more, MW |
|---|---|---|
| Fresh water at 5 °C instead of 15 | 9.6 | −0.09 |
| Fresh water at 25 °C | 8.4 | +0.08 |
| Four fifths of the reboilers' condensate come back | 14.0 | −0.71 |
| Hot products warm the fresh water to 20 K below the deaerator | 3.7 | +0.75, for 3.9 MW from the products |

- **A mistake that this found.** The books of the refinery's drums count heat and work together. The second recontactor needs 1.10 MW of cold and not 1.02, so the loop of propane takes 464 kW instead of 447.
- **A planted kilowatt shows.** In each group of rows that crosses the border one kilowatt more opens the sum by a kilowatt, and so does every transfer inside that keeps one of its ends only.
- **The turbine, its condenser, the tower and the propane's machine keep their sizes,** so the turbine now runs at part load in the first hour. New sizes would hide a part of what the heat costs. The tower would do with about 3,200 cells instead of 3,278.
- **Not here:** steam that is vented, heat that pipes and tanks lose, leaks, the cold of the gas behind the second recontactor, and the size of the new exchangers and coils.

`crates/forl-archetype/src/site/border.rs` draws the balance, `deaerator.rs`, `warmth.rs` and `coils.rs` beside it are the new givers. `cargo test --locked -p forl-flowsheet --test site_balance -- --nocapture` prints every line, and `scripts/e2e/rc_33_site_balance.sh OUT` repeats the second calculation, checks a day and plants faults that the checks must find.

### A tower that draws its own air, and the water that two of them lose

Some cooling towers have no fans. The air above their fill is warm and damp and so lighter than the air outside, and a high shell turns the difference into a draught. Nobody has to tell FORL how much air that is (RC-33.79). It is the flow at which the pull equals what the shell and the fill hold against it, and with it come the water's temperatures and what evaporates. The refinery's own tower keeps its fans.
**The answers were held against [two great towers in Opole, Poland](https://doi.org/10.3390/en15165969), measured over two years. FORL hits the temperature of the cooled water within 0.62 K. The water that the towers lose comes out 17 in 100 too high on average, so this tower stands at level 1.**

**What was foretold.** Two outside authorities stamped the rule at 05:36:06 UTC on 26 December 2026 and FORL's numbers at 06:05 UTC. The columns with the lost and the cooled water were read after that, at 06:05:25. Two sizes were not printed, the shell's area and how good the fill is. They were set on the designers' own formula for the cooled water, which holds none of the measurements. They came out at 8,653 m² and 4.38, and miss the formula by 0.22 K.

| Judgment | FORL's miss | Allowed | |
|---|---|---|---|
| Lost water in calm air, three classes | 29.0 in 100 | 10 | fails |
| Lost water in all twelve classes | 19.9 in 100 | 15 | fails |
| How much more is lost for each megawatt-hour in warm than in cold calm air | 1.20 times, measured 1.37: −12.3 in 100 | 10 | fails |
| Temperature of the cooled water | 0.62 K | 2.0 | holds |
| Better than the authors' own simple balance, once each has lost its mean miss | 10.0 against 9.2 in 100 | smaller | fails |

| Air, °C | Wind, m/s | Power of both units, MW | Lost water, FORL, t/h | Measured | Miss, in 100 | Cooled water, FORL, °C | Measured |
|---|---|---|---|---|---|---|---|
| 7.0 | under 1 | 909 | 969 | 743 | +31 | 15.23 | 15.85 |
| 7.1 | 1 to 2 | 1055 | 1105 | 886 | +25 | 15.74 | 15.84 |
| 6.9 | 2 to 3 | 1091 | 1135 | 981 | +16 | 15.73 | 16.29 |
| 7.0 | over 3 | 1142 | 1186 | 1042 | +14 | 15.96 | 16.39 |
| 14.8 | under 1 | 910 | 1098 | 798 | +38 | 20.63 | 21.30 |
| 15.0 | 1 to 2 | 1244 | 1435 | 1181 | +22 | 21.46 | 21.26 |
| 15.2 | 2 to 3 | 1235 | 1430 | 1260 | +13 | 21.58 | 21.17 |
| 14.9 | over 3 | 1171 | 1360 | 1125 | +21 | 21.27 | 20.37 |
| 22.0 | under 1 | 1077 | 1383 | 1222 | +13 | 25.92 | 25.38 |
| 21.9 | 1 to 2 | 1172 | 1482 | 1383 | +7 | 25.97 | 25.39 |
| 21.9 | 2 to 3 | 1283 | 1597 | 1547 | +3 | 26.07 | 25.20 |
| 21.8 | over 3 | 1317 | 1632 | 1565 | +4 | 26.04 | 25.11 |

- **Most of the success with the cooled water is the designers'.** Their formula alone misses it by 0.63 K, and FORL's tower was set on that formula.
- **FORL is no better here than the simple balance of the paper's authors,** air that leaves full of vapor halfway between the warm and the cooled water. As they stand they miss by 20 and 18 in 100, both on the high side. The old rule of thumb, 0.8 in 100 of the water for each 10 °F, misses by 37.
- **The wind does something that FORL doesn't have.** In calm air FORL is 27 in 100 too high, and 18, 11 and 13 in the three windier groups. The paper finds the same: wind raises the loss for each megawatt-hour.
- **The paper's own numbers don't fit together either.** This was looked into after the judgment and changes nothing about it.
  - The authors give a formula for what evaporates. In all twelve classes it lies above everything that they measured as lost, by 1 to 36 in 100.
  - Take the heat that their formulas give the water, and let the air leave full of vapor, as they assume. Then a certain amount must evaporate, whatever the tower. The measured loss is 0.74 to 0.98 of it.
  - Less heat can't explain that alone. If one unit had carried all the power of a class, the heat would be 11 in 100 smaller. In nine of the twelve classes FORL's loss would have to fall further.
  - [An earlier paper](https://doi.org/10.3390/en14196412) by the same group prints 1.41 t lost for each megawatt-hour over a year of one unit, at 576.6 MW on average. The twelve classes come to 1.04 t at 578.5 MW for each unit, and FORL's numbers for them to 1.18.
- **What it is remains open.** Heat that went elsewhere, air that leaves less than full, and a gap in the towers' water balance would all do it, and the papers don't tell them apart. Until a better record is found, FORL's lost water has no good judge.
- **The failure was seen coming.** The covered columns showed how many digits each number has. That was enough to know before the stamp that FORL was at least 10 to 14 in 100 too high in three classes. The stamped forecast says so, and says that the first judgment will probably fail. It was left as the rule makes it.
- **The designers' formula is misprinted.** It holds the square of the humidity twice. As printed, FORL's tower misses it by 2.1 K, and with one of the two read as the square of the air's temperature by 0.22. The rule said beforehand how to choose.
- **The search for the tower had to be mended twice** between rule and forecast, because its steps ran away in humid air at 30 °C. No law and no setting changed, and nothing measured had been read. The stamped forecast tells of both.

| Check | Found | Allowed |
|---|---|---|
| Books of water and heat in twelve classes, 24 balances | 4.8 in 10¹² | 10⁻⁹ |
| Draught against resistance | 1.0 in 10⁹ | 10⁻⁶ |
| Second calculation without FORL's code, 74 numbers | 1.0 in 10,000 and 0.0005 K | 1 in 1,000 and 0.01 K |
| Numbers of the refinery's day that moved | 0 | 0 |

- **Drops** that the air carries off count with [EPA's factor](https://www.epa.gov/sites/default/files/2020-10/documents/13.4_wet_cooling_towers.pdf) for such towers, and are next to nothing. The average that the paper quotes from another author, 0.15 in 100 of the water, would add 16 to 27 in 100 to FORL's loss.
- **Not here:** wind, the washed flue gas that one of the two towers carries, ice, rain below the fill, and a refinery's weather over a whole year.

`crates/forl-flowsheet/src/draught.rs` holds the shell. `cargo test --locked -p forl-flowsheet --test draught -- --nocapture` prints every number, and `scripts/e2e/rc_33_draught.sh OUT` repeats the second calculation and plants faults that the checks must find.

### How dense is each cut of a crude?

Both towers start from narrow cuts of a crude and need the density of each. The usual shortcut knows only the crude's own density and gives all cuts one Watson
factor, which ties density to boiling point. In 2022 Stratiev and others published the measured densities of up to 23 cuts of each of 37 crudes, from extra light to
heavy, under an open licence. So the shortcut could be tested. The rule was written on the bead before anything was calculated (RC-33.20). Each crude is foretold
from the others, and never from a relative such as another Basrah or Kazakh crude.

| Root mean square miss of a cut's density between 70 and 550 °C, g/cm³ | 28 crudes that the older limits took, 584 cuts | All 37 crudes, 765 cuts |
|---|---|---|
| One Watson factor for the whole crude | 0.0140. **Fails**: 0.010 was allowed. It beats a typical crude in 7 of 28 and should in two thirds | 0.0163, better in 11 |
| A typical crude: the mean density of the same cut in the others | 0.0131 | 0.0149 |
| **A typical shape of the factor along the curve, now in the twin** | 0.0108, a fifth less than one factor and better than it in 25 of 28 | 0.0127, better in 33 |

- **Where one factor goes wrong.** It is right in the middle. At 70 to 100 °C it makes a cut 0.013 too dense on average, and at 390 to 550 °C 0.010 to 0.021. The
  residue comes out 0.035 too light, at worst 0.11.
- **What the shape is.** 24 numbers in `crude::cuts::WATSON_SHAPE`: how the factor of each cut stands to that of its crude, on average over the 37. They are fitted,
  and marked so. The crude's own density still sets the level, so its volumes add up.
- **What it does to the towers.** Little. The crude tower's temperatures miss by 9.3 K instead of 9.2, and its 95% points by 14.1 instead of 14.3. Nothing in the
  shape came from that tower. The vacuum tower was judged with the feed of its own rule and keeps it. The shape would not have saved it (above).
- **A crude with measured cuts needs neither.** `Cuts::measured` takes the measured densities.
- **Heavier and lighter cuts are allowed than before**, gravities of 0.62 to 1.076 instead of 0.64 to 1.00. Nine of the 37 crudes were refused, now none is. The law for heat was compared
  with oils up to 1.00. For an asphalt of 1.044 the Bureau of Standards found the heat of an oil of 1.00 within 2%, so a cut beyond the old limits gets the heat of the nearest
  oil inside them. Until RC-33.54 the limit stood at that one asphalt. The Bureau gives the same equation for petroleum asphalts in general, to about 5%, and calls 0 to 15 °API their range. 0 °API is 1.076.
- **The residue is one cut in the source.** So the shape has a step at 550 °C: the crude tower's cut below it has a gravity of 0.942 and the one above 1.003. No real
  oil has such a step.
- **Sulfur.** The crude's sulfur, spread as in the other crudes, foretells a cut's within a typical factor of 1.4 for gas oil, 1.6 for middle distillate and 3.0 for
  naphtha. By the rule it is usable up to 1.5, so for gas oil only. No unit uses it yet.
- **What this cannot show.** One laboratory measured all 37, and one refinery chose them. The volumes of the cuts add up to the crude's own density within 2%, and
  their sulfur to the crude's within 16%, except for Kazakh1, Kazakh2 and El Sharara (0.47, 1.36 and 1.62 times).

`cargo test --locked -p forl-unitops --test plant_crude_cuts -- --nocapture` prints a line for each crude, and `scripts/e2e/rc_33_crude_cuts.sh OUT` compares them
with a second calculation in Python.

### What is a crude's naphtha made of?

A reformer needs more than density. Its hydrogen and its cooling come from the naphthenes, so FORL has to know how much of a naphtha is paraffins, naphthenes and
aromatics. An assay seldom says so. RC-33.48 asked whether density and boiling range give it away. The rule was written on the bead before any composition
in the judging paper was read, and the forecast was posted ten seconds before that table was opened.

Two laws were tried on seven naphthas that had been read already: three cuts each of the Venezuelan crudes Leona and Merey, and a typical feed of the reformer that
Pashikanti followed. Law A is Riazi and Daubert's of 1980. Law B takes the densities of 54 pure hydrocarbons, one curve for each family, and one fitted number for
the aromatics' part of the rings. Law B came nearer and made the forecast. The judges were cuts of the Kurdish crudes Taq Taq and Kirkuk.

| Root mean square miss in volume points | Seven that choose | **Six Kurdish cuts, foretold** | Of these, two up to 80 °C | Four above 80 °C |
|---|---|---|---|---|
| **Law B, the forecast** | 10.1 | **15.8. Fails**: 6.0 was allowed | 22.3 | 11.2 |
| The nearest cuts of Leona and Merey | | 18.0 | 23.4 | 14.5 |
| Law A, not chosen | 13.2 | 12.1 | 15.5 | 9.9 |
| A line in the boiling point alone | 5.2 | 17.8 | 23.4 | 14.3 |

- **So FORL has no such law.** Law B beats its rival and still misses by too much. Nothing in FORL uses it, so it has no level and no place in the library. It stays in
  the test `naphtha`, where the next attempt can be measured against it. **A refinery that starts from crude must take a crude whose naphtha was analysed.**
- **Why it fails.** At one boiling point paraffins are only about 0.08 lighter than naphthenes. An error of 0.01 in density therefore moves the paraffins by about ten
  points, and the density of a narrow cut has to be worked out from wider ones.
- **What the error would do.** With 11 points moved from naphthenes to paraffins, the four beds of the Asia-Pacific reformer cool by 219 K instead of 244 and make 8%
  less hydrogen (`reformer_reference.py --naphtha`).
- **A mistake in the rule.** It held a crude's Watson factor constant below 93 °C, although the section above has a measured shape for it. With that shape law B misses
  by 10.2 points. This was calculated after the answers were known. It does not count, and it fails too.
- **The seven choosing naphthas were a poor guide.** A plain mean fits them better than either law (8.6 points), and the law that lost there did better on the judges.
- **The sources contradict themselves.** The three cuts of a third crude, Tawke, list iso-paraffins without the normal ones and add up to 28, 66 and 63%, so they were
  not scored. Kirkuk's heavier naphtha is printed as the lighter one. The patent that prints law A has two digits exchanged in one constant, which the sum
  of the three shares gives away.
- **Four densities were misread** before the forecast was posted. The table of pure substances glues the measuring temperature to the density, and four of the 54
  have fewer decimals than the others. `naphtha_hydrocarbons.tsv` keeps what was used and has the right value beside it. Set right, the forecast misses by 15.7.

`cargo test --locked -p forl-flowsheet --test naphtha -- --nocapture` calculates the forecast and its score. `scripts/e2e/rc_33_naphtha.sh OUT` compares it with
`scripts/plant/naphtha_reference.py`, a second calculation that shares no code with it.

### From three totals to carbon numbers

Some assays do give the three totals. The reformer wants more: paraffins, naphthenes and aromatics of each number of carbon atoms. `carbon_numbers::spread` in
forl-flowsheet fills that gap from boiling points alone (RC-33.49).

- **Tiles.** Each carbon number of a family owns the temperatures from the highest-boiling member of the group below it to its own. So paraffins with seven carbon
  atoms own 68.7 to 98.4 °C, from hexane to heptane. The 23 ends come from the CRC Handbook's table.
- **Both sums hold.** The three families share every slice of the boiling curve so that each total and the curve are met. No naphthene lies below pentane and no
  aromatic below hexane. That gives a closed formula, and `scripts/plant/carbon_numbers_reference.py` finds the same shares by scaling rows and columns in turn.

Three naphthas that had been read before chose the rule. Then it was put on the bead, with 10 in 100 as the largest miss, and its forecast was posted 31 seconds before the
solvents' carbon numbers were opened.

| Weight at the wrong carbon number, in 100 | **24 solvents, foretold** | A patent's naphtha | The three that chose |
|---|---|---|---|
| **The law** | **23.4. Fails**: 10 was allowed | **17.3. Fails** | 10.1, 9.3, 8.6 |
| Every family spread like the normal paraffins | 28.7 | 20.7 | 11.9, 11.1, 11.8 |
| The same tiles without the two limits below pentane and hexane | 23.4 | 18.0 | 10.4, 9.3, 9.1 |

- **It beats its rival and misses its limit, so it stands at level 2.** The solvents are 43 products in [a report for California's Air Resources
  Board](https://ww2.arb.ca.gov/sites/default/files/classic/research/apr/past/98-310.pdf). The rule named the 24 of them that judge. The naphtha is in
  [US patent 9,598,649](https://patents.google.com/patent/US9598649B2/en).
- **The patent's naphtha is no blind test.** Its carbon numbers came on the screen 40 seconds before the forecast was posted, because a mask looked for "C5" and the page
  prints "C 5". The rule and the program were fixed before that.
- **The solvents are a hard judge.** The report prints the range of the grade, not of the bottle. CP15 and CP16 have the same range, but most of CP15's saturates have
  nine or ten carbon atoms and most of CP16's have more.
- **Where it misses:** it tells the naphtha too heavy, with half of the paraffins that have seven carbon atoms (12.3 for 24.6). Two thirds of that group are
  heptane itself, which boils exactly where the tile ends, so a boiling test puts about half of it into the next one.
- **A correction was tried and left out.** With tiles that end 6 K higher the four naphthas miss by 8.9 on average instead of 11.3. Set on three of them and
  scored on the fourth, the best shift is 3, 6, 7 and 8 K, and the mean only falls to 10.3. This was looked at after the answers were known.
- **What the error does.** Put into the feed of the Asia-Pacific reformer, the patent's miss changes little: the four beds cool by 247.4 K instead of 243.5 and make 3%
  more hydrogen (`reformer_reference.py --spread`). An error of 11 points between the families, as in the section above, costs 24 K and 8%. **So the totals must be
  measured, and the spread matters much less.**

`cargo test --locked -p forl-flowsheet --test carbon_numbers -- --nocapture` prints the shares and the score, and `scripts/e2e/rc_33_carbon_numbers.sh OUT` runs both
calculations. The crude tower in the network, below, uses it.

### What boils above the end of an assay?

A vacuum tower splits what an ordinary assay leaves whole. Leona's last cut ends at 520 °C, and what boils higher is 30 in 100 of its volume, printed as one residue. `heavy_end::HeavyEnd`
in forl-assay continues such a curve with Riazi's distribution, as [Tovar and others print it](https://skoge.folk.ntnu.no/prost/proceedings/distillation10/DA2010%20Conference%20Proceedings/5.%20Modeling%20&%20Simulation/PO42%20Tovar%20Development%20&%20Application%20of%20Continuous%20Thermodynamics.pdf).
The rule was on the bead before the first fit (RC-33.52). The 37 crudes of the density section above were cut up to 550 °C, so their last cuts could be hidden and foretold.

| Miss in the weight that boils below 550 °C, root mean square, in 100 of the crude | Curve known up to 360 °C | Known up to 490 °C |
|---|---|---|
| **The law** | **5.7. Fails**: 3 was allowed | **3.0. Fails**: 1 was allowed |
| A straight line with the slope of the last 100 K | 7.2 | 4.0 |
| The average of the other crudes, without relatives | 5.7 | **2.1** |
| The law with one of its three numbers fixed, as the paper has it | 7.6 | 5.9 |

- **It does not complete an assay.** The law reads too low, by 1.4 and 2.2 in 100 on average. From 490 °C the average crude is the better guess.
- **From 360 °C one crude decides which guess is better.** The law reads Kazakh1 29 in 100 too low. Its assay is odd: the 30 K from 360 to 390 °C hold 0.9 in 100 and the next 40 K hold 10.7. Without this crude the
  law misses by 4.4 and the average by 5.7. The limit is missed either way, and from 490 °C the law stays behind with 2.5. This was looked at after the score.
- **The paper never claimed that it would.** It describes oils inside the range where they were measured. It also keeps B, the power in the law, at 1.5 for every oil. The rule here let B run and did
  not say so. The last line of the table was calculated when that was noticed, after the answers were known.
- **One crude was foretold blind.** Merey is printed beside Leona. From its cuts up to 520 °C the law gave 62.16 vol% below 1,000 °F (538 °C), posted before its residue was read. 62.94 came over, and 4
  points of difference were allowed. That is one point, 18 K beyond the last cut, for one crude. The straight line gave 61.04.
- **Three points of Leona are no boiling points.** Its three residues end at 1,029 to 1,031 °F with 77, 81 and 83 vol% of the same crude below. One oil cannot have three shares below one temperature. In
  the last 23 °F the curve rises almost five times as fast as in the last measured cut. Oil that cracks in the flask would do that. The assay does not say so. The points stay in `figures.tsv`.
- **What FORL takes for Leona:** the measured cuts, then the law led through the end of the last one. It gives 72 vol% below 1,000 °F, 78 below 1,100 and 88 below 1,300. The two points of the residues
  that can be used, at 977 and 1,006 °F, lie 1.0 higher. Above 1,006 °F nothing was measured, so the vacuum tower on this crude shows how much its yield moves with this curve ("The vacuum tower behind it", below).
- **It was used once, and the forecast failed** (RC-33.53). The feed of a small refinery's vacuum tower was measured up to 32 vol% only. See "A second vacuum tower" above.

`cargo test --locked -p forl-assay --test heavy_end -- --nocapture` prints every number, and `scripts/e2e/rc_33_heavy_end.sh OUT` compares them with a second calculation in Python.

### An assay's residue in pieces

An assay prints its residue as one: one density, one sulfur, one figure for metals. A vacuum tower divides it. `residue::divide` in forl-assay says what each part would hold (RC-33.54). What boils just above the
last cut is more like that cut than like the residue. So its density follows from the last cut's Watson factor, and its sulfur, nitrogen, hydrogen and metals from the straight line through the last two cuts. The
last piece is what is left, so nothing gets lost.

37 crudes were measured up to 550 °C. The rule on the bead hid everything above 490 °C and foretold the cut from 490 to 540 °C. Their figures were in the repository already, so this was no blind forecast.

| Root mean square miss | Sulfur of 36 crudes, in 100 of itself | Density of 37 crudes, g/cm³ |
|---|---|---|
| **From the last two cuts** | **8.9. Holds**: 10 was allowed | **0.0063. Holds**: 0.010 was allowed |
| The same as in the last cut | 15.7 | 0.0183 |
| Everything above 490 °C as one, as an undivided residue has it | 53.7 | 0.0654 |

- **It leans low.** On average the sulfur comes out 6.7 in 100 too low and the density 0.0046 too high. Sulfur rises a little faster than the line.
- **What was not checked.** Anything above 540 °C, and nitrogen, hydrogen, metals and carbon residue anywhere. One laboratory measured all 37 crudes.

Leona's residue, 34 in 100 of its weight, is divided at 1,022 °F (550 °C), which is a cut point of the vacuum tower below, and at 600 °C:

| | Last measured cut, 461 to 520 °C | 520 to 550 °C | 550 to 600 °C | Above 600 °C | Residue as printed |
|---|---|---|---|---|---|
| In 100 of the crude's weight | 8.15 | 4.03 | 6.08 | 24.22 | 34.33 |
| Specific gravity | 0.955 | 0.973 | 0.989 | 1.053 | 1.031 |
| Sulfur, wt% | 1.76 | 1.88 | 1.99 | 3.01 | 2.70 |
| Nitrogen, ppm | 2,391 | 2,962 | 3,477 | 10,122 | 8,104 |
| Vanadium, ppm | 9.4 | 10.4 | 11.3 | 516 | 367 |
| Carbon residue, wt% | 0.12 | 0.17 | 0.22 | 28.7 | 20.3 |

- **Volumes** follow the law of the section before, which is a guess that failed its test. How much that matters is told at the vacuum tower.
- **Hydrogen** of the residue is not printed. It follows from the density by the law of 1929, as before.
- **Nickel** is printed for the cuts as a limit only (below 5 ppm). It goes with the vanadium, 102 parts to 367 as in the residue.
- **The assay does not agree with itself.** It also prints wider residues, from 650, 756 and 862 °F on. The narrow cuts inside them add up to 4 to 5% less sulfur and 6 to 8% less vanadium than those print, and to
  between 4% less and 16% more nitrogen.

`cargo test --locked -p forl-assay --test residue -- --nocapture` prints every crude.

### A real crude in the network's components

A network counts molecules and elements, and the crude tower separates slices of a boiling curve. `crude_tower` in forl-flowsheet stands between the two (RC-33.50), so
that a refinery can start from crude.

The crude is Leona from Venezuela. [Its assay of 1997](https://www.ogj.com/home/article/17241730/guide-to-world-crudes-assays-of-two-venezuelan-crudes-differ-significantly)
prints what the units behind a tower need.

- **Below 200 °C** it is made of 17 of the reformer's lumps. The assay prints paraffins, naphthenes and aromatics of three naphtha cuts, and the law above says which carbon
  numbers boil in which slice.
- **Above** six measured cuts are one component each, with the carbon, hydrogen, sulfur, nitrogen and vanadium that the assay prints. The residue is three more, as the section before says. The assay prints no
  hydrogen for it. That follows from its density by a law of the National Bureau of Standards of 1929.
- **The tower** is that of section 3 with its trays, pressures, steam and pumparounds. It is given the plant's cut points, 153 to 327 °C, and not its tonnes: Leona holds less naphtha,
  and the plant's flows would leave the upper trays dry.

| Product | t/h | What is in it |
|---|---|---|
| Gas, at 84 °C | 18.5 | All butane, 63% of the pentane, and 7% aromatics. A second, colder drum must get those back |
| Naphtha | 45.6 | 51.5 paraffins, 30.0 naphthenes and 18.5 aromatics in 100 |
| Kerosene | 47.1 | 71 in 100 are lumps of the naphtha range |
| Light diesel, diesel, gas oil | 26.9, 63.0, 20.1 | |
| Residue | 416.1 | 65 in 100 of the crude |

| Check, with its limit set before the kernel existed | Found | Allowed |
|---|---|---|
| Carbon, hydrogen, sulfur, nitrogen and oxygen, in and out | Equal to the count | Equal |
| The kernel against the library's tower, on the plant's own crude | 3 in 10^14 of the crude | 1 in 10^6 |
| A second calculation in Python: trays | 5 in 10^9 K | 0.1 K |
| The same: each component in each product | 0.0003% of what came | 0.1% |
| Warming the crude from 30 to 100 °C by the network's heat records and by the tower's law | 1.7% apart | 5% |
| Hydrogen of the lumps against the assay's, three naphthas | 0.22, 0.03 and 0.18 points off | 0.5 |

- **Level 1, and nothing here was foretold.** The assay and a first run of the tower on it had been seen before the rule was written. The checks show that the books and the sums are
  right, not that a plant would make these products.
- **The tower is not set for this crude.** The pumparounds take out what they take out at the plant. On Leona that leaves a reflux of 1.71 times the liquid product, and of 2.53 on
  the plant's crude, so the products overlap more than they would in a tower whose operators had set it anew.
- **What is assumed.** What boils below 20 °C, half a percent of the crude, counts as butane. Inside a measured cut the boiling curve is straight. The sulfur of the naphthas, 0.06% at
  most, is left out. The network knows butane only as a gas, so the 0.8 t/h that the tower leaves in its liquids go with the gas.
- **What the divided residue changed** (RC-33.54). Until then the residue was one component whose curve ran straight up to 900 °C, in one slice above 600 °C. With its pieces and finer slices no tray moves by
  more than 0.7 °C, and no product by more than 0.05%.
- **What the network cannot see.** A component keeps its formula while the tower changes how it boils. The light half of a cut goes into one product and the heavy half into the next,
  and both count as the same component there.

`cargo test --locked -p forl-flowsheet --test crude_network -- --nocapture` prints every number, and `scripts/e2e/rc_33_crude_network.sh OUT` runs both calculations.

### The vacuum tower behind it

The crude tower leaves 416 t/h of Leona, 65 in 100 of what came. Since RC-33.54 that residue goes to a vacuum tower. It is Luján de Cuyo's of the section "The vacuum tower, before and after its rebuild", with its
flash zone at 379 °C, its pressures, its steam and its cut points of 824 and 1,022 °F. The kernel is the crude tower's own, `crude_tower`, run a second time. It is told how much of each component the first
tower left in each slice of the curve.

| Product | t/h | In 100 of the residue | Sulfur, wt% | Nitrogen, ppm | Vanadium, ppm | Carbon residue, wt% |
|---|---|---|---|---|---|---|
| Light vacuum gas oil | 122.3 | 29.4 | 1.45 | 1,087 | 2.5 | 0.02 |
| Heavy vacuum gas oil | 98.4 | 23.7 | 1.77 | 2,445 | 10.4 | 0.18 |
| Vacuum residue | 195.4 | 47.0 | 2.79 | 8,661 | 409 | 22.7 |

| Check, with its limit set before the tower was calculated | Found | Allowed |
|---|---|---|
| Carbon, hydrogen, sulfur, nitrogen, oxygen, nickel and vanadium, in and out | Equal to the count | Equal |
| Heat of the tower | 0 J left over | 0 J |
| A second calculation in Python: 11 stages | 0.0000006 K | 0.1 K |
| The same: each component in each product | 0.000001% of its stream | 0.1% |
| The same: hydrogen, sulfur, nitrogen and vanadium of the products | Equal in every digit printed | 1% |

- **Level 1. These are not a plant's numbers.** Nobody ran Leona through this tower. At two real plants the same trays missed the gas oil by 11 points of the crude and by 7 to 14 of the feed (sections above).
- **The yield is given, not foretold.** The gas oil is what boils up to the plant's cut points. How much that is depends on the curve above 520 °C. With the law it is 52.7 in 100 of the residue, with a
  straight line 53.4, and with the average of the other crudes 52.9. The spread is small because the cut point lies only 30 °C above the last measured cut.
- **More evaporates than the products take.** 8.6 vol% of the feed fall back into the flash zone as liquid, and about 2 is [typical](https://people.mines.edu/jjechura/wp-content/uploads/sites/120/2019/02/CBEN409_03_Crude_Units.pdf). With
  the straight line it would be 10.7. An operator would run the flash zone colder or cut deeper. Neither was done here: the tower keeps its plant's temperatures.
- **A real heavy gas oil holds more metal.** The trays here are ideal and no droplets of residue fly along with the vapor. At Luján such droplets brought metals, carbon residue and asphaltenes into the heavy gas oil,
  [and the rebuild was to end that](https://www.ogj.com/home/article/17233010/low-capital-revamp-increases-vacuum-gas-oil-yield). What is printed here is the least that a cracker's feed would have.
- **What is assumed.** 1.2 t/h of oil that the tower leaves in the gas to the ejectors count as light gas oil, because the network knows no such gas. No oil cracks. The heavy pumparound takes 0.7 of the heat for each kilogram of
  gas oil that another plant's tower took in 1992, as at Luján. Its ejectors do not exist, and its heater burns fuel only in the day file (RC-33.66).
- **What the next units may take from here.** A coker gets the vacuum residue with its density, its elements and its carbon residue of 22.7 wt%. Almost all of that is the carbon residue that the assay prints above 520 °C. A cracker gets
  the gas oils' sulfur, nitrogen and hydrogen. Their metals and carbon residue are too low for judging a cracker's catalyst. Carbon residue is no element: the network does not carry it, and it is added up from the components' own.
- **The same slices for both towers.** They are 15 °C wide up to 700 °C. Below 1 part in a million of the residue the lightest slices are joined into one.

`cargo test --locked -p forl-flowsheet --test crude_vacuum -- --nocapture` prints every number, and `scripts/e2e/rc_33_crude_vacuum.sh OUT` runs both calculations.

### Two residues in a pilot coker, foretold with their sulfur

A coker is the next unit behind the vacuum residue. RC-33.55 held its two published laws against runs that their authors never saw. A
[patent of Sinopec](https://patents.google.com/patent/US6673234B2/en) coked two vacuum residues in a pilot plant with 50 kg per drum, at 500 °C and 0.17 MPa, and prints every yield and the sulfur
of every product but the gas. The laws are those of the [University of Tulsa](https://www.osti.gov/servlets/purl/807578). The rule was written before any table of the patent was opened, and
the forecast was posted before the yields were. Only the sulfur of the coke had been seen before.

| | Residue A, foretold | Measured | Residue B, foretold | Measured | Allowed (root mean square) |
|---|---|---|---|---|---|
| Coke, wt% of the feed | 26.1 | 29.0 | 25.6 | 29.2 | 3 for the three yields |
| Liquid | 64.7 | 62.5 | 65.2 | 61.6 | |
| Gas | 9.2 | 8.5 | 9.2 | 9.2 | |
| Sulfur of the coke, wt% | 5.4 | 6.1 | 4.1 | 4.1 | 15 in 100 of it, not blind |
| Share of the feed's sulfur in the liquids, in 100 | 51.7 | 32.3 | 51.7 | 32.7 | 5 |
| Share in the coke | 32.9 | 41.1 | 32.9 | 37.4 | |
| Share in the gas, measured by difference | 15.4 | 26.6 | 15.4 | 29.9 | |

- **The yields hold: 2.5 wt% of the feed.** Gary and Handwerk's rule misses by 3.8. The law gives too little coke and too much liquid, both times. The pilot plant recycled a tenth of its feed, the law has
  no term for recycle, and the report itself saw more coke and less liquid with it (p. 60).
  Its gasoline is 1.7 and 3.1 wt% too high. That was not judged, because the two sources may cut it at different temperatures.
- **They stay at level 2 all the same.** The authors set their factors with three refineries. The one with the nearest carbon residue, simply copied, misses these six numbers by 1.8. Level 3 is for models that beat
  such a copy. The bead's rule had named only Gary and Handwerk, and the gap was seen after the answers.
- **The split of the sulfur fails.** It misses the liquids' share by 19 in 100 of the feed's sulfur. The report has lines for two residues that behave very differently and says how hard it is to find one law for every kind (p. 110). The
  average of the two was a guess, and even the nearer one gives the liquids 43. "Every product holds as much sulfur as the feed" would be worse: 32.
- **The coke's sulfur came out well by luck.** It is 8 in 100 off, but its share is too small and so is the coke, and the two cancel.
- **The report mislabels a letter.** Under its table for the sulfur (p. 111) it calls the third variable the feed's sulfur in wt%. With that the liquid would hold more sulfur than the feed. As the space velocity, which stands
  in the same place in its table for the yields, all shares are possible and lie where its charts draw them. A test shows both.
- **What the coker behind Leona's residue takes from here.** The yields, with an error of about 3 wt% of the feed. The sulfur comes from the next section. The range that stood here, from the report's two feeds and these two runs, did not
  hold, and the library no longer has the lines of 2002. `tests/coker_law` keeps them for the tests that say by how much they fail.
- **What the runs are not.** They stand in the patent as the worse way of working, two runs of one pilot plant. Whether its pressure is counted from vacuum is not said. Read that way, the yields would miss by 4.9.

`cargo test --locked -p forl-flowsheet --test coker_runs -- --nocapture` prints every number, and `scripts/e2e/rc_33_coker_runs.sh OUT` runs both calculations.

### Eight residues in one pilot coker, and no law for their sulfur

Two residues do not make a law, so RC-33.56 looked for more. The [final report](https://www.osti.gov/servlets/purl/889503) of the same project at the University of Tulsa shows as charts where eight residues left their sulfur in
its pilot coker, over 92 runs, and what the gas and the coke were made of. The charts are drawings, so `scripts/plant/read_coker_charts.py` takes the place of every mark from the file itself. The forecast was posted before they
were read: a straight line in the feed's carbon residue, through the two residues that the law of 2002 knows.

| Residue | Carbon residue, wt% | Sulfur in coke / liquid / gas, foretold, in 100 | Measured | Hydrogen per carbon in the coke, atoms | Hydrogen sulfide in the gas, mol% |
|---|---|---|---|---|---|
| Chevron | 20.25 | 33 / 52 / 15 | 15 / 45 / 40 | 0.47 | 8 |
| Citgo | 25.74 | 36 / 43 / 21 | 33 / 32 / 35 | 0.43 | 13 |
| Petrobras | 21.77 | 34 / 49 / 17 | 22 / 43 / 37 | 0.43 | 2 |
| Suncor | 21.15 | 34 / 50 / 16 | 24 / 45 / 31 | 0.43 | 18 |
| Marathon, known to the law | 16.25 | 31 / 58 / 11 | 33 / 40 / 25 | 0.44 | 5 |
| Equilon, known to the law | 29.4 | 38 / 37 / 25 | 49 / 28 / 23 | 0.47 | 14 |
| Cerro Negro | not printed | not foretold | 30 / 40 / 30 | 0.41 | 12 |
| Heavy Canadian | not printed | not foretold | 40 / 36 / 24 | 0.40 | 7 |
| **Average, and its scatter** | | | **31 / 39 / 31**, 10 / 6 / 6 | 0.435 | 10 |

- **The forecast fails: it misses by 13.7 in 100 of the sulfur where 5 were allowed.** The law of 2002 as it stood in FORL misses the six new residues by 12.2. Carbon residue does not order them. Chevron and Suncor
  lie close together in it and in what was foretold, and one leaves 15 in the coke and the other 24.
- **The lines of 2002 miss their own two residues too, by 11.** They come from the project's micro-coker. There the sulfur of the liquid was not measured but counted as what coke and gas did not hold (2002 report, p. 110),
  so sulfur that got lost counts as liquid. In the pilot plant every product was weighed and analyzed. That is a likely reason why the lines give the liquids too much, and no proof.
- **What a unit gets now is the average with its scatter:** 31 / 39 / 31 in 100, give or take 10 / 6 / 6. `forl_flowsheet::coker` holds it. An average of seven misses the eighth by 8.5. The two residues of the Chinese patent above are
  not in it. It misses them by 6.4, which is no blind test: their results were known here before. The range that RC-33.55 gave for the gas, 10 to 30, was too low: four of the six new residues lie above it.
- **Three numbers in the coke's card had no source and are replaced.** Hydrogen per carbon was 0.55, which none of the eight cokes reaches: they average 0.435. The share of the sulfur was 0.45, which only one of the eight exceeds: they average 0.307. For nitrogen the card said
  0.60. The report's own analyses put 108 in 100 of the feed's nitrogen into the coke, which cannot be: two laboratories differ by a factor of two on what the feeds hold. A [needle coke patent](https://patents.google.com/patent/US5286371A/en) prints feeds and cokes of six runs, and the
  card has their average, 0.342. They run from 0.01 to 0.60, so this number is weak, and the older one is not refuted. The patent's cokes have 0.41 to 0.48 hydrogen per carbon, which supports the first number.
- **The gas is not the one of a batch coker.** Foretold were 48 mol% of methane and 14 of ethane. Measured are 34 and 7. Only the hydrogen holds, 11 and 13. Of the six residues whose sulfur is printed, the one with most has most hydrogen sulfide in
  its gas and the one with least has least.
- **What this is not.** The shares are of the sulfur that was found, not of what was fed, and the gas counts what the plant's water held. The runs had two temperatures and two pressures, and an average over them is no value at one of
  them. It is one pilot plant.

`cargo test --locked -p forl-flowsheet --test coker_residues -- --nocapture` prints every number, and `scripts/e2e/rc_33_coker_residues.sh OUT` runs both calculations.

### A coker behind Leona's vacuum residue, and the hydrogen in its liquids

The refinery's heaviest product was a residue that no unit took. Since RC-33.57 a delayed coker takes it. Its furnace and its drums run like those of refinery 1 in the [Tulsa report of 2002](https://www.osti.gov/servlets/purl/807578), at
925 °F and 20 psig. `forl_flowsheet::coker` divides the feed element by element:

- **Coke** gets the weight that the law of 2002 gives, the parts of sulfur and nitrogen and the proportion of hydrogen to carbon of the last section, and all nickel and vanadium.
- **Gas** gets its weight by the same law, the average composition of those eight residues, and its part of the sulfur as hydrogen sulfide.
- **Naphtha and gas oil** get what is left. So nothing is lost, and how much hydrogen they hold follows from everything else.

That last point can be tested. Two charts of the [final report](https://www.osti.gov/servlets/purl/889503) show how heavy and how dense five cuts of Chevron's liquids were. A law of the
[National Bureau of Standards](https://nvlpubs.nist.gov/nistpubs/Legacy/MP/nbsmiscellaneouspub97.pdf) of 1929 gives an oil's hydrogen from its density. The forecast was posted before the two charts were read.

| Feed | Hydrogen in all liquids by the unit, wt% | By their densities | Difference |
|---|---|---|---|
| Chevron, foretold | 11.59 | 12.45 | −0.85 |
| Chinese patent, residue A | 12.79 | 12.96 | −0.17 |
| Chinese patent, residue B | 12.41 | 12.79 | −0.38 |
| Chinese patent, oil A | 11.54 | 12.93 | −1.39 |
| Chinese patent, oil B | 12.64 | 12.72 | −0.08 |

- **The forecast fails.** The unit leaves Chevron's liquids 0.85 wt% too little hydrogen where 0.5 was allowed. The four runs of the patent, whose numbers were known before, miss by 0.73 as a root mean square. All five are too low.
- **A simple copy does better.** In the patent's runs the liquids hold 1.22 times the hydrogen of the feed. For Chevron that misses by 0.21. It closes no books: what it adds to the liquids is missing in coke or gas.
  The feed's own content as a guess misses by 2.42.
- **Why it is too low is not known.** The analysis of Chevron's residue adds up to 97.9 and may miss hydrogen. The average gas holds 17 to 18 wt% of hydrogen, which is much. And the law of 1929 was set on oils that had not been cracked.
  Nothing here tells the three apart.

What the coker makes of Leona's vacuum residue:

| Product | t/h | Hydrogen, wt% | Sulfur, wt% | Nitrogen, wt% |
|---|---|---|---|---|
| Coke | 54.1 | 3.4 | 3.09 | 1.07 |
| Gas | 17.4 | 18.1 | 9.58 | 0.00 |
| Naphtha | 29.0 | 14.4 | 0.24 | 0.13 |
| Gas oil | 94.9 | 11.9 | 2.15 | 1.14 |

- **Level 1.** The books close: every atom of the seven elements, to the count, and the heat to 0 J. A second calculation in Python agrees within 0.001 on 92 numbers. Nobody coked this residue.
- **The coke is a fuel, not an anode.** It holds 3.1 wt% of sulfur, 1,478 ppm of vanadium and 411 of nickel. All metals go into it. The assay gives them, and the coke's weight comes from the law.
- **The sulfur has the scatter of the last section.** The coke may hold 10 in 100 of the feed's sulfur more or less, the liquids and the gas 6.
- **Two liquids.** The report's law splits them into naphtha and gas oil. Their densities are the averages of the patent's four runs, and each gets the hydrogen that an oil of that density holds. Then both are moved alike, by 0.51 wt% down, until all of it is
  given out. The naphtha holds 0.111 times the sulfur content of the oil behind it, as in those runs. Nitrogen is divided like sulfur, because its split was measured nowhere.
- **The heat is one small number.** The unit takes up 3.6 MW between the cold residue and the cooled products. Furnace, drums and coolers are not apart. It is a small difference between large heats of combustion, and nothing has held it against a plant.
- **What is not there:** the drums' clock (`CokerDrumBank` in `forl-unitops` has one), steam in the coil, quench and cutting water, recycle, the fractionator, and any unit for the coker's gas, naphtha and gas oil. They leave the site as they are.

`cargo test --locked -p forl-flowsheet --test coker_unit -- --nocapture` prints every number, and `scripts/e2e/rc_33_coker_unit.sh OUT` runs both calculations.

### The cracker over 35 dated runs of one plant

The refinery in Burgas has printed 35 runs of its cracker, from April 2022 to August 2023 (RC-33.21). Each has the air, both temperatures of the regenerator, the
coke with its hydrogen, and all products. The rule was written before anything was calculated: each run in turn sets the activity and the extra coke, and the
model foretells the other 34 from the feed's rate and temperature, the riser's outlet and the steam. A plain copy of the run that set them is the rival.

| Root mean square miss over all 1,190 pairs | Model | Copy |
|---|---|---|
| Conversion, wt% | 5.5 | 2.7 |
| Gasoline, wt% | 9.7 | 1.9 |
| Gas, wt% | 9.6 | 1.6 |
| Coke, wt% | 0.16 | 0.29 |
| Temperature of the regenerator's bed, K | 271 | 13 |

- **The riser does not follow the plant.** By the rule it would have to beat the copy in conversion, gasoline and coke. It does so in coke only. Pairs with the same
  catalyst, the run just before as the one that sets it, and the coke's hydrogen of the day change nothing in this.
- **The feed's quality does not mend it.** The feed holds 14 to 46% of gas oil from the hydrocracker, which cracks less. With the activity scaled by the authors'
  own laboratory law for that, conversion is missed by 4.9.
- **The regenerator's heat does close.** Given the plant's coke, hydrogen, air and catalyst to oil, it finds the bed of every run within 5 K, 2.7 K typically, where
  the rule allowed 12. With no heat loss at all the miss is 1.1 K, with 5 MW 8.2 K, so the assumed 1.5 MW decides nothing. In all 35 runs the air leaves 1.6 to 4.9% oxygen
  in the dry flue gas after burning all coke. This is the first plant here that is known to burn its coke fully.
- **The plant's riser takes up twice the heat that the published law gives.** This was seen after the verdict. The heats of the four-lump law take 246 kJ for each kilogram of
  oil in the model, and 289 to 302 with the plant's own yields. The plant's balance says 531, and FORL's needs 514 to agree with the catalyst that the plant circulates. So the
  model asks for 2 to 3 kg of catalyst per kilogram of oil where the plant uses 7 to 10, and the bed runs away.
- **Whether that heat is chemistry is open.** In September 2018, before the rebuild, the plant printed 309 and the published heats fit. Since then the figure has moved between
  451 and 607 from month to month. The papers name no cooler, quench or recycle, but a sink of heat that they leave out would look just like this.
  RC-33.60 took it up again without riser and catalyst ("A cracker behind Leona's vacuum gas oils", below).
- **What this cannot show.** No cracker weighs its coke. This plant works out coke, catalyst to oil and the heat of cracking from its air and flue gas, so part 2 says that two
  heat balances agree. The paper prints no temperature for air and steam; they are the second plant's.
  One search found no measured heat loss of a regenerator.
- **The same cracker in September 2018, before its rebuild, and in September 2022** (another paper) is missed in the same way: conversion by 7.3 and 3.8 (copy 2.2 and 2.2), gasoline by
  3.9 and 9.0 (copy 2.8 and 1.3).

**Setting the heat and the gas on a run as well does not make it follow the plant** (RC-33.22). Four factors describe any run: activity, gas, coke, and one on all heats of
cracking. The other 34 were then foretold, with the authors' laboratory law for the feed. There are two rivals this time, because the model knows how much hydrocracked oil
is in the feed: the plain copy, and a copy whose products are scaled by the same law.

| Root mean square miss over the same 1,190 pairs | Model | Copy | Copy that knows the feed |
|---|---|---|---|
| Conversion, wt% | 4.9 | 2.7 | **2.2** |
| Gasoline, wt% | 2.7 | 1.9 | **1.8** |
| Gas, wt% | 2.6 | 1.6 | **1.3** |
| Coke, wt% | **0.18** | 0.29 | 0.39 |
| Temperature of the bed, K | 23 | **13** | **13** |

- **The rule asked for conversion, gasoline, coke and the bed, all four. It gets coke.** Not one of the 35 setting runs beats both rivals in any of the other three.
- **What is right in it**, seen afterwards: its coke goes up and down with the plant's (correlation 0.79). The laboratory law does so for conversion (0.73).
- **What is wrong in it**: the riser's outlet. Ten kelvin more give 6 wt% more conversion in the model, because the heat balance then asks for 2.8 kg more catalyst per
  kilogram of oil. The plant's authors find 1.2 wt% in their own runs at a fixed ratio, and the ratio that the plant prints does not follow the outlet.
- **So a refinery that needs this cracker should take** the last day's yields, scaled by the laboratory law, and only the coke from FORL's riser.

`cargo test --locked -p forl-unitops --test plant_cracker_runs -- --nocapture` runs FORL's card on every pair, and `scripts/e2e/rc_33_cracker_runs.sh OUT` compares it with a
second calculation in Python, which prints all variants. `plant_cracker_follows` and `rc_33_cracker_follows.sh` do the same for the four factors.

### The catalyst of a second refinery's cracker, foretold from its coke

In Burgas the plant works out its catalyst from its own heat balance, so agreeing with it proves little. The refinery of San Martino di Trecate prints a [flow sheet](https://va.mite.gov.it/File/Documento/58677)
of its cracker (page 34) with the coke, both temperatures, the catalyst and the steam that the flue gas raises. RC-33.40 opened coke and temperatures first, posted a forecast
for catalyst and steam, and then read them. Hydrogen in the coke and oxygen in the flue gas are Burgas's medians. Nothing is fitted to Trecate. The rule allowed 10% for each.

| | Forecast | Printed | Miss |
|---|---|---|---|
| Catalyst, t/min | 28.6 | 22 | **+30%, fails** |
| Steam, t/h | 50.0 | 70 | **−29%, fails** |
| Rival: as much coke on the catalyst as in Burgas | 35.3 | 22 | +60% |
| Rival: the same, scaled by the difference between bed and riser | 29.6 | 22 | +35% |
| Wet flue gas, 1,000 Nm³/h, not judged | 146 | 144 | +1% |

- **The assumption failed, and probably not the heat balance.** The rule took all carbon as burned in the bed, because the sheet names a promoter for that. Too much heat for the
  catalyst and too little for the steam is what one gets if carbon monoxide leaves the bed and burns in the boiler. The sheet calls it a CO boiler. This was seen after the answers were known.
- **One more number does not mend it.** With 0.68 mol of monoxide for each mol of dioxide the catalyst is right, and the steam comes out 27% too high.
- **The sheet does not close either.** Bed and boiler together leave 8.5% of the coke's heat without a place. The sheet does not say how it was made. Its numbers are round and nothing calls them measured,
  so they could not have raised a level.
- **What the cracker's card needs for a refinery like this one** is the share of monoxide in the gas that leaves the bed. The card takes it as an input (`RegeneratorMode::PartialBurn`) and cannot foretell it.
- **Two gas tables.** The forecast was calculated with NASA's gas records, and FORL has FrankenSim's. This was said when the forecast was posted. The two are at most 0.017% apart.

`steam_j_kg` in `forl-thermo-bridge` is new with this. It gives the enthalpy of superheated steam from FrankenSim's IAPWS-IF97.
`cargo test --locked -p forl-unitops --test plant_cracker_catalyst -- --nocapture` runs FORL's card, and `scripts/e2e/rc_33_cracker_catalyst.sh OUT` compares it with the posted forecast.

### Where a cracker leaves its sulfur, nitrogen and hydrogen

FORL's cracker card takes the coke's share of the sulfur and of the nitrogen as inputs, and nobody had said what they are. RC-33.58 collected what is measured in public. The laws were set on one industrial cracker (Pashikanti 2011,
PDF pages 206 to 208) and on fourteen feeds in a small laboratory bed ([NIPER-658](https://www.osti.gov/servlets/purl/10133290), Table IV). The rule stood on the bead before the feeds of the other sources were opened, and the forecast
before their answers were read. The table's second column was posted then.

| | Foretold | Measured | Off by | Allowed | |
|---|---|---|---|---|---|
| Sulfur of [Gulf's raw gas oil](https://patents.google.com/patent/US3997430A/en): hydrogen sulfide, gasoline, cycle oils, coke, in 100 | 42.25 / 4.61 / 49.88 / 3.25 | 45 / 4 / 46 / 5 | 2.55 | 8 | **holds** |
| Hydrogen in all liquids together, three feeds of NIPER-658, wt% | 11.99, 11.49, 11.30 | 12.43, 11.33, 11.65 | 0.33 | 0.4 | **holds** |
| Conversion of five hydrotreated feeds against the raw one, [Petro-Canada](https://patents.google.com/patent/US7591939B2/en), wt% | +0.6, +0.6, +0.6, −1.7, +0.1 | +8.3, +8.0, +9.6, +4.1, +7.8 | 7.59 | 3 | **fails** |
| Sulfur in Petro-Canada's light and heavy cycle oil, in 100 of the feed's content | 162 and 350 | 306 and 195 | −47% and +79% | 30% | **fails** |
| Sulfur in its gasoline, in 100 of the feed's | 4.6 | 9.7 | −52% | 30% | **fails** |

- **What the library has.** `forl_flowsheet::cracker::SULFUR` holds four such shares. The coke's 3.25 is no longer among them: it failed against commercial chimneys, as the next section says. `cracker::divide` gives gas and coke what was measured and the liquids what is left of every element. The gas is the plant's own, dry gas and LPG
  together, with 16.6 wt% of hydrogen, and the coke holds 6.1 wt%, the median of the 35 runs in Burgas.
- **The share that goes with the coke is small where it was measured, and larger where it is only told.** The fourteen feeds put 1.0 to 8.9 in 100 of their sulfur there, 3.25 on average, and Gulf's oil 5. Trade articles give no measurement
  and say [10 to 20](https://www.digitalrefining.com/article/1001464/sox-and-nox-emission-abatement-in-the-fcc) and [5 to 30](https://www.digitalrefining.com/article/1000803/control-of-air-emissions-from-fccu-regenerator-flue-gas) in 100. They were found after the judgment. **The 0.15 in FORL's older example and tests (and 0.12 to 0.20 in one) has no source beside it.** It fits such a rule of
  thumb and neither measurement. The next section holds all of them against real chimneys.
- **Nitrogen goes the other way.** The plant's liquids hold only 1.9 in 100 of the feed's nitrogen. In the laboratory they hold 11 to 30, and its gas held none worth counting. The rest is in the coke. The first of those articles says 40. The older 0.35 has no source beside it. It is near the article and far from both measurements.
- **The plant's sheet does not add up.** Its products hold 119.8 in 100 of the feed's sulfur, 65 of them as hydrogen sulfide. The rule had said what to do then: the coke gets the laboratory's average, and hydrogen sulfide what remains. So the
  library's 42 is not the plant's own number.
- **Not behind a hydrotreater.** Hydrogen takes the sulfur that cracks easily. Of what it leaves in Gulf's oil only 19 in 100 become hydrogen sulfide, and 69 stay in the cycle oils. The shares above are for raw gas oils.
- **Why the conversion law fails.** It knows a feed only by its density (Stratiev and others, [Catalysts 2024, 14, 616](https://doi.org/10.3390/catal14090616), equation 3). All of Petro-Canada's hydrotreated feeds are cut at 650 °F, while a quarter
  of the raw one boils below that. A law in the density alone cannot see this. It was noticed after the answers. The law is kept in the test, and no unit may use it.
- **What was no longer blind.** A sentence below Gulf's table gave away the coke's share before the forecast was posted. Without that share the other three are off by 2.77. NIPER's Table IV had been read before the rule, so it sets the laws and judges none.
- **Leona's 221 t/h of vacuum gas oil** bring 3.52 t/h of sulfur, almost three times the content of the plant's feed. The next section says where it goes.

`cargo test --locked -p forl-flowsheet --test cracker_products -- --nocapture` prints all of it, and `scripts/e2e/rc_33_cracker_products.sh OUT` compares 46 numbers with a second calculation in Python.

### What a cracker sends up its chimney, and how hot its regenerator gets

RC-33.59 held two things against commercial crackers: the coke's share of the sulfur, which RC-33.58 had from a laboratory, and the heat balance of the regenerator. The rule and the forecast carry time stamps of two
authorities (DigiCert and FreeTSA) from before the answers were read. The main source is [US 4,153,535](https://patents.google.com/patent/US4153535A/en), whose Table 3 prints six runs of commercial riser crackers with their feed, catalyst,
air and flue gas. [US 4,206,039](https://patents.google.com/patent/US4206039A/en) prints four of them again, with a catalyst rate that the first one leaves out. **Three of four forecasts fail.**

| | Foretold | Measured | Off by | Allowed | |
|---|---|---|---|---|---|
| Sulfur dioxide of the three runs without an added metal, ppm in dry gas | 741, 124, 414 | 580, 184, 795 | a factor of 1.59 | 1.5 | **fails** |
| Share of the feed's sulfur in the flue gas, base line of [Lake Charles](https://www.ogj.com/home/article/17241879/so-x-control-additive-reduces-emissions-saving-capital-investments), in 100 | 3.25 | 2.50 | a factor of 1.30 | 1.5 | holds |
| The same, base line of Alma | 3.25 | 6.67 | a factor of 2.05 | 1.5 | **fails** |
| Split of an older pilot plant (Healy and Hertwig, in [EPA's survey of 1974](https://nepis.epa.gov/Exe/ZyPDF.cgi/9101NISY.PDF?Dockey=9101NISY.PDF)): gas, liquids, coke, in 100 | 42 / 54 / 3 | 45 / 50 / 5 | 3.2 | 8 | **holds** |
| Dense bed of all six runs, °C | 737, 755, 646, 608, 753, 734 | 688, 707, 646, 618, 705, 718 | 34.9 K | 12 K | **fails** |

- **What the library has now.** The rule had said what to do: `cracker::SULFUR` gives the coke 4.34 in 100, the geometric mean of the patent's crackers (4.25), Lake Charles (2.50), Alma (6.67) and Gulf's riser (5). Hydrogen sulfide gets what
  remains, 41.16. These four scatter by a factor of 1.5, so the sulfur dioxide of a single plant may well be off by half. The number was made from these answers, and nothing blind stands behind it.
- **The 15 in 100 of FORL's older example is refuted for these crackers.** It is off by a factor of 3.7 on the three runs. A trade article says [5 to 30 in 100](https://www.digitalrefining.com/article/1000803/control-of-air-emissions-from-fccu-regenerator-flue-gas). Of
  the six measured shares here three lie below 5, and none lies above 7. The older example and its tests keep the number, because they check bookkeeping and not a plant.
- **A doubt about Lake Charles.** The article prints its formula in percent. Then the slurry's density changes the result by almost nothing, and nobody would fit such a term. If its authors meant fractions, the share is 4.26 and the average 4.96. The
  library follows the print, as the rule did.
- **Why three beds come out 48 K too hot is only partly known.** The gas analysis holds the heat of all carbon monoxide that burnt, also of what burnt above the bed. For runs 59 and 60 the patent prints how hot the gas enters the first cyclone: 77 and 24 K
  hotter than the bed. That was read after the judgment. Gas that leaves so hot lowers the calculated bed by 4 of the 48 K in run 59 and by 1 of the 15 in run 60. The rest has no measurement behind it. To fit, 24 to 28 MW would have to stay out of the three beds, and neither
  colder nor wetter air nor a loss of 5 MW through the walls comes near that. The other three runs are off by 0, 10 and 15 K.
- **The balance still knows more than a copy.** 698 °C for every bed, the median of Burgas, is off by 40.2 K. That is close, and not enough for a level.
- **What the added metals did.** Magnesium and zinc bring the share from 2.5 to 0.4 in 100, sodium from 4.8 to 0.9, platinum from 6.2 to 4.3. The two feeds of the last pair differ, with 0.81 and 1.14 wt% of sulfur.
- **Leona's 221 t/h of vacuum gas oil** bring 3.52 t/h of sulfur. By these shares 1.45 t/h leave as hydrogen sulfide and 0.15 go up the chimney, which makes 0.31 t/h of sulfur dioxide.

`forl_flowsheet::cracker::regenerator` is new with this: `burn` turns a coke and its air into flue gas, and `Regenerator::bed` finds the temperature at which the first law closes. NASA's record of sulfur dioxide now reaches 6000 K instead of 1000.
`cargo test --locked -p forl-flowsheet --test cracker_chimney -- --nocapture` prints all of it, and `scripts/e2e/rc_33_cracker_chimney.sh OUT` compares 90 numbers with a second calculation in Python.

### A cracker behind Leona's vacuum gas oils, whose coke follows from its own heat

The refinery's two vacuum gas oils, 221 t/h, were products that no unit took. Since RC-33.60 a catalytic cracker takes them. A cracker has no fuel but its own coke. That coke must warm and boil the oil, crack it and heat the air. So
`forl_flowsheet::cracker::heat` does not ask for the coke. It finds the one that closes the first law around riser and regenerator together. The catalyst goes round inside, so its amount and heat play no part.

That needs the heat that cracking takes. The network already gives every gas and every oil a heat of formation, so it should follow without a new number. RC-33.60 asked whether it does, on the 35 dated runs in Burgas and at the plant that
[Pashikanti 2011](https://vtechworks.lib.vt.edu/handle/10919/28720) followed. The rule carries time stamps of two authorities (DigiCert and FreeTSA) from before the first calculation. The figures of both plants were known by then, so none of this is a blind forecast.

| | FORL | Plant | Off by, in 100 | Allowed | A rival | |
|---|---|---|---|---|---|---|
| Heat of cracking from heats of formation, 35 runs, kJ/kg | 334 | 531 | 37.1 | 15 | 45.5, the published heats of four lumps | **fails** |
| Coke from heats of formation, 35 runs, wt% of the oil | 4.28 | 5.06 | 15.6 | 10 | 4.1, the median of the other runs | **fails** |
| Coke of each run, with one number set on the other 34 | | | 2.5 | 5 | 4.1, the same | **holds** |
| Coke of the second plant, with the number of the first, wt% | 5.43 | 5.80 | 6.3 | 10 | 13.4, the first plant's median | **holds** |

- **The one number.** A kilogram of gasoline or cycle oil holds 440 kJ more than the law of Channiwala and Parikh gives it. This is a fit, the median of what closes the 35 balances. Single runs ask for 316 to 512.
- **What it stands for is not shown.** It is 1 in 100 of an oil's heat of combustion, and the law's authors give 1.45 in 100 as its average error. In FORL's own records liquid aromatics from C6 to C10 hold 108 to 501 kJ/kg more than the law says,
  paraffins from C5 to C10 hold 164 to 203 less, and naphthenes from C6 to C10 hold 263 to 372 less. So an oil that loses naphthenes and gains aromatics would hold more heat, which would fit. A sink of heat that the plant's papers do not name would look the same.
- **It puts the coke right and not the plant's heat of cracking.** With it cracking takes 644 kJ/kg on average, more than the plant says in every one of the 35 runs, and off by 24 in 100. With the plant's own coke FORL's balance asks for 98 kJ/kg more than the plant
  prints. Two other heats of the same balance depend on whose constants one takes, and together by as much: warming and boiling the oil takes 822 kJ/kg by the Bureau's law of 1929 and 895 by the constants of FORL's older card, and burning the coke gives 1,959 here and 1,932 there. What the plant itself counts with is not known here.
- **It holds the errors of everything else.** With 1.5 MW lost it would be 410, with air 50 K hotter 491, with a gas of paraffins only 713 and of olefins only 232. The second plant's coke then stays between 5.33 and 5.55 wt%.
- **The plant's coke is not weighed.** The plant works it out from its air and flue gas, and FORL's balance heats that same air. With as much air as leaves 2.8% of oxygen instead, the miss is 2.8 in 100 and still below the copy's.
- **Single days are not foretold.** The second plant prints 4.8 to 6.3 wt% for six days and one sheet of flows. FORL gives one number for all, off by −14 to +13 in 100.
- **The gap that RC-33.21 found is not the catalyst's.** It appeared there in a balance over the riser, with the plant's calculated catalyst. It appears here again without any catalyst.

What the cracker makes of Leona's oils, at the medians of the 35 runs (preheat 314 °C, riser outlet 547 °C, flue gas 711 °C):

| | t/h | In 100 of the oil | Hydrogen, wt% | Sulfur, wt% |
|---|---|---|---|---|
| Gas with its hydrogen sulfide | 55.2 | 25.0 | 17.3 | 2.62 |
| Gasoline | 97.3 | 44.1 | 11.8 | 0.17 |
| Cycle oils and slurry | 56.5 | 25.6 | 8.5 | 3.11 |
| Coke, burnt in the unit | 11.7 | 5.3 | | |

- **Level 2.** Every atom of the seven elements closes to the count, and the heat of the whole site to 0 J. Without the fitted number the coke would be 4.25 in 100. Nobody cracked this oil.
- **The liquids hold too little hydrogen.** They have 2.6 wt% less than oils of their densities would. The gas holds 17.3 wt% of it, and the oils that came in 12.0. The unit gives Leona's oils the yields of another plant's oils, and nothing here says what their own would be.
- **The chimney** gives off 305 kg/h of sulfur dioxide and 39 t/h of carbon dioxide. The unit takes 166 t/h of air, which leaves 2.8% of oxygen as at the second plant, and 16 t/h of steam. 1.7 kg/h of nickel and vanadium stay on the catalyst.
- **The operating point was chosen after the rule**, which had named only the yields' medians. The oil's density, 0.927, follows from Leona's two cuts.
- **The second calculation misses its limit in two of 261 numbers.** The rule wanted NASA's records for every gas. So calculated, the flue gas and the air of Leona's cracker differ by 0.0125 and 0.0117 in 100 of the oil, where 0.01 was allowed. FORL has propane from GRI-Mech 3.0, 838 J/mol
  above NASA's at the riser's outlet. With that record in both, the two agree within 0.005. Which record is right is still open.
- **What is not there:** how much is converted and how that follows riser, catalyst and feed; the fractionator and the gas plant; a boiler, a catalyst cooler and a scrubber behind the regenerator; carbon monoxide; and any unit for what the cracker makes.

`cargo test --locked -p forl-flowsheet --test cracker_unit -- --nocapture` prints every number, and `scripts/e2e/rc_33_cracker_unit.sh OUT` runs both calculations.

### What warms the crude before its heater, foretold for two refineries

In a refinery the crude first takes heat from everything hot that leaves the towers, and only then comes to its heater. FORL's crude used to come there at 30 °C. RC-33.63 asked whether one number for all
exchangers can foretell how warm it gets. **It cannot, twice: level 1.**

**The law.** Wherever one hot stream meets the crude, there is one counterflow exchanger, and all of them have the same number of transfer units: conductance over the smaller heat capacity rate. Which
stream meets the crude where, and where the crude is split, is read from the plant. Rates and inlet temperatures are the plant's too.

| | First law | Second law |
|---|---|---|
| The number | 0.553 | 1.274 |
| Set on the crude's last temperature in | Gothenburg, 191 °C (Andersson 2025) | Suez, 253 °C (Abo-mousa and others 2023) |
| Foretold | Suez, before the heater: 165 °C | South Africa, before the first heater: 243 °C |
| Printed there | 253 °C | 224 °C (Mammen 2014, a design) |
| Miss, 15 K allowed | **88 K: fails** | **19 K: fails** |
| Rivals miss by | 62, 55 and 87 K | 29, 77, 23 and 19 K |
| Heat of each exchanger, 40 in 100 allowed | 38 (if all were equal, 45) | 44 (if all were equal, 63): **fails** |

The rivals are the other refinery's temperature, its distance to the hottest stream, and its share of the most heat that could pass if exchangers cost nothing. The fourth is the first law. Each forecast was
stamped by two outside authorities before its answer was read, the second one after the first had failed. The first law misses South Africa as well, by 19 K to the other side.

- **Why the first fails.** Nine of Suez's ten exchangers have more transfer units than Gothenburg's number. In Gothenburg temperatures were partly read with an infrared thermometer, and some contradict one another.
- **Why the second fails.** It follows the crude through eight exchangers within 8.5 K. The ninth is far smaller than the others: it passes 1.9 MW where the law gives it 12.6. One number for all cannot know that.
- **The South African thesis prints two temperatures** before that heater, 224 °C in its table and 244 °C in its text. The rule had named the table. Against the text the miss would have been 1 K.
- **One rival would have come near by luck.** With the hottest stream of the first train alone, "the same distance to the hottest stream" gives 220 °C under the first law. The rule's hottest stream stands behind the next column.
- **The paper on Suez contradicts itself.** It prints 0.942 kcal/(kg K) for the crude, and a heat for it that gives 0.652. What the hot streams lose gives 0.57 to 0.64. The second law uses that.

**In FORL's refinery** all the crude meets each hot stream once, the coldest first. No plant has this arrangement: it is FORL's own. The number is the second law's. In the first hour:

| | Hot stream | It cools, °C | The crude warms, °C | MW |
|---|---|---|---|---|
| 1 | Naphtha pumparound of the crude tower | 143.0 to 80.0 | 29.0 to 64.0 | 13.06 |
| 2 | Kerosene | 146.0 to 87.7 | 64.0 to 68.6 | 1.77 |
| 3 | Light vacuum gas oil | 177.2 to 101.9 | 68.6 to 83.3 | 5.74 |
| 4 | Kerosene pumparound | 185.7 to 120.7 | 83.3 to 106.8 | 9.47 |
| 5 | Light diesel | 238.9 to 144.1 | 106.8 to 111.2 | 1.81 |
| 6 | Diesel | 261.5 to 155.0 | 111.2 to 122.8 | 4.81 |
| 7 | Diesel pumparound | 274.4 to 229.4 | 122.8 to 137.5 | 6.28 |
| 8 | Heavy vacuum gas oil | 292.7 to 181.3 | 133.3 to 152.4 | 7.75 |
| 9 | Heavy pumparound of the vacuum tower | 292.7 to 200.1 | 152.4 to 189.4 | 15.72 |
| 10 | Gas oil | 310.0 to 223.3 | 189.4 to 192.5 | 1.33 |
| 11 | Vacuum residue | 379.3 to 253.7 | 192.5 to 234.3 | 18.85 |

The crude meets the first seven with water in it, and the others behind its desalter (below). The heater so gets it at 234 °C and gives it 74 MW. The crude tower's residue goes
hot to the vacuum tower's heater, which gives 19 MW. Until BD-112.1 no water came with the crude: the heater got it at 240 °C and gave it 70 MW.
The first crude tower (RC-33.5) has its desalter at 145 °C and feeds its heater at 221 °C.

- **How far off this may be:** the number missed the only other refinery that it was tried on by 19 K at this place.
- **Left out:** the size of an exchanger, pressure drop, dirt that grows over months, a drum for light gases between two exchangers, and crude that begins to boil in the
  last ones. The vacuum tower's light pumparound is a heat without a flow in FORL's model and warms nothing.
- **The refinery's books do not change** with the train. They take in every product at 38 °C. It works inside the two towers' heat.

**Its desalter** (BD-112.1) stands behind the seventh exchanger. Crude comes with salt, and a heater makes acid of it. So water is stirred into the crude, takes the salt, and settles in
a vessel between two grids.

| In the first hour | | Where it comes from |
|---|---|---|
| Sodium in the crude | 5.3 ppm in Leona, 25 in Merey | [Corpoven's assay](https://www.ogj.com/home/article/17241730/guide-to-world-crudes-assays-of-two-venezuelan-crudes-differ-significantly). All of it counts as sodium chloride |
| Salt that comes, kg/h | 8.6 | |
| Salt that stays in the crude, kg/h | 0.21 | A refinery in Southeast Asia has its desalter designed for 20 pounds in a thousand barrels, and keeps half a pound at most ([Mani 2025](https://www.digitalrefining.com/article/1003221/desalter-optimisation-strategies-part-2)) |
| The crude's own water, t/h | 3.5 | The same refinery: half a percent of the volume |
| Water put in at the tank and at the valve, t/h | 21.0 and 35.1 | The same: 3 and 5 percent |
| Water that stays in the crude, t/h | 1.4 | The same: 0.2 percent. It boils in the heater and comes into the tower as steam |
| The crude comes, and leaves, °C | 138 and 133 | Calculated. Gothenburg's desalter has 126, the one in Southeast Asia 138 to 145, the first crude tower's 145 |
| Heat that leaves with the brine, MW | 5.0 | Calculated. The brine warms the water at the valve first, from 15 to 89 °C, and goes at 89 |

- **What it costs.** The brine's heat and the steam have to come from somewhere: the crude heater gives 3.5 MW more than without a desalter.
- **What checks it.** The salt is counted to the nanomole, and as much leaves as came. Three programs without FORL's code calculate again: the train with its water (`preheat_train_reference.py`), the tower with the steam
  in its feed (`crude_refinery_reference.py`), and the brine's line at the border of the site (`site_balance_reference.py`).
- **A closed balance did not see the brine at first.** The coolers of the crude unit take what nobody else does, so the brine's heat went to the cooling tower, and the sum still closed to three parts in a hundred million.
  Now the brine has a line of its own, and two checks calculate it from the water's temperatures.
- **Left out:** salts of calcium and magnesium, which the assay does not print, water that oil dissolves, oil in the brine, the grids' current, the pumps for the water, caustic, and the acid that the rest of the salt makes.

`cargo test --locked -p forl-flowsheet --test crude_refinery water_takes -- --nocapture` prints the desalter's numbers, and `scripts/e2e/bd_112_1_desalter_preheat.sh OUT` runs every test of
it, of the dirt on exchangers and of the furnace behind them.

`cargo test --locked -p forl-flowsheet --test preheat_train -- --nocapture` prints every comparison, and `scripts/e2e/rc_33_preheat_train.sh OUT` adds the second calculation
(`scripts/plant/preheat_train_reference.py`) and plants faults that the checks must find.

### How wide a crude tower is, held against four that stand

A crude tower is the first thing one sees in a refinery, and FORL's had no size. RC-33.64 tried to get one from the vapor on its own trays with a published flooding law, and held it against towers whose
builders print throughput and width. **The law fails, and FORL's tower gets a copy of the others: level 1.**

**This was no blind forecast.** Summaries of web searches had shown nearly every width before the rule was written. Only what Whitegate's tower carried was still covered. The rule was stamped by two outside
authorities before anything was calculated, and says what was known.

**The law** is Fair's chart as Ujile and Iminabo print it: how fast vapor may rise through a tray before it carries the liquid along. The tower is as wide as its widest tray at 85 in 100 of that speed, with 24 or 30 inches
between trays, as an AIChE conference of 2016 teaches it. FORL's first crude tower (RC-33.5) lends its load, scaled by throughput. **The copy** takes only the crude that the other towers carry on a square metre.

| Tower | Crude | Its width | Law | Copy |
|---|---|---|---|---|
| Rijeka ([Sulzer 2020](https://sulzer.com/en/shared/news/200623-sulzer-gtc-helps-croatian-refinery-to-restore-its-cdu-operations)) | 600 t/h | 5.6 m inside | 6.92 m: **24 in 100 too wide, 15 allowed** | 5.82 m |
| Pengerang ([PETRONAS 2017](https://www.petronas.com/pic/news-resources/press-releases/petronas-installs-biggest-crude-distillation-column-pic)) | 300,000 barrels a day | 10 m | 11.65 m: **17 in 100 too wide, 15 allowed** | 9.52 m |
| Whitegate ([Kister and others 2016](https://www.digitalrefining.com/article/1001277/loss-into-gain-in-high-capacity-trays-part-1-excursion)) | 7,080 t a day | 4 m inside | floods at 5,660 t a day: **20 in 100 below, 15 allowed** | 4.04 m |
| Nigeria ([Nairametrics](https://nairametrics.com/?p=203307)) | 650,000 barrels a day | 13.752 m over all | 17.15 m: **wider than all that was shipped** | 14.24 m, outside the range of the three |

Over the first three the law misses by 21 in 100 and the copy by 4, each tower being copied from the other two.

- **The answer hangs on the tower that lends its load.** The rule named the first one, because its temperatures are a plant's. About half of its crude leaves as residue. Of Leona, the crude of FORL's refinery, two thirds
  do, so less vapor rises. With that load the same law misses the three by 8, 5 and 1 in 100, and Nigeria's would be 1.5 in 100 wider than what was shipped. With the load of the second tower it misses by 41, 33 and 38. All
  this was seen after the answers and changes no verdict. No other choice that the rule had left open does as much: the reserve against flooding, foaming, the surface tension or the share of a tray that the downcomers take.
- **Whether the law is at fault or the borrowed load stays open.** To tell needs a tower whose owner prints its width and how much of its crude boils off. Pengerang's crude is called medium to heavy, Whitegate's came from the North Sea,
  Rijeka's is not named.
- **FORL's crude tower** for 637.5 t/h and 42 trays is 5.92 m wide, has 0.61 m between trays and is 40.3 m high. The height is Rijeka's 44 m with six trays fewer. With its own load the law gives 5.81 m.
- **What this cannot do.** The copy knows a throughput and nothing else: a lighter crude, a lower pressure or other pumparounds change nothing in it. It refuses less than 295 t/h and more than 1,701, the range of the three.
- **The vacuum tower keeps no size.** No source was found that prints one together with what the tower takes in.

`cargo test --locked -p forl-flowsheet --test tower_width -- --nocapture` prints every comparison. `scripts/e2e/rc_33_tower_width.sh OUT` adds the second calculation (`scripts/plant/tower_width_reference.py`), which finds all
94 widths within a hundredth of a millimetre, and plants faults that the checks must find.

### What the heaters burn for each barrel, held against Detroit

Heaters are where a refinery burns most of its fuel, and FORL's gave heat without burning anything. RC-33.66 lets them burn, and asks whether FORL's refinery needs as much heat for a barrel as a real one.
**It does not. The forecast fails for the crude unit and for the reformer: level 1.**

**What was foretold.** Michigan publishes the stack tests of Marathon's refinery in Detroit. Each report prints how many barrels a day the unit ran, the oxygen and temperature in its stack, and the heat that
its fuel brought. The rule took the heat that FORL's tubes take for a barrel, Detroit's barrels, and the loss up the stack from Detroit's own oxygen and temperature. The fuel is the one that a laboratory
analyzed there in June 2022, and 2 in 100 of its heat go through the walls, which is assumed. The reports of June 2018 print no temperature for the reformer's stacks, so the mean of the same stacks' tests of 2015 and 2020 stands in. Rule and forecast were each stamped by two outside authorities before the printed heats were read.

| Test in Detroit | Barrels a day | Foretold | Printed | Miss |
|---|---|---|---|---|
| Crude and vacuum heaters, [August 2017](https://www.deq.state.mi.us/aps/downloads/SRN/A9831/A9831_TEST_20170822.pdf) | 150,091 | 525 | 196 | +168 in 100 |
| [June 2018](https://www.deq.state.mi.us/aps/downloads/SRN/A9831/A9831_TEST_20180606.pdf) | 145,300 | 506 | 297 | +70 |
| [January 2019](https://www.deq.state.mi.us/aps/downloads/SRN/A9831/A9831_TEST_20190109.pdf) | 129,857 | 452 | 280 | +61 |
| [June 2019](https://www.deq.state.mi.us/aps/downloads/SRN/A9831/A9831_TEST_20190611.pdf) | 150,227 | 523 | 305 | +71 |
| [August 2019](https://www.deq.state.mi.us/aps/downloads/SRN/A9831/A9831_TEST_20190815.pdf) | 150,000 | 522 | 297 | +76 |
| [October 2019](https://www.deq.state.mi.us/aps/downloads/SRN/A9831/A9831_TEST_20191031.pdf) | 145,000 | 507 | 294 | +72 |
| **All six** | | | | **94 in 100, 15 allowed: fails** |
| Reformer, [charge heater](https://www.deq.state.mi.us/aps/downloads/SRN/A9831/A9831_TEST_20150721.pdf) and [interheaters](https://www.deq.state.mi.us/aps/downloads/SRN/A9831/A9831_TEST_20150723.pdf), July 2015 | 17,999 and 19,929 | 46 + 100 | 121 + 101 | -34 |
| The same, [June](https://www.deq.state.mi.us/aps/downloads/SRN/A9831/A9831_TEST_20180626.pdf) [2018](https://www.deq.state.mi.us/aps/downloads/SRN/A9831/A9831_TEST_20180627.pdf) | 22,001 and 22,000 | 55 + 112 | 126 + 98 | -25 |
| **Both pairs** | | | | **30 in 100, 15 allowed: fails** |

Heats are in million Btu an hour, as the reports print them.

- **The crude unit takes too much.** FORL burns 84 thousand Btu for a barrel of crude, Detroit 31 to 52. FORL's crude comes to its heater at 240 °C. (Since it is washed it comes at 234 °C, and FORL burns 87: judged today, the crude unit would miss by 101 in 100 instead of 94.) How warm Detroit's comes is not printed, and neither is its crude. The
  preheat train is level 1, but three real trains bring theirs to 191, 224 and 253 °C (RC-33.63), so FORL's is no odd one out. Where the gap comes from is open, but a design house's crude unit burns more than either (below).
- **It is not alone with that.** Tosco's crude heater burned 80 and 87 thousand Btu a barrel in 1981, without a vacuum heater. Copied to Detroit it misses by 93.6 in 100, a hair less than FORL's 94.0. What the refinery of
  [Trecate](https://va.mite.gov.it/File/Documento/58680) declares for each tonne of crude misses by 151.
- **The reformer's first heater gives too little.** FORL now warms its feed with what leaves the last bed, up to 80 K below it. Eight tubular exchangers in
  [Reichstett](https://cordis.europa.eu/project/id/EE.-00143-84) came no closer. The first heater then burns 55 to 62 in 100 less than Detroit's. Behind an exchanger that comes within 48 K, as [one in Litvínov](https://assets.alfalaval.com/documents/pae4efa6b/alfa-laval-packinox-unipetrol-case-story-en.pdf)
  was made for, it would burn still less. Detroit's reports do not say what warms its feed. The three heaters between the beds, which hang on the reactions alone, are 1 in 100 below, 15 above and, in 2020, 6 above.
- **Copies beat FORL here.** Trecate declares 568 kWh for a tonne of its semi-regenerative reformer's feed and 646 for the cyclic one's. Copied to Detroit they miss by 13 and 7 in 100.
- **The forecast for the reformer was expected to fail.** The heats of August 2020 were known from RC-33.33, and the forecast said so. They are told and not judged: 27 in 100 too little.
- **No choice that the rule had left open closes a gap:** net instead of gross heat, walls that lose nothing or 4 in 100, colder air, the crude heater alone, the other exchanger, or the heat of FORL's first crude tower with
  its own plant's 221 °C.
- **One report contradicts itself.** In August 2017 the stack's own flow and oxygen ask for 324 million Btu an hour where 196 are printed. At the other five they ask for 2 in 100 less to 16.5 more than printed. Without
  that test the miss is 70 in 100, and with the heat that each stack's flow asks for it is 63.

**A third voice: a design house (RC-33.71).** One plant cannot say which of two stands alone. SINTEF and IEAGHG had Amec Foster Wheeler describe four reference refineries, and [the report](https://www.sintef.no/globalassets/project/recap/d2_bd0839a-pr-0000-re-001_revf02.pdf)
(PDF page 30) prints what each process unit burns for a tonne of its feed. The numbers come from that company's own database of past projects. **They are a designer's experience and no measurement, so no level rises by them.**
Rule and forecast were each stamped by two outside authorities before the cells were opened.

| Net heat of the fuel, Gcal for a tonne of feed | Design house | FORL | Copy of Detroit | Copy of Taranto |
|---|---|---|---|---|
| Crude unit | 0.128 | 0.104 | 0.056 | 0.083 |
| Vacuum unit | 0.059 | 0.042 | 0.023 | 0.034 |
| Reformer | 0.561 | 0.350 | 0.499 | 0.686 |
| Gas oil hydrotreater | 0.093 | 0.061 | 0.048 | 0.076 |
| Coker | 0.000, so left out | 0.155 | 0.180 | has none |
| Crude and vacuum units for a tonne of crude | 0.167 | 0.132 | 0.070 | 0.105 |
| **Root mean square of the misses, first four** | | **30.5 in 100, 25 allowed: fails** | 48.8 | 31.3 |

- **For crude it is Detroit that stands alone.** The design house's crude and vacuum units burn 1.26 times as much as FORL's and 2.4 times as much as Detroit's.
  So part of the 94 in 100 by which FORL missed Detroit may lie with Detroit's refinery or its reports. One more voice does not settle it, and FORL misses this one too.
- **The reformer burns too little by every voice that was found:** 0.350 where the design house has 0.561, Detroit 0.499, Taranto 0.686, and Trecate declares 0.49 and 0.56 for its two. That is the next thing to mend.
- **FORL is below the design house in all four units,** by 18.5, 28.7, 37.6 and 34.0 in 100. A design house counts all that stands at its unit's fence, for example a heater for a stripper or a stabilizer, and FORL had none of these then. RC-33.72 has given it one since, under the naphtha's stripper. The report says that its crude unit's numbers include the gas plant's, and
  that its crude and vacuum heaters burn fuel oil. For the other units it does not say what is counted.
- **Better than a copy, but only just.** FORL's miss is smaller than that of Taranto's fuel of 2005 by less than one in 100, and that is no margin to build on.
- **The coker could not be judged.** Its cell prints 0.000. The rule had said that a unit without a number is left out and not replaced, and it had expected the coker to be FORL's best.
- **A slip in the rule.** It said that Taranto's reformer took three times FORL's fuel. That came from dividing FORL's by the naphtha and the gas that comes back to it together. By the naphtha alone it is twice.
- **What stays covered, for later judges:** the report's steam, power, cooling water, yields, balances and emissions. None of these digits has been read. The report's drawings may not be reproduced, and none is.

`cargo test --locked -p forl-flowsheet --test heaters_design_house -- --nocapture` prints every number, and `scripts/e2e/rc_33_design_house.sh OUT` judges again from the printed lines, adds the second calculation
(`scripts/plant/design_house_reference.py`) and plants faults that the checks must find.

**In FORL's refinery from crude**, first hour, each heater with the mean of the tests of its kind of stack, and on Detroit's gas. Since RC-33.70 the same heaters burn the refinery's own gas, which changes little: 85.0 instead of 85.3 MW in the first. Since RC-33.89 the first heats steam too and burns 1.8 MW more, which are not in this table.

| Heater | Gives to the oil, MW | Burns, MW | Up the stack, MW |
|---|---|---|---|
| Crude tower's | 70.1 | 85.3 | 13.5 |
| Vacuum tower's | 18.5 | 22.5 | 3.6 |
| Reformer's first | 6.5 | 8.0 | 1.4 |
| Second | 6.4 | 8.4 | 1.9 |
| Third | 3.6 | 4.7 | 1.1 |
| Fourth | 2.4 | 3.1 | 0.7 |

Together they burn 132 MW and send up 24.6 t of carbon dioxide an hour. Between the reformer's last bed and its feed 27.9 MW pass: the outlet cools from 515 to 132 °C and the feed warms from 79 to 435 °C, with never less than
51 K between them. Without that exchanger the first heater would have to give 34.4 MW instead of 6.5.

- **How far off this may be:** the crude unit's fires by a factor of 1.6 to 2.7 too large, the first heater's by one of 2.2 to 2.7 too small, if Detroit is a fair measure. By the design house's numbers the crude unit's are 1.26 times too small, and all four of the reformer's together 1.6 times. A scene may show them, with their level.
- **Left out then:** the coker's and the hydrotreater's heaters and the refinery's own gas. RC-33.70 brought them ("The refinery burns its own gas"). Soot and the size of a heater are still not there.

`cargo test --locked -p forl-flowsheet --test heaters_per_barrel -- --nocapture` prints every comparison, and `scripts/e2e/rc_33_heaters.sh OUT` adds the second calculation (`scripts/plant/heaters_reference.py`) and plants
faults that the checks must find.

### A residue hydrocracker, foretold from the year before

FORL has no unit that cracks vacuum residue in hydrogen. Before building one, RC-33.23 asked whether a rate law foretells a real one. The refinery in Burgas prints 39 dated runs of 2022 and 28 of 2023 of
its hydrocracker, two ebullated beds in series (Georgiev et al., Applied Sciences 2023, 13, 3755, and Stratiev et al., Processes 2023, 11, 3174, supplements, both CC BY 4.0). The law takes each bed as a
stirred tank at its own temperature. Its three constants, and the three of a straight line in space velocity and temperature, were fitted to 2022 alone. The rule was
written before the calculation, but after the tables had been read.

| Conversion of the residue in 2023, wt% | Law | Straight line | Copy of the last run of 2022 |
|---|---|---|---|
| Typical miss over 28 runs | 4.7 | **3.8** | 13.0 |
| Mean at 405 °C, where the plant had 53.7 | **52.0** | 56.2 | 82.7 |

- **The law loses to the line over the year,** and is nearer when the beds go down by 25 K. The rule asked for both, so no unit is built from it.
- **The constants are hardly known.** The runs of 2022 fit nearly as well with an activation energy of 207 or of 1,005 kJ/mol (best 353), and with an order between 1.2 and 6.8 (best 2.3).
- **Both miss the spring of 2023.** From March to June the plant ran at 430 °C, as in the autumn before, and converted 3 to 8 wt% more than the law says and 1 to 7 more than the line. In 12 of the 23
  warm runs the oil stayed longer than in any run of 2022. The miss also goes with the recycle in the feed (correlation 0.60), which neither knows. These runs can't tell the two reasons apart.
- **A variant beats the line and still settles nothing:** at first order, with two constants, the law misses by 3.2, but it gives 57.5 at 405 °C. The rule names it as reported and not judged. Taking it
  now would be choosing by the answer.
- **Metals removal** is not foretold by this law at all: 19% typical miss, the line 10%.

`cargo test --locked -p forl-unitops --test plant_hydrocracker_runs -- --nocapture` fits both and prints each run. `scripts/e2e/rc_33_hydrocracker_runs.sh OUT` compares it with a second fit in Python, which
prints the variants, the products and the metals.

### A hydrocracker, a deasphalter and an extraction, told by their yields

The plan keeps eight kinds of unit at level 0 for now: a vector says how much of each product 100 kg of oil give. FORL had no such unit for oils. Three stand now (BD-119): a hydrocracker for gas oil, a unit that
takes the asphaltenes out of a vacuum residue, and one that takes the aromatic part out of a lubricating oil. They are not in FORL's refinery.

A printed vector never adds up to the last atom, and a network has to. So the atoms decide. The gases come first, as whole molecules. Hydrogen sulfide and ammonia follow from the sulfur and nitrogen that
leave the oil. What remains of carbon, sulfur, nitrogen and metals is shared among the oils in the proportions of the vector. Each oil then holds as much hydrogen as its gravity says, and a stream of hydrogen
gives what is missing. Nothing is a sink: each run says how far every product came out from its yield, and a card says how far that may be. Two thousand random vectors lost no atom. They closed 1,552 times and
were refused 448 times.

**The hydrocracker foretells its hydrogen.** Nobody told it how much the plant took.

| From 100 kg of gas oil | Foretold | The plant |
|---|---|---|
| Hydrogen taken up, kg | 2.17 | 2.33 |
| Ammonia, kg/h | 96.43 | 96.4 |

- **The miss is 6.9%.** The plant's own products weigh 2.24 kg more than its oil, which is 4.1% below its own hydrogen. So more than half of the miss is in the plant's numbers.
- **The choice that matters most was made elsewhere, and late.** The Bureau of Standards' law of 1929 says how much hydrogen an oil of a given gravity holds. It doesn't say whether that means the whole oil or what is
  left without its sulfur. The first reading misses this hydrogen by 19.2% and the second by 6.9%, and both were known before one was chosen. Twelve cuts of Leona and Merey crude decided, whose hydrogen was
  measured: there the law misses by 0.15 wt% without the sulfur and by 0.22 with it. The crudes and the coker of FORL's refinery still read it the first way.
- **47 GJ/h of heat leave the unit,** 47 kJ for each mole of hydrogen. No measured heat was held against that.
- **It is one day of one plant.** All yields are that day's, so they prove nothing. An oil whose gravity is more than 0.01 away is refused (106).

**The two others part an oil and change no molecule.** Their sulfur was measured on both sides, and the feed's decides between them.

| Run | Better oil, wt% | Its sulfur, wt% | Printed |
|---|---|---|---|
| Deasphalter, residue A | 89.0 | 4.06 | 3.36 |
| Deasphalter, residue B | 85.2 | 2.98 | 2.85 |
| Extraction, light fraction | 67.6 | 1.00 | 1.00 |
| Extraction, medium fraction | 61.8 | 1.12 | 1.10 |
| Extraction, heavy fraction | 51.7 | 1.26 | 1.20 |
| Extraction, residual oil | 65.7 | 1.49 | 1.35 |

- **Where a line is off, the print is.** In residue A's run both products together hold 17% less sulfur than the residue. FORL loses none, so both come out 21% higher. The four fractions that hydrogen had treated
  before are within 1.8%.
- **One run's split on another oil is the only forecast here.** Residue A's split puts the sulfur of B's oil 3.9% too high. The medium fraction's puts the light one's raffinate 11% too high, the heavy one's 4.8% and the
  residual oil's 13.7% too low. The heavier the oil, the more of its sulfur stays in the raffinate, and one split can't know that.
- **Where the metals go was not printed.** An oil that brings any is refused.

`cargo test --locked -p forl-archetype --test bd_119 -- --nocapture` prints every number of this section. `scripts/plant/hydrocracker_reference.py` works the hydrocracker out a second time, in moles.
`scripts/e2e/bd_119_l0_skeleton.sh` runs the tests that carry the bead's criteria.

### A visbreaker, and a comma in the wrong place

A visbreaker cracks a vacuum residue for a minute or two in a furnace coil. What is left flows more easily and needs less good oil to thin it. This one has the yields of a performance run in Cartagena's refinery
(BD-119). It runs on the same kernel as the hydrocracker above, but no hydrogen goes in, so the oils share what the residue and the gas leave them. It isn't in FORL's refinery.

**What can't leave gathers in the residue.** Metals and basic nitrogen don't boil. So the yields alone say how much of them a kilogram of what is left holds.

| In the residue that comes out | Foretold | Printed | Off |
|---|---|---|---|
| Vanadium, ppm | 348 | 340 | +2.1% |
| Nickel, ppm | 203 | 172 | +18% |
| Basic nitrogen, wt% | 0.290 | 0.292 | -0.8% |
| Sulfur, wt% | 1.965 | 1.97 | -0.2% |

- **The nickel can't be mended.** By the page's own numbers 15% of what came in is in no product.
- **The page has a misprint, and the balance finds it.** It gives the heavy gas oil 22,715 wt% of sulfur. A tenth of that closes the sulfur of all products within 0.2%. The printed number would make it 2.4 times what
  came in. FORL reads the tenth.
- **The oils hold 10.1 wt% of hydrogen, and others of their densities would hold 10.7.** The gas took the rest along. Nobody measured it.
- **The gas is borrowed.** The page gives only its amount, so it has the make-up of the gas of eight residues in a laboratory's coker.
- **It is one run.** The printed products weigh 101.6 kg from 100, and all are brought down alike. An oil whose density is more than 0.01 away is refused (106).

`cargo test --locked -p forl-archetype --test bd_119_visbreaker -- --nocapture` prints these numbers.

### An asphalt still that counts oxygen and not air

Roofing asphalt is made by blowing air through a hot residue. Oxygen takes hydrogen away as water, and what is left is harder. This unit has the numbers of a patent's laboratory stills (BD-119). It isn't in
FORL's refinery.

**Count the oxygen, and a run at 200 °C foretells one at 250 °C.** The patent prints how much air went in and how much oxygen the gas still held. So the oxygen that was used follows, and each run can be read
against it.

| Stirred still at 250 °C | 50 liters of air for a kilogram | 100 liters |
|---|---|---|
| Softens at, printed | 48.7 °C | 59.3 °C |
| By the run at 200 °C, for the same oxygen | 49.0 °C | 61.0 °C |
| By the run at 200 °C, for the same air | 44.4 °C | 49.6 °C |

- **A third still agrees.** A jet pump without its dip tube, run from 189 to 249 °C, comes within 1.8 °C at all four readings.
- **Two stills don't.** Without a stirrer the asphalt hardened by 44% of what its oxygen says, and in the jet pump with its dip tube by 75%. FORL has no law for that.
- **Oxygen is easily wasted.** The unstirred still used 11% of its air's oxygen, and the jet pump with its dip tube 94%.
- **The loss is too small.** The asphalt loses 0.29 kg of hydrogen from 100 kg. Stirred stills at the National Bureau of Standards lost 0.5 to 1 kg, because air carries oil off too. FORL leaves that out.
- **382 kJ of heat leave for each mole of oxygen,** by the heats of burning of an oil. No measured heat was held against that.
- **Two things are guessed.** The patent doesn't say what its asphalt is made of, so it is one from Tía Juana that softens at the same temperature. Its liters count as liters at 0 °C. At 25 °C there would be 8% less
  oxygen in every run alike.
- **More oxygen than the run at 200 °C used is refused** (106), and so is more than the air holds.

`cargo test --locked -p forl-archetype --test bd_119_blower -- --nocapture` prints these numbers.

### An isomerization unit that sits at equilibrium

Isomerization bends normal pentane and hexane into branched molecules, which burn without knocking. Sisak's refinery changed the outlet temperature of each of its two reactors in turn and printed five points for
each. A straight line through them is the whole unit (BD-119). It isn't in FORL's refinery.

**The first reactor makes as much isopentane as nature lets it.** NASA's data say how far the reaction can go, and nobody told FORL. At each point the reactor has come 96 to 97% of that way.

| First reactor's outlet, °C | 146.6 | 154.6 | 157.8 | 161.7 |
|---|---|---|---|---|
| Isopentane foretold from the point at 145.8 °C, % | 75.3 | 74.7 | 74.5 | 74.2 |
| Printed | 75.0 | 74.9 | 74.6 | 74.5 |

- **So warmth costs the first reactor isopentane, and helps the second.** The second ran below 101 °C, where the catalyst is slow. It had come 89 to 93% of the way, and more with each degree.
- **The heat fits.** A feed of pure normal pentane would warm the first reactor by 33 to 34 °C. The page has 25 to 29 °C, and the plant's feed held branched molecules already.
- **The licensor's own number is close:** 77.2% of isopentane at equilibrium at 150 °C. NASA's data give 78.1%.
- **The methylpentanes are missing.** The page doesn't part them from normal hexane, so FORL counts them as normal hexane.
- **The second reactor's page is odd.** Its outlet is colder than its inlet, though the reaction gives off heat. FORL uses only the outlet.
- **Outside of the temperatures that were tried, the unit is refused** (106).

`cargo test --locked -p forl-archetype --test bd_119_isomerization -- --nocapture` prints these numbers.

### An alkylation unit told by its atoms

An alkylation unit joins the cracker's propylene and butenes to isobutane, beside a strong acid, and makes a gasoline of branched paraffins. FORL's refinery has none. This one stands at level 0 (BD-119)
and runs on reactions where the units above run on yields: each olefin takes one isobutane. A little of the propylene takes two and leaves as propane. How much does, 4.8%, is the one number that was told.

It is held against the licensor's own balance, Phillips's, which a university lecture prints. That balance also says how much isobutane goes in and how much alkylate comes out.

| By weight | Foretold | Printed | Off |
|---|---|---|---|
| Isobutane used | 205.62 | 201.63 | +2.0% |
| Alkylate made | 394.71 | 390.17 | +1.2% |

- **A pilot plant agrees.** The unit makes 208 kg of alkylate from 100 kg of olefins and uses 108 kg of isobutane. Albright's runs with sulfuric acid gave about 201 to 220 and 101 to 120.
- **The printed alkylate holds as much hydrogen as an octane.** The printed weights leave it 15.89 wt%, and an octane has 15.88. Isooctane and 2-methylhexane stand for the whole mixture.
- **It is a balance on paper.** It shows that the chemistry is counted rightly. It doesn't show how a plant runs.
- **77.4 kJ of heat leave for each mole of olefin,** if everything is a gas. Real units work with liquids. No measured heat was held against that.
- **The printed feed falls short by a hair.** It holds 205.29 parts of isobutane, and the unit wants 205.62. Every such plant sends a large excess of isobutane round, so the unit has that loop as a stream.
  Without it the unit is refused (105), though a real one would go on and make a worse gasoline.
- **The plan's vector counts volumes.** One butylene and 1.2 isobutane give 1.511 alkylate, says the slide that it comes from, and names no basis. As weights a sixth of the feed would be gone. As volumes it
  closes within 2%, with wide guesses for the densities that aren't printed.
- **Left out:** the acid, the oil that it dissolves (0.1% of the feed), and every octane number.

`cargo test --locked -p forl-archetype --test bd_119_alkylation -- --nocapture` prints these numbers, and `scripts/plant/alkylation_reference.py` works them out again without FORL's code.

### A polymerization unit that nobody has verified

Before alkylation took over, refineries joined the cracker's propylene and butenes to each other over phosphoric acid. The plan has no number for such a unit, so this one (BD-119) is a guess and says so. It isn't in
FORL's refinery, and nothing of it can be turned.

- **How much it makes depends on one number only.** All polymer of an olefin weighs what the olefin weighed, however long the chains get. 89% reacts here. That is what a pilot plant converted of propylene, but to a
  heavier product than gasoline. Without alcohol in the feed it was 69%.
- **The same olefins give more than twice as much by alkylation:** 208 kg of gasoline from 100 kg, where polymerization gives 89. Isobutane makes the rest.
- **The heat is too small.** Only pairs form here: hexene and octene. In a chain of three, each propylene gives off 54.8 kJ for each mole, and in a pair 41.0.
- **The pilot's light polymer was a little heavier:** 8.45 carbons in a molecule, and 7.72 here.

`cargo test --locked -p forl-archetype --test bd_119_polymerization -- --nocapture` prints these numbers.

### From the crude blend to a unit's feed

Each unit above was tested with the feed that its plant had measured. A refinery twin must work that feed out from the crude. The refinery in Burgas ran eleven crudes and an imported residue within
76 days and measured the sulfur of its hydrotreater's gas oil on 24 of them, from 1.19 to 2.82 wt% (Stratiev et al., Resources 2024, 13, 86, CC BY 4.0). RC-33.24 blended the cuts of each day's crudes from
360 to 540 °C. The rule was written before a measured value was read. It allowed 0.157 wt%, which is what the hydrotreater could feel by the authors' own equation.

| Typical miss over 23 days, wt% sulfur | |
|---|---|
| Blended from each crude's laboratory cuts | 0.189 |
| Blended from each crude's own sulfur, spread as in a typical crude | 0.188 |
| Copy of the last measurement | 0.191 |
| Sulfur of the whole blend times the first day's ratio | **0.160** |

- **Neither way holds.** Both lose to the simple ratio and hardly beat the copy. Nothing in FORL calculates a real refinery's feed from its blend for that reason. The mixtures of "The same refinery on another crude" are no
  forecast of a plant: they add up two assays in the same way, and what this table says of a gas oil's sulfur holds for them too.
- **The forecast is too high,** by 0.12 wt% on average, by 0.2 to 0.3 on the first three measured days, and by 0.2 to 0.4 while the crude turned sour from day 48 to 57. The authors' own calculation from the
  same paper misses by 0.174.
- **Laboratory cuts gain nothing here** over the crude's total sulfur, 0.189 against 0.188. For single feeds the two differ by up to 0.8 wt%, but in the blend of the 24 days by 0.11 at most.
- **Variants that would have met the rule, and why they don't count.** Leaving out the imported residue gives 0.155, and the mean blend of the last five or seven days 0.151 and 0.154. They are three of
  seventeen, chosen after the result was known. The ratio gains from averaging too: 0.148 over two days. So the data give no sign that tanks between the units would make the blend win.
- **How the numbers were read.** The blend stands only in a drawing. The largest share of each feed agrees with the printed one within 0.06 points, and the crudes of each day add up to 100%. The measurements
  stand in another drawing without days. The authors' calculated value beside each one gives its day. `scripts/plant/read_blend.py` does both again.
- **A table that was no test.** The paper's supplement prints a straight-run gas oil for each day. Its saturates equal the blend of the authors' own table within 0.1 on 50 of 61 days. So it was calculated,
  not measured, though it doesn't say so, and it is not used.

`cargo test --locked -p forl-unitops --test plant_crude_blend -- --nocapture` prints all 24 days. `scripts/e2e/rc_33_crude_blend.sh OUT` compares them with a second calculation, which prints the variants.

### What a year's crude becomes, at a whole refinery

Every unit above was tested alone. Italy's environment ministry publishes the permit files of the country's refineries, and Taranto's draws the flow into and out of every unit in 2005
([annex A25](https://va.mite.gov.it/File/Documento/251737)). RC-33.27 asked how much of that crude FORL would have sent to each cut. The rule was written, and the forecast posted on the bead, before the diagram's
numbers were read: a script had masked every digit.

The forecast knows the year's crude and nothing else of the refinery. 70% was Italian and counts as Val d'Agri, because a pipeline from there ends at the refinery. The rest is split by the origins that
[another file](https://va.mite.gov.it/File/Documento/3946) prints. The cuts are those of Sarroch's towers, because Taranto prints none.

| wt% of the crude | Plant | Forecast | All 37 crudes alike | A third each |
|---|---|---|---|---|
| Gas and naphtha | 23.5 | 25.6 | 18.3 | 33.3 |
| Kerosene | 8.1 | 15.7 | 13.2 | 11.1 |
| Gas oil | 20.1 | 20.4 | 19.9 | 22.2 |
| Residue of the crude tower | 48.4 | 38.4 | 48.6 | 33.3 |
| Vacuum gas oil | 8.7 | 24.9 | 28.5 | 16.7 |
| Residue of the vacuum tower | 39.6 | 13.4 | 20.1 | 16.7 |
| **Root mean square miss, points** | | **13.6** | 11.7 | 12.4 |

- **It fails, and both rivals do better.** Level 2 allowed 5 points. Cuts 10 °C lower or higher and another mix of Soviet crudes give 13.1 to 14.1.
- **A hint at the cuts, but no proof.** The same refinery planned a new unit, and its designer prints his cuts and yields. There the two CPC blends measured for FORL come within 1.2 and 1.3 points over seven
  cuts, where all crudes alike miss by 7.9. Urals misses by 2.7, and all crudes alike by only 1.8. A designer's table is no measurement, and his Urals is lighter than FORL's.
- **The vacuum tower holds the largest misses.** The plant got a third of the vacuum gas oil that the forecast gives. No file says why. The diagram draws both towers as one block, and nobody prints how much
  the vacuum tower took in or where it cut.
- **Two inputs were weak.** The printed origins give Italy 7% where the refinery's account has 70%, so they describe other purchases. And one published assay of Val d'Agri stands for all Italian crude.
- **The other refineries.** At [Falconara](https://va.mite.gov.it/File/Documento/246737) in 2004 the crude tower left 44.3% as residue, worked out from the vacuum tower's electricity. All crudes alike gives 48.6. At [Rome](https://va.mite.gov.it/File/Documento/250637)
  it lay between 40.9 and 52.6%, too wide to test anything. At [Sarroch](https://va.mite.gov.it/File/Documento/259476) in 2003 it was 47.9%, and a line through the 37 crudes by density gives 44.4, but that answer was known beforehand.
- **What the diagram is.** A yearly account. The two towers close to the last digit, 4,838.4 kt in and out. Its second page, the plan at full capacity, has the same shares within 0.4 points, so it is the
  same year scaled up and no second test.

So a refinery's streams may not be computed from its crude alone. Give the towers the plant's own cut temperatures, or its measured streams.
`cargo test --locked -p forl-unitops --test plant_refinery_year -- --nocapture` prints every number. `scripts/e2e/rc_33_refinery_year.sh OUT` compares them with a second calculation.

### What a whole refinery burns, and what goes up its chimneys

Taranto's diagram also prints how much fuel oil, fuel gas and off-gas each unit burned in 2005. RC-33.28 asked whether FORL can turn those tonnes into heat, carbon dioxide and flue gas. The rule was written
first. The forecast was posted on the bead before the heating values ([form C](https://va.mite.gov.it/File/Documento/251733)), the year's heat ([annex B4](https://va.mite.gov.it/File/Documento/251741)) and the
chimneys ([annex B7](https://va.mite.gov.it/File/Documento/251742)) were read.

The forecast knows the tonnes and nothing else of the refinery's fuels. Its fuel oil and fuel gas are those that a laboratory analyzed at Tosco's refinery in 1981 (RC-33.26). The off-gas of the hydrogen units
follows from atoms: what went in as feed and steam and did not leave as hydrogen. The accountant takes official factors for the same tonnes, those of
[the European Union](https://www.legislation.gov.uk/eur/2012/601/annex/VI) and of
[method 19](https://www.ecfr.gov/current/title-40/part-60/appendix-Appendix%20A-7%20to%20Part%2060) of the US, and counts the off-gas as refinery gas, or leaves it out.

| | The refinery prints | Forecast | Miss | Accountant | Without the off-gas |
|---|---|---|---|---|---|
| Net heat of the fuel oil, kJ/kg | 41,303 | 41,244 | -0.1% | -2.2% | -2.2% |
| Net heat of the fuel gas, kJ/kg | 48,025 | 46,645 | -2.9% | +3.1% | +3.1% |
| Net heat of the off-gas, kJ/kg | 5,443 | 7,660 | +40.7% | +809% | |
| Heat from fuel, GWh | 3,851 | 3,898 | +1.2% | +60.9% | -5.2% |
| Carbon dioxide of chimney E1, kt | 369 | 353 | -4.4% | -6.7% | -6.7% |
| Carbon dioxide of chimney E2, kt | 658 | 586 | -10.8% | +33.6% | -47.1% |
| Dry flue gas of E1, 1,000 Nm3/h | 132 | 162 | +22.6% | +24.7% | +24.7% |
| Dry flue gas of E2, 1,000 Nm3/h | 200 | 226 | +13.1% | +139% | -6.4% |
| **Root mean square miss of the eight** | | | **17.6%** | 292% | |
| Of the seven without the off-gas's heat | | | 10.9% | 59.7% | 20.5% |

- **It fails.** 10% was allowed. It is nearer than both rivals, and that does not save it. No variant that the rule names would have passed either: they give 15.1 to 17.7%.
- **Only the two flue flows are certainly measured.** [Annex E.4](https://va.mite.gov.it/File/Documento/251747) says that the monitoring system measures them. It also says that carbon dioxide is calculated by a
  procedure of the refinery. The form names no origin for the heating values, and it is the form for full capacity. Both flows are among the three worst misses.
- **The off-gas cannot be as poor as printed, if the diagram is right.** With the diagram's feed, steam and hydrogen, atoms allow no less than 6,405 kJ/kg, whatever happened in the reactors. The form prints
  5,443. This takes the feeds as pentane and methane, and counts methane, both oxides of carbon, hydrogen and water vapor as the off-gas.
- **The carbon dioxide and the flow of E1 do not fit together either.** E1 burned fuel oil and fuel gas only. Its printed numbers make 16.3% of carbon dioxide in the dry gas at 3% oxygen. Tosco's fuel oil
  alone gives 13.9%, its fuel gas 11.5%. Which of the refinery's numbers is wrong is not known, and nothing was adjusted.
- **The law is not the likely cause.** At a stack in Detroit whose fuel was metered and analyzed, it misses the dry flow by 1 to 4% (RC-33.30, above).
- **The year's heat is no test of its own.** The printed heating values times the printed tonnes give it within 0.4%.
- **Sulfur, reported and not judged.** With Tosco's sulfur E1 would have sent out 1,129 t of sulfur dioxide, where 1,044 t were measured. The fuel's share on E2 comes to 185 t, where the refinery calculates 214.
- **The plan at full capacity** burns 1.1 times the tonnes of 2005, for all three fuels. It is no second test.

A year's heat and carbon dioxide may be shown with these misses beside them. The flue gas may not be computed from the tonnes alone.
`cargo test --locked -p forl-unitops --test plant_refinery_fires -- --nocapture` prints every number. `scripts/e2e/rc_33_refinery_fires.sh OUT` compares them with a second calculation.

### The same question at a second refinery

One refinery cannot tell whether the law or its form was wrong. The impact study of the refinery of San Martino di Trecate (June 2012) prints the fuels of three years
([project chapter](https://va.mite.gov.it/File/Documento/58680)), the heating values of gas and kerosene ([technical report](https://va.mite.gov.it/File/Documento/58677)) and the speed of the gas in every
chimney ([study of the air](https://va.mite.gov.it/File/Documento/58679)). RC-33.38 wrote its rule with every digit of the three documents masked. Two forecasts were posted on the bead, each before its answers
were opened.

The fuel oil and the gas are again Tosco's. Trecate prints a lower heating value for its gas, so the forecast thins Tosco's with 3.8% of nitrogen by weight until it fits. The coke is carbon with 7% of hydrogen, as on FORL's
cracker card.

| Root mean square miss, % | FORL | Official factors | Allowed | |
|---|---|---|---|---|
| Carbon dioxide of 2009, 2010 and 2011 | **1.25** | 2.73 | 5 | holds |
| Heat at full capacity, without the coke | **15.0** | 8.0 | 5 | fails |
| Gas in 13 groups of chimneys, m3/s | **60.5** | 61.8 | 10 | fails |
| Dry flue gas of each year, told in advance but not judged | 52.3 | | 10 | fails |
| Sulfur dioxide of each year, reported | 32.4 | | | |

- **The level stays at 1.** All three judged numbers had to hold for level 2.
- **Carbon dioxide holds.** It misses by -0.7, -2.0 and +0.2%. The refinery works its own number out from its fuels too, by the rules of the European emissions trading, so this compares two calculations and
  no measured gas. The choice of the gas matters more than the miss: Detroit's gas gives 3.2%, and 6.1% once it is thinned to Trecate's heating value.
- **The heat mostly tests the study against itself.** Tonnes and heating values of the gas are the refinery's own, and they give 15% less than its table of heats. That table lets the boilers and the gas
  turbine run at full power for all 8,760 hours, and gives three heaters more heat than their power allows in a year. The cracker's row holds the heat of its coke, and how the comparison leaves it out was written down before the
  numbers were opened. With the coke on both sides the miss is 6.7%, which fails too.
- **Five of the 13 groups lie within 2.4%:** two crude heaters, the reformer, the vacuum heater and the gasoline hydrotreater. For the three boilers the forecast is 13 to 14% too high. Five groups are
  off by 26 to 179%.
- **One speed cannot be right.** The bitumen heater's chimney has 36.9 m/s through 0.33 m2 at 578 K. That takes 17.7 MW, and the same study gives the heater 1.5.
- **The year's flue gas is twice what the fuels give at 3% of oxygen.** Two pollutants, each with its tonnes and its concentration, ask for the same volume within 0.01%. The study does not say at which
  oxygen its concentrations stand.

A year's carbon dioxide may be shown for a refinery whose fuels are known by tonnes and heating value. Heat and flue gas may be shown only with these misses beside them.
`cargo test --locked -p forl-unitops --test plant_second_fires -- --nocapture` prints every number. `scripts/e2e/rc_33_second_fires.sh OUT` checks the digests of both posts and compares with a second
calculation.

### A whole refinery as one network

`crates/forl-flowsheet/examples/whole_site.rs` joins every unit, header, mixer and pool that Taranto drew for its year 2005 ([block diagram](https://va.mite.gov.it/File/Documento/251737), page 8): 53 boxes and the
lines between them. It adds what 18 users took in power, steam, water and air, and 15 chimneys, flares and vents at their printed coordinates ([annex E.4](https://va.mite.gov.it/File/Documento/251747)). Nothing in
it is foretold, so it stands at level 1 (RC-33.29).

**The drawing does not close.** Its lines from outside bring 6,419 kt. Every printed number holds within its rounding, and lines without a number may carry anything. Even so 722 kt come from nowhere
and 749 kt vanish. `forl_opt::check` proves in exact fractions that the sum of the two, 1,471.8 kt, cannot be smaller. A script with another solver finds the same 674 misfits and ranges.

| Comes from nowhere | kt | Vanishes | kt |
|---|---|---|---|
| Heavy fuel oil, bunker, their mixers, or the gas oil and kerosene for the hydrotreaters: the numbers don't say where | 403.6 | Vacuum gas oil of the residue unit, which leads only to sold cracker feed and to the power plant's fuel oil | 274.2 |
| "Others" that are sold | 151.9 | Gasoline, LPG and light naphtha, at least 55 of it in the gasoline pool | up to 165.1 |
| Gas for the power plant | 83.8 | Gas oil pool | 164.1 to 164.3 |
| The refinery's own fuel oil | 71.1 | Low-sulfur fuel oil and thermal tar | 91.9 |
| Off-gas, acid gas, jet fuel | 12.2 | Fuel gas | 35.7 to 36.2 |
| | | Naphtha header, hydrogen, reformer and rounding | about 19 |

- **Most of it is probably lines that nobody drew.** Only 27 kt more vanish than appear, 0.4% of what came in. Nothing leads into "others", the power plant's gas or the refinery's own fuel oil at all. Which line is
  missing where is not known, so none was added. The gaps are streams of their own in the file, named as unexplained.
- **The drawing contradicts itself by one recycle.** It prints 222.1 kt of thermal tar, which is the cracker's recycle of 177.5 plus the 44.6 that go on. But the cracker balances only if the recycle comes on top: then the
  smallest misfit is 1,471.8 kt, and 1,642.7 otherwise. The first reading is used. Without its printed number the recycle comes out as 177.6 kt.
- **What the other numbers say about each printed one.** Leave out one of the 116 printed flows and ask the rest: 14 come back to within half a kiloton, 61 lie inside a wider range, 41 are contradicted. For 20 of these it is half
  a kiloton at most. The largest contradictions, 404 kt, are the high-sulfur fuel oil that is sold and the gas oil that is bought for hydrotreating.
- **What was not printed.** 7 lines follow from the others within half a kiloton. 20 have only a range, and some of those are wide: between 0 and 1,379 kt of cracked gas oil go to the second hydrotreater.
- **The drawing for full capacity** (page 10) has its gaps in the same boxes, 1,607 kt in all, plus 19 kt at the LPG unit and 8 at the sulfur units. It is the same year scaled up and no second test.
- **Acid gas** is probably counted as the sulfur in it. The drawing makes 79.9 kt of sulfur from 80.3 kt, and hydrogen sulfide is only 94% sulfur.
- **What the units use** adds up to the printed totals within 0.03%.

The chimneys have contradictions of their own. The [report on a new unit](https://va.mite.gov.it/File/Documento/3946) prints them too (pages 36 and 37):

| Chimney | Height, m | Width from annex E.4, m | Width in the report, m | Dry flue gas of 2005, Nm3/h | What its fuel gas would make | Speed at the outlet, m/s |
|---|---|---|---|---|---|---|
| E1, crude units and reformer | 100 | 3.83 | 4.22 | 131,795 | see above | 5.9 |
| E2, cracker, sulfur, hydrogen | 120 | 5.00 | 5.00 | 199,710 | see above | 5.4 |
| E4, hot oil | 54.7 | 1.59 | 1.51 | 9,252 | 22,100 | 2.5 |
| E7, isomerization | 20.1 | 0.37 | 0.38 | 2,427 | 1,180 | 12.6 |
| E8, residue unit | 95 or 94 | 1.60 | 2.30 | 19,653 | 37,000 | 5.4 |

- **The three small chimneys do not fit their fuel.** They burn gas only. With Tosco's fuel gas and 3% oxygen, the printed flows are 0.42, 2.05 and 0.53 of what the printed tonnes would make.
- **A table of the "mean year"** in that report is the year 2003, with two digits of E8 swapped (25,419 for 25,149).
- **The speeds** take the printed area and temperature, and the water in the flue gas from the fuels of RC-33.28: 12 to 14%.

`cargo test --locked -p forl-flowsheet --test whole_site -- --nocapture` prints every number. `scripts/e2e/rc_33_whole_site.sh OUT` writes the file twice, checks it without FORL and runs the second solver.

### One refinery out of twelve of them

`crates/forl-flowsheet/examples/published_refinery.rs` runs twelve of these units in one network: the catalytic reformer with the drum, the two
recontacting steps and the two product columns behind it, the steam reformer's tubes with the shift beds and the furnace behind them, the hydrotreater's bed, and the MDEA absorber
with its regenerator. The two reformers and the hydrotreater have the size, feed and settings of the plant they were tested against (the steam reformer with a tenth of the tubes).
The amine circuit has its plant's solvent and steam, three times over, but its gas comes from the hydrotreater: 4.6% hydrogen
sulfide at 52 bar, where the plant's three tests had 0.3 to 0.4% at 27 to 30 bar. No plant has checked it there. The reformer's
and the steam reformer's hydrogen feeds the hydrotreater, whose sulfide goes to the amine unit. Three recycles settle, and
every element and every joule is accounted for.

| | In the network | The unit's own plant | Is it a test? |
|---|---|---|---|
| Steam reformer, outlet | 824 °C | 800 °C | Yes. Nothing was fitted |
| Steam reformer, methane left in the dry gas | 6.6% | 10.3% | Yes. Nothing was fitted |
| Hydrotreater, sulfur left | 2,014 ppm | 1,868 ppm, worked out | No. The catalyst's activity was set on this run |
| Hydrotreater, warming of the bed | 18.7 K | 21.1 K | Hardly. The hydrogen taken up for each sulfur was picked by this warming: three moles is the whole number that comes closest, and four would give 25 K |

The gases and the products behind the reformer have tables of their own below. The reformer and the amine units are missing here because nothing tests them: the reformer's factors
were set on this same unit, and the amine circuit has no plant with this gas. The evidence for the levels is in the table above, and the network adds none.

- **It is the same model.** `crates/forl-flowsheet/tests/published_units.rs` solves each unit alone and gets what the network got.
- **It refuses.** A tenth more diesel or sulfur, twice the natural gas, a third of the solvent or a tenth of the naphtha stop the run with
  that unit's reason. No simpler model takes over.
- **What is invented.** The plants never stood on one site. The separators behind the hydrotreater and the steam reformer part liquid from gas perfectly. The purge (10%) and the
  temperatures of their coolers are assumed. No heat is recovered between units. What the compressors between the reformer's drums put in stands in one number with the heat taken out. The refinery from crude counts eight machines, twenty-two pumps and a cooling tower beside its network (RC-33.74, RC-33.75, RC-33.77, RC-33.78), this one none. The example lists these in its
  module `joints`. The furnaces of the other units are not in the network either. The state file burns fuel for the reformer's (RC-33.66).

#### The gases behind the reformer

Until RC-33.46 one perfect separator stood behind the reformer: everything up to butane left as gas, and the reformate held neither LPG nor hydrogen. Now the outlet of
FORL's reformer goes through the drum and the two recontacting steps of RC-33.45. Most of the drum's gas goes back to the reactors, the rest meets the liquid again at 26 and 57 bar, and the
gas of the last step goes to the pressure-swing unit. The plant's products do not go in, so this asks more than RC-33.45 did: do reactions and drums together make the plant's gases from its naphtha?

From the plant come the naphtha, the hydrogen that goes round, the temperatures and pressures of the drums (the author's simulator inputs), the reformer's three factors, and how many of the molecules with four and five carbon atoms are branched. Its printed recycle gas is used once, before anything is solved, to set the share of the drum's gas that goes back.
The rule stood on the bead before any drum was calculated with this reformer's outlet: each gas in six groups within 2.0 mol in 100, the liquid within 5%, and the perfect separator beaten in both gases. **All of it holds. It was no blind test,**
because the plant's analyses and the result of RC-33.45 were known, and for that reason no level rises.

| Share, mol% | Hydrogen | Methane | Ethane | Propane | Butanes | Pentane and heavier | Mol in the wrong place among 100 |
|---|---|---|---|---|---|---|---|
| Recycle gas, plant | 86.72 | 2.61 | 2.86 | 3.34 | 2.80 | 1.67 | |
| FORL | 87.98 | 2.39 | 2.64 | 3.59 | 1.89 | 1.51 | **1.50. Holds** |
| Perfect separator | 86.93 | 2.27 | 2.70 | 4.51 | 3.58 | 0 | 2.17 |
| Hydrogen-rich gas, plant | 94.06 | 2.40 | 1.78 | 1.10 | 0.50 | 0.16 | |
| FORL | 94.52 | 2.32 | 1.58 | 1.10 | 0.34 | 0.15 | **0.46. Holds** |
| Perfect separator | 86.93 | 2.27 | 2.70 | 4.51 | 3.58 | 0 | 7.42 |

The liquid is 165.6 t/h, where the plant's vapor, LPG and reformate add up to 163.5 (+1.3%).

- **The count of the last group decides the recycle gas.** The rule counts pentane and everything heavier together, because the plant's analyses end at pentane and add up to 100. The thesis does not say so. With FORL's
  pentanes alone against the plant's, the recycle gas would miss by 2.27 and fail, and the hydrogen-rich gas by 0.52.
- **The butanes are too few in both gases,** by nearly a third. With the plant's own products the same drums gave 2.79 and 0.52% (RC-33.45), so it is FORL's reformer that makes too few of them.
- **The lumps had to become substances.** The reformer knows paraffins, naphthenes and aromatics by carbon number. From six carbon atoms on, a lump stands for one or two substances in equal parts, which is assumed.

**What the drums changed in the network.** The recycle gas now carries pentanes and heavier.

| | Perfect separator | Drums | Why |
|---|---|---|---|
| Liquid behind the reformer | 153.3 t/h | 165.6 t/h | Most of the LPG stays in the liquid. The plant's three products add up to 163.5 |
| Tail gas of the reformer's pressure-swing unit | 17.6 t/h | 5.4 t/h | The same LPG |
| Hydrogen for sale | 5.324 t/h, 2,631 kmol/h | 5.181 t/h, 2,566 kmol/h | 63 kmol/h stay dissolved in the liquid, and the reactors make 10 less |
| Hydrogen to oil in the reformer | 3.437 | 3.425 mol/mol | Pentanes and heavier now go round with the hydrogen |
| Hydrogen made there | 2,808 kmol/h | 2,798 kmol/h | The same. The last bed ends 0.6 K cooler, and the heaters give 0.6 MW less |
| Heat and work of the drums | | −107.1, −0.2 and −2.9 MW | The first one cools the outlet of the reactors. Nothing uses that heat yet |
| Natural gas to the furnace | 0.92 MW | 0.94 MW | The purge gas brings a little less |

The purge gas to the furnace brings 0.2% less heat. Every other number of the report moves by less than 0.03%, and in the first hour of the state file no row changed its unit. `evidence/RC-33.46/changed_rows.tsv` has all rows with another value.
`scripts/plant/reformer_drum_reference.py --network FILE` calculates the three drums again from the outlet of the reactors in a state file, hour by hour and without code of FORL, and `scripts/e2e/rc_33_reformer_drum.sh OUT` runs it.

#### The products behind the drums

Until RC-33.47 the liquid behind the drums left the refinery as it was, with its LPG and 63 kmol/h of hydrogen, and was called reformate. Now it goes through the two columns of RC-33.44, tray by tray: the first
takes fuel gas and LPG off, the second parts the rest into light and heavy reformate. Stages, feed stages, pressures and reflux are the author's simulator inputs. The first column's bottoms keep 0.2% pentane like the plant's reformate, 13.2% of
its overhead's weight leaves as vapor like the plant's, and the second column sends 44.75% overhead, the mean of the plant's six months. Nothing else of the plant's products goes in, and nothing is fitted.

The rule stood on the bead before either column was calculated with this liquid, and it was no blind test. **All four counts fail. Only the rival is beaten,** in both products. The rival needs no column: everything up to pentane goes overhead.

| | Plant | FORL, from the naphtha alone | Off | Allowed |
|---|---|---|---|---|
| Fuel gas and LPG together | 25.0 t/h | 19.77 t/h | **−20.9%. Fails** | 10% |
| Reformate, light and heavy together | 138.5 t/h | 145.84 t/h | **+5.3%. Fails** | 3% |

| Share, mol% | Hydrogen and methane | Ethane | Propane | Butanes | Pentane and heavier | Mol in the wrong place among 100 (5.0 allowed) |
|---|---|---|---|---|---|---|
| LPG, plant | 1.10 | 8.29 | 28.44 | 38.60 | 23.57 | |
| FORL | 1.29 | 7.94 | 31.35 | 32.33 | 27.09 | **6.62. Fails** |
| Fuel gas, plant | 42.53 | 18.50 | 22.04 | 13.42 | 3.51 | |
| FORL | 55.17 | 17.30 | 19.06 | 6.80 | 1.67 | **12.64. Fails** |
| Rival, both products | 16.54 | 10.53 | 27.63 | 24.86 | 20.44 | 17.68 and 33.96 |

- **The columns are not the cause.** They give exactly the cuts that were asked of them, and a second calculation that shares no code with FORL gives the same temperature on every stage within 0.0000001 K.
- **FORL's reformer makes too little LPG for this plant, above all too few butanes.** Of the 5.2 t/h that are missing overhead, 3.5 are butanes (6.4 for the plant's 9.9), 0.8 propane, 0.8 pentanes and 0.3 ethane. The two gases of the last section already had nearly a third too few. The factors of this unit
  were set on its temperatures and reformate, without the LPG. The reformate is 7.3 t/h too heavy: by those 5.2, and by 2.1 that the whole liquid is.
- **One better split would not mend it.** At the Iranian unit the same steps miss the other way:

  | Made in the reactors, FORL / plant | Methane | Ethane | Propane | Butanes | Pentanes |
  |---|---|---|---|---|---|
  | Pashikanti's unit, 11 bar | 0.95 | 0.88 | 0.91 | 0.68 | 0.67 |
  | Arani's unit, 27 bar, day 77 | 0.52 | 0.98 | 1.17 | 1.08 | 0.72 |
  | Day 160 | 0.53 | 0.89 | 1.25 | 1.39 | 0.66 |
  | Day 317 | 0.66 | 1.00 | 1.29 | 1.73 | 0.72 |

  Both with this network's factors. The Iranian outlet is printed in mol% only; how much it is follows from the feed's carbon. `scripts/plant/reformer_reference.py --light` prints the table. Krane's steps break every
  paraffin in the same proportions at any pressure and on any catalyst. These two units say that a real one does not.
- **Too much hydrogen stays in the liquid.** The fuel gas has 48.4% of it, the plant's 36.9%. To leave no more vapor than the plant, the first condenser would have to be at 13 °C, where the plant's mark says 42.7.
- **The temperatures** at the plant's marks miss by −29.8, −28.9, −3.9 and +8.7 K in the first column and by +6.1, +11.3 and −3.7 K in the second. That is 21.3 and 7.7 K as a root mean square, where the same columns fed with the plant's own products have 16.0 and 2.90 K.
- **What the columns need:** 16.4 MW to warm the first feed, 11.6 and 5.3 MW in the reboilers, 7.8 and 15.1 MW out of the condensers. The first bottoms leave at 239 °C and could warm that feed. No exchanger is here yet.
- **What the second column gives:** 65.3 t/h of light reformate with 11.6% benzene and 38.5% toluene, and 80.6 t/h of heavy reformate with 0.001% and 7.3%. The thesis has no analysis of either.

`light_column::kernel` in `forl-flowsheet` is the unit. Both columns give nothing back to the loops and are solved after them. `scripts/plant/reformer_drum_reference.py --network FILE` calculates them again from the drums' liquid, with a solver of its own.

#### The hydrogen plant behind the tubes

A steam reformer is not a hydrogen plant yet. Two fifths of the carbon in its gas are still carbon monoxide, and its tubes need a fire. Until
RC-33.32 the network left both out: nobody shifted the monoxide, and the purifier's off-gas went away as a product. Now the gas passes three shift
beds and a purifier of its own, and what the purifier leaves burns under the tubes, with the purge gas of the hydrotreater's loop and natural gas
for the rest. All of its carbon goes up one stack.

| The fire, net heat | MW | Where it goes | MW |
|---|---|---|---|
| Off-gas of the hydrogen plant's purifier | 11.4 | The tubes | 9.4 |
| Purge gas of the hydrotreater's loop | 7.4 | Steam and walls | 9.4 |
| Natural gas | 0.9 | Up the stack at 121 °C | 0.9 |
| Together | 19.7 | Together | 19.7 |

The stack carries 32.6 t/h: 913 kmol/h of dry gas with 16.8% carbon dioxide and 0.12 ppm of sulfur dioxide, and 21.4% of the wet gas is water. The shift
turns 98.7% of the monoxide and makes 57.5 kmol/h of hydrogen beside the 391 that the tubes' gas brings.

| Step | Where its numbers come from |
|---|---|
| Shift | Gas at 204 °C and 28 bar before the first bed, as NETL prints. The same temperature stands for the other two beds, which NETL does not print |
| Purifier | 89% of the hydrogen, IEAGHG |
| Fire | The tubes get 47.7% of the net heat, from the meters of the ammonia plant that lent the tubes |
| Air | 3.5% oxygen left in the dry gas, as the ten tests in Detroit found on average (3.57%), and NETL's humidity |
| Stack | 121 °C, NETL |

**What holds the tubes back is their steel** (BD-117.1). At red heat a tube under pressure stretches slowly until it breaks, and tubes are bought for 100,000 hours. The gas puts a stress of 11.9 MPa into the walls of
these. Plain HP40, whose chrome and nickel the plant's Manaurite XM has, bears that for so long up to 863 °C, and the older HK40 up to 889. Both come from
[creep tests in Japan of up to about 100,000 hours](https://cronfa.swan.ac.uk/Record/cronfa15000/Download/0015000-16052016131955.pdf). The furnace at Kutina had its walls at 840 to 860 °C, which its engineers call severe, and was told to
stay at 820 to 840. FORL's walls have 840 °C. That leaves 23 K, and no other limit of the tubes is as near. A hotter wall is refused (110).

- **Steam keeps the catalyst clean.** With less than 0.84 of it for each carbon in the feed the gas would lay down graphite once it has come to rest. FORL's has 3.6. By the same law a furnace could run on far less steam than any does, so the
  law alone does not say how much is wise.
- **Not counted:** the niobium and titanium in the real steel, which make it last longer than plain HP40, and the heat that bends a tube, its weight, and every start and stop, which make it last less.

**Is the stack right?** It was held against the 18 stack tests of the hydrogen plant in Detroit, each with its own hydrogen, oxygen and weather. The
rule had been written before the first calculation in the network: at most 10%, and nearer than NETL's stack for the same hydrogen. The purge gas was
left out, because no report says that Detroit's plant burns any.

| Miss, root mean square over 18 tests | The refinery's furnace | NETL's stack for the same hydrogen |
|---|---|---|
| Dry flue gas | 12.1% | 27.3% |
| Water in it | 10.9% | 15.2% |
| Carbon dioxide in the dry gas | 2.4% | 14.6% |
| **All 54 numbers** | **9.5%** | **19.9%** |

- **The margin is thin.** The flow alone is missed by 12%, and it is too low in 17 of 18 tests. The chain of RC-33.31 missed ten of these tests by 7%. For the same
  hydrogen the network's furnace sends up 7% less dry gas than that chain. Nearly all of this comes from one number: its tubes get their gas at 500 °C, as in the ammonia
  plant, and NETL's get theirs at 370 to 399 °C. So they take up 8% less heat, and the fire is smaller. Detroit's reports do not print that temperature.
- **It is no forecast.** All answers were known since RC-33.31.
- **The refinery's own stack looks different**, because it burns the purge gas. That gas is nearly pure hydrogen, so the flue gas has 21% water where Detroit's had
  15, and it differs from Detroit's numbers by 25%. This is another fuel and no test.
- **What nobody has checked:** the purge gas in the fire, the sulfur dioxide that comes from it, and the heat that goes into steam and walls. That one is
  only what the tubes and the flue gas leave over.
- **The furnace refuses** when the gases that must burn bring more heat than the tubes ask for, when air is missing, and when the fire leaves the tubes less than they took.

What RC-33.32 changed in the rest of the network stands in `evidence/RC-33.32/changed_rows.tsv`: 0.23 t/h more hydrogen for sale, no purge gas that leaves the site, and 5.1 instead of 11.4 MW in the cooler before the knockout drum.

`cargo test --locked -p forl-flowsheet --test hydrogen_plant -- --nocapture` prints every number, and `scripts/e2e/rc_33_hydrogen_plant.sh OUT` compares them
with a second calculation that uses NASA's gas data and no code of FORL.

Every model that carries an author's name was read against a publication that prints it. The table with pages and verdicts is in
[`crates/forl-unitops/CONTRACT.md`](../crates/forl-unitops/CONTRACT.md), under "Where the named models come from".

The balances are a separate matter and were never invented. Every unit conserves each element exactly, in integers, at every
level.

### A refinery that starts from crude

The refinery above buys its naphtha and its diesel, as two plants printed them. `crates/forl-flowsheet/examples/crude_refinery.rs` buys crude (RC-33.51). Leona goes through the tower of
"A real crude in the network's components", and what the tower makes of it goes through the same units. Eight units are new in front:

- **The tower** at the plant's cut points.
- **The vacuum tower** behind it, since RC-33.54, as in "The vacuum tower behind it".
- **A delayed coker** for the vacuum residue, since RC-33.57, as in "A coker behind Leona's vacuum residue, and the hydrogen in its liquids".
- **A catalytic cracker** for both vacuum gas oils, since RC-33.60, as in "A cracker behind Leona's vacuum gas oils, whose coke follows from its own heat".
- **A gas plant** for what the cracker and the coker make of gas, and for the cracked gasoline, since RC-33.68, as in "The gas plant behind FORL's own cracker and coker".
- **A drum** at the pressure of the tower's top and 38 °C. It joins the tower's gas and naphtha again. All of it condenses. The assay names nothing lighter than butane, so there is no
  gas to keep.
- **A dehexanizer** with the trays, pressures and reflux ratio of the one in Porvoo. It leaves as much pentane in the reformer's feed as that unit's own plant had, 0.96%.
- **A mixer** for the three diesel cuts.

| Product | t/h | |
|---|---|---|
| Light naphtha | 10.1 | Top of the dehexanizer |
| LPG | 8.7 | First column behind the reformer |
| Light and heavy reformate | 18.3 and 22.6 | Second column |
| Kerosene | 47.1 | Straight from the tower |
| Diesel | 109.6 | Sulfur down from 7,316 to 1,860 ppm |
| Dry gas | 21.8 | From the gas plant behind the cracker, which takes 220.7 t/h of vacuum gas oils, and the coker. Washed and burned since RC-33.70 |
| LPG of the gas plant | 50.6 | From the same plant, with 1.7 t/h of hydrogen sulfide |
| Cracked gasoline | 97.5 | 0.16 wt% of sulfur |
| Cycle oils and slurry | 56.5 | 3.1 wt% of sulfur |
| Coke | 54.1 | From 195.4 t/h of vacuum residue, 31 in 100 of the crude |
| Coker naphtha and gas oil | 29.0 and 94.9 | Need hydrogen before they are fuels. No unit gives it to them yet |
| Hydrogen for sale | 1.56 | After what the hydrotreater takes |
| Fuel gas, tail gas, acid gas | 1.3, 2.0, 0.6 | The first two burn with the dry gas since RC-33.70. The third becomes sulfur since RC-60 |

637.5 t/h of crude come in. The site also takes 6.7 t/h of steam for the crude tower and 2.1 for the vacuum tower, 12.1 of natural gas and steam, 0.2 of gas for the furnace, 27.1 of air, and 166.2 of air and 16.2 of steam for the cracker.

**The crude decides what the reformer does.** Leona's naphtha has 31 naphthenes and 51 paraffins in 100, where the reformer's own plant had 49 and 41. For each tonne it makes 30% less hydrogen,
and 19 instead of 11 in 100 of it leave as LPG and fuel gas. The last bed ends at 515 instead of 497 °C: fewer naphthenes turn into
aromatics, which takes heat, and more paraffins crack, which gives some back.

| Check, with its limit set before the refinery existed | Found | Allowed |
|---|---|---|
| Carbon, hydrogen, sulfur, nitrogen, oxygen, nickel and vanadium of the whole site | Equal to the count | Equal |
| Heat of the whole site | 0 J left over | 0 J |
| A second calculation in Python: 109 stages and condensers | 0.0004 K | 0.1 K |
| The same: five reactor outlets | 0.0003 K | 0.5 K |
| The same: 460 flows of a component in 21 streams | 0.0016% of the stream | 0.1% |
| The same: sulfur left | 0.006% | 1% |

- **At first the second calculation missed two of these limits**, by 0.17 K on a tray and 0.15% of a stream. It took the heats of hydrogen, methane, ethane and propane from NASA's data file, and FORL takes them
  from GRI-Mech 3.0, which FrankenSim carries. For propane the two are 826 J/mol apart. With the same records both calculations agree as the table says. Which record is right was not decided, and
  `python3 scripts/plant/crude_refinery_reference.py --nasa` shows what the choice moves: 0.17 K on a
  tray of the first column, 0.34 K at the reformer's last outlet, and 50 kg/h of propane in its recycle gas, 0.15% of that stream.
- **Level 1 for the whole.** No plant was found that prints a crude's analysis and what each of its units made of it. The units keep the levels that they earned on their own plants, and nothing here
  adds to them. The reformer and its two columns bring along the misses of RC-33.47: at their own plant they make too few butanes.
- **Sizes.** Every unit has the space velocity of its plant. The reformer so gets 31% of that plant's catalyst, and the hydrotreater a bed of 55.9 m³.
- **The hydrotreater is used below its data.** Its law was set on an oil with 1.34% sulfur, and refuses Leona's 0.73% with that plant's range. The example widens the range down to what was left at the
  end of that plant's bed. There the easy sulfur was gone already, so FORL probably leaves too much here.
- **The crude is warmed** by what leaves both towers, since RC-33.63, as in "What warms the crude before its heater".
- **The heaters burn** since RC-33.66, as in "What the heaters burn for each barrel", and since RC-33.70 the refinery's own gas, as in "The refinery burns its own gas". The outlets of the reformer and the hydrotreater warm their feeds.
- **Two places are colder than its cooling water,** and a loop of propane serves them since RC-33.83, as in "Cold that water cannot give".
- **Its heat closes** from crude to cooling tower since RC-33.89, as in "Nothing for free".
- **No freezing point for the kerosene.** Three rules that would tell it were stamped and lost ([RC-36](../evidence/RC-36/result.md)). An equation over gravity and boiling point misses 65 real jet fuels by 6.05 K where 5 were allowed. With one measured cut of the same crude beside it, it misses five steps between cuts of two crudes by 6.6 K where 3.9 were allowed. A plain slope from one measured cut of the same crude misses nine others by 4.6 K where 4.4 were allowed, and one of them by 8 K. It would put FORL's kerosene 8 K below the limit of Jet A, so the limit lies inside the error.
- **Its crude is washed** since BD-112.1: a desalter takes out the salt, as in "What warms the crude before its heater".
- **What is not there:** the vacuum tower's ejectors, the sulfur of the naphtha (up to 0.06%, which its hydrotreater would take out), and units for what the coker and the cracker make. The coker's naphtha is sold untreated.

**Which refinery is for what.** `published_refinery.rs` is the one to hold units against their plants, because it gives them their plants' feeds. `plant_state.rs` writes its
day, and the website's scene shows that one. `crude_refinery.rs` is the one to ask what another crude or cut point does to the units behind, and `crude_state.rs` writes its day (section 6).

`cargo run --locked -p forl-flowsheet --example crude_refinery` prints every unit and product, in 45 seconds on the build host. `cargo test --locked -p forl-flowsheet --test crude_refinery -- --nocapture` prints every
comparison, and `scripts/e2e/rc_33_crude_refinery.sh OUT` runs all of it.

### The same refinery on another crude

The page that prints Leona's assay prints a second crude beside her, Merey: a gravity of 0.968 instead of 0.910, 2.74 instead of 1.52 wt% of sulfur, and hardly any naphtha. Since RC-33.84 the crude is a
choice. The refinery that was built for Leona takes any mixture of the two, up to the share at which the first of its units refuses. The catalyst of the reformer and of the hydrotreater stays, and so do cut points,
temperatures and pressures. Both gas recycles follow the oil that comes, as a controller would hold them.

| 637.5 t/h of crude, usual hour, t/h | Leona | 10 in 100 Merey | 20 | 35 |
|---|---|---|---|---|
| Vacuum residue | 195.4 | 202.0 | 208.5 | 218.3 |
| Coke | 54.1 | 57.2 | 60.3 | 65.0 |
| Coker naphtha and gas oil | 123.9 | 126.5 | 129.1 | 133.1 |
| Cracked gasoline | 97.5 | 98.8 | 100.1 | 102.1 |
| Diesel | 109.6 | 107.1 | 104.7 | 101.0 |
| Kerosene | 47.1 | 44.9 | 42.7 | 39.3 |
| Light and heavy reformate | 40.9 | 38.1 | 35.3 | 31.0 |
| Hydrogen for sale | 1.56 | 1.50 | 1.44 | 1.34 |
| Sulfur in the diesel's feed and behind the reactor, ppm | 7,330 and 1,861 | 7,665 and 1,836 | 8,019 and 1,806 | 8,591 and 1,748 |
| Heat for the cooling tower, MW | 364.2 | 368.2 | 372.2 | 378.2 |

- **The table is from RC-33.84,** when nobody washed the crude yet. Since BD-112.1 Leona's diesel has 7,316 ppm of sulfur before the reactor and 1,860 behind it, and with 20 or 35 in 100 Merey no stream moves by more than 2 in 10,000.
- **The reformer has to run colder.** Merey brings little naphtha, so the oil stays longer on the same catalyst. With Leona's inlet temperatures the last bed would leave the range of its law from about 30 in 100 Merey on.
  FORL lowers all four inlets together until the liquid holds as much aromatics as Leona's, 73.39 in 100. That takes 1.9 K at 10 in 100, 3.9 K at 20 and 7.4 K at 35. Pashikanti, whose plant the reformer is,
  says that refiners hold the octane number with the inlet temperatures when the feed changes. FORL has no octane number, so the aromatics stand in for it.
- **The diesel gets cleaner although more sulfur comes in,** because there is less oil for the same catalyst.
- **Where FORL ends, and not the refinery.** With 37 in 100 Merey the oil passes the hydrotreater's catalyst at 2.098 volumes an hour, and the bed that this law comes from was never measured below 2.1. A real bed has an
  easier time with less oil. So this is no limit of the plant: FORL has no measurement beyond it. With less diesel or gas oil from the crude tower the law ends earlier, as the next table shows. The limit after that is
  of the same kind: from 41 in 100 on the vacuum residue is denser than the towers' laws know, 1.0761 where they end at 1.076. Whether furnaces, coke drums or pumps would hold out was asked of nobody.
- **The rule of mixing itself failed its test** (next section). With real crudes FORL's naphtha from a mixture may be too high and its residue too low, each by one or two in 100 of the crude.
- **Nobody measured this refinery.** The table says what FORL's laws make of the mixture, each at its own level. A real refinery would change catalyst, cut points or the flow of crude for a heavier diet.
- **What a mixture is worth** is told below, at real prices (RC-61). The choice itself carries none.

| Setting of the crude tower: kerosene, diesel, gas oil, in thousandths of the usual | Most Merey, in steps of 1 in 100 |
|---|---|
| 1000, 1000, 1000 and 850, 1000, 1000 and 1000, 1030, 1000 | 36 |
| 1100, 1000, 1000 | 35 |
| 1000, 1000, 850 and 1150, 960, 1000 | 26 |
| 1200, 950, 1000 | 23 |
| 1000, 920, 1000 | 18 |

| Check, with its limit from RC-33.51 | Largest difference, 20 and 35 in 100 | Allowed |
|---|---|---|
| Every element and the heat of the whole site, 0 to 35 in 100 at the month's eight settings | 0 | 0 |
| A second calculation in Python: 109 stages and condensers | 0.027 and 0.032 K | 0.1 K |
| The same: five reactor outlets | 0.038 and 0.041 K | 0.5 K |
| The same: 535 flows of a component | 0.022 and 0.024% of the stream | 0.1% |
| The same: sulfur left | 0.008 and 0.010% | 1% |

- **Two calculations look for the inlets by themselves.** The second stops nearer to the aromatics asked for than FORL, which is satisfied within 0.01 in 100. That is where most of the differences come from.
- **A circle in whole numbers.** FORL settles its recycles in whole micromoles and wants an answer that repeats itself exactly. With some mixtures the reformer's hydrogen came back 1 to 4 µmol different for ever, of
  1.4 million mol. There the splitter of the recycle moves by one millionth, and the loop settles. Six of the 24 hours of
  Leona's own day need that too, one of them twice.
- **A day takes 1.15 times as long as before**, where the rule allowed 1.1. The circles do that. With the gas of the usual hour, two of Leona's 24 hours went round in one. With each hour's own gas nine do, and they
  take 30 of the 43 seconds that the units behind the towers need. The other hours are as quick as before, and which hour falls into a circle is chance. A quicker way out of them is still to be found.
- **Giving up after 600 passes instead of 2,000 was tried, and failed (RC-33.87).** No loop of Leona's day needed more than 446. But of 808 mixtures and settings one needed more than 600, at 23 in 100 Merey. It would have been cut
  off without a word, with a reformate that differs in its seventh digit. The day's processor time fell by 4 in 100, where at least 10 were asked for. So the limit stays. Since the crude is washed the slowest of the 808 is another one: 32 in 100 Merey with 3 in 100 more diesel, 636 passes. A test holds it.
- **What the first arrangement got wrong.** It kept the hydrotreater's gas and the oil's density as Leona had them. The second calculation did not, and stood 16 ppm of sulfur away from it. Now it is 0.14. Leona's own day
  moves with that, because each of its hours makes a little less diesel: the machine for the recycle gas takes up to 4.9 in 100 less. Her usual hour and her year stay as they were.
- **An old fault came to light.** A column whose whole distillate leaves as vapor was refused as empty when rounding put its share of reflux a hair above one, which happens to 8.5 in 100 of random flows. It hit the
  naphtha hydrotreater's stripper at one setting. It is mended and has a test.

`cargo run --release --locked -p forl-flowsheet --example crude_choice -- 50` prints every mixture at every setting of the month as a table, in about two minutes. `scripts/e2e/rc_33_crude_choice.sh OUT` judges it.

### The refinery on less crude, and with one of its two sulfur trains

Until now every hour took the same 637.5 t of crude. Now an hour has a share of it (BD-111). The flows of both towers go with the crude, and so does the natural gas of the hydrogen plant. The reactors stand as they
were built, so less oil stays longer on their catalyst, and the reformer's inlets go down until its liquid holds as many aromatics as before.

**How little is too little?** With too little vapor the liquid falls through the holes of a tray instead of over its weir. [Summers, Spiegel and Kolesnikov](https://skoge.folk.ntnu.no/prost/proceedings/distillation10/DA2010%20Conference%20Proceedings/7.%20Equipment%20Design%20&%20Operation/OR47%20Summers%20Tray%20Stability%20at%20Low%20Vapor%20Load.pdf) put 688 measured points of five kinds of trays on
one number: the root of the pressure drop through the dry tray over the head of the liquid on it. Above 0.6 a tray still works, but for four points. The drop through the dry tray goes with the square of the vapor, so
one measured pressure drop is enough to say at which share of its flows a tower comes there. For the tower whose flows FORL's has, the plant measured 0.28 bar over 42 trays.

| Liquid on a tray | The tower weeps below this share of the usual crude |
|---|---|
| 40 mm, the lowest weir that the paper calls usual | 51.4% |
| 45 mm, what FORL takes | 57.2% |
| 50 mm, the highest | 63.6% |

An hour with less is refused as unstable (108). It is not told as so many per cent of every product.

**One of two sulfur trains stops.** `forl refinery sulfur` says what that does to the whole refinery. Nobody prints how large the trains of an invented refinery are. So both have the same size, and together they are as full
as the sulfur plants of all refineries in the United States were in 2018: 8.38 million tonnes of sulfur in plants for 41,419 short tons a day, 61%. One alone can then make 81.8% of the usual sulfur.

| | Both trains | One |
|---|---|---|
| Crude, t/h | 637.5 | 509.5 |
| Sulfur made, t/h | 2.07 | 1.69 |
| Diesel, t/h, and the sulfur left in it, ppm | 109.6 and 1,860 | 87.5 and 1,410 |
| Cracked gasoline, t/h | 97.5 | 77.9 |
| Both reformates, t/h | 40.9 | 33.0 |
| Coke, t/h | 54.1 | 43.3 |
| Hydrogen for sale, t/h | 1.56 | 1.27 |
| Power left, MW | 5.3 | 3.1 |

- **The crude comes down to 79.9%.** It has to fall further than the sulfur may, because the diesel then stays 1.25 times as long on its catalyst. That takes 39 kg an hour more
  sulfur out of it, and the one train has to make that too. The reformer runs 5.0 K colder.
- **Until then a flare burns the rest:** 752 kg of sulfur dioxide an hour. In the United States a refinery has to look for the cause once a flare has sent up 227 kg within a day (40 CFR 60.103a). That is after
  18 minutes.
- **Does the flare burn it well?** (BD-118.1) In the United States [a refinery's flare](https://www.ecfr.gov/current/title-40/section-63.670) needs 270 Btu in each cubic foot of what burns at its tip, steam counted along
  (40 CFR 63.670). The acid gas holds 587, as pure hydrogen sulfide does. But steam has to cool the tip all the time. Marathon's flare in Detroit has a
  [data sheet](https://web.archive.org/web/20220120045523/http://www.tceq.texas.gov/assets/public/implementation/air/rules/Flare/2010flarestudy/mpc-detroit.pdf): 16 inches wide, and never less than 272 kg/h of steam. With a tip
  like that only 257 are left. So 9 kg/h of natural gas have to burn along, and then the rule is kept.
- **Is 270 the right number?** Marathon measured that flare in July 2010. With the refinery's own gas nine runs kept the limit, and each burned 96.7% or more. Four did not, and they burned 81.3 to 95.2%. With 60% of propylene in the gas
  the limit was no promise: it was kept in all ten runs, and in four of them only 91.5 to 93.7% burned. FORL's flares burn 98%, which fits a flare within the rule and is too much for one that is drowned in steam.
- **Not counted at the flare:** the gas that always flows to keep air out, the pilots, and the carbon dioxide of the added natural gas. How much that tip burns without smoke is printed nowhere, so the limit on smoke is told as unknown.
- **A real case.** When one sulfur unit of the refinery in Port Arthur was shut in November 2018, its production was [cut by 40% of capacity](https://hydrocarbonprocessing.com/news/2018/12/totals-port-arthur-texas-refinery-production-cut-by-sru-outage/). That refinery had three, and their sizes are not public. So this shows
  only that it happens, not that FORL's number is right.

`forl refinery sulfur --json` prints every row of both hours, and `--merey 100` asks the same with a tenth of Merey in the crude. With less heat to take, the cooling tower shuts
cells before one of them gets less water than the pilot tower ever had.

**What is not there.** How long it takes to come down, tanks for the acid water or for the oils between two units, and a second grade of crude with less sulfur, which is what a refinery would also try. The vacuum tower has
no least feed, because its pressure drop was printed for no single tray. A burner's least fire and a compressor's surge are missing too: no printed number was found. Below the usual crude the law of the diesel's bed is used
down to 1.22 volumes of oil an hour over one of catalyst, the lowest load of the pilot plant that it comes from. At the usual crude its range is that of Bandar Abbas's own runs, as before.

### What a planner sees of this refinery

Whoever buys crude for a refinery doesn't run its towers. They have a table of what each unit made before. FORL has one now too (BD-119): every stream in two hours of the refinery, one on Leona and one with a fifth of
Merey. From the elements of a crude between the two it tells every stream behind it, unit by unit, and no atom is lost on the way. It runs no tower and no reactor for that.

A tenth of Merey stands in neither hour. Held against the refinery itself, in tons an hour:

| Stream | The refinery | The planner is off by | Leona's yields would be off by |
|---|---|---|---|
| Residue of the crude tower | 425.67 | 0.00 | −9.54 |
| Vacuum residue | 201.98 | −0.01 | −6.53 |
| Coke | 57.22 | −0.02 | −3.11 |
| Cracked gasoline | 98.82 | 0.00 | −1.31 |
| Kerosene | 44.91 | 0.00 | +2.23 |
| Diesel | 107.12 | 0.00 | +2.45 |
| Reformate | 38.10 | −0.29 | +2.82 |
| LPG of the reformer | 7.84 | +0.21 | +0.87 |

- **Between two crudes that it knows, the planner is as good as the refinery.** It reads each unit's yields along a line over the sulfur of its feed. Nothing is off by more than 0.25%, apart from what comes of the naphtha.
  Naphtha holds no sulfur, so those units keep Leona's yields, and the reformer's LPG is 2.6% too much. A mixture of the same two crudes is an easy test. A third crude would be a harder one.
- **What it can't see is a lever.** Let the crude tower draw 15% less kerosene. The planner still counts on 7.07 t/h that aren't drawn, and expects 7.01 t/h too little vacuum residue and 0.63 t/h too little coke.
- **That is what a manager can still find out.** So each of these vectors names the card by which the refinery itself runs the unit. Knowing a unit better than the planner can earn something only where the two differ.
  The eight kinds of unit that FORL runs by a vector alone earn nothing that way.
- **A crude outside the table is refused.** One percent less sulfur than Leona is enough.

`cargo test --locked -p forl-archetype --test bd_119_planner -- --nocapture` prints these numbers.

### What is a barrel of Merey worth here?

A trader is offered a heavy crude and wants to know what it may cost. `forl refinery crude` answers for Merey in FORL's refinery (RC-61). One hour runs on Leona alone and one on a mixture. What the second makes more or less of each product
is Merey's doing. It is sold at the prices that American refiners got from 1983 to March 2022, as the Energy Information Administration surveyed them, and Leona costs what imported crude of 20.1 to 25.0 degrees API cost.

| Dollars of the day a barrel, means | Crude of Leona's class | Merey has to be cheaper by |
|---|---|---|
| 1983 to 1989 | 18.67 | 1.29 |
| 1990 to 1999 | 14.69 | 1.43 |
| 2000 to 2009 | 42.17 | 3.02 |
| 2010 to March 2022 | 62.88 | 3.73 |

A ton of Merey makes 0.31 barrels of gasoline, 0.27 of kerosene and 0.29 of diesel less than a ton of Leona, and 0.28 of heavy oil more. It comes to the same with 10 and with 20 in 100 of Merey. Coke, energy, freight, sulfur and credits for renewable
fuel are not in it.

**The market did not pay like that: the forecast failed on all three counts.** The survey also knows what imported crude of 20.0 degrees or less cost. The rule was stamped before that series was opened.

| 466 months, 1983 to March 2022 | FORL said | The survey | Allowed | |
|---|---|---|---|---|
| By how much the heavier class is cheaper, dollars, mean | 2.52 | −0.38 | within 30 in 100 | fails |
| Correlation of 39 yearly means | | −0.63 | 0.70 or more | fails |
| Root mean square miss, dollars. The same number in every month misses by 4.02, the same share of the price by 4.98 | | 4.72 | less than both | fails |

- **The heavier class was often the dearer one:** in 173 of the 466 months, and on average in every year from 2010 on, by 7.34 dollars in 2013.
- **Why is not explained.** The rule named beforehand what FORL leaves out, and where a crude comes from is one of these things. It can matter: in 2018 heavy crude from Western Canada was cheap because, among other things, the pipelines were full,
  as [EIA wrote](https://www.eia.gov/todayinenergy/detail.php?id=37672). Whether that crude stands in the lighter of the two classes was not looked up.
- **So the number says what Merey is worth to this refinery, and foretells no price.** The command prints what the heavier class really cost beside it. In 2013 this refinery should have bought the lighter one.

`crates/forl-archetype/src/worth.rs` holds the reckoning, `evidence/RC-61/` the rule with both stamps and the verdict.

### Which setting of the crude tower earns the most?

`forl refinery best` runs the refinery at each of the eight settings of its crude tower that FORL has tried, and sells the products at the same surveyed prices, month by month (RC-66). It says what a setting brings more than the usual one
for each barrel of crude, and in how many months it was the best. The crude costs the same at every setting, so only the products count.

| Setting | Kerosene, diesel, gas oil in thousandths of the usual flow | More a barrel, 1983 to March 2022 | 2008, when it counted most | Best in months |
|---|---|---|---|---|
| A | 1000, 1000, 1000 | | | 0 |
| B | 850, 1000, 1000 | −0.25 | −0.68 | 0 |
| C | 1000, 920, 1000 | −0.15 | −0.41 | 0 |
| D | 1000, 1000, 850 | −0.09 | −0.25 | 0 |
| E | 1000, 1030, 1000 | 0.06 | 0.16 | 0 |
| F | 1100, 1000, 1000 | 0.17 | 0.46 | 1 |
| G | 1150, 960, 1000 | 0.18 | 0.49 | 0 |
| H | 1200, 950, 1000 | 0.24 | 0.67 | 465 |

- **The usual setting is not the best one.** The prices of 466 months nearly always ask for the same thing: draw more from the tower and leave less for the units behind it, kerosene above all. Whoever knew every month's prices beforehand would
  gain nothing worth telling over H.
- **The answer is too simple, because no quality is looked at.** Kerosene is dearer than what the units behind the tower make of the same oil, so more of it always pays. A real refinery stops where its kerosene would freeze too early for an aeroplane.
  FORL has no law for that: three were stamped, tried on real fuels and crudes, and lost (RC-36). Until one holds, the winner is the setting that draws the most.
- **H stands at the edge of what was tried.** The plant's laws let it go further: with 1300 thousandths of kerosene, 1000 of diesel and 1060 of gas oil the refinery still runs. At 1400 the calculation of the tower finds no end, and at 1050 of diesel
  the hydrotreater gets more oil than its law covers. Nothing searches there, for the reason above.
- **With Merey the menu gets shorter.** With 200 thousandths of her, setting C sends the diesel hydrotreater a little less oil than its law covers, so the command names it with its refusal code. H stays the best of the others.
- **What is not in it:** power, coke, sulfur, freight, catalysts, wages, and credits for renewable fuel. The survey has no price for the first three. The power that each setting leaves stands beside it, 5.8 MW at H and 5.3 at A. Whether a
  buyer takes more kerosene is not asked either.

No level rises: the prices are real, and the refinery is invented. `Settings` in `crates/forl-archetype/src/worth.rs` holds the reckoning, and its test finds the same dollars and winners for ten years without it.

### Do blends distill as their parts say?

A mixture in FORL adds up: weights, volumes and what each cut holds. Stratiev and others measured whether crudes do that (Processes 2023, 11, 1879, CC BY 4.0). They distilled seven crudes, an imported residue and twelve
blends of them, six cuts and a density each. RC-33.84 wrote its rule with every digit of the paper covered and had it stamped, then opened the parts and the shares, had the forecast for all twelve blends stamped, and then
read what was measured. The abstract had already said that eight of the twelve do not follow the rule.

| Judgment | Found | Allowed | |
|---|---|---|---|
| 72 yields, typical miss | 1.82 wt% of the crude | 0.9 | fails |
| 12 densities, typical miss | 0.018 g/cm³ | 0.002 | fails |
| Better than the larger part alone, unmixed | yields 1.82 against 3.68, densities 0.018 against 0.033 | 0.8 times | holds |
| Better than equal parts, whatever the shares | yields 1.82 against 1.85, densities 0.0181 against 0.0165 | 0.8 times | fails |
| The authors' own estimates with the same rule, ten blends | 67 of 70 agree; three densities lie 0.0005, 0.0006 and 0.0051 apart | 0.2 wt%, 0.0005 g/cm³ | fails |

So "Mixture of two crudes" stands at level 1. The first limit is the number that the paper prints as repeatability under vacuum, which it takes as twice the standard deviation. Within that repeatability (0.6 or 0.9 wt%) lie 35 of
the 72 yields.

- **Which way it misses.** The rule gives too much light naphtha, 1.6 wt% on average, and too little residue, 1.6 wt%. In 10 of the 12 blends the density comes out too low.
- **What was seen afterwards, and changes no verdict.** The three blends of Sirtica and Iranian-1 are printed with 33, 50 and 67 in 100 of the light Sirtica, and all three have the density of Iranian-1 alone, 0.877 to
  0.878. That density would mean 0 to 2 in 100 of Sirtica. The six yields say nearly the same on their own, 3 to 6 in 100. Two measurements that know nothing of each other agree that these samples held hardly any of
  the light crude. The paper explains its differences with the volume of mixing.
- **Denser than both parts.** That is true of 7 of the 11 mixtures of two crudes, one of them outside the twelve. Lost light naphtha alone does not explain it: taking so much away that the lightest cut agrees brings the other
  five cuts only from 1.70 to 1.58 wt%.
- **Without the three Sirtica blends the rule fails too,** with 1.15 wt% and 0.011 g/cm³.
- **What the density judges.** A wrong rule, which averages densities by weight and not by volume, misses by the same 0.018. This judge cannot tell the two apart.
- **What it means for FORL.** Weight cannot get lost in a tank, so FORL keeps adding. How much light oil evaporates before a blend is distilled, or how far a printed share can be trusted, no law here says. A second set of measured blends
  from another laboratory would have to tell whether the rule or these samples are at fault.

`python3 scripts/plant/crude_blends_reference.py --check` finds the stamped forecast again and judges it. `cargo test --locked -p forl-assay --test crude_blends -- --nocapture` calculates it with FORL's library.

### How thick do the oils run?

A refiner asks it of nearly every oil, and FORL's refinery had no answer. The page that prints Leona and Merey prints the viscosity of most of their cuts at two or three temperatures. Two rules make an answer of that (RC-33.85): ln ln(v + 0.8)
adds up by weight in a mixture, known as Refutas, and the line of ASTM D341 leads from one temperature to another. The library is `forl_assay::viscosity`. The first rule stood in `forl_stream` already, and a test holds the
two against each other.

Two papers were to judge the rules. The bead's rule was stamped with every digit of theirs covered, then the pure oils and the shares were opened and the forecast stamped, then the mixtures were read. Boadu mixed diesel and kerosene of
the Tema refinery in Ghana (JASEM 2019, 23(7), CC BY 4.0). Stratiev and others thinned three residues of the Burgas refinery with four cutter stocks (Processes 2023, 11, 1733, CC BY 4.0).

| Judgment | Found | Allowed | |
|---|---|---|---|
| Tema, 19 viscosities, typical miss | 13.8 in 100 | 3 | fails |
| Burgas, 48 viscosities, typical miss | 0.25 in 100 | 20 | holds, and says nothing: see below |
| Better than simple guesses | Tema's viscosities: a plain average is nearer, 7.5 in 100. Burgas' densities: averaging by weight is nearly as good, 5.1 against 4.6 kg/m³ | 0.8 times | fails |
| Densities, typical miss | Tema 2.0, Burgas 4.6 kg/m³ | 1.0 and 2.0 | fails |
| The density that Burgas' authors expected themselves | 27 of 40 agree | 36, within 0.3 kg/m³ | fails |
| The crudes' own page, not blind | five residues, typical miss 12.0 in 100, three middle temperatures, 2.2 | 15 and 5, but at least five middle temperatures | undecided |
| In the refinery | the day's 792 numbers, each viscosity with its two ends, differ by at most 7.5 in 10⁸ from a second calculation without FORL's code. The mixtures of Leona and Merey and the month's settings answer or refuse by name, and nothing else in the day or the year moves | 1 in 10⁶ | holds |

So "Viscosity of oils and of their mixtures" stands at level 1, and no measured mixture supports the rule yet.

- **The 48 viscosities of Burgas are no measurements.** When the marks of the paper's Figure 4 were read, they lay 0.17 in 100 from the forecast on average, and none was a whole step of the drawing away. No laboratory
  measures like that. The authors calculated them with the same rule, and the paper does not say that they were measured. The stamped rule had called them measured. So FORL knows that it calculates as the authors do, and nothing about the oils.
  The paper did measure a fourth residue, thinned with heavy cycle oil, and gives 8.8 in 100 as the average miss of its own equations there.
- **Tema's mixtures are all thicker than foretold,** by 3 to 21 in 100, and thicker even than the plain average of the two oils says. From 85 in 100 diesel on the table prints the viscosity of pure diesel.
- **What was seen afterwards, and changes no verdict.** A wrong share cannot explain Tema's table. At 75 in 100 diesel the density would mean 84 and the viscosity 98. The mixtures are up to 3.6 kg/m³ denser than adding
  volumes gives. The oil trade's own formula for the shrinking of mixtures gives 0.04 at most for this pair.
- **At Burgas the cutter decides.** With light cycle oil the mixtures are 4.5 kg/m³ denser than their volumes say on average, with slurry oil 3.8 lighter. Heavy cycle oil fits, 0.5 on average. Diesel goes both ways, from 10.4 lighter to 8.6 denser. No rule that
  knows only densities can give that.
- **The authors' own sum** is missed 13 times by more than 0.3 kg/m³, never by more than 0.5. All 13 stand where the table prints whole kilograms.
- **One mixture was seen too early.** The one with 5 in 100 diesel was opened by mistake before the forecast was stamped. The program was fixed by then. Without that mixture every verdict is the same.
- **A misprint.** Leona's cut from 862 to 968 °F is printed with 81.5 mm²/s at 140 °F and 76.5 at 210 °F. No oil thins so little. FORL gives the cut the slope of its neighbor and gets 15.9. For her residue above 862 °F to add up it
  would have to be 12.9.

**In the refinery** the state of the day tells the viscosity at 60 and at 98.9 °C of what leaves both crude towers, in m²/s, with the two ends between which it must lie. Where the page has no viscosity for a part, that part counts once as thin as its
measured neighbor below and once as thick as the one above. If the ends lie more than 5 in 100 from the middle, the file says nothing.

| Oil, first hour of the day | 60 °C, mm²/s | Ends away, in 100 | 98.9 °C, mm²/s | Ends away, in 100 |
|---|---|---|---|---|
| Light diesel, `TOWER.3` | 1.27 | 4.4 | not said | |
| Diesel, `TOWER.4` | 2.11 | 0.32 | not said | |
| Gas oil of the crude tower, `TOWER.5` | 4.46 | 0.01 | 2.05 | 0.79 |
| These three together, the hydrotreater's feed, `DIESELS.0` | 2.07 | 1.5 | not said | |
| Residue of the crude tower, `TOWER.6` | not said | | 70.1 | 0.58 |
| Light vacuum gas oil, `VACUUM.2` | 9.82 | 0.05 | 3.74 | 0.85 |
| Heavy vacuum gas oil, `VACUUM.3` | not said | | 16.7 | under 0.01 |
| Both together, the cracker's feed, `GASOILS.0` | not said | | 6.66 | 0.58 |
| Residue of the vacuum tower, `VACUUM.4` | not said | | 21,019 | under 0.01 |

- **Why the others are silent.** Gas, naphtha and kerosene are mostly molecules, and the page prints no viscosity for those. The lightest measured cut has no number at 98.9 °C, which leaves the diesels open there. What boils
  above 968 °F was measured at 98.9 °C only, which leaves the heavy oils open at 60. Oils that come from a reactor have none at all, because no source here prints one.
- **With Merey in the crude the heavy oils fall silent too.** Her page measures nothing above 968 °F, and 30 in 100 of Leona's heavy vacuum gas oil boil there, 13 in 100 of the cracker's feed. Of the four oils that
  `crude_choice` tells, only the diesel still answers: 2.07 mm²/s at 60 °C with Leona alone, 2.17 with 35 in 100 Merey. Without Merey all four answer at each of the month's eight settings.
- **The ends say how much is unmeasured, and no more.** They do not hold the error of the rule itself, which Tema's mixtures show.

`python3 scripts/plant/mixtures_reference.py --check` finds the stamped forecast again and judges it. `python3 scripts/plant/viscosity_reference.py --day FILE` calculates the viscosities of a state file a second time.
`scripts/e2e/rc_33_viscosity.sh OUT [DAY]` runs both and plants four faults that they must find.

## 4. Physics from FrankenSim

FORL takes solvers from FrankenSim instead of writing its own, where Cargo can link them. Each link is one crate, imported by one FORL
crate and pinned to one revision.

| FrankenSim crate | Used for | State |
|---|---|---|
| `fs-thermochem` | Enthalpy, reaction constants and Gibbs equilibrium of 53 gas species, for steam reforming, shift, the cracker's regenerator and the light gases of the catalytic reformer | Linked through `forl-thermo-bridge` and checked against the NIST-JANAF tables |
| `fs-thermochem::water` | Steam and boiling water in the amine regenerator and in a boiler's drum, and the water that air holds in a cooling tower (IAPWS SR1-86). Density, heats, viscosity and conductivity of the water in a condenser and in an air cooler (IF97, R12-08, R15-11) | Linked through `forl-thermo-bridge` and checked against the values IAPWS prints |
| `fs-thermochem::eos::peng_robinson` | Light hydrocarbons as real fluids: which boils when, whether a feed is one phase or two, and with how much heat, for the column of a debutanizer or dehexanizer, for the drum and the recontactor behind a reformer, for a gas plant with a cracker's gases and cuts of oil, and for the propane of a refrigeration loop | Linked through `forl-thermo-bridge::hydrocarbons`. Checked against measured vapor pressures and heats of vaporization, against REFPROP's propane at 195 states, and against a second calculation |
| `fs-thermochem::transport` | Viscosity, conductivity and diffusion of hot gas in the reforming tubes | Linked through `forl-thermo-bridge` and checked against published fits of measured values, NASA's and those of Marrero and Mason (1972). Steam is its weak point |
| `fs-thermochem::kinetics::gri30` | The heat of the gases in a network of published units | Linked through `forl-thermo-bridge::records`, which puts them in one form with NASA's own records of hydrogen sulfide, liquid water and liquid oils |
| `fs-math`, `fs-qty` | Deterministic arithmetic and physical units | Linked |
| `fs-porous` | Nothing | Read on 2026-12-22. It solves one porous body that dries, reacts and changes shape, as food does. It has no catalyst beds, so FORL carries that part itself, in `smr::pellet` and `smr::tube` |
| `fs-thermal` | Referee for the wall of a coke drum: its implicit conduction chain gives FORL's temperatures within 0.0000001 K | Not linked. `fs-exec` below it looks for `asupersync` in a folder beside FrankenSim's own, so Cargo cannot take it from the repository. `coker::wall` is a small kernel of FORL's own. The referee's program is in `evidence/RC-33.6/wall_referee` |
| `fs-convection` | Referee for the flow inside a tube, Gnielinski's law, which the crude in a preheat exchanger and the water in a condenser and an air cooler use | Written again once, in `forl_thermo_bridge::tube`, and equal at 55 points within 0.0001%. Not linked, because it brings FrankenSim's finite elements along. The referee's program is in `evidence/RC-33.36/referee` |
| `fs-conduction` | Heater tubes without catalyst, and exchangers | Next |
| `fs-multiphase` | Referee for the film of condensing steam on a tube, Nusselt's law | The same: `forl_thermo_bridge::tube`, equal at 55 points within 0.01%. Its laws of boiling for reboilers are not used yet |
| `fs-airflow`, `fs-gas` | Blowers, fans, compressors and relief lines | Next |
| `fs-assimilate`, `fs-uq` | Fitting a unit to plant records, with uncertainty | Next |

FrankenSim's gas data hold no sulfur species, so the sulfur plant takes NASA's (RC-60). "Next" means that the crate exists at the pinned
revision. It has not been tried here.

## 5. Real data

`tests/fixtures/plant/` holds the figures: `sources.tsv` names each paper with its licence, address and SHA-256, and
`figures.tsv` gives each number as printed, with its unit, kind and page. `scripts/plant/check_figures.py` downloads the
papers and finds every number on its page. A few numbers stand only in pictures; they are marked `image`. Those of the diesel
hydrotreater are marks in line drawings, and `scripts/plant/read_drawing.py` finds them again. The others were read by eye and no script
checks them. `naphtha_records.tsv`, `reforming_records.tsv` and `heat_records.tsv` hold NASA's records for the gases of the two reformers and for
the streams of a network. `amine_solubility.tsv` holds 450 laboratory points of acid gas over amine solutions,
each marked as fitted or as a check. `sour_water_strippers.tsv` is the survey of 60 strippers, read by eye from a scan and
checked against itself by a test. `sour_water_equilibrium.tsv` holds the pressures over sour water that the EPA's report of 1980 prints, measured
and computed, and `tank_losses.tsv` the 42 tanks. `taranto_2005_lines.tsv` says which boxes each line of Taranto's drawing joins. `crude_cuts.tsv` holds the cuts of 37 crudes, `naphtha_hydrocarbons.tsv` the densities of 54 pure hydrocarbons, `naphtha_forecast.tsv` a forecast as it was posted, `solvents.tsv` the carbon numbers of 43 solvents, `carbon_tiles.tsv` the substances that end the tiles, `carbon_numbers_forecast.tsv` another posted forecast, `cracker_runs.tsv` the 35 runs of a cracker, `hydrocracker_runs.tsv` the 85 rows that two papers print of a residue hydrocracker, and `crude_blend.tsv`, `crude_blend_cuts.tsv` and `gas_oil_sulfur.tsv` a refinery's blend on 76 days, its crudes and its gas oil. `detroit_weather.tsv` holds the airport's dew point and air pressure for the hours of 18 stack tests. `cooling_tower_runs.tsv` holds the 165 rows of three campaigns at a cooling tower, digit for digit as the archive stores them, and `cooling_tower_forecast.tsv` the forecast as it was posted. `cooling_power_runs.tsv` holds what the fans and everything else took in the 24 rows of the later campaign, `cooling_fans_foretold.tsv` the forecast for them and for two other judges as it was posted, and `refinery_weather.tsv` the 24 hours of Detroit's air in which FORL's cooling tower stands. `refinery_year_weather.tsv` holds the airport's routine report for each hour of 2019, in tenths as printed, and `condensing_forecast.tsv` the forecast for the condenser in Qinshan as it was posted. `draught_foretold.tsv` holds the forecast for the two towers in Opole as it was posted. `cooling_tower_later.tsv` holds the other columns of those 24 rows and `cooling_tower_later_forecast.tsv` its forecast. `drum_levels.tsv` and `drum_forecast.tsv` hold the thin excerpt of a boiler's six runs and the forecast for them as it was stamped (section 6). `condenser_runs.tsv` holds the 55 rows of the condenser of the same plant and `condenser_forecast.tsv` its forecast, `coker_runs_forecast.tsv` that for two residues in a pilot coker and `coker_residues_forecast.tsv` that for six in another. `coker_charts.tsv` holds the 1,341 marks of that plant's charts, and 13 values that only a run's sum of 100 gives, labeled `rest`. `coker_cuts.tsv` holds the weights and densities of five cuts of one residue's liquids from two more charts. `air_cooler_runs.tsv` holds the 78 rows of its air cooler, six of them with the fan at rest, and `air_cooler_forecast.tsv` its forecast. `gas_turbine_hours.tsv` holds every tenth hour of a gas turbine's five years and `gas_turbine_forecast.tsv` the forecast for the last two. `cracker_catalyst_forecast.tsv` holds the forecast for Trecate's cracker, and `steam_if97.tsv` the coefficients for steam that IAPWS prints, which only the second calculation uses. `bio_bio_flows.tsv` holds the flows that FORL calculated from a thesis on a gas plant in Chile, with none of its tables. `mea_heat.tsv` holds 110 heats that calorimeters measured when monoethanolamine took up CO₂, and `mea_uptake.tsv` 50 rows of how fast it did so on a wetted wall. `amine_moves_inputs.tsv` holds the gas, the solvent and the heat that an amine plant in Norway was given in three tests, read off a paper's drawings minute by minute, and `amine_moves_forecast.tsv` the forecast for it as it was stamped, and `amine_moves_answers.tsv` what the plant then did. `preheat_fouling.tsv`, `preheat_resistance.tsv` and `coke_drum_wall.tsv` were read off charts, point by
point from their pixels. `wall_reference.tsv` and `condenser_reference.tsv` were written by FrankenSim. The files named `*_reference.tsv` are not data: SciPy scripts in `scripts/plant/` solve a
unit a second time and write them. The tests in `crates/forl-unitops/tests/plant_*.rs` read these files. No number is
typed into a test by hand.

A figure has one home. The website reads this folder for the refinery's process units, and this document reads the website's
files for the sulfur complex, which [`web/TWIN.md`](../web/TWIN.md) describes.

The archives of official statistics are different. No parser for them may be written before a fifth of the records has been
sealed away (plan §49.8, RC-20.1). Published papers are not covered by that rule.

## 6. Movement and the 3D scene

The units themselves are steady-state, with four exceptions: the delayed coker's drum cycle, the setpoint response of the crude column, the pressure and the water
level of a boiler, and an amine plant. Only the boiler and the amine plant have been compared with a plant (below). Three slow states have been too (RC-33.6): a catalyst that ages, tubes that foul, and the wall of a
coke drum that heats and is quenched. None of these three is at level 4: over time none follows its plant better than a plain guess.

`crates/forl-flowsheet/examples/plant_ninety_days.rs` plays ninety days of them. Each day the heater of the hydrotreater inside the refinery of
section 3 is set so that the diesel keeps its sulfur, and once a week the whole refinery is solved again. After ninety days it runs 1.8 K hotter. The two real preheat
exchangers stand beside it, since that refinery buys its feeds and has no crude unit, and give 2.0 and 1.8 MW less heat than clean ones would. A pair of coke drums fills and
empties every 34 hours; what touches their wall from the inside is invented. `scripts/e2e/rc_33_slow_state.sh OUT` runs it in whole and in half
steps, about 260,000 and 520,000 balances, and fails if the two differ by more than the script states.

A scene needs a state to draw. `crates/forl-flowsheet/examples/plant_state.rs` writes one for the refinery of section 3: a day in
24 steps of an hour, with 2,658 rows for each. Every hour a fifth of a percent less diesel comes in. Each row gives a number, its
unit, where it comes from and the level of the model behind it. The scene may draw only what is in that file, and it shows the
level. The website's exhibit of the reformer draws the four beds from it. No scene reads the rest yet.

| In the file | Not in it, and why |
|---|---|
| Every stream: flow, composition, temperature, enthalpy, and how much of it is gas | How much of the naphtha has boiled where, on its way through the exchanger before the first heater |
| The pressure of what leaves the twelve published units | The pressure between the others. Nobody has computed one |
| What happens along the way: 24 places in the reformer's beds and 21 along the furnace tube, each with the gas that crosses it, 11 in the hydrotreater's bed, both ends of each shift bed, every stage of both amine columns, and every stage of both product columns with its temperature, its pressure and what rises and falls from it | A plant's record of these places. The plants print what enters and leaves |
| Sizes that a source prints: the furnace tubes, the mass and density of each catalyst, how far the gas travels through each reformer bed | The columns' diameters and heights, and the reactors' shells. No source prints them. The pipe in the middle of a reformer bed is in the file, as invented |
| What the reformer's four heaters give and burn, and the exchanger before the first of them, level 1 (RC-33.66) | Their size, and the exchanger's |
| What each gas brings to the furnace, what the tubes take, and the flow, temperature and make-up of the gas in the stack | The furnace's and the stack's size, and so the speed of the gas in it. No source prints them |
| 24 steady states | What happens between two of them |

`scripts/plant/check_state.py` reads the file without FORL. It works out every balance again in exact fractions (2,640 of elements
and 528 of energy), looks up 1,560 printed figures in `figures.tsv`, and compares the levels with section 3.
`scripts/e2e/rc_33_state.sh OUT` writes the file twice, checks it, and plants 13 faults that the checks must find.

### A boiler's pressure, while it moves

When a boiler's fire drops, its pressure does not drop at once. The water and the steel give up heat, and some of the water boils without any fire. `forl_thermo_bridge::boiling::Vessel` calculates that from two balances (RC-33.86): a fixed volume
holds so many kilograms and so many joules, and at each instant one boiling temperature fits both. Steam leaves through the turbine's valve in proportion to the pressure.

A power station judged it. In 1987 Bell and Åström printed six runs of a 160 MW oil-fired unit in Malmö, 50 minutes each, in which either the fire, the feed water or the valve was moved up and down (TFRT-3192, Lund). The sizes come from that report and from another of 1998. The rule was
stamped before any pressure was read but that of one run, which was given up to set one number. The forecast was stamped next, and then the other five were read.

| Run | The pressure moves by, kg/cm² | FORL misses, in 100 of that | Allowed | It stays | The same without steel | It follows at once | With nothing set |
|---|---|---|---|---|---|---|---|
| Fire, low load | 4.93 | 9.4 | 25 | 100 | 62 | 463 | 26.3 |
| Fire, high load | 3.05 | 31.6 | 25 | 100 | 98 | 375 | 24.7 |
| Feed water, high load | 0.56 | 83.8 | 60 | 100 | 148 | 493 | 94.7 |
| Valve, low load | 2.70 | 31.2 | 35 | 100 | 80 | 428 | 44.2 |
| Valve, high load | 2.32 | 28.3 | 35 | 100 | 44 | 254 | 30.0 |

Movement is the root mean square about the mean. "With nothing set" takes the 300 °C that the report prints for feed water behind the economiser.

| Judgment | Verdict |
|---|---|
| 1. Both fire runs within 25 in 100 | fails, by the one at high load |
| 2. Foretold as large as measured, 0.8 to 1.25 times, and not shifted by more than 30 s | holds: 0.955 and 1.216 times, 0 s |
| 3. Both within 50 in 100 and nearer than all three guesses | holds |
| 4. Feed water at high load within 60 in 100 | fails |
| 5. Both valve runs within 35 in 100 | undecided: a few places in the drawings can be read two ways, and read against FORL the run at low load misses by 35.2 |
| 6. Steam goes with the pressure to a power between 0.8 and 1.2 | fails: 0.41 and 0.51 |
| 7. The library in Rust returns the stamped forecast, and its balances close | holds: all 1,800 samples to the last decimal of the forecast, and both balances to 1 part in 10¹² |
| 8. No byte of the refinery's day and year moves | holds |

So "Steam boiler, pressure over time" stands at level 3, and no unit has reached level 4.

- **The number that was set.** Feed water enters as if it had 240.8 °C. That was set on the run at low load in which the feed water moved, and even there FORL misses by 47 in 100. It is an effective temperature that stands for all that the economiser does.
- **One such temperature does not fit both loads.** That was seen afterwards and changes no verdict. At low load 230 °C would miss least in the fire's run, at high load 280 °C. More steel would do as much for the run at high load, 510 t in place of the printed 300. The runs cannot tell the two apart.
- **What the fire's runs prove** is how much heat the boiler stores for each bar, to about a fifth. They do not say how water and steel share it. A boiler without steel and with twice the water would pass too.
- **The feed water is the weak side.** There the pressure moves little, and the plant answers 90 s later than FORL.
- **The steam meter.** The authors corrected theirs by a term with the pressure. A meter that feels the root of the steam's density and is not corrected would show a power near one half, so the figures may show the meter as it was. Nothing here tests that.
- **Not all of it was blind.** When the rule was written, the authors' own fitted model was known from other papers. It is about a tenth calmer than FORL when the fire moves. In the valve's runs the pressure can be worked out from the steam flow, which had to be opened as a setting. Nobody did, but
  judgment 5 is not called blind for that reason.
- **How the drawings were read.** Five figures print the same measured curve beside five different models. Each sample was voted from the five, and where they did not agree on one place it is left empty or marked as unclear.
- **What is kept here.** The report may be downloaded for private study and not passed on. So the repository holds 255 levels of the moved flows in place of 4,200 samples (`drum_levels.tsv`), and each tenth value of the pressure beside the stamped forecast (`drum_forecast.tsv`). They repeat judgments 1 to 4
  and 6 with the same outcome, except that a shift in time cannot be seen in them.

### The water in its drum

The level in a boiler's drum does not tell how much water is there. Steam stands under the surface and in the tubes, and when there is more of it, it lifts the water. So the level rises when the fire grows, and it sinks when the fire goes out, although no water came or went.
`forl_thermo_bridge::drum::Drum` calculates it (RC-33.88). The same power station printed its level in the same runs. The one number that is set on this plant is RC-33.86's: feed water enters at 240.77 °C.

**The forecast failed.** The rule and the forecast were stamped before the level of any judged run was read. That law let the steam rise through the drum as bubbles do through a wide pool (Kataoka and Ishii, Argonne 1986). All five judgments fail:

| Judgment | Verdict |
|---|---|
| 1. Both fire runs within 35 in 100 of the level's movement | fails: 64.5 and 106.2 |
| 2. Foretold as large as measured, 0.75 to 1.33 times, and not shifted by more than 30 s | fails: 1.44 and 1.46 times, 0 and 50 s |
| 3. Nearer than four guesses in both fire runs | fails: water that swells as it warms is nearer in both |
| 4. The level bends up after more fire by half to double of what was foretold | fails: by 17 and 11 mm for each kg/s of oil, where 64 and 46 were foretold |
| 5. Both valve runs within 40 in 100, and nearer than the guesses | fails: 62.3 and 53.2 |

So that law is not in FORL. **What stands there** is the law of Åström and Bell (Drum-Boiler Dynamics, TFRT-7577, Lund 1998, equations 14 to 22). Its tubes and its circulation are the ones that the forecast had. In the drum it differs: what comes out of the tubes goes out through the surface at once, and cold feed water condenses some
of the steam that stands there. It was run only after the judgment.

| Run | The level moves by, mm | Foretold, and failed | The law in FORL | Weight of the water alone | Water that swells as it warms | The same behind a slow gauge |
|---|---|---|---|---|---|---|
| Fire, low load | 49.1 | 64.5 | 25.8 | 59.9 | 32.4 | 38.7 |
| Fire, high load | 67.7 | 106.2 | 73.0 | 69.8 | 68.7 | 65.0 |
| Valve, low load | 53.5 | 62.3 | 48.7 | 83.8 | 83.9 | 60.3 |
| Valve, high load | 51.4 | 53.2 | 26.1 | 39.2 | 46.6 | 30.7 |

The misses are in 100 of the movement, over all samples that could be read, after the best straight line is taken off. Whoever says that the level stays misses 100.

- **Why level 1.** Its authors call their equation 19 empirical and tried several forms on these very records. So a small miss here proves nothing, and at high load the law is not even nearer than the guesses. It would fail judgments 1, 2, 3 and 5 too.
  The stamped rule gives level 2 to a law that fails but that a second calculation returns. The row stands lower than that, because the law that was judged is gone.
- **What nobody could explain** is the fire's run at high load. Another steam flow, more steel or another way for the steam through the drum do not mend it.
- **Two versions.** The report's text says how long the steam stays in the drum (equation 20). The program in its appendix has a constant in that place, 600 kg of steam. With it the misses are 20.4, 70.7, 42.5 and 28.5. FORL follows the text, because the constant belongs to one boiler's pressure. That was
  decided before the text's own misses were known.
- **One run was not read.** The feed water's run at high load was to be told and not judged. Its page lies too crooked for the reader that the rule had fixed. The feed water's run at low load had been given up beforehand to choose between two ways for the cold. Even there the chosen law only came as near as the weight of the water, 21.8 against 22.9.
- **What is kept here:** each tenth level as it was read, beside what was foretold and the guesses (`drum_level_forecast.tsv`). They repeat judgments 1, 2, 3 and 5 with the same outcome. The failed law's code lies with the evidence, `evidence/RC-33.88/`, and nowhere else.

**In the refinery.** `examples/boiler_trip.rs` takes the fire from one of its boilers, whose sizes are borrowed from the power station. The water sinks by 207 mm within five seconds, and not a kilogram has left: the steam in the tubes has gone. With half of the fire it sinks by 90 mm. After five minutes it is 355 mm and 64 mm. Nobody measured
such a boiler. The law was made for 108 to 132 bar, and this one stands at 39.5.

**The refinery's steam main** can now be asked what happens when the boilers lose their fire (`crates/forl-flowsheet/examples/boiler_trip.rs`). In the usual hour the boilers make 41.3 of 55.5 kg/s, and the cracker, the hydrogen plant's furnace and the sulfur plant make the rest. Every valve stays as it is. A real refinery would shed users first.
Nobody printed how much water and steel this refinery's boilers hold. They get the power station's for each kilogram of steam, and also half and double of it.

| Size of the boilers | A tenth of the pressure lost after | Too cold for the hottest reboiler after | Half of it lost after |
|---|---|---|---|
| Half | 5.6 s | 21 s | 55 s |
| As the power station's, borrowed | 11.2 s | 41 s | 110 s |
| Double | 22.4 s | 83 s | 220 s |

The refinery's own boilers stay at level 1 for this, because their sizes are borrowed.

**Who has to give up steam?** `forl refinery trip` shuts off users until the others can go on (RC-70). A reboiler stops when the steam of its main condenses no warmer than it boils. The hydrogen plant stops when its steam no longer comes in
against the pressure of its tubes, at 30.5 bar, and is the first to go. Steam that is blown into an oil only gets less. Here somebody acts 20 seconds after the fire went out:

| Who gives up its steam, each with all above it | Steam still taken, kg/s | Lowest pressure in half an hour, bar | First of the others to stop | Is it enough? |
|---|---|---|---|---|
| Nobody | 55.5 | 10.3 | Hydrogen plant, after 30 s | No |
| The turbine's condenser | 39.8 | 14.2 | Hydrogen plant, after 37 s | No |
| The columns of the reformate | 34.9 | 16.2 | Hydrogen plant, after 42 s | No |
| The gas plant | 18.5 | 30.48 | Hydrogen plant, after 1,271 s | No |
| The crude towers | 16.0 | 33.0 | None | Yes |

- **Only the last step is enough.** Without the boilers 14.3 kg/s of steam remain. They carry the hydrogen plant, the cracker, the sulfur plant, the columns of the amine and the deaerator of the feed water. So the crude towers have to stop too.
- **There is half a minute for it.** With boilers of half the size it is 15 seconds, with double 60, and with 20 in 100 of Merey in the crude 29.6.
- **It counts for half an hour,** the length of the run. Large boilers hold the pressure up so long that it can still be above the limit then, and go below it later.
- **The order is FORL's own.** A refinery has one in writing, but none was found in print. First goes what only makes power, then what only parts products.
- **What is missing.** What a unit does once its steam is gone, the power that the turbine then lacks, and a flare for the gas that nobody takes any more.

`python3 scripts/plant/drum_reference.py --shed ANSWER.json` calculates such an answer again without FORL's code, from `forl refinery trip --json`. In four settings all numbers agreed within 5 parts in 100 billion, and the same users stopped.

`python3 scripts/plant/drum_reference.py --check` calculates the six runs from their levels without FORL's code and judges the excerpt. `scripts/e2e/rc_33_drum.sh OUT [RECORDS]` runs everything and plants three faults that it must find, and a fourth if the whole records are at hand.

### An amine plant, while it moves

An amine plant takes CO₂ out of a gas in one column and drives it out of the solvent again in another. When less gas comes, the first column feels it at once. The second goes on for a while, because the solvent in the pipes and sumps still
carries the CO₂ of before. `forl_unitops::amine::moving::Plant` calculates that (RC-33.90): two packed columns cut into cells, two sumps that mix, four pipes that do not, the exchanger between them and a boiling sump with a reboiler. CO₂ and heat are kept in every step.

| What it rests on | Where it comes from |
|---|---|
| CO₂'s pressure over monoethanolamine (MEA) | Four constants, fitted together to 75 pressures and 100 heats from laboratories. Another 87 pressures and 10 heats were left as a check |
| Heat that CO₂ sets free in it | The same four constants. In the fit they miss a heat by 4.1 kJ/mol on average, at 25 °C by 9.0 |
| How fast it crosses from gas to solvent | Fitted to 25 rates on a wetted wall, held against 24 others |
| Sizes, solvent and pipes | Printed for the CO₂ plant beside the refinery at Mongstad in Norway ([Montañés, Flø and Nord 2017](https://doi.org/10.3390/en10101527)) |
| How well the exchanger works | The one number set on that plant, on its case 1 |

**The forecast failed.** That plant judged it, in nine more settings at rest and in three tests of four to nearly seven hours. The rule was stamped on 27 December 2026 at 20:27:09 UTC, the forecast at 20:27:36, and then the CO₂ that the plant had driven out was read.

| Judgment | Verdict |
|---|---|
| 1. With less and with more gas FORL misses the CO₂ driven out by at most 40 in 100 of its movement | fails: 81.2 and 61.9 |
| 2. Foretold as large as measured, 0.8 to 1.25 times, and not shifted by more than 6 minutes | fails: the forecast would have to be multiplied by 0.68 and 0.66, and it comes 34 minutes too early and 6 too late |
| 3. Nearer than five simple guesses in both | fails: one stirred tank with all of the solvent misses by 47.0 and 39.8 |
| 4. Nearer over both tests than solvent that only travels, without any chemistry | fails: 72.2, where that guess has 64.0 |
| 5. With less solvent at most 40, and nearer than all six guesses | holds: 26.1, where the best guess has 34.6 |
| 6. Nine settings at rest within 8 in 100, and nearer than three guesses | fails by its second half: 3.2, where "the same heat for each kilogram" has 2.1 |
| 7. The library in Rust returns the stamped forecast, and CO₂ and heat are kept | holds: all 4,009 rows within a unit of the last decimal |
| 8. No byte of the refinery's day moves | holds |

So the row stands at level 2: a second calculation returns it, and a real plant does not. Whoever says that the product stays misses 100.

- **What came out right.** At rest FORL is 0.3 to 4.5 in 100 too low in every setting. When the solvent falls, the product goes with the reboiler's heat, and FORL gives its size and its minute. After the gas has fallen, plant and FORL settle on the same 0.71 kg/s.
- **What came out wrong is the way there.** When the gas fell, the plant went on driving out 0.80 kg/s, and its authors count 40 minutes before anything changed. FORL's product begins to fall after a quarter of an hour, and has settled when the plant's begins. When the gas rose, they count 20 minutes.
- **More or less solvent does not mend it.** That was calculated afterwards and changes no verdict. A plant with half as much solvent again would miss by 65 with less gas and by 94 with more. One with half of it would miss by 97 and 32.
- **The plant was not at rest when the records begin.** In the first five minutes it drove out 0.025 kg/s more than it took up in one test and 0.035 less in the other. FORL begins at rest, because nobody printed what went before. Whether that explains the misses has not been tested.
- **What the judgment can see.** Eleven invented plants went through the same program before the stamp, each unlike FORL's in one thing. It notices a quarter less solvent, uptake at a third of the speed, and 3.40 instead of 3.62 vol% CO₂ in the gas. It does not notice half of the packing's surface, 29 wt% of amine, 150 kW lost to the air, pipes that mix, or an exchanger that ignores the flow.
  None of the eleven follows the real plant through both gas tests: they miss by 65 to 97 in one and by 32 to 94 in the other. So one wrong number of that kind is not the whole cause. The temperatures along the columns were not compared.
- **Not all of it was blind.** A sentence with the capture in cases 6 to 10 was seen before the stamp, after FORL's numbers for them had been written down. That the product answers only after some ten minutes or more was known before FORL's sizes were typed in.
- **Too weak when it is hot.** Near 120 °C the law gives about a fifth less CO₂ pressure than was measured. Versions with five and six constants failed conditions that had been written down before.
- **The plant's own numbers disagree.** In case 1 the printed loadings carry about 0.73 kg/s of CO₂ through the solvent, and the flow meter behind the stripper read 0.95. FORL is judged by the flow meter.
- **The refinery's own amine units** still stand still. They use another amine and take out hydrogen sulfide.

`cargo run --release -p forl-flowsheet --example amine_moves` shows what happens when the gas, the reboiler's heat or the solvent falls by a fifth, starting from case 1. The CO₂ driven out has half of its way behind it after a quarter of a minute when the heat falls,
after 6 minutes when the solvent falls and after 103.5 minutes when the gas falls. The last one is no forecast for the test above. In case 1 the gas brings more CO₂ than the reboiler's heat can drive out, about 85 in 100 are taken, and with a fifth less gas the product sinks by 7 in 100 only.
In the test nearly all CO₂ is taken before and after, and FORL has half of the way behind it after 27 minutes, the plant after 69. `python3 scripts/plant/amine_moves_reference.py --check` calculates the plant a second time without FORL's code, and `--judge` repeats the judgment from the kept tables.
`scripts/e2e/rc_33_amine_moves.sh OUT` runs everything and plants three faults that it must find.

### The crude tower, tray by tray

The refinery in that file buys its feeds and has no crude tower, so the tower of section 3 has a file of its own, in the same format:
`crates/forl-unitops/examples/crude_tower_state.rs`, 24 hours with 1,890 rows for each. The first hour is the tower as printed. After that a fifth
of a percent more diesel is drawn every hour, which is invented. The residue loses as much, and the trays below that draw grow up to 2 K
warmer. No scene reads this file yet either.

| In the file | Not in it, and why |
|---|---|
| The condenser, 42 trays and 18 strippers' trays: temperature, the oil and steam that rise, the oil that falls, their heat | A diameter, a height, the distance between two trays. The paper prints none, and its flooding figures give no diameter either (see below). The tower on Leona crude has a copied size (RC-33.64) |
| 27 streams with 41 cuts each, and where each enters and leaves inside the tower. The paper prints the trays of all draws and returns, but not the feed's: 39 is read from a jump in the authors' computed temperatures | A chemical formula. A cut is a slice of the boiling curve, so this file balances kilograms, not atoms |
| The density of the vapor, as an ideal gas, and of the hot liquid, from a law for light oils (level 1) | The liquid that the vapor carries along, and the liquid that stands on a tray |
| 17 temperatures and 95% points and the residue's flow as the plant measured them, to draw beside the first hour | A measured flow between two trays. No plant has published one for this tower |

- **How much moves between the trays is the least certain part of it.** This tower has 24 to 28% more vapor than the authors' own simulation on
  the ten trays where their chart can be turned into tonnes. Nobody has measured it. With 30% more heat of vaporization, three times
  the law's stated error, about half of the gap closes and the measured temperatures still miss by 9 K (`crude_tower_reference.py --score`). So the
  plant's record cannot tell which of the two is right.
- **The tower has no width, although the paper prints ten figures that depend on it** (RC-33.16). They say how much capacity ten trays have left before
  they flood, by the authors' simulation (`tray_10_capacity_left` and others in `figures.tsv`). A flooding law turns the flows of a tray into the
  area it needs, and one area should then fit all ten. The test was written down before the law was chosen: foretell each tray from the other
  nine, and miss by less than half of what the average of those nine misses by, with the flows of both towers. The average misses by 10.1 points of
  flooding. Fair's chart misses by 8.7 to 10.8 with this tower's flows and by 4.9 to 8.1 with the authors', for trays 150 to 900 mm apart, one or two
  passes of the liquid, and with or without the surface tension. So the figures do not give a width. The widths that would follow run from 5 to 11 m:
  use none of them. `crude_width_reference.py --score` prints this. An equation for valve trays with a term of its own for the liquid might do better;
  no free print of one was found. RC-33.64 held the same law against towers that stand (section 3).
- **The density of the hot liquid** stands 0.2 to 3.4% above a table of 1937, from 38 to 259 °C. Above that there was nothing to compare it with, and
  the hottest tray reaches 353 °C.

`check_state.py` reads this file too. In place of atoms it adds up each cut over the tower, and kilograms and heat over every tray, condenser and
cooler, from the flows of its neighbours: 5,160 balances, each closed to 1 part in 10^14. `scripts/e2e/rc_33_crude_state.sh OUT` writes the
file twice, checks it, and plants 14 faults.

### A day of the refinery that starts from crude

`crates/forl-flowsheet/examples/crude_state.rs` (RC-33.62) writes the refinery of section 3 that starts from crude, with both towers tray by tray, the gas plant stage by stage, the naphtha's hydrotreater, and the fires on its own gas: 24 hours, 13,376 rows for each, 902 streams, places and machines.
It is the file for a scene of the whole refinery, and takes the place of the two above for that. The first one stays for the refinery whose units get their own plants' feeds, and the tower's own file stays because
its first hour is the plant's crude, which has thermometers to compare with.

Two things change during the day, and both are invented as a course of a day. Each hour a fifth of a percent less diesel is drawn from the crude tower, so the last hour has 60.1 t/h where the first
has 63.0. The oil goes on to the vacuum tower, the coker and the cracker, and the trays below the draw get up to 2.1 K cooler. The crude then comes to its heater at 233.9 °C instead of 234.3. And the cracker runs each hour as the plant in Burgas ran on another day: 24 dated
runs, with the riser between 544 and 550 °C and the dense bed between 681 and 717 °C. The runs are real and lie 7 to 56 days apart. That they follow each other by the hour is invented.

| In the file | Not in it, and why |
|---|---|
| Each of the 134 streams between units: flow, molecules, oils with their elements, heat, and how much of it is gas | The pressure of what leaves the towers, the coker and the cracker, and of the units that stand for a drum or a header, and the temperature of two mixtures that boil in part where they meet (`NAPHTHA.0`, `REFOIL.0`). Nobody has computed them |
| All 42 trays of the crude tower, the 18 of its strippers and the ten stages of the vacuum tower: temperature, pressure, the oil and steam that rise, the oil that falls, their heat and both densities, and on the 42 trays the surface tension of the liquid | The passes, weirs, holes or valves of a tray, and any size of the vacuum tower. Its stages are stages in equilibrium: the file does not say what stands there |
| The crude tower's width, its height and the distance between two trays, in the header: 5.92 m, 40.3 m and 0.61 m. They are a copy of towers that stand, level 1 (RC-33.64) | The sizes of the strippers, the drums and the heaters, and whether the tower is narrower at its ends |
| What moves inside both towers: draws, reflux, the pumparounds hot and cold, the strippers' steam and vapor, and all that passes the preheat train: 62 streams with both their ends | The ejectors. The network has no unit for them |
| The preheat train: 11 exchangers, each with four temperatures and the heat that passes, and the desalter between them with its water, its brine, the exchanger between both, and the salt on either side. The arrangement is FORL's own | The size of an exchanger, its shells, its dirt, and the desalter's size |
| What eleven heaters give, the crude tower's 73.6 and the vacuum tower's 18.6 MW in the first hour, and the boilers. What each burns of the refinery's own gas, its air, and the gas in its stack: how much, how hot and of what (level 1, RC-33.66, RC-33.70 and RC-33.72) | Their size and the stacks' |
| The wash of that gas stage by stage, the gases that meet, and the steam: who raises it and who takes it (level 1, RC-33.70) | The pipes, a flare |
| The sulfur plant (level 2, RC-60): how hot its furnace is, both beds with inlet, outlet and pressure, three condensers with their heat and their liquid sulfur, the air, what the tail gas holds, and what goes up the chimney. Since RC-68 (level 1) the unit behind it: bed, quench, absorber and regenerator with their pressures and temperatures, and what the gas holds behind the bed and behind the absorber | The size of the furnace, the beds and the condensers, the pit for the sulfur, how warm the walls are, and the unit's vessels |
| Where the heat comes from that used to be free (level 1, RC-33.89): the deaerator with its three waters and its steam, four exchangers with the temperatures of both sides, the coils in the crude heater and in the hydrogen furnace with the flue gas before and behind them, and every line of the site's balance at its border | The size of these exchangers, the coils and the deaerator, and what leaks |
| The steam's three mains and the turbine between them (level 1, RC-33.73): pressure, temperature and wetness of each main and behind the last part, which main feeds whom, the steam through and around each part, its power, and what the machines for gas leave of it. Its condenser (level 2, RC-33.82): tubes in a pass, passes, length, both diameters and surface, pressure, coefficient and condensate, and its water with flow, speed and both temperatures | The turbine's size and speed, the condenser's shell and how its tubes are arranged |
| Eight machines that move gas (level 1, RC-33.74), in 13 steps: how much gas, pressure, temperature and heat on both sides of each step, the power that it takes and the least that it could take, the heat for the cooler behind it, and in the header which streams each machine pushes | Their size, speed and casings, motors and gears, and the pipes between them and the units |
| Twenty-two pumps (level 1, RC-33.75, RC-33.77): how much liquid and how dense, both pressures, the head, the efficiency of pump and motor, the power of the shaft and from the wires, in the header which stream each pump lifts, and what the turbine gives beyond all of them. For the cooling water also the heat that it takes up | Their size, the pipes, how high the liquid goes, and the pumps inside the other units. The speed and the stages are the law's favourites and no real pump's |
| The cooling tower (level 1, RC-33.78): how much heat of each unit its water takes, water, air and weather of the hour, what evaporates, drops, is let go and is made up, the fans' speed and power, and what the turbine has left after them. The wet bulb and the air that leaves are at level 2 | How a real tower is divided into cells, its basin and pipes, its plume, and air coolers |
| The loop of propane (level 1, RC-33.83): how much it takes from each of the two cold places, flow, pressure, temperature, density, heat and share of vapor at its four corners, the machine's efficiency and electricity, the heat for the water, and what the turbine has left after it | The machine's kind, size and steps, drums between them, the exchangers' size, and what of the cold goes back to a feed |
| The naphtha's hydrotreater (level 1, RC-33.72): both exchangers, the charge heater, the bed's two ends, the cooler, the drum, and the 20 trays of its stripper with their heater and condenser. It works on a copy of the naphtha that the reformer gets, and the file names the original | What the bed would change, any size, and what the reformer would make without the vapor that the stripper takes |
| The exchangers in which the outlets of the reformer and the diesel's hydrotreater warm their feeds: four temperatures each, the heat that passes and how close the two come | Their size |
| The cracker: how much catalyst goes round, how much coke burns, the riser's outlet, the dense bed and the gas above it, its flue gas with all it holds | The riser's and the regenerator's size and how much catalyst they hold. The runs do not print them |
| The gas plant (level 1, RC-33.68): the 67 stages of its four towers with temperature, both flows, their heat and their densities, the drum, 24 streams inside with every molecule, and the heat of both reboilers, the condenser and five coolers | Any size, the trays, water, and the main fractionator that takes the wash oil back |
| The coke that the coker makes, as an hour's average | Which drum fills, and for how long |
| For every oil its density and the range in which it boils, where a source or a tower says so. For nine oils from the two crude towers how thick they run at 60 or 98.9 °C, with the two ends between which that lies (level 1, RC-33.85) | A color, and the viscosity of gas, naphtha, kerosene and of every oil from a reactor |
| 24 steady states | What happens between two of them |

**Two layers.** The refinery's books count molecules and elements to the last one, and a tower separates slices of a boiling curve in kilograms. So a product of a tower stands in the file twice: `TOWER/diesel` as the
tower lets it go, and `TOWER.4` as the refinery hands it on, cooled. Where the refinery knows a component only as a gas or only as a liquid, it hands it on with another product, and `moved_in` and `moved_out`
say how many kilograms that is. With them both layers weigh the same. Their heats use different records and different zeros. Summed over a whole tower they differ by at most 0.14% of the heat that warms its feed from cold, where 1% was allowed.

`scripts/plant/check_state.py` reads the file without FORL: 8,736 balances of elements and 1,248 of energy to the last unit, 10,056 over trays, stages, strippers, condensers, coolers, heaters and exchangers to 1 part in 10^9 of the smaller feed,
4,488 of single substances inside the gas plant, 576 over the naphtha's hydrotreater and its trays, 23,568 over the fires and the wash, 840 of the steam, 144 over the deaerator, 288 over the sulfur plant, 288 over the new exchangers and coils, 192 at the site's border, 480 over the turbine and 144 over its condenser, 1,728 over the machines for gas, 3,264 over the pumps, 648 over the cooling tower and 336 over the loop of propane, 6,240 printed figures, and the 192 values that come from the plant's dated runs. `scripts/e2e/rc_33_crude_day.sh OUT` writes the file twice, checks it, and plants 37 faults that the checks must find.

### A whole refinery's year

`crates/forl-flowsheet/examples/whole_site.rs` writes the network of Taranto in the same format, with one step that lasts a year: 839 rows. Its header says for each line whether its flow was printed, follows from the
others, is known only as a range, or is unexplained. No scene reads it yet.

| In the file | Not in it, and why |
|---|---|
| 185 lines between 53 boxes. `mass_flow` is a set of flows that balances in every box, beside the least and the greatest that fit, and the printed number | What a stream consists of. The drawing doesn't say, so there is no balance of elements or heat |
| 42 unexplained lines, open at one end | An explanation |
| Coordinates, height, outlet area and temperature of 15 chimneys, flares and vents, and the gas of five of them | Where the units and tanks stand |
| Power, steam, sea water, process water and instrument air of 18 users | Anything that changed within the year |

A line marked `range` carries one flow of many that fit. A scene may draw it, but not label it as known. `check_state.py` reads this file too: every box balances, every flow lies in its range, 274 printed numbers are
those of `figures.tsv`. The e2e script plants nine faults that it must find.

## 7. What this replaces

| Older version | What happened |
|---|---|
| The coker card `card:coker:l1:volk@1.0.0` | Removed on 2026-12-22. Its formula carried the name of a publication that does not contain it. On that publication's three refineries it missed by 10.7 wt% liquid, 8.0 coke and 2.8 gas on average. That was worked out before it was removed, and no output was kept |
| Equilibrium constants typed into the reformer tests | Kept there as arithmetic fixtures only. New cards take them from the gas data |
| The cracker card `card:fcc:l1:four-lump@1.0.0` | Removed on 2026-12-22. Its constants were tuned by hand, its riser had one temperature, and its oil always took 1,350 kJ/kg. At the four plant points it made about 10 wt% too much gasoline. That was worked out before it was removed, and no output was kept |
| The cracker card `card:fcc:l1:four-lump@2.0.0` | Replaced on 2026-12-23 by `@3.0.0`. Its 1 to 5% of excess oxygen counted oxygen beyond what the coke needs. Plants print oxygen as a share of the dry flue gas, and 2.8% on that scale is about 15% beyond the need. The field `excess_o2_frac` now means the plants' figure |
| The split of a coker's sulfur by the lines of 2002, `coker::sulfur_2002` | Removed from the library on 2026-12-24, the day it came (RC-33.56). It misses two residues of one pilot plant and eight of another, its own two among them. `coker::SULFUR` holds what was measured |
| The older coker, `DelayedCokerL1Card::solve`, as FORL's only model of what becomes of each element | Superseded on 2026-12-24 by `forl_flowsheet::coker` (RC-33.57). Numbers that no source prints decide there how much carbon and hydrogen each product gets (0.92, 0.78, 0.84 and 0.86, and 3.0 and 1.65 atoms of hydrogen per carbon). Its naphtha from Leona's residue holds 1.96 wt% of sulfur where the new unit gives 0.24. The yields are the same law in both. The card stays, because the parcel ledger, the slate examples and the plan's C0 chain run on it |
| The shares of a cracker's sulfur and nitrogen that go with the coke, 0.12 to 0.20 and 0.25 to 0.40, in an example and in tests of `forl_unitops::fcc` | Superseded on 2026-12-24 by `forl_flowsheet::cracker`, which holds measured ones, 0.0434 and 0.98 (RC-33.58 and RC-33.59). The older ones have no source beside them and are close to what trade articles say. They stay where a test only checks the books |
| The older cracker, `forl_unitops::fcc` with `FccL1Card` and its network kernel, as the cracker of a refinery | Superseded on 2026-12-24 by `forl_flowsheet::cracker::kernel` (RC-33.60). There the coke comes from the riser's kinetics and the bed has to follow. At real plants that bed runs away (RC-33.17 and RC-33.21). In the new unit the coke follows from the heat, with one fitted number. The older one stays for what the new one cannot do, a riser that answers to its catalyst and temperature, and because tests, examples and the plan's C0 chain run on it |
| Hydrogen, sulfur and nitrogen in the coke, 0.55, 0.45 and 0.60, in `CokeCompositionCard` | Replaced on 2026-12-24 by published averages, 0.435, 0.307 and 0.342 (RC-33.56). The older three had no source |
| The coker's decoking methane, `subpart_y_decoking_ch4_tonnes` | Removed on 2026-12-22. It was the equation that the EPA withdrew at the end of 2018, under the numbers of the present ones. `coker::decoking` holds the equations in force, about 18 times more methane for a 26 by 90 ft drum (`evidence/RC-33.1/NOTES.md`) |
| `ReformerCard`, `SmrCard`, the hydrotreater's one-temperature kernel, `AmineCard` and `AmineRegeneratorCard` in a network | Superseded on 2026-12-22 by `network::published`. The older kernels stay, because some 20 tests and examples check the network's bookkeeping with them. Their constants come from the caller and describe no plant (level 0) |
| Two invented formulas for one amount of hydrogen in the severity card (`reformer::severity`) | One of them removed on 2026-12-25 (RC-33.65). The card reported cubic feet of hydrogen per barrel from a formula with pressure in it and made its hydrogen by another without. It now reports what it makes. The element balances closed before and after |
| The reformer module `reformer_smith` | Split on 2026-12-22 into `reformer::severity` and `reformer::train`. Its solver is gone. It read a heat of 71,000 J per mole of hydrogen as 71,000 Btu per pound-mole of naphthene, 22% too small, used one hydrogen for every cracking step, and kept one temperature. Its other heat, 105 kJ per mole of hydrogen, had no source |
| A sulfur plant whose every stage converts what its caller says (`sru::ClausTrainCard`, `network::sulfur`), as FORL's only model of that unit | Superseded on 2026-12-28 by `forl_thermo_bridge::sulfur` and `forl_archetype::site::sulfur` (RC-60), where the free energies say it. The older kernels stay for the examples `sulfur_recovery` and `sulfur_treatment` and for callers with their own data |
| The sour water stripper's supplied removal curve, `SwsCard`, as FORL's only model of that unit | Superseded on 2026-12-22 by `sws::equilibrium` and `sws::column`. The card stays for callers with their own data |
| The crude column as one fractionation index per draw (`cdu`, `network::cdu`), as FORL's only model of that unit | Superseded on 2026-12-22 by `crude::cuts` and `crude::tower` for what a tower does. The older kernel stays, because it books salts, chlorine and traces in whole numbers and the networks run on it. Its splits come from the caller |
| A vacuum tower as a supplied carryover for each wash rate (`vacuum`, the crate's `WashZoneCard`), as FORL's only model of that unit | Superseded on 2026-12-23 by `crude::tower` for temperatures and compositions. The older kernel stays, because it books salts and traces in whole numbers. Its carryover comes from the caller |
| Cooling water's supply as wet bulb plus an approach (`cooling_water`), as FORL's only word on how cold the water gets | Superseded on 2026-12-23 by `cooling_tower` in `forl-flowsheet`. At 114 points of a real tower the older rule, fitted, misses by 8.9 K and the new one by 0.65 K, and at 22 points of a later campaign by 9.7 and 1.33 K. The older kernel stays, because it books the heat of the coolers and the networks run on it. Its approach comes from the caller |
| A gas plant's columns as a shortcut (`fug`, `kremser`), as FORL's only model of them | Superseded on 2026-12-23 by `light_column` and on 2026-12-25 by `gas_plant` in `forl-flowsheet` for what the columns do. The refinery from crude runs `gas_plant` since RC-33.68. The older kernels stay, because older networks and their tests run on them |
| Detroit's gas in the fires of the refinery from crude, and its dry gas, stabilizer vapor and tail gas as products | Replaced on 2026-12-25 by the refinery's own washed gas (RC-33.70). The older refinery of `plant_state` still burns Detroit's, and so does the comparison with Detroit |
| `examples/fuel_utilities.rs` with its fuel header, heater and flare, as FORL's only picture of a refinery's fuel | Superseded on 2026-12-25 by `own_gas` in `forl-flowsheet` (RC-33.70). All its numbers are invented. It stays because it checks the books of a flare, of relief gas and of bought gas, which the refinery from crude does not have |
| The first solver of the light columns, which went through one balance after the other, and its copy in `light_column_reference.py` | Removed on 2026-12-25 (RC-33.67). `staged` solves every column at once and finds the same numbers. The first one's last rows are in `light_column_rows.tsv` |
| Leona's residue as one component, with a boiling curve that ran straight from 520 to 900 °C | Replaced on 2026-12-24 by three pieces and the curve of `heavy_end` (RC-33.54). Test, example and second calculation all use the new one. What that moved stands in "A real crude in the network's components" |
| Numbers without a label | Since 2026-12-22 every number in the unit models carries one, and every example says at its head where its inputs come from. The next section counts them |
| "Native execution remains pending" in the contracts of `forl-unitops` and `forl-flowsheet` | Removed on 2026-12-22 from 30 paragraphs whose tests run in the whole suite |

### Which numbers are still invented

`python3 scripts/plant/check_labels.py` reads the label beside each number and fails when one is missing. The labels are
`published (source)`, `fitted (to what)`, `invented`, `exact` (arithmetic and definitions) and `solver` (step sizes and
tolerances). `--list invented` prints the places. On 2026-12-26 the unit models held 534 published numbers, 101 fitted (46 of
them the shape of the cuts' densities from 37 crudes) and 80 invented. 28 published ones went with the laws of oil cuts into `forl-thermo-bridge`, whose
modules name their sources in words:

| Where | Invented | What they are |
|---|---|---|
| `reformer/severity.rs` | 37 | Nearly the whole severity card: how octane, hydrogen, coke and light gas follow the target. `reformer::train` is the published model beside it |
| `coker.rs` | 16 | The carbon and hydrogen in the oils and the gas, how the gas splits, the drums' availability, and the cards' limits. The yields themselves are published |
| `fcc.rs` | 12 | How the regenerator burns, the hydrogen in the coke, the heat loss, and the limits of temperature and air |
| `reformer/train.rs`, `amine/equilibrium.rs`, `desalter.rs`, `coker/wall.rs`, `heater/flue.rs` | 9 | Limits of use chosen near the edge of the data, and a cap of 99% on what a desalter removes |
| `exhaust_boiler.rs` in forl-flowsheet | 2 | The smallest and the largest pinch that the law accepts |
| `heaters.rs` in forl-flowsheet | 2 | What a heater loses through its walls, and how warm its air is |
| `own_gas.rs` in forl-flowsheet | 1 | How much above a reboiler its steam condenses |
| `carbon_numbers.rs` in forl-flowsheet | 1 | The end of the heaviest cut that the law accepts |

The loop of propane stands in an example, and the 5 K between it and what it cools are invented too.

The label says where a number came from. It does not say that the number was copied without error: for figures from papers
`check_figures.py` looks at the page, and the tests compare the code with those figures.

## 8. Work items

The beads are under RC-33 in the tracker (`br show` gives each one). `docs/delivery/bridge_plan.md` holds the reasons and
the order, under gap G21.
