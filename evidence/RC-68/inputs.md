# Inputs: tail gas units tested for EPA's refinery sulfur plant standard (tests of 1974; compliance tests to 1982)

This file holds no measured result. Where a value exists but could be read as a result, it is named here and written only in covered.md.

Sources (full citation in source.md)
- V1 = EPA-450/2-76-016a, September 1976. "PDF n" is the page of the archive.org PDF.
- R83 = EPA-450/3-83-014, August 1983. "leaf n" is the archive.org page image number.

Status words: REPORTED = the report gives it as an operating figure of the tested plant (how it was measured is not stated). DESIGN = stated capacity. HYPOTHETICAL = the report's own typical case, no real plant. GENERIC = process description, not tied to a tested plant.
Every number was read on the page image unless marked "OCR only".
The two reports use the letters A, B, C ... for DIFFERENT plants.

## 1. The plants in V1, Appendix C

| Item | Plant B | Plant C | Plant E | Plant F |
|---|---|---|---|---|
| Tail gas process | Beavon (reduction, cooling, Stretford absorber) | SCOT (reduction, cooling, amine absorber), then incinerator | Beavon | Beavon |
| Claus capacity, DESIGN | two parallel trains, 100 LT/D each | one unit, 16 LT/D | two plants, 96 LT/D each | four Claus tail gases combined; capacity not given |
| Tail gas units | one per train | one | one per plant | one |
| Claus catalytic stages | not given | two | not given | not given |
| Sulfur feed during test, REPORTED | averaged 34.2 LT/D over three runs, "to each or both Claus train(s)" (Tests B1, B2); not given for Test B3 | averaged 11.1 LT/D | "No process data were available" | "No design or operating data are available" |
| Test dates | B1, B2: March 5, 6, 7, 1974; B3: July 10, Aug 8, Sept 24 (two runs), 1974 | Feb 14, 1974 (one run) | Dec 12, 1974 | Nov 6, 1974 |
| Tested by | B1 EPA; B2 refinery personnel; B3 Los Angeles APCD | Los Angeles APCD | Los Angeles APCD | Los Angeles County |
| Sampling point | stack effluent (table heading); Tables 4 to 6 name no incinerator | incinerator inlet (= outlet of the SCOT system) and incinerator outlet | stack effluent | stack effluent |
| Page | C.3 to C.4 (PDF 180, 181), C.10 to C.12 | C.5 (PDF 182), C.13 | C.6 (PDF 183), C.15 | C.6 (PDF 183), C.16 |

LT/D = long tons per day; 1 long ton = 1.01605 t (conversion by the transcriber).
Metric: 34.2 LT/D = 34.75 t/d; 11.1 LT/D = 11.28 t/d; 16 LT/D = 16.26 t/d; 100 LT/D = 101.6 t/d.

Load remarks
- Plant B ran well below design during B1 and B2 because of the oil embargo (V1 p. C.4).
- The August 8 and September 24 runs of B3 were made before and after an overhaul (V1 p. C.4).
- EPA's own test at the SCOT plant was invalidated because of operating problems; only the Los Angeles APCD test is used (V1 p. 9.17, PDF 166).

Problems in the inputs
- Plant B feed is ambiguous: the words "each or both" do not say whether 34.2 LT/D is one train or the sum, nor how many trains fed the sampled stack.
- EPA's Volume II (1978, section 2.2.3, OCR only) says the tested SCOT unit was "operating very near normal capacity"; V1 gives a feed of 11.1 against a capacity of 16 LT/D.
- It is not stated whether "sulfur feed" includes the SCOT recycle.

## 2. Claus feed for a HYPOTHETICAL 100 LT/D refinery plant (V1 Table 3-1, p. 3.6, PDF 35)

Not one of the tested plants. It is the only acid gas composition found in the pages read.

