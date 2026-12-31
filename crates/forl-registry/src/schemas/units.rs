//! `registries/units.toml` (BD-043.1; plan §57.4, §57.9): the dimensions and units that FORL measures in. The file is
//! rendered from forl-qty's table, whose tests compare the bytes.
//!
//! Load-time rules, each named by its lint id:
//! - `units/duplicate-id`: a second dimension or unit of this name;
//! - `units/dimension`: a unit of a dimension that the file lacks, or a dimension whose base unit is not one of its
//!   units with the scale 1 and no offset;
//! - `units/ratio`: a scale or an offset that is not a positive ratio in lowest terms.

use crate::read::{Obj, R, document, invariant};
use crate::{ErrorKind, Milestone, RegistrySchema};
use forl_types::KeyToken;

pub struct Units;

const NAME: &str = "units";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DimensionRow {
    pub name: String,
    /// forl-qty's marker type.
    pub marker: String,
    pub base: KeyToken,
    /// Powers of metre, kilogram, second, kelvin, ampere and mole.
    pub exponents: Vec<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeasureUnitRow {
    pub id: KeyToken,
    pub dimension: String,
    /// The Rust type of a value in this unit.
    pub held_as: String,
    /// Held in an integer, never in a float.
    pub counted: bool,
    /// `value × scale + offset` is the value in the dimension's base unit.
    pub scale: (i64, i64),
    pub offset: Option<(i64, i64)>,
    pub example: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitsRows {
    pub source: String,
    pub dimensions: Vec<DimensionRow>,
    pub units: Vec<MeasureUnitRow>,
}

fn key(o: &mut Obj<'_>, name: &str) -> R<KeyToken> {
    let text = o.str(name)?;
    match KeyToken::parse(&text) {
        Ok(key) => Ok(key),
        Err(error) => o.fail(ErrorKind::BadId, name, error.to_string()),
    }
}

fn ratio(o: &mut Obj<'_>, name: &str) -> R<(i64, i64)> {
    if let [num, den] = o.ints(name)?[..]
        && num > 0
        && den > 0
    {
        let (mut a, mut b) = (num, den);
        while b != 0 {
            (a, b) = (b, a % b);
        }
        if a == 1 {
            return Ok((num, den));
        }
    }
    Err(o.invariant(
        "units/ratio",
        name,
        "it must be a positive [numerator, denominator] in lowest terms",
    ))
}

fn dimension(mut o: Obj<'_>) -> R<DimensionRow> {
    let name = o.text("name")?;
    o.set_row(&name);
    let row = DimensionRow {
        marker: o.text("marker")?,
        base: key(&mut o, "base")?,
        exponents: o.ints("exponents")?,
        name,
    };
    if row.exponents.len() != 6 {
        return o.fail(
            ErrorKind::BadValue,
            "exponents",
            "one power each of m, kg, s, K, A and mol",
        );
    }
    o.finish()?;
    Ok(row)
}

fn unit(mut o: Obj<'_>) -> R<MeasureUnitRow> {
    let id = key(&mut o, "id")?;
    o.set_row(id.as_str());
    let row = MeasureUnitRow {
        dimension: o.text("dimension")?,
        held_as: o.text("held_as")?,
        counted: o.bool("counted")?,
        scale: ratio(&mut o, "scale")?,
        offset: if o.has("offset") {
            Some(ratio(&mut o, "offset")?)
        } else {
            None
        },
        example: o.text("example")?,
        id,
    };
    o.finish()?;
    Ok(row)
}

fn twice(row: &str) -> crate::RegistryError {
    invariant(NAME, "units/duplicate-id", row, "-", "it is twice there")
}

impl RegistrySchema for Units {
    const NAME: &'static str = NAME;
    const SCHEMA_VERSION: u32 = 1;
    const PHASE: Milestone = Milestone::M0;
    const OWNER: &'static str = "BD-043";
    type Rows = UnitsRows;

    fn parse(bytes: &[u8]) -> R<UnitsRows> {
        let t = document(NAME, bytes)?;
        let mut root = Obj::root(NAME, &t);
        root.version("schema_version", 1)?;
        let source = root.text("source")?;
        let mut dimensions: Vec<DimensionRow> = Vec::new();
        for o in root.tables("dimension")? {
            let row = dimension(o)?;
            if dimensions.iter().any(|d| d.name == row.name) {
                return Err(twice(&row.name));
            }
            dimensions.push(row);
        }
        let mut units: Vec<MeasureUnitRow> = Vec::new();
        for o in root.tables("unit")? {
            let row = unit(o)?;
            if units.iter().any(|u| u.id == row.id) {
                return Err(twice(row.id.as_str()));
            }
            if !dimensions.iter().any(|d| d.name == row.dimension) {
                return Err(invariant(
                    NAME,
                    "units/dimension",
                    row.id.as_str(),
                    "dimension",
                    format!("no dimension is named {:?}", row.dimension),
                ));
            }
            units.push(row);
        }
        root.finish()?;
        for d in &dimensions {
            let is_base = |u: &MeasureUnitRow| {
                u.id == d.base && u.dimension == d.name && u.scale == (1, 1) && u.offset.is_none()
            };
            if !units.iter().any(is_base) {
                return Err(invariant(
                    NAME,
                    "units/dimension",
                    &d.name,
                    "base",
                    format!("{} is no unit of it with the scale 1", d.base),
                ));
            }
        }
        Ok(UnitsRows {
            source,
            dimensions,
            units,
        })
    }

    fn count(rows: &UnitsRows) -> usize {
        rows.dimensions.len() + rows.units.len()
    }
}
