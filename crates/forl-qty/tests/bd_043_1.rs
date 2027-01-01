//! BD-043.1: the one table of units and what is rendered from it, blending by a property's tag (INV-QTY-03), the
//! refusals, and the way to FrankenSim's types.

use forl_qty::fs_boundary::{Crosses, Si, from_fs, to_fs};
use forl_qty::*;
use forl_registry::RegistrySchema;
use forl_registry::schemas::Units;
use forl_types::{Digest32, Refusal, refusal_catalogue};
use std::marker::PhantomData;

const REGISTRY: &str = include_str!("../../../registries/units.toml");
const CONTRACT: &str = include_str!("../CONTRACT.md");
/// Worked out in exact fractions by `make_values.py` beside it, from the definitions and not from forl-qty's table.
const VALUES: &str = include_str!("../../../tests/fixtures/bd_043_1/values.tsv");

fn unit(id: &str) -> MeasureUnitId {
    MeasureUnitId::parse(id).unwrap()
}

fn quantity<D: Dim>(value: f64, id: &str) -> Quantity<D> {
    Quantity::new(value, unit(id), NoBasis).unwrap()
}

/// The refusal of an error, printed for the end-to-end script.
fn refused<T: std::fmt::Debug>(result: Result<T, QtyError>) -> (u16, u8, String) {
    let refusal = Refusal::try_from(&result.unwrap_err()).unwrap();
    println!(
        "BD0431-REFUSAL {{\"code\":{},\"key\":{:?},\"subcase\":{:?},\"exit\":{},\"raised_by\":{:?},\"what\":{:?}}}",
        refusal.code().value(),
        refusal.key(),
        refusal.subcase().unwrap_or(""),
        refusal.exit().value(),
        refusal.raised_by(),
        refusal.what(),
    );
    (
        refusal.code().value(),
        refusal.exit().value(),
        refusal.raised_by().to_string(),
    )
}

/// The canonical bytes of a value in a unit, whatever its dimension.
fn encoded(value: f64, id: &str) -> Vec<u8> {
    macro_rules! by_dimension {
        ($($dim:ident)*) => {
            match unit(id).row().dimension {
                $(name if name == $dim::NAME => quantity::<$dim>(value, id).encode(),)*
                other => panic!("no type for the dimension {other}"),
            }
        };
    }
    by_dimension!(MassDim VolumeDim VolumeFlowDim MolesDim TemperatureDim PressureDim DensityDim MolarMassDim EnergyDim
        HeatingValueDim SpecificGravityDim ApiGravityDim DimensionlessDim RinDim)
}

#[test]
fn the_registry_and_the_contract_show_the_table() {
    // A hand edit of either file, or of the table without a new rendering, ends here (EDR C14).
    assert!(
        REGISTRY == registry_toml(),
        "registries/units.toml is not what the table gives: cargo run -p xtask --example units"
    );
    let shown = CONTRACT
        .split_once("<!-- units: begin -->\n")
        .and_then(|(_, rest)| rest.split_once("<!-- units: end -->\n"))
        .expect("CONTRACT.md has the marks")
        .0;
    assert!(shown == contract_table(), "CONTRACT.md shows another table");
    println!(
        "BD0431-DIGEST registries/units.toml {}",
        Digest32::of_content(registry_toml().as_bytes())
    );
}

#[test]
fn the_registry_loads_with_every_row_of_the_table() {
    let rows = Units::parse(REGISTRY.as_bytes()).unwrap();
    assert_eq!(rows.dimensions.len(), DIMENSIONS.len());
    assert_eq!(rows.units.len(), UNITS.len());
    for (row, unit) in rows.units.iter().zip(UNITS) {
        assert_eq!(row.id.as_str(), unit.id);
        assert_eq!(
            (row.scale, row.counted),
            (unit.scale, unit.counted_by.is_some())
        );
        assert_eq!(row.offset.unwrap_or((0, 1)), unit.offset);
    }
}

