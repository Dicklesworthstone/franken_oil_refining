# Stage 2 · G08 fork F1 (season core) · report saved by the lead

| Bead | br id | lines | children | structural |
|---|---|---|---|---|
| BD-158 | forl-warfull-kyu5 | 237 | — | none |
| BD-159 | forl-gym-4rne | 198 | .1, .2 | integration step; blocks on both children |
| BD-159.1 | forl-gym-1-48w8 | 185 | — | new; deps BD-140, BD-148, BD-158, BD-149 |
| BD-159.2 | forl-gym-2-j6wc | 204 | — | new; same plus BD-159.1 |
| BD-373 | forl-hsepolicy-p3f2 | 184 | — | none |
| BD-160 | forl-cards-jrlc | 163 | — | none |
| BD-161 | forl-stord-6pzu | 170 | — | none |
| BD-319 | forl-gymhandoff-ky3b | 177 | — | none |
| BD-162 | forl-reqs-l5wv | 190 | — | none |

## Plan inconsistencies
1. BD-159 "study-law refusals 701–714 fire on fixtures", but 705, 706, 712 are arena-side (BD-183, downstream) and the full
   rules for 704, 707, 710, 711 are BD-162/BD-160/BD-161 (downstream). BD-159 builds the gym-side check per code.
2. §60.3 lists `lab` among forl-gym's deps, but BD-354 (forl-lab scaffold) is not upstream of BD-159/BD-179. Suggest
   BD-179 → BD-354.
3. HSE verdict: §22.11 "an evaluator artifact (forl-gym, E)" vs §66.9 owner forl-events (`hse`) and BD-306's
   `forl-events::hse`. Adjudicator in forl-events, in-season evaluator in forl-gym, gate owner forl-events.
4. G-HSE-03's in-season arm key is never named; §70.17 maps unscoped G-HSE-03 to BD-373, G-HSE-03:fixture to BD-306.
5. `PositionMandateRef` appears only inside `PrimaryUtility::OwnerValue` (§37.8), yet W1 Planning (OperatingCash) carries
   FOIL-7. Default: the manifest declares the mandate for every battery where FOIL-7 applies.
6. `PositionMandate`'s home is §31.5 (Treasury, BD-243, later phase). Which crate owns the type at M1?
7. 704 subcase `avoidability_witness_missing` has no printed exit; default exit 3 (StudyLaw row default).
8. forl-calib (BD-131) is not upstream of BD-160; BD-160 proves a Missing slot scores at baseline by byte-identity.
9. forl-warrant's §60.3 deps are types, registry, claim; testing gym types needs a K1→K1 edge to forl-gym-contract or
   compile_fail doctests hosted in forl-gym-contract.
10. DC-SIS attempted move in the gym lane has no named refusal; guidance: 302 at the class-in-scope step.

## Open questions
- INV-WAR-13, INV-WAR-17, INV-WAR-19, INV-WAR-20 and the `ObligationQueue` type (§44.11) have no owning bead.
- OPEN-OWN-06 (due before BD-159 audience freeze): default LLM tool agents first, RL in the annex.
- BD-161: does a registry-attached critical trigger count as the escalation trigger that avoids 711? Default no.
- BD-319: a reply exactly at the deadline counts late under §25.4's class order?
- Child title format: normalise "BD-nnn.k · title" vs "BD-nnn.k title".
