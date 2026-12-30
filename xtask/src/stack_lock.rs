//! The stack lock of plan §59.6 and §60.7 (bead BD-039). `franken-stack.lock` names every package that FORL links and
//! did not write, one to a line, so that a changed dependency is a changed line.
//!
//! - [`probe`] resolves each closure (the main workspace and each island on disk) in three feature sets and at every
//!   native target. A line is §59.6's admission identity: the package, where it comes from, its repository commit or
//!   registry checksum, its features, and the closures that hold it. FrankenSim's revision stands above, then each
//!   closure's toolchain and build profiles, then a line for each `[[upstream]]` row of `registries/crates.toml` that
//!   says what is linked under that row's pin.
//! - Every way from `fs-qty` up to a workspace member is a line too, for the production and the dev sets apart.
//! - [`compare`] does not judge by itself. It hands the digest of the admitted file and that of the present tree to
//!   forl-runtime's [`verify_lock_closure_preflight`], and `check-deps` prints the refusal it gets.
//!   [`differences`] then names the lines, for whoever has to decide.
//! - [`inventory`] counts what the foundations hold of `unsafe` and foreign code (`L-11:inventory`). FORL's own crates
//!   forbid both, which is BD-021's lint.
//! - [`int_as_001`] is the record of INT-AS-001 under G-VV-RGR-07.
//!
//! The lock says what the manifests declare. A build that the environment tells otherwise (`RUSTUP_TOOLCHAIN`,
//! `CARGO_PROFILE_*`, `RUSTFLAGS`) leaves it as it is; what a run was really built with stands in the run's receipt.
//!
//! The same tree gives the same bytes on every host. `cargo metadata` says for each target which packages are reached.
//! `cargo tree` knows a set's features exactly, but resolves build dependencies for the host it runs on, so it is asked
//! for all targets at once. So a feature that moves from one target to another, while some target still has it, leaves
//! the file as it is.

use crate::check_deps::{Finding, Graph, Pkg};
use crate::check_deps::{
    cargo, closures, graph_from_metadata, metadata_with, norm, read_text, revision_key,
};
use crate::deps_lint::Registry;
use crate::lexer::{Tok, lex};
use crate::one_id::{ASUPERSYNC_VERSION, OneIdReport, check_metadata};
use crate::unsafe_lint::files;
use forl_runtime::{ExpectedLockClosure, LockClosureMode, verify_lock_closure_preflight};
use forl_types::{Digest32, Refusal};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

pub const FILE: &str = "franken-stack.lock";
pub const SCHEMA: &str = "forl.stack-lock.v1";
pub const TUPLE: &str = "L-11:admission_tuple";
pub const INVENTORY: &str = "L-11:inventory";

const HEAD: &str = "\
# What FORL links and did not write (plan sections 59.6 and 60.7). `xtask check-deps --write-lock FILE` writes this file and
# `xtask check-deps --lock FILE` compares it with the tree. Never edit it by hand.
";

/// The feature sets of a closure: the name, whether every declared feature is on, whether dev edges and the crates of
/// layer T belong to it.
const SETS: [(&str, bool, bool); 3] = [
    ("production", false, false),
    ("production-all-features", true, false),
    ("dev", true, true),
];

type Outcome<T> = Result<T, (i32, String)>;

/// What is held, and where: `closure/set` when every target holds it, else `closure/set@target` for each that does.
pub type Held<K> = BTreeMap<K, BTreeSet<String>>;

/// A package as it is admitted (§59.6). Another commit, checksum, source or feature makes another package.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Package {
    pub name: String,
    pub version: String,
    pub source: String,
    /// The repository commit, `sha256:` and the registry checksum, or for a folder `blake3:` and what is in it.
    pub identity: String,
    pub features: String,
}

/// What an `[[upstream]]` row pins, and what of it is linked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Foundation {
    pub name: String,
    pub pin: String,
    pub linked: BTreeSet<Package>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stack {
    pub targets: String,
    /// Each closure with its toolchain and its build profiles.
    pub closures: Vec<[String; 3]>,
    pub foundations: Vec<Foundation>,
    pub packages: Held<Package>,
    /// Each way to `fs-qty`: `fs-qty <- its importer <- … <- the workspace member`.
    pub paths: Held<String>,
}