#[test]
fn the_registry_refuses_a_row_that_does_not_hold() {
    let refused = |old: &str, new: &str| {
        let planted = REGISTRY.replacen(old, new, 1);
        assert_ne!(planted, REGISTRY, "{old:?} is not in the file");
        Units::parse(planted.as_bytes()).unwrap_err().lint_id()
    };
    assert_eq!(refused("id = \"t\"", "id = \"kg\""), "units/duplicate-id");
    assert_eq!(
        refused("name = \"volume\"", "name = \"mass\""),
        "units/duplicate-id"
    );
    assert_eq!(
        refused("dimension = \"energy\"", "dimension = \"work\""),
        "units/dimension"
    );
    assert_eq!(refused("base = \"kg\"", "base = \"t\""), "units/dimension");
    assert_eq!(
        refused("scale = [1000, 1]", "scale = [2000, 2]"),
        "units/ratio"
    );
    assert_eq!(
        refused("scale = [1000, 1]", "scale = [-1000, 1]"),
        "units/ratio"
    );
    assert_eq!(
        refused("scale = [1000, 1]", "scale = [1000, 0]"),
        "units/ratio"
    );
    assert_eq!(
        refused("offset = [5463, 20]", "offset = [5463]"),
        "units/ratio"
    );
}

#[test]
fn every_factor_follows_from_its_definition() {
    let lines: Vec<Vec<&str>> = VALUES.lines().map(|l| l.split('\t').collect()).collect();
    assert_eq!(
        lines.iter().map(|l| l[0]).collect::<Vec<_>>(),
        UNITS.iter().map(|u| u.id).collect::<Vec<_>>()
    );
    let mut computed = String::new();
    for (line, row) in lines.iter().zip(UNITS) {
        let [id, value, ratio, bits, bytes] = line[..] else {
            panic!("{line:?}")
        };
        let value: i128 = value.parse().unwrap();
        let (num, den) = ratio.split_once('/').unwrap();
        let (num, den): (i128, i128) = (num.parse().unwrap(), den.parse().unwrap());
        // value * scale + offset = num / den, without a rounding.
        let [scale, offset] = [row.scale, row.offset].map(|(n, d)| (i128::from(n), i128::from(d)));
        assert_eq!(value, i128::from(row.example), "{id}");
        assert_eq!(
            (value * scale.0 * offset.1 + offset.0 * scale.1) * den,
            num * scale.1 * offset.1,
            "{id}"
        );
        // The same bits and the same canonical bytes on every host.
        let base = row.to_base(value as f64);
        assert_eq!(format!("{:016x}", base.to_bits()), bits, "{id}");
        let hex = match row.counted_by {
            Some(_) => "-".to_string(),
            None => encoded(value as f64, id)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect(),
        };
        assert_eq!(hex, bytes, "{id}");
        computed += &format!("{id} {:016x} {hex}\n", base.to_bits());
        let back = row.from_base(base);
        assert!((back - value as f64).abs() <= 1e-12, "{id}: {back}");
    }
    println!(
        "BD0431-DIGEST values {}",
        Digest32::of_content(computed.as_bytes())
    );
    // A second temperature: one alone fixes no scale and offset together. Water boils, and -40 is one on both.
    for (id, value, kelvin) in [
        ("degC", 100.0, 373.15),
        ("degF", 212.0, 373.15),
        ("degC", -40.0, 233.15),
        ("degF", -40.0, 233.15),
    ] {
        let base = unit(id).row().to_base(value);
        assert!((base - kelvin).abs() < 1e-12, "{value} {id}: {base}");
    }
}

#[test]
fn every_counted_unit_is_the_one_its_amount_names() {
    let named = [
        ("MicroMol", MicroMol::UNIT_NAME),
        ("NanoMol", NanoMol::UNIT_NAME),
        ("MilliKgVac", MilliKgVac::UNIT_NAME),
        ("RinGal", RinGal::UNIT_NAME),
        ("MicroBblUnit", MicroBblUnit::UNIT_NAME),
        ("MicroBblPerDay", MicroBblPerDay::UNIT_NAME),
    ];
    let mut counted: Vec<_> = UNITS
        .iter()
        .filter_map(|u| Some((u.counted_by?, u.id)))
        .collect();
    counted.sort_unstable();
    let mut wanted = named.to_vec();
    wanted.sort_unstable();
    assert_eq!(counted, wanted);
}

