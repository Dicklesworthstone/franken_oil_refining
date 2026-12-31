//! The one table of dimensions and measurement units (plan §57.4, §57.9; EDR C14; BD-043.1).
//!
//! [`DIMENSIONS`] and [`UNITS`] are the definition. `registries/units.toml` and the table of units in this crate's
//! CONTRACT.md are rendered from them by [`registry_toml`] and [`contract_table`], and `tests/bd_043_1.rs` compares
//! both byte for byte, so a hand edit of either fails there. `cargo run -p xtask --example units` writes them again.
//!
//! Every factor is a ratio of integers and holds exactly. The definitions are those of NIST Special Publication 811,
//! Appendix B: the inch is 0.0254 m, the avoirdupois pound 0.45359237 kg, the pound-force that pound at
//! 9.80665 m/s², the International Table Btu 2326 J/kg times a pound, and T/K = (t/°F + 459.67)/1.8. A gallon is 231
//! cubic inches, and a barrel is 42 gallons.

/// Dimension marker trait for [`Quantity`](crate::Quantity).
pub trait Dim {
    const NAME: &'static str;
}

/// One dimension: what [`Dim::NAME`] says, the marker type that carries it, and the unit all others are measured by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Dimension {
    pub name: &'static str,
    pub marker: &'static str,
    pub base: &'static str,
    /// Powers of metre, kilogram, second, kelvin, ampere and mole in the base unit.
    pub exponents: [i8; 6],
}

macro_rules! dimensions {
    ($($marker:ident $name:literal $base:literal $exponents:expr;)*) => {
        $(
            #[doc = concat!("The dimension `", $name, "`, measured in `", $base, "`.")]
            #[derive(Clone, Copy, Debug, PartialEq, Eq)]
            pub struct $marker;
            impl Dim for $marker {
                const NAME: &'static str = $name;
            }
        )*
        /// Every dimension that FORL measures.
        pub const DIMENSIONS: &[Dimension] = &[$(Dimension {
            name: $name,
            marker: stringify!($marker),
            base: $base,
            exponents: $exponents,
        }),*];
    };
}

dimensions! {
    MassDim "mass" "kg" [0, 1, 0, 0, 0, 0];
    VolumeDim "volume" "m3" [3, 0, 0, 0, 0, 0];
    VolumeFlowDim "volume_flow" "m3/d" [3, 0, -1, 0, 0, 0];
    MolesDim "amount_of_substance" "mol" [0, 0, 0, 0, 0, 1];
    TemperatureDim "temperature" "K" [0, 0, 0, 1, 0, 0];
    PressureDim "pressure" "Pa" [-1, 1, -2, 0, 0, 0];
    DensityDim "density" "kg/m3" [-3, 1, 0, 0, 0, 0];
    MolarMassDim "molar_mass" "kg/mol" [0, 1, 0, 0, 0, -1];
    EnergyDim "energy" "J" [2, 1, -2, 0, 0, 0];
    HeatingValueDim "heating_value" "J/kg" [2, 0, -2, 0, 0, 0];
    SpecificGravityDim "specific_gravity" "sg60" [0; 6];
    ApiGravityDim "api_gravity" "api60" [0; 6];
    DimensionlessDim "dimensionless" "frac" [0; 6];
    RinDim "rin" "rin_gal" [0; 6];
}

/// One measurement unit. A value in it is `value × scale + offset` in the base unit of its dimension.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UnitRow {
    pub id: &'static str,
    pub dimension: &'static str,
    /// The [`ExactUnit`](crate::ExactUnit) that counts this unit in an integer `Amount`. Such a unit has no `Quantity`:
    /// inventory is never a float (INV-QTY-05).
    pub counted_by: Option<&'static str>,
    /// Numerator and denominator in lowest terms.
    pub scale: (i64, i64),
    pub offset: (i64, i64),
    /// The value that the rendered example converts.
    pub example: i64,
}

const fn unit(id: &'static str, dimension: &'static str, scale: (i64, i64)) -> UnitRow {
    UnitRow {
        id,
        dimension,
        counted_by: None,
        scale,
        offset: (0, 1),
        example: 1,
    }
}