fn joined(words: &BTreeSet<String>, by: &str) -> String {
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    words.join(by)
}

/// A line of the file. JSON's escapes are TOML's too.
fn row(cells: &[(&str, &str)]) -> String {
    let cells = cells.iter().map(|(k, v)| format!("{k} = {}", json!(v)));
    let cells: Vec<String> = cells.collect();
    format!("  {{ {} }},\n", cells.join(", "))
}

impl Stack {
    /// FrankenSim's revision: the commit that its linked packages come from. L-10 allows only one.
    pub fn frankensim(&self) -> String {
        let packages = self.packages.keys();
        let fs = packages.filter(|p| p.source.contains("/frankensim.git"));
        joined(&fs.map(|p| p.identity.clone()).collect(), " ")
    }

    /// The file. `state` is `candidate` until BD-281 commits the selected closure as `committed`.
    pub fn render(&self, state: &str) -> String {
        let mut out = HEAD.to_string();
        let frankensim = self.frankensim();
        let head: [(&str, &str); 4] = [
            ("schema", SCHEMA),
            ("state", state),
            ("frankensim", &frankensim),
            ("targets", &self.targets),
        ];
        for (key, value) in head {
            out += &format!("{key} = {}\n", json!(value));
        }
        out += "\nclosure = [\n";
        for [name, toolchain, profile] in &self.closures {
            out += &row(&[
                ("closure", name),
                ("toolchain", toolchain),
                ("profile", profile),
            ]);
        }
        out += "]\n\nfoundation = [\n";
        for f in &self.foundations {
            let one = |p: &Package| format!("{} {} {}", p.name, p.version, p.identity);
            let linked = joined(&f.linked.iter().map(one).collect(), "; ");
            out += &row(&[
                ("foundation", &f.name),
                ("pin", &f.pin),
                ("linked", &linked),
            ]);
        }
        out += "]\n\npackage = [\n";
        for (p, held) in &self.packages {
            out += &row(&[
                ("name", &p.name),
                ("version", &p.version),
                ("source", &p.source),
                ("identity", &p.identity),
                ("features", &p.features),
                ("in", &joined(held, " ")),
            ]);
        }
        out += "]\n\nfs_qty = [\n";
        for (path, held) in &self.paths {
            out += &row(&[("path", path), ("in", &joined(held, " "))]);
        }
        out + "]\n"
    }

    /// The rows whose pin names a version (`=0.7.0`) or a commit (ten hexadecimal digits or more) that is not what is
    /// linked. A pin that names neither, such as an island's, has nothing to be held to here.
    pub fn pins(&self) -> Vec<Finding> {
        let mut out = Vec::new();
        for f in &self.foundations {
            let words: Vec<&str> = f.pin.split([' ', ',', ';', '(', ')', '@']).collect();
            let version = words.iter().find_map(|w| w.strip_prefix('='));
            let is_commit = |w: &&&str| w.len() > 9 && w.bytes().all(|b| b.is_ascii_hexdigit());
            let commit = words.iter().find(is_commit);
            for p in &f.linked {
                let git = p.source.starts_with("git+");
                let other_commit = git && commit.is_some_and(|c| !p.identity.starts_with(*c));
                if other_commit || version.is_some_and(|v| v != p.version) {
                    let detail = format!("the row pins `{}`; linked is {}", f.pin, p.identity);
                    out.push(finding(TUPLE, &p.name, &p.version, detail));
                }
            }
        }
        out
    }
}

