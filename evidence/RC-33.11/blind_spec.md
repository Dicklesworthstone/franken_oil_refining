# Three columns to compute from their equations

SI units unless said otherwise. R = 8.314462618 J/(mol K). kelvin = (fahrenheit + 459.67) / 1.8. 1 psi = 6894.757 Pa; 1 atm = 14.696 psi = 101325 Pa;
1 lb = 0.45359237 kg; 1 US gal = 3.785411784 litres. Water 0.018015 kg/mol. "Loading" is moles of gas per mole of amine.
Water's vapor pressure and its enthalpies as boiling liquid and as saturated steam: IAPWS SR1-86(1992), or any steam table good to 0.1%.

## A. Sour water strippers

### Equilibrium: Wilson 1980 (EPA-600/2-80-067), T in degrees Rankine

n_a, n_c, n_s: moles of ammonia, carbon dioxide and hydrogen sulfide, in all their forms, per kg of solution. No carbon dioxide and no strong base here (n_c = 0).
h: moles of H+ per kg, a: free NH3 per kg, s: free H2S per kg. ln K(T) = A + B/T + C/T^2 + D/T^3 + E/T^4:

| Reaction | A | B | C | D | E |
|---|---|---|---|---|---|
| H2S = H+ + HS- | -293.88 | 683858 | -6.27125e8 | 2.5551e11 | -3.91757e13 |
| HS- = H+ + S-- | -657.965 | 1649360 | -15.8964e8 | 6.72472e11 | -10.6043e13 |
| H2O = H+ + OH- (product of the two) | 39.5554 | -177822 | 1.843e8 | -0.8541e11 | 1.4292e13 |
| NH3 + H+ = NH4+ | 1.587 | 11160 | 0 | 0 | 0 |

Charges: [NH4+] + h = [OH-] + [HS-] + 2 [S--]. Partial pressures in psia:

- p(NH3) = a exp(178.339 - 15517.91/T - 25.6767 ln T + 0.01966 T + (131.4/T - 0.1682) a + 0.06 n_s)
- p(H2S) = s exp(100.684 - 24.6254e4/T + 2.39029e8/T^2 - 1.01898e11/T^3 + 1.59734e13/T^4 - 0.05 a)
- p(H2O) = vapor pressure of pure water at T times the mole fraction of water, where every dissolved species (NH3, NH4+, H2S, HS-, S--, H+, OH-) counts as one.