#[test]
fn a_key_is_strict_and_declared() {
    for malformed in [
        "",
        " kg",
        "kg ",
        "k g",
        "1kg",
        "kg/",
        "µmol",
        &"k".repeat(65),
    ] {
        assert_eq!(
            refused(MeasureUnitId::parse(malformed)),
            (511, 5, "forl-types".into()),
            "{malformed:?}"
        );
    }
    assert_eq!(refused(BlendRuleCardId::parse("blend api")).0, 511);
    assert_eq!(refused(ShrinkageCardId::parse("")).0, 511);
    // Nothing is folded or guessed, and the id of a refinery's unit is no unit of measure.
    for unknown in ["KG", "lbs", "furlong", "SITE-000412/CDU-1"] {
        assert_eq!(
            MeasureUnitId::parse(unknown),
            Err(QtyError::UndeclaredUnit {
                input: unknown.into()
            })
        );
    }
}

#[test]
fn a_unit_measures_its_own_dimension_and_counted_ones_no_float() {
    assert_eq!(
        Quantity::<MassDim>::new(1.0, unit("bbl"), NoBasis),
        Err(QtyError::WrongDimension {
            unit: "bbl",
            measures: "volume",
            wanted: "mass"
        })
    );
    // RIN-gallons are no volume (§57.4), and none of the counted units may be a float (INV-QTY-05).
    assert_eq!(
        Quantity::<RinDim>::new(1.0, unit("rin_gal"), NoBasis),
        Err(QtyError::CountedUnit { unit: "rin_gal" })
    );
    assert_eq!(
        Quantity::<VolumeDim>::new(1.0, unit("ubbl"), NoBasis),
        Err(QtyError::CountedUnit { unit: "ubbl" })
    );
    // Bytes that name such a unit, or one that is not there, do not decode either.
    let kg = quantity::<MassDim>(1.0, "kg").encode();
    assert_eq!(Quantity::<MassDim>::decode(&kg), Ok(quantity(1.0, "kg")));
    for other in [b"m3", b"zz", b" k"] {
        let mut foreign = kg.clone();
        let at = foreign.len() - 3;
        foreign[at..at + 2].copy_from_slice(other);
        assert_eq!(
            refused(Quantity::<MassDim>::decode(&foreign)),
            (902, 5, "forl-types".into())
        );
    }
    let mut longer = kg;
    longer.push(0);
    assert_eq!(
        refused(Quantity::<MassDim>::decode(&longer)),
        (902, 5, "forl-types".into())
    );
}

/// °API from the ideal-volume mean of the specific gravities, as the owner of the rule would hand it over (§57.6).
struct ApiFromSg(BlendRuleCardId);

impl BlendRule<ApiGravityDim, NoBasis> for ApiFromSg {
    fn card(&self) -> &BlendRuleCardId {
        &self.0
    }

    fn blend(
        &self,
        parts: &[(Quantity<ApiGravityDim>, f64)],
    ) -> Result<Quantity<ApiGravityDim>, QtyError> {
        let terms: Vec<_> = parts.iter().map(|(api, v)| (api.value(), *v)).collect();
        let (_, api) = blend_api_by_ideal_volume(&terms)?;
        Quantity::new(api, unit("api60"), NoBasis)
    }
}

