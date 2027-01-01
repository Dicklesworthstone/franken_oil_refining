# forl-stream

## What a stream holds (§14.4, §14.8, BD-054)

- Conserved, in whole units: seven elements of each cut in µmol, its ash in µg, and traces and salts of the whole stream in nmol. A defined species
  has µmol and a signed rest in nmol. Its atoms are derived from its formula.
- Mass is derived with pinned atomic weights in `i128` fg and never stored (INV-SP-13).
- `with_structure` adds what is known of a cut: refractory sulfur, basic nitrogen, four kinds of carbon, coke residue, asphaltenes, acid and ideal
  volume. Each account is known or not by itself, and `account` says so with `None`. What nobody measured is never zero.
- Accounts that contradict each other or the elements are refused with 105. For acids and oxygen that holds only of declared (synthetic) assays; for
  others the missing oxygen comes back beside the stream.
- `split` and `prolong_tbp` share out a cut of known structure by `forl_basis::cut::CutAmounts::split`, so every child keeps the bounds. What has no
  such children in whole units is `SplitError::NoChildren`.
- `mix` and `restrict_tbp` keep an account only if every part with that cut knows it. Feeds whose structure was checked by different atomic weights
  know nothing together.
- `part` takes slots and traces out of a stream with all that is known of them. The crude unit and the column use it, so acid moves with its cut.
  A unit that builds its products with `StreamInventory::new` hands on no structure: its products do not know it.
- `onto` puts a stream over another layout, slot by slot, with all that is known of its cuts. The crude slate uses it.
- `acid_number` is the acid by the mass, in mg KOH/g (§14.4). Whether real oils mix like that is not known (OPEN-SP-10).
- A stream of which no structure is known has the digest that it had before these accounts existed.
- No row can be written from outside. A species changes by a new inventory, which forl-balance admits only with its extents.
- `as_molecules` writes the material of a lump or a cut as defined species, and only with a composition that forl-balance's oracle has checked atom
  by atom. If the witness proves that there is none, it refuses 105 `molecular_realizability_failed` and the stream stays as it is (FE-35).
- An amount that leaves `i64` is `InventoryError::Overflow`, code 102, and never wraps.

Rows are stored sparse. The dense width of the plan (26,720 B for 209 components) is not what a stream takes.

## Exact element composition limits (§20.6, development slice)

`ElementQualitySpec` evaluates explicitly supplied maximum element mass
fractions over actual `StreamInventory` contents. Each
`ElementMassFractionLimit` names its element, passport and rational maximum.
Thus sulfur, nitrogen and represented metals are calculated from their actual
atoms and pinned atomic-weight contents, rather than from averaged properties
or supplied volume fractions. The complete denominator includes all defined
species, signed nanomole carries, attributed elements, trace/salt accounts and
ash mass. Ash is included as its represented mass; no unknown ash elemental
composition is inferred.

Limits admit element numbers 1–118 and fractions between zero and one. Ratios
are reduced by GCD and rows ordered by distinct passports. Empty specifications,
duplicate passports, invalid elements and invalid ratios refuse admission.
Multiple independently named constraints on one element may coexist. Empty
material returns `QualityError::EmptyProduct`, even under a 100% maximum.

The evaluator compares exact integer cross-products in checked u128. Equality
passes. No rounded ppm value enters a decision. Unsupported cross-product
domains return `ArithmeticOverflow`; source inventory/mass overflow and missing
occupied-element weights retain their `InventoryError`. This is an explicit
domain refusal, never a saturating pass or a floating fallback.

`ElementQualityReport` holds read-only per-passport results, exact element and
total masses, the inventory digest and the complete specification identity.
Its digest additionally binds layout and actual atomic-weight contents. A
failed check remains a report about the evaluated inventory, allowing a caller
to identify the binding quality constraint without mutating material.

