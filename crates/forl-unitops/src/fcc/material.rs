//! Inventory-bound coke projection for the FCC's declared CHSN model.
//!
//! Floating kinetics propose a total coke mass. This module selects whole
//! material grains before combustion and retains every unused atom in the
//! hydrocarbon product. The thermal solve consumes this same projection.

use super::{
    DH_C_TO_CO_MJ_KG, DH_C_TO_CO2_MJ_KG, DH_H_TO_H2O_MJ_KG, ElementInventoryUmol, FCC_L1_CARD_ID,
    FccError, FccL1Card, FccStepInput, FlueGasUmol, N2_KG_MOL, O2_KG_MOL,
};
use forl_balance::IntegerApportioner;
use forl_basis::{ComponentIx, ExactApportioner, RecipientWeight};
use forl_stream::{AtomicWeights, ElementInventory, InventoryError};
use forl_types::Digest32;

pub(super) struct CokeMaterialBasis<'a> {
    weights: &'a AtomicWeights,
    feed: ElementInventoryUmol,
    feed_mass_fg: i128,
    carbon_umol_mass_fg: i128,
    hydrogen_umol_mass_fg: i128,
    coke_s_umol: i128,
    coke_n_umol: i128,
    coke_s_mass_fg: i128,
    coke_n_mass_fg: i128,
    grain_bound_fg: i128,
}

pub(super) struct CokeProjection {
    pub hydrocarbon_products: ElementInventoryUmol,
    pub burned_coke: ElementInventoryUmol,
    pub flue_gas: FlueGasUmol,
    pub coke_mass_fg: i128,
    pub air_oxygen_mass_fg: i128,
    pub kinetic_coke_target_floor_fg: i128,
    pub coke_mass_residual_fg: f64,
    pub coke_mass_quantization_bound_fg: f64,
    pub coke_burn_kg_s: f64,
    pub air_required_kg_s: f64,
    pub heat_generated_kw: f64,
}

impl<'a> CokeMaterialBasis<'a> {
    pub fn new(
        input: &FccStepInput,
        weights: &'a AtomicWeights,
        feed_mass_fg: i128,
    ) -> Result<Self, FccError> {
        let carbon_umol_mass_fg = element_mass(weights, 6, 1)?;
        let hydrogen_umol_mass_fg = element_mass(weights, 1, 1)?;
        // Oxygen is a required input to this combustion model even when the
        // hydrocarbon feed itself contains no oxygen.
        element_mass(weights, 8, 1)?;
        let coke_s_umol = split_fraction(input.feed_s_umol, input.s_to_coke_frac, "s")?;
        let coke_n_umol = checked_mul(
            split_fraction(input.feed_n_umol / 2, input.n_to_coke_frac, "n-pairs")?,
            2,
        )?;
        let coke_s_mass_fg = element_mass(weights, 16, coke_s_umol)?;
        let coke_n_mass_fg = element_mass(weights, 7, coke_n_umol)?;
        let grain_bound_fg =
            checked_add(carbon_umol_mass_fg, checked_mul(hydrogen_umol_mass_fg, 4)?)?;
        Ok(Self {
            weights,
            feed: ElementInventoryUmol {
                c: input.feed_c_umol,
                h: input.feed_h_umol,
                s: input.feed_s_umol,
                n: input.feed_n_umol,
                o: 0,
            },
            feed_mass_fg,
            carbon_umol_mass_fg,
            hydrogen_umol_mass_fg,
            coke_s_umol,
            coke_n_umol,
            coke_s_mass_fg,
            coke_n_mass_fg,
            grain_bound_fg,
        })
    }

