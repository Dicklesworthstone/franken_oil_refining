//! `xtask prepush COMMIT` (RC-03.1): may this commit be pushed?
//!
//! `main` did not compile for 14 commits on 2026-12-01 and again for 16 days until 2026-12-22, while every check looked at a working tree. This
//! checks the commit: in a clone that is the gate's own, on a build host, by a program built from `origin/main`. `scripts/gate/prepush.sh` brings
//! the commit there. This module holds what the gate decides, and [`crate::cli`] runs the commands.
//!
//! - **What may be red** stands in [`GATE_REL`]: each entry with its count. A count may fall and an entry may leave. A commit that raises one needs a
//!   row of the owner on `origin/main` that names the entry, so it cannot bring its own. What is found has to equal the commit's own list, so an
//!   entry that turned green leaves it in that commit.
//! - **A lint is not switched off in passing.** The root manifest's lint table may only get stricter, files such as `clippy.toml` change only with a
//!   row of the owner, and an attribute that lets a lint of clippy pass names that lint and says why.
//! - **Which tests run:** those of the crates that the commit changes, of the crates that read a changed file, and of all their dependents. A change
//!   to a manifest, the lock file or the toolchain runs all.
//! - **What only a feature compiles** is read by clippy and tested too, if the feature switches on a dependency or a program of the crate asks for it
//!   ([`late_features`]). What only the build without it holds is tested as before ([`builds`]).
//! - **A test cannot vanish.** Each test that runs on `origin/main` runs in the commit too, unless a line of the message names the one that takes its
//!   place: `replaces-test: CRATE/PROGRAM::NAME => CRATE/PROGRAM::NAME`, or two programs without their tests' names.
//! - **A slow program** of the list may end after the push. Until then the receipt says `open`, which is no pass.
//! - **A commit that changes the gate** has to prove its own: each `[[defect]]` that `origin/main` lists is planted into it, and its gate has to refuse
//!   every one. One that drops a step passes the old gate's steps, and is refused for this.

use crate::milestone::WsPkg;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

pub const GATE_REL: &str = "xtask/push_gate.toml";
pub const SCHEMA: &str = "forl.push_receipt.v1";
/// The steps in the order in which they run.
pub const STEPS: [&str; 5] = ["rules", "format", "clippy", "lints", "tests"];

/// A fault that a changed gate has to notice: `find` in `file` becomes `put`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Defect {
    pub step: String,
    pub file: String,
    pub find: String,
    pub put: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Gate {
    /// What is red today, such as `format crates/x/src/lib.rs`, `clippy x` or `lint loc`, with its count.
    pub allowed: BTreeMap<String, u64>,
    /// Test programs that may end after the push, with the reason.
    pub slow: BTreeMap<String, String>,
    pub defects: Vec<Defect>,
}

pub fn read_gate(text: &str) -> Result<Gate, String> {
    let table: toml::Table = text.parse().map_err(|e| format!("{GATE_REL}: {e}"))?;
    let bad = |what: &str| format!("{GATE_REL}: {what}");
    let part = |name: &str| match table.get(name) {
        None => Ok(toml::Table::new()),
        Some(value) => value
            .as_table()
            .cloned()
            .ok_or_else(|| bad(&format!("[{name}] is no table"))),
    };
    let mut gate = Gate::default();
    for (key, count) in part("allowed")? {
        let count = count.as_integer().and_then(|n| u64::try_from(n).ok());
        let count = count
            .filter(|n| *n > 0)
            .ok_or_else(|| bad(&format!("{key}: a count is above 0")))?;
        gate.allowed.insert(key, count);
    }
    for (program, reason) in part("slow")? {
        let reason = reason.as_str().filter(|r| !r.trim().is_empty());
        let reason = reason.ok_or_else(|| bad(&format!("{program}: slow for what reason?")))?;
        gate.slow.insert(program, reason.to_owned());
    }
    let none = Vec::new();
    for row in table
        .get("defect")
        .map_or(Some(&none), toml::Value::as_array)
        .ok_or_else(|| bad("[[defect]] is no list"))?
    {
        let word = |name: &str| {
            let found = row.get(name).and_then(toml::Value::as_str);
            found
                .map(str::to_owned)
                .ok_or_else(|| bad(&format!("a defect without `{name}`")))
        };
        let defect = Defect {
            step: word("step")?,
            file: word("file")?,
            find: word("find")?,
            put: word("put")?,
        };
        if !STEPS.contains(&defect.step.as_str()) {
            return Err(bad(&format!("no step `{}`", defect.step)));
        }
        gate.defects.push(defect);
    }
    Ok(gate)
}

