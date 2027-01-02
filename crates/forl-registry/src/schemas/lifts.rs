//! `registries/lifts.toml` (BD-176.1; ADR-022, lint L-7): the files that FORL took over from a sister repository, and what it changed in them.
//!
//! Load-time rules, each named by its lint id:
//! - `lifts/pin`: an origin that does not name its commit by ten digits or more;
//! - `lifts/file`: a second row for one file;
//! - `lifts/swap`: a change that changes nothing.

use crate::read::{Obj, R, document};
use crate::{Milestone, RegistrySchema};
use forl_types::Digest32;
use std::collections::BTreeSet;

pub struct Lifts;

/// What stood there, and what stands here in its place.
pub type LiftSwap = [String; 2];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiftRow {
    pub file: String,
    /// Where the file's own tests stand, if they moved out of it.
    pub tests: Option<String>,
    /// The sister's crate and the commit: `fmine-recon@a99a6eccb5`.
    pub origin: String,
    pub path: String,
    pub licence: String,
    /// Of the whole file as it was there. A row without it took over only what it says in words.
    pub digest: Option<Digest32>,
    pub swaps: Vec<LiftSwap>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiftRows {
    /// Changes that were made in every file that does not say otherwise.
    pub renames: Vec<LiftSwap>,
    pub files: Vec<LiftRow>,
}

fn swap(mut o: Obj<'_>) -> R<LiftSwap> {
    let swap = [o.text("upstream")?, o.text("here")?];
    if swap[0] == swap[1] {
        return Err(o.invariant("lifts/swap", "here", "the same as it was there"));
    }
    o.finish()?;
    Ok(swap)
}

fn row(mut o: Obj<'_>, whole: bool) -> R<LiftRow> {
    let file = o.text("file")?;
    o.set_row(&file);
    let origin = o.text("origin")?;
    let pin = origin.split_once('@').map_or("", |(_, pin)| pin);
    if pin.len() < 10 || !pin.bytes().all(|digit| digit.is_ascii_hexdigit()) {
        let said = format!("{origin} is no crate@commit");
        return Err(o.invariant("lifts/pin", "origin", said));
    }
    let digest = if whole {
        o.strs("changed")?;
        o.opt_strs("added")?;
        o.opt_bool("renames")?;
        Some(o.digest("digest")?)
    } else {
        o.text("what")?;
        None
    };
    let swaps = o.opt_tables("swap")?.into_iter().map(swap);
    let row = LiftRow {
        file,
        tests: o.opt_str("tests")?,
        origin,
        path: o.text("path")?,
        licence: o.text("licence")?,
        digest,
        swaps: swaps.collect::<R<_>>()?,
    };
    o.finish()?;
    Ok(row)
}

impl RegistrySchema for Lifts {
    const NAME: &'static str = "lifts";
    const SCHEMA_VERSION: u32 = 1;
    const PHASE: Milestone = Milestone::M1;
    const OWNER: &'static str = "BD-176.1";
    type Rows = LiftRows;

    fn parse(bytes: &[u8]) -> R<LiftRows> {
        let t = document(Self::NAME, bytes)?;
        let mut root = Obj::root(Self::NAME, &t);
        root.version("schema_version", 1)?;
        let renames = root.opt_tables("rename")?.into_iter().map(swap);
        let renames = renames.collect::<R<_>>()?;
        let whole = root.opt_tables("lift")?.into_iter().map(|o| row(o, true));
        let parts = root.opt_tables("part")?.into_iter().map(|o| row(o, false));
        let files = whole.chain(parts).collect::<R<Vec<_>>>()?;
        let named: BTreeSet<_> = files.iter().map(|row| &row.file).collect();
        if named.len() < files.len() {
            return Err(root.invariant("lifts/file", "lift", "a file has two rows"));
        }
        root.finish()?;
        Ok(LiftRows { renames, files })
    }

    fn count(rows: &LiftRows) -> usize {
        rows.files.len()
    }
}