    pub fn project(
        &self,
        card: &FccL1Card,
        input: &FccStepInput,
        kinetic_coke_fraction: f64,
    ) -> Result<CokeProjection, FccError> {
        // These are exact floors of the supplied binary64 model fractions
        // multiplied by integer masses, including inventories above 2^53.
        let target = floor_fraction(self.feed_mass_fg, kinetic_coke_fraction)?;
        let hydrogen_target = floor_fraction(target, card.coke_h_mass_frac)?;
        let non_carbon_target = checked_add(
            hydrogen_target,
            checked_add(self.coke_s_mass_fg, self.coke_n_mass_fg)?,
        )?;
        if non_carbon_target > target {
            return Err(FccError::MaterialInfeasible {
                detail: "coke hydrogen and deposited sulfur/nitrogen exceed kinetic coke mass",
            });
        }
        let carbon_target = target - non_carbon_target;
        let coke_c = carbon_target / self.carbon_umol_mass_fg;
        // Four H atoms make two H2O molecules and consume one whole O2.
        let hydrogen_quantum_fg = checked_mul(self.hydrogen_umol_mass_fg, 4)?;
        let coke_h = checked_mul(hydrogen_target / hydrogen_quantum_fg, 4)?;
        if coke_c > self.feed.c || coke_h > self.feed.h {
            return Err(FccError::MaterialInfeasible {
                detail: "kinetic coke composition exceeds actual feed carbon or hydrogen",
            });
        }
        let burned_coke = ElementInventoryUmol {
            c: coke_c,
            h: coke_h,
            s: self.coke_s_umol,
            n: self.coke_n_umol,
            o: 0,
        };
        let hydrocarbon_products = ElementInventoryUmol {
            c: self.feed.c - coke_c,
            h: self.feed.h - coke_h,
            s: self.feed.s - self.coke_s_umol,
            n: self.feed.n - self.coke_n_umol,
            o: 0,
        };
        let coke_mass_fg = material_mass(self.weights, burned_coke)?;
        let retained_mass_fg = material_mass(self.weights, hydrocarbon_products)?;
        if checked_add(coke_mass_fg, retained_mass_fg)? != self.feed_mass_fg
            || coke_mass_fg > target
        {
            return Err(FccError::MaterialInfeasible {
                detail: "coke projection does not close the exact feed mass",
            });
        }
        let shortfall_fg = target - coke_mass_fg;
        if shortfall_fg >= self.grain_bound_fg {
            return Err(FccError::MaterialInfeasible {
                detail: "coke projection exceeds the declared atom-grain bound",
            });
        }

        // The existing exact allocator chooses material pairs; no integer
        // inventory is converted to f64 to select a species quantity.
        let co = checked_mul(
            split_fraction(coke_c / 2, card.mode.co_fraction(), "co-pairs")?,
            2,
        )?;
        let co2 = coke_c - co;
        let h2o = coke_h / 2;
        let so2 = self.coke_s_umol;
        let o2_stoich = checked_add(checked_add(co2, co / 2)?, checked_add(h2o / 2, so2)?)?;
        // The mode gives oxygen as a share of the dry flue gas. All air comes with its inert part, counted as nitrogen.
        let share = card.mode.excess_o2_frac();
        let inert = (1.0 / card.air_oxygen_mass_frac - 1.0) * O2_KG_MOL / N2_KG_MOL;
        let burned = checked_add(coke_c, checked_add(so2, self.coke_n_umol / 2)?)?;
        let dry = burned as f64 / o2_stoich.max(1) as f64 + inert;
        let over_the_need = share * dry / (1.0 - share * (1.0 + inert));
        let o2_excess = split_fraction(o2_stoich, over_the_need, "excess-o2")?;
        let air_o2_in = checked_add(o2_stoich, o2_excess)?;
        let flue_gas = FlueGasUmol {
            co2,
            co,
            h2o,
            so2,
            n2_from_coke: self.coke_n_umol / 2,
            o2_excess,
            air_o2_in,
        };
        let flue_elements = ElementInventoryUmol {
            c: checked_add(co2, co)?,
            h: checked_mul(h2o, 2)?,
            s: so2,
            n: checked_mul(flue_gas.n2_from_coke, 2)?,
            o: checked_add(
                checked_add(checked_mul(co2, 2)?, co)?,
                checked_add(
                    h2o,
                    checked_add(checked_mul(so2, 2)?, checked_mul(o2_excess, 2)?)?,
                )?,
            )?,
        };
        let oxygen_atoms_umol = checked_mul(air_o2_in, 2)?;
        if flue_elements.c != burned_coke.c
            || flue_elements.h != burned_coke.h
            || flue_elements.s != burned_coke.s
            || flue_elements.n != burned_coke.n
            || flue_elements.o != oxygen_atoms_umol
        {
            return Err(FccError::MaterialInfeasible {
                detail: "coke combustion does not close the exact CHSNO ledger",
            });
        }
        let air_oxygen_mass_fg = element_mass(self.weights, 8, oxygen_atoms_umol)?;
        let coke_burn_kg_s = mass_rate(coke_mass_fg, input.step_seconds)?;
        let air_required_kg_s =
            mass_rate(air_oxygen_mass_fg, input.step_seconds)? / card.air_oxygen_mass_frac;

        // This preserves the card's supplied C/H LHV law. Sulfur oxidation is
        // included in O2 demand but has no invented combustion-heat constant.
        let carbon_to_co2 = mass_rate(
            checked_mul(co2, self.carbon_umol_mass_fg)?,
            input.step_seconds,
        )?;
        let carbon_to_co = mass_rate(
            checked_mul(co, self.carbon_umol_mass_fg)?,
            input.step_seconds,
        )?;
        let hydrogen_to_water = mass_rate(
            checked_mul(coke_h, self.hydrogen_umol_mass_fg)?,
            input.step_seconds,
        )?;
        let heat_generated_kw = 1_000.0
            * (carbon_to_co2 * DH_C_TO_CO2_MJ_KG
                + carbon_to_co * DH_C_TO_CO_MJ_KG
                + hydrogen_to_water * DH_H_TO_H2O_MJ_KG);
        if !air_required_kg_s.is_finite() || !heat_generated_kw.is_finite() {
            return Err(FccError::InvalidCard {
                detail: "projected FCC air or combustion heat rate is non-finite",
            });
        }
        // Advance one representable float so the displayed bound is never
        // rounded down. The integer shortfall was already checked above.
        let displayed_bound = self.grain_bound_fg as f64;
        Ok(CokeProjection {
            hydrocarbon_products,
            burned_coke,
            flue_gas,
            coke_mass_fg,
            air_oxygen_mass_fg,
            kinetic_coke_target_floor_fg: target,
            coke_mass_residual_fg: shortfall_fg as f64,
            coke_mass_quantization_bound_fg: f64::from_bits(displayed_bound.to_bits() + 1),
            coke_burn_kg_s,
            air_required_kg_s,
            heat_generated_kw,
        })
    }
}