| Claus intake | vol. % |
|---|---|
| H2S | 89.9 |
| CO2 | 4.6 |
| Hydrocarbon, molar mass 30 | 0.5 |
| H2O | 5.0 |
| Sum | 100.0 (checked) |

Temperature 104 F (40.0 C); pressure 21.3 psia (146.9 kPa abs); flow 2028 SCFM. The reference state of "standard" is not given.
Sulfur check by the transcriber: at 60 F and 1 atm this flow carries 99 LT/D of sulfur, consistent with the title.
The same table also gives the Claus tail gas before and after incineration (composition, temperature, pressure, flow) and the assumed Claus recovery. These are HYPOTHETICAL, not measured, but could be read as Claus results, so they are only in covered.md, section 6.

## 3. What the reports say about how such units run (GENERIC)

- Reducing gas: fuel gas burnt substoichiometrically with air in an inline burner upstream of the reactor (Beavon, V1 p. 4.13, PDF 58). SCOT: hydrogen, or hydrogen and carbon monoxide mixtures (V1 p. 4.17, PDF 62); Figure 4-8 (p. 4.18, PDF 63) shows a line heater with fuel gas and air, and a separate reducing gas line drawn dashed.
- Catalyst: cobalt-molybdenum (V1 p. 4.13); cobalt/molybdenum on alumina for SCOT (V1 p. 4.17).
- Reactor conditions: "moderate conditions of temperature and pressure similar to those in the Claus plant" (V1 p. 4.13). No number given.
- After the reactor: low pressure steam generator, then a packed or tray cooling tower with circulating water; condensate to the sour water stripper (V1 Figure 4-8).
- SCOT solvent: di-isopropanolamine solution (V1 p. 4.19, PDF 64); DIPA or MDEA (R83 p. 4-9, leaf 30). Strength not given. Absorber drawn as a tray tower (V1 Figure 4-8).
- Regenerator: steam stripping; its off-gas goes back to the Claus unit (V1 p. 4.19).
- SCOT incinerator: about 540 C (R83 p. 4-9, leaf 30).
- Beavon absorber: Stretford solution, sodium carbonate with sodium vanadate and ADA (R83 section 4.2.2.2, OCR only). It is NOT an amine, and H2S becomes sulfur there, with no recycle to the Claus furnace.
- Figure 4-8 labels the absorber overhead "Sour gas to Claus unit". That contradicts the text of p. 4.19, where the absorber off-gas goes to the incinerator and the regenerator off-gas goes to the Claus unit. Follow the text.

## 4. Plants with compliance tests in R83 (Tables 5-1 and 5-2, p. 5-2, leaf 43)

Only the parent Claus capacity is given (DESIGN, Mg/D).
- Beavon: A 101.6; B 233.8; C 235.8; D 235.8.
- SCOT with incinerator: E 122.0; F 381.1; G 101.6; H 203.2; I 61.0; J 40.7.

Which table is which process comes from the text of p. 5-1 (OCR only). Test basis: three runs with EPA methods unless noted (p. 5-1, OCR only); E is the average of 20 runs from four tests; F used a state method. Load during the tests: not given.

## 5. Missing for a run of the tested plants (all "not given")

Acid gas composition, temperature and pressure of plants B, C, E, F and all R83 plants; sour water stripper gas; air rate or H2S/SO2 ratio; Claus furnace and converter temperatures; Claus tail gas flow and composition; fuel gas and air to the inline burner; hydrogen supply; reactor inlet and outlet temperature and pressure; space velocity; quench outlet temperature; absorber temperature, pressure and stages; amine type at plant C, strength, circulation, lean loading; regenerator duty; recycle flow and composition; incinerator temperature, fuel and air at plant C.

## 6. Values that exist but are kept in covered.md

Stack flow and water vapour in the stack; every gas analysis; the design emission basis of plants B, C and E; vendor guarantees; generic statements of what leaves the reactor and the absorber; the hypothetical Claus tail gas; generic Claus recovery figures; remarks on internal consistency of the results.