const fn counted(
    id: &'static str,
    dimension: &'static str,
    by: &'static str,
    scale: (i64, i64),
) -> UnitRow {
    UnitRow {
        counted_by: Some(by),
        ..unit(id, dimension, scale)
    }
}

const fn thermometer(
    id: &'static str,
    scale: (i64, i64),
    offset: (i64, i64),
    example: i64,
) -> UnitRow {
    UnitRow {
        offset,
        example,
        ..unit(id, TemperatureDim::NAME, scale)
    }
}

/// Every measurement unit, by dimension. Pressures are absolute: a gauge reading needs the pressure of the air around
/// it, which is no unit. A volume flow is measured by the day, and which day is meant (stream or calendar) is no matter of
/// the unit: [`CapacityDenominator`](crate::CapacityDenominator) says it. `sg60` and `api60` are the gravities at 60 °F; no ratio leads from one to the other.
pub const UNITS: &[UnitRow] = &[
    unit("kg", MassDim::NAME, (1, 1)),
    unit("t", MassDim::NAME, (1_000, 1)),
    unit("lb", MassDim::NAME, (45_359_237, 100_000_000)),
    counted("mkg_vac", MassDim::NAME, "MilliKgVac", (1, 1_000)),
    unit("m3", VolumeDim::NAME, (1, 1)),
    unit("bbl", VolumeDim::NAME, (9_936_705_933, 62_500_000_000)),
    unit("gal", VolumeDim::NAME, (473_176_473, 125_000_000_000)),
    counted(
        "ubbl",
        VolumeDim::NAME,
        "MicroBblUnit",
        (9_936_705_933, 62_500_000_000_000_000),
    ),
    unit("m3/d", VolumeFlowDim::NAME, (1, 1)),
    unit(
        "bbl/d",
        VolumeFlowDim::NAME,
        (9_936_705_933, 62_500_000_000),
    ),
    counted(
        "ubbl/d",
        VolumeFlowDim::NAME,
        "MicroBblPerDay",
        (9_936_705_933, 62_500_000_000_000_000),
    ),
    unit("mol", MolesDim::NAME, (1, 1)),
    unit("kmol", MolesDim::NAME, (1_000, 1)),
    counted("umol", MolesDim::NAME, "MicroMol", (1, 1_000_000)),
    counted("nmol", MolesDim::NAME, "NanoMol", (1, 1_000_000_000)),
    unit("K", TemperatureDim::NAME, (1, 1)),
    thermometer("degC", (1, 1), (5_463, 20), 15),
    thermometer("degF", (5, 9), (45_967, 180), 59),
    unit("Pa", PressureDim::NAME, (1, 1)),
    unit("kPa", PressureDim::NAME, (1_000, 1)),
    unit("bar", PressureDim::NAME, (100_000, 1)),
    unit(
        "psia",
        PressureDim::NAME,
        (8_896_443_230_521, 1_290_320_000),
    ),
    unit("kg/m3", DensityDim::NAME, (1, 1)),
    unit("g/cm3", DensityDim::NAME, (1_000, 1)),
    unit("kg/mol", MolarMassDim::NAME, (1, 1)),
    unit("g/mol", MolarMassDim::NAME, (1, 1_000)),
    unit("J", EnergyDim::NAME, (1, 1)),
    unit("MJ", EnergyDim::NAME, (1_000_000, 1)),
    unit("GJ", EnergyDim::NAME, (1_000_000_000, 1)),
    unit("MMBtu", EnergyDim::NAME, (52_752_792_631, 50)),
    unit("J/kg", HeatingValueDim::NAME, (1, 1)),
    unit("MJ/kg", HeatingValueDim::NAME, (1_000_000, 1)),
    unit("Btu/lb", HeatingValueDim::NAME, (2_326, 1)),
    unit("sg60", SpecificGravityDim::NAME, (1, 1)),
    unit("api60", ApiGravityDim::NAME, (1, 1)),
    unit("frac", DimensionlessDim::NAME, (1, 1)),
    unit("pct", DimensionlessDim::NAME, (1, 100)),
    counted("rin_gal", RinDim::NAME, "RinGal", (1, 1)),
];

