# Blind computation of the three columns

Computed from the specification alone, with my own Python program. All stages of a column are solved at once (Newton on temperatures and logarithms of flows).

## A. Sour water strippers

| Tower | NH3 left, ppm wt | H2S left, ppm wt | Bottom tray F | Top tray F | Steam leaving, kg per kg feed |
|---|---|---|---|---|---|
| 54A | 138.0 | 52.43 | 231.0 | 229.5 | 0.05049 |
| 63 | 668.1 | 207.6 | 239.7 | 223.6 | 0.00288 |
| 9 | 216.2 | 42.24 | **255.2** | **251.9** | 0.1118 |
| 58 | 4.000 | 0.1039 | 216.3 | 212.9 | 0.3464 |
| 47 | 0.3623 | 1.010e-9 | 222.7 | 216.4 | 0.2350 |
| 14 | 706.4 | 189.7 | 240.6 | 237.8 | 0.00361 (after the condenser) |

## B. DEA regeneration

Lost heat, from run 1's own readings: **0.1160** (0.116014). Per kg of solution: steam gives 302.0 kJ, warming takes 99.12, driving off the gases 48.15, the condenser 119.66.

| Run | Lean H2S | Lean CO2 | Reflux kg/kg | Top stage C | Reboiler C |
|---|---|---|---|---|---|
| 1 | 0.001023 | 0.01235 | 0.04567 | 113.5 | 125.7 |
| 2 | 0.0005089 | 0.01583 | 0.04301 | 113.0 | 126.8 |

## C. MDEA absorber closed with its regenerator

| Test | H2S in treated gas, ppm mol | CO2 in treated gas, mol% | Treated gas F | Rich solution F | Lean H2S | Rich less lean H2S | Rich less lean CO2 |
|---|---|---|---|---|---|---|---|
| a | 2.812 | 2.049 | 84.37 | 80.41 | 0.001548 | 0.09201 | 0.2076 |
| b | 2.206 | 1.918 | 86.20 | 84.44 | 0.001416 | 0.04882 | 0.1876 |
| c | 5.553 | 1.994 | 88.70 | 79.63 | 0.001429 | 0.04924 | 0.1677 |

Also: lean CO2 loading 1.4e-11, 2.1e-11, 1.8e-11; regenerator reflux 0.1062, 0.1146, 0.1156 kg/kg; reboiler 114.2, 115.2, 115.1 C; regenerator top stage 104.1, 106.8, 107.0 C.

## How well it closes

- Water, each gas and heat on every stage, and overall: 1e-11 relative or better in all eleven cases. Absorber and regenerator agree on the lean loadings to 1e-10.
- The solutions were put through a second, separately written scalar program (original units, bracketed roots for the speciation, numerical slopes for every heat). Balances, equilibria, efficiencies and the CO2 rate agree to 2e-9 or better. The one exception is pressure in A, 2e-6 to 3e-6, because 14.696 psi and 101325 Pa are not exactly equal.
- Three other starting points for each of absorbers a and b (lean solution held): five runs came back to the same solution, one did not converge. No second solution was seen. This was not finished for c.
- Steam properties: IAPWS SR1-86(1992), coefficients from memory, within 0.02% of three well-known points.

## Readings chosen

Where another reading was cheap, its result follows.

A
1. Pressure: the text says both "700 Pa per tray" and "lowest tray = top + 700 x number of trays". Taken literally: linear between those two ends, so slightly over 700 Pa between neighbours. With exactly 700 Pa between neighbours: 54A 137.7 / 52.27; 63 665.3 / 206.2; 9 215.2 / 42.08; 58 3.978 / 0.1027; 47 0.3609 / 9.58e-10; 14 705.7 / 189.6 (NH3 / H2S ppm).
2. Total pressure is the water's equilibrium pressure plus the gases actually in the rising vapor. If instead the liquid's own equilibrium pressures add up to the total: 54A 138.0 / 52.45; 63 661.4 / 204.2 (top tray 227.2 F); 9 216.4 / 42.34 (255.2 and 251.4 F); 58 3.994 / 0.1036; 47 0.3623 / 1.011e-9; 14 707.0 / 190.3.
3. v_eq = steam leaving the tray x p(gas) / p(H2O), over the liquid leaving that tray. The condenser is a full equilibrium stage. The blown-in steam carries no gas.
4. One kg of feed includes its gases. ppm at the bottom is per kg of bottom liquid.
5. Heat of solution is a property of each liquid at its own temperature, feed included; all four reactions count, and so does the 131.4/T term. Steam leaves a tray with the enthalpy of saturated steam at the tray's temperature.

B
6. "Dissolved gas x k" means all gas in the liquid, since the reactions start from the dissolved molecule. With only the molecular part: lost share 0.1602; run 1 0.001084 / 0.01301, reflux 0.04572; run 2 0.0005423 / 0.01656, reflux 0.04411.
7. Solution mass for the diluted amine concentration = amine + water on the stage, at 1030 kg/m3. Reflux and rich solution both enter the top stage. Pressure in the vapor as in 2.
8. In the lost heat, the gas in the rich solution is taken at 99.7 C and in the lean at 124.3 C, both undiluted. With a flat 12%: run 1 0.001031 / 0.01242, run 2 0.0005135 / 0.01592.