fn checked_add(a: i128, b: i128) -> Result<i128, FccError> {
    a.checked_add(b)
        .ok_or(FccError::Inventory(InventoryError::Overflow))
}

fn checked_mul(a: i128, b: i128) -> Result<i128, FccError> {
    a.checked_mul(b)
        .ok_or(FccError::Inventory(InventoryError::Overflow))
}

fn element_mass(
    weights: &AtomicWeights,
    atomic_number: usize,
    umol: i128,
) -> Result<i128, FccError> {
    let mut elements = ElementInventory::default();
    elements.atoms_nmol[atomic_number] = checked_mul(umol, 1_000)?;
    weights.mass_fg(&elements).map_err(FccError::Inventory)
}

fn material_mass(
    weights: &AtomicWeights,
    material: ElementInventoryUmol,
) -> Result<i128, FccError> {
    material.mass_fg(weights).map_err(FccError::Inventory)
}

fn mass_rate(mass_fg: i128, step_seconds: f64) -> Result<f64, FccError> {
    let rate = (mass_fg as f64 / 1.0e18) / step_seconds;
    if !rate.is_finite() || rate < 0.0 {
        return Err(FccError::InvalidCard {
            detail: "projected FCC material rate is non-finite or negative",
        });
    }
    Ok(rate)
}

fn split_fraction(total: i128, fraction: f64, account: &str) -> Result<i128, FccError> {
    if total < 0 || !fraction.is_finite() || !(0.0..=1.0).contains(&fraction) {
        return Err(FccError::InvalidCard {
            detail: "material partition requires a nonnegative amount and a fraction in [0, 1]",
        });
    }
    // Preserve the card's 52-bit species-partition precision and ties-to-even
    // rounding. This bounded conversion selects a u64 card weight, never an
    // inventory. Zero and one are exact and do not manufacture coke.
    const SCALE: u64 = 1 << 52;
    let selected = (fraction * SCALE as f64).round_ties_even() as u64;
    let column = Digest32::of(
        "forl.fcc.material-partition.v2",
        format!("{FCC_L1_CARD_ID}:{account}").as_bytes(),
    );
    let split = IntegerApportioner
        .apportion(
            column,
            total,
            &[
                RecipientWeight {
                    component: ComponentIx(0),
                    weight: SCALE - selected,
                },
                RecipientWeight {
                    component: ComponentIx(1),
                    weight: selected,
                },
            ],
        )
        .map_err(FccError::Apportionment)?;
    Ok(split.amounts[1])
}

