# Measured atmospheric-equivalent assays

`AssayRevision` admits absolute cumulative C, H, S, N, O, Ni and V in µmol,
ash in µg and organic chlorine in nmol at integral atmospheric-equivalent
TBP temperatures. The first reading is zero and all nine accounts are
nondecreasing. The measured endpoint may precede the end of the basis. An
optional independently measured open-ended residue carries additional accounts.
Summed sample totals must fit the physical stream's nonnegative i64 domain.
Each revision identifies its grade, batch or composite, method revision,
sampling, custody, source, rights declaration, evidence lane and temporal stamp.
Its digest covers all these fields and the sorted readings. The underlying
S0 stamp codec retains the actual collection, availability and recording times.

`AssayBook::select` resolves a named grade and batch with a valid instant and
both availability and ledger cutoffs. The latest visible release wins, with
recording time breaking release-time ties. Equally ranked conflicting revisions
refuse. Missing evidence returns the 212 assay remedy. Bare grades fail the
existing grade-token parser. Physical cutting checks both cutoffs and the half-open validity window again.
`cut_as_of` uses decision time as the physical instant. For retrospective work,
`cut_at` accepts a distinct physical instant and records it in the projection
identity. Reference-only material refuses transformation. The upstream source owner verifies the scope
of a supplied use grant. Synthetic inputs carry the synthetic-truth lane.

`cut_as_of` linearly interpolates each measured cumulative account within each
source interval. It passes equal integer weights for the 1 °C children to the
injected `ExactApportioner`. Every accepted allocation has the requested number
of nonnegative grains and exactly reconstructs its source total. Exact summation
restricts these children onto the 5 °C layout. A separate endpoint-tagged
pseudocomponent after the original roster carries the whole measured residue.
The digest includes the selected revision, layouts, cutoffs, fine allocations
and emitted rows. Inputs and output rows use strict integer C0 semantics.
No evaporation fit, inferred tail, REM completion, lot variability model or
durable schema is part of this measured-input path. BD-105 remains open.

## Contaminants (§15.5, BD-107)

`contaminants::ContaminantProfile` is what one source knows beside the nine accounts: the salts (NaCl, MgCl₂, CaCl₂), sodium, mercury, arsenic and silicon of
the whole crude in nmol, its water in µmol and its sediment in µg, and by temperature its acid, basic nitrogen and refractory sulfur in µmol. Nickel, vanadium
and organic chlorine are among the nine. A reading says whether it is an estimate.

- `AssayRevision::with_contaminants` makes another revision of it. Without a profile a revision and its cuts keep the digests that they had.
- What nobody measured is an error, 203, and never zero. So is a grade without a compatibility card.
- Each cut gets its acid as it gets its elements, one receipt for each interval. Two atoms of oxygen go with each acid, and one atom of nitrogen or sulfur with
  the other two, so no slot holds a part without its element. A measured crude can show less oxygen than its acids would take, because other acids take less
  and many pages give no oxygen. Its acid is then shared out by itself. In a synthetic crude that is 105.
- The acid number of a cut is its acid by its mass (`forl_stream::StreamInventory::acid_number`). `forl_unitops::cdu::assay::AssayedCharge::from_crude` puts all
  of it into a stream, and refuses a crude of which a contaminant is not known: a stream cannot say of a trace that nobody measured it.
- Not here: thresholds of presence for each contaminant (the screen counts every grade), and the split of a page's "salt as NaCl" into three salts.

    cargo test --locked -p forl-assay --test bd_107
    cargo test --locked -p forl-unitops --test bd_107_crude

## Whole-oil compatibility

`compat::WieheScreen` takes declared, evidence-identified whole-oil point
values in milli-SBN and milli-IN, plus the density in fg per ideal µL at 60°F.
For each grade revision it converts actual fg to a reduced rational ideal
volume in µL. Heel and ingress share an exact arithmetic scale derived from
their reduced denominators. Even sub-µL parcels remain present. Missing cards
and overflow of the checked u128 scale or weighted totals return typed errors.
Same-grade mass is summed before conversion. Reported amounts and margins
expose their reduced numerator and denominator.