#[test]
fn a_non_additive_property_blends_by_its_own_card_alone() {
    let card = |id: &str| BlendRuleCardId::parse(id).unwrap();
    let tag = Additivity::NonAdditive {
        rule: card("blend:api-from-sg"),
    };
    let parts = [
        (quantity::<ApiGravityDim>(20.0, "api60"), 50.0),
        (quantity::<ApiGravityDim>(40.0, "api60"), 50.0),
    ];
    // W-QTY-1: 29.38, and not the 30.0 of a linear mean.
    let rule = ApiFromSg(card("blend:api-from-sg"));
    let blend = combine(&tag, &parts, Some(&rule)).unwrap();
    assert!((blend.value() - 29.38).abs() < 0.005, "{}", blend.value());
    // The bits, worked out outside this crate in the same order of operations.
    assert_eq!(blend.value().to_bits(), 0x403d_617c_6ef5_b258);
    println!("BD0431-DIGEST w-qty-1 {:016x}", blend.value().to_bits());
    // Without the rule, with the rule of another card, and with none that could ever be: 113, exit 3.
    let mine = (113, 3, "forl-qty".to_string());
    assert_eq!(refused(combine(&tag, &parts, None)), mine);
    let other = ApiFromSg(card("blend:viscosity-index"));
    assert_eq!(refused(combine(&tag, &parts, Some(&other))), mine);
    assert_eq!(
        refused(combine(&Additivity::Refuse, &parts, Some(&rule))),
        mine
    );
    let shrinks = Additivity::StdVolume {
        shrinkage: ShrinkageCardId::parse("shrink:mpms-12-3").unwrap(),
    };
    assert_eq!(refused(combine(&shrinks, &parts, Some(&rule))), mine);
    // Nobody can call it linear or a sum: the dimension does not admit those tags.
    let mean = Additivity::IntensiveWeighted {
        basis: WeightBasis::VolumeFraction,
    };
    let sum = Additivity::Extensive { by: ExtBy::Mass };
    assert_eq!(refused(combine(&mean, &parts, None)), mine);
    assert_eq!(refused(combine(&sum, &parts, None)), mine);
    // A rule that answers for nothing is not asked.
    assert!(matches!(
        combine(&tag, &[], Some(&rule)),
        Err(QtyError::InvalidDomain { .. })
    ));
}

#[test]
fn only_what_adds_up_is_added() {
    let mine = (113, 3, "forl-qty".to_string());
    let warm = quantity::<TemperatureDim>(15.0, "degC");
    let sum = |by| Additivity::Extensive { by };
    let mean = Additivity::IntensiveWeighted {
        basis: WeightBasis::MassFraction,
    };
    // 15 °C and 15 °C are not 30 °C, but their mean is 15 °C.
    assert_eq!(refused(warm.checked_add(&warm)), mine);
    let twice = [(warm.clone(), 1.0), (warm.clone(), 1.0)];
    assert_eq!(refused(combine(&sum(ExtBy::Energy), &twice, None)), mine);
    assert_eq!(combine(&mean, &twice, None), Ok(warm));
    // A mass sums by mass and has no mean.
    let ton = quantity::<MassDim>(1.0, "t");
    assert_eq!(ton.checked_add(&ton), Ok(quantity(2.0, "t")));
    let tons = [(ton.clone(), 1.0), (ton, 1.0)];
    assert_eq!(refused(combine(&sum(ExtBy::Moles), &tons, None)), mine);
    assert_eq!(refused(combine(&mean, &tons, None)), mine);
    // Weights whose sum leaves the range of full precision would give a mean outside the parts.
    let pure = quantity::<DimensionlessDim>(1e-10, "frac");
    for weight in [1e308, 5e-324] {
        let parts = [(pure.clone(), weight), (pure.clone(), weight)];
        assert!(matches!(
            combine(&mean, &parts, None),
            Err(QtyError::InvalidDomain {
                field: "term.weight",
                ..
            })
        ));
    }
}