/// What the owner lets pass: each `push-gate: ENTRY` at the end of a text in a row of this file. A ruling counts once it is `Ruled`, and any row only
/// if an accepted decision record names its id. The file and the `records` are those of `origin/main`.
pub fn ruled(rows: &str, records: &[String]) -> BTreeSet<String> {
    fn texts(value: &toml::Value, found: &mut BTreeSet<String>) {
        match value {
            toml::Value::String(text) => {
                found.extend(
                    text.rsplit_once("push-gate: ")
                        .map(|(_, entry)| entry.trim().to_owned()),
                );
            }
            toml::Value::Array(all) => all.iter().for_each(|one| texts(one, found)),
            toml::Value::Table(all) => all.values().for_each(|one| texts(one, found)),
            _ => {}
        }
    }
    let table = rows.parse::<toml::Table>().unwrap_or_default();
    let mut found = BTreeSet::new();
    for kind in ["ruling", "amendment"] {
        for row in table
            .get(kind)
            .and_then(|all| all.as_array())
            .into_iter()
            .flatten()
        {
            let word = |key: &str| row.get(key).and_then(|text| text.as_str()).unwrap_or("");
            let decided = records.iter().any(|record| {
                record.contains("- **Status:** accepted")
                    && record
                        .split(|c: char| !c.is_ascii_alphanumeric() && c != '-')
                        .any(|name| !name.is_empty() && name == word("id"))
            });
            if decided && (kind != "ruling" || word("status") == "Ruled") {
                texts(row, &mut found);
            }
        }
    }
    found
}

/// What the commit's list allows and that of `origin/main` does not. `owner` holds what [`ruled`] found.
pub fn raised(old: &Gate, new: &Gate, owner: &BTreeSet<String>) -> Vec<String> {
    let mut found = Vec::new();
    for (entry, count) in &new.allowed {
        let before = old.allowed.get(entry).copied().unwrap_or(0);
        if *count > before && !owner.contains(entry) {
            found.push(format!("`{entry}` rises from {before} to {count}"));
        }
    }
    for program in new.slow.keys() {
        if !old.slow.contains_key(program) && !owner.contains(&format!("slow {program}")) {
            found.push(format!("`{program}` becomes a slow program"));
        }
    }
    found
}

/// What a step found against what the commit's list allows. `step` is the first word of its entries, such as `format`.
pub fn compare(
    step: &str,
    allowed: &BTreeMap<String, u64>,
    found: &BTreeMap<String, u64>,
) -> Vec<String> {
    let mine = |entry: &&String| entry.split(' ').next() == Some(step);
    let entries: BTreeSet<&String> = allowed.keys().filter(mine).chain(found.keys()).collect();
    let count = |of: &BTreeMap<String, u64>, entry| of.get(entry).copied().unwrap_or(0);
    entries
        .into_iter()
        .filter_map(|entry| {
            let (may, is) = (count(allowed, entry), count(found, entry));
            match is.cmp(&may) {
                std::cmp::Ordering::Greater => Some(format!("{entry}: {is}, and {may} is allowed")),
                std::cmp::Ordering::Less => Some(format!(
                    "{entry}: {is} now, so {GATE_REL} may not allow {may} any more"
                )),
                std::cmp::Ordering::Equal => None,
            }
        })
        .collect()
}