These are supplied physical composition constraints, not registered ASTM
methods, laboratory observations, regulatory `SpecSet` editions, certificates
of analysis or product-release authority. Nonadditive properties such as RON,
RVP, viscosity or distillation have no interpretation in this element-only API.
The Refutas estimate below adds one bounded blend rule. Other nonadditive
properties and the method-observable layer remain separate work.

Eight regression sources cover exact boundaries, the mass/averaging distinction,
complete trace/ash/carry accounting, empty material, admission, canonical
identity, actual weight contents, layout errors and arithmetic domains. Their
integer and rational witnesses were independently calculated. Rust syntax and
source/API checks are available here; native execution requires an authorized
RCH worker or DSR build host:

    cargo test --locked -p forl-stream --test element_quality

## Inventory-bound Refutas viscosity (§14.9, §14.10, §20.6)

The public `blend` module estimates homogeneous Newtonian-oil kinematic
viscosity at one declared absolute temperature. A `CharacterizedStock` owns
its exact inventory and binds its complete material digest, actual atomic-weight
contents, supplied characterization source, temperature in millikelvin and
viscosity in cSt. A component index alone is never sufficient to reuse a
property after a reaction, receipt or draw. Admission is explicit supplied
model evidence; it does not establish that a physical sample meets the
homogeneous Newtonian-oil assumption.

`CharacterizedStock::split` delegates physical allocation to the existing
`StreamInventory::split` and returns every native allocation receipt. Each
child retains the homogeneous viscosity estimate but is bound to its actual
integer material and complete mass. Empty children preserve lineage; an
all-empty blend refuses. There is no public arbitrary inventory-rebinding
operation.

`RefutasCard` binds its supplied source, temperature, inclusive viscosity
domain and coefficients. For each stock it evaluates
`VBN = 14.534 ln(ln(nu + 0.8)) + 10.975`, weights VBN by actual complete
stock mass, and inverts the transform with
`nu = exp(exp((VBN - 10.975) / 14.534)) - 0.8`.
The implementation uses the existing deterministic math owner through
`forl-qty`, canonical input identities and compensated summation. Only
property weights use binary64; every material amount and reported mass remains
integer. Traces, salts, carries and ash all contribute to the mass basis.
Single-stock and equal-viscosity cases preserve the supplied viscosity exactly.
The result stays within the proven input-viscosity hull at floating rounding
boundaries. Nonfinite inputs, invalid logarithm domains, inconsistent
temperatures, duplicate input IDs and out-of-card inputs refuse.

The returned derived stock is usable in a subsequent homogeneous split or
blend, with lineage bound to the prior blend receipt. `BlendQuality` is an
estimated property tied to its inventory and model. `BlendGrade` applies
inclusive viscosity bounds at that same temperature. Exact element constraints
continue to use `ElementQualitySpec` on the resulting inventory; there is no
second sulfur, nitrogen or metals arithmetic path.

A 50/50 mass blend at 10 and 380 cSt gives approximately 42.1616537925 cSt.
A linear viscosity average would give 195 cSt. The regression source also
covers actual unequal grain allocations, complete trace/ash/carry mass,
composition constraints at a one-femtogram boundary, large integer masses,
stale profiles, temperature/domain failures, empty children, allocator errors,
canonical replay, successive blends and evidence identities.

Sixteen native regression cases run in the workspace suite, beside independent
numeric witnesses. On an authorized RCH/DSR worker:

    cargo test --locked -p forl-stream --test blend

This slice does not supply RVP/ethanol, RON/MON, RT-70J distillation, density,
volume shrinkage, temperature conversion, ASTM method passports, laboratory
observations, certificates or lifting authority.

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "stream_state", paths = ["src/blend.rs", "src/blend/**/*.rs", "src/energy.rs", "src/inventory.rs", "src/molecules.rs", "src/origin.rs", "src/origin/**/*.rs", "src/quality.rs", "src/rows.rs", "src/structure.rs", "src/tbp.rs", "src/transfer.rs"] },
]
```
