# forl-stream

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
The full blend-rule and method-observable layers remain separate work.

Eight regression sources cover exact boundaries, the mass/averaging distinction,
complete trace/ash/carry accounting, empty material, admission, canonical
identity, actual weight contents, layout errors and arithmetic domains. Their
integer and rational witnesses were independently calculated. Rust syntax and
source/API checks are available here; native execution requires an authorized
RCH worker or DSR build host:

    cargo test --locked -p forl-stream --test element_quality