/// The lints that the root manifest `new` holds lower than `old`, the one of `origin/main`. A lint that left the table counts too, unless it was let
/// pass there: nothing says which level it has now.
pub fn lowered(old: &str, new: &str) -> Vec<String> {
    let levels = |text: &str| {
        let table = text.parse::<toml::Table>().unwrap_or_default();
        let tools = table
            .get("workspace")
            .and_then(|own| own.get("lints")?.as_table());
        let mut levels = BTreeMap::new();
        for (tool, lints) in tools.into_iter().flatten() {
            for (name, level) in lints.as_table().into_iter().flatten() {
                let level = level.as_str().or_else(|| level.get("level")?.as_str());
                let rank = ["allow", "warn", "deny", "forbid"]
                    .iter()
                    .position(|one| Some(*one) == level);
                levels.insert(format!("lint-table {tool}::{name}"), rank);
            }
        }
        levels
    };
    let (old, new) = (levels(old), levels(new));
    let names: BTreeSet<&String> = old.keys().chain(new.keys()).collect();
    let less = |name: &&String| match (old.get(*name), new.get(*name)) {
        (Some(was), Some(is)) => is < was,
        (Some(was), None) => *was != Some(0),
        (None, is) => is.is_some_and(|is| is.is_none_or(|is| is == 0)),
    };
    names.into_iter().filter(less).cloned().collect()
}

/// How many attributes in a source file switch off a whole group of lints, or one of clippy's without a reason.
pub fn silenced(text: &str) -> u64 {
    const GROUPS: [&str; 8] = [
        "warnings",
        "unused",
        "clippy::all",
        "clippy::complexity",
        "clippy::correctness",
        "clippy::perf",
        "clippy::style",
        "clippy::suspicious",
    ];
    let code: Vec<&str> = text
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect();
    let code = code.join("\n");
    let silences = |at: &str| {
        let at = at.trim_start_matches('!').strip_prefix('[')?.trim_start();
        let found = ["allow(", "expect(", "cfg_attr("]
            .iter()
            .any(|word| at.starts_with(word));
        let (attribute, _) = at.split_once(")]").filter(|_| found)?;
        let (lints, why) = attribute.split_once("reason").unwrap_or((attribute, ""));
        let group = lints
            .split(|c: char| !c.is_alphanumeric() && c != '_' && c != ':')
            .any(|name| GROUPS.contains(&name));
        let unsaid = !why.contains(char::is_alphabetic);
        (group || lints.contains("clippy::") && unsaid).then_some(())
    };
    code.split('#').skip(1).filter_map(silences).count() as u64
}

/// Whether this file says how a commit is judged, apart from the root manifest. The website has its own.
pub fn is_rule(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let names = [
        "rustfmt.toml",
        ".rustfmt.toml",
        "clippy.toml",
        ".clippy.toml",
    ];
    !path.starts_with("web/")
        && (names.contains(&name) || path.split('/').any(|part| part == ".cargo"))
}

/// Whether a commit that changes these files changes the gate. `lighter` says that its list of what is red only got shorter.
pub fn touches_gate(changed: &[String], lighter: bool) -> bool {
    changed.iter().any(|path| match path.as_str() {
        GATE_REL => !lighter,
        "Cargo.toml" | "rust-toolchain.toml" => true,
        _ => path.starts_with("xtask/") || path.starts_with("scripts/gate/") || is_rule(path),
    })
}