/// Exact floor of an integer mass times a supplied binary64 fraction. A small
/// two-word product preserves integer inventories without a float round-trip.
/// This converts a kinetic mass target; material partitions use the common
/// apportioner above. No independent material allocator is implemented here.
fn floor_fraction(total: i128, fraction: f64) -> Result<i128, FccError> {
    if total < 0 || !fraction.is_finite() || !(0.0..=1.0).contains(&fraction) {
        return Err(FccError::InvalidCard {
            detail: "kinetic mass target requires a nonnegative mass and a fraction in [0, 1]",
        });
    }
    if fraction == 0.0 || total == 0 {
        return Ok(0);
    }
    if fraction == 1.0 {
        return Ok(total);
    }
    let bits = fraction.to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as u32;
    let fraction_bits = bits & ((1u64 << 52) - 1);
    let (numerator, shift) = if exponent == 0 {
        (u128::from(fraction_bits), 1074u32)
    } else {
        (u128::from(fraction_bits | (1u64 << 52)), 1075 - exponent)
    };
    let total_unsigned = total as u128;
    // 64×53 bits for p0, at most 63×53 plus carry for p1: both fit u128.
    let p0 = u128::from(total_unsigned as u64) * numerator;
    let p1 = (total_unsigned >> 64) * numerator + (p0 >> 64);
    let low = (u128::from(p1 as u64) << 64) | u128::from(p0 as u64);
    let high = p1 >> 64;
    // For 0 < fraction < 1, shift >= 53. The right-shifted 192-bit
    // product fits in total's original 127-bit nonnegative range.
    let result = if shift >= 192 {
        0
    } else if shift >= 128 {
        high >> (shift - 128)
    } else {
        (low >> shift) | (high << (128 - shift))
    };
    let result =
        i128::try_from(result).map_err(|_| FccError::Inventory(InventoryError::Overflow))?;
    if result > total {
        return Err(FccError::Inventory(InventoryError::Overflow));
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::{CokeMaterialBasis, floor_fraction};
    use crate::fcc::{
        ElementInventoryUmol, FccError, FccL1Card, FccStepInput, FlueGasUmol, RegeneratorMode,
    };
    use forl_stream::AtomicWeights;
    use forl_types::Digest32;

    #[test]
    fn admitted_burn_matches_independent_atom_and_energy_example() {
        // Exactly 1,000 C + 400 H + 50 S + 20 N micromoles in coke,
        // split into 900 CO2 + 100 CO + 200 H2O + 50 SO2 + 10 N2.
        let weights = AtomicWeights::new(
            Digest32::of("forl.fcc.test.weights.v1", b"independent atom example"),
            &[
                (1, 1_008_000),
                (6, 12_011_000),
                (7, 14_007_000),
                (8, 15_999_000),
                (16, 32_060_000),
            ],
        )
        .unwrap();
        let card = FccL1Card {
            // Independent rational arithmetic gives exactly 403,200,000,000 fg
            // for floor(14,297,340,000,000 fg * this fraction). The next lower
            // float falls below that integer; do not rely on decimal rounding.
            coke_h_mass_frac: f64::from_bits(0x3f9c_e0bc_6d9a_4b29),
            mode: RegeneratorMode::PartialBurn {
                co_to_co2_ratio: 1.0 / 9.0,
            },
            ..FccL1Card::default()
        };
        let input = FccStepInput {
            steam_kg_s: 0.0,
            steam_inlet_k: 473.15,
            rot_k: 798.15,
            oil_inlet_k: 494.0,
            contact: super::super::RiserContact::Seconds(3.0),
            air_inlet_k: 423.15,
            cat_cooler_kw: 0.0,
            step_seconds: 2.0,
            // Eight times the desired coke with an exact binary 1/8 target.
            feed_c_umol: 8_000,
            feed_h_umol: 3_200,
            feed_s_umol: 400,
            feed_n_umol: 160,
            s_to_coke_frac: 0.125,
            n_to_coke_frac: 0.125,
        };
        let feed_mass_fg = ElementInventoryUmol {
            c: input.feed_c_umol,
            h: input.feed_h_umol,
            s: input.feed_s_umol,
            n: input.feed_n_umol,
            o: 0,
        }
        .mass_fg(&weights)
        .unwrap();
        assert_eq!(feed_mass_fg, 114_378_720_000_000);
        let basis = CokeMaterialBasis::new(&input, &weights, feed_mass_fg).unwrap();
        let burn = basis.project(&card, &input, 0.125).unwrap();
        assert_eq!(
            burn.burned_coke,
            ElementInventoryUmol {
                c: 1_000,
                h: 400,
                s: 50,
                n: 20,
                o: 0,
            }
        );
        assert_eq!(
            burn.flue_gas,
            FlueGasUmol {
                co2: 900,
                co: 100,
                h2o: 200,
                so2: 50,
                n2_from_coke: 10,
                o2_excess: 0,
                air_o2_in: 1_100,
            }
        );
        assert_eq!(burn.kinetic_coke_target_floor_fg, 14_297_340_000_000);
        assert_eq!(burn.coke_mass_fg, 14_297_340_000_000);
        assert_eq!(burn.coke_mass_residual_fg, 0.0);
        assert!((burn.coke_burn_kg_s - 0.000_007_148_670).abs() < 1e-18);
        assert!((burn.heat_generated_kw - 0.206_763_062).abs() < 1e-12);
        assert!((burn.air_required_kg_s - 1_100.0 * 31.998e-9 / 2.0 / 0.232).abs() < 1e-18);
    }

    #[test]
    fn kinetic_mass_targets_match_independent_rational_answers() {
        // Expected values come from arbitrary-precision integer arithmetic on
        // each binary64 value's exact rational representation, independently
        // of the production limb multiplication and shifting.
        let cases: [(i128, u64, i128); 9] = [
            (
                i128::MAX,
                0x3fe0_0000_0000_0000,
                85_070_591_730_234_615_865_843_651_857_942_052_863,
            ),
            (
                i128::MAX,
                0x3fef_ffff_ffff_ffff,
                170_141_183_460_469_212_842_221_372_237_303_250_943,
            ),
            (i128::MAX, 0x3b3f_ffff_ffff_ffff, 4_503_599_627_370_495),
            (i128::MAX, 0x3b2f_ffff_ffff_ffff, 2_251_799_813_685_247),
            (i128::MAX, 0x380f_ffff_ffff_ffff, 1),
            (i128::MAX, 0x37ff_ffff_ffff_ffff, 0),
            (i128::MAX, 0x373f_ffff_ffff_ffff, 0),
            (i128::MAX, 1, 0),
            (
                9_007_199_254_740_995,
                0x3fe0_0000_0000_0000,
                4_503_599_627_370_497,
            ),
        ];
        for (total, fraction_bits, expected) in cases {
            assert_eq!(
                floor_fraction(total, f64::from_bits(fraction_bits)),
                Ok(expected),
                "total={total}, fraction_bits={fraction_bits:#018x}",
            );
        }
    }

    #[test]
    fn kinetic_mass_target_endpoints_are_exact() {
        assert_eq!(floor_fraction(i128::MAX, 0.0), Ok(0));
        assert_eq!(floor_fraction(i128::MAX, 1.0), Ok(i128::MAX));
        assert_eq!(floor_fraction(0, 0.5), Ok(0));
    }

    #[test]
    fn kinetic_mass_target_rejects_invalid_inputs() {
        for (total, fraction) in [
            (-1, 0.5),
            (1, -0.5),
            (1, 1.5),
            (1, f64::NAN),
            (1, f64::INFINITY),
            (1, f64::NEG_INFINITY),
        ] {
            assert!(matches!(
                floor_fraction(total, fraction),
                Err(FccError::InvalidCard { .. }),
            ));
        }
    }
}