fn finding(rule: &str, krate: &str, version: &str, detail: String) -> Finding {
    Finding {
        rule: rule.to_string(),
        krate: krate.to_string(),
        version: version.to_string(),
        file: FILE.to_string(),
        detail,
        ..Finding::default()
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Reading the tree
// ---------------------------------------------------------------------------------------------------------------------

fn toml_file(path: &Path) -> Outcome<toml::Value> {
    let text = read_text(path, "TOML file")?;
    toml::from_str(&text).map_err(|e| (2, format!("{}: {e}", path.display())))
}

/// The toolchain of the workspace in `dir`. rustup looks upwards, so an island without a file of its own has the root's.
fn toolchain(dir: &Path, root: &Path) -> Outcome<String> {
    let files = [dir, root].map(|d| d.join("rust-toolchain.toml"));
    let Some(file) = files.iter().find(|f| f.is_file()) else {
        return Ok("none".to_string());
    };
    let file = toml_file(file)?;
    let channel = file.get("toolchain").and_then(|t| t.get("channel"));
    let channel = channel.and_then(toml::Value::as_str);
    Ok(channel.unwrap_or("none").to_string())
}

/// The registry checksums of a lockfile, by name and version.
fn checksums(lock: &toml::Value) -> BTreeMap<(String, String), String> {
    let text = |p: &toml::Value, key: &str| Some(p.get(key)?.as_str()?.to_string());
    let one = |p| {
        Some((
            (text(p, "name")?, text(p, "version")?),
            text(p, "checksum")?,
        ))
    };
    let packages = lock.get("package").and_then(toml::Value::as_array);
    packages.into_iter().flatten().filter_map(one).collect()
}

/// The features of every package that `cargo tree --prefix none --format "{p}|{f}"` lists, by package id. `known` holds
/// the packages reached at some native target; cargo lists those of every other platform as well.
pub fn features_of(
    tree: &str,
    known: &BTreeMap<String, Pkg>,
) -> Result<BTreeSet<(String, String)>, String> {
    let mut out = BTreeSet::new();
    for line in tree.lines().filter(|l| !l.trim().is_empty()) {
        let odd = || format!("cargo tree and cargo metadata do not agree about {line:?}");
        let (words, features) = line.rsplit_once('|').ok_or_else(odd)?;
        let (name, rest) = words.split_once(" v").ok_or_else(odd)?;
        let (version, from) = rest.split_once(' ').unwrap_or((rest, ""));
        let from = from.trim_start_matches("(proc-macro)").trim();
        let from = from.trim_matches(['(', ')']);
        let folder = std::fs::canonicalize(from).unwrap_or_else(|_| from.into());
        let there = |p: &Pkg| match from {
            "" => p.source == "crates.io",
            _ => p.dir == folder || p.source.starts_with(&format!("git+{from}")),
        };
        let named = |p: &Pkg| p.name == name && p.version == version;
        let mut same = known.iter().filter(|(_, p)| named(p)).peekable();
        if same.peek().is_some() {
            let (id, _) = same.find(|(_, p)| there(p)).ok_or_else(odd)?;
            let features = features.trim_end_matches(" (*)");
            out.insert((id.clone(), features.to_string()));
        }
    }
    Ok(out)
}

/// Every way from `to` up to the first workspace member that needs it, among the packages in `held`.
pub fn paths_to(g: &Graph, to: &str, held: &BTreeSet<&String>, dev: bool) -> BTreeSet<String> {
    let mut importers: BTreeMap<&String, BTreeSet<&String>> = BTreeMap::new();
    for (from, edges) in g.edges.iter().filter(|(from, _)| held.contains(from)) {
        for e in edges.iter().filter(|e| e.normal_or_build || dev && e.dev) {
            importers.entry(&e.to).or_default().insert(from);
        }
    }
    let starts = held.iter().filter(|id| g.pkgs[**id].name == to);
    let mut todo: Vec<Vec<&String>> = starts.map(|id| vec![*id]).collect();
    let mut out = BTreeSet::new();
    while let Some(way) = todo.pop() {
        let last = way[way.len() - 1];
        if way.len() > 1 && g.pkgs[last].member {
            let names: Vec<&str> = way.iter().map(|id| g.pkgs[*id].name.as_str()).collect();
            out.insert(names.join(" <- "));
            continue;
        }
        for i in importers.get(last).into_iter().flatten() {
            if !way.contains(i) {
                todo.push(way.iter().copied().chain([*i]).collect());
            }
        }
    }
    out
}

fn cargo_tree(dir: &Path, all: bool, dev: bool, without: &[String]) -> Outcome<String> {
    let mut c = Command::new(cargo());
    c.args("tree --workspace --locked --target all --prefix none --format {p}|{f} -e".split(' '));
    c.arg(format!("normal,build{}", if dev { ",dev" } else { "" }));
    c.arg("--manifest-path").arg(dir.join("Cargo.toml"));
    c.args(all.then_some("--all-features"));
    for name in without {
        c.args(["--exclude", name.as_str()]);
    }
    let out = c.output();
    let out = out.map_err(|e| (5, format!("cannot run cargo tree: {e}")))?;
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).trim().to_string();
    if !out.status.success() {
        return Err((2, format!("cargo tree failed: {}", text(&out.stderr))));
    }
    Ok(text(&out.stdout))
}

/// The resolved graph of the workspace in `dir` at each target. A folder is named as it lies below `root`.
fn graphs(root: &Path, dir: &Path, targets: &[String], more: &[&str]) -> Outcome<Vec<Graph>> {
    let mut out = Vec::new();
    for t in targets {
        out.push(graph_from_metadata(&metadata_with(dir, t, more)?, root).map_err(|e| (2, e))?);
    }
    Ok(out)
}

/// Did FORL write it? An island reaches the main workspace's crates by their folders, and they are no members there.
fn own(reg: &Registry, p: &Pkg) -> bool {
    p.member || p.source.starts_with("path:") && reg.crates.contains_key(&p.name)
}

/// Read what the tree at `root` links today.
pub fn probe(root: &Path, reg: &Registry, targets: &[String]) -> Outcome<Stack> {
    let (mut settings, mut packages, mut paths) = (Vec::new(), Held::new(), Held::new());
    let test_layer = |p: &Pkg| reg.crates.get(&p.name).is_some_and(|c| c.layer == "T");
    for (closure, dir) in closures(root, reg) {
        let manifest = toml_file(&dir.join("Cargo.toml"))?;
        let profile = json!(manifest.get("profile")).to_string();
        settings.push([closure.clone(), toolchain(&dir, root)?, profile]);
        for (set, all, dev) in SETS {
            let more: &[&str] = if all { &["--all-features"] } else { &[] };
            let graphs = graphs(root, &dir, targets, more)?;
            let sums = checksums(&toml_file(&dir.join("Cargo.lock"))?);
            let known: BTreeMap<_, _> = graphs.iter().flat_map(|g| g.pkgs.clone()).collect();
            let left_out = |p: &Pkg| p.member && !dev && test_layer(p);
            let without = known.values().filter(|p| left_out(p));
            let without: Vec<String> = without.map(|p| p.name.clone()).collect();
            let tree = cargo_tree(&dir, all, dev, &without)?;
            let listed = features_of(&tree, &known).map_err(|e| (2, e))?;
            for (target, g) in targets.iter().zip(&graphs) {
                let at = format!("{closure}/{set}@{target}");
                let roots = g.pkgs.iter().filter(|(_, p)| p.member && !left_out(p));
                let roots: Vec<String> = roots.map(|(id, _)| id.clone()).collect();
                let reached = g.reach(&roots, dev);
                let mut held = BTreeSet::new();
                for (id, features) in listed.iter().filter(|(id, _)| reached.contains_key(id)) {
                    held.insert(id);
                    if !own(reg, &g.pkgs[id]) {
                        let p = package(&g.pkgs[id], features, &sums)?;
                        packages.entry(p).or_default().insert(at.clone());
                    }
                }
                for path in paths_to(g, "fs-qty", &held, dev) {
                    paths.entry(path).or_default().insert(at.clone());
                }
            }
        }
    }
    let mut foundations = Vec::new();
    for u in &reg.upstreams {
        let named = |p: &&Package| u.crates.iter().any(|c| norm(c) == norm(&p.name));
        let linked = packages.keys().filter(named).cloned().map(|p| Package {
            features: String::new(),
            ..p
        });
        foundations.push(Foundation {
            name: u.name.clone(),
            pin: u.pin.clone(),
            linked: linked.collect(),
        });
    }
    Ok(Stack {
        targets: targets.join(" "),
        closures: settings,
        foundations,
        packages: shorten(packages, targets),
        paths: shorten(paths, targets),
    })
}

/// Leaves the target out where a closure's set holds something at every one of `targets`.
fn shorten<K: Ord>(held: Held<K>, targets: &[String]) -> Held<K> {
    let short = |labels: BTreeSet<String>| -> BTreeSet<String> {
        let everywhere = |set: &str| {
            let at = |t: &String| labels.contains(&format!("{set}@{t}"));
            targets.iter().all(at)
        };
        let one = |l: &String| match l.split_once('@') {
            Some((set, _)) if everywhere(set) => set.to_string(),
            _ => l.clone(),
        };
        labels.iter().map(one).collect()
    };
    held.into_iter().map(|(k, l)| (k, short(l))).collect()
}

/// What a folder holds: the name and the digest of every file, since a build may read any of them. [`files`] says which
/// folders are left out. A package within it has a line of its own if it is linked.
fn folder(dir: &Path) -> Outcome<String> {
    let mut held = String::new();
    for f in files(dir, "") {
        let at = f.strip_prefix(dir).unwrap_or(&f).display();
        let bytes = std::fs::read(&f).map_err(|e| (5, format!("{at}: {e}")))?;
        held += &format!("{at} {}\n", Digest32::of_content(&bytes));
    }
    Ok(format!("blake3:{}", Digest32::of_content(held.as_bytes())))
}

fn package(p: &Pkg, features: &str, sums: &BTreeMap<(String, String), String>) -> Outcome<Package> {
    if p.source.starts_with("path:/") {
        let why = "lies outside the repository; pin it by its commit";
        return Err((2, format!("{} {why}", p.name)));
    }
    let sum = sums.get(&(p.name.clone(), p.version.clone()));
    let (source, identity) = match (p.source.split_once('#'), sum) {
        (Some((url, commit)), _) => (url, commit.to_string()),
        (None, Some(sum)) if !p.source.starts_with("path:") => {
            (p.source.as_str(), format!("sha256:{sum}"))
        }
        _ => (p.source.as_str(), folder(&p.dir)?),
    };
    Ok(Package {
        name: p.name.clone(),
        version: p.version.clone(),
        source: source.to_string(),
        identity,
        features: features.to_string(),
    })
}

// ---------------------------------------------------------------------------------------------------------------------
// Comparing
// ---------------------------------------------------------------------------------------------------------------------

/// The digest of a lock set that holds this stack lock alone, in the form of a receipt's `stack_lock`, and of the file.
pub fn digests(text: &str) -> (Digest32, Digest32) {
    let file = Digest32::of_content(text.as_bytes());
    let set = format!("forl.stack_lock.v1\n{FILE} {file}\n");
    (Digest32::of_content(set.as_bytes()), file)
}

/// The state that an admitted lock names. A file that is no stack lock is an error.
pub fn state_of(admitted: &str) -> Result<LockClosureMode, String> {
    let says = |key: &str, value: &str| {
        let line = format!("{key} = {}", json!(value));
        admitted.lines().any(|l| l == line)
    };
    [LockClosureMode::Candidate, LockClosureMode::Committed]
        .into_iter()
        .find(|m| says("schema", SCHEMA) && says("state", m.as_str()))
        .ok_or_else(|| format!("this is no candidate or committed {SCHEMA}"))
}

/// Is `present`, the tree as it renders in the admitted lock's own state, the admitted one? If not, forl-runtime's
/// refusal says so.
pub fn compare(mode: LockClosureMode, admitted: &str, present: &str) -> Option<Refusal> {
    let (lock_set_digest, stack_digest) = digests(admitted);
    let expected = ExpectedLockClosure {
        mode,
        lock_set_digest,
        stack_digest,
    };
    let (lock_set, stack) = digests(present);
    let verdict = verify_lock_closure_preflight(&expected, lock_set, stack);
    verdict.err().map(|refusal| *refusal)
}

/// The lines in which an admitted lock and the present tree differ, or that only their order does.
pub fn differences(admitted: &str, present: &str) -> Vec<Finding> {
    let then: BTreeSet<&str> = admitted.lines().collect();
    let now: BTreeSet<&str> = present.lines().collect();
    let gone = then.difference(&now).map(|l| (*l, "gone from the tree"));
    let new = now.difference(&then).map(|l| (*l, "not admitted"));
    let tell = |(line, what): (&str, &str)| {
        let path = line.starts_with("  { path = ");
        let gate = path.then_some(", which reopens G-SUB-RESOLVE");
        let gate = gate.unwrap_or_default();
        let krate = line.split('"').nth(1).unwrap_or("");
        let detail = format!("{what}{gate}: {}", line.trim().trim_end_matches(','));
        let at = admitted.lines().position(|l| l == line);
        let mut f = finding(TUPLE, krate, "", detail);
        f.line = at.map_or(0, |i| i + 1);
        f
    };
    let mut out: Vec<Finding> = gone.chain(new).map(tell).collect();
    if out.is_empty() && admitted != present {
        let detail = "the admitted lines stand in another order, or twice";
        out.push(finding(TUPLE, "", "", detail.to_string()));
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------------
// The inventory
// ---------------------------------------------------------------------------------------------------------------------

/// How often a source file says `unsafe`, and how many foreign blocks (`extern "C" { … }`) it opens.
pub fn count_unsafe(text: &str) -> Result<(usize, usize), String> {
    let tokens = lex(text).map_err(|e| format!("line {}: {}", e.line, e.what))?;
    let word = |i: usize, w: &str| matches!(&tokens[i].tok, Tok::Ident(s) if s == w);
    let is = |i: usize, t: Tok| tokens.get(i).is_some_and(|have| have.tok == t);
    let opens = |i: usize| is(i, Tok::Punct('{'));
    let (mut words, mut blocks) = (0, 0);
    for i in 0..tokens.len() {
        words += usize::from(word(i, "unsafe"));
        let block = opens(i + 1) || is(i + 1, Tok::Lit) && opens(i + 2);
        blocks += usize::from(word(i, "extern") && block);
    }
    Ok((words, blocks))
}

/// The Rust files of a package but its tests, examples and benches, and what [`count_unsafe`] finds in them. A library or a
/// build script may stand anywhere in it. Code that a build script writes, and C, are not read.
fn count_package(dir: &Path) -> Result<[usize; 3], String> {
    let mut sum = [0; 3];
    let aside = ["tests", "examples", "benches"].map(|d| dir.join(d));
    let linked = |f: &std::path::PathBuf| !aside.iter().any(|d| f.starts_with(d));
    for f in files(dir, ".rs").into_iter().filter(linked) {
        let at = f.strip_prefix(dir).unwrap_or(&f).display();
        let text = std::fs::read_to_string(&f).map_err(|e| format!("{at}: {e}"))?;
        let (words, blocks) = count_unsafe(&text).map_err(|e| format!("{at}: {e}"))?;
        sum = [sum[0] + 1, sum[1] + words, sum[2] + blocks];
    }
    if sum[0] == 0 {
        return Err("it has no source".to_string());
    }
    Ok(sum)
}

/// The unsafe and foreign code of every foundation: a row for each linked package, and one for each row of the registry
/// that nothing links yet. A package that no row names stands under its repository, if a row's package comes from there.
/// A package from any other repository, and one whose source cannot be read, have no inventory (`L-11:inventory`).
pub fn inventory(
    root: &Path,
    reg: &Registry,
    targets: &[String],
) -> Outcome<(Vec<Value>, Vec<Finding>)> {
    let mut packages: BTreeMap<(String, String), Pkg> = BTreeMap::new();
    for (_, dir) in closures(root, reg) {
        for g in graphs(root, &dir, targets, &["--all-features"])? {
            for p in g.pkgs.into_values().filter(|p| !own(reg, p)) {
                packages.insert((format!("{} {}", p.name, p.version), p.source.clone()), p);
            }
        }
    }
    let named = |p: &Pkg| {
        let names = |c: &String| norm(c) == norm(&p.name);
        reg.upstreams.iter().find(|u| u.crates.iter().any(names))
    };
    let repository = |p: &Pkg| match p.source.as_str() {
        "crates.io" => String::new(),
        _ => revision_key(&p.source, &p.version),
    };
    let of_rows = packages.values().filter(|p| named(p).is_some());
    let known: BTreeSet<String> = of_rows.map(repository).collect();
    let (mut rows, mut findings) = (Vec::new(), Vec::new());
    for p in packages.values() {
        let from = Some(repository(p)).filter(|r| !r.is_empty());
        let sibling = || from.clone().filter(|r| known.contains(r));
        let Some(row) = named(p).map(|u| u.name.clone()).or_else(sibling) else {
            if from.is_some() {
                let detail = format!("{} belongs to no [[upstream]] row", p.source);
                findings.push(finding(INVENTORY, &p.name, &p.version, detail));
            }
            continue;
        };
        match count_package(&p.dir) {
            Ok([files, words, blocks]) => rows.push(json!({
                "kind": "inventory", "foundation": row, "package": p.name, "version": p.version, "source": p.source,
                "files": files, "unsafe": words, "extern_blocks": blocks, "links": p.links, "build_script": p.build,
            })),
            Err(why) => {
                let detail = format!("{row} has no inventory: {why}");
                findings.push(finding(INVENTORY, &p.name, &p.version, detail));
            }
        }
    }
    for u in &reg.upstreams {
        if !rows.iter().any(|r| r["foundation"] == u.name.as_str()) {
            rows.push(json!({"kind": "inventory", "foundation": u.name, "linked": false}));
        }
    }
    Ok((rows, findings))
}

// ---------------------------------------------------------------------------------------------------------------------
// INT-AS-001
// ---------------------------------------------------------------------------------------------------------------------

/// What `one_id` finds in the main workspace at each target, with every feature on.
pub fn one_ids(root: &Path, targets: &[String]) -> Outcome<Vec<OneIdReport>> {
    let mut out = Vec::new();
    for t in targets {
        let meta = metadata_with(root, t, &["--all-features"])?;
        out.push(check_metadata(&meta).map_err(|e| (2, e))?);
    }
    Ok(out)
}

/// The record of INT-AS-001, "asupersync with one package id in the main workspace", under G-VV-RGR-07. It reads PASS
/// only over a `Cargo.lock` that holds the pinned version with its checksum, with `cargo deny`'s word that the bans hold and
/// one package id at every target. Without a lockfile it reads NOT_APPLICABLE, else PENDING. That the lockfile is tracked,
/// and that cargo-deny itself wrote the word, the caller has to know: `scripts/e2e/bd_039_resolve_candidate.sh` asks git and
/// runs cargo-deny.
pub fn int_as_001(lock: Option<&str>, deny: Option<&str>, ids: &[OneIdReport]) -> Value {
    let pin = ("asupersync".to_string(), ASUPERSYNC_VERSION.to_string());
    let parsed = lock.and_then(|text| toml::from_str::<toml::Value>(text).ok());
    let pinned = parsed.is_some_and(|l| checksums(&l).contains_key(&pin));
    let one = !ids.is_empty() && ids.iter().all(|r| r.problems.is_empty());
    let denied = deny.is_some_and(|text| text.contains("bans ok"));
    let status = match lock {
        None => "NOT_APPLICABLE",
        Some(_) if pinned && one && denied => "PASS",
        Some(_) => "PENDING",
    };
    let digest = |t: Option<&str>| t.map(|t| Digest32::of_content(t.as_bytes()).to_string());
    let ids: Vec<Value> = ids.iter().map(OneIdReport::to_json).collect();
    json!({"kind": "int", "id": "INT-AS-001", "status": status, "pin": pin.1, "cargo_lock": digest(lock),
           "cargo_deny": digest(deny), "targets": ids})
}

/// A stored record that says PASS where the tree does not bear it out: "PASS written before the pin is in the lock".
pub fn early_pass(stored: &str, now: &Value) -> Option<Finding> {
    let was: Value = serde_json::from_str(stored).unwrap_or_default();
    let borne_out = now["status"] == "PASS" && was["cargo_lock"] == now["cargo_lock"];
    if was["id"] == now["id"] && (was["status"] != "PASS" || borne_out) {
        return None;
    }
    let (was, now) = (&was["status"], &now["status"]);
    let detail = format!("the record says {was}, the tree {now}");
    let (krate, version) = ("asupersync", ASUPERSYNC_VERSION);
    Some(finding("INT-AS-001", krate, version, detail))
}