/// What in a manifest or a cargo configuration would take checks out of the tests, or the workspace's lints out of a crate.
pub fn weakened(path: &str, text: &str) -> Vec<String> {
    fn walk(at: &str, value: &toml::Value, found: &mut Vec<String>) {
        let toml::Value::Table(table) = value else {
            return;
        };
        for (key, inner) in table {
            let at = format!("{at}.{key}");
            let named = ["overflow-checks", "debug-assertions"].contains(&key.as_str());
            if named && inner.as_bool() != Some(true) {
                found.push(at);
            } else {
                walk(&at, inner, found);
            }
        }
    }
    let mut found = Vec::new();
    match text.parse::<toml::Table>() {
        Err(error) => found.push(format!("{path}: {error}")),
        Ok(table) => {
            if let Some(profiles) = table.get("profile") {
                walk("profile", profiles, &mut found);
            }
            let shares = table
                .get("lints")
                .and_then(|lints| lints.get("workspace")?.as_bool());
            let member = path == "xtask/Cargo.toml"
                || path.starts_with("crates/") && path.matches('/').count() == 2;
            if member && shares != Some(true) {
                return vec![format!("{path} does not take the workspace's lint table")];
            }
            found
                .iter_mut()
                .for_each(|key| *key = format!("{path} sets {key}"));
        }
    }
    found
}

/// The features of these crates that switch on a dependency or that one of their own programs asks for, as `CRATE/FEATURE`. An edge to a crate of a
/// later milestone stands behind one, and the plain build of the workspace leaves out what it hides.
pub fn late_features(members: &[WsPkg], crates: &BTreeSet<String>) -> Vec<String> {
    let late = |on: &Vec<String>| on.iter().any(|one| one.starts_with("dep:"));
    let mut found = Vec::new();
    for member in members.iter().filter(|one| crates.contains(&one.name)) {
        let wanted = |name: &String, on| late(on) || member.asked.contains(name);
        for (feature, _) in member.features.iter().filter(|(name, on)| wanted(name, on)) {
            found.push(format!("{}/{feature}", member.name));
        }
    }
    found
}

/// How the tests of these crates are built: cargo's words, and a mark for the programs' names. First all of them without a feature, then those with a
/// late one once more with it, because some tests are only in the one build and some only in the other. A program that a test starts is the same file
/// for both, and the later build's: a test of the plain build must not expect it to lack the feature.
pub fn builds<'a>(
    crates: &'a BTreeSet<String>,
    late: &'a [String],
) -> [(Vec<&'a str>, &'static str); 2] {
    let plain = crates.iter().flat_map(|name| ["-p", name]);
    let krate = |name: &'a String| name.split('/').next().unwrap_or(name);
    let behind = late
        .iter()
        .flat_map(|name| ["-p", krate(name), "--features", name]);
    [(plain.collect(), ""), (behind.collect(), "+features")]
}

/// The crate that a path of the repository belongs to, by its folder.
pub fn folder_crate(path: &str) -> Option<&str> {
    let mut parts = path.split('/');
    match parts.next()? {
        "xtask" => parts.next().map(|_| "xtask"),
        "crates" => parts.next(),
        _ => None,
    }
}

/// What only a crate's sources with access to files or programs hold. An `include_str!` names its file.
pub const OPENS: [&str; 3] = ["fs::", "read_dir", "Command"];

/// How a crate's sources would name one of these files: by itself, or by a folder above it that they list. Apart from these stand the bare names
/// of folders at the root: `"crates"` is also a key of a registry, and says nothing in a crate without [`OPENS`]. A bare name is a whole string or
/// the end of a path. `"corrupt evidence"` ends in the name of a folder and names none.
pub fn mentions(changed: &[String]) -> [BTreeSet<String>; 2] {
    let [mut words, mut bare] = [const { BTreeSet::new() }; 2];
    for path in changed {
        let parts: Vec<&str> = path.split('/').collect();
        let (file, folders) = parts.split_last().expect("a split has a part");
        match folder_crate(path) {
            // Every crate has a `src/lib.rs`, so a crate's file goes by its crate.
            Some(_) => words.insert(parts[usize::from(parts[0] == "crates")..].join("/")),
            None => words.insert((*file).to_owned()),
        };
        for depth in 1..=folders.len() {
            let folder = folders[depth.saturating_sub(2)..depth].join("/");
            if depth == 1 {
                bare.extend(["\"", "/"].map(|before| format!("{before}{folder}\"")));
            } else {
                words.insert(format!("{folder}\""));
            }
            words.insert(format!("{folder}/\""));
            if depth == folders.len() && depth > 1 {
                words.insert(format!("{folder}/{{"));
            }
        }
    }
    [words, bare]
}