C
9. Stages are numbered from the top. The residence times fit only that: longest where the least solvent flows.
10. "Total loading" is H2S + CO2 without the bound acid. With the bound acid in it: lean H2S 0.001742 / 0.001599 / 0.001612 and H2S in the gas 3.058 / 2.408 / 6.064 ppm; CO2 in the gas changes by less than 0.001 mol%.
11. The gas rising into a stage is cooled or warmed to that stage's temperature at 38 J/(mol K), and gas dissolves at that temperature. With the inlet gas flow kept constant instead, temperatures move by 0.02-0.04 F and H2S by up to 0.005 ppm.
12. Ideal gas at 60 F and 1 atm for the flow; ppm and mol% on dry gas. Each stage carries only the solvent that has entered at or above it. Pounds of steam per gallon use 1030 kg/m3 for the solution.

## Doubts about the method

- **Tower 63 is almost out of steam.** Warming the feed takes over 90% of it, and only 0.003 kg per kg leaves the top. One percent more steam gives 664.3 / 205.1 ppm and moves the top tray by 0.9 F. The top-tray temperature also depends on reading 2.
- **H2S in tower 47 (1e-9 ppm) is no physical number.** Two percent more or less E changes it by about a factor of 1.9. Compare its order of magnitude only.
- **The NH3 + H+ constant** gives pK 9.72 at 25 C and 7.9 at 100 C, about 0.5 above the usual values (9.25 and 7.4, from memory). It may be offset by the volatility law it was fitted with. If the constant alone were put right, tower 9 would give 161 / 10.5 ppm instead of 216 / 42.2, so the H2S results lean heavily on it. Worth checking against the source.
- **Lost heat in B is a small difference of large numbers.** 1% on the measured overhead steam moves it by 0.004.
- **The rich DEA of run 1 enters slightly above its bubble pressure**: 201 kPa against 195 kPa on the top stage. The heat balance handles this, but some gas would already be free at the inlet.
- **MDEA regenerator, E = 1 for CO2 on all stages** strips CO2 to 1e-11, which no real tower does. The lean H2S does not suffer, but the lean CO2 loading must not be quoted. It is also inconsistent with E = 0.30 in B.
- **In the absorber, H2S does not fall steadily towards the top.** In test c the gas leaves stages 7 to 1 with 169, 10.4, 3.07, 5.39, 4.32, 7.09 and 5.55 ppm. The small upper solvent streams take up much CO2 (loading to 0.29) and give H2S back. The treated-gas H2S therefore depends on the CO2 rate and the solvent split as well as on the lean loading.
- **Left out of the absorber:** gas non-ideality at about 400 psia and the water the warmed gas picks up.
- **1030 kg/m3 is used at every temperature and dilution.** That is harmless only if the constants were fitted with the same density.

## Two further readings

Asked for after the tables above, computed with the same programs and still without sight of the other result.

### A with mole ratios

Efficiency law in moles of gas per mole of steam: ratio_out = ratio_in + E (p(gas)/p(H2O) - ratio_in), the entering ratio as it left the tray below, zero for the blown-in steam. Closure (a): actual gases in the vapor plus water's equilibrium pressure make the total. Closure (b): the liquid's own equilibrium pressures make the total.

| Tower | (a) NH3 ppm | (a) H2S ppm | (a) bottom / top tray F | (b) NH3 ppm | (b) H2S ppm | (b) bottom / top tray F |
|---|---|---|---|---|---|---|
| 54A | 141.8 | 54.00 | 231.0 / 229.5 | 141.7 | 54.00 | 230.9 / 229.3 |
| 63 | 736.0 | 231.9 | 239.7 / 225.2 | 735.7 | 232.1 | 239.4 / 219.8 |
| 9 | 235.0 | 46.25 | 255.2 / 251.9 | 235.1 | 46.32 | 255.1 / 251.3 |
| 58 | 4.167 | 0.1159 | 216.3 / 212.9 | 4.160 | 0.1155 | 216.3 / 212.2 |
| 47 | 0.3646 | 1.105e-9 | 222.7 / 216.4 | 0.3646 | 1.105e-9 | 222.7 / 216.0 |
| 14 | 719.7 | 193.4 | 240.6 / 237.8 | 719.3 | 193.7 | 240.2 / 237.0 |

### B with closure (b)

Everything else as in the main reading, lost heat 0.1160 included.

| Run | Lean H2S | Lean CO2 | Reflux kg/kg | Top stage C | Reboiler C |
|---|---|---|---|---|---|
| 1 | 0.0009364 | 0.01268 | 0.04581 | 109.5 | 125.7 |
| 2 | 0.0004553 | 0.01631 | 0.04316 | 109.6 | 126.8 |

### Closure

Water, each gas and heat close to 1e-12 or better on every stage in all 14 cases. The separate scalar program finds the balances to 2.4e-11 (its heats use numerical slopes) and the equilibria, efficiencies and pressure to 7e-13. Tower 14 under (b) converged only when started from its solution under (a). Tower 63 under (b) gives the same solution from two different starts.

### Which pressure closure is the better physics

Closure (a). The total pressure is the sum of what is actually in the vapor, and water, which meets hardly any resistance, is at equilibrium with the liquid. With E below 1, closure (b) contradicts that second statement: in run 1 the steam leaving a stage would have up to 1.15 times its equilibrium pressure over the liquid (tower 63: 1.13 times), and should condense until the stage is about 4 K warmer, which is (a). The two are the same where E = 1.

Closure (a) has a weakness as well. The liquid's own pressures add up to as much as 1.16 times the total in run 1 and 1.20 times in tower 63, so some gas should come out as bubbles, which the model leaves out. The truth probably lies between, nearer (a) the slower the gas is released. Run 1's overhead reading of 110.4 C is closer to (b) (109.5 C) than to (a) (113.5 C). One temperature does not settle it, since it depends on where it was measured, but it should be mentioned.
