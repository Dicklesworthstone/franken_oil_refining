"""After the answers: does the bed's equilibrium give plant B's carbonyl sulfide when the gas holds the carbon dioxide and hydrogen that plant B printed?"""
import sys
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[1] + "/scripts/plant")
import sulfur_reference as claus, tail_gas_reference as unit
hill = claus.Hill()
for water in (25.0, 35.0):
    for sulfide in (1.5, 3.0):
        for t in (560.0, 600.0, 640.0, 680.0):
            gas = {name: 0.0 for name in claus.GASES} | {"N2": 88.2, "H2": 5.6, "CO2": 6.2, "CO": 0.057, "H2S": sulfide, "H2O": water}
            of = hill.gas(unit.AMONG, gas, t, 1.06e5)
            dry = sum(of.values()) - of["H2O"] - of["H2S"]
            print(f"water {water:.0f} sulfide {sulfide} {t:.0f} K: COS {1e6 * of['COS'] / dry:.1f} CO {1e6 * of['CO'] / dry:.0f} ppm dry", flush=True)