#[test]
fn parts_blend_only_in_one_unit_and_one_basis() {
    let mean = Additivity::IntensiveWeighted {
        basis: WeightBasis::MassFraction,
    };
    let heat = |value, id: &str, basis| {
        Quantity::<HeatingValueDim, HeatingValueBasis>::new(value, unit(id), basis).unwrap()
    };
    let (high, low) = (HeatingValueBasis::Hhv, HeatingValueBasis::Lhv);
    let parts = [
        (heat(50.0, "MJ/kg", low), 1.0),
        (heat(42.0, "MJ/kg", low), 3.0),
    ];
    let blend = combine(&mean, &parts, None).unwrap();
    assert_eq!((blend.value(), *blend.basis()), (44.0, low));
    let sum = Additivity::Extensive { by: ExtBy::Mass };
    let masses = [
        (quantity::<MassDim>(2.0, "t"), 1.0),
        (quantity::<MassDim>(3.0, "t"), 9.0),
    ];
    assert_eq!(combine(&sum, &masses, None), Ok(quantity(5.0, "t")));

    let mut mixed = parts.clone();
    mixed[1].0 = heat(42.0, "MJ/kg", high);
    assert!(matches!(
        combine(&mean, &mixed, None),
        Err(QtyError::BasisMismatch { .. })
    ));
    mixed[1].0 = heat(18_000.0, "Btu/lb", low);
    assert!(matches!(
        combine(&mean, &mixed, None),
        Err(QtyError::UnitMismatch { .. })
    ));
}

#[test]
fn a_rule_gives_back_the_kind_that_it_was_given() {
    struct Loses(BlendRuleCardId);
    impl BlendRule<HeatingValueDim, HeatingValueBasis> for Loses {
        fn card(&self) -> &BlendRuleCardId {
            &self.0
        }
        fn blend(
            &self,
            parts: &[(Quantity<HeatingValueDim, HeatingValueBasis>, f64)],
        ) -> Result<Quantity<HeatingValueDim, HeatingValueBasis>, QtyError> {
            Quantity::new(parts[0].0.value(), unit("MJ/kg"), HeatingValueBasis::Hhv)
        }
    }
    let card = BlendRuleCardId::parse("blend:loses-its-basis").unwrap();
    let tag = Additivity::NonAdditive { rule: card.clone() };
    let low = Quantity::new(50.0, unit("MJ/kg"), HeatingValueBasis::Lhv).unwrap();
    assert!(matches!(
        combine(&tag, &[(low, 1.0)], Some(&Loses(card))),
        Err(QtyError::BasisMismatch { .. })
    ));
}

#[test]
fn every_law_names_registered_refusals() {
    let catalogue = refusal_catalogue().unwrap();
    for law in QtyLaw::ALL {
        for code in law.refusals() {
            let row = catalogue.row(*code);
            assert!(row.is_some(), "{} names {code}", law.id());
        }
    }
    assert!(QtyLaw::InvQty05.refusals().is_empty(), "a build failure");
    // What this crate raises itself, and no more: the others belong to the crates that find the breach.
    let mine: Vec<u16> = catalogue
        .rows()
        .filter(|row| row.raised_by.contains(&"forl-qty"))
        .map(|row| row.code)
        .collect();
    assert_eq!(mine, [101, 102, 105, 106, 113, 209]);
    // An error behind which no law stands has no code of its own.
    let foreign = QtyError::UndeclaredUnit {
        input: "furlong".into(),
    };
    assert!(Refusal::try_from(&foreign).is_err());
}

#[test]
fn no_basis_has_a_default() {
    // An inherent constant that holds for `T: Default` hides the trait's, which holds for every type.
    trait Without {
        const DEFAULT: bool = false;
    }
    struct Probe<T>(PhantomData<T>);
    impl<T> Without for Probe<T> {}
    impl<T: Default> Probe<T> {
        const DEFAULT: bool = true;
    }
    let found = [
        (
            "a number, to show that the probe works",
            Probe::<u8>::DEFAULT,
            true,
        ),
        ("NoBasis", Probe::<NoBasis>::DEFAULT, false),
        ("VolumeBasis", Probe::<VolumeBasis>::DEFAULT, false),
        (
            "HeatingValueBasis",
            Probe::<HeatingValueBasis>::DEFAULT,
            false,
        ),
        ("CapacityBasis", Probe::<CapacityBasis>::DEFAULT, false),
        ("TempBasis", Probe::<TempBasis>::DEFAULT, false),
        ("WaterBasis", Probe::<WaterBasis>::DEFAULT, false),
        ("MassMedium", Probe::<MassMedium>::DEFAULT, false),
        ("Additivity", Probe::<Additivity>::DEFAULT, false),
    ];
    for (name, has, wanted) in found {
        assert_eq!(has, wanted, "{name}");
    }
}