fn quotient((num, den): (i64, i64)) -> f64 {
    num as f64 / den as f64
}

impl UnitRow {
    /// The value in the dimension's base unit. Bit for bit the same number if this is the base unit.
    #[must_use]
    pub fn to_base(&self, value: f64) -> f64 {
        value * quotient(self.scale) + quotient(self.offset)
    }

    /// The inverse of [`UnitRow::to_base`], but for the rounding of both.
    #[must_use]
    pub fn from_base(&self, value: f64) -> f64 {
        (value - quotient(self.offset)) / quotient(self.scale)
    }

    fn dimension(&self) -> &'static Dimension {
        DIMENSIONS
            .iter()
            .find(|dimension| dimension.name == self.dimension)
            .expect("bd_043_1 finds the dimension of every unit")
    }

    /// The type that holds a value in this unit.
    #[must_use]
    pub fn held_as(&self) -> String {
        match self.counted_by {
            Some(counted) => format!("Amount<{counted}>"),
            None => format!("Quantity<{}, _>", self.dimension().marker),
        }
    }

    /// One value in this unit and in the base unit, as `59 degF = 288.15 K`.
    #[must_use]
    pub fn example_text(&self) -> String {
        let [scale, offset] =
            [self.scale, self.offset].map(|(num, den)| (i128::from(num), i128::from(den)));
        let num = i128::from(self.example) * scale.0 * offset.1 + offset.0 * scale.1;
        format!(
            "{} {} = {} {}",
            self.example,
            self.id,
            exact(num, scale.1 * offset.1),
            self.dimension().base
        )
    }
}

/// A ratio written out if its decimals end within 24 places, and as a fraction in lowest terms if not.
fn exact(num: i128, den: i128) -> String {
    let mut text = (num / den).to_string();
    let mut rest = num % den;
    if rest == 0 {
        return text;
    }
    text.push('.');
    for _ in 0..24 {
        rest *= 10;
        text.push_str(&(rest / den).to_string());
        rest %= den;
        if rest == 0 {
            return text;
        }
    }
    let (mut a, mut b) = (num, den);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    format!("{}/{}", num / a, den / a)
}

/// The bytes of `registries/units.toml`.
#[must_use]
pub fn registry_toml() -> String {
    let mut out = String::from(
        "# BD-043.1: the dimensions and units that FORL measures in (plan §57.4, §57.9). Schema owner: BD-043.\n\
         # Generated, do not edit. The definition is crates/forl-qty/src/units.rs; this writes the file again:\n\
         #   cargo run -q --locked -p xtask --example units\n\
         # A value in a unit is value * scale + offset in the base unit of its dimension. Both are exact ratios.\n\
         # A counted unit is held in an integer and never in a float (INV-QTY-05).\n\
         schema_version = 1\n\
         source = \"plan §57.4; NIST SP 811, Appendix B\"\n",
    );
    for d in DIMENSIONS {
        out += &format!(
            "\n[[dimension]]\nname = {:?}\nmarker = {:?}\nbase = {:?}\nexponents = {:?}\n",
            d.name, d.marker, d.base, d.exponents
        );
    }
    for u in UNITS {
        out += &format!(
            "\n[[unit]]\nid = {:?}\ndimension = {:?}\nheld_as = {:?}\ncounted = {}\nscale = [{}, {}]\n",
            u.id,
            u.dimension,
            u.held_as(),
            u.counted_by.is_some(),
            u.scale.0,
            u.scale.1
        );
        if u.offset.0 != 0 {
            out += &format!("offset = [{}, {}]\n", u.offset.0, u.offset.1);
        }
        out += &format!("example = {:?}\n", u.example_text());
    }
    out
}

/// The table of units in CONTRACT.md.
#[must_use]
pub fn contract_table() -> String {
    let mut out = String::from("| Unit | Dimension | Held as | Example |\n|---|---|---|---|\n");
    for u in UNITS {
        out += &format!(
            "| `{}` | {} | `{}` | {} |\n",
            u.id,
            u.dimension,
            u.held_as(),
            u.example_text()
        );
    }
    out
}
