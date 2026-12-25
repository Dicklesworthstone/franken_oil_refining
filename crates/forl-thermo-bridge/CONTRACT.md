# `forl-thermo-bridge` contract

Layer K (tier K1, pure kernel), codename Piperack / Gantry (§60.3, §55.3). Sole importer of `fs-thermochem` under L-4 confinement (`INV-OWN-01`).

## Charter

Typed extensive enthalpy terms (`FormationEnthalpy`, `SensibleEnthalpy`, `ResidualEnthalpy`) anchored to a declared §55.3 formation reference (`EnthalpyReferenceId`), guarding against mixed-reference arithmetic (`EnergyReferenceMismatch`) and integer overflow (`EnthalpyError`).

## Current status

Provisional K1 bridge: declared-reference extensive enthalpy terms, and property helpers that take their constants from the caller.

`gas` is the first link to FrankenSim's `fs-thermochem`, at the revision whose closure passed on both architectures (`evidence/BD-028`). `GasData::gri30` holds the 53 species of GRI-Mech 3.0 with their published NASA polynomials. It gives the gas of least Gibbs energy at a temperature and pressure, enthalpies with heats of formation, and Kp of any balanced reaction or its logarithm. It is an ideal gas: no solid carbon, liquid water or sulfur species. Outside 300 to 3000 K it refuses 106; an equilibrium that does not close refuses 107. Results are one-host (§55.2).

`water` gives boiling water and the steam above it: pressure or temperature, liquid density, and both enthalpies, from FrankenSim's IAPWS SR1-86(1992) equations. Its enthalpies are zero for the liquid at the triple point, so they must not be added to the formation enthalpies of `gas`. Outside the triple and critical points it refuses 106. `steam_j_kg` gives the enthalpy of saturated and superheated steam up to 800 °C from FrankenSim's IAPWS-IF97 (RC-33.40), with the same zero, and refuses 106 where there would be water or the dense fluid near the critical point. `tests/water.rs` compares both with the values that IAPWS prints.

`naphtha` gives the enthalpies of hydrogen and 20 hydrocarbon lumps up to C10 for the catalytic reformer, from 300 to 1000 K; outside it refuses 106. Hydrogen and C1 to C3 are FrankenSim's. The heavier ones are nine records of NASA's CEA data file, which FrankenSim's gas data lack. C9 and C10 continue the step from C7 to C8, and a naphthene is its aromatic plus the step from benzene to cyclohexane. For methylcyclohexane to toluene that is 2% more than NIST's data give (`tests/naphtha.rs`).

`reforming` gives the six gases of a steam reformer (CH4, CO, CO2, H2, H2O, N2) from 500 to 1400 K and 1 to 50 bar: heat capacity, enthalpy and Gibbs energy from the data of `gas`, and the viscosity, conductivity and diffusion of mixtures from FrankenSim's kinetic theory. Outside it refuses 106. `tests/reforming.rs` compares it with fits of measured values. Against NASA's at 800 to 1100 K, viscosity is within 5% and conductivity 1 to 19% low, except for steam, which is polar: 12 to 18% too viscous and 22 to 36% too conductive. Against the diffusion coefficients of Marrero and Mason (1972) at 1000 K, methane in nitrogen is right, methane in hydrogen 9% low, carbon dioxide in nitrogen 10% low and in steam 23% low.

`records` is the one heat law of a network (RC-33.12). A `HeatRecord` is a nine-term NASA polynomial with its heat of formation, or a heat capacity that rises along a line. `GasData::record` gives FrankenSim's gases; `hydrogen_sulfide`, `sulfur_dioxide`, `liquid_water` and `liquid` give NASA's CEA records of hydrogen sulfide (from 300 K), sulfur dioxide (300 to 1000 K), water and the hydrocarbon lumps as liquids (300 to 380 K); `propylene` and `graphite` (both from 300 K) stand for a coker's olefins and for its coke (RC-33.57); `butane`, `isobutane`, `isobutene`, `cis_2_butene`, `trans_2_butene` and `pentene` are a cracker's heavier gases, and `raised` gives a record more heat at every temperature (RC-33.60); `naphtha::vapor` gives the lumps as gases. `bound_in_fuel` prices the elements of an oil that has no molecular formula, from the heating-value law of Channiwala and Parikh. `caloric::CaloricCard::from_records` puts them on one reference for the ledger, and `CaloricPackage::temperature` finds the temperature that an enthalpy belongs to, within 1e-10 K. A search that does not end refuses 107. (Until RC-33.7 it could be off by 7e-8 K and gave an unfinished answer without a word. A bed that heats itself went back and forth between two such answers, and the refinery refused some amounts of diesel.) Outside a record's range everything refuses 106. `tests/records.rs` compares the records with a copy of NASA's rows, and `scripts/plant/heat_records.py --check` that copy with NASA's file.

`moist_air` gives air with its water at one pressure from 50 to 110 kPa and from 0.01 to 100 °C: the water it can hold, its enthalpy with vapor or mist, its wet bulb, and what drives heat and vapor out of water into it (RC-33.34). Saturation is `water`'s, the heats are those of `records`, and enthalpies count from liquid water at 0 °C. The four gases of dry air keep their heat capacity below the 300 or 200 K where their records begin. The gas is ideal. `Fill` is the transfer law of a cooling tower with its two numbers and its range of flows from the caller (RC-33.35). Outside its range everything refuses 106, and a search that does not end 107. `forl-flowsheet`'s test `cooling_tower` holds it against a second calculation from NASA's records, which agrees on 155 wet bulbs within 0.008 K.