A receipt compares `Σ(SBN × ideal volume)` to `max(IN) × total ideal volume`
using integer arithmetic. The screen includes every positive identified grade
throughout ingress. `assess_fill` takes only oil of known grades. `assess_with_rest`
takes a remainder too, with the grades that it can be of (§14.7), and answers with what holds
whatever the remainder is, or `Unresolved`. `admit_with_rest` admits only what is safe
whatever it is. An answer that rests on a made-up card says
`TOY` (`FillAssessment::card_origin`). The caller specifies a safety factor in thousandths and can distinguish
a marginal path from an incompatible one. An all-zero IN roster with positive
SBN has an explicit threshold-free margin.

Under uniform mixing at fixed relative ingress rates, the difference between
the weighted SBN sum and the IN threshold is affine in the fraction of the
cargo admitted. Its zero gives the exact entry or exit fraction of an
incompatible region. `assess_fill` returns this span, the opening and closing
mixtures and the worst verdict. It treats equality at a real fill point as
incompatible, and distinguishes an approached limiting value from a crossed
threshold. `admit_fill` accepts only paths clearing the declared margin and
retains the assessment on refusal. Separate chronological receipts use separate
paths. Simultaneous parcel order does not affect the result.

In the §20.3 synthetic example, loading the same heavy cargo into a light
heel first exposes 7.5 volume units, or 82.5 after the light cargo arrives.
The rule, its volume average and a refinery that met both loading orders are in US patent 5,871,634;
`forl-unitops` `tests/citations.rs` repeats that case.
This screen measures incompatible ingress. Deposited mass, residence-time
kinetics and calibrated real-crude predictions require separate models. A cracked
residue gets a card of its own, with its own revision. Native validation
requires the authorized RCH/DSR hosts:

    cargo test --locked -p forl-assay --test compat
    cargo test --locked -p forl-unitops --test citations loading_order
    cargo run --locked -p forl-unitops --example screened_crude

## Atmospheric D86 volume-recovery curves

`d86::D86VolumeTemperaturesF` accepts temperatures in degrees Fahrenheit at
0, 10, 30, 50, 70, 90 and 100 volume percent recovery. The API 1994 (Daubert)
correlation in §15.4 transforms the midpoint and the six adjacent temperature
differences. `D86ToTbp` retains raw temperatures, calculated TBP temperatures,
the nearest whole-degree Celsius TBP coordinates (ties to even), and the C1
computation class. Its digest distinguishes different source measurements
which round to the same grid. Input, correlation and quantized temperatures
must increase strictly. Cutpoints outside the basis or collapsing to the same
1 °C boundary refuse. So do a median above 600 °F and gaps wider than 100, 250, 250, 150 and 100 °F
in the intervals from 0 to 90%, the limits of procedure 3A1.1. The pinned deterministic logarithm and exponential come
from the existing `forl-qty` S0 math implementation.

`derive_revision` joins these coordinates with separately supplied cumulative
bulk, ash and bound-chlorine amounts at the same recovery points and an optional
measured residue. It checks rights, visibility and validity, links the retained
source method and correlation digest, then uses the measured revision constructor
and exact cutting path above. Volume percent alone supplies no elemental yield.
This path covers the project's §15.4 atmospheric D86 convention. Simulated
distillation and vacuum observations have their own input types and methods. Its known answer is ORC-05.

    cargo test --locked -p forl-assay --test d86

## D2887 simulated distillation