/// The crates whose tests run: the changed ones, those in `readers`, and everything that depends on one of them, tests' needs included.
pub fn scope(
    changed: &[String],
    readers: &BTreeSet<String>,
    members: &[WsPkg],
) -> BTreeSet<String> {
    let all = || members.iter().map(|member| member.name.clone());
    let whole = |path: &String| {
        let name = path.rsplit('/').next().unwrap_or(path);
        ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml"].contains(&name)
            || path.contains(".cargo/")
    };
    if changed.iter().any(whole) {
        return all().collect();
    }
    let mut scope: BTreeSet<String> = changed
        .iter()
        .filter_map(|path| folder_crate(path))
        .map(str::to_owned)
        .chain(readers.iter().cloned())
        .collect();
    loop {
        let more: Vec<String> = members
            .iter()
            .filter(|member| !scope.contains(&member.name))
            .filter(|member| member.deps.iter().any(|dep| scope.contains(&dep.name)))
            .map(|member| member.name.clone())
            .collect();
        if more.is_empty() {
            break;
        }
        scope.extend(more);
    }
    all().filter(|name| scope.contains(name)).collect()
}

/// The tests of one program: those that run, and those that are ignored.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Names {
    pub run: BTreeSet<String>,
    pub ignored: BTreeSet<String>,
}

/// Programs by `CRATE/PROGRAM`.
pub type Lists = BTreeMap<String, Names>;

/// The first three errors in cargo's messages, as a terminal would show them. A long one, such as a linker's with all its files, keeps its beginning
/// and its end.
pub fn errors(messages: &str) -> Vec<String> {
    let short = |text: &str| {
        let lines: Vec<String> = text
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| line.chars().take(300).collect())
            .collect();
        match lines.len() {
            0..=12 => lines.join("\n"),
            n => [&lines[..3], &["…".into()], &lines[n - 8..]]
                .concat()
                .join("\n"),
        }
    };
    messages
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|row| row["message"]["level"] == "error")
        .filter_map(|row| row["message"]["rendered"].as_str().map(short))
        .take(3)
        .collect()
}

/// The names in what a test program prints for `--list`.
pub fn listed(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|line| line.strip_suffix(": test"))
        .map(str::to_owned)
        .collect()
}

/// The documentation's tests by crate, from what `cargo test --doc -- --list` prints. The line number goes, since any edit above moves it; tests of
/// one item are counted instead.
pub fn documented(text: &str) -> Lists {
    let mut lists = Lists::new();
    for name in listed(text) {
        let Some(own) = folder_crate(&name) else {
            continue;
        };
        let (item, kind) = name.split_once(" (line ").unwrap_or((&name, ""));
        let kind = kind.split_once(')').map_or("", |(_, kind)| kind);
        let run = &mut lists.entry(format!("{own}/doc")).or_default().run;
        let free = (1..)
            .map(|n| format!("{item}{kind} #{n}"))
            .find(|name| !run.contains(name));
        run.extend(free);
    }
    lists
}