`tube` gives the heat that passes from condensing steam through a tube into water (RC-33.36): liquid water from FrankenSim's IF97, R12-08 and R15-11 between 0.01 and 350 °C, Nusselt's film on a horizontal tube, Eissenberg's factor for a bundle, and Gnielinski's law inside, which `forl_unitops::fouling::preheat` uses for crude too. The laws are written again from FrankenSim's `fs-multiphase` and `fs-convection`, which are not linked. `forl-flowsheet`'s test `condenser` compares them at 55 points. `Crossing` is a piece of finned tube with water inside and air across it (RC-33.37), and `Fins` the conductance from the water's film to the air, with two numbers that are fitted to one cooler and the flows for which they hold. `mean_difference` is the logarithmic mean between two streams on both sides of a wall, from which `forl_flowsheet::train` counts its exchangers (RC-33.63). Outside a law's range everything refuses 106, and a temperature that does not settle 107.

`expansion` gives gas that is compressed, burns methane and expands (RC-33.39): its enthalpy and entropy with the data of `records`, the temperature after a change of pressure without losses, the methane that brings it to a temperature, what a given heat of methane adds and takes (`burned`, RC-33.41), and the flow through a choked nozzle. The laws are those of Morris's cycle (NASA TM 78653, 1978, equations 1 to 4, 15 and 16). The gas is ideal and burns completely. It works from 200 to 2,000 K. A record that begins at 200 or 300 K keeps its first heat capacity below that. Outside, or where there is too little oxygen, it refuses 106. `forl-flowsheet`'s test `gas_turbine` holds it against a second calculation from NASA's records.

`hydrocarbons` gives light hydrocarbons as real fluids (RC-33.42, RC-33.44 to RC-33.47): 40 substances from hydrogen to n-undecane, their boiling and dew points, the temperature at which a given part is vapor, the ratios between vapor and liquid, the split of a mixture into two phases, what a valve makes of it, the state in which a mixture holds a given heat, enthalpies above the ideal gases at 25 °C, the viscosity of the liquid, and O'Connell's efficiency of a tray. The equation of state of Peng and Robinson, the search for the stable phases and their split are FrankenSim's. The constants are those of the Python package `chemicals` 1.5.2, which names Yaws, the TRC and the VDI Heat Atlas as their origin. Among these 40 every interaction coefficient is zero. It works from 230 to 620 K. Boiling points, dew points and `holding` are given from 1 to 26 bar (`RANGE_PA`), where vapor pressures were compared with measured curves. A phase, a split and a valve are calculated up to 60 bar (`PHASES_PA`). Above 26 bar only the gas of one plant tests them, at 57 bar, because all critical pressures lie below 50 bar. Outside it refuses 106, and a boiling point that is not found refuses 107. Against measured curves the vapor pressures miss by at most 1.6%, except for two alkylcyclopentanes, n-propylcyclohexane (2.3% at 5 bar) and 1,2,4-trimethylbenzene (2.5% at 20 bar), 22 of them at 26 bar, and heats of vaporization by at most 2.0% of the CRC Handbook's, that of ethylcyclohexane by 2.7%. `tests/hydrocarbons.rs` holds this and a second calculation. Hydrogen and methane are far above their critical temperatures in all of this range, so nothing measured holds them there, and hydrogen has no viscosity as a liquid. Water is not in it.

`Hydrocarbons::with_cuts` knows more (RC-33.67): 13 gases and olefins of a cracker (`src/hydrocarbons/gases.rs`), and oils as narrow cuts. The gases' constants come from the same package. A pair with at least one gas that is no hydrocarbon has ChemSep's coefficient for this equation of state, from the package `thermo` 0.6.1. `petroleum::cuts` parts an oil's boiling curve into cuts of one Watson factor. A `Cut` boils between 300 and 700 K and has a gravity of 0.62 to 1.07 (RC-33.68); `tests/critical_points.rs` holds the laws against 51 hydrocarbons that boil between 301 and 616 K, and nothing measured is behind them above that. It has Lee and Kesler's critical data, the National Bureau of Standards' heats of 1929, and the acentric factor with which the equation boils where the cut boils. `partials` gives each substance's part of a phase's heat, and `stage` the straight lines with which `forl_flowsheet::staged` calculates. FrankenSim's equation takes at most 64 substances; more are refused with 106. `tests/gases.rs` compares every constant and coefficient with `gases.tsv` and `interactions.tsv`, and the fugacities of 120 pairs with an equation of state written in the test.

`petroleum` also has the heat, density and molar mass of an oil cut (RC-33.25), which `forl_unitops::crude::cuts` uses. Outside their ranges the laws refuse with 106.

BD-109 stays open: the PH flash for every substance, one enthalpy reference across a network, `ThermoScope` and recorded replay are not here.

    cargo test --locked -p forl-thermo-bridge --test gas --test water --test naphtha --test reforming --test records --test hydrocarbons --test gases

## Invariants

- `#![forbid(unsafe_code)]` (L-11).
- K1 Cx-free kernel: no IO, clock, RNG, or `asupersync`.
- Sole importer of `fs-thermochem` (`xtask lint deps` L-4).

## Determinism

C0 exact integer Joules for extensive enthalpy accounting on declared references.

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "thermo", paths = ["src/caloric.rs", "src/expansion.rs", "src/flash.rs", "src/gas.rs", "src/hydrocarbons.rs", "src/hydrocarbons/**/*.rs", "src/moist_air.rs", "src/naphtha.rs", "src/petroleum.rs", "src/records.rs", "src/reforming.rs", "src/solid.rs", "src/tube.rs", "src/vapor_pressure.rs", "src/water.rs"] },
]
```