/// There and back in the base unit, bit for bit, and in the other units of the dimension to the last few bits.
fn crosses<D: Crosses + std::fmt::Debug>(values: &[f64]) {
    let dimension = DIMENSIONS.iter().find(|d| d.name == D::NAME).unwrap();
    assert_eq!(dimension.exponents, D::EXPONENTS, "{}", D::NAME);
    let mut units = 0;
    for row in UNITS.iter().filter(|row| row.dimension == D::NAME) {
        for &value in values {
            let there: Quantity<D> = quantity(value, row.id);
            let back = from_fs::<D>(to_fs(&there).unwrap(), unit(row.id)).unwrap();
            if row.id == dimension.base {
                assert_eq!(D::si(to_fs(&there).unwrap()).to_bits(), value.to_bits());
                assert_eq!(back, there);
            } else {
                // There and back rounds four times, each time at most the value counted from absolute zero.
                let scale = row.scale.0 as f64 / row.scale.1 as f64;
                let bound = 4.0 * f64::EPSILON * (row.to_base(value) / scale).abs();
                assert!((back.value() - value).abs() <= bound, "{value} {}", row.id);
            }
        }
        units += 1;
    }
    assert!(units > 1, "{} has a second unit", D::NAME);
}

#[test]
fn quantities_cross_to_frankensim_and_back() {
    crosses::<TemperatureDim>(&[1.0, 288.15, 659.3, 1_000.1]);
    crosses::<PressureDim>(&[0.1, 14.696, 101_325.0, 2.5e7]);
    crosses::<DensityDim>(&[0.717, 850.3, 1_013.0]);
    crosses::<MolarMassDim>(&[0.002_016, 0.114_23, 282.55]);
    // 59 °F and 15 °C are one temperature on the other side.
    let kelvin = |id, value| {
        let there = to_fs(&quantity::<TemperatureDim>(value, id));
        TemperatureDim::si(there.unwrap())
    };
    assert!((kelvin("degF", 59.0) - 288.15).abs() < 1e-12);
    assert!((kelvin("degC", 15.0) - 288.15).abs() < 1e-12);
    // The alias of §57.4 is FrankenSim's own type.
    let density: Si<-3, 1, 0, 0, 0, 0> = to_fs(&quantity::<DensityDim>(850.3, "kg/m3")).unwrap();
    assert_eq!(density.value(), 850.3);
}

/// The unit of a quantity is a unit of measure and nothing that converts into one (P2R ruling R2-15).
const _: fn(f64, MeasureUnitId, NoBasis) -> Result<Quantity<MassDim>, QtyError> = Quantity::new;

#[test]
fn a_basis_without_bytes_is_refused() {
    // It would cross to FrankenSim, and read back from its own bytes, as no basis at all.
    #[derive(Clone, Debug, PartialEq, Eq)]
    struct Dry;
    impl BasisTag for Dry {
        fn encode_basis(&self) -> Vec<u8> {
            Vec::new()
        }
        fn decode_basis(bytes: &[u8]) -> Result<Self, QtyError> {
            NoBasis::decode_basis(bytes).map(|_| Self)
        }
    }
    assert!(matches!(
        Quantity::<DensityDim, _>::new(850.3, unit("kg/m3"), Dry),
        Err(QtyError::InvalidDomain {
            field: "Quantity.basis",
            ..
        })
    ));
}

#[test]
fn a_basis_does_not_cross() {
    let basis = VolumeBasis::new(
        VolumeStage::Gsv {
            std: StdTemp::Std60F,
        },
        Ideality::Measured,
    );
    let crude = Quantity::<DensityDim, _>::new(850.3, unit("kg/m3"), basis).unwrap();
    let across = to_fs(&crude).map(|density| density.value());
    assert_eq!(refused(across), (105, 3, "forl-qty".into()));
}