/// The tests of `old` in these crates that do not run in `new` and that no line of the message replaces.
pub fn vanished(
    old: &Lists,
    new: &Lists,
    crates: &BTreeSet<String>,
    message: &str,
    owner: &BTreeSet<String>,
) -> Vec<String> {
    let instead: BTreeMap<&str, &str> = message
        .lines()
        .filter_map(|line| line.trim().strip_prefix("replaces-test: "))
        .filter_map(|line| line.split_once(" => "))
        .map(|(gone, taken)| (gone.trim(), taken.trim()))
        .collect();
    let runs = |full: &str| {
        let (program, test) = full.split_once("::").unwrap_or((full, ""));
        new.get(program)
            .is_some_and(|names| names.run.contains(test))
    };
    let mut found = Vec::new();
    for (program, names) in old {
        if !crates.contains(program.split('/').next().unwrap_or("")) {
            continue;
        }
        for test in &names.run {
            let full = format!("{program}::{test}");
            let taken = match (instead.get(full.as_str()), instead.get(program.as_str())) {
                (Some(taken), _) => (*taken).to_owned(),
                (None, Some(other)) => format!("{other}::{test}"),
                (None, None) => full.clone(),
            };
            if !runs(&taken) && !owner.contains(&format!("test {full}")) {
                found.push(format!("{full} ran on origin/main and does not run here"));
            }
        }
    }
    found
}

/// How a test program ended.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ran {
    pub passed: u64,
    pub failed: BTreeSet<String>,
    /// It printed its last line and that line fits the tests it has.
    pub whole: bool,
}

/// Reads what a program printed. Its last line has to count as many tests as `names` has, or it did not end as it should.
pub fn ran(text: &str, names: &Names) -> Ran {
    let mut out = Ran::default();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("test result: ") {
            let count = |word: &str| {
                let before = rest.split(&format!(" {word}")).next().unwrap_or("");
                let digits = before.rsplit(|c: char| !c.is_ascii_digit()).next();
                digits.and_then(|n| n.parse::<u64>().ok())
            };
            let (passed, failed) = (count("passed"), count("failed"));
            out.passed = passed.unwrap_or(0);
            let ran = passed.zip(failed).map(|(a, b)| a + b);
            out.whole = ran == Some(names.run.len() as u64);
        }
    }
    // The names of the failed tests stand under the last "failures:", one on a line.
    if let Some((_, last)) = text.rsplit_once("\nfailures:\n") {
        let named = last
            .lines()
            .map(str::trim)
            .filter(|name| names.run.contains(*name));
        out.failed = named.map(str::to_owned).collect();
    }
    out
}

/// How many tests had passed when the clock stopped a program. `None` if one had failed by then, which is a finding.
pub fn passed_so_far(text: &str) -> Option<usize> {
    let ends = |word: &str| {
        text.lines()
            .filter(|line| line.starts_with("test ") && line.ends_with(word))
            .count()
    };
    (ends(" FAILED") == 0).then(|| ends(" ok"))
}

/// One step of a run.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Step {
    pub name: &'static str,
    pub tenths: u64,
    pub findings: Vec<String>,
}

/// `fail` with a finding, `open` while a slow program still runs, or `pass`.
pub fn verdict(steps: &[Step], waiting: &[String]) -> &'static str {
    match (steps.iter().any(|step| !step.findings.is_empty()), waiting) {
        (true, _) => "fail",
        (false, [_, ..]) => "open",
        (false, []) => "pass",
    }
}

/// The receipt's tests, as `CRATE/PROGRAM` with the names that run and those that are ignored.
pub fn lists_to_json(lists: &Lists) -> Value {
    lists
        .iter()
        .map(|(program, names)| (program.clone(), json!([names.run, names.ignored])))
        .collect::<serde_json::Map<_, _>>()
        .into()
}

pub fn lists_from_json(value: &Value) -> Option<Lists> {
    let names = |value: &Value| {
        let list = value.as_array()?.iter();
        list.map(|name| name.as_str().map(str::to_owned))
            .collect::<Option<BTreeSet<_>>>()
    };
    let rows = value.as_object()?.iter();
    rows.map(|(program, pair)| {
        let (run, ignored) = (names(pair.get(0)?)?, names(pair.get(1)?)?);
        Some((program.clone(), Names { run, ignored }))
    })
    .collect()
}
