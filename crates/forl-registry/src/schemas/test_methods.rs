//! `registries/test_methods.toml` (BD-354; plan §14.10, §20.13): the editions of test methods, and for which samples each is.
//!
//! Load-time rules, each named by its lint id:
//! - `test_methods/standard`: no standard that §20.13 names, or a quantity or a unit that is not what it reports;
//! - `test_methods/edition`: an edition of another standard, a second row for one, or a standard without any;
//! - `test_methods/limits`: no limit, or one that is no range.

use crate::read::{Obj, R, document};
use crate::{Milestone, RegistrySchema, toml};
use forl_types::Digest32;
use std::collections::BTreeMap;

pub struct TestMethodTable;

/// A standard, what its editions begin with, what it reports, and in which unit. The types are forl-claim's, and
/// forl-lab's test holds the two together.
pub const TEST_METHODS: [[&str; 4]; 4] = [
    ["ASTM D4737 Procedure A", "D4737-", "cetane_index", "1"],
    ["ASTM D5191", "D5191-", "dvpe_kpa", "kPa"],
    ["ASTM D613", "D613-", "cetane_number", "1"],
    ["ASTM D6890", "D6890-", "derived_cetane_number", "1"],
];

/// What a program goes by. A row also says in words for which samples it is, whose the facts are and where they were read.
#[derive(Clone, Debug, PartialEq)]
pub struct TestMethodRow {
    pub standard: String,
    pub edition: String,
    pub quantity: String,
    pub needs: Vec<String>,
    pub excludes: Vec<String>,
    /// From where to where something may lie, both ends included.
    pub limits: BTreeMap<String, (f64, f64)>,
    /// Binds everything that the row says.
    pub digest: Digest32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TestMethodRows {
    /// By standard and edition.
    pub methods: Vec<TestMethodRow>,
    /// Binds the rows, in whatever order the file has them.
    pub digest: Digest32,
}

/// `7 to 130`, `0 to` or `to 382`.
fn range(text: &str) -> Option<(f64, f64)> {
    let end = |text: &str, open: f64| match text.trim() {
        "" => Some(open),
        number => number.parse().ok().filter(|end: &f64| end.is_finite()),
    };
    let (from, to) = text.split_once("to")?;
    let (from, to) = (end(from, f64::NEG_INFINITY)?, end(to, f64::INFINITY)?);
    (from < to && (from.is_finite() || to.is_finite())).then_some((from, to))
}

fn method(mut o: Obj<'_>) -> R<TestMethodRow> {
    let edition = o.text("edition")?;
    o.set_row(&edition);
    let says = [o.text("standard")?, o.text("quantity")?, o.text("unit")?];
    let known = |of: &&[&str; 4]| says == [of[0], of[2], of[3]] && edition.starts_with(of[1]);
    if !TEST_METHODS.iter().any(|of| says == [of[0], of[2], of[3]]) {
        let said = format!("no standard here reports as {says:?}");
        return Err(o.invariant("test_methods/standard", "standard", said));
    }
    if TEST_METHODS.iter().find(known).is_none() {
        let said = format!("no edition of {}", says[0]);
        return Err(o.invariant("test_methods/edition", "edition", said));
    }
    for words in ["domain", "rights", "source"] {
        o.text(words)?;
    }
    o.opt_str("precision_ref")?;
    let limits = o.map_str("limits")?;
    let limits = limits
        .iter()
        .map(|(name, text)| Some((name.clone(), range(text)?)));
    let Some(limits) = limits
        .collect::<Option<BTreeMap<_, _>>>()
        .filter(|all| !all.is_empty())
    else {
        let said = "one range or more, as `7 to 130`, `0 to` or `to 382`";
        return Err(o.invariant("test_methods/limits", "limits", said));
    };
    let [standard, quantity, _] = says;
    let digest = Digest32::of("forl.test-method.v1", toml::render(o.raw()).as_bytes());
    let (needs, excludes) = (o.strs("needs")?, o.strs("excludes")?);
    o.finish()?;
    Ok(TestMethodRow {
        standard,
        edition,
        quantity,
        needs,
        excludes,
        limits,
        digest,
    })
}

impl RegistrySchema for TestMethodTable {
    const NAME: &'static str = "test_methods";
    const SCHEMA_VERSION: u32 = 1;
    const PHASE: Milestone = Milestone::M1;
    const OWNER: &'static str = "BD-354";
    type Rows = TestMethodRows;

    fn parse(bytes: &[u8]) -> R<TestMethodRows> {
        let t = document(Self::NAME, bytes)?;
        let mut root = Obj::root(Self::NAME, &t);
        root.version("schema_version", 1)?;
        let rows = root.tables("method")?.into_iter().map(method);
        let mut methods = rows.collect::<R<Vec<_>>>()?;
        methods.sort_by(|a, b| (&a.standard, &a.edition).cmp(&(&b.standard, &b.edition)));
        let twice = methods
            .windows(2)
            .any(|two| two[0].edition == two[1].edition);
        let has = |of: &[&str; 4]| methods.iter().any(|row| row.standard == of[0]);
        if twice || !TEST_METHODS.iter().all(has) {
            let said = "each of the standards has an edition, and no edition is twice there";
            return Err(root.invariant("test_methods/edition", "method", said));
        }
        root.finish()?;
        let rows = methods.iter().flat_map(|row| *row.digest.as_bytes());
        let digest = Digest32::of("forl.test-methods.v1", &rows.collect::<Vec<u8>>());
        Ok(TestMethodRows { methods, digest })
    }

    fn count(rows: &TestMethodRows) -> usize {
        rows.methods.len()
    }
}