Heat of solution: from the slopes of these laws with 1/T (van 't Hoff), for the gases going into solution and reacting. Molar masses: NH3 0.017031, H2S 0.03408.

### Column

Trays counted from the bottom. The feed falls on the top tray. Steam enters under the lowest tray. Total pressure falls evenly by 700 Pa per tray: pressure at the lowest tray =
top pressure + 700 Pa x (number of trays), and it runs linearly to the top pressure at the top tray. On every tray: water is at equilibrium; each gas follows one Murphree
vapor efficiency E, v_out = v_in + E (v_eq - v_in), where v is moles of that gas in the rising vapor per kg of feed and v_eq is what the steam leaving the tray would carry at equilibrium; water, gases and heat balance. The sensible heat of the gases is
neglected, heat loss is zero. The steam blown in has an enthalpy of 2.78e6 J/kg (on the scale where water at its triple point has none). Steam condenses
to warm a cold feed; that matters.
One kind of tower has a condenser instead of an open top: part of the overhead vapor condenses at a given temperature and at the top pressure, and all condensed water, with the
gases dissolved in it at equilibrium with the vapor that leaves, returns to the top tray.

Feed in US gal/min of water at 1 kg per litre; the concentrations are ppm by weight.

| Tower | Feed gal/min | Feed F | NH3 ppm | H2S ppm | Steam 1000 lb/h | Trays | Top pressure | E | Condenser |
|---|---|---|---|---|---|---|---|---|---|
| 54A | 50 | 224 | 215 | 417 | 1.4 | 5 | 6 psig | 0.343 | none |
| 63 | 94 | 214 | 767 | 1325 | 1.4 | 22 | 8 psig | 0.343 | none |
| 9 | 167 | 236 | 2150 | 2560 | 11.0 | 10 | 17 psig | 0.407 | none |
| 58 | 28 | 145 | 4400 | 2300 | 5.7 | 8 | 0.5 psig | 0.407 | none |
| 47 | 50 | 210 | 1000 | 2550 | 6.0 | 19 | 1.5 psig | 0.407 | none |
| 14 | 80 | 235 | 1200 | 2000 | 4.75 | 6 | 10 psig | 0.372 | 223 F |

**Wanted:** ammonia and hydrogen sulfide left in the water at the bottom, ppm by weight, for each tower; the temperature of the top and bottom tray for tower 9.

## B. Regeneration of a DEA solution

### Equilibrium

Total amine A in kmol/m3 of solution, with a density of 1030 kg/m3 and 0.10514 kg/mol. f: free amine; h: protonated amine (both kmol/m3). q_s = K_s f; q_c = (K_c f + K_b) f.

- H2S + Am = AmH+ + HS-: [HS-] = S q_s / (h + q_s), S = total H2S
- CO2 + 2 Am = AmH+ + AmCOO-: carbamate = C K_c f^2 / (h + q_c), C = total CO2
- CO2 + Am + H2O = AmH+ + HCO3-: bicarbonate = C K_b f / (h + q_c)
- charges: h = bound + [HS-] + carbamate + bicarbonate, where "bound" is strong acid that no steam drives off (given per mole of amine)
- amine: f + h + carbamate = A
- molecular H2S = S h / (h + q_s); molecular CO2 = C h / (h + q_c); pressure = concentration (mol/m3) / H, H = H0 exp(k (1/T - 1/298.15)) mol/(m3 Pa):
  H2S H0 = 1.0e-3, k = 2100 K; CO2 H0 = 3.3e-4, k = 2400 K
- ln K = a + b (1/T - 1/350): K_s 3.5541, 3339.4; K_c 4.4243, 7261.4; K_b 4.3943, 5641.7
- heat given off = R x (sum of extents x b + dissolved gas x k)
- vapor pressure of water over the solution = pure water's x moles of water / (moles of water + moles of amine)
- sensible enthalpy of the solution without gas: water's part as liquid water; amine's part c = 269 + 1.06 (T - 303.2) J/(mol K). Its change from (T1) to (T2) is what counts.

### Column

A reboiler (an equilibrium stage) and 12 stages above it. The rich solution falls on the top stage. Pressure linear from the reboiler to the top stage, values below.
H2S leaves every stage at equilibrium. CO2 gets a Murphree vapor efficiency E on the stages above the reboiler, 1 in the reboiler (moles in the rising vapor per mole of amine).
The condensed steam that falls from stage to stage dilutes the solution: use the diluted amine concentration at each stage. A condenser returns all the steam that leaves the top stage
as water at the condenser's temperature; the gases go out. The sensible heat of the gases is neglected. All per kg of solution without gas.

| Run | Amine wt% | Rich H2S | Rich CO2 | Rich solution C | Condenser C | Steam kg per kg solution | Lost heat | bound | E |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 24.2 | 0.0293 | 0.282 | 99.7 | 47.5 | 0.141 | 12% | 0.0098 | 0.30 |
| 2 | 35.7 | 0.020 | 0.234 | 101.6 | 47.8 | 0.140 | 12% | 0.0098 | 0.30 |

The steam condenses at 2.70 bar gauge and gives its latent heat there; the share "lost heat" never reaches the solution. Top stage: 0.9 bar gauge + 1 atm + 4 kPa. Reboiler: 30 kPa more.
"Lost heat" is rounded in this table; the unrounded value for the calculation is the share of the steam's heat that run 1's own readings leave over: what the steam gives, less what
warms the solution from 99.7 C to 124.3 C, drives the gases off (lean loadings 0.000932 H2S and 0.0127 CO2 at 124.3 C) and leaves in the condenser (0.0480 kg of steam per kg at 110.4 C,
condensed to 47.5 C). Compute it that way and report it. Use it for both runs.

**Wanted:** for each run the lean loadings of H2S and CO2, the reflux in kg per kg, and the temperatures of the top stage and the reboiler.

## C. MDEA absorber with its regenerator

### Equilibrium

As in B with 0.11916 kg/mol, no carbamate (K_c = 0), and every ln K raised by 1.2676 x (total loading) - 0.0864 x (A - 3), A in kmol/m3.
K_s: 2.9718, 2851.7. ln K_b = ln K_s + ln K1(CO2) - ln K1(H2S) - 0.715, with K1 the first dissociation constants of carbonic acid and hydrogen sulfide in water.
log10 K = a0 + a1 T + a2/T + a3 log10 T + a4/T^2 for association:

- CO3-- + H+ = HCO3-: 107.8871, 0.03252849, -5151.79, -38.92561, 563713.9
- CO3-- + 2 H+ = CO2 + H2O: 464.1965, 0.09344813, -26986.16, -165.75951, 2248628.9
- HS- + H+ = H2S: -11.17, 0.02386, 3279.0, 0, 0

Heat of K_b from its slope with 1/T. Amine's heat capacity 279 + 1.16 (T - 303.2) J/(mol K).

### Absorber

Equilibrium stages with thorough mixing, gas upward, solvent downward. The solvent enters at two or three heights. H2S in the gas leaves each stage at equilibrium with the liquid that leaves it.
CO2 dissolves at the rate r = k x (free amine, mol/m3) x (liquid on the stage, m3) x H_CO2 x (partial pressure in the gas leaving the stage - equilibrium pressure over the liquid), mol/s.
The rest of the gas does not dissolve. Gas heat capacity 38 J/(mol K) for all of the gas. No water passes to or from the gas. The pressure is the same on all stages.

Seven stages: trays 1-6 are stages 1 and 2, trays 7-12 are 3 and 4, trays 13-20 are 5, 6 and 7. Solvent enters on stages 1, 3 and 5. Liquid on a stage = solvent volume flow passing it
(at 1030 kg/m3) x residence time per tray x trays in the section / stages in the section.

| Test | Gas MMSCFD (60 F, 1 atm) | H2S mol% | CO2 mol% | Gas in F | Pressure psia | Solvent gal/min | Solvent in F | MDEA wt% | Share to stages 1 / 3 / 5 % | Residence s per tray, three sections |
|---|---|---|---|---|---|---|---|---|---|---|
| a | 22.0 | 0.43 | 2.99 | 59 | 432 | 72 | 74 | 36.2 | 36 / 64 / 0 | 6.7 / 2.9 / 2.9 |
| b | 14.09 | 0.31 | 3.08 | 60 | 393 | 70 | 79 | 32.4 | 39 / 61 / 0 | 6.5 / 2.9 / 2.9 |
| c | 14.16 | 0.31 | 3.02 | 60 | 393 | 70 | 77 | 32.25 | 11 / 24 / 65 | 20.3 / 7.1 / 2.9 |

### Regenerator

As in B: a reboiler and 10 stages, E = 1 for CO2 too. Its lean solution goes back to the absorber (cooled to "solvent in"), its rich solution comes from the absorber.

| Test | Rich solution enters F | Condenser F | Reboiler psia | Steam lb per US gal of solution |
|---|---|---|---|---|
| a | 204 | 88 | 22 | 1.5 |
| b | 205 | 87 | 23 | 1.55 |
| c | 204 | 93 | 23 | 1.55 |

Top stage 25 kPa below the reboiler. The steam gives its latent heat at the reboiler's pressure; none is lost.

Two factors hold for all three tests: bound = 0.0272 and k = 2.26e-4 m3/(mol s).

**Wanted:** for each test H2S (ppm) and CO2 (mol%) in the treated gas, its temperature and that of the rich solution (F), the lean loading of H2S, and rich less lean loading of both gases.