`simdist::D2887WeightTemperaturesF` accepts eight laboratory temperatures
in °F at 5, 10, 30, 50, 70, 90, 95 and 100 wt% recovered. The
`through_95` constructor admits a seven-point run when the final boiling
point was unreported. It stops at the 95% coordinate and preserves any
separately measured tail at that endpoint. The historical
API 1994 procedure 3A3.1 predicts the corresponding atmospheric TBP
temperatures on its volume-recovery grid. The median temperature passes
through directly. Each segment applies its own power law in °F. The method
admits the published 250–700 °F median range and the per-segment gap limits.
The 100% prediction is approximate. Procedure 3A3.1 defines the lowest
segment as 10% to 5% and omits the initial boiling point. See the
[API Technical Data Book public ballot, historical 3A3.1, pp. 3-17–3-19](https://eballotprodstorage.blob.core.windows.net/eballotscontainer/TDB-3_e1%20ballot%20draft.pdf#page=18).

For physical cutting, the caller supplies an independently measured atmospheric
IBP, exact cumulative accounts at each resulting temperature, and any
measured undistilled residue. These accounts determine material yields.
Physical volumes would require separate density information. The derived
revision retains the sampling, custody, rights, original method and temporal
constraints, and binds the observed temperatures and correlation identity.

    cargo test --locked -p forl-assay --test simdist

## Vacuum TBP normalization

`vacuum::VacuumTbpCurve` takes observed cut temperatures in absolute
millikelvin, absolute pressures of 2–760 mmHg, and the explicitly declared
Watson factor 12. It converts vacuum TBP observations to atmospheric TBP
using the Kelvin form of Maxwell–Bonnell (§15.4). The atmospheric endpoint
at 760 mmHg is the identity. A different Watson factor refuses until its
correction is qualified for sub-atmospheric distillation. Each observation
may carry a different operating pressure. Increasing atmospheric temperatures
and distinct nearest whole-degree Celsius slots are required in recovery order.
The curve retains the measured temperatures, pressure and Watson covariates,
unrounded atmospheric values, grid coordinates and exact cumulative accounts.

Cutting the resulting revision retains the measured residue, custody, rights,
source and upstream method. The conversion of a D1160 distillation to TBP is a
separate step, `d1160` below, and this normalization never applies it by itself. Its known answer is ORC-06.

    cargo test --locked -p forl-assay --test vacuum

## ASTM D1160

`d1160::Correction` tells how much wider a true boiling curve is than a D1160 distillation at 0, 10, 30 and 50 vol%, in K at 10 mm Hg. The equations are those of Edmister and Okamoto as Riazi
prints them (2005, eq. 3.34). They were read in the program pychemqt, not in the book. From 50 vol% on both curves are the same, and between the four shares the correction runs in straight lines.

- The distance between two points of the true curve is counted from the true point above, not from the D1160 point as the printed equation has it. Only so does the example of the book's table 3.13 come out: 200.9 and 142.5 °C from
  205 and 150. The printed form gives 146.6 for the last. The table was read in the program flowstead-engine.
- `of_d1160` takes the D1160 temperatures and `of_true` the true ones, both in K at one atmosphere. `to_true` and `to_d1160` convert a temperature at any share. Both use Maxwell and Bonnell's law for a Watson factor of 12.
- Below 10 vol% the published curve ends at a distance of 120 °F. Beyond it the true curve stays as much wider as there.
- Temperatures that do not rise are refused with code 105, and so without a code are values that are not finite and true points closer together than the equations allow (0.3 K between 10, 30 and 50 vol%).

    cargo test --locked -p forl-assay --test d1160

## Above the end of an assay

`heavy_end::HeavyEnd` is Riazi's distribution, x = 1 − exp(−(B/A)·((T − T0)/T0)^B), with T in K and x the share that has boiled. `fit` takes at least
four points of a measured curve and finds T0, A and B by least squares on the shares, with T0 between 150 K and the first point and B between
0.5 and 5. `through` keeps T0 and B and leads the curve through one more point. `share` is zero up to T0, and `kelvin` is its inverse.

Fewer than four points, a value that is not finite, a share below zero or of one and more, and a first point at or below 150 K are refused. So are temperatures that
do not rise and shares that fall, with code 105.

It is an extrapolation and not a measurement. It missed the limits that were set for the hidden cuts of 37 crudes (RC-33.52,
`docs/twin.md`), so nothing in this crate applies it by itself, and a revision never carries its result.

    cargo test --locked -p forl-assay --test heavy_end

## An assay's residue in pieces

`residue::divide` takes the last two cuts of an assay, its residue as a whole, a curve of the share that boils below a temperature, and the temperatures at which to divide. Each piece gets

- its volume from the curve, of which only the shape above the residue's beginning counts,
- its density from the last cut's Watson factor, at the middle of the piece,
- what it holds (sulfur, nitrogen, metals: whatever the caller names) from the straight line through the middles of the last two cuts. `beyond` gives these two alone.

The last piece is what is left. So the pieces add up to the residue in weight, in volume and in everything they hold.

A division that would leave a negative amount is refused with code 105, and so are cuts, residue and temperatures that do not follow one another. Values that are not finite, or not above zero where they
have to be, are refused without a code.

It is an extrapolation. On 36 crudes the sulfur of the next 50 °C was foretold within 9% of itself, on 37 their density within 0.0063 g/cm³, root mean square, and within the limits set before (10% and
0.010). The line leans low by 6.7% of the sulfur. Nothing has checked it further up, nor for nitrogen, hydrogen, metals or carbon residue (RC-33.54, `docs/twin.md`). Nothing in this crate applies it by
itself.

    cargo test --locked -p forl-assay --test residue

## A cut's molar mass and critical point

`characterize` holds three property-method cards (§54.7): Riazi and Daubert's laws of 1987 for the molar mass (g/mol), the critical temperature (K) and the
critical pressure (bar) of a narrow cut, from its boiling point (K) and its specific gravity at 60 °F. `PropertyMethodCard::of` works one out.

- They are for cuts that boil between 80 and 650 °F, with gravities of 0.62 to 1.04. Anything else is refused with code 106.
- Each card says by how much it misses 51 measured hydrocarbons, root mean square: 4.25%, 0.76% and 4.35%.
- Nothing here chooses between two laws. The refinery's towers take Lee and Kesler's critical data (0.90% and 4.2% on the same substances), and weigh their cuts
  by the same law as this card, bit for bit.
- The known answers are ORC-11's, which stays `Estimated` until two people have read two texts. The constants for the critical point were read twice, in
  the project's note and in the program pychemqt, which has them in °R and psi. The paper itself was not read.

## What goes in, what comes out, and what is refused

| In | Out | Kept | Class |
|---|---|---|---|
| cumulative accounts at whole °C, evidence, stamps | `AssayRevision`, `AssayBook` | every field is in the digest | C0 |
| a revision, a cutoff, a basis pair, an apportioner | `AssayCut` with one receipt for each account and interval | each account adds up to the assay's total, grain by grain | C0 |
| D86, D2887 or vacuum temperatures with accounts | a derived `AssayRevision` | the accounts; the source's method and the curve are in the digest | C1 |
| boiling point and gravity of a cut | a card's property | nothing is conserved | C1 |

| Code | When |
|---|---|
| 105 `attribute_inconsistency` | temperatures or shares that do not rise, a division that leaves less than nothing, or more acid, basic nitrogen or refractory sulfur than there is of its element |
| 106 `outside_validity_box` | D86, D2887, vacuum or a property card outside of the range of its method |
| 109 | a filter on another time axis, or on another world's. `forl-types` raises it |
| 112 `bare_grade_name` | a grade that is not written `grade:<slug>` |
| 203 `property_uncertainty_unknown` | nobody said how much of a contaminant there is, or a grade has no compatibility card (E-M1-11) |
| 212 `assay_missing` | no revision of this grade and batch is known at the cutoff. The remedy is the assay itself, which a lab request buys (`xtask lint fix-routes`) |
| 509 `derived_redistribution_prohibited` | something derived from a revision that is for reference only |
| 102 `apportionment_domain_exceeded` | the injected apportioner refuses a split. `forl-balance` raises it, and the error carries it unchanged |

Errors without a code are mistakes in the call, such as numbers that are not finite, points that fall on one degree, an initial boiling point that does not
fit its curve, or a revision used before it was available or outside of the time that it holds for. The integrated refusal of a look ahead (510 `assay`) is
BD-144's, which reads `available()` from the stamp.

    cargo test --locked -p forl-assay --test bd_105

## Two crudes in one tank

`crude::Crude` is a crude as a refinery takes it: cuts that boil one after another, each with weight, gravity, what it holds and, if it is a naphtha, its paraffins, naphthenes and aromatics, and a boiling curve by weight. `Crude::mixed` makes one crude of several by their shares of the weight.

- Weights, volumes and everything the cuts hold add up. So the mixture is ideal: no volume is lost, and no asphaltenes fall out. `compat` screens for the second.
- `Crude::with_sodium` gives a crude the sodium that its page prints for the whole of it. A mixture holds what its crudes held, and none is known if one of them has none.
- A crude with the share of one comes out to the last digit as it went in, and the order of the crudes does not matter.
- Crudes that were cut at other temperatures, or of which other things are known, are refused (105, `Unlike`, with the number of the first such cut). So are cuts that overlap or do not add up to 100. Shares below zero or that do not add up to one are refused without a code.

**No measurement supports this rule yet.** Twelve measured blends judge it in `tests/crude_blends.rs` (RC-33.84, `docs/twin.md`), for densities and yields only, and it missed them: yields by 1.8 wt% where 0.9 was allowed, densities by 0.018 g/cm³ where 0.002. The rule gives too much light naphtha and too little residue, 1.6 wt% each on average. Three of the samples seem not to hold what their label says, and the rule misses the others too.

    cargo test --locked -p forl-assay --test crude --test crude_blends

## How thick an oil runs

`viscosity` holds two rules and refuses to guess outside of what was measured.

- **One oil at another temperature:** `Measured` takes two or more measured points and follows the line of ASTM D341 between neighbors, from the first to the last and no further. It ends at 0.9 mm²/s, below which the line needs another form.
  `thins_like` puts the slope of one oil on the single point of another.
- **A mixture:** `mixed` adds up ln ln(v + 0.8) by weight (Refutas). It takes no part below 0.3 mm²/s, where the index soon has no value.
- **Parts that nobody measured:** `mixed_between` takes for each part the two viscosities between which it must lie, and gives the mixture's two ends and the middle by the index. Infinite is no end: the caller names one.
- A `crude::Cut` carries its viscosities at 60 and 98.9 °C where the page prints them, and `Crude::mixed` mixes them cut by cut.

`forl_stream::blend::RefutasCard` is the same rule with stock-keeping around it. `crates/forl-flowsheet/tests/oil_viscosity.rs` holds the two against each other to 1 part in 10^12.

**No measurement supports the rule for mixtures yet.** Nineteen measured mixtures of diesel and kerosene are thicker than foretold, by 13.8 in 100 where 3 were allowed, and a plain average is nearer. The 48 numbers of a second paper turned out to be calculated with the same rule (RC-33.85, `docs/twin.md`).

    cargo test --locked -p forl-assay --test viscosity --test mixtures

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "compatibility", paths = ["src/compat.rs"] },
  { name = "characterization", paths = ["src/characterize.rs"] },
  { name = "contaminants", paths = ["src/contaminants.rs"] },
  { name = "measured_assay", paths = ["src/revision.rs", "src/cut.rs", "src/d86.rs", "src/simdist.rs", "src/vacuum.rs", "src/d1160.rs", "src/heavy_end.rs", "src/residue.rs", "src/crude.rs", "src/viscosity.rs"] },
]
```
